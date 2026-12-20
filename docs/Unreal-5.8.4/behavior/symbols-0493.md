# Записи 492001–493000

[По модулям](README.md) · [Предыдущий том](symbols-0492.md) · [Следующий том](symbols-0494.md)

<a id="sym-492001"></a>

## CreateViewportOverlayToggle::__anonac84fb155f02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2091 · function

```
void CreateViewportOverlayToggle::__anonac84fb155f02(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 2091–2125

```
2090 Захват лямбды — []
2092 Объявляет — TWeakPtr<SMetaHumanCharacterEditorViewport> WeakMetaHumanCharacterEditorViewport = GetMetaHumanCharacterEditorViewportFromContext(InDynamicSection.FindContext<UUnrealEdViewportToolbarContext>());
2093 Вызывает InDynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( NAME_None, FToolUIActionChoice(FUIAction( FExecuteAction::CreateLambda([WeakMetaHumanCharacterEditorViewport]() { if (TSharedPtr<SMetaHumanCharacterEditorViewport> MetaHumanCharacterEditorViewport = WeakMetaHumanCharacterEditorViewport.Pin()) { if (UMetaHumanCharacter* MetaHumanCharacter = MetaHumanCharacterEditorViewport->GetMetaHumanCharacterEditorViewportClient()->WeakCharacter.Get()) { MetaHumanCharacter->ViewportSettings.bShowViewportOverlays = !MetaHumanCharacter->ViewportSettings.bShowViewportOverlays; } } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([WeakMetaHumanCharacterEditorViewport]() { if (TSharedPtr<SMetaHumanCharacterEditorViewport> MetaHumanCharacterEditorViewport = WeakMetaHumanCharacterEditorViewport.Pin()) { UMetaHumanCharacter* MetaHumanCharacter = MetaHumanCharacterEditorViewport->GetMetaHumanCharacterEditorViewportClient()->WeakCharacter.Get(); if (MetaHumanCharacter) { return MetaHumanCharacter->ViewportSettings.bShowViewportOverlays ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } } return ECheckBoxState::Unchecked; }) )), TAttribute<FText>{}, LOCTEXT("ViewportToolbarToggleViewport", "Toggle viewport overlay"), FSlateIcon(FMetaHumanCharacterEditorStyle::Get().GetStyleSetName(), "Viewport.Icons.Keyboard"), EUserInterfaceActionType::ToggleButton ))
```

<a id="sym-492002"></a>

## CreateViewportOverlayToggle::__anonac84fb155f02::__anonac84fb156002

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2097 · function

```
CreateViewportOverlayToggle::__anonac84fb155f02::__anonac84fb156002()
```

Лямбда AST · строки 2097–2105

```
2096 Захват лямбды — [WeakMetaHumanCharacterEditorViewport]
2098 Если (TSharedPtr<SMetaHumanCharacterEditorViewport> MetaHumanCharacterEditorViewport = WeakMetaHumanCharacterEditorViewport.Pin())
2100   Если (UMetaHumanCharacter* MetaHumanCharacter = MetaHumanCharacterEditorViewport->GetMetaHumanCharacterEditorViewportClient()->WeakCharacter.Get())
2102     Записывает в MetaHumanCharacter->ViewportSettings.bShowViewportOverlays значение !MetaHumanCharacter->ViewportSettings.bShowViewportOverlays
```

<a id="sym-492003"></a>

## CreateViewportOverlayToggle::__anonac84fb155f02::__anonac84fb156102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2108 · function

```
CreateViewportOverlayToggle::__anonac84fb155f02::__anonac84fb156102()
```

Лямбда AST · строки 2108–2118

```
2107 Захват лямбды — [WeakMetaHumanCharacterEditorViewport]
2109 Если (TSharedPtr<SMetaHumanCharacterEditorViewport> MetaHumanCharacterEditorViewport = WeakMetaHumanCharacterEditorViewport.Pin())
2111   Объявляет — UMetaHumanCharacter* MetaHumanCharacter = MetaHumanCharacterEditorViewport->GetMetaHumanCharacterEditorViewportClient()->WeakCharacter.Get();
2112   Если (MetaHumanCharacter)
2114     Возвращает MetaHumanCharacter->ViewportSettings.bShowViewportOverlays ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2117 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-492004"></a>

## PopulateMetaHumanViewModesMenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2130 · function

```
void PopulateMetaHumanViewModesMenu(UToolMenu * InMenu)
```

AST · строки 2130–2268

```
2132 Вызывает UE::UnrealEd::PopulateViewModesMenu(InMenu)
2134 Объявляет — UUnrealEdViewportToolbarContext* Context = InMenu->FindContext<UUnrealEdViewportToolbarContext>();
2135 Если (!Context)
2137   Завершает вызов без значения
2140 Объявляет — const TSharedPtr<SEditorViewport> EditorViewport = Context->Viewport.Pin();
2141 Если (!EditorViewport)
2143   Завершает вызов без значения
2146 Объявляет — TWeakPtr<SEditorViewport> WeakViewport = EditorViewport;
2147 Объявляет — TWeakPtr<FEditorViewportClient> WeakClient = EditorViewport->GetViewportClient();
2149 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
2151 Вызывает Section.AddSubMenu( "VisualizeBufferViewMode", LOCTEXT("VisualizeBufferViewModeDisplayName", "Buffer Visualization"), LOCTEXT("BufferVisualizationMenu_ToolTip", "Select a mode for buffer visualization"), FNewMenuDelegate::CreateStatic(&FBufferVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient]() { if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { return Client->IsViewModeEnabled(VMI_VisualizeBuffer); } return false; }) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeBufferMode") )
2173 Вызывает Section.AddSubMenu( "VisualizeNaniteViewMode", LOCTEXT("VisualizeNaniteViewModeDisplayName", "Nanite Visualization"), LOCTEXT("NaniteVisualizationMenu_ToolTip", "Select a mode for Nanite visualization"), FNewMenuDelegate::CreateStatic(&FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient]() { if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { return Client->IsViewModeEnabled(VMI_VisualizeNanite); } return false; }) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeNaniteMode") )
2195 Вызывает Section.AddSubMenu( "VisualizeLumenViewMode", LOCTEXT("VisualizeLumenViewModeDisplayName", "Lumen"), LOCTEXT("LumenVisualizationMenu_ToolTip", "Select a mode for Lumen visualization"), FNewMenuDelegate::CreateStatic(&FLumenVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient]() { if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { return Client->IsViewModeEnabled(VMI_VisualizeLumen); } return false; }) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeLumenMode") )
2217 Если (Substrate::IsSubstrateEnabled())
2219   Вызывает Section.AddSubMenu( "VisualizeSubstrateViewMode", LOCTEXT("VisualizeSubstrateViewModeDisplayName", "Substrate"), LOCTEXT("SubstrateVisualizationMenu_ToolTip", "Select a mode for Substrate visualization"), FNewMenuDelegate::CreateStatic(&FSubstrateVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient]() { if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { return Client->IsViewModeEnabled(VMI_VisualizeSubstrate); } return false; }) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeSubstrateMode") )
2242 Если (IsGroomEnabled())
2244   Вызывает Section.AddEntry(FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItem(WeakViewport))
2247 Вызывает Section.AddSubMenu( "VisualizeVirtualShadowMapViewMode", LOCTEXT("VisualizeVirtualShadowMapViewModeDisplayName", "Virtual Shadow Map"), LOCTEXT("VirtualShadowMapVisualizationMenu_ToolTip", "Select a mode for virtual shadow map visualization"), FNewMenuDelegate::CreateStatic(&FVirtualShadowMapVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakClient]() { if (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin()) { return GetVirtualShadowMapVisualizationData().IsVSMViewMode(Client->GetViewMode()); } return false; }) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeVirtualShadowMapMode") )
```

<a id="sym-492005"></a>

## PopulateMetaHumanViewModesMenu::__anonac84fb156202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2160 · function

```
PopulateMetaHumanViewModesMenu::__anonac84fb156202()
```

Лямбда AST · строки 2160–2166

```
2159 Захват лямбды — [WeakClient]
2161 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
2163   Возвращает Client->IsViewModeEnabled(VMI_VisualizeBuffer)
2165 Возвращает false
```

<a id="sym-492006"></a>

## PopulateMetaHumanViewModesMenu::__anonac84fb156302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2182 · function

```
PopulateMetaHumanViewModesMenu::__anonac84fb156302()
```

Лямбда AST · строки 2182–2188

```
2181 Захват лямбды — [WeakClient]
2183 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
2185   Возвращает Client->IsViewModeEnabled(VMI_VisualizeNanite)
2187 Возвращает false
```

<a id="sym-492007"></a>

## PopulateMetaHumanViewModesMenu::__anonac84fb156402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2204 · function

```
PopulateMetaHumanViewModesMenu::__anonac84fb156402()
```

Лямбда AST · строки 2204–2210

```
2203 Захват лямбды — [WeakClient]
2205 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
2207   Возвращает Client->IsViewModeEnabled(VMI_VisualizeLumen)
2209 Возвращает false
```

<a id="sym-492008"></a>

## PopulateMetaHumanViewModesMenu::__anonac84fb156502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2228 · function

```
PopulateMetaHumanViewModesMenu::__anonac84fb156502()
```

Лямбда AST · строки 2228–2234

```
2227 Захват лямбды — [WeakClient]
2229 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
2231   Возвращает Client->IsViewModeEnabled(VMI_VisualizeSubstrate)
2233 Возвращает false
```

<a id="sym-492009"></a>

## PopulateMetaHumanViewModesMenu::__anonac84fb156602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2256 · function

```
PopulateMetaHumanViewModesMenu::__anonac84fb156602()
```

Лямбда AST · строки 2256–2262

```
2255 Захват лямбды — [WeakClient]
2257 Если (TSharedPtr<FEditorViewportClient> Client = WeakClient.Pin())
2259   Возвращает GetVirtualShadowMapVisualizationData().IsVSMViewMode(Client->GetViewMode())
2261 Возвращает false
```

<a id="sym-492010"></a>

## CreateViewModesSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2270 · function

```
FToolMenuEntry CreateViewModesSubmenu()
```

AST · строки 2270–2319

```
2272 Возвращает FToolMenuEntry::InitDynamicEntry( "DynamicViewModes", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { TAttribute<FText> LabelAttribute = UE::UnrealEd::GetViewModesSubmenuLabel(nullptr); TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>(); if (UUnrealEdViewportToolbarContext* Context = InDynamicSection.FindContext<UUnrealEdViewportToolbarContext>()) { LabelAttribute = TAttribute<FText>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuLabel(WeakViewport); } ); IconAttribute = TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuIcon(WeakViewport); } ); } FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "ViewModes", LabelAttribute, LOCTEXT("ViewModesSubmenuTooltip", "View mode settings for the current viewport."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { // Populates the base view modes (Lit, Unlit, Wireframe, etc.) via // UE::UnrealEd::PopulateViewModesMenu, then appends additional // visualization submenus (Buffer, Nanite, Lumen, Substrate, Groom, // Virtual Shadow Map) that are not included in the // default PopulateViewModesMenu but are available in the level editor. PopulateMetaHumanViewModesMenu(Submenu); } ), /* bInOpenSubMenuOnClick = */ false, IconAttribute ); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } ) )
```

<a id="sym-492011"></a>

## CreateViewModesSubmenu::__anonac84fb156702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2276 · function

```
void CreateViewModesSubmenu::__anonac84fb156702(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 2276–2316

```
2275 Захват лямбды — []
2277 Объявляет — TAttribute<FText> LabelAttribute = UE::UnrealEd::GetViewModesSubmenuLabel(nullptr);
2278 Объявляет — TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>();
2279 Если (UUnrealEdViewportToolbarContext* Context = InDynamicSection.FindContext<UUnrealEdViewportToolbarContext>())
2282   Записывает в LabelAttribute значение TAttribute<FText>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuLabel(WeakViewport); } )
2289   Записывает в IconAttribute значение TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuIcon(WeakViewport); } )
2297 Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "ViewModes", LabelAttribute, LOCTEXT("ViewModesSubmenuTooltip", "View mode settings for the current viewport."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { // Populates the base view modes (Lit, Unlit, Wireframe, etc.) via // UE::UnrealEd::PopulateViewModesMenu, then appends additional // visualization submenus (Buffer, Nanite, Lumen, Substrate, Groom, // Virtual Shadow Map) that are not included in the // default PopulateViewModesMenu but are available in the level editor. PopulateMetaHumanViewModesMenu(Submenu); } ), /* bInOpenSubMenuOnClick = */ false, IconAttribute );
2315 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-492012"></a>

## CreateViewModesSubmenu::__anonac84fb156702::__anonac84fb156802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2284 · function

```
CreateViewModesSubmenu::__anonac84fb156702::__anonac84fb156802()
```

Лямбда AST · строки 2284–2286

```
2283 Захват лямбды — [WeakViewport = Context->Viewport]
2285 Возвращает UE::UnrealEd::GetViewModesSubmenuLabel(WeakViewport)
```

<a id="sym-492013"></a>

## CreateViewModesSubmenu::__anonac84fb156702::__anonac84fb156902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2291 · function

```
CreateViewModesSubmenu::__anonac84fb156702::__anonac84fb156902()
```

Лямбда AST · строки 2291–2293

```
2290 Захват лямбды — [WeakViewport = Context->Viewport]
2292 Возвращает UE::UnrealEd::GetViewModesSubmenuIcon(WeakViewport)
```

<a id="sym-492014"></a>

## CreateViewModesSubmenu::__anonac84fb156702::__anonac84fb156a02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.cpp, строка 2303 · function

```
void CreateViewModesSubmenu::__anonac84fb156702::__anonac84fb156a02(UToolMenu* Submenu)
```

Лямбда AST · строки 2303–2310

```
2302 Захват лямбды — []
2309 Вызывает PopulateMetaHumanViewModesMenu(Submenu)
```

<a id="sym-492015"></a>

## Create3DViewToggle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 7 · prototype

```
FToolMenuEntry Create3DViewToggle()
```

[Разбор связанной реализации](symbols-0492.md#sym-491910)

<a id="sym-492016"></a>

## Create2DViewFacialTracingToggle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 8 · prototype

```
FToolMenuEntry Create2DViewFacialTracingToggle()
```

[Разбор связанной реализации](symbols-0492.md#sym-491915)

<a id="sym-492017"></a>

## Create2DViewOverlayVisibilityToggle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 9 · prototype

```
FToolMenuEntry Create2DViewOverlayVisibilityToggle()
```

[Разбор связанной реализации](symbols-0492.md#sym-491921)

<a id="sym-492018"></a>

## CreateEnvironmentSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 10 · prototype

```
FToolMenuEntry CreateEnvironmentSubmenu()
```

[Разбор связанной реализации](symbols-0492.md#sym-491944)

<a id="sym-492019"></a>

## CreateCameraSelectionSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 11 · prototype

```
FToolMenuEntry CreateCameraSelectionSubmenu()
```

[Разбор связанной реализации](symbols-0492.md#sym-491948)

<a id="sym-492020"></a>

## CreateLODSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 12 · prototype

```
FToolMenuEntry CreateLODSubmenu()
```

[Разбор связанной реализации](symbols-0492.md#sym-491958)

<a id="sym-492021"></a>

## CreateRenderingQualitySubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 13 · prototype

```
FToolMenuEntry CreateRenderingQualitySubmenu()
```

[Разбор связанной реализации](symbols-0492.md#sym-491964)

<a id="sym-492022"></a>

## CreatePreviewMaterialSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 14 · prototype

```
FToolMenuEntry CreatePreviewMaterialSubmenu()
```

[Разбор связанной реализации](symbols-0492.md#sym-491996)

<a id="sym-492023"></a>

## CreateViewportOverlayToggle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 15 · prototype

```
FToolMenuEntry CreateViewportOverlayToggle()
```

[Разбор связанной реализации](symbols-0492.md#sym-492000)

<a id="sym-492024"></a>

## CreateDebugSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 16 · prototype

```
FToolMenuEntry CreateDebugSubmenu()
```

[Разбор связанной реализации](symbols-0492.md#sym-491991)

<a id="sym-492025"></a>

## CreateViewModesSubmenu

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Viewport/SMetaHumanCharacterEditorViewportToolBar.h, строка 17 · prototype

```
FToolMenuEntry CreateViewModesSubmenu()
```

[Разбор связанной реализации](symbols-0493.md#sym-492010)

<a id="sym-492026"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 30 · function

```
SLATE_IMPLEMENT_WIDGET(SMetaHumanCharacterEditorBlendToolView)
```

Границы Ctags · строки 30–33

```
32 Пустое тело функции.
```

<a id="sym-492027"></a>

## SMetaHumanCharacterEditorBlendToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 35 · function

```
void SMetaHumanCharacterEditorBlendToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorMeshBlendTool * InTool)
```

AST · строки 35–38

```
37 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492028"></a>

## SMetaHumanCharacterEditorBlendToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 40 · function

```
const FName & SMetaHumanCharacterEditorBlendToolView::GetToolViewNameID() const
```

Границы Ctags · строки 40–43

```
42 Возвращает UE::MetaHuman::Private::BlendToolViewNameID
```

<a id="sym-492029"></a>

## SMetaHumanCharacterEditorBlendToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 45 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBlendToolView::GetToolProperties() const
```

AST · строки 45–53

```
47 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
48 Если (!IsValid(BlendTool))
50   Возвращает nullptr
52 Возвращает BlendTool->GetBlendToolProperties()
```

<a id="sym-492030"></a>

## SMetaHumanCharacterEditorBlendToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 55 · function

```
void SMetaHumanCharacterEditorBlendToolView::MakeToolView()
```

AST · строки 55–104

```
57 Если (ToolViewScrollBox.IsValid())
59   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateBlendToolViewBlendPanelSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateParametersViewSection() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(4.f) .AutoHeight() [ CreateHeadParametersViewSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateBodyParametersViewSection() ] ]
96 Если (BlendToolPanel.IsValid())
98   Объявляет — const UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
99   Если (const UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(BlendTool->GetBlendToolProperties()))
101     Вызывает BlendToolPanel->RestorePresets(BlendToolProperties->PresetCharacters)
```

<a id="sym-492031"></a>

## SMetaHumanCharacterEditorBlendToolView::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 106 · function

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorBlendToolView::GetAssetViewsPanelStatus() const
```

AST · строки 106–118

```
108 Объявляет — FMetaHumanCharacterAssetViewsPanelStatus Status;
110 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorAssetViewsPanel> AssetViewsPanel = BlendToolPanel.IsValid() ? BlendToolPanel->GetAssetViewsPanel() : nullptr;
111 Если (AssetViewsPanel.IsValid())
113   Записывает в Status значение AssetViewsPanel->GetAssetViewsPanelStatus()
116 Записывает в Status.ToolViewName значение GetToolViewNameID()
117 Возвращает Status
```

<a id="sym-492032"></a>

## SMetaHumanCharacterEditorBlendToolView::SetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 120 · function

```
void SMetaHumanCharacterEditorBlendToolView::SetAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

AST · строки 120–127

```
122 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorAssetViewsPanel> AssetViewsPanel = BlendToolPanel.IsValid() ? BlendToolPanel->GetAssetViewsPanel() : nullptr;
123 Если (AssetViewsPanel.IsValid() && Status.ToolViewName == GetToolViewNameID())
125   Вызывает AssetViewsPanel->UpdateAssetViewsPanelStatus(Status)
```

<a id="sym-492033"></a>

## SMetaHumanCharacterEditorBlendToolView::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 129 · function

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorBlendToolView::GetAssetViewsStatusArray() const
```

AST · строки 129–140

```
131 Объявляет — TArray<FMetaHumanCharacterAssetViewStatus> StatusArray;
133 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorAssetViewsPanel> AssetViewsPanel = BlendToolPanel.IsValid() ? BlendToolPanel->GetAssetViewsPanel() : nullptr;
134 Если (AssetViewsPanel.IsValid())
136   Записывает в StatusArray значение AssetViewsPanel->GetAssetViewsStatusArray()
139 Возвращает StatusArray
```

<a id="sym-492034"></a>

## SMetaHumanCharacterEditorBlendToolView::SetAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 142 · function

```
void SMetaHumanCharacterEditorBlendToolView::SetAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

AST · строки 142–149

```
144 Объявляет — const TSharedPtr<SMetaHumanCharacterEditorAssetViewsPanel> AssetViewsPanel = BlendToolPanel.IsValid() ? BlendToolPanel->GetAssetViewsPanel() : nullptr;
145 Если (AssetViewsPanel.IsValid() && !StatusArray.IsEmpty())
147   Вызывает AssetViewsPanel->UpdateAssetViewsStatus(StatusArray)
```

<a id="sym-492035"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 151 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentSet(const FAssetData & InAssetData,int32 InItemIndex)
```

AST · строки 151–167

```
153 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
154 Если (UMetaHumanCharacter* Character = Cast<UMetaHumanCharacter>(InAssetData.GetAsset()))
156   Вызывает BlendTool->AddMetaHumanCharacterPreset(Character, InItemIndex)
158   Если (UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(BlendTool->GetBlendToolProperties()))
160     Если (BlendToolProperties->PresetCharacters.Num() <= InItemIndex)
162       Вызывает BlendToolProperties->PresetCharacters.AddDefaulted(InItemIndex - BlendToolProperties->PresetCharacters.Num() + 1)
164     Записывает в BlendToolProperties->PresetCharacters[InItemIndex] значение Character
```

<a id="sym-492036"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 169 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentDeleted(int32 InItemIndex)
```

AST · строки 169–184

```
171 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
172 Если (BlendTool)
174   Вызывает BlendTool->RemoveMetaHumanCharacterPreset(InItemIndex)
176   Если (UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(BlendTool->GetBlendToolProperties()))
178     Если (InItemIndex < BlendToolProperties->PresetCharacters.Num())
180       Вызывает BlendToolProperties->PresetCharacters[InItemIndex].Reset()
```

<a id="sym-492037"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemActivated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 186 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemActivated(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 186–197

```
188 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
189 Если (BlendTool && Item.IsValid())
191   Объявляет — const FAssetData AssetData = Item->AssetData;
192   Если (UMetaHumanCharacter* Character = Cast<UMetaHumanCharacter>(AssetData.GetAsset()))
194     Вызывает BlendTool->BlendToMetaHumanCharacterPreset(Character)
```

<a id="sym-492038"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyHeadOnly

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 199 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyHeadOnly(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 199–210

```
201 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
202 Если (BlendTool && Item.IsValid())
204   Объявляет — const FAssetData AssetData = Item->AssetData;
205   Если (UMetaHumanCharacter* Character = Cast<UMetaHumanCharacter>(AssetData.GetAsset()))
207     Вызывает BlendTool->BlendToMetaHumanCharacterPresetHeadOnly(Character)
```

<a id="sym-492039"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyBodyOnly

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 212 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyBodyOnly(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 212–223

```
214 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
215 Если (BlendTool && Item.IsValid())
217   Объявляет — const FAssetData AssetData = Item->AssetData;
218   Если (UMetaHumanCharacter* Character = Cast<UMetaHumanCharacter>(AssetData.GetAsset()))
220     Вызывает BlendTool->BlendToMetaHumanCharacterPresetBodyOnly(Character)
```

<a id="sym-492040"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateBlendToolViewBlendPanelSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 225 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateBlendToolViewBlendPanelSection()
```

AST · строки 225–299

```
227 Объявляет — UMetaHumanCharacterEditorMeshBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorMeshBlendTool>(Tool);
228 Объявляет — UMetaHumanCharacter* Character = UE::ToolTarget::GetTargetMetaHumanCharacter(BlendTool->GetTarget());
230 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("BodyBlendSectionLabel", "Blend Preset Selection")) .Visibility(this, &SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility) .Content() [ SNew(SVerticalBox) // Presets tile view section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SAssignNew(BlendToolPanel, SMetaHumanCharacterEditorBlendToolPanel, Character, BlendTool) .VirtualFolderSlotName(AssetsSlotName) .OnItemContentSet(this, &SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentSet) .OnItemDeleted(this, &SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentDeleted) .OnItemActivated(this, &SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemActivated) .OnItemApplyHeadOnly(this, &SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyHeadOnly) .OnItemApplyBodyOnly(this, &SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyBodyOnly) .OnOverrideItemThumbnail(this, &SMetaHumanCharacterEditorBlendToolView::OnOverrideItemThumbnailBrush) .OnFilterAssetData(this, &SMetaHumanCharacterEditorBlendToolView::OnFilterAddAssetDataToAssetView) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SWarningOrErrorBox) .AutoWrapText(false) .Visibility(this, &SMetaHumanCharacterEditorBlendToolView::GetFixedBodyWarningVisibility) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("MetaHumanBodyBlendFixedWarning", "This Asset uses a Fixed Body type, Fixed Body types can't\n" "be modified or used for blending without fitting them first to\n" "the Parametric Model. This is an approximation and can\n" "result in some visual differences.")) ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("BlendToolFixedBodyTypeLabel", "Fixed Body Type")) .Visibility(this, &SMetaHumanCharacterEditorBlendToolView::GetFixedBodyWarningVisibility) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) [ SNew(SButton) .OnClicked(this, &SMetaHumanCharacterEditorBlendToolView::OnPerformParametricFitButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PerformParametricFit", "Perform Parametric Fit")) ] ] ] ]
```

<a id="sym-492041"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 301 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateParametersViewSection()
```

AST · строки 301–347

```
303 Объявляет — const UMetaHumanCharacterEditorMeshEditingTool* MeshTool = Cast<UMetaHumanCharacterEditorMeshEditingTool>(Tool);
304 Если (!IsValid(MeshTool))
306   Возвращает SNullWidget::NullWidget
309 Объявляет — UMetaHumanCharacterEditorMeshEditingToolProperties* ManipulatorProperties = Cast<UMetaHumanCharacterEditorMeshEditingToolProperties>(MeshTool->GetMeshEditingToolProperties());
310 Если (!IsValid(ManipulatorProperties))
312   Возвращает SNullWidget::NullWidget
315 Объявляет — UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(GetToolProperties());
316 Если (!IsValid(BlendToolProperties))
318   Возвращает SNullWidget::NullWidget
321 Объявляет — FProperty* SizeProperty = UMetaHumanCharacterEditorMeshEditingToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshEditingToolProperties, Size));
322 Объявляет — FProperty* ShowManipulatorsProperty = UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties, bShowManipulators));
324 Объявляет — const void* BlendToolPropertiesDefault = BlendToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>();
325 Объявляет — const void* ManipulatorPropertiesDefault = ManipulatorProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshEditingToolProperties>();
327 Возвращает SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("BodyBlendToolParametersSection", "Parameters")) .Visibility(this, &SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(LOCTEXT("ManipulatorSize", "Manipulator Size"), SizeProperty, ManipulatorProperties, ManipulatorPropertiesDefault) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowManipulatorsProperty->GetDisplayNameText(), ShowManipulatorsProperty, BlendToolProperties, BlendToolPropertiesDefault) ] ]
```

<a id="sym-492042"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateHeadParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 349 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateHeadParametersViewSection()
```

AST · строки 349–427

```
351 Объявляет — const UMetaHumanCharacterEditorMeshEditingTool* MeshTool = Cast<UMetaHumanCharacterEditorMeshEditingTool>(Tool);
352 Объявляет — const UMetaHumanCharacterEditorFaceTool* FaceTool = Cast<UMetaHumanCharacterEditorFaceTool>(Tool);
353 Если (!IsValid(MeshTool) || !IsValid(FaceTool))
355   Возвращает SNullWidget::NullWidget
358 Объявляет — UMetaHumanCharacterEditorMeshEditingToolProperties* ManipulatorProperties = Cast<UMetaHumanCharacterEditorMeshEditingToolProperties>(MeshTool->GetMeshEditingToolProperties());
359 Объявляет — UMetaHumanCharacterEditorHeadAndBodyParameterProperties* HeadParameterProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>(FaceTool->GetHeadAndBodyParameterProperties());
360 Объявляет — UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(GetToolProperties());
361 Если (!IsValid(ManipulatorProperties) || !HeadParameterProperties || !IsValid(BlendToolProperties))
363   Возвращает SNullWidget::NullWidget
366 Объявляет — FProperty* SymmetricProperty = UMetaHumanCharacterEditorMeshEditingToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshEditingToolProperties, bSymmetricModeling));
367 Объявляет — FProperty* FaceBlendOptionsProperty = UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties, FaceBlendOptions));
368 Объявляет — FProperty* DeltaProperty = UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyParameterProperties, FaceDelta));
369 Объявляет — FProperty* HeadScaleProperty = UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyParameterProperties, HeadScale));
371 Объявляет — const void* BlendToolPropertiesDefault = BlendToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>();
372 Объявляет — const void* ManipulatorPropertiesDefault = ManipulatorProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshEditingToolProperties>();
373 Объявляет — const void* HeadParameterPropertiesDefault = HeadParameterProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>();
375 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox);
377 Операция — ContentBox->AddSlot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyComboBoxWidget<EBlendOptions>(FaceBlendOptionsProperty->GetDisplayNameText(), BlendToolProperties->FaceBlendOptions, FaceBlendOptionsProperty, BlendToolProperties, BlendToolPropertiesDefault) ]
385 Операция — ContentBox->AddSlot() .AutoHeight() [ CreatePropertyCheckBoxWidget(SymmetricProperty->GetDisplayNameText(), SymmetricProperty, ManipulatorProperties, ManipulatorPropertiesDefault) ]
391 Операция — ContentBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(LOCTEXT("FaceDelta", "Delta"), DeltaProperty, HeadParameterProperties, HeadParameterPropertiesDefault) ]
397 Операция — ContentBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(HeadScaleProperty->GetDisplayNameText(), HeadScaleProperty, HeadParameterProperties, HeadParameterPropertiesDefault) ]
403 Операция — ContentBox->AddSlot() .Padding(4.f, 6.f, 4.f, 4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorBlendToolView::OnResetNeckButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("BodyViewResetFaceNeckToolTip", "Reverts the neck region and aligns it to the body.")) [ SNew(STextBlock) .Text(LOCTEXT("BodyViewResetFaceNeck", "Align Neck to Body")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
420 Возвращает SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("BodyBlendToolHeadParametersSection", "Head Blend Settings")) .Content() [ ContentBox ]
```

<a id="sym-492043"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateBodyParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 429 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateBodyParametersViewSection()
```

AST · строки 429–472

```
431 Объявляет — const UMetaHumanCharacterEditorHeadAndBodyBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendTool>(Tool);
432 Если (!IsValid(BlendTool))
434   Возвращает SNullWidget::NullWidget
437 Объявляет — UMetaHumanCharacterEditorHeadAndBodyParameterProperties* BodyParameterProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>(BlendTool->GetHeadAndBodyParameterProperties());
438 Объявляет — UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(GetToolProperties());
439 Если (!IsValid(BodyParameterProperties) || !IsValid(BlendToolProperties))
441   Возвращает SNullWidget::NullWidget
444 Объявляет — FProperty* BlendOptionsProperty = UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties, BodyBlendOptions));
445 Объявляет — FProperty* GlobalDeltaProperty = UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyParameterProperties, BodyDelta));
447 Объявляет — const void* BlendToolPropertiesDefault = BlendToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>();
448 Объявляет — const void* BodyParameterPropertiesDefault = BodyParameterProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>();
450 Возвращает SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("BodyBlendToolBodyParametersSection", "Body Blend Settings")) .Visibility(this, &SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyComboBoxWidget<EBodyBlendOptions>(BlendOptionsProperty->GetDisplayNameText(), BlendToolProperties->BodyBlendOptions, BlendOptionsProperty, BlendToolProperties, BlendToolPropertiesDefault) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(LOCTEXT("BodyDelta", "Delta"), GlobalDeltaProperty, BodyParameterProperties, BodyParameterPropertiesDefault) ] ]
```

<a id="sym-492044"></a>

## SMetaHumanCharacterEditorBlendToolView::OnPostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 474 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnPostEditChangeProperty(FProperty * Property,bool bIsInteractive)
```

AST · строки 474–499

```
479 Если (const UMetaHumanCharacterEditorFaceTool* FaceTool = Cast<UMetaHumanCharacterEditorFaceTool>(Tool))
481   Если (UMetaHumanCharacterEditorHeadAndBodyParameterProperties* HeadAndBodyParams = FaceTool->GetHeadAndBodyParameterProperties())
483     Если (Property && Property->GetOwnerClass() == UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass())
485       Объявляет — const EPropertyChangeType::Type ChangeType = bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet;
486       Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, ChangeType);
487       Вызывает HeadAndBodyParams->PostEditChangeProperty(PropertyChangedEvent)
489       Если (!bIsInteractive && PropertyChangeTransaction.IsValid())
491         Вызывает PropertyChangeTransaction.Reset()
493       Завершает вызов без значения
498 Вызывает Super::OnPostEditChangeProperty(Property, bIsInteractive)
```

<a id="sym-492045"></a>

## SMetaHumanCharacterEditorBlendToolView::OnFilterAddAssetDataToAssetView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 501 · function

```
bool SMetaHumanCharacterEditorBlendToolView::OnFilterAddAssetDataToAssetView(const FAssetData & AssetData) const
```

AST · строки 501–508

```
504 Объявляет — FName FixedBodyTypePropertyName = GET_MEMBER_NAME_CHECKED(UMetaHumanCharacter, bFixedBodyType);
505 Объявляет — bool bFixedBodyType = false;
506 Вызывает AssetData.GetTagValue(FixedBodyTypePropertyName, bFixedBodyType)
507 Возвращает bFixedBodyType
```

<a id="sym-492046"></a>

## SMetaHumanCharacterEditorBlendToolView::OnOverrideItemThumbnailBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 510 · function

```
void SMetaHumanCharacterEditorBlendToolView::OnOverrideItemThumbnailBrush(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 510–521

```
512 Если (!Item.IsValid())
514   Завершает вызов без значения
517 Если (UTexture2D* Texture = SMetaHumanCharacterEditorAssetViewsPanel::LoadThumbnailAsTextureFromAssetData(Item->AssetData, Item->ThumbnailType))
519   Записывает в Item->ThumbnailImageOverride значение FDeferredCleanupSlateBrush::CreateBrush(Texture)
```

<a id="sym-492047"></a>

## SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 523 · function

```
EVisibility SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility() const
```

AST · строки 523–535

```
525 Объявляет — UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(GetToolProperties());
526 Если (IsValid(BlendToolProperties))
528   Если (!BlendToolProperties->IsFixedBodyType())
530     Возвращает EVisibility::Visible
534 Возвращает EVisibility::Collapsed
```

<a id="sym-492048"></a>

## SMetaHumanCharacterEditorBlendToolView::GetFixedBodyWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 537 · function

```
EVisibility SMetaHumanCharacterEditorBlendToolView::GetFixedBodyWarningVisibility() const
```

AST · строки 537–549

```
539 Объявляет — UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(GetToolProperties());
540 Если (IsValid(BlendToolProperties))
542   Если (BlendToolProperties->IsFixedBodyType())
544     Возвращает EVisibility::Visible
548 Возвращает EVisibility::Collapsed
```

<a id="sym-492049"></a>

## SMetaHumanCharacterEditorBlendToolView::OnPerformParametricFitButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 551 · function

```
FReply SMetaHumanCharacterEditorBlendToolView::OnPerformParametricFitButtonClicked() const
```

AST · строки 551–560

```
553 Объявляет — UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties* BlendToolProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendToolProperties>(GetToolProperties());
554 Если (IsValid(BlendToolProperties))
556   Вызывает BlendToolProperties->PerformParametricFit()
559 Возвращает FReply::Handled()
```

<a id="sym-492050"></a>

## SMetaHumanCharacterEditorBlendToolView::OnResetNeckButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.cpp, строка 562 · function

```
FReply SMetaHumanCharacterEditorBlendToolView::OnResetNeckButtonClicked() const
```

AST · строки 562–570

```
564 Если (UMetaHumanCharacterEditorHeadAndBodyBlendTool* BlendTool = Cast<UMetaHumanCharacterEditorHeadAndBodyBlendTool>(Tool))
566   Вызывает BlendTool->ResetFaceNeck()
569 Возвращает FReply::Handled()
```

<a id="sym-492051"></a>

## SMetaHumanCharacterEditorBlendToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 24 · function

```
SMetaHumanCharacterEditorBlendToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorBlendToolView)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-492052"></a>

## SMetaHumanCharacterEditorBlendToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 27 · prototype

```
SMetaHumanCharacterEditorBlendToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492053"></a>

## SMetaHumanCharacterEditorBlendToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 33 · prototype

```
const FName & SMetaHumanCharacterEditorBlendToolView::GetToolViewNameID() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492028)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492054"></a>

## SMetaHumanCharacterEditorBlendToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 34 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBlendToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492029)

<a id="sym-492055"></a>

## SMetaHumanCharacterEditorBlendToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 35 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492030)

<a id="sym-492056"></a>

## SMetaHumanCharacterEditorBlendToolView::OnPostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 36 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnPostEditChangeProperty(FProperty * Property,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0493.md#sym-492044)

<a id="sym-492057"></a>

## SMetaHumanCharacterEditorBlendToolView::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 40 · prototype

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorBlendToolView::GetAssetViewsPanelStatus() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492031)

Комментарий исходника

```
Gets the status parameters of the asset views panel.
```

<a id="sym-492058"></a>

## SMetaHumanCharacterEditorBlendToolView::SetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 43 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::SetAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

[Разбор связанной реализации](symbols-0493.md#sym-492032)

Комментарий исходника

```
Sets the status of the asset views panel according to the given parameters.
```

<a id="sym-492059"></a>

## SMetaHumanCharacterEditorBlendToolView::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 46 · prototype

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorBlendToolView::GetAssetViewsStatusArray() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492033)

Комментарий исходника

```
Gets an array with the status parameters of all the asset views in the panel.
```

<a id="sym-492060"></a>

## SMetaHumanCharacterEditorBlendToolView::SetAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 49 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::SetAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

[Разбор связанной реализации](symbols-0493.md#sym-492034)

Комментарий исходника

```
Sets the status of the asset views in the panel according to the given array.
```

<a id="sym-492061"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 52 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentSet(const FAssetData & InAssetData,int32 InItemIndex)
```

[Разбор связанной реализации](symbols-0493.md#sym-492035)

Комментарий исходника

```
Called when an item's content is set in the blend tool panel.
```

<a id="sym-492062"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 55 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemContentDeleted(int32 InItemIndex)
```

[Разбор связанной реализации](symbols-0493.md#sym-492036)

Комментарий исходника

```
Called when an item's content is deleted in the blend tool panel.
```

<a id="sym-492063"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemActivated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 58 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemActivated(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492037)

Комментарий исходника

```
Called when an item is double clicked in the presets of the blend tool panel.
```

<a id="sym-492064"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyHeadOnly

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 61 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyHeadOnly(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492038)

Комментарий исходника

```
Called when "Apply Head Only" is selected from an item's context menu in the blend tool panel.
```

<a id="sym-492065"></a>

## SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyBodyOnly

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 64 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnBlendToolItemApplyBodyOnly(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492039)

Комментарий исходника

```
Called when "Apply Body Only" is selected from an item's context menu in the blend tool panel.
```

<a id="sym-492066"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateBlendToolViewBlendPanelSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 68 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateBlendToolViewBlendPanelSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492040)

Комментарий исходника

```
Creates the section widget for showing the Presets properties.
```

<a id="sym-492067"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 71 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateParametersViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492041)

Комментарий исходника

```
Creates the parameters section (manipulator size).
```

<a id="sym-492068"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateHeadParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 74 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateHeadParametersViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492042)

Комментарий исходника

```
Creates the section widget for showing the head blend settings.
```

<a id="sym-492069"></a>

## SMetaHumanCharacterEditorBlendToolView::CreateBodyParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 77 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBlendToolView::CreateBodyParametersViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492043)

Комментарий исходника

```
Creates the section widget for showing the body blend settings.
```

<a id="sym-492070"></a>

## SMetaHumanCharacterEditorBlendToolView::OnFilterAddAssetDataToAssetView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 80 · prototype

```
bool SMetaHumanCharacterEditorBlendToolView::OnFilterAddAssetDataToAssetView(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492045)

Комментарий исходника

```
Called to filter assets added to the asset view, e.g. to exclude fixed body types.
```

<a id="sym-492071"></a>

## SMetaHumanCharacterEditorBlendToolView::OnOverrideItemThumbnailBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 83 · prototype

```
void SMetaHumanCharacterEditorBlendToolView::OnOverrideItemThumbnailBrush(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492046)

Комментарий исходника

```
Called to override the item thumbnail brush.
```

<a id="sym-492072"></a>

## SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 86 · prototype

```
EVisibility SMetaHumanCharacterEditorBlendToolView::GetBlendSubToolVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492047)

Комментарий исходника

```
Gets the visibility for this tool.
```

<a id="sym-492073"></a>

## SMetaHumanCharacterEditorBlendToolView::GetFixedBodyWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 89 · prototype

```
EVisibility SMetaHumanCharacterEditorBlendToolView::GetFixedBodyWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492048)

Комментарий исходника

```
Gets the visibility for the fixed body warning.
```

<a id="sym-492074"></a>

## SMetaHumanCharacterEditorBlendToolView::OnPerformParametricFitButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 92 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolView::OnPerformParametricFitButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492049)

Комментарий исходника

```
Perform parameteric fit for fixed body types
```

<a id="sym-492075"></a>

## SMetaHumanCharacterEditorBlendToolView::OnResetNeckButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBlendToolView.h, строка 95 · prototype

```
FReply SMetaHumanCharacterEditorBlendToolView::OnResetNeckButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492050)

Комментарий исходника

```
Revert the neck region of the head based on the body
```

<a id="sym-492076"></a>

## SMetaHumanCharacterEditorBodyModelToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 17 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorToolWithSubTools * InTool)
```

AST · строки 17–21

```
19 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
20 Записывает в bOptionalMetaHumanContentInstalled значение FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled()
```

<a id="sym-492077"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 23 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBodyModelToolView::GetToolProperties() const
```

AST · строки 23–41

```
25 Объявляет — TArray<UObject*> ToolProperties;
26 Объявляет — const UMetaHumanCharacterEditorBodyModelTool* BodyModelTool = Cast<UMetaHumanCharacterEditorBodyModelTool>(Tool);
28 Объявляет — constexpr bool bOnlyEnabled = true;
29 Если (IsValid(BodyModelTool))
31   Записывает в ToolProperties значение BodyModelTool->GetToolProperties(bOnlyEnabled)
34 Объявляет — UObject* const* SubToolProperties = Algo::FindByPredicate(ToolProperties, [](UObject* ToolProperty) { return IsValid(Cast<UMetaHumanCharacterBodyModelSubToolBase>(ToolProperty)); });
40 Возвращает SubToolProperties ? Cast<UInteractiveToolPropertySet>(*SubToolProperties) : nullptr
```

<a id="sym-492078"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetToolProperties::__anonb24e2f480102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 36 · function

```
SMetaHumanCharacterEditorBodyModelToolView::GetToolProperties::__anonb24e2f480102(UObject* ToolProperty)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает IsValid(Cast<UMetaHumanCharacterBodyModelSubToolBase>(ToolProperty))
```

<a id="sym-492079"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 43 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeToolView()
```

AST · строки 43–88

```
45 Если (ToolViewScrollBox.IsValid())
47   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ParametricSubToolView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolViewVisibility) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ParametricFixedWarningView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolFixedWarningVisibility) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FixedCompatibilitySubToolView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolViewVisibility) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FixedCompatibilityWarningView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolWarningVisibility) ] ]
81   Вызывает MakeParametricSubToolView()
82   Вызывает MakeParametricFixedWarningView()
83   Вызывает MakeFixedCompatibilitySubToolView()
84   Вызывает MakeFixedCompatibilityWarningView()
86   Вызывает Tool.Pin()->OnPropertySetsModified.AddSP(this, &SMetaHumanCharacterEditorBodyModelToolView::OnPropertySetsModified)
```

<a id="sym-492080"></a>

## SMetaHumanCharacterEditorBodyModelToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 90 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 90–93

```
92 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492081"></a>

## SMetaHumanCharacterEditorBodyModelToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 95 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 95–99

```
97 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
98 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492082"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetParametricProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 101 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBodyModelToolView::GetParametricProperties() const
```

AST · строки 101–111

```
103 Объявляет — UMetaHumanCharacterParametricBodyProperties* ParametricToolProperties = nullptr;
104 Если (Tool.IsValid())
106   Объявляет — constexpr bool bOnlyEnabled = false;
107   Вызывает Tool->GetToolProperties(bOnlyEnabled).FindItemByClass<UMetaHumanCharacterParametricBodyProperties>(&ParametricToolProperties)
110 Возвращает ParametricToolProperties
```

<a id="sym-492083"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilityProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 113 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilityProperties() const
```

AST · строки 113–123

```
115 Объявляет — UMetaHumanCharacterFixedCompatibilityBodyProperties* FixedCompatibilityToolProperties = nullptr;
116 Если (Tool.IsValid())
118   Объявляет — constexpr bool bOnlyEnabled = false;
119   Вызывает Tool->GetToolProperties(bOnlyEnabled).FindItemByClass<UMetaHumanCharacterFixedCompatibilityBodyProperties>(&FixedCompatibilityToolProperties)
122 Возвращает FixedCompatibilityToolProperties
```

<a id="sym-492084"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeParametricSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 125 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeParametricSubToolView()
```

AST · строки 125–142

```
127 Если (ParametricSubToolView.IsValid())
129   Операция — ParametricSubToolView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateParametricSubToolViewSection() ] ]
```

<a id="sym-492085"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeParametricFixedWarningView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 144 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeParametricFixedWarningView()
```

AST · строки 144–189

```
146 Если (ParametricFixedWarningView.IsValid())
148   Операция — ParametricFixedWarningView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SWarningOrErrorBox) .AutoWrapText(false) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("MetaHumanBodyParametricFixedWarning", "This Asset uses a Fixed Body type, Fixed Body types can't\n" "be modified or used for modelling without fitting them first to\n" "the Parametric Model. This is an approximation and can\n" "result in some visual differences.")) ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FixedBodyTypeLabel", "Fixed Body Type")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) [ SNew(SButton) .OnClicked(this, &SMetaHumanCharacterEditorBodyModelToolView::OnPerformParametricFitButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PerformParametricFit", "Perform Parametric Fit")) ] ] ] ] ]
```

<a id="sym-492086"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilitySubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 191 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilitySubToolView()
```

AST · строки 191–208

```
193 Если (FixedCompatibilitySubToolView.IsValid())
195   Операция — FixedCompatibilitySubToolView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateFixedCompatibilitySubToolViewSection() ] ]
```

<a id="sym-492087"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilityWarningView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 210 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilityWarningView()
```

AST · строки 210–232

```
212 Если (FixedCompatibilityWarningView.IsValid())
214   Операция — FixedCompatibilityWarningView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SWarningOrErrorBox) .AutoWrapText(false) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("MetaHumanBodyFixedCompatibilityWarning", "Fixed (Compatibility) body types require\n" "MetaHuman: Optional Content to be installed. Please install Optional\n" "Content to use Fixed (Compatibility) bodies.")) ] ]
```

<a id="sym-492088"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateParametricSubToolViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 235 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBodyModelToolView::CreateParametricSubToolViewSection()
```

AST · строки 235–441

```
237 Объявляет — const UMetaHumanCharacterEditorBodyModelTool* BodyModelTool = Cast<UMetaHumanCharacterEditorBodyModelTool>(Tool);
238 Объявляет — UMetaHumanCharacterEditorHeadAndBodyParameterProperties* BodyParameterProperties = BodyModelTool ? BodyModelTool->BodyParameterProperties.Get() : nullptr;
239 Объявляет — UMetaHumanCharacterParametricBodyProperties* ParametricBodyProperties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetToolProperties());
240 Если (!BodyParameterProperties || !ParametricBodyProperties)
242   Возвращает SNullWidget::NullWidget
245 Объявляет — FProperty* ShowMeasurementsProperty = UMetaHumanCharacterParametricBodyProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterParametricBodyProperties, bShowMeasurements));
246 Объявляет — FProperty* ScaleMeasurementRangesWithHeightProperty = UMetaHumanCharacterParametricBodyProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterParametricBodyProperties, bScaleRangesByHeight));
247 Объявляет — FProperty* UnlockBodyRangesProperty = UMetaHumanCharacterParametricBodyProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterParametricBodyProperties, bUnlockBodyRanges));
248 Объявляет — FProperty* ParametersRangeMultiplierProperty = UMetaHumanCharacterParametricBodyProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterParametricBodyProperties, ParametersRangeMultiplier));
249 Объявляет — FProperty* DeltaProperty = UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyParameterProperties, BodyDelta));
251 Объявляет — const void* ParametricBodyPropertiesDefault = ParametricBodyProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterParametricBodyProperties>();
252 Объявляет — const void* BodyParameterPropertiesDefault = BodyParameterProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>();
254 Объявляет — TSharedRef<SWidget> ParametersRangeMultiplierWidget = CreatePropertySpinBoxWidget(ParametersRangeMultiplierProperty->GetDisplayNameText(), ParametersRangeMultiplierProperty, ParametricBodyProperties, ParametricBodyPropertiesDefault);
255 Вызывает ParametersRangeMultiplierWidget->SetEnabled(TAttribute<bool>::CreateLambda([ParametricBodyProperties]() { return ParametricBodyProperties && ParametricBodyProperties->bUnlockBodyRanges; }))
260 Объявляет — const TArray<FName> GlobalConstraintsNames = { TEXT("Masculine/Feminine"), TEXT("Muscularity"), TEXT("Fat"), TEXT("Height") };
268 Объявляет — const TArray<FName> UpperTorsoConstraintsNames = { TEXT("Across Shoulder"), TEXT("Shoulder to Apex"), TEXT("Front Interscye Length"), TEXT("Chest"), TEXT("Bust Span"), TEXT("Underbust"), TEXT("Neck to Waist") };
279 Объявляет — const TArray<FName> LowerTorsoConstraintsNames = { TEXT("Waist"), TEXT("High Hip"), TEXT("Hip") };
286 Объявляет — const TArray<FName> NeckConstraintsNames = { TEXT("Neck"), TEXT("Neck Base"), TEXT("Neck Length") };
293 Объявляет — const TArray<FName> ArmsConstraintsNames = { TEXT("Upper Arm Length"), TEXT("Lower Arm Length"), TEXT("Forearm"), TEXT("Bicep"), TEXT("Elbow"), TEXT("Wrist"), TEXT("Hand Circumference") };
304 Объявляет — const TArray<FName> LegsConstraintsNames = { TEXT("Inseam"), TEXT("Thigh"), TEXT("Knee"), TEXT("Calf") };
312 Объявляет — const TArray<FName> DiagnosticsConstraintsNames = { TEXT("Shoulder Height"), TEXT("Rise") };
318 Объявляет — const TSharedRef<SWidget> ParametricConstraintsWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelGlobal", "Global"), GlobalConstraintsNames) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelUpperTorso", "Upper Torso"), UpperTorsoConstraintsNames) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelLowerTorso", "Lower Torso"), LowerTorsoConstraintsNames) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelNeck", "Neck"), NeckConstraintsNames) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelArms", "Arms"), ArmsConstraintsNames) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelLegs", "Legs"), LegsConstraintsNames) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ CreateParametricConstraintsPanel(LOCTEXT("ConstraintGroupLabelDiagnostics", "Diagnostics"), DiagnosticsConstraintsNames, /* bDisagnosticsView */ true) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ParametricBodyParameters", "Body Parameters")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ CreatePropertyCheckBoxWidget(ShowMeasurementsProperty->GetDisplayNameText(), ShowMeasurementsProperty, ParametricBodyProperties, ParametricBodyPropertiesDefault) ] + SVerticalBox::Slot() [ CreatePropertyCheckBoxWidget(ScaleMeasurementRangesWithHeightProperty->GetDisplayNameText(), ScaleMeasurementRangesWithHeightProperty, ParametricBodyProperties, ParametricBodyPropertiesDefault) ] + SVerticalBox::Slot() [ CreatePropertyCheckBoxWidget(UnlockBodyRangesProperty->GetDisplayNameText(), UnlockBodyRangesProperty, ParametricBodyProperties, ParametricBodyPropertiesDefault) ] + SVerticalBox::Slot() [ ParametersRangeMultiplierWidget ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(DeltaProperty->GetDisplayNameText(), DeltaProperty, BodyParameterProperties, BodyParameterPropertiesDefault) ] + SVerticalBox::Slot() .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorBodyModelToolView::OnResetButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ResetParametricBody", "Reset Body")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ];
440 Возвращает ParametricConstraintsWidget
```

<a id="sym-492089"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateParametricSubToolViewSection::__anonb24e2f480202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 256 · function

```
SMetaHumanCharacterEditorBodyModelToolView::CreateParametricSubToolViewSection::__anonb24e2f480202()
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — [ParametricBodyProperties]
257 Возвращает ParametricBodyProperties && ParametricBodyProperties->bUnlockBodyRanges
```

<a id="sym-492090"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateParametricConstraintsPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 443 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBodyModelToolView::CreateParametricConstraintsPanel(const FText & Label,const TArray<FName> & ConstraintNames,bool bDiagnosticsView)
```

AST · строки 443–455

```
445 Объявляет — UMetaHumanCharacterParametricBodyProperties* ParametricBodyProperties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetParametricProperties());
446 Объявляет — TArray<FMetaHumanCharacterBodyConstraintItemPtr> Constraints = ParametricBodyProperties->GetConstraintItems(ConstraintNames);
448 Возвращает SNew(SMetaHumanCharacterEditorParametricConstraintsPanel) .Label(Label) .ListItemsSource(&Constraints) .OnBeginConstraintEditing(this, &SMetaHumanCharacterEditorBodyModelToolView::OnBeginConstraintEditing) .OnConstraintsChanged(this, &SMetaHumanCharacterEditorBodyModelToolView::OnParametricConstraintsChanged) .DiagnosticsView(bDiagnosticsView)
```

<a id="sym-492091"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnBeginConstraintEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 457 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::OnBeginConstraintEditing()
```

AST · строки 457–463

```
459 Если (UMetaHumanCharacterParametricBodyProperties* ParametricBodyProerties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetParametricProperties()))
461   Вызывает ParametricBodyProerties->OnBeginConstraintEditing()
```

<a id="sym-492092"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnParametricConstraintsChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 465 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::OnParametricConstraintsChanged(bool bInCommit)
```

AST · строки 465–471

```
467 Если (UMetaHumanCharacterParametricBodyProperties* ParametricBodyProerties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetParametricProperties()))
469   Вызывает ParametricBodyProerties->OnConstraintItemsChanged(bInCommit)
```

<a id="sym-492093"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnResetButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 473 · function

```
FReply SMetaHumanCharacterEditorBodyModelToolView::OnResetButtonClicked() const
```

AST · строки 473–480

```
475 Если (UMetaHumanCharacterParametricBodyProperties* ParametricBodyProerties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetParametricProperties()))
477   Вызывает ParametricBodyProerties->ResetConstraints()
479 Возвращает FReply::Handled()
```

<a id="sym-492094"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnPerformParametricFitButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 482 · function

```
FReply SMetaHumanCharacterEditorBodyModelToolView::OnPerformParametricFitButtonClicked() const
```

AST · строки 482–489

```
484 Если (UMetaHumanCharacterParametricBodyProperties* ParametricBodyProerties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetParametricProperties()))
486   Вызывает ParametricBodyProerties->PerformParametricFit()
488 Возвращает FReply::Handled()
```

<a id="sym-492095"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateFixedCompatibilitySubToolViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 491 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBodyModelToolView::CreateFixedCompatibilitySubToolViewSection()
```

AST · строки 491–511

```
493 Объявляет — UMetaHumanCharacterFixedCompatibilityBodyProperties* FixedCompatibilityBodyProperties = Cast<UMetaHumanCharacterFixedCompatibilityBodyProperties>(GetFixedCompatibilityProperties());
494 Объявляет — FProperty* BodyTypeProperty = UMetaHumanCharacterFixedCompatibilityBodyProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterFixedCompatibilityBodyProperties, MetaHumanBodyType));
496 Объявляет — void* FixedProperties = IsValid(FixedCompatibilityBodyProperties) ? FixedCompatibilityBodyProperties : nullptr;
497 Если (!FixedProperties)
499   Возвращает SNullWidget::NullWidget
502 Возвращает SAssignNew(FixedCompatibilityPanel, SMetaHumanCharacterEditorFixedCompatibilityPanel) .FixedCompatabilityProperties(FixedCompatibilityBodyProperties) .OnSelectionChanged_Lambda([this](uint8 InMetaHumanBodyType) { UMetaHumanCharacterFixedCompatibilityBodyProperties* FixedCompatibilityBodyProperties = Cast<UMetaHumanCharacterFixedCompatibilityBodyProperties>(GetFixedCompatibilityProperties()); FixedCompatibilityBodyProperties->MetaHumanBodyType = static_cast<EMetaHumanBodyType>(InMetaHumanBodyType); FixedCompatibilityBodyProperties->OnMetaHumanBodyTypeChanged(); })
```

<a id="sym-492096"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateFixedCompatibilitySubToolViewSection::__anonb24e2f480302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 506 · function

```
SMetaHumanCharacterEditorBodyModelToolView::CreateFixedCompatibilitySubToolViewSection::__anonb24e2f480302(uint8 InMetaHumanBodyType)
```

Лямбда AST · строки 506–510

```
505 Захват лямбды — [this]
507 Объявляет — UMetaHumanCharacterFixedCompatibilityBodyProperties* FixedCompatibilityBodyProperties = Cast<UMetaHumanCharacterFixedCompatibilityBodyProperties>(GetFixedCompatibilityProperties());
508 Записывает в FixedCompatibilityBodyProperties->MetaHumanBodyType значение static_cast<EMetaHumanBodyType>(InMetaHumanBodyType)
509 Вызывает FixedCompatibilityBodyProperties->OnMetaHumanBodyTypeChanged()
```

<a id="sym-492097"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnPropertySetsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 513 · function

```
void SMetaHumanCharacterEditorBodyModelToolView::OnPropertySetsModified()
```

AST · строки 513–538

```
515 Объявляет — UMetaHumanCharacterBodyModelSubToolBase* EnabledSubToolProperties = Cast<UMetaHumanCharacterBodyModelSubToolBase>(GetToolProperties());
516 Если (EnabledSubToolProperties)
518   Объявляет — UMetaHumanCharacterEditorBodyModelTool* BodyModelTool = Cast<UMetaHumanCharacterEditorBodyModelTool>(Tool);
519   Если (BodyModelTool)
521     Вызывает BodyModelTool->SetEnabledSubTool(EnabledSubToolProperties, true)
523     Объявляет — TArray<UObject*> AllSubToolProperties = Tool->GetToolProperties(false);
524     Цикл — for (int32 Ind = 0; Ind < AllSubToolProperties.Num(); ++Ind)
526       Если (AllSubToolProperties[Ind] != EnabledSubToolProperties)
528         Объявляет — UMetaHumanCharacterBodyModelSubToolBase* SubTool = Cast<UMetaHumanCharacterBodyModelSubToolBase>(AllSubToolProperties[Ind]);
529         Если (SubTool)
531           Вызывает BodyModelTool->SetEnabledSubTool(SubTool, false)
532           Вызывает FixedCompatibilityPanel->UpdateItemListFromProperties()
```

<a id="sym-492098"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 540 · function

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolViewVisibility() const
```

AST · строки 540–552

```
542 Объявляет — UMetaHumanCharacterParametricBodyProperties* ParametricBodyProperties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetToolProperties());
543 Если (IsValid(ParametricBodyProperties))
545   Если (!ParametricBodyProperties->IsFixedBodyType())
547     Возвращает EVisibility::Visible
551 Возвращает EVisibility::Collapsed
```

<a id="sym-492099"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolFixedWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 554 · function

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolFixedWarningVisibility() const
```

AST · строки 554–566

```
556 Объявляет — UMetaHumanCharacterParametricBodyProperties* ParametricBodyProperties = Cast<UMetaHumanCharacterParametricBodyProperties>(GetToolProperties());
557 Если (IsValid(ParametricBodyProperties))
559   Если (ParametricBodyProperties->IsFixedBodyType())
561     Возвращает EVisibility::Visible
565 Возвращает EVisibility::Collapsed
```

<a id="sym-492100"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 568 · function

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolViewVisibility() const
```

AST · строки 568–572

```
570 Объявляет — const bool bIsVisible = IsValid(Cast<UMetaHumanCharacterFixedCompatibilityBodyProperties>(GetToolProperties()));
571 Возвращает (bIsVisible && bOptionalMetaHumanContentInstalled) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492101"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.cpp, строка 574 · function

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolWarningVisibility() const
```

AST · строки 574–578

```
576 Объявляет — const bool bIsVisible = IsValid(Cast<UMetaHumanCharacterFixedCompatibilityBodyProperties>(GetToolProperties()));
577 Возвращает (bIsVisible && !bOptionalMetaHumanContentInstalled) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492102"></a>

## SMetaHumanCharacterEditorBodyModelToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 19 · function

```
SMetaHumanCharacterEditorBodyModelToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorToolView)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-492103"></a>

## SMetaHumanCharacterEditorBodyModelToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 22 · prototype

```
SMetaHumanCharacterEditorBodyModelToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492104"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 29 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBodyModelToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492077)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492105"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 30 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492079)

<a id="sym-492106"></a>

## SMetaHumanCharacterEditorBodyModelToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 34 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492080)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492107"></a>

## SMetaHumanCharacterEditorBodyModelToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 35 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492081)

<a id="sym-492108"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetParametricProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 40 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBodyModelToolView::GetParametricProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492082)

Комментарий исходника

```
Gets the body model parametric subtool properties.
```

<a id="sym-492109"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilityProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 43 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilityProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492083)

Комментарий исходника

```
Gets the body model fixed compatibility subtool properties.
```

<a id="sym-492110"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeParametricSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 46 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeParametricSubToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492084)

Комментарий исходника

```
Makes the parametric subtool view.
```

<a id="sym-492111"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeParametricFixedWarningView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 49 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeParametricFixedWarningView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492085)

Комментарий исходника

```
Makes the parametric subtool warning view.
```

<a id="sym-492112"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilitySubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 52 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilitySubToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492086)

Комментарий исходника

```
Makes the fixed compatibility subtool view.
```

<a id="sym-492113"></a>

## SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilityWarningView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 55 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::MakeFixedCompatibilityWarningView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492087)

Комментарий исходника

```
Makes the fixed compatibility subtool warning view.
```

<a id="sym-492114"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnPropertySetsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 58 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::OnPropertySetsModified()
```

[Разбор связанной реализации](symbols-0493.md#sym-492097)

Комментарий исходника

```
Called when the property set of this tool has been modified.
```

<a id="sym-492115"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateParametricSubToolViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 61 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBodyModelToolView::CreateParametricSubToolViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492088)

Комментарий исходника

```
Creates the section widget for showing the body parametric properties.
```

<a id="sym-492116"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateParametricConstraintsPanel

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 64 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBodyModelToolView::CreateParametricConstraintsPanel(const FText & Label,const TArray<FName> & ConstraintNames,bool bDiagnosticsView=false)
```

[Разбор связанной реализации](symbols-0493.md#sym-492090)

Комментарий исходника

```
Creates the panel widget for an array of constraint names.
```

<a id="sym-492117"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnBeginConstraintEditing

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 71 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::OnBeginConstraintEditing()
```

[Разбор связанной реализации](symbols-0493.md#sym-492091)

Комментарий исходника

```
Called when the user starts dragging a constraint slider. 

When they release the slider, OnParametricConstraintsChanged will be called with bInCommit = true.
```

<a id="sym-492118"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnParametricConstraintsChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 74 · prototype

```
void SMetaHumanCharacterEditorBodyModelToolView::OnParametricConstraintsChanged(bool bInCommit)
```

[Разбор связанной реализации](symbols-0493.md#sym-492092)

Комментарий исходника

```
On parametric constraints changed
```

<a id="sym-492119"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnResetButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 77 · prototype

```
FReply SMetaHumanCharacterEditorBodyModelToolView::OnResetButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492093)

Комментарий исходника

```
On reset parametric clicked
```

<a id="sym-492120"></a>

## SMetaHumanCharacterEditorBodyModelToolView::OnPerformParametricFitButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 80 · prototype

```
FReply SMetaHumanCharacterEditorBodyModelToolView::OnPerformParametricFitButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492094)

Комментарий исходника

```
On perform parametric fit clicked
```

<a id="sym-492121"></a>

## SMetaHumanCharacterEditorBodyModelToolView::CreateFixedCompatibilitySubToolViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 83 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorBodyModelToolView::CreateFixedCompatibilitySubToolViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492095)

Комментарий исходника

```
Creates the section widget for showing the fixed compatibility properties.
```

<a id="sym-492122"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 86 · prototype

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolViewVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492098)

Комментарий исходника

```
Gets the visibility for the parametric subtool view.
```

<a id="sym-492123"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolFixedWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 89 · prototype

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetParametricSubToolFixedWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492099)

Комментарий исходника

```
Gets the visibility for the parametric fixed warning.
```

<a id="sym-492124"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 92 · prototype

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolViewVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492100)

Комментарий исходника

```
Gets the visibility for the fixed compatibility subtool view.
```

<a id="sym-492125"></a>

## SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorBodyModelToolView.h, строка 95 · prototype

```
EVisibility SMetaHumanCharacterEditorBodyModelToolView::GetFixedCompatibilitySubToolWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492101)

Комментарий исходника

```
Gets the visibility for the fixed compatibility warning about no optional content.
```

<a id="sym-492126"></a>

## UE::MetaHuman::Private::SlotSupportsType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 31 · function

```
bool UE::MetaHuman::Private::SlotSupportsType(TObjectPtr<UMetaHumanCollection> Collection,const FName & InSlotName)
```

AST · строки 31–42

```
33 Если (const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline())
35   Если (const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = EditorPipeline->GetSpecification()->SlotEditorData.Find(InSlotName))
37     Возвращает SlotEditorEntry->SupportsAssetType(T::StaticClass())
41 Возвращает false
```

<a id="sym-492127"></a>

## SMetaHumanCharacterEditorCostumeToolView::~SMetaHumanCharacterEditorCostumeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 45 · function

```
SMetaHumanCharacterEditorCostumeToolView::~SMetaHumanCharacterEditorCostumeToolView()
```

AST · строки 45–51

```
47 Если (FCoreUObjectDelegates::OnObjectPropertyChanged.IsBoundToObject(this))
49   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-492128"></a>

## SMetaHumanCharacterEditorCostumeToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 53 · function

```
void SMetaHumanCharacterEditorCostumeToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorCostumeTool * InTool)
```

AST · строки 53–56

```
55 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492129"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 58 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorCostumeToolView::GetToolProperties() const
```

AST · строки 58–62

```
60 Объявляет — const UMetaHumanCharacterEditorCostumeTool* CostumeTool = Cast<UMetaHumanCharacterEditorCostumeTool>(Tool);
61 Возвращает IsValid(CostumeTool) ? CostumeTool->GetCostumeToolProperties() : nullptr
```

<a id="sym-492130"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 64 · function

```
void SMetaHumanCharacterEditorCostumeToolView::MakeToolView()
```

AST · строки 64–107

```
66 Если (ToolViewScrollBox.IsValid())
68   Вызывает ToolViewScrollBox->ClearChildren()
70   Операция — ToolViewScrollBox->AddSlot() .Padding(0.f, 4.f) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateCostumeToolViewWarningSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateCostumeToolViewGroomsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateCostumeToolViewOutfitClothingSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateCostumeToolViewSkeletalMeshSection() ] ]
106 Вызывает MakeCostumeItemsBoxes()
```

<a id="sym-492131"></a>

## SMetaHumanCharacterEditorCostumeToolView::PostUndo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 109 · function

```
void SMetaHumanCharacterEditorCostumeToolView::PostUndo(bool bSuccess)
```

AST · строки 109–115

```
111 Если (bSuccess)
113   Вызывает Refresh()
```

<a id="sym-492132"></a>

## SMetaHumanCharacterEditorCostumeToolView::PostRedo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 117 · function

```
void SMetaHumanCharacterEditorCostumeToolView::PostRedo(bool bSuccess)
```

AST · строки 117–123

```
119 Если (bSuccess)
121   Вызывает Refresh()
```

<a id="sym-492133"></a>

## SMetaHumanCharacterEditorCostumeToolView::Refresh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 125 · function

```
void SMetaHumanCharacterEditorCostumeToolView::Refresh()
```

AST · строки 125–145

```
127 Если (UMetaHumanCharacterEditorCostumeTool* CostumeTool = Cast<UMetaHumanCharacterEditorCostumeTool>(Tool))
129   Вызывает CostumeTool->UpdateCostumeItems()
132   Если (UMetaHumanCharacterEditorCostumeToolProperties* CostumeToolProperties = CostumeTool->GetCostumeToolProperties())
134     Объявляет — TNotNull<UMetaHumanInstance*> Instance = CostumeToolProperties->Collection->GetMutableDefaultInstance();
135     Объявляет — const TMap<FMetaHumanPaletteItemPath, FInstancedPropertyBag>& OverridenParams = Instance->GetOverriddenInstanceParameters();
137     Перебор — for (const TPair<FMetaHumanPaletteItemPath, FInstancedPropertyBag>& ParamIt : OverridenParams)
139       Вызывает Instance->OverrideInstanceParameters(ParamIt.Key, ParamIt.Value)
143   Вызывает MakeToolView()
```

<a id="sym-492134"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewWarningSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 147 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewWarningSection()
```

AST · строки 147–161

```
149 Объявляет — const TSharedRef<SWidget> WarningSectionWidget = SNew(SBox) .Padding(4.f) [ SNew(SWarningOrErrorBox) .AutoWrapText(true) .MessageStyle(EMessageStyle::Warning) .Visibility(this, &SMetaHumanCharacterEditorCostumeToolView::GetWarningVisibility) .Message(LOCTEXT("CostumeToolViewWarningMessage", "No items available. Please, select items from the Wardrobe to enable Costume editing.")) ];
160 Возвращает WarningSectionWidget
```

<a id="sym-492135"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewGroomsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 163 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewGroomsSection()
```

AST · строки 163–181

```
165 Объявляет — UMetaHumanCharacterEditorCostumeToolProperties* CostumeToolProperties = Cast<UMetaHumanCharacterEditorCostumeToolProperties>(GetToolProperties());
166 Если (!CostumeToolProperties)
168   Возвращает SNullWidget::NullWidget
171 Объявляет — const TSharedRef<SWidget> CostumeGroomsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("CostumeGroomsSectionLabel", "Grooms")) .Visibility(this, &SMetaHumanCharacterEditorCostumeToolView::GetGroomsBoxVisibility) .Content() [ SAssignNew(GroomsBox, SVerticalBox) ];
180 Возвращает CostumeGroomsSectionWidget
```

<a id="sym-492136"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewOutfitClothingSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 183 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewOutfitClothingSection()
```

AST · строки 183–201

```
185 Объявляет — UMetaHumanCharacterEditorCostumeToolProperties* CostumeToolProperties = Cast<UMetaHumanCharacterEditorCostumeToolProperties>(GetToolProperties());
186 Если (!CostumeToolProperties)
188   Возвращает SNullWidget::NullWidget
191 Объявляет — const TSharedRef<SWidget> CostumeOutfitClothingSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("CostumeOutfitClothingSectionLabel", "Outfit Clothing")) .Visibility(this, &SMetaHumanCharacterEditorCostumeToolView::GetOutfitClothingBoxVisibility) .Content() [ SAssignNew(OutfitClothingBox, SVerticalBox) ];
200 Возвращает CostumeOutfitClothingSectionWidget
```

<a id="sym-492137"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewSkeletalMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 203 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewSkeletalMeshSection()
```

AST · строки 203–221

```
205 Объявляет — UMetaHumanCharacterEditorCostumeToolProperties* CostumeToolProperties = Cast<UMetaHumanCharacterEditorCostumeToolProperties>(GetToolProperties());
206 Если (!CostumeToolProperties)
208   Возвращает SNullWidget::NullWidget
211 Объявляет — const TSharedRef<SWidget> SkeletalMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("CostumeSkelMeshClothingSectionLabel", "Skeletal Mesh")) .Visibility(this, &SMetaHumanCharacterEditorCostumeToolView::GetSkeletalMeshBoxVisibility) .Content() [ SAssignNew(SkeletalMeshesBox, SVerticalBox) ];
220 Возвращает SkeletalMeshSectionWidget
```

<a id="sym-492138"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 223 · function

```
void SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes()
```

AST · строки 223–355

```
225 Объявляет — UMetaHumanCharacterEditorCostumeToolProperties* CostumeToolProperties = Cast<UMetaHumanCharacterEditorCostumeToolProperties>(GetToolProperties());
226 Если (!CostumeToolProperties || !GroomsBox.IsValid() || !OutfitClothingBox.IsValid())
228   Завершает вызов без значения
231 Объявляет — TArray<TObjectPtr<UMetaHumanCharacterEditorCostumeItem>>& CostumeItems = CostumeToolProperties->CostumeItems;
233 Объявляет — TMap<FName, TArray<UMetaHumanCharacterEditorCostumeItem*>> SlotNameToItemsMap;
234 Перебор — for (TObjectPtr<UMetaHumanCharacterEditorCostumeItem>& Item : CostumeItems)
236   Вызывает SlotNameToItemsMap.FindOrAdd(Item->SlotName).Add(Item)
239 Объявляет — const UMetaHumanCharacterEditorWardrobeSettings* WardrobeSettings = GetDefault<UMetaHumanCharacterEditorWardrobeSettings>();
240 Вызывает SlotNameToItemsMap.KeyStableSort([WardrobeSettings](const FName& ItemA, const FName& ItemB) { if (!WardrobeSettings) { return ItemA.LexicalLess(ItemB); } const int32 IndexA = WardrobeSettings->WardrobeSections.IndexOfByPredicate( [&ItemA](const FMetaHumanCharacterAssetsSection& Section) { return Section.SlotName == ItemA; }); const int32 IndexB = WardrobeSettings->WardrobeSections.IndexOfByPredicate( [&ItemB](const FMetaHumanCharacterAssetsSection& Section) { return Section.SlotName == ItemB; }); return (IndexA != INDEX_NONE && IndexB != INDEX_NONE) ? IndexA < IndexB : ItemA.LexicalLess(ItemB); })
261 Перебор — for (const TPair<FName, TArray<UMetaHumanCharacterEditorCostumeItem*>>& SlotNameToItems : SlotNameToItemsMap)
263   Объявляет — const FName& SlotName = SlotNameToItems.Key;
264   Объявляет — const TArray<UMetaHumanCharacterEditorCostumeItem*>& Items = SlotNameToItems.Value;
265   Если (SlotName == UE::MetaHuman::CharacterPipelineSlots::Character)
267     Переходит к следующей итерации — continue;
270   Объявляет — TSharedPtr<SVerticalBox> ItemsSlotBox = nullptr;
271   Перебор — for (UMetaHumanCharacterEditorCostumeItem* Item : Items)
273     Если (!Item || !Item->WardrobeItem.IsValid())
275       Переходит к следующей итерации — continue;
278     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
279     Объявляет — FDetailsViewArgs DetailsViewArgs;
280     Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
281     Записывает в DetailsViewArgs.bLockable значение false
282     Записывает в DetailsViewArgs.bAllowSearch значение false
283     Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
285     Объявляет — const TSharedRef<IDetailsView> DetailView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
286     Вызывает DetailView->SetObject(Item)
288     Если (!ItemsSlotBox.IsValid())
290       Вызывает SAssignNew(ItemsSlotBox, SVerticalBox)
293     Объявляет — FText AssetName = FText::FromString(Item->WardrobeItem->PrincipalAsset.GetAssetName());
294     Если (!Item->WardrobeItem->ThumbnailName.IsEmpty())
296       Записывает в AssetName значение Item->WardrobeItem->ThumbnailName
299     Объявляет — const FText SlotLabel = FText::Format(LOCTEXT("CostumeSlotLabelText", "{0} ({1})"), AssetName, FText::FromName(SlotName));
300     Операция — ItemsSlotBox->AddSlot() .AutoHeight() .Padding(2.f, 4.f) [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(SlotLabel) .Content() [ SNew(SBox) .Padding(6.f, 10.f) [ DetailView ] ] ]
317   Если (!ItemsSlotBox.IsValid())
319     Переходит к следующей итерации — continue;
322   Если (UE::MetaHuman::Private::SlotSupportsType<UGroomBindingAsset>(CostumeToolProperties->Collection, SlotName))
324     Операция — GroomsBox->AddSlot() .AutoHeight() .Padding(4.f, 6.f) [ ItemsSlotBox.ToSharedRef() ]
331   Иначе
331     Если (UE::MetaHuman::Private::SlotSupportsType<UChaosOutfitAsset>(CostumeToolProperties->Collection, SlotName))
333       Операция — OutfitClothingBox->AddSlot() .AutoHeight() .Padding(4.f, 6.f) [ ItemsSlotBox.ToSharedRef() ]
340     Иначе
340       Если (UE::MetaHuman::Private::SlotSupportsType<USkeletalMesh>(CostumeToolProperties->Collection, SlotName))
342         Операция — SkeletalMeshesBox->AddSlot() .AutoHeight() .Padding(4.f, 6.f) [ ItemsSlotBox.ToSharedRef() ]
351 Если (!FCoreUObjectDelegates::OnObjectPropertyChanged.IsBoundToObject(this))
353   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged)
```

<a id="sym-492139"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes::__anonbcac34690102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 241 · function

```
SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes::__anonbcac34690102(const FName& ItemA, const FName& ItemB)
```

Лямбда AST · строки 241–259

```
240 Захват лямбды — [WardrobeSettings]
242 Если (!WardrobeSettings)
244   Возвращает ItemA.LexicalLess(ItemB)
247 Объявляет — const int32 IndexA = WardrobeSettings->WardrobeSections.IndexOfByPredicate( [&ItemA](const FMetaHumanCharacterAssetsSection& Section) { return Section.SlotName == ItemA; });
252 Объявляет — const int32 IndexB = WardrobeSettings->WardrobeSections.IndexOfByPredicate( [&ItemB](const FMetaHumanCharacterAssetsSection& Section) { return Section.SlotName == ItemB; });
258 Возвращает (IndexA != INDEX_NONE && IndexB != INDEX_NONE) ? IndexA < IndexB : ItemA.LexicalLess(ItemB)
```

<a id="sym-492140"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes::__anonbcac34690102::__anonbcac34690202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 249 · function

```
SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes::__anonbcac34690102::__anonbcac34690202(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [&ItemA]
250 Возвращает Section.SlotName == ItemA
```

<a id="sym-492141"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes::__anonbcac34690102::__anonbcac34690302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 254 · function

```
SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes::__anonbcac34690102::__anonbcac34690302(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [&ItemB]
255 Возвращает Section.SlotName == ItemB
```

<a id="sym-492142"></a>

## SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 357 · function

```
void SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 357–439

```
359 Объявляет — UMetaHumanCharacterEditorCostumeItem* Item = Cast<UMetaHumanCharacterEditorCostumeItem>(Object);
360 Объявляет — UMetaHumanCharacterEditorCostumeToolProperties* CostumeToolProperties = Cast<UMetaHumanCharacterEditorCostumeToolProperties>(GetToolProperties());
361 Если (!CostumeToolProperties || !CostumeToolProperties->Collection || !Item || !PropertyChangedEvent.Property)
363   Завершает вызов без значения
366 Объявляет — const FStructProperty* InstanceBagProperty = CastField<FStructProperty>(PropertyChangedEvent.MemberProperty);
367 Объявляет — FInstancedPropertyBag* SourcePropertyBag = InstanceBagProperty ? InstanceBagProperty->ContainerPtrToValuePtr<FInstancedPropertyBag>(Item) : nullptr;
368 Объявляет — const UPropertyBag* BagStruct = SourcePropertyBag ? SourcePropertyBag->GetPropertyBagStruct() : nullptr;
369 Если (!BagStruct)
371   Завершает вызов без значения
377 Объявляет — const FProperty* LeafProperty = PropertyChangedEvent.Property;
378 Объявляет — const UStruct* LeafOwnerStruct = LeafProperty->GetOwnerStruct();
380 Объявляет — const FPropertyBagPropertyDesc* BagEntryDesc = BagStruct->GetPropertyDescs().FindByPredicate( [LeafProperty, LeafOwnerStruct](const FPropertyBagPropertyDesc& Desc) { if (!Desc.CachedProperty) { return false; } if (Desc.CachedProperty == LeafProperty) { return true; } const FStructProperty* DescStructProp = CastField<FStructProperty>(Desc.CachedProperty); return DescStructProp && LeafOwnerStruct == DescStructProp->Struct; });
395 Если (!BagEntryDesc || !BagEntryDesc->CachedProperty)
397   Завершает вызов без значения
400 Объявляет — FInstancedPropertyBag InstanceParameterBag;
401 Объявляет — const EPropertyBagAlterationResult AddResult = InstanceParameterBag.AddProperty(BagEntryDesc->Name, BagEntryDesc->CachedProperty);
402 Если (!ensure(AddResult == EPropertyBagAlterationResult::Success))
404   Завершает вызов без значения
407 Объявляет — const EPropertyBagResult SetResult = InstanceParameterBag.SetValue( BagEntryDesc->Name, BagEntryDesc->CachedProperty, SourcePropertyBag->GetValue().GetMemory());
412 Если (!ensure(SetResult == EPropertyBagResult::Success))
414   Завершает вызов без значения
417 Если (!PropertyChangeTransaction.IsValid())
419   Записывает в PropertyChangeTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("ApplyOverrideInstanceParameter", "Apply Parameter"))
422 Объявляет — TNotNull<UMetaHumanInstance*> Instance = CostumeToolProperties->Collection->GetMutableDefaultInstance();
423 Вызывает Instance->Modify()
424 Объявляет — const EMetaHumanInstanceParameterOverrideResult OverrideResult = Instance->OverrideInstanceParameters(Item->ItemPath, InstanceParameterBag);
427 Вызывает UMetaHumanCharacterEditorSubsystem::Get()->OnEditPreviewCollection(CostumeToolProperties->Character)
429 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
430 Если (!bIsInteractive && PropertyChangeTransaction.IsValid() && PropertyChangeTransaction->IsOutstanding())
432   Вызывает PropertyChangeTransaction.Reset()
435 Если (EnumHasAnyFlags(OverrideResult, EMetaHumanInstanceParameterOverrideResult::ReassemblyRequiredToApplyNewParameters))
437   Вызывает UMetaHumanCharacterEditorSubsystem::Get()->RunCharacterEditorPipelineForPreview(CostumeToolProperties->Character)
```

<a id="sym-492143"></a>

## SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged::__anonbcac34690402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 382 · function

```
SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged::__anonbcac34690402(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 382–393

```
381 Захват лямбды — [LeafProperty, LeafOwnerStruct]
383 Если (!Desc.CachedProperty)
385   Возвращает false
387 Если (Desc.CachedProperty == LeafProperty)
389   Возвращает true
391 Объявляет — const FStructProperty* DescStructProp = CastField<FStructProperty>(Desc.CachedProperty);
392 Возвращает DescStructProp && LeafOwnerStruct == DescStructProp->Struct
```

<a id="sym-492144"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 441 · function

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetWarningVisibility() const
```

AST · строки 441–448

```
443 Объявляет — const bool bIsVisible = GetGroomsBoxVisibility() == EVisibility::Collapsed && GetOutfitClothingBoxVisibility() == EVisibility::Collapsed && GetSkeletalMeshBoxVisibility() == EVisibility::Collapsed;
447 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492145"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetGroomsBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 450 · function

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetGroomsBoxVisibility() const
```

AST · строки 450–454

```
452 Объявляет — const bool bIsVisible = GroomsBox.IsValid() && GroomsBox->NumSlots() > 0;
453 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492146"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetOutfitClothingBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 456 · function

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetOutfitClothingBoxVisibility() const
```

AST · строки 456–460

```
458 Объявляет — const bool bIsVisible = OutfitClothingBox.IsValid() && OutfitClothingBox->NumSlots() > 0;
459 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492147"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetSkeletalMeshBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 462 · function

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetSkeletalMeshBoxVisibility() const
```

AST · строки 462–466

```
464 Объявляет — const bool bIsVisible = SkeletalMeshesBox.IsValid() && SkeletalMeshesBox->NumSlots() > 0;
465 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492148"></a>

## SMetaHumanCharacterEditorCostumeToolView::IsNameEnumValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.cpp, строка 468 · function

```
bool SMetaHumanCharacterEditorCostumeToolView::IsNameEnumValue(UEnum * EnumPtr,const FName & NameToCheck) const
```

AST · строки 468–485

```
470 Если (!EnumPtr)
472   Возвращает false
475 Объявляет — const int32 NumEnums = EnumPtr->NumEnums();
476 Цикл — for (int32 Index = 0; Index < NumEnums - 1; ++Index)
478   Объявляет — FString EnumValueName = EnumPtr->GetDisplayNameTextByIndex(Index).ToString();
479   Если (EnumValueName == NameToCheck.ToString())
481     Возвращает true
484 Возвращает false
```

<a id="sym-492149"></a>

## SMetaHumanCharacterEditorCostumeToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 18 · function

```
SMetaHumanCharacterEditorCostumeToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorCostumeToolView)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-492150"></a>

## SMetaHumanCharacterEditorCostumeToolView::~SMetaHumanCharacterEditorCostumeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 25 · prototype

```
SLATE_END_ARGS () SMetaHumanCharacterEditorCostumeToolView::~SMetaHumanCharacterEditorCostumeToolView()
```

Комментарий исходника

```
Destructor
```

<a id="sym-492151"></a>

## SMetaHumanCharacterEditorCostumeToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 28 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorCostumeTool * InTool)
```

[Разбор связанной реализации](symbols-0493.md#sym-492128)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-492152"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 32 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorCostumeToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492129)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492153"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 33 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492130)

<a id="sym-492154"></a>

## SMetaHumanCharacterEditorCostumeToolView::PostUndo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 37 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0493.md#sym-492131)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-492155"></a>

## SMetaHumanCharacterEditorCostumeToolView::PostRedo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 38 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0493.md#sym-492132)

<a id="sym-492156"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewWarningSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 43 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewWarningSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492134)

Комментарий исходника

```
Creates the section widget for showing the Warning panel.
```

<a id="sym-492157"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewGroomsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 46 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewGroomsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492135)

Комментарий исходника

```
Creates the section widget for showing the Grooms properties.
```

<a id="sym-492158"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewOutfitClothingSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 49 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewOutfitClothingSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492136)

Комментарий исходника

```
Creates the section widget for showing the Outfit Clothing properties.
```

<a id="sym-492159"></a>

## SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewSkeletalMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 52 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorCostumeToolView::CreateCostumeToolViewSkeletalMeshSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492137)

Комментарий исходника

```
Creates the section widget for showing the Skeletal Mesh properties.
```

<a id="sym-492160"></a>

## SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 55 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::MakeCostumeItemsBoxes()
```

[Разбор связанной реализации](symbols-0493.md#sym-492138)

Комментарий исходника

```
Makes the costume item boxes content, based on the current wardrobe selection.
```

<a id="sym-492161"></a>

## SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 58 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0493.md#sym-492142)

Комментарий исходника

```
Called when a costume item property has been changed.
```

<a id="sym-492162"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 61 · prototype

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492144)

Комментарий исходника

```
Gets the visibility of the warning panel
```

<a id="sym-492163"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetGroomsBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 64 · prototype

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetGroomsBoxVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492145)

Комментарий исходника

```
Gets the visibility of the grooms container box.
```

<a id="sym-492164"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetOutfitClothingBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 67 · prototype

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetOutfitClothingBoxVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492146)

Комментарий исходника

```
Gets the visibility of the outfit clothing container box.
```

<a id="sym-492165"></a>

## SMetaHumanCharacterEditorCostumeToolView::GetSkeletalMeshBoxVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 70 · prototype

```
EVisibility SMetaHumanCharacterEditorCostumeToolView::GetSkeletalMeshBoxVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492147)

Комментарий исходника

```
Gets the visibility of the skeletal mesh container box.
```

<a id="sym-492166"></a>

## SMetaHumanCharacterEditorCostumeToolView::IsNameEnumValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 73 · prototype

```
bool SMetaHumanCharacterEditorCostumeToolView::IsNameEnumValue(UEnum * EnumPtr,const FName & NameToCheck) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492148)

Комментарий исходника

```
True if the given name is one of the given enum's values.
```

<a id="sym-492167"></a>

## SMetaHumanCharacterEditorCostumeToolView::Refresh

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorCostumeToolView.h, строка 76 · prototype

```
void SMetaHumanCharacterEditorCostumeToolView::Refresh()
```

[Разбор связанной реализации](symbols-0493.md#sym-492133)

Комментарий исходника

```
Refreshes the panel asset views widgets.
```

<a id="sym-492168"></a>

## SMetaHumanCharacterEditorExportToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 16 · function

```
void SMetaHumanCharacterEditorExportToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorExportToolBase * InTool)
```

AST · строки 16–19

```
18 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492169"></a>

## SMetaHumanCharacterEditorExportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 21 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorExportToolView::GetToolProperties() const
```

AST · строки 21–25

```
23 Объявляет — const UMetaHumanCharacterEditorExportToolBase* ExportTool = Cast<UMetaHumanCharacterEditorExportToolBase>(Tool);
24 Возвращает IsValid(ExportTool) ? ExportTool->GetExportProperties() : nullptr
```

<a id="sym-492170"></a>

## SMetaHumanCharacterEditorExportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 27 · function

```
void SMetaHumanCharacterEditorExportToolView::MakeToolView()
```

AST · строки 27–53

```
29 Если (ToolViewScrollBox.IsValid())
31   Операция — ToolViewScrollBox->AddSlot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f, 10.f) .AutoHeight() [ CreateExportToolViewDetailsViewSection() ] ]
44 Если (ToolViewMainBox.IsValid())
46   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateExportToolViewExportSection() ]
```

<a id="sym-492171"></a>

## SMetaHumanCharacterEditorExportToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 55 · function

```
void SMetaHumanCharacterEditorExportToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 55–61

```
57 Если (PropertyAboutToChange)
59   Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492172"></a>

## SMetaHumanCharacterEditorExportToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 63 · function

```
void SMetaHumanCharacterEditorExportToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 63–70

```
65 Если (PropertyThatChanged)
67   Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
68   Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492173"></a>

## SMetaHumanCharacterEditorExportToolView::CreateExportToolViewDetailsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 72 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorExportToolView::CreateExportToolViewDetailsViewSection()
```

AST · строки 72–92

```
74 Объявляет — UInteractiveToolPropertySet* Properties = GetToolProperties();
75 Если (!Properties)
77   Возвращает SNullWidget::NullWidget
80 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(FName("PropertyEditor"));
81 Объявляет — FDetailsViewArgs DetailsViewArgs;
82 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
83 Записывает в DetailsViewArgs.bLockable значение false
84 Записывает в DetailsViewArgs.bAllowSearch значение false
85 Записывает в DetailsViewArgs.bHideSelectionTip значение true
86 Записывает в DetailsViewArgs.NotifyHook значение this
87 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
89 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
90 Вызывает DetailsView->SetObject(Properties)
91 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-492174"></a>

## SMetaHumanCharacterEditorExportToolView::CreateExportToolViewExportSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 94 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorExportToolView::CreateExportToolViewExportSection()
```

AST · строки 94–144

```
96 Объявляет — const UMetaHumanCharacterEditorExportToolBase* ExportTool = Cast<UMetaHumanCharacterEditorExportToolBase>(Tool);
98 Возвращает SNew(SBorder) .Padding(-4.f) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ActiveToolLabel")) [ SNew(SVerticalBox) // Warning label + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(4.f) [ SNew(SWarningOrErrorBox) .AutoWrapText(true) .MessageStyle(EMessageStyle::Warning) .Visibility(this, &SMetaHumanCharacterEditorExportToolView::GetWarningVisibility) .Message_Lambda([this]() { return ExportErrorMsg; }) ] ] // Export button + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(10.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), FName("FlatButton.Success")) .ForegroundColor(FLinearColor::White) .IsEnabled(this, &SMetaHumanCharacterEditorExportToolView::IsExportButtonEnabled) .OnClicked(this, &SMetaHumanCharacterEditorExportToolView::OnExportButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(IsValid(ExportTool) ? ExportTool->GetExportButtonText() : LOCTEXT("FallbackExportButtonText", "Export")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ]
```

<a id="sym-492175"></a>

## SMetaHumanCharacterEditorExportToolView::CreateExportToolViewExportSection::__anon4a0f0ecb0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 116 · function

```
SMetaHumanCharacterEditorExportToolView::CreateExportToolViewExportSection::__anon4a0f0ecb0102()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Возвращает ExportErrorMsg
```

<a id="sym-492176"></a>

## SMetaHumanCharacterEditorExportToolView::IsExportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 146 · function

```
bool SMetaHumanCharacterEditorExportToolView::IsExportButtonEnabled() const
```

AST · строки 146–155

```
148 Если (const UMetaHumanCharacterEditorExportToolBase* ExportTool = Cast<UMetaHumanCharacterEditorExportToolBase>(Tool))
150   Объявляет — FText ErrorMsg;
151   Возвращает ExportTool->CanExport(ErrorMsg)
154 Возвращает false
```

<a id="sym-492177"></a>

## SMetaHumanCharacterEditorExportToolView::OnExportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 157 · function

```
FReply SMetaHumanCharacterEditorExportToolView::OnExportButtonClicked() const
```

AST · строки 157–165

```
159 Если (const UMetaHumanCharacterEditorExportToolBase* ExportTool = Cast<UMetaHumanCharacterEditorExportToolBase>(Tool))
161   Вызывает ExportTool->Export()
164 Возвращает FReply::Handled()
```

<a id="sym-492178"></a>

## SMetaHumanCharacterEditorExportToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.cpp, строка 167 · function

```
EVisibility SMetaHumanCharacterEditorExportToolView::GetWarningVisibility() const
```

AST · строки 167–178

```
169 Если (const UMetaHumanCharacterEditorExportToolBase* ExportTool = Cast<UMetaHumanCharacterEditorExportToolBase>(Tool))
171   Если (ExportTool->CanExport(ExportErrorMsg))
173     Возвращает EVisibility::Collapsed
177 Возвращает EVisibility::HitTestInvisible
```

<a id="sym-492179"></a>

## SMetaHumanCharacterEditorExportToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 18 · function

```
SMetaHumanCharacterEditorExportToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorExportToolView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-492180"></a>

## SMetaHumanCharacterEditorExportToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 19 · prototype

```
SMetaHumanCharacterEditorExportToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492181"></a>

## SMetaHumanCharacterEditorExportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 26 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorExportToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492169)

Комментарий исходника

```
~Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492182"></a>

## SMetaHumanCharacterEditorExportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 27 · prototype

```
void SMetaHumanCharacterEditorExportToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492170)

<a id="sym-492183"></a>

## SMetaHumanCharacterEditorExportToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 31 · prototype

```
void SMetaHumanCharacterEditorExportToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492171)

Комментарий исходника

```
~Begin FNotifyHook interface
```

<a id="sym-492184"></a>

## SMetaHumanCharacterEditorExportToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 32 · prototype

```
void SMetaHumanCharacterEditorExportToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492172)

<a id="sym-492185"></a>

## SMetaHumanCharacterEditorExportToolView::CreateExportToolViewDetailsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 38 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorExportToolView::CreateExportToolViewDetailsViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492173)

Комментарий исходника

```
Creates the details view section for the export properties.
```

<a id="sym-492186"></a>

## SMetaHumanCharacterEditorExportToolView::CreateExportToolViewExportSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 41 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorExportToolView::CreateExportToolViewExportSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492174)

Комментарий исходника

```
Creates the section widget for showing the Export button.
```

<a id="sym-492187"></a>

## SMetaHumanCharacterEditorExportToolView::IsExportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 44 · prototype

```
bool SMetaHumanCharacterEditorExportToolView::IsExportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492176)

Комментарий исходника

```
True if the Export button is enabled.
```

<a id="sym-492188"></a>

## SMetaHumanCharacterEditorExportToolView::OnExportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 47 · prototype

```
FReply SMetaHumanCharacterEditorExportToolView::OnExportButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492177)

Комментарий исходника

```
Called when the Export button is clicked.
```

<a id="sym-492189"></a>

## SMetaHumanCharacterEditorExportToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExportToolView.h, строка 50 · prototype

```
EVisibility SMetaHumanCharacterEditorExportToolView::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492178)

Комментарий исходника

```
Gets the warning message visibility.
```

<a id="sym-492190"></a>

## SMetaHumanCharacterEditorExternalImportToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.cpp, строка 10 · function

```
void SMetaHumanCharacterEditorExternalImportToolView::Construct(const FArguments &,TSharedRef<SWidget> InContent,UMetaHumanCharacterExternalImportTool * InExtTool)
```

AST · строки 10–18

```
14 Записывает в ExtTool значение InExtTool
15 Записывает в ExternalContent значение InContent
17 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InExtTool)
```

<a id="sym-492191"></a>

## SMetaHumanCharacterEditorExternalImportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.cpp, строка 20 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorExternalImportToolView::GetToolProperties() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–24

```
23 Возвращает nullptr
```

<a id="sym-492192"></a>

## SMetaHumanCharacterEditorExternalImportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.cpp, строка 26 · function

```
void SMetaHumanCharacterEditorExternalImportToolView::MakeToolView()
```

AST · строки 26–59

```
28 Если (ToolViewScrollBox.IsValid())
30   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolViewWarningSection() ] + SVerticalBox::Slot() .FillHeight(1.f) [ ExternalContent.ToSharedRef() ] ]
50 Если (ToolViewMainBox.IsValid())
52   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateImportToolViewButtonSection() ]
```

<a id="sym-492193"></a>

## SMetaHumanCharacterEditorExternalImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.cpp, строка 61 · function

```
bool SMetaHumanCharacterEditorExternalImportToolView::IsImportButtonEnabled() const
```

AST · строки 61–64

```
63 Возвращает ExtTool.IsValid() && ExtTool->CanApply()
```

<a id="sym-492194"></a>

## SMetaHumanCharacterEditorExternalImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.cpp, строка 66 · function

```
FReply SMetaHumanCharacterEditorExternalImportToolView::OnImportButtonClicked()
```

AST · строки 66–73

```
68 Если (ExtTool.IsValid())
70   Вызывает ExtTool->Apply()
72 Возвращает FReply::Handled()
```

<a id="sym-492195"></a>

## SMetaHumanCharacterEditorExternalImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.cpp, строка 75 · function

```
FText SMetaHumanCharacterEditorExternalImportToolView::GetWarningText() const
```

AST · строки 75–78

```
77 Возвращает ExtTool.IsValid() ? ExtTool->GetWarningText() : FText::GetEmpty()
```

<a id="sym-492196"></a>

## SMetaHumanCharacterEditorExternalImportToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 20 · function

```
SMetaHumanCharacterEditorExternalImportToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorExternalImportToolView)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-492197"></a>

## SMetaHumanCharacterEditorExternalImportToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 21 · prototype

```
SMetaHumanCharacterEditorExternalImportToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492198"></a>

## SMetaHumanCharacterEditorExternalImportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 27 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorExternalImportToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492191)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492199"></a>

## SMetaHumanCharacterEditorExternalImportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 28 · prototype

```
void SMetaHumanCharacterEditorExternalImportToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492192)

<a id="sym-492200"></a>

## SMetaHumanCharacterEditorExternalImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 32 · prototype

```
bool SMetaHumanCharacterEditorExternalImportToolView::IsImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492193)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorImportToolView interface
```

<a id="sym-492201"></a>

## SMetaHumanCharacterEditorExternalImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 33 · prototype

```
FReply SMetaHumanCharacterEditorExternalImportToolView::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492194)

<a id="sym-492202"></a>

## SMetaHumanCharacterEditorExternalImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorExternalImportToolView.h, строка 34 · prototype

```
FText SMetaHumanCharacterEditorExternalImportToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492195)

<a id="sym-492203"></a>

## FEyePresetItem::FEyePresetItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 22 · prototype

```
FEyePresetItem::FEyePresetItem()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-492204"></a>

## FEyePresetItem::FEyePresetItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 24 · function

```
FEyePresetItem::FEyePresetItem(const FMetaHumanCharacterEyePreset & InPreset)
```

AST · строки 24–31

```
25 Инициализирует — : Preset(InPreset)
27 Если (!Preset.Thumbnail.IsNull())
29   Вызывает Brush.SetResourceObject(Preset.Thumbnail.LoadSynchronous())
```

<a id="sym-492205"></a>

## SMetaHumanCharacterEditorEyesToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 34 · function

```
void SMetaHumanCharacterEditorEyesToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorEyesTool * InTool)
```

AST · строки 34–37

```
36 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492206"></a>

## SMetaHumanCharacterEditorEyesToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 39 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorEyesToolView::GetToolProperties() const
```

AST · строки 39–43

```
41 Объявляет — const UMetaHumanCharacterEditorEyesTool* EyesTool = Cast<UMetaHumanCharacterEditorEyesTool>(Tool);
42 Возвращает IsValid(EyesTool) ? EyesTool->GetEyesToolProperties() : nullptr
```

<a id="sym-492207"></a>

## SMetaHumanCharacterEditorEyesToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 45 · function

```
void SMetaHumanCharacterEditorEyesToolView::MakeToolView()
```

AST · строки 45–97

```
47 Если (ToolViewScrollBox.IsValid())
49   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyesToolViewPresetsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyeSelectionSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyesToolViewIrisSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyeToolViewPupilSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyeCorneaViewSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyesToolViewScleraSection() ] ]
```

<a id="sym-492208"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 99 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection()
```

AST · строки 99–167

```
101 Объявляет — TNotNull<UMetaHumanCharacterEyePresets*> EyePresets = UMetaHumanCharacterEyePresets::Get();
103 Объявляет — UMetaHumanCharacterEditorEyesToolProperties* EyesToolProperties = Cast<UMetaHumanCharacterEditorEyesToolProperties>(GetToolProperties());
105 Вызывает Algo::Transform(EyePresets->Presets, PresetItems, [](const FMetaHumanCharacterEyePreset& Preset) { return MakeShared<FEyePresetItem>(Preset); })
110 Возвращает SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("PresetsSectionLabel", "Presets")) .Content() [ SNew(SVerticalBox) // Presets tile view section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SNew(STileView<FEyePresetItemPtr>) .ListItemsSource(&PresetItems) .SelectionMode(ESelectionMode::None) .ItemAlignment(EListItemAlignment::EvenlyDistributed) .OnGenerateTile_Lambda([](FEyePresetItemPtr Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<FEyePresetItemPtr>, OwnerTable) .Padding(4.0f) .ToolTipText_Lambda([Item] { return FText::FromName(Item->Preset.PresetName); }) .Style(FMetaHumanCharacterEditorStyle::Get(), "MetaHumanCharacterEditorTools.TableViewRow") [ SNew(SImage) .Image(&Item->Brush) ]; }) .OnMouseButtonDoubleClick_Lambda([this, EyesToolProperties](FEyePresetItemPtr Item) { if (Item.IsValid()) { UMetaHumanCharacterEditorEyesTool* EyeTool = CastChecked<UMetaHumanCharacterEditorEyesTool>(Tool); EyeTool->SetEyesFromPreset(Item->Preset.EyesSettings); if (IrisPatternTileView.IsValid()) { const TSharedPtr<STileView<TSharedPtr<EMetaHumanCharacterEyesIrisPattern>>> TileView = IrisPatternTileView->GetTileView(); if (TileView.IsValid()) { for (const TSharedPtr<EMetaHumanCharacterEyesIrisPattern>& TileViewItem: IrisPatternTileView->GetTileViewItems()) { if (*TileViewItem == EyesToolProperties->Eye.Iris.IrisPattern) { TileView->SetSelection(TileViewItem); break; } } } } } }) ] ]
```

<a id="sym-492209"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 106 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0102(const FMetaHumanCharacterEyePreset& Preset)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Возвращает MakeShared<FEyePresetItem>(Preset)
```

<a id="sym-492210"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 128 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0202(FEyePresetItemPtr Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 128–140

```
127 Захват лямбды — []
129 Возвращает SNew(STableRow<FEyePresetItemPtr>, OwnerTable) .Padding(4.0f) .ToolTipText_Lambda([Item] { return FText::FromName(Item->Preset.PresetName); }) .Style(FMetaHumanCharacterEditorStyle::Get(), "MetaHumanCharacterEditorTools.TableViewRow") [ SNew(SImage) .Image(&Item->Brush) ]
```

<a id="sym-492211"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0202::__anone7bc65bf0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 132 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0202::__anone7bc65bf0302
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [Item]
133 Возвращает FText::FromName(Item->Preset.PresetName)
```

<a id="sym-492212"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 142 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection::__anone7bc65bf0402(FEyePresetItemPtr Item)
```

Лямбда AST · строки 142–164

```
141 Захват лямбды — [this, EyesToolProperties]
143 Если (Item.IsValid())
145   Объявляет — UMetaHumanCharacterEditorEyesTool* EyeTool = CastChecked<UMetaHumanCharacterEditorEyesTool>(Tool);
146   Вызывает EyeTool->SetEyesFromPreset(Item->Preset.EyesSettings)
148   Если (IrisPatternTileView.IsValid())
150     Объявляет — const TSharedPtr<STileView<TSharedPtr<EMetaHumanCharacterEyesIrisPattern>>> TileView = IrisPatternTileView->GetTileView();
151     Если (TileView.IsValid())
153       Перебор — for (const TSharedPtr<EMetaHumanCharacterEyesIrisPattern>& TileViewItem: IrisPatternTileView->GetTileViewItems())
155         Если (*TileViewItem == EyesToolProperties->Eye.Iris.IrisPattern)
157           Вызывает TileView->SetSelection(TileViewItem)
158           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-492213"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 169 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection()
```

AST · строки 169–202

```
171 Объявляет — UMetaHumanCharacterEditorEyesToolProperties* EyeToolProperties = CastChecked<UMetaHumanCharacterEditorEyesToolProperties>(GetToolProperties());
173 Объявляет — TSharedRef<SSegmentedControl<EMetaHumanCharacterEyeEditSelection>> EyeSelectionWidget = SNew(SSegmentedControl<EMetaHumanCharacterEyeEditSelection>) .Value_Lambda([EyeToolProperties] { return EyeToolProperties->EyeSelection; }) .OnValueChanged_Lambda([this, EyeToolProperties](EMetaHumanCharacterEyeEditSelection Selection) { CastChecked<UMetaHumanCharacterEditorEyesTool>(GetTool())->SetEyeSelection(Selection); });
184 Перебор — for (EMetaHumanCharacterEyeEditSelection EyeSelection : TEnumRange<EMetaHumanCharacterEyeEditSelection>())
186   Вызывает EyeSelectionWidget->AddSlot(EyeSelection) .Text(UEnum::GetDisplayValueAsText(EyeSelection))
190 Возвращает SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("EyeSelectionLabel", "Eyes")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.0f, 2.0f) [ EyeSelectionWidget ] ]
```

<a id="sym-492214"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection::__anone7bc65bf0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 176 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection::__anone7bc65bf0502
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [EyeToolProperties]
177 Возвращает EyeToolProperties->EyeSelection
```

<a id="sym-492215"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection::__anone7bc65bf0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 180 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection::__anone7bc65bf0602(EMetaHumanCharacterEyeEditSelection Selection)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this, EyeToolProperties]
181 Вызывает CastChecked<UMetaHumanCharacterEditorEyesTool>(GetTool())->SetEyeSelection(Selection)
```

<a id="sym-492216"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewIrisSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 204 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewIrisSection()
```

AST · строки 204–332

```
206 Объявляет — UMetaHumanCharacterEditorEyesToolProperties* EyesToolProperties = Cast<UMetaHumanCharacterEditorEyesToolProperties>(GetToolProperties());
207 Объявляет — FMetaHumanCharacterEyeIrisProperties* IrisProperties = IsValid(EyesToolProperties) ? &EyesToolProperties->Eye.Iris : nullptr;
208 Если (!IrisProperties)
210   Возвращает SNullWidget::NullWidget
213 Объявляет — UStruct* Struct = FMetaHumanCharacterEyeIrisProperties::StaticStruct();
215 Объявляет — FProperty* IrisRotationProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, IrisRotation));
216 Объявляет — FProperty* PrimaryColorUProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, PrimaryColorU));
217 Объявляет — FProperty* PrimaryColorVProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, PrimaryColorV));
218 Объявляет — FProperty* SecondaryColorUProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, SecondaryColorU));
219 Объявляет — FProperty* SecondaryColorVProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, SecondaryColorV));
220 Объявляет — FProperty* ColorBlendProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, ColorBlend));
221 Объявляет — FProperty* ColorBlendSoftnessProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, ColorBlendSoftness));
222 Объявляет — FProperty* BlendMethodProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, BlendMethod));
223 Объявляет — FProperty* ShadowDetailsProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, ShadowDetails));
224 Объявляет — FProperty* LimbalRingSizeProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, LimbalRingSize));
225 Объявляет — FProperty* LimbalRingSoftnessProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, LimbalRingSoftness));
226 Объявляет — FProperty* LimbalRingColorProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, LimbalRingColor));
227 Объявляет — FProperty* GlobalSaturationProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, GlobalSaturation));
228 Объявляет — FProperty* GlobalTintProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, GlobalTint));
229 Объявляет — FProperty* IrisPatternProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeIrisProperties, IrisPattern));
231 Объявляет — UTexture2D* IrisColorPicker = LoadObject<UTexture2D>(nullptr, TEXT("/Script/Engine.Texture2D'/MetaHumanCharacter/Lookdev_UHM/Eye/Textures/T_iris_color_picker.T_iris_color_picker'"));
232 Вызывает check(IrisColorPicker)
234 Объявляет — const void* IrisPropertiesDefault = &EyesToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorEyesToolProperties>()->Eye.Iris;
235 Объявляет — const TSharedRef<SWidget> IrisSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("IrisSectionLabel", "Iris")) .Content() [ SNew(SVerticalBox) // Type tile view section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SAssignNew(IrisPatternTileView, SMetaHumanCharacterEditorTileView<EMetaHumanCharacterEyesIrisPattern>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorEyesToolView::GetIrisSectionBrush) .OnSelectionChanged(this, &SMetaHumanCharacterEditorEyesToolView::OnEnumPropertyValueChanged, IrisPatternProperty, (void*) IrisProperties) .InitiallySelectedItem(IrisProperties->IrisPattern) ] // Iris Rotation + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(IrisRotationProperty->GetDisplayNameText(), IrisRotationProperty, IrisProperties, IrisPropertiesDefault) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyUVColorPickerWidget(PrimaryColorUProperty, PrimaryColorVProperty, IrisProperties, IrisPropertiesDefault, LOCTEXT("IrisPrimaryColor", "Primary Color"), IrisColorPicker) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyUVColorPickerWidget(SecondaryColorUProperty, SecondaryColorVProperty, IrisProperties, IrisPropertiesDefault, LOCTEXT("IrisSecondaryColor", "Secondary Color"), IrisColorPicker) ] // Color Blend + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(ColorBlendProperty->GetDisplayNameText(), ColorBlendProperty, IrisProperties, IrisPropertiesDefault) ] // BlendMethod combo box section + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyComboBoxWidget<EMetaHumanCharacterEyesBlendMethod>(BlendMethodProperty->GetDisplayNameText(), IrisProperties->BlendMethod, BlendMethodProperty, IrisProperties, IrisPropertiesDefault) ] // ShadowDetails spinbox section + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(ShadowDetailsProperty->GetDisplayNameText(), ShadowDetailsProperty, IrisProperties, IrisPropertiesDefault) ] // LimbalRingSize spinbox section + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(LimbalRingSizeProperty, IrisProperties, IrisPropertiesDefault) ] // LimbalRingSoftness spinbox section + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(LimbalRingSoftnessProperty, IrisProperties, IrisPropertiesDefault) ] // LimbalRingColor color picker + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyColorPickerWidget(LimbalRingColorProperty->GetDisplayNameText(), LimbalRingColorProperty, IrisProperties, IrisPropertiesDefault) ] // Global Saturation + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(GlobalSaturationProperty, IrisProperties, IrisPropertiesDefault) ] // Global Tint + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyColorPickerWidget(GlobalTintProperty->GetDisplayNameText(), GlobalTintProperty, IrisProperties, IrisPropertiesDefault) ] ];
331 Возвращает IrisSectionWidget
```

<a id="sym-492217"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeToolViewPupilSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 334 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyeToolViewPupilSection()
```

AST · строки 334–376

```
336 Объявляет — UMetaHumanCharacterEditorEyesToolProperties* EyesToolProperties = Cast<UMetaHumanCharacterEditorEyesToolProperties>(GetToolProperties());
337 Объявляет — FMetaHumanCharacterEyePupilProperties* PupilProperties = IsValid(EyesToolProperties) ? &EyesToolProperties->Eye.Pupil: nullptr;
338 Если (!PupilProperties)
340   Возвращает SNullWidget::NullWidget
343 Объявляет — UStruct* Struct = FMetaHumanCharacterEyePupilProperties::StaticStruct();
345 Объявляет — FProperty* DilationProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyePupilProperties, Dilation));
346 Объявляет — FProperty* FeatherProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyePupilProperties, Feather));
348 Объявляет — const void* PupilPropertiesDefault = &EyesToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorEyesToolProperties>()->Eye.Pupil;
349 Объявляет — TSharedRef<SWidget> PupilSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("PupilSectionLabel", "Pupil")) .Content() [ SNew(SVerticalBox) // Dilation + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(DilationProperty, PupilProperties, PupilPropertiesDefault) ] // Feather + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(FeatherProperty, PupilProperties, PupilPropertiesDefault) ] ];
375 Возвращает PupilSectionWidget
```

<a id="sym-492218"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeCorneaViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 378 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyeCorneaViewSection()
```

AST · строки 378–430

```
380 Объявляет — UMetaHumanCharacterEditorEyesToolProperties* EyesToolProperties = Cast<UMetaHumanCharacterEditorEyesToolProperties>(GetToolProperties());
381 Объявляет — FMetaHumanCharacterEyeCorneaProperties* CorneaProperties = IsValid(EyesToolProperties) ? &EyesToolProperties->Eye.Cornea : nullptr;
382 Если (!CorneaProperties)
384   Возвращает SNullWidget::NullWidget
387 Объявляет — UStruct* Struct = FMetaHumanCharacterEyeCorneaProperties::StaticStruct();
389 Объявляет — FProperty* SizeProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeCorneaProperties, Size));
390 Объявляет — FProperty* LimbusSoftnessProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeCorneaProperties, LimbusSoftness));
391 Объявляет — FProperty* LimbusColorProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeCorneaProperties, LimbusColor));
393 Объявляет — const void* CorneaPropertiesDefault = &EyesToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorEyesToolProperties>()->Eye.Cornea;
394 Объявляет — TSharedRef<SWidget> CorneaSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("CorneaSectionLabel", "Cornea")) .Content() [ SNew(SVerticalBox) // Size + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(SizeProperty, CorneaProperties, CorneaPropertiesDefault) ] // LimbusSoftness + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(LimbusSoftnessProperty, CorneaProperties, CorneaPropertiesDefault) ] // LimbusColor + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(LimbusColorProperty->GetDisplayNameText(), LimbusColorProperty, CorneaProperties, CorneaPropertiesDefault) ] ];
429 Возвращает CorneaSectionWidget
```

<a id="sym-492219"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewScleraSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 432 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewScleraSection()
```

AST · строки 432–532

```
434 Объявляет — UMetaHumanCharacterEditorEyesToolProperties* EyesToolProperties = Cast<UMetaHumanCharacterEditorEyesToolProperties>(GetToolProperties());
435 Объявляет — FMetaHumanCharacterEyeScleraProperties* ScleraProperties = IsValid(EyesToolProperties) ? &EyesToolProperties->Eye.Sclera : nullptr;
436 Если (!ScleraProperties)
438   Возвращает SNullWidget::NullWidget
442 Объявляет — UStruct* Struct = FMetaHumanCharacterEyeScleraProperties::StaticStruct();
444 Объявляет — FProperty* RotationProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, Rotation));
445 Объявляет — FBoolProperty* UseCustomTintProperty = CastFieldChecked<FBoolProperty>(Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, bUseCustomTint)));
446 Объявляет — FProperty* TintProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, Tint));
447 Объявляет — FProperty* TransmissionSpreadProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, TransmissionSpread));
448 Объявляет — FProperty* TransmissionColorProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, TransmissionColor));
449 Объявляет — FProperty* VascularityInstensityProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, VascularityIntensity));
450 Объявляет — FProperty* VascularityCoverageProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeScleraProperties, VascularityCoverage));
452 Объявляет — const void* ScleraPropertiesDefault = &EyesToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorEyesToolProperties>()->Eye.Sclera;
453 Объявляет — const TSharedRef<SWidget> ScleraSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ScleraSectionLabel", "Sclera")) .Content() [ SNew(SVerticalBox) // Tint color picker section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(RotationProperty->GetDisplayNameText(), RotationProperty, ScleraProperties, ScleraPropertiesDefault) ] // Use Custom Sclera Tint + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyCheckBoxWidget(UseCustomTintProperty->GetDisplayNameText(), UseCustomTintProperty, ScleraProperties, ScleraPropertiesDefault) ] // Tint color picker + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ SNew(SBox) .IsEnabled_Lambda([UseCustomTintProperty, ScleraProperties] { return UseCustomTintProperty->GetPropertyValue_InContainer(ScleraProperties); }) [ CreatePropertyColorPickerWidget(TintProperty->GetDisplayNameText(), TintProperty, ScleraProperties, ScleraPropertiesDefault) ] ] // TransmissionSpread section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(TransmissionSpreadProperty, ScleraProperties, ScleraPropertiesDefault) ] // TransmissionColorProperty picker + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(TransmissionColorProperty->GetDisplayNameText(), TransmissionColorProperty, ScleraProperties, ScleraPropertiesDefault) ] // VascularityIntensity section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(VascularityInstensityProperty, ScleraProperties, ScleraPropertiesDefault) ] // VascularityCoverage section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(VascularityCoverageProperty, ScleraProperties, ScleraPropertiesDefault) ] ];
531 Возвращает ScleraSectionWidget
```

<a id="sym-492220"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewScleraSection::__anone7bc65bf0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 486 · function

```
SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewScleraSection::__anone7bc65bf0702
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [UseCustomTintProperty, ScleraProperties]
487 Возвращает UseCustomTintProperty->GetPropertyValue_InContainer(ScleraProperties)
```

<a id="sym-492221"></a>

## SMetaHumanCharacterEditorEyesToolView::GetIrisSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.cpp, строка 534 · function

```
const FSlateBrush * SMetaHumanCharacterEditorEyesToolView::GetIrisSectionBrush(uint8 InItem)
```

AST · строки 534–539

```
536 Объявляет — const FString IrisMaskName = StaticEnum<EMetaHumanCharacterEyesIrisPattern>()->GetAuthoredNameStringByValue(InItem);
537 Объявляет — const FString IrisMaskBrushName = FString::Format(TEXT("Eyes.Iris.{0}"), { IrisMaskName });
538 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*IrisMaskBrushName)
```

<a id="sym-492222"></a>

## SMetaHumanCharacterEditorEyesToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 19 · function

```
SMetaHumanCharacterEditorEyesToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorEyesToolView)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-492223"></a>

## SMetaHumanCharacterEditorEyesToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 22 · prototype

```
SMetaHumanCharacterEditorEyesToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492224"></a>

## SMetaHumanCharacterEditorEyesToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 29 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorEyesToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492206)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492225"></a>

## SMetaHumanCharacterEditorEyesToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 30 · prototype

```
void SMetaHumanCharacterEditorEyesToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492207)

<a id="sym-492226"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 35 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewPresetsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492208)

Комментарий исходника

```
Creates the section widget for showing the Presets properties.
```

<a id="sym-492227"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 38 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyeSelectionSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492213)

Комментарий исходника

```
Creates the section widget for showing the eye selction
```

<a id="sym-492228"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewIrisSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 41 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewIrisSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492216)

Комментарий исходника

```
Creates the section widget for showing the Iris properties.
```

<a id="sym-492229"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeToolViewPupilSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 44 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyeToolViewPupilSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492217)

Комментарий исходника

```
Creates the section widget for showing the Pupil properties
```

<a id="sym-492230"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyeCorneaViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 47 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyeCorneaViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492218)

Комментарий исходника

```
Creates the section widget for showing the Cornea properties
```

<a id="sym-492231"></a>

## SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewScleraSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 50 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorEyesToolView::CreateEyesToolViewScleraSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492219)

Комментарий исходника

```
Creates the section widget for showing the Sclera properties.
```

<a id="sym-492232"></a>

## SMetaHumanCharacterEditorEyesToolView::GetIrisSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorEyesToolView.h, строка 53 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorEyesToolView::GetIrisSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492221)

Комментарий исходника

```
Gets the Iris section brush according to the given item value.
```

<a id="sym-492233"></a>

## SMetaHumanCharacterEditorFaceToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 21 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorFaceToolView::GetToolProperties() const
```

AST · строки 21–25

```
23 Объявляет — const UMetaHumanCharacterEditorFaceTool* FaceTool = Cast<UMetaHumanCharacterEditorFaceTool>(Tool);
24 Возвращает IsValid(FaceTool) ? FaceTool->GetHeadAndBodyParameterProperties() : nullptr
```

<a id="sym-492234"></a>

## SMetaHumanCharacterEditorFaceToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 27 · function

```
void SMetaHumanCharacterEditorFaceToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 27–30

```
29 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492235"></a>

## SMetaHumanCharacterEditorFaceToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 32 · function

```
void SMetaHumanCharacterEditorFaceToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 32–36

```
34 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
35 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492236"></a>

## SMetaHumanCharacterEditorFaceToolView::OnResetButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 38 · function

```
FReply SMetaHumanCharacterEditorFaceToolView::OnResetButtonClicked() const
```

AST · строки 38–42

```
40 Вызывает Cast<UMetaHumanCharacterEditorFaceTool>(Tool)->ResetFace()
41 Возвращает FReply::Handled()
```

<a id="sym-492237"></a>

## SMetaHumanCharacterEditorFaceToolView::OnResetNeckButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 44 · function

```
FReply SMetaHumanCharacterEditorFaceToolView::OnResetNeckButtonClicked() const
```

AST · строки 44–48

```
46 Вызывает Cast<UMetaHumanCharacterEditorFaceTool>(Tool)->ResetFaceNeck()
47 Возвращает FReply::Handled()
```

<a id="sym-492238"></a>

## SMetaHumanCharacterEditorFaceToolView::CreateManipulatorsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 50 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorFaceToolView::CreateManipulatorsViewSection()
```

AST · строки 50–93

```
52 Объявляет — const UMetaHumanCharacterEditorFaceTool* FaceTool = Cast<UMetaHumanCharacterEditorFaceTool>(Tool);
53 Если (!IsValid(FaceTool))
55   Возвращает SNullWidget::NullWidget
58 Объявляет — UMetaHumanCharacterEditorMeshEditingToolProperties* ManipulatorProperties = Cast<UMetaHumanCharacterEditorMeshEditingToolProperties>(FaceTool->GetMeshEditingToolProperties());
59 Если (!ManipulatorProperties)
61   Возвращает SNullWidget::NullWidget
64 Объявляет — FProperty* SizeProperty = UMetaHumanCharacterEditorMeshEditingToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshEditingToolProperties, Size));
65 Объявляет — FProperty* SpeedProperty = UMetaHumanCharacterEditorMeshEditingToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshEditingToolProperties, Speed));
66 Объявляет — FProperty* HideProperty = UMetaHumanCharacterEditorMeshEditingToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshEditingToolProperties, bHideWhileDragging));
67 Объявляет — FProperty* SymmetricProperty = UMetaHumanCharacterEditorMeshEditingToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshEditingToolProperties, bSymmetricModeling));
69 Объявляет — const void* ManipulatorPropertiesDefault = ManipulatorProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshEditingToolProperties>();
71 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(SizeProperty->GetDisplayNameText(), SizeProperty, ManipulatorProperties, ManipulatorPropertiesDefault) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(SpeedProperty->GetDisplayNameText(), SpeedProperty, ManipulatorProperties, ManipulatorPropertiesDefault) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(SymmetricProperty->GetDisplayNameText(), SymmetricProperty, ManipulatorProperties, ManipulatorPropertiesDefault) ] + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(HideProperty->GetDisplayNameText(), HideProperty, ManipulatorProperties, ManipulatorPropertiesDefault) ]
```

<a id="sym-492239"></a>

## SMetaHumanCharacterEditorFaceToolView::CreateHeadParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 96 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorFaceToolView::CreateHeadParametersViewSection()
```

AST · строки 96–163

```
98 Объявляет — const UMetaHumanCharacterEditorFaceTool* FaceTool = Cast<UMetaHumanCharacterEditorFaceTool>(Tool);
99 Если (!IsValid(FaceTool))
101   Возвращает SNullWidget::NullWidget
104 Объявляет — UMetaHumanCharacterEditorHeadAndBodyParameterProperties* HeadParameterProperties = Cast<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>(FaceTool->GetHeadAndBodyParameterProperties());
105 Если (!HeadParameterProperties)
107   Возвращает SNullWidget::NullWidget
110 Объявляет — FProperty* HeadDeltaProperty = UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyParameterProperties, FaceDelta));
111 Объявляет — FProperty* HeadScaleProperty = UMetaHumanCharacterEditorHeadAndBodyParameterProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorHeadAndBodyParameterProperties, HeadScale));
113 Объявляет — const void* HeadParameterPropertiesDefault = HeadParameterProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorHeadAndBodyParameterProperties>();
115 Возвращает SNew(SVerticalBox) // Global delta + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(HeadDeltaProperty->GetDisplayNameText(), HeadDeltaProperty, HeadParameterProperties, HeadParameterPropertiesDefault) ] // Head size + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(HeadScaleProperty->GetDisplayNameText(), HeadScaleProperty, HeadParameterProperties, HeadParameterPropertiesDefault) ] + SVerticalBox::Slot() .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorFaceSculptToolView::OnResetButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("ResetFaceToolTip", "Reverts the face back to default.")) [ SNew(STextBlock) .Text(LOCTEXT("ResetFace", "Reset Head Parameters")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] + SVerticalBox::Slot() .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SMetaHumanCharacterEditorFaceSculptToolView::OnResetNeckButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("ResetFaceNeckToolTip", "Reverts the neck region and aligns it to the body.")) [ SNew(STextBlock) .Text(LOCTEXT("ResetFaceNeck", "Align Neck to Body")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-492240"></a>

## SMetaHumanCharacterEditorFaceSculptToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 165 · function

```
void SMetaHumanCharacterEditorFaceSculptToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorFaceSculptTool * InTool)
```

AST · строки 165–168

```
167 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492241"></a>

## SMetaHumanCharacterEditorFaceSculptToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 170 · function

```
void SMetaHumanCharacterEditorFaceSculptToolView::MakeToolView()
```

AST · строки 170–207

```
172 Если (ToolViewScrollBox.IsValid())
174   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FaceSculptToolManipulator", "Manipulator")) .Content() [ CreateManipulatorsViewSection() ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FaceSculptToolOptions", "Head Parameters")) .Content() [ CreateHeadParametersViewSection() ] ] ]
```

<a id="sym-492242"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 209 · function

```
void SMetaHumanCharacterEditorFaceMoveToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorFaceMoveTool * InTool)
```

AST · строки 209–212

```
211 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492243"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 214 · function

```
void SMetaHumanCharacterEditorFaceMoveToolView::MakeToolView()
```

AST · строки 214–260

```
216 Если (ToolViewScrollBox.IsValid())
218   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.f) .AutoHeight() [ CreateGizmoSelectionSection() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FaceSculptToolManipulator", "Manipulator")) .Content() [ CreateManipulatorsViewSection() ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FaceSculptToolOptions", "Head Parameters")) .Content() [ CreateHeadParametersViewSection() ] ] ]
```

<a id="sym-492244"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 262 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection()
```

AST · строки 262–311

```
264 Объявляет — const UMetaHumanCharacterEditorFaceMoveTool* FaceMoveTool = Cast<UMetaHumanCharacterEditorFaceMoveTool>(Tool);
265 Если (!IsValid(FaceMoveTool))
267   Возвращает SNullWidget::NullWidget
267   Операция — ;
269 Объявляет — UMetaHumanCharacterEditorFaceMoveToolProperties* MoveToolProperties = FaceMoveTool->GetFaceMoveToolProperties();
270 Если (!IsValid(MoveToolProperties))
272   Возвращает SNullWidget::NullWidget
272   Операция — ;
275 Объявляет — TSharedRef<SSegmentedControl<EMetaHumanCharacterMoveToolManipulationGizmos>> GizmoSelectionWidget = SNew(SSegmentedControl<EMetaHumanCharacterMoveToolManipulationGizmos>) .Value_Lambda([MoveToolProperties] { return MoveToolProperties->GizmoType; }) .OnValueChanged_Lambda([this, MoveToolProperties](EMetaHumanCharacterMoveToolManipulationGizmos Selection) { CastChecked<UMetaHumanCharacterEditorFaceMoveTool>(GetTool())->SetGizmoType(Selection); });
286 Перебор — for (EMetaHumanCharacterMoveToolManipulationGizmos GizmoSelection : TEnumRange<EMetaHumanCharacterMoveToolManipulationGizmos>())
288   Объявляет — const FSlateBrush* Brush = nullptr;
289   Выбор ветви — switch (GizmoSelection)
291     Ветка default
292     Ветка EMetaHumanCharacterMoveToolManipulationGizmos::ScreenSpace
293       Записывает в Brush значение FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Face.ScreenSpaceMoveTool"))
294       Выходит из ближайшего цикла или switch — break;
295     Ветка EMetaHumanCharacterMoveToolManipulationGizmos::Translate
296       Записывает в Brush значение FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Face.TranslateMoveTool"))
297       Выходит из ближайшего цикла или switch — break;
298     Ветка EMetaHumanCharacterMoveToolManipulationGizmos::Rotate
299       Записывает в Brush значение FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Face.RotateMoveTool"))
300       Выходит из ближайшего цикла или switch — break;
301     Ветка EMetaHumanCharacterMoveToolManipulationGizmos::UniformScale
302       Записывает в Brush значение FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Face.ScaleMoveTool"))
303       Выходит из ближайшего цикла или switch — break;
305   Вызывает GizmoSelectionWidget->AddSlot(GizmoSelection) .Icon(Brush) .ToolTip(UEnum::GetDisplayValueAsText(GizmoSelection))
310 Возвращает GizmoSelectionWidget
```

<a id="sym-492245"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection::__anond78c49380102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 278 · function

```
SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection::__anond78c49380102
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [MoveToolProperties]
279 Возвращает MoveToolProperties->GizmoType
```

<a id="sym-492246"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection::__anond78c49380202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.cpp, строка 282 · function

```
SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection::__anond78c49380202(EMetaHumanCharacterMoveToolManipulationGizmos Selection)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [this, MoveToolProperties]
283 Вызывает CastChecked<UMetaHumanCharacterEditorFaceMoveTool>(GetTool())->SetGizmoType(Selection)
```

<a id="sym-492247"></a>

## SMetaHumanCharacterEditorFaceToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 19 · function

```
SMetaHumanCharacterEditorFaceToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorFaceToolView)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-492248"></a>

## SMetaHumanCharacterEditorFaceToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 22 · prototype

```
SMetaHumanCharacterEditorFaceToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492249"></a>

## SMetaHumanCharacterEditorFaceToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 29 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorFaceToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492233)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492250"></a>

## SMetaHumanCharacterEditorFaceToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 33 · prototype

```
void SMetaHumanCharacterEditorFaceToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492234)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492251"></a>

## SMetaHumanCharacterEditorFaceToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 34 · prototype

```
void SMetaHumanCharacterEditorFaceToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492235)

<a id="sym-492252"></a>

## SMetaHumanCharacterEditorFaceToolView::CreateManipulatorsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 39 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorFaceToolView::CreateManipulatorsViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492238)

Комментарий исходника

```
Creates the section widget for showing the manipulator properties.
```

<a id="sym-492253"></a>

## SMetaHumanCharacterEditorFaceToolView::CreateHeadParametersViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 42 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorFaceToolView::CreateHeadParametersViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492239)

Комментарий исходника

```
Creates the section widget for showing the head parameter properties.
```

<a id="sym-492254"></a>

## SMetaHumanCharacterEditorFaceToolView::OnResetButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 47 · prototype

```
FReply SMetaHumanCharacterEditorFaceToolView::OnResetButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492236)

Комментарий исходника

```
On reset clicked
```

<a id="sym-492255"></a>

## SMetaHumanCharacterEditorFaceToolView::OnResetNeckButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 50 · prototype

```
FReply SMetaHumanCharacterEditorFaceToolView::OnResetNeckButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492237)

Комментарий исходника

```
On reset neck clicked
```

<a id="sym-492256"></a>

## SMetaHumanCharacterEditorFaceSculptToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 58 · function

```
SMetaHumanCharacterEditorFaceSculptToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorFaceSculptToolView)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-492257"></a>

## SMetaHumanCharacterEditorFaceSculptToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 61 · prototype

```
SMetaHumanCharacterEditorFaceSculptToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492258"></a>

## SMetaHumanCharacterEditorFaceSculptToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 68 · prototype

```
void SMetaHumanCharacterEditorFaceSculptToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492241)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492259"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 80 · function

```
SMetaHumanCharacterEditorFaceMoveToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorFaceMoveToolView)
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-492260"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 83 · prototype

```
SMetaHumanCharacterEditorFaceMoveToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492261"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 90 · prototype

```
void SMetaHumanCharacterEditorFaceMoveToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492243)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492262"></a>

## SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorFaceToolView.h, строка 94 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorFaceMoveToolView::CreateGizmoSelectionSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492244)

<a id="sym-492263"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 18 · function

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorHeadMaterialsTool * InTool)
```

AST · строки 18–21

```
20 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492264"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 23 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadMaterialsToolView::GetToolProperties() const
```

AST · строки 23–40

```
25 Объявляет — TArray<UObject*> ToolProperties;
26 Объявляет — const UMetaHumanCharacterEditorHeadMaterialsTool* HeadModelTool = Cast<UMetaHumanCharacterEditorHeadMaterialsTool>(Tool);
27 Если (IsValid(HeadModelTool))
29   Объявляет — constexpr bool bOnlyEnabled = true;
30   Записывает в ToolProperties значение HeadModelTool->GetToolProperties(bOnlyEnabled)
33 Объявляет — UObject* const* SubToolProperties = Algo::FindByPredicate(ToolProperties, [](UObject* ToolProperty) { return IsValid(Cast<UMetaHumanCharacterHeadModelSubToolBase>(ToolProperty)); });
39 Возвращает SubToolProperties ? Cast<UInteractiveToolPropertySet>(*SubToolProperties) : nullptr
```

<a id="sym-492265"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetToolProperties::__anon18ec9b1d0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 35 · function

```
SMetaHumanCharacterEditorHeadMaterialsToolView::GetToolProperties::__anon18ec9b1d0102(UObject* ToolProperty)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — []
36 Возвращает IsValid(Cast<UMetaHumanCharacterHeadModelSubToolBase>(ToolProperty))
```

<a id="sym-492266"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 42 · function

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::MakeToolView()
```

AST · строки 42–81

```
44 Если (ToolViewScrollBox.IsValid())
46   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TeethSubToolView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSubToolViewVisibility) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EyelashesSubToolView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSubToolViewVisibility) ] ]
66   Вызывает MakeTeethSubToolView()
67   Вызывает MakeEyelashesSubToolView()
69   Объявляет — UMetaHumanCharacterHeadModelSubToolBase* EnabledSubToolProperties = Cast<UMetaHumanCharacterHeadModelSubToolBase>(GetToolProperties());
70   Если (EnabledSubToolProperties)
72     Объявляет — UMetaHumanCharacterEditorHeadModelTool* HeadTool = Cast<UMetaHumanCharacterEditorHeadModelTool>(Tool);
73     Если (HeadTool)
75       Вызывает HeadTool->SetEnabledSubTool(EnabledSubToolProperties, true)
79   Вызывает Tool.Pin()->OnPropertySetsModified.AddSP(this, &SMetaHumanCharacterEditorHeadMaterialsToolView::OnPropertySetsModified)
```

<a id="sym-492267"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::OnPropertySetsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 83 · function

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::OnPropertySetsModified()
```

AST · строки 83–107

```
85 Объявляет — UMetaHumanCharacterHeadModelSubToolBase* EnabledSubToolProperties = Cast<UMetaHumanCharacterHeadModelSubToolBase>(GetToolProperties());
86 Если (EnabledSubToolProperties)
88   Объявляет — UMetaHumanCharacterEditorHeadMaterialsTool* HeadTool = Cast<UMetaHumanCharacterEditorHeadMaterialsTool>(Tool);
89   Если (HeadTool)
91     Вызывает HeadTool->SetEnabledSubTool(EnabledSubToolProperties, true)
93     Объявляет — TArray<UObject*> AllSubToolProperties = Tool->GetToolProperties(false);
94     Цикл — for (int32 Ind = 0; Ind < AllSubToolProperties.Num(); ++Ind)
96       Если (AllSubToolProperties[Ind] != EnabledSubToolProperties)
98         Объявляет — UMetaHumanCharacterHeadModelSubToolBase* SubTool = Cast<UMetaHumanCharacterHeadModelSubToolBase>(AllSubToolProperties[Ind]);
99         Если (SubTool)
101           Вызывает HeadTool->SetEnabledSubTool(SubTool, false)
```

<a id="sym-492268"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 109 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesProperties() const
```

AST · строки 109–119

```
111 Объявляет — UMetaHumanCharacterHeadModelEyelashesProperties* EyelashesToolProperties = nullptr;
112 Если (Tool.IsValid())
114   Объявляет — constexpr bool bOnlyEnabled = false;
115   Вызывает Tool->GetToolProperties(bOnlyEnabled).FindItemByClass<UMetaHumanCharacterHeadModelEyelashesProperties>(&EyelashesToolProperties)
118 Возвращает EyelashesToolProperties
```

<a id="sym-492269"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 121 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethProperties() const
```

AST · строки 121–131

```
123 Объявляет — UMetaHumanCharacterHeadModelTeethProperties* TeethToolProperties = nullptr;
124 Если (Tool.IsValid())
126   Объявляет — constexpr bool bOnlyEnabled = false;
127   Вызывает Tool->GetToolProperties(bOnlyEnabled).FindItemByClass<UMetaHumanCharacterHeadModelTeethProperties>(&TeethToolProperties)
130 Возвращает TeethToolProperties
```

<a id="sym-492270"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::MakeEyelashesSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 133 · function

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::MakeEyelashesSubToolView()
```

AST · строки 133–150

```
135 Если (EyelashesSubToolView.IsValid())
137   Операция — EyelashesSubToolView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyelashesSubToolViewMaterialSection() ] ]
```

<a id="sym-492271"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::MakeTeethSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 152 · function

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::MakeTeethSubToolView()
```

AST · строки 152–169

```
154 Если (TeethSubToolView.IsValid())
156   Операция — TeethSubToolView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateTeethSubToolViewMaterialsSection() ] ]
```

<a id="sym-492272"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::CreateEyelashesSubToolViewMaterialSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 171 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadMaterialsToolView::CreateEyelashesSubToolViewMaterialSection()
```

AST · строки 171–249

```
173 Объявляет — UMetaHumanCharacterHeadModelEyelashesProperties* HeadModelProperties = Cast<UMetaHumanCharacterHeadModelEyelashesProperties>(GetEyelashesProperties());
174 Объявляет — FMetaHumanCharacterEyelashesProperties* EyelashesProperties = IsValid(HeadModelProperties) ? &HeadModelProperties->Eyelashes : nullptr;
175 Если (!EyelashesProperties)
177   Возвращает SNullWidget::NullWidget
180 Объявляет — FProperty* DyeColorProperty = FMetaHumanCharacterEyelashesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyelashesProperties, DyeColor));
181 Объявляет — FProperty* MelaninProperty = FMetaHumanCharacterEyelashesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyelashesProperties, Melanin));
182 Объявляет — FProperty* RednessProperty = FMetaHumanCharacterEyelashesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyelashesProperties, Redness));
183 Объявляет — FProperty* RoughnessProperty = FMetaHumanCharacterEyelashesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyelashesProperties, Roughness));
187 Объявляет — UTexture2D* MelaninAndRednessColorPicker = LoadObject<UTexture2D>(nullptr, TEXT("/Script/Engine.Texture2D'/MetaHumanCharacter/Tools/T_HairColorImage.T_HairColorImage'"));
188 Вызывает check(MelaninAndRednessColorPicker)
190 Объявляет — const void* EyelashesPropertiesDefault = &HeadModelProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterHeadModelEyelashesProperties>()->Eyelashes;
191 Объявляет — const TSharedRef<SWidget> EyelashesMaterialWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("EyelashesMaterialSectionLabel", "Material")) .Content() [ SNew(SVerticalBox) // Color color picker section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(DyeColorProperty->GetDisplayNameText(), DyeColorProperty, EyelashesProperties, EyelashesPropertiesDefault) ] // Melanin and Redness color UV picker + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyUVColorPickerWidget(MelaninProperty, RednessProperty, EyelashesProperties, EyelashesPropertiesDefault, LOCTEXT("EyelashesMelaninAndRednessPicker_Label", "Color"), MelaninAndRednessColorPicker, MelaninProperty->GetDisplayNameText(), RednessProperty->GetDisplayNameText()) ] // Roughness spin box section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(RoughnessProperty->GetDisplayNameText(), RoughnessProperty, EyelashesProperties, EyelashesPropertiesDefault) ] // TODO: Salt&Pepper and Lightness are only used in the Groom materials, not in the cards // Reenable this when groom material overrides are supported // Salt&Pepper spin box section // + SVerticalBox::Slot() // .MinHeight(24.f) // .Padding(2.f, 0.f) // .AutoHeight() // [ // CreatePropertySpinBoxWidget(TEXT("Salt & Pepper"), SaltAndPepperProperty, EyelashesProperties) // ] // Lightness spin box section // + SVerticalBox::Slot() // .MinHeight(24.f) // .Padding(2.f, 0.f) // .AutoHeight() // [ // CreatePropertySpinBoxWidget(TEXT("Lightness"), LightnessProperty, EyelashesProperties) // ] ];
248 Возвращает EyelashesMaterialWidget
```

<a id="sym-492273"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::CreateTeethSubToolViewMaterialsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 252 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadMaterialsToolView::CreateTeethSubToolViewMaterialsSection()
```

AST · строки 252–322

```
254 Объявляет — UMetaHumanCharacterHeadModelTeethProperties* HeadModelProperties = Cast<UMetaHumanCharacterHeadModelTeethProperties>(GetTeethProperties());
255 Объявляет — FMetaHumanCharacterTeethProperties* TeethProperties = IsValid(HeadModelProperties) ? &HeadModelProperties->Teeth : nullptr;
256 Если (!TeethProperties)
258   Возвращает SNullWidget::NullWidget
261 Объявляет — FProperty* TeethColorProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, TeethColor));
262 Объявляет — FProperty* GumColorProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, GumColor));
263 Объявляет — FProperty* PlaqueColorProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, PlaqueColor));
264 Объявляет — FProperty* PlaqueAmountProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, PlaqueAmount));
265 Объявляет — FProperty* JawOpenProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, JawOpen));
267 Объявляет — const void* TeethPropertiesDefault = &HeadModelProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterHeadModelTeethProperties>()->Teeth;
268 Объявляет — const TSharedRef<SWidget> TeetParametersWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("TeethParametersSectionLabel", "Material")) .Content() [ SNew(SVerticalBox) // Teeth color section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(TeethColorProperty->GetDisplayNameText(), TeethColorProperty, TeethProperties, TeethPropertiesDefault) ] // Gum color section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(GumColorProperty->GetDisplayNameText(), GumColorProperty, TeethProperties, TeethPropertiesDefault) ] // Plaque color section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(PlaqueColorProperty->GetDisplayNameText(), PlaqueColorProperty, TeethProperties, TeethPropertiesDefault) ] // Plaque amount spin box section +SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(PlaqueAmountProperty->GetDisplayNameText(), PlaqueAmountProperty, TeethProperties, TeethPropertiesDefault) ] // JawOpen spin box section +SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(JawOpenProperty->GetDisplayNameText(), JawOpenProperty, TeethProperties, TeethPropertiesDefault) ] ];
321 Возвращает TeetParametersWidget
```

<a id="sym-492274"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 324 · function

```
const FSlateBrush * SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSectionBrush(uint8 InItem)
```

AST · строки 324–329

```
326 Объявляет — const FString EyelashesMaskName = StaticEnum<EMetaHumanCharacterEyelashesType>()->GetAuthoredNameStringByValue(InItem);
327 Объявляет — const FString EyelashesMaskBrushName = FString::Format(TEXT("Eyelashes.{0}"), { EyelashesMaskName });
328 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*EyelashesMaskBrushName)
```

<a id="sym-492275"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 331 · function

```
const FSlateBrush * SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSectionBrush(uint8 InItem)
```

AST · строки 331–337

```
334 Объявляет — const FString TeethMaskName = StaticEnum<EMetaHumanCharacterTeethType>()->GetAuthoredNameStringByValue(InItem);
335 Объявляет — const FString TeethMaskBrushName = FString::Format(TEXT("Teeth.{0}"), { TeethMaskName });
336 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*TeethMaskBrushName)
```

<a id="sym-492276"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 339 · function

```
EVisibility SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSubToolViewVisibility() const
```

AST · строки 339–343

```
341 Объявляет — const bool bIsVisible = IsValid(Cast<UMetaHumanCharacterHeadModelEyelashesProperties>(GetToolProperties()));
342 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492277"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.cpp, строка 345 · function

```
EVisibility SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSubToolViewVisibility() const
```

AST · строки 345–349

```
347 Объявляет — const bool bIsVisible = IsValid(Cast<UMetaHumanCharacterHeadModelTeethProperties>(GetToolProperties()));
348 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492278"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 18 · function

```
SMetaHumanCharacterEditorHeadMaterialsToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorHeadMaterialsToolView)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-492279"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 21 · prototype

```
SMetaHumanCharacterEditorHeadMaterialsToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492280"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 28 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadMaterialsToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492264)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492281"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 29 · prototype

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492266)

<a id="sym-492282"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 34 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492268)

Комментарий исходника

```
Gets the Head Model Eyelashes subtool properties.
```

<a id="sym-492283"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 37 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492269)

Комментарий исходника

```
Gets the Head Model Teeth subtool properties.
```

<a id="sym-492284"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::MakeEyelashesSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 40 · prototype

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::MakeEyelashesSubToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492270)

Комментарий исходника

```
Makes the Eyelashes subtool view.
```

<a id="sym-492285"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::MakeTeethSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 43 · prototype

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::MakeTeethSubToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492271)

Комментарий исходника

```
Makes the Teeth subtool view.
```

<a id="sym-492286"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::OnPropertySetsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 46 · prototype

```
void SMetaHumanCharacterEditorHeadMaterialsToolView::OnPropertySetsModified()
```

[Разбор связанной реализации](symbols-0493.md#sym-492267)

Комментарий исходника

```
gets called when the subtool changes
```

<a id="sym-492287"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::CreateEyelashesSubToolViewMaterialSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 49 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadMaterialsToolView::CreateEyelashesSubToolViewMaterialSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492272)

Комментарий исходника

```
Creates the section widget for showing the Eyelashes material properties.
```

<a id="sym-492288"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::CreateTeethSubToolViewMaterialsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 52 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadMaterialsToolView::CreateTeethSubToolViewMaterialsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492273)

Комментарий исходника

```
Creates the section widget for showing the Teeth material properties.
```

<a id="sym-492289"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 55 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492274)

Комментарий исходника

```
Gets the Eyelashes section brush according to the given item value.
```

<a id="sym-492290"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 58 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492275)

Комментарий исходника

```
Gets the Teeth section brush according to the given item value.
```

<a id="sym-492291"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 61 · prototype

```
EVisibility SMetaHumanCharacterEditorHeadMaterialsToolView::GetEyelashesSubToolViewVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492276)

Комментарий исходника

```
Gets the visibility for the Eyelashes subtool view.
```

<a id="sym-492292"></a>

## SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadMaterialsToolView.h, строка 64 · prototype

```
EVisibility SMetaHumanCharacterEditorHeadMaterialsToolView::GetTeethSubToolViewVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492277)

Комментарий исходника

```
Gets the visibility for the Teeth subtool view.
```

<a id="sym-492293"></a>

## SMetaHumanCharacterEditorHeadModelToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 17 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorHeadModelTool * InTool)
```

AST · строки 17–20

```
19 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492294"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 22 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadModelToolView::GetToolProperties() const
```

AST · строки 22–39

```
24 Объявляет — TArray<UObject*> ToolProperties;
25 Объявляет — const UMetaHumanCharacterEditorHeadModelTool* HeadModelTool = Cast<UMetaHumanCharacterEditorHeadModelTool>(Tool);
26 Если (IsValid(HeadModelTool))
28   Объявляет — constexpr bool bOnlyEnabled = true;
29   Записывает в ToolProperties значение HeadModelTool->GetToolProperties(bOnlyEnabled)
32 Объявляет — UObject* const* SubToolProperties = Algo::FindByPredicate(ToolProperties, [](UObject* ToolProperty) { return IsValid(Cast<UMetaHumanCharacterHeadModelSubToolBase>(ToolProperty)); });
38 Возвращает SubToolProperties ? Cast<UInteractiveToolPropertySet>(*SubToolProperties) : nullptr
```

<a id="sym-492295"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetToolProperties::__anon04b43f0c0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 34 · function

```
SMetaHumanCharacterEditorHeadModelToolView::GetToolProperties::__anon04b43f0c0102(UObject* ToolProperty)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Возвращает IsValid(Cast<UMetaHumanCharacterHeadModelSubToolBase>(ToolProperty))
```

<a id="sym-492296"></a>

## SMetaHumanCharacterEditorHeadModelToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 41 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::MakeToolView()
```

AST · строки 41–80

```
43 Если (ToolViewScrollBox.IsValid())
45   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TeethSubToolView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorHeadModelToolView::GetTeethSubToolViewVisibility) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EyelashesSubToolView, SVerticalBox) .Visibility(this, &SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSubToolViewVisibility) ] ]
65   Вызывает MakeTeethSubToolView()
66   Вызывает MakeEyelashesSubToolView()
68   Объявляет — UMetaHumanCharacterHeadModelSubToolBase* EnabledSubToolProperties = Cast<UMetaHumanCharacterHeadModelSubToolBase>(GetToolProperties());
69   Если (EnabledSubToolProperties)
71     Объявляет — UMetaHumanCharacterEditorHeadModelTool* HeadTool = Cast<UMetaHumanCharacterEditorHeadModelTool>(Tool);
72     Если (HeadTool)
74       Вызывает HeadTool->SetEnabledSubTool(EnabledSubToolProperties, true)
78   Вызывает Tool.Pin()->OnPropertySetsModified.AddSP(this, &SMetaHumanCharacterEditorHeadModelToolView::OnPropertySetsModified)
```

<a id="sym-492297"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnPropertySetsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 82 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::OnPropertySetsModified()
```

AST · строки 82–106

```
84 Объявляет — UMetaHumanCharacterHeadModelSubToolBase* EnabledSubToolProperties = Cast<UMetaHumanCharacterHeadModelSubToolBase>(GetToolProperties());
85 Если (EnabledSubToolProperties)
87   Объявляет — UMetaHumanCharacterEditorHeadModelTool* HeadTool = Cast<UMetaHumanCharacterEditorHeadModelTool>(Tool);
88   Если (HeadTool)
90     Вызывает HeadTool->SetEnabledSubTool(EnabledSubToolProperties, true)
92     Объявляет — TArray<UObject*> AllSubToolProperties = Tool->GetToolProperties(false);
93     Цикл — for (int32 Ind = 0; Ind < AllSubToolProperties.Num(); ++Ind)
95       Если (AllSubToolProperties[Ind] != EnabledSubToolProperties)
97         Объявляет — UMetaHumanCharacterHeadModelSubToolBase* SubTool = Cast<UMetaHumanCharacterHeadModelSubToolBase>(AllSubToolProperties[Ind]);
98         Если (SubTool)
100           Вызывает HeadTool->SetEnabledSubTool(SubTool, false)
```

<a id="sym-492298"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 108 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesProperties() const
```

AST · строки 108–118

```
110 Объявляет — UMetaHumanCharacterHeadModelEyelashesProperties* EyelashesToolProperties = nullptr;
111 Если (Tool.IsValid())
113   Объявляет — constexpr bool bOnlyEnabled = false;
114   Вызывает Tool->GetToolProperties(bOnlyEnabled).FindItemByClass<UMetaHumanCharacterHeadModelEyelashesProperties>(&EyelashesToolProperties)
117 Возвращает EyelashesToolProperties
```

<a id="sym-492299"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetTeethProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 120 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadModelToolView::GetTeethProperties() const
```

AST · строки 120–130

```
122 Объявляет — UMetaHumanCharacterHeadModelTeethProperties* TeethToolProperties = nullptr;
123 Если (Tool.IsValid())
125   Объявляет — constexpr bool bOnlyEnabled = false;
126   Вызывает Tool->GetToolProperties(bOnlyEnabled).FindItemByClass<UMetaHumanCharacterHeadModelTeethProperties>(&TeethToolProperties)
129 Возвращает TeethToolProperties
```

<a id="sym-492300"></a>

## SMetaHumanCharacterEditorHeadModelToolView::MakeEyelashesSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 132 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::MakeEyelashesSubToolView()
```

AST · строки 132–156

```
134 Если (EyelashesSubToolView.IsValid())
136   Операция — EyelashesSubToolView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyelashesSubToolViewStyleSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateEyelashesSubToolViewMaterialSection() ] ]
```

<a id="sym-492301"></a>

## SMetaHumanCharacterEditorHeadModelToolView::MakeTeethSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 158 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::MakeTeethSubToolView()
```

AST · строки 158–175

```
160 Если (TeethSubToolView.IsValid())
162   Операция — TeethSubToolView->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateTeethSubToolViewParametersSection() ] ]
```

<a id="sym-492302"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewStyleSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 177 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewStyleSection()
```

AST · строки 177–209

```
179 Объявляет — UMetaHumanCharacterHeadModelEyelashesProperties* HeadModelProperties = Cast<UMetaHumanCharacterHeadModelEyelashesProperties>(GetEyelashesProperties());
180 Объявляет — FMetaHumanCharacterEyelashesProperties* EyelashesProperties = IsValid(HeadModelProperties) ? &HeadModelProperties->Eyelashes : nullptr;
181 Если (!EyelashesProperties)
183   Возвращает SNullWidget::NullWidget
186 Объявляет — FProperty* TypeProperty = FMetaHumanCharacterEyelashesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyelashesProperties, Type));
187 Объявляет — const TSharedRef<SWidget> EyelashesStyleWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("EyelashesStyleSectionLabel", "Style")) .Content() [ SNew(SVerticalBox) // Type combo box section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorTileView<EMetaHumanCharacterEyelashesType>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSectionBrush) .OnSelectionChanged(this, &SMetaHumanCharacterEditorHeadModelToolView::OnEnumPropertyValueChanged, TypeProperty, static_cast<void*>(EyelashesProperties)) .InitiallySelectedItem(EyelashesProperties->Type) ] ];
208 Возвращает EyelashesStyleWidget
```

<a id="sym-492303"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewMaterialSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 211 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewMaterialSection()
```

AST · строки 211–242

```
213 Объявляет — UMetaHumanCharacterHeadModelEyelashesProperties* HeadModelProperties = Cast<UMetaHumanCharacterHeadModelEyelashesProperties>(GetEyelashesProperties());
214 Объявляет — FMetaHumanCharacterEyelashesProperties* EyelashesProperties = IsValid(HeadModelProperties) ? &HeadModelProperties->Eyelashes : nullptr;
215 Если (!EyelashesProperties)
217   Возвращает SNullWidget::NullWidget
220 Объявляет — FProperty* EnableGroomsProperty = FMetaHumanCharacterEyelashesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyelashesProperties, bEnableGrooms));
222 Объявляет — const void* EyelashesPropertiesDefault = &HeadModelProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterHeadModelEyelashesProperties>()->Eyelashes;
224 Объявляет — const TSharedRef<SWidget> EyelashesMaterialWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("EyelashesMaterialSectionLabel", "Grooms")) .Content() [ SNew(SVerticalBox) // Toggle eyelashes grooming + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyCheckBoxWidget(EnableGroomsProperty->GetDisplayNameText(), EnableGroomsProperty, EyelashesProperties, EyelashesPropertiesDefault) ] ];
241 Возвращает EyelashesMaterialWidget
```

<a id="sym-492304"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateTeethSubToolViewParametersSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 245 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadModelToolView::CreateTeethSubToolViewParametersSection()
```

AST · строки 245–367

```
247 Объявляет — UMetaHumanCharacterHeadModelTeethProperties* HeadModelProperties = Cast<UMetaHumanCharacterHeadModelTeethProperties>(GetTeethProperties());
248 Объявляет — FMetaHumanCharacterTeethProperties* TeethProperties = IsValid(HeadModelProperties) ? &HeadModelProperties->Teeth : nullptr;
249 Если (!TeethProperties)
251   Возвращает SNullWidget::NullWidget
254 Объявляет — FProperty* EditablePropertyProperty = UMetaHumanCharacterHeadModelTeethProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterHeadModelTeethProperties, EditableProperty));
255 Объявляет — FProperty* VariationProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, Variation));
256 Объявляет — FProperty* JawOpenProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterTeethProperties, JawOpen));
258 Объявляет — const FString EditableTeethPropertyName = StaticEnum<EMetaHumanCharacterTeethPropertyType>()->GetAuthoredNameStringByValue(static_cast<int64>(HeadModelProperties->EditableProperty));
259 Объявляет — FProperty* TeethProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(*EditableTeethPropertyName);
261 Объявляет — const void* TeethPropertiesDefault = &HeadModelProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterHeadModelTeethProperties>()->Teeth;
263 Объявляет — const TSharedRef<SWidget> TeetParametersWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("TeethParametersSectionLabel", "Parameters")) .Content() [ SNew(SVerticalBox) // Teeth panel section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorTeethSlidersPanel) .OnTeethSliderPropertyEdited(this, &SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderPropertyEdited) .OnTeethSliderValueChanged(this, &SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderValueChanged, static_cast<void*>(TeethProperties)) .OnGetTeethSliderValue(this, &SMetaHumanCharacterEditorHeadModelToolView::GetFloatPropertyValue, static_cast<void*>(TeethProperties)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ] // Teeth Editable Property section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(4.f, 2.f) .AutoWidth() [ SAssignNew(TeethEditablePropertyComboBox, SMetaHumanCharacterEditorComboBox<EMetaHumanCharacterTeethPropertyType>) .CurrentValue_Lambda([this, EditablePropertyProperty, HeadModelProperties]() { return GetEnumPropertyValue<EMetaHumanCharacterTeethPropertyType>(EditablePropertyProperty, HeadModelProperties); }) .OnSelectionChanged(this, &SMetaHumanCharacterEditorHeadModelToolView::OnTeethEditablePropertyValueChanged, EditablePropertyProperty, static_cast<void*>(HeadModelProperties)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(62.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(120.f) [ SAssignNew(TeethEditablePropertyBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyNumericEntry(TeethProperty, TeethProperties) ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(TeethProperty, TeethProperties, TeethPropertiesDefault) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ] // Variation spin box section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(VariationProperty->GetDisplayNameText(), VariationProperty, TeethProperties, TeethPropertiesDefault) ] // JawOpen spin box section +SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(JawOpenProperty->GetDisplayNameText(), JawOpenProperty, TeethProperties, TeethPropertiesDefault) ] ];
366 Возвращает TeetParametersWidget
```

<a id="sym-492305"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateTeethSubToolViewParametersSection::__anon04b43f0c0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 306 · function

```
SMetaHumanCharacterEditorHeadModelToolView::CreateTeethSubToolViewParametersSection::__anon04b43f0c0202()
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this, EditablePropertyProperty, HeadModelProperties]
307 Возвращает GetEnumPropertyValue<EMetaHumanCharacterTeethPropertyType>(EditablePropertyProperty, HeadModelProperties)
```

<a id="sym-492306"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderPropertyEdited

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 369 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderPropertyEdited(FProperty * Property)
```

AST · строки 369–380

```
371 Объявляет — const UEnum* EnumPtr = StaticEnum<EMetaHumanCharacterTeethPropertyType>();
372 Если (TeethEditablePropertyComboBox.IsValid() && EnumPtr)
374   Объявляет — const int64 EnumValue = EnumPtr->GetValueByName(*Property->GetName());
375   Объявляет — const EMetaHumanCharacterTeethPropertyType TeethPropertyType = static_cast<EMetaHumanCharacterTeethPropertyType>(EnumValue);
376   Вызывает TeethEditablePropertyComboBox->SetSelectedItem(TeethPropertyType)
378   Вызывает OnPreEditChangeProperty(Property, *Property->GetName())
```

<a id="sym-492307"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnTeethEditablePropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 382 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::OnTeethEditablePropertyValueChanged(uint8 Value,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 382–405

```
384 Объявляет — UMetaHumanCharacterHeadModelTeethProperties* HeadModelProperties = Cast<UMetaHumanCharacterHeadModelTeethProperties>(GetTeethProperties());
385 Объявляет — FMetaHumanCharacterTeethProperties* TeethProperties = IsValid(HeadModelProperties) ? &HeadModelProperties->Teeth : nullptr;
386 Если (!TeethProperties)
388   Завершает вызов без значения
391 Если (TeethEditablePropertyBox.IsValid())
393   Объявляет — const FString TeethPropertyName = StaticEnum<EMetaHumanCharacterTeethPropertyType>()->GetAuthoredNameStringByValue(Value);
394   Объявляет — FProperty* TeethProperty = FMetaHumanCharacterTeethProperties::StaticStruct()->FindPropertyByName(*TeethPropertyName);
396   Вызывает TeethEditablePropertyBox->ClearChildren()
397   Операция — TeethEditablePropertyBox->AddSlot() .AutoHeight() [ CreatePropertyNumericEntry(TeethProperty, TeethProperties) ]
404 Вызывает OnEnumPropertyValueChanged(Value, Property, PropertyContainerPtr)
```

<a id="sym-492308"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 407 · function

```
void SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderValueChanged(const float Value,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

Передаёт управление OnFloatPropertyValueChanged с аргументами Value, bIsInteractive, Property, PropertyContainerPtr. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает OnFloatPropertyValueChanged(Value, bIsInteractive, Property, PropertyContainerPtr)
```

<a id="sym-492309"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 412 · function

```
const FSlateBrush * SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSectionBrush(uint8 InItem)
```

AST · строки 412–417

```
414 Объявляет — const FString EyelashesMaskName = StaticEnum<EMetaHumanCharacterEyelashesType>()->GetAuthoredNameStringByValue(InItem);
415 Объявляет — const FString EyelashesMaskBrushName = FString::Format(TEXT("Eyelashes.{0}"), { EyelashesMaskName });
416 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*EyelashesMaskBrushName)
```

<a id="sym-492310"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetTeethSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 419 · function

```
const FSlateBrush * SMetaHumanCharacterEditorHeadModelToolView::GetTeethSectionBrush(uint8 InItem)
```

AST · строки 419–425

```
422 Объявляет — const FString TeethMaskName = StaticEnum<EMetaHumanCharacterTeethType>()->GetAuthoredNameStringByValue(InItem);
423 Объявляет — const FString TeethMaskBrushName = FString::Format(TEXT("Teeth.{0}"), { TeethMaskName });
424 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*TeethMaskBrushName)
```

<a id="sym-492311"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 427 · function

```
EVisibility SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSubToolViewVisibility() const
```

AST · строки 427–431

```
429 Объявляет — const bool bIsVisible = IsValid(Cast<UMetaHumanCharacterHeadModelEyelashesProperties>(GetToolProperties()));
430 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492312"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetTeethSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.cpp, строка 433 · function

```
EVisibility SMetaHumanCharacterEditorHeadModelToolView::GetTeethSubToolViewVisibility() const
```

AST · строки 433–437

```
435 Объявляет — const bool bIsVisible = IsValid(Cast<UMetaHumanCharacterHeadModelTeethProperties>(GetToolProperties()));
436 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492313"></a>

## SMetaHumanCharacterEditorHeadModelToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 18 · function

```
SMetaHumanCharacterEditorHeadModelToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorHeadModelToolView)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-492314"></a>

## SMetaHumanCharacterEditorHeadModelToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 21 · prototype

```
SMetaHumanCharacterEditorHeadModelToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492315"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 28 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadModelToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492294)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492316"></a>

## SMetaHumanCharacterEditorHeadModelToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 29 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492296)

<a id="sym-492317"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 34 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492298)

Комментарий исходника

```
Gets the Head Model Eyelashes subtool properties.
```

<a id="sym-492318"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetTeethProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 37 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorHeadModelToolView::GetTeethProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492299)

Комментарий исходника

```
Gets the Head Model Teeth subtool properties.
```

<a id="sym-492319"></a>

## SMetaHumanCharacterEditorHeadModelToolView::MakeEyelashesSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 40 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::MakeEyelashesSubToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492300)

Комментарий исходника

```
Makes the Eyelashes subtool view.
```

<a id="sym-492320"></a>

## SMetaHumanCharacterEditorHeadModelToolView::MakeTeethSubToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 43 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::MakeTeethSubToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492301)

Комментарий исходника

```
Makes the Teeth subtool view.
```

<a id="sym-492321"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnPropertySetsModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 46 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::OnPropertySetsModified()
```

[Разбор связанной реализации](symbols-0493.md#sym-492297)

Комментарий исходника

```
gets called when the subtool changes
```

<a id="sym-492322"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewStyleSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 49 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewStyleSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492302)

Комментарий исходника

```
Creates the section widget for showing the Eyelashes style properties.
```

<a id="sym-492323"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewMaterialSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 52 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadModelToolView::CreateEyelashesSubToolViewMaterialSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492303)

Комментарий исходника

```
Creates the section widget for showing the Eyelashes material properties.
```

<a id="sym-492324"></a>

## SMetaHumanCharacterEditorHeadModelToolView::CreateTeethSubToolViewParametersSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 55 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorHeadModelToolView::CreateTeethSubToolViewParametersSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492304)

Комментарий исходника

```
Creates the section widget for showing the Teeth parameters properties.
```

<a id="sym-492325"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderPropertyEdited

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 58 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderPropertyEdited(FProperty * Property)
```

[Разбор связанной реализации](symbols-0493.md#sym-492306)

Комментарий исходника

```
Called when a property is being edited on a teeth slider.
```

<a id="sym-492326"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnTeethEditablePropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 61 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::OnTeethEditablePropertyValueChanged(uint8 Value,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492307)

Комментарий исходника

```
Called when the teeth editable property has changed.
```

<a id="sym-492327"></a>

## SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 64 · prototype

```
void SMetaHumanCharacterEditorHeadModelToolView::OnTeethSliderValueChanged(const float Value,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492308)

Комментарий исходника

```
Called when the value of a property has been changed on a teeth slider.
```

<a id="sym-492328"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 67 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492309)

Комментарий исходника

```
Gets the Eyelashes section brush according to the given item value.
```

<a id="sym-492329"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetTeethSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 70 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorHeadModelToolView::GetTeethSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492310)

Комментарий исходника

```
Gets the Teeth section brush according to the given item value.
```

<a id="sym-492330"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 73 · prototype

```
EVisibility SMetaHumanCharacterEditorHeadModelToolView::GetEyelashesSubToolViewVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492311)

Комментарий исходника

```
Gets the visibility for the Eyelashes subtool view.
```

<a id="sym-492331"></a>

## SMetaHumanCharacterEditorHeadModelToolView::GetTeethSubToolViewVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorHeadModelToolView.h, строка 76 · prototype

```
EVisibility SMetaHumanCharacterEditorHeadModelToolView::GetTeethSubToolViewVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492312)

Комментарий исходника

```
Gets the visibility for the Teeth subtool view.
```

<a id="sym-492332"></a>

## SMetaHumanCharacterEditorImportToolView::CreateImportToolViewWarningSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 21 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportToolView::CreateImportToolViewWarningSection()
```

AST · строки 21–35

```
23 Объявляет — const TSharedRef<SWidget> WarningSectionWidget = SNew(SBox) .Padding(8.f) [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorImportToolView::GetWarningText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .AutoWrapText(true) .Visibility(this, &SMetaHumanCharacterEditorImportToolView::GetWarningVisibility) ];
34 Возвращает WarningSectionWidget
```

<a id="sym-492333"></a>

## SMetaHumanCharacterEditorImportToolView::CreateImportToolViewButtonSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 37 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportToolView::CreateImportToolViewButtonSection()
```

AST · строки 37–72

```
39 Объявляет — const TSharedRef<SWidget> ImportSectionWidget = SNew(SBorder) .Padding(-4.f) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ActiveToolLabel")) [ SNew(SVerticalBox) // Import button section + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(10.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .IsEnabled(this, &SMetaHumanCharacterEditorImportToolView::IsImportButtonEnabled) .OnClicked(this, &SMetaHumanCharacterEditorImportToolView::OnImportButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorImportToolView::GetImportButtonText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ];
71 Возвращает ImportSectionWidget
```

<a id="sym-492334"></a>

## SMetaHumanCharacterEditorImportToolView::GetImportButtonText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 74 · function

```
FText SMetaHumanCharacterEditorImportToolView::GetImportButtonText() const
```

Возвращает результат LOCTEXT с аргументами "ImportButtonText", "Apply". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LOCTEXT("ImportButtonText", "Apply")
```

<a id="sym-492335"></a>

## SMetaHumanCharacterEditorImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 79 · function

```
FText SMetaHumanCharacterEditorImportToolView::GetWarningText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FText::GetEmpty()
```

<a id="sym-492336"></a>

## SMetaHumanCharacterEditorImportToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 84 · function

```
EVisibility SMetaHumanCharacterEditorImportToolView::GetWarningVisibility() const
```

AST · строки 84–87

```
86 Возвращает GetWarningText().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-492337"></a>

## SMetaHumanCharacterEditorInternalImportToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 89 · function

```
void SMetaHumanCharacterEditorInternalImportToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorImportTool * InTool)
```

AST · строки 89–92

```
91 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492338"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 94 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorInternalImportToolView::GetToolProperties() const
```

AST · строки 94–98

```
96 Объявляет — const UMetaHumanCharacterEditorImportTool* ImportTool = Cast<UMetaHumanCharacterEditorImportTool>(Tool);
97 Возвращает IsValid(ImportTool) ? ImportTool->GetImportToolProperties() : nullptr
```

<a id="sym-492339"></a>

## SMetaHumanCharacterEditorInternalImportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 100 · function

```
void SMetaHumanCharacterEditorInternalImportToolView::MakeToolView()
```

AST · строки 100–127

```
102 Если (ToolViewScrollBox.IsValid())
104   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolViewWarningSection() ] ]
118 Если (ToolViewMainBox.IsValid())
120   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateImportToolViewButtonSection() ]
```

<a id="sym-492340"></a>

## SMetaHumanCharacterEditorInternalImportToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 129 · function

```
void SMetaHumanCharacterEditorInternalImportToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 129–135

```
131 Если (PropertyAboutToChange)
133   Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492341"></a>

## SMetaHumanCharacterEditorInternalImportToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 137 · function

```
void SMetaHumanCharacterEditorInternalImportToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 137–144

```
139 Если (PropertyThatChanged)
141   Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
142   Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492342"></a>

## SMetaHumanCharacterEditorInternalImportToolView::CreateImportToolToolbarSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 146 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorInternalImportToolView::CreateImportToolToolbarSection()
```

AST · строки 146–188

```
148 Объявляет — UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties());
149 Если (!ImportToolProperties)
151   Возвращает SNullWidget::NullWidget
154 Объявляет — TSharedRef<SSegmentedControl<EMetaHumanImportToolMode>> ModeSelectionWidget = SNew(SSegmentedControl<EMetaHumanImportToolMode>) .Value(this, &SMetaHumanCharacterEditorInternalImportToolView::GetImportToolMode) .OnValueChanged(this, &SMetaHumanCharacterEditorInternalImportToolView::OnImportToolModeChanged);
159 Перебор — for (const EMetaHumanImportToolMode Mode : TEnumRange<EMetaHumanImportToolMode>())
161   Объявляет — FText SectionLabelText = FText::GetEmpty();
162   Выбор ветви — switch (Mode)
164     Ветка default
165     Ветка EMetaHumanImportToolMode::MeshFit
166       Записывает в SectionLabelText значение LOCTEXT("ImportToolMode_MeshFitLabel", "Mesh Fit")
167       Выходит из ближайшего цикла или switch — break;
168     Ветка EMetaHumanImportToolMode::Replace
169       Записывает в SectionLabelText значение LOCTEXT("ImportToolMode_ReplaceLabel", "Replace")
170       Выходит из ближайшего цикла или switch — break;
173   Вызывает ModeSelectionWidget->AddSlot(Mode) .Text(SectionLabelText)
177 Объявляет — const TSharedRef<SWidget> ToolbarSectionWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ ModeSelectionWidget ];
187 Возвращает ToolbarSectionWidget
```

<a id="sym-492343"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetImportToolMode

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 190 · function

```
EMetaHumanImportToolMode SMetaHumanCharacterEditorInternalImportToolView::GetImportToolMode() const
```

AST · строки 190–198

```
192 Если (const UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties()))
194   Возвращает ImportToolProperties->Mode
197 Возвращает EMetaHumanImportToolMode::MeshFit
```

<a id="sym-492344"></a>

## SMetaHumanCharacterEditorInternalImportToolView::OnImportToolModeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 200 · function

```
void SMetaHumanCharacterEditorInternalImportToolView::OnImportToolModeChanged(EMetaHumanImportToolMode Mode)
```

AST · строки 200–206

```
202 Если (UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties()))
204   Записывает в ImportToolProperties->Mode значение Mode
```

<a id="sym-492345"></a>

## SMetaHumanCharacterEditorInternalImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 208 · function

```
bool SMetaHumanCharacterEditorInternalImportToolView::IsImportButtonEnabled() const
```

AST · строки 208–212

```
210 Объявляет — UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties());
211 Возвращает ImportToolProperties && ImportToolProperties->CanImportMesh()
```

<a id="sym-492346"></a>

## SMetaHumanCharacterEditorInternalImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 214 · function

```
FReply SMetaHumanCharacterEditorInternalImportToolView::OnImportButtonClicked()
```

AST · строки 214–223

```
216 Объявляет — UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties());
217 Если (IsValid(ImportToolProperties))
219   Вызывает ImportToolProperties->ImportMesh()
222 Возвращает FReply::Handled()
```

<a id="sym-492347"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 225 · function

```
FText SMetaHumanCharacterEditorInternalImportToolView::GetWarningText() const
```

Возвращает результат LOCTEXT с аргументами "HeadImportWarning", "Conforming will reposition Head joints and vertices to best align Head and Body.\n\nThe originating File or Asset won’t be modified.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает LOCTEXT("HeadImportWarning", "Conforming will reposition Head joints and vertices to best align Head and Body.\n\nThe originating File or Asset won’t be modified.")
```

<a id="sym-492348"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetImportToolModeVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 230 · function

```
EVisibility SMetaHumanCharacterEditorInternalImportToolView::GetImportToolModeVisibility(EMetaHumanImportToolMode Mode) const
```

AST · строки 230–235

```
232 Объявляет — const UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties());
233 Объявляет — const bool bIsVisible = ImportToolProperties && ImportToolProperties->Mode == Mode;
234 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492349"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 237 · function

```
void SMetaHumanCharacterEditorImportFromDNAToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorImportTool * InTool)
```

AST · строки 237–240

```
239 Вызывает SMetaHumanCharacterEditorInternalImportToolView::Construct(SMetaHumanCharacterEditorInternalImportToolView::FArguments(), InTool)
```

<a id="sym-492350"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 242 · function

```
void SMetaHumanCharacterEditorImportFromDNAToolView::MakeToolView()
```

AST · строки 242–297

```
244 Если (ToolViewScrollBox.IsValid())
246   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolToolbarSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolViewWarningSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportLoadDNAAssetsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportBodyMeshSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportBodyJointsSection() ] ]
288 Если (ToolViewMainBox.IsValid())
290   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateImportToolViewButtonSection() ]
```

<a id="sym-492351"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 299 · function

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsImportButtonEnabled() const
```

AST · строки 299–314

```
301 Объявляет — const UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
302 Если (ImportFromDNAProperties)
304   Выбор ветви — switch (ImportFromDNAProperties->Mode)
306     Ветка EMetaHumanImportToolMode::MeshFit
307       Возвращает ImportFromDNAProperties->CanConform()
308     Ветка EMetaHumanImportToolMode::Replace
309       Возвращает ImportFromDNAProperties->CanImportMesh()
313 Возвращает false
```

<a id="sym-492352"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 316 · function

```
FReply SMetaHumanCharacterEditorImportFromDNAToolView::OnImportButtonClicked()
```

AST · строки 316–347

```
318 Объявляет — UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
319 Если (ImportFromDNAProperties)
321   Выбор ветви — switch (ImportFromDNAProperties->Mode)
323     Ветка EMetaHumanImportToolMode::MeshFit
324       Вызывает ImportFromDNAProperties->Conform()
325       Выходит из ближайшего цикла или switch — break;
326     Ветка EMetaHumanImportToolMode::Replace
327       Если (ImportFromDNAProperties->ImportOptions.bImportWholeRig)
329         Вызывает ImportFromDNAProperties->ImportWholeRig()
331       Иначе
333         Если (ImportFromDNAProperties->bReplaceMesh)
335           Вызывает ImportFromDNAProperties->ImportMesh()
337         Если (ImportFromDNAProperties->bReplaceBodyJoints)
339           Вызывает ImportFromDNAProperties->ImportJoints()
342       Выходит из ближайшего цикла или switch — break;
346 Возвращает FReply::Handled()
```

<a id="sym-492353"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 349 · function

```
FText SMetaHumanCharacterEditorImportFromDNAToolView::GetWarningText() const
```

AST · строки 349–364

```
351 Объявляет — const UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties());
352 Если (ImportToolProperties)
354   Выбор ветви — switch (ImportToolProperties->Mode)
356     Ветка EMetaHumanImportToolMode::MeshFit
357       Возвращает LOCTEXT("DNAImportMeshFitWarningText", "Use DNA files to load an exact MetaHuman face and/or body with all its custom rig work intact. Use this to reuse characters from other projects or preserve modifications made in external tools.")
358     Ветка EMetaHumanImportToolMode::Replace
359       Возвращает LOCTEXT("DNAImportReplaceWarningText", "Import custom meshes and/or joint hierarchies to replace the existing MetaHuman face or body. Use this to bring in externally modified geometry or rigs while preserving compatibility with the MetaHuman system.")
363 Возвращает FText::GetEmpty()
```

<a id="sym-492354"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportLoadDNAAssetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 366 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportLoadDNAAssetsSection()
```

AST · строки 366–494

```
368 Объявляет — UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
369 Объявляет — FConformBodyParams* BodyParams = IsValid(ImportFromDNAProperties) ? &ImportFromDNAProperties->BodyParams : nullptr;
370 Объявляет — FImportFromDNAParams* ImportFromDNAParams = IsValid(ImportFromDNAProperties) ? &ImportFromDNAProperties->ImportOptions : nullptr;
371 Если (!BodyParams || !ImportFromDNAParams)
373   Возвращает SNullWidget::NullWidget
376 Объявляет — UStruct* BodyStruct = FConformBodyParams::StaticStruct();
377 Объявляет — UStruct* ImportStruct = FImportFromDNAParams::StaticStruct();
379 Объявляет — FProperty* DNAHeadProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, DNAHead));
380 Объявляет — FProperty* DNABodyProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, DNABody));
381 Объявляет — FProperty* AlignScaleProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, bAlignScale));
382 Объявляет — FProperty* AlignRotationProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, bAlignRotation));
383 Объявляет — FProperty* AlignTranslationProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, bAlignTranslation));
384 Объявляет — FProperty* ImportWholeRigProperty = ImportStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FImportFromDNAParams, bImportWholeRig));
385 Объявляет — FProperty* EstimateJointsFromMeshProperty = BodyStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bEstimateJointsFromMesh));
386 Объявляет — FProperty* IsolateHeadFromBodyProperty = ImportStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FImportFromDNAParams, bIsolateHeadFromBody));
388 Объявляет — const void* ImportFromDNAPropertiesDefault = ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>();
389 Объявляет — const void* BodyParamsDefault = &ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>()->BodyParams;
390 Объявляет — const void* ImportOptionsDefault = &ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>()->ImportOptions;
392 Объявляет — TSharedRef<SWidget> DNABodyWidget = CreatePropertyDefaultWidget(DNABodyProperty->GetDisplayNameText(), DNABodyProperty, ImportFromDNAProperties, this);
393 Вызывает DNABodyWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromDNAToolView::IsDNABodyEnabled))
395 Объявляет — TSharedRef<SWidget> ImportWholeRigWidget = CreatePropertyCheckBoxWidget(ImportWholeRigProperty->GetDisplayNameText(), ImportWholeRigProperty, ImportFromDNAParams, ImportOptionsDefault);
396 Вызывает ImportWholeRigWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(ImportFromDNAProperties, &UMetaHumanCharacterImportFromDNAProperties::CanImportWholeRig)))
397 Вызывает ImportWholeRigWidget->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SMetaHumanCharacterEditorImportFromDNAToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::Replace))
399 Объявляет — const TSharedRef<SWidget> LoadDNAAssetsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("LoadDNAAssetsSectionLabel", "Files")) .Content() [ SNew(SVerticalBox) // DNA Head + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyDefaultWidget(DNAHeadProperty->GetDisplayNameText(), DNAHeadProperty, ImportFromDNAProperties, this) ] // DNA Body + SVerticalBox::Slot() .AutoHeight() [ DNABodyWidget ] // Import Whole Rig + SVerticalBox::Slot() .AutoHeight() [ ImportWholeRigWidget ] // Head Options section +SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromDNAHeadAlignSectionLabel", "Head Options")) .Visibility(this, &SMetaHumanCharacterEditorImportFromDNAToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::MeshFit) .RoundedBorders(false) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .Content() [ SNew(SVerticalBox) // Align Scale + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(AlignScaleProperty->GetDisplayNameText(), AlignScaleProperty, ImportFromDNAProperties, ImportFromDNAPropertiesDefault) ] // Align Rotation + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(AlignRotationProperty->GetDisplayNameText(), AlignRotationProperty, ImportFromDNAProperties, ImportFromDNAPropertiesDefault) ] // Align Translation + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(AlignTranslationProperty->GetDisplayNameText(), AlignTranslationProperty, ImportFromDNAProperties, ImportFromDNAPropertiesDefault) ] ] ] // Advanced section + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromDNAAdvancedSectionLabel", "Advanced")) .Visibility(this, &SMetaHumanCharacterEditorImportFromDNAToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::MeshFit) .RoundedBorders(false) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .Content() [ SNew(SVerticalBox) // Estimate Joints from Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(EstimateJointsFromMeshProperty->GetDisplayNameText(), EstimateJointsFromMeshProperty, BodyParams, BodyParamsDefault) ] // Adopt Custom Neck + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(IsolateHeadFromBodyProperty->GetDisplayNameText(), IsolateHeadFromBodyProperty, ImportFromDNAParams, ImportOptionsDefault) ] ] ] ];
493 Возвращает LoadDNAAssetsSectionWidget
```

<a id="sym-492355"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 496 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyMeshSection()
```

AST · строки 496–543

```
498 Объявляет — UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
499 Объявляет — FConformBodyParams* BodyParams = IsValid(ImportFromDNAProperties) ? &ImportFromDNAProperties->BodyParams : nullptr;
500 Если (!BodyParams)
502   Возвращает SNullWidget::NullWidget
505 Объявляет — UStruct* Struct = FConformBodyParams::StaticStruct();
507 Объявляет — FProperty* ReplaceMeshProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, bReplaceMesh));
508 Объявляет — FProperty* AutoRigHelperJointsProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bAutoRigHelperJoints));
510 Объявляет — const void* ImportFromDNAPropertiesDefault = ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>();
511 Объявляет — const void* BodyParamsDefault = &ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>()->BodyParams;
513 Объявляет — TSharedRef<SWidget> ReplaceMeshWidget = CreatePropertyCheckBoxWidget(ReplaceMeshProperty->GetDisplayNameText(), ReplaceMeshProperty, ImportFromDNAProperties, ImportFromDNAPropertiesDefault);
514 Вызывает ReplaceMeshWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromDNAToolView::IsReplaceMeshEnabled))
516 Объявляет — TSharedRef<SWidget> AutoRigHelperJointsWidget = CreatePropertyCheckBoxWidget(AutoRigHelperJointsProperty->GetDisplayNameText(), AutoRigHelperJointsProperty, BodyParams, BodyParamsDefault);
517 Вызывает AutoRigHelperJointsWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromDNAToolView::IsAutoRigHelperJointsEnabled))
519 Объявляет — const TSharedRef<SWidget> BodyMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromDNABodyMeshSectionLabel", "Body Mesh")) .Visibility(this, &SMetaHumanCharacterEditorImportFromDNAToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::Replace) .Content() [ SNew(SVerticalBox) // Replace Mesh + SVerticalBox::Slot() .AutoHeight() [ ReplaceMeshWidget ] // Auto-Rig Helper Joints + SVerticalBox::Slot() .AutoHeight() [ AutoRigHelperJointsWidget ] ];
542 Возвращает BodyMeshSectionWidget
```

<a id="sym-492356"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyJointsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 545 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyJointsSection()
```

AST · строки 545–592

```
547 Объявляет — UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
548 Объявляет — FConformBodyParams* BodyParams = IsValid(ImportFromDNAProperties) ? &ImportFromDNAProperties->BodyParams : nullptr;
549 Если (!BodyParams)
551   Возвращает SNullWidget::NullWidget
554 Объявляет — UStruct* Struct = FConformBodyParams::StaticStruct();
556 Объявляет — FProperty* ReplaceBodyJointsProperty = UMetaHumanCharacterImportFromDNAProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromDNAProperties, bReplaceBodyJoints));
557 Объявляет — FProperty* ImportHelperJointsProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bImportHelperJoints));
559 Объявляет — const void* ImportFromDNAPropertiesDefault = ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>();
560 Объявляет — const void* BodyParamsDefault = &ImportFromDNAProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromDNAProperties>()->BodyParams;
562 Объявляет — TSharedRef<SWidget> ReplaceBodyJointsWidget = CreatePropertyCheckBoxWidget(ReplaceBodyJointsProperty->GetDisplayNameText(), ReplaceBodyJointsProperty, ImportFromDNAProperties, ImportFromDNAPropertiesDefault);
563 Вызывает ReplaceBodyJointsWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(ImportFromDNAProperties, &UMetaHumanCharacterImportFromDNAProperties::CanImportJoints)))
565 Объявляет — TSharedRef<SWidget> ImportHelperJointsWidget = CreatePropertyCheckBoxWidget(ImportHelperJointsProperty->GetDisplayNameText(), ImportHelperJointsProperty, BodyParams, BodyParamsDefault);
566 Вызывает ImportHelperJointsWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromDNAToolView::IsImportHelperJointsEnabled))
568 Объявляет — const TSharedRef<SWidget> BodyJointsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromDNABodyJointsSectionLabel", "Body Joints")) .Visibility(this, &SMetaHumanCharacterEditorImportFromDNAToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::Replace) .Content() [ SNew(SVerticalBox) // Replace Body Joints + SVerticalBox::Slot() .AutoHeight() [ ReplaceBodyJointsWidget ] // Import Helper Joints + SVerticalBox::Slot() .AutoHeight() [ ImportHelperJointsWidget ] ];
591 Возвращает BodyJointsSectionWidget
```

<a id="sym-492357"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsDNABodyEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 594 · function

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsDNABodyEnabled() const
```

AST · строки 594–598

```
596 Объявляет — const UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
597 Возвращает ImportFromDNAProperties && !ImportFromDNAProperties->ImportOptions.bIsolateHeadFromBody
```

<a id="sym-492358"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsReplaceMeshEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 600 · function

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsReplaceMeshEnabled() const
```

AST · строки 600–607

```
602 Объявляет — const UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
603 Возвращает ImportFromDNAProperties && !ImportFromDNAProperties->ImportOptions.bImportWholeRig && ImportFromDNAProperties->CanImportMesh()
```

<a id="sym-492359"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsAutoRigHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 609 · function

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsAutoRigHelperJointsEnabled() const
```

AST · строки 609–617

```
611 Объявляет — const UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
612 Возвращает ImportFromDNAProperties && !ImportFromDNAProperties->ImportOptions.bImportWholeRig && ImportFromDNAProperties->bReplaceMesh && ImportFromDNAProperties->CanImportMesh()
```

<a id="sym-492360"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsImportHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 619 · function

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsImportHelperJointsEnabled() const
```

AST · строки 619–626

```
621 Объявляет — const UMetaHumanCharacterImportFromDNAProperties* ImportFromDNAProperties = Cast<UMetaHumanCharacterImportFromDNAProperties>(GetToolProperties());
622 Возвращает ImportFromDNAProperties && ImportFromDNAProperties->bReplaceBodyJoints && ImportFromDNAProperties->CanImportJoints()
```

<a id="sym-492361"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 628 · function

```
void SMetaHumanCharacterEditorImportFromIdentityToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorImportTool * InTool)
```

AST · строки 628–631

```
630 Вызывает SMetaHumanCharacterEditorInternalImportToolView::Construct(SMetaHumanCharacterEditorInternalImportToolView::FArguments(), InTool)
```

<a id="sym-492362"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 633 · function

```
void SMetaHumanCharacterEditorImportFromIdentityToolView::MakeToolView()
```

AST · строки 633–674

```
635 Если (ToolViewScrollBox.IsValid())
637   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolViewWarningSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportLoadIdentityAssetsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportViewOptionsSection() ] ]
665 Если (ToolViewMainBox.IsValid())
667   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateImportToolViewButtonSection() ]
```

<a id="sym-492363"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportLoadIdentityAssetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 676 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportLoadIdentityAssetsSection()
```

AST · строки 676–702

```
678 Объявляет — UMetaHumanCharacterImportFromIdentityProperties* ImportFromIdentityProperties = Cast<UMetaHumanCharacterImportFromIdentityProperties>(GetToolProperties());
679 Если (!ImportFromIdentityProperties)
681   Возвращает SNullWidget::NullWidget
684 Объявляет — FProperty* MetaHumanIdentityProperty = UMetaHumanCharacterImportFromIdentityProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromIdentityProperties, MetaHumanIdentity));
686 Объявляет — const TSharedRef<SWidget> LoadIdentityAssetsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("LoadIdentityAssetsSectionLabel", "Load Identity Assets")) .Content() [ SNew(SVerticalBox) // MetaHuman Identity + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyDefaultWidget(MetaHumanIdentityProperty->GetDisplayNameText(), MetaHumanIdentityProperty, ImportFromIdentityProperties, this) ] ];
701 Возвращает LoadIdentityAssetsSectionWidget
```

<a id="sym-492364"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportViewOptionsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 704 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportViewOptionsSection()
```

AST · строки 704–751

```
706 Объявляет — UMetaHumanCharacterImportFromIdentityProperties* ImportFromIdentityProperties = Cast<UMetaHumanCharacterImportFromIdentityProperties>(GetToolProperties());
707 Объявляет — FImportFromIdentityParams* ImportFromIdentityParams = IsValid(ImportFromIdentityProperties) ? &ImportFromIdentityProperties->ImportOptions : nullptr;
708 Если (!ImportFromIdentityParams)
710   Возвращает SNullWidget::NullWidget
713 Объявляет — UStruct* Struct = FImportFromIdentityParams::StaticStruct();
715 Объявляет — FProperty* UseEyeMeshesProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FImportFromIdentityParams, bUseEyeMeshes));
716 Объявляет — FProperty* UseTeethMeshProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FImportFromIdentityParams, bUseTeethMesh));
717 Объявляет — FProperty* UseMetricScaleProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FImportFromIdentityParams, bUseMetricScale));
719 Объявляет — const void* ImportParamsDefault = &ImportFromIdentityProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromIdentityProperties>()->ImportOptions;
721 Объявляет — const TSharedRef<SWidget> ViewOptionsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromIdentityViewOptionsSectionLabel", "View Options")) .Content() [ SNew(SVerticalBox) // Use Eye Meshes + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(UseEyeMeshesProperty->GetDisplayNameText(), UseEyeMeshesProperty, ImportFromIdentityParams, ImportParamsDefault) ] // Use Teeth Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(UseTeethMeshProperty->GetDisplayNameText(), UseTeethMeshProperty, ImportFromIdentityParams, ImportParamsDefault) ] // Use Metric Scale + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(UseMetricScaleProperty->GetDisplayNameText(), UseMetricScaleProperty, ImportFromIdentityParams, ImportParamsDefault) ] ];
750 Возвращает ViewOptionsSectionWidget
```

<a id="sym-492365"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 753 · function

```
FText SMetaHumanCharacterEditorImportFromIdentityToolView::GetWarningText() const
```

Возвращает результат LOCTEXT с аргументами "IdentityImportMeshFitWarningText", "Use a MetaHuman Identity asset to generate a fully rigged, animation-ready MetaHuman.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает LOCTEXT("IdentityImportMeshFitWarningText", "Use a MetaHuman Identity asset to generate a fully rigged, animation-ready MetaHuman.")
```

<a id="sym-492366"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 758 · function

```
void SMetaHumanCharacterEditorImportFromTemplateToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorImportTool * InTool)
```

AST · строки 758–761

```
760 Вызывает SMetaHumanCharacterEditorInternalImportToolView::Construct(SMetaHumanCharacterEditorInternalImportToolView::FArguments(), InTool)
```

<a id="sym-492367"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 763 · function

```
void SMetaHumanCharacterEditorImportFromTemplateToolView::MakeToolView()
```

AST · строки 763–832

```
765 Если (ToolViewScrollBox.IsValid())
767   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolToolbarSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportToolViewWarningSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportLoadTemplateAssetsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportHeadOptionsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportBodyOptionsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportBodyMeshSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateImportBodyJointsSection() ] ]
823 Если (ToolViewMainBox.IsValid())
825   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateImportToolViewButtonSection() ]
```

<a id="sym-492368"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 834 · function

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportButtonEnabled() const
```

AST · строки 834–849

```
836 Объявляет — const UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
837 Если (ImportFromTemplateProperties)
839   Выбор ветви — switch (ImportFromTemplateProperties->Mode)
841     Ветка EMetaHumanImportToolMode::MeshFit
842       Возвращает ImportFromTemplateProperties->CanConform()
843     Ветка EMetaHumanImportToolMode::Replace
844       Возвращает ImportFromTemplateProperties->CanImportMesh()
848 Возвращает false
```

<a id="sym-492369"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 851 · function

```
FReply SMetaHumanCharacterEditorImportFromTemplateToolView::OnImportButtonClicked()
```

AST · строки 851–875

```
853 Объявляет — UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
854 Если (ImportFromTemplateProperties)
856   Выбор ветви — switch (ImportFromTemplateProperties->Mode)
858     Ветка EMetaHumanImportToolMode::MeshFit
859       Вызывает ImportFromTemplateProperties->Conform()
860       Выходит из ближайшего цикла или switch — break;
861     Ветка EMetaHumanImportToolMode::Replace
862       Если (ImportFromTemplateProperties->bReplaceMesh)
864         Вызывает ImportFromTemplateProperties->ImportMesh()
866       Если (ImportFromTemplateProperties->bReplaceBodyJoints && ImportFromTemplateProperties->CanImportJoints())
868         Вызывает ImportFromTemplateProperties->ImportJoints()
870       Выходит из ближайшего цикла или switch — break;
874 Возвращает FReply::Handled()
```

<a id="sym-492370"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 877 · function

```
FText SMetaHumanCharacterEditorImportFromTemplateToolView::GetWarningText() const
```

AST · строки 877–892

```
879 Объявляет — const UMetaHumanCharacterImportSubToolBase* ImportToolProperties = Cast<UMetaHumanCharacterImportSubToolBase>(GetToolProperties());
880 Если (ImportToolProperties)
882   Выбор ветви — switch (ImportToolProperties->Mode)
884     Ветка EMetaHumanImportToolMode::MeshFit
885       Возвращает LOCTEXT("TemplateImportMeshFitWarningText", "Use a modified MetaHuman template mesh to reshape the existing MetaHuman so it matches your custom template.")
886     Ветка EMetaHumanImportToolMode::Replace
887       Возвращает LOCTEXT("TemplateImportReplaceWarningText", "Use a custom mesh and/or joints to replace the current MetaHuman body while keeping the existing structure intact. This workflow maps your mesh onto the MetaHuman framework without rebuilding the character from scratch.")
891 Возвращает FText::GetEmpty()
```

<a id="sym-492371"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportLoadTemplateAssetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 894 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportLoadTemplateAssetsSection()
```

AST · строки 894–1001

```
896 Объявляет — UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
897 Если (!ImportFromTemplateProperties)
899   Возвращает SNullWidget::NullWidget
902 Объявляет — FProperty* HeadMeshProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, HeadMesh));
903 Объявляет — FProperty* LeftEyeMeshProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, LeftEyeMesh));
904 Объявляет — FProperty* RightEyeMeshProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, RightEyeMesh));
905 Объявляет — FProperty* TeethMeshProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, TeethMesh));
906 Объявляет — FProperty* BodyMeshProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, BodyMesh));
907 Объявляет — FProperty* MatchVerticesProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, bMatchVerticesByUVs));
909 Объявляет — const void* ImportFromTemplatePropertiesDefault = ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>();
911 Объявляет — TSharedRef<SWidget> HeadMeshWidget = CreatePropertyDefaultWidget(HeadMeshProperty->GetDisplayNameText(), HeadMeshProperty, ImportFromTemplateProperties, this);
912 Вызывает HeadMeshWidget->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::MeshFit))
914 Объявляет — TSharedRef<SWidget> HeadMeshForNeckRegionWidget = CreatePropertyDefaultWidget(LOCTEXT("LoadTemplateAssets_HeadMeshForNeckRegionLabel", "Head Mesh for Neck Region"), HeadMeshProperty, ImportFromTemplateProperties, this);
915 Вызывает HeadMeshForNeckRegionWidget->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::Replace))
917 Объявляет — TSharedRef<SWidget> LeftEyeMeshWidget = CreatePropertyDefaultWidget(LeftEyeMeshProperty->GetDisplayNameText(), LeftEyeMeshProperty, ImportFromTemplateProperties, this);
918 Вызывает LeftEyeMeshWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass, UStaticMesh::StaticClass()))
920 Объявляет — TSharedRef<SWidget> RightEyeMeshWidget = CreatePropertyDefaultWidget(RightEyeMeshProperty->GetDisplayNameText(), RightEyeMeshProperty, ImportFromTemplateProperties, this);
921 Вызывает RightEyeMeshWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass, UStaticMesh::StaticClass()))
923 Объявляет — TSharedRef<SWidget> TeethMeshWidget = CreatePropertyDefaultWidget(TeethMeshProperty->GetDisplayNameText(), TeethMeshProperty, ImportFromTemplateProperties, this);
924 Вызывает TeethMeshWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass, UStaticMesh::StaticClass()))
926 Объявляет — TSharedRef<SWidget> BodyMeshWidget = CreatePropertyDefaultWidget(BodyMeshProperty->GetDisplayNameText(), BodyMeshProperty, ImportFromTemplateProperties, this);
927 Вызывает BodyMeshWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::IsBodyMeshEnabled))
929 Объявляет — const TSharedRef<SWidget> LoadTemplateAssetsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("LoadTemplateAssetsSectionLabel", "Assets")) .Content() [ SNew(SVerticalBox) // Head Mesh + SVerticalBox::Slot() .AutoHeight() [ HeadMeshWidget ] // Left Eye Mesh + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("LoadTemplateAssetsSection_MeshPartsLabel", "Head Mesh Parts")) .RoundedBorders(false) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .Visibility(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::MeshFit) .Content() [ SNew(SVerticalBox) // Left Eye Mesh + SVerticalBox::Slot() .AutoHeight() [ LeftEyeMeshWidget ] // Right Eye Mesh +SVerticalBox::Slot() .AutoHeight() [ RightEyeMeshWidget ] // Teeth Mesh + SVerticalBox::Slot() .AutoHeight() [ TeethMeshWidget ] ] ] // Body Mesh + SVerticalBox::Slot() .AutoHeight() [ BodyMeshWidget ] // Head Mesh + SVerticalBox::Slot() .AutoHeight() [ HeadMeshForNeckRegionWidget ] // Match Vertices by UVs + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(MatchVerticesProperty->GetDisplayNameText(), MatchVerticesProperty, ImportFromTemplateProperties, ImportFromTemplatePropertiesDefault) ] ];
1000 Возвращает LoadTemplateAssetsSectionWidget
```

<a id="sym-492372"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportHeadOptionsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1003 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportHeadOptionsSection()
```

AST · строки 1003–1048

```
1005 Объявляет — UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1006 Если (!ImportFromTemplateProperties)
1008   Возвращает SNullWidget::NullWidget
1011 Объявляет — FProperty* AlignScaleProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, bAlignScale));
1012 Объявляет — FProperty* AlignRotationProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, bAlignRotation));
1013 Объявляет — FProperty* AlignTranslationProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, bAlignTranslation));
1015 Объявляет — const void* ImportFromTemplatePropertiesDefault = ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>();
1017 Объявляет — const TSharedRef<SWidget> HeadOptionsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromTemplateHeadOptionsSectionLabel", "Head Options")) .Visibility(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::MeshFit) .Content() [ SNew(SVerticalBox) // Align Scale + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(AlignScaleProperty->GetDisplayNameText(), AlignScaleProperty, ImportFromTemplateProperties, ImportFromTemplatePropertiesDefault) ] // Align Rotation + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(AlignRotationProperty->GetDisplayNameText(), AlignRotationProperty, ImportFromTemplateProperties, ImportFromTemplatePropertiesDefault) ] // Align Translation + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(AlignTranslationProperty->GetDisplayNameText(), AlignTranslationProperty, ImportFromTemplateProperties, ImportFromTemplatePropertiesDefault) ] ];
1047 Возвращает HeadOptionsSectionWidget
```

<a id="sym-492373"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyOptionsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1050 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyOptionsSection()
```

AST · строки 1050–1115

```
1052 Объявляет — UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1053 Объявляет — FConformBodyParams* BodyParams = IsValid(ImportFromTemplateProperties) ? &ImportFromTemplateProperties->BodyParams : nullptr;
1054 Объявляет — FImportFromTemplateParams* ImportParams = IsValid(ImportFromTemplateProperties) ? &ImportFromTemplateProperties->ImportOptions : nullptr;
1055 Если (!BodyParams || !ImportParams)
1057   Возвращает SNullWidget::NullWidget
1060 Объявляет — UStruct* BodyStruct = FConformBodyParams::StaticStruct();
1061 Объявляет — UStruct* ImportStruct = FImportFromTemplateParams::StaticStruct();
1063 Объявляет — FProperty* TargetIsInMetaHumanAPoseProperty = BodyStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bTargetIsInMetaHumanAPose));
1064 Объявляет — FProperty* EstimateJointsFromMeshProperty = BodyStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bEstimateJointsFromMesh));
1065 Объявляет — FProperty* IsolateHeadFromBodyProperty = ImportStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FImportFromTemplateParams, bIsolateHeadFromBody));
1067 Объявляет — const void* BodyParamsDefault = &ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>()->BodyParams;
1068 Объявляет — const void* ImportOptionsDefault = &ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>()->ImportOptions;
1070 Объявляет — const TSharedRef<SWidget> BodyMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromTemplateBodyOptionsSectionLabel", "Body Options")) .Visibility(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::MeshFit) .Content() [ SNew(SVerticalBox) // Target is in MetaHuman A-Pose + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(TargetIsInMetaHumanAPoseProperty->GetDisplayNameText(), TargetIsInMetaHumanAPoseProperty, BodyParams, BodyParamsDefault) ] // Advanced section + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromTemplateBodyOptionsAdvancedSectionLabel", "Advanced")) .RoundedBorders(false) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .Content() [ SNew(SVerticalBox) // Estimate Joints from Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(EstimateJointsFromMeshProperty->GetDisplayNameText(), EstimateJointsFromMeshProperty, BodyParams, BodyParamsDefault) ] // Adopt Custom Neck + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(IsolateHeadFromBodyProperty->GetDisplayNameText(), IsolateHeadFromBodyProperty, ImportParams, ImportOptionsDefault) ] ] ] ];
1114 Возвращает BodyMeshSectionWidget
```

<a id="sym-492374"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1117 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyMeshSection()
```

AST · строки 1117–1164

```
1119 Объявляет — UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1120 Объявляет — FConformBodyParams* BodyParams = IsValid(ImportFromTemplateProperties) ? &ImportFromTemplateProperties->BodyParams : nullptr;
1121 Если (!BodyParams)
1123   Возвращает SNullWidget::NullWidget
1126 Объявляет — UStruct* Struct = FConformBodyParams::StaticStruct();
1128 Объявляет — FProperty* ReplaceMeshProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, bReplaceMesh));
1129 Объявляет — FProperty* AutoRigHelperJointsProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bAutoRigHelperJoints));
1131 Объявляет — const void* ImportFromTemplatePropertiesDefault = ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>();
1132 Объявляет — const void* BodyParamsDefault = &ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>()->BodyParams;
1134 Объявляет — TSharedRef<SWidget> ReplaceMeshWidget = CreatePropertyCheckBoxWidget(ReplaceMeshProperty->GetDisplayNameText(), ReplaceMeshProperty, ImportFromTemplateProperties, ImportFromTemplatePropertiesDefault);
1135 Вызывает ReplaceMeshWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(ImportFromTemplateProperties, &UMetaHumanCharacterImportFromTemplateProperties::CanImportMesh)))
1137 Объявляет — TSharedRef<SWidget> AutoRigHelperJointsWidget = CreatePropertyCheckBoxWidget(AutoRigHelperJointsProperty->GetDisplayNameText(), AutoRigHelperJointsProperty, BodyParams, BodyParamsDefault);
1138 Вызывает AutoRigHelperJointsWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::IsAutoRigHelperJointsEnabled))
1140 Объявляет — const TSharedRef<SWidget> BodyMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromTemplateBodyMeshSectionLabel", "Body Mesh")) .Visibility(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::Replace) .Content() [ SNew(SVerticalBox) // Replace Mesh + SVerticalBox::Slot() .AutoHeight() [ ReplaceMeshWidget ] // Auto-Rig Helper Joints + SVerticalBox::Slot() .AutoHeight() [ AutoRigHelperJointsWidget ] ];
1163 Возвращает BodyMeshSectionWidget
```

<a id="sym-492375"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyJointsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1166 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyJointsSection()
```

AST · строки 1166–1213

```
1168 Объявляет — UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1169 Объявляет — FConformBodyParams* BodyParams = IsValid(ImportFromTemplateProperties) ? &ImportFromTemplateProperties->BodyParams : nullptr;
1170 Если (!BodyParams)
1172   Возвращает SNullWidget::NullWidget
1175 Объявляет — UStruct* Struct = FConformBodyParams::StaticStruct();
1177 Объявляет — FProperty* ReplaceBodyJointsProperty = UMetaHumanCharacterImportFromTemplateProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterImportFromTemplateProperties, bReplaceBodyJoints));
1178 Объявляет — FProperty* ImportHelperJointsProperty = Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConformBodyParams, bImportHelperJoints));
1180 Объявляет — const void* ImportFromTemplatePropertiesDefault = ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>();
1181 Объявляет — const void* BodyParamsDefault = &ImportFromTemplateProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterImportFromTemplateProperties>()->BodyParams;
1183 Объявляет — TSharedRef<SWidget> ReplaceBodyJointsWidget = CreatePropertyCheckBoxWidget(ReplaceBodyJointsProperty->GetDisplayNameText(), ReplaceBodyJointsProperty, ImportFromTemplateProperties, ImportFromTemplatePropertiesDefault);
1184 Вызывает ReplaceBodyJointsWidget->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateUObject(ImportFromTemplateProperties, &UMetaHumanCharacterImportFromTemplateProperties::CanImportJoints)))
1186 Объявляет — TSharedRef<SWidget> ImportHelperJointsWidget = CreatePropertyCheckBoxWidget(ImportHelperJointsProperty->GetDisplayNameText(), ImportHelperJointsProperty, BodyParams, BodyParamsDefault);
1187 Вызывает ImportHelperJointsWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportHelperJointsEnabled))
1189 Объявляет — const TSharedRef<SWidget> BodyJointsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ImportFromTemplateBodyJointsSectionLabel", "Body Joints")) .Visibility(this, &SMetaHumanCharacterEditorImportFromTemplateToolView::GetImportToolModeVisibility, EMetaHumanImportToolMode::Replace) .Content() [ SNew(SVerticalBox) // Replace Body Joints + SVerticalBox::Slot() .AutoHeight() [ ReplaceBodyJointsWidget ] // Import Helper Joints + SVerticalBox::Slot() .AutoHeight() [ ImportHelperJointsWidget ] ];
1212 Возвращает BodyJointsSectionWidget
```

<a id="sym-492376"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsBodyMeshEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1215 · function

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsBodyMeshEnabled() const
```

AST · строки 1215–1219

```
1217 Объявляет — const UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1218 Возвращает ImportFromTemplateProperties && !ImportFromTemplateProperties->ImportOptions.bIsolateHeadFromBody
```

<a id="sym-492377"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1221 · function

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass(TSubclassOf<UStreamableRenderAsset> Class) const
```

AST · строки 1221–1235

```
1223 Объявляет — bool bIsEnabled = false;
1225 Объявляет — const UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1226 Если (ImportFromTemplateProperties && Class)
1228   Объявляет — const FSoftObjectPath AssetPath = ImportFromTemplateProperties->HeadMesh.ToSoftObjectPath();
1229   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1230   Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(AssetPath);
1231   Записывает в bIsEnabled значение AssetData.IsValid() && AssetData.AssetClassPath == Class->GetClassPathName()
1234 Возвращает bIsEnabled
```

<a id="sym-492378"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsAutoRigHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1237 · function

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsAutoRigHelperJointsEnabled() const
```

AST · строки 1237–1244

```
1239 Объявляет — const UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1240 Возвращает ImportFromTemplateProperties && ImportFromTemplateProperties->bReplaceMesh && ImportFromTemplateProperties->CanImportMesh()
```

<a id="sym-492379"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.cpp, строка 1246 · function

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportHelperJointsEnabled() const
```

AST · строки 1246–1253

```
1248 Объявляет — const UMetaHumanCharacterImportFromTemplateProperties* ImportFromTemplateProperties = Cast<UMetaHumanCharacterImportFromTemplateProperties>(GetToolProperties());
1249 Возвращает ImportFromTemplateProperties && ImportFromTemplateProperties->bReplaceBodyJoints && ImportFromTemplateProperties->CanImportJoints()
```

<a id="sym-492380"></a>

## SMetaHumanCharacterEditorImportToolView::CreateImportToolViewWarningSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 28 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportToolView::CreateImportToolViewWarningSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492332)

Комментарий исходника

```
Creates the section widget for showing the Warning panel.
```

<a id="sym-492381"></a>

## SMetaHumanCharacterEditorImportToolView::CreateImportToolViewButtonSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 31 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportToolView::CreateImportToolViewButtonSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492333)

Комментарий исходника

```
Creates the section widget for showing the Import button.
```

<a id="sym-492382"></a>

## SMetaHumanCharacterEditorImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 34 · prototype

```
bool SMetaHumanCharacterEditorImportToolView::IsImportButtonEnabled() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-492383"></a>

## SMetaHumanCharacterEditorImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 37 · prototype

```
FReply SMetaHumanCharacterEditorImportToolView::OnImportButtonClicked()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-492384"></a>

## SMetaHumanCharacterEditorImportToolView::GetImportButtonText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 40 · prototype

```
FText SMetaHumanCharacterEditorImportToolView::GetImportButtonText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492334)

Комментарий исходника

```
Gets the displayed text of the Import button. Defaults to "Apply".
```

<a id="sym-492385"></a>

## SMetaHumanCharacterEditorImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 43 · prototype

```
FText SMetaHumanCharacterEditorImportToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492335)

Комментарий исходника

```
Gets the text for the warning panel. Defaults to empty (hidden).
```

<a id="sym-492386"></a>

## SMetaHumanCharacterEditorImportToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 46 · prototype

```
EVisibility SMetaHumanCharacterEditorImportToolView::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492336)

Комментарий исходника

```
Gets the visibility of the warning panel
```

<a id="sym-492387"></a>

## SMetaHumanCharacterEditorInternalImportToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 59 · function

```
SMetaHumanCharacterEditorInternalImportToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorInternalImportToolView)
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-492388"></a>

## SMetaHumanCharacterEditorInternalImportToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 62 · prototype

```
SMetaHumanCharacterEditorInternalImportToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492389"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 69 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorInternalImportToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492338)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492390"></a>

## SMetaHumanCharacterEditorInternalImportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 70 · prototype

```
void SMetaHumanCharacterEditorInternalImportToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492339)

<a id="sym-492391"></a>

## SMetaHumanCharacterEditorInternalImportToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 74 · prototype

```
void SMetaHumanCharacterEditorInternalImportToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492340)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492392"></a>

## SMetaHumanCharacterEditorInternalImportToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 75 · prototype

```
void SMetaHumanCharacterEditorInternalImportToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492341)

<a id="sym-492393"></a>

## SMetaHumanCharacterEditorInternalImportToolView::CreateImportToolToolbarSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 79 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorInternalImportToolView::CreateImportToolToolbarSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492342)

Комментарий исходника

```
Creates the section widget for showing the toolbar
```

<a id="sym-492394"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetImportToolMode

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 82 · prototype

```
EMetaHumanImportToolMode SMetaHumanCharacterEditorInternalImportToolView::GetImportToolMode() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492343)

Комментарий исходника

```
Gets the current import tool mode from the tool properties.
```

<a id="sym-492395"></a>

## SMetaHumanCharacterEditorInternalImportToolView::OnImportToolModeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 85 · prototype

```
void SMetaHumanCharacterEditorInternalImportToolView::OnImportToolModeChanged(EMetaHumanImportToolMode Mode)
```

[Разбор связанной реализации](symbols-0493.md#sym-492344)

Комментарий исходника

```
Called when the import tool mode is changed by the user.
```

<a id="sym-492396"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetImportToolModeVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 88 · prototype

```
EVisibility SMetaHumanCharacterEditorInternalImportToolView::GetImportToolModeVisibility(EMetaHumanImportToolMode Mode) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492348)

Комментарий исходника

```
Gets the visibility of the Import Tool properties sections based on the current tool mode.
```

<a id="sym-492397"></a>

## SMetaHumanCharacterEditorInternalImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 91 · prototype

```
bool SMetaHumanCharacterEditorInternalImportToolView::IsImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492345)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorImportToolView interface
```

<a id="sym-492398"></a>

## SMetaHumanCharacterEditorInternalImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 92 · prototype

```
FReply SMetaHumanCharacterEditorInternalImportToolView::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492346)

<a id="sym-492399"></a>

## SMetaHumanCharacterEditorInternalImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 93 · prototype

```
FText SMetaHumanCharacterEditorInternalImportToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492347)

<a id="sym-492400"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 101 · function

```
SMetaHumanCharacterEditorImportFromDNAToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorImportFromDNAToolView)
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-492401"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 105 · prototype

```
SMetaHumanCharacterEditorImportFromDNAToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492402"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 111 · prototype

```
void SMetaHumanCharacterEditorImportFromDNAToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492350)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492403"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 114 · prototype

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492351)

<a id="sym-492404"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 115 · prototype

```
FReply SMetaHumanCharacterEditorImportFromDNAToolView::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492352)

<a id="sym-492405"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 116 · prototype

```
FText SMetaHumanCharacterEditorImportFromDNAToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492353)

<a id="sym-492406"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportLoadDNAAssetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 120 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportLoadDNAAssetsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492354)

Комментарий исходника

```
Creates the section widget for showing the Load DNA Assets properties
```

<a id="sym-492407"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 123 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyMeshSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492355)

Комментарий исходника

```
Creates the section widget for showing the Body Mesh properties
```

<a id="sym-492408"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyJointsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 126 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromDNAToolView::CreateImportBodyJointsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492356)

Комментарий исходника

```
Creates the section widget for showing the Body Joints properties
```

<a id="sym-492409"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsDNABodyEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 129 · prototype

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsDNABodyEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492357)

Комментарий исходника

```
True if the DNA body property should be enabled (disabled when bIsolateHeadFromBody is set).
```

<a id="sym-492410"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsReplaceMeshEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 132 · prototype

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsReplaceMeshEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492358)

Комментарий исходника

```
True if the replace mesh property should be enabled (disabled when bImportWholeRig is set).
```

<a id="sym-492411"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsAutoRigHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 135 · prototype

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsAutoRigHelperJointsEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492359)

Комментарий исходника

```
True if the auto rig helper joints property should be enabled.
```

<a id="sym-492412"></a>

## SMetaHumanCharacterEditorImportFromDNAToolView::IsImportHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 138 · prototype

```
bool SMetaHumanCharacterEditorImportFromDNAToolView::IsImportHelperJointsEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492360)

Комментарий исходника

```
True if the import helper joints property should be enabled.
```

<a id="sym-492413"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 145 · function

```
SMetaHumanCharacterEditorImportFromIdentityToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorImportFromIdentityToolView)
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-492414"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 149 · prototype

```
SMetaHumanCharacterEditorImportFromIdentityToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492415"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 155 · prototype

```
void SMetaHumanCharacterEditorImportFromIdentityToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492362)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492416"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 158 · prototype

```
FText SMetaHumanCharacterEditorImportFromIdentityToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492365)

<a id="sym-492417"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportLoadIdentityAssetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 162 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportLoadIdentityAssetsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492363)

Комментарий исходника

```
Creates the section widget for showing the Load Identity Assets properties
```

<a id="sym-492418"></a>

## SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportViewOptionsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 165 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromIdentityToolView::CreateImportViewOptionsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492364)

Комментарий исходника

```
Creates the section widget for showing the View Options properties
```

<a id="sym-492419"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 172 · function

```
SMetaHumanCharacterEditorImportFromTemplateToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorImportFromTemplateToolView)
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-492420"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 176 · prototype

```
SMetaHumanCharacterEditorImportFromTemplateToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492421"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 182 · prototype

```
void SMetaHumanCharacterEditorImportFromTemplateToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492367)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492422"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 186 · prototype

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492368)

<a id="sym-492423"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 187 · prototype

```
FReply SMetaHumanCharacterEditorImportFromTemplateToolView::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492369)

<a id="sym-492424"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 188 · prototype

```
FText SMetaHumanCharacterEditorImportFromTemplateToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492370)

<a id="sym-492425"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportLoadTemplateAssetsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 192 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportLoadTemplateAssetsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492371)

Комментарий исходника

```
Creates the section widget for showing the Load Template Assets properties
```

<a id="sym-492426"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportHeadOptionsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 195 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportHeadOptionsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492372)

Комментарий исходника

```
Creates the section widget for showing the Head Options properties
```

<a id="sym-492427"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyOptionsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 198 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyOptionsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492373)

Комментарий исходника

```
Creates the section widget for showing the Body Options properties
```

<a id="sym-492428"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 201 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyMeshSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492374)

Комментарий исходника

```
Creates the section widget for showing the Body Mesh properties
```

<a id="sym-492429"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyJointsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 204 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorImportFromTemplateToolView::CreateImportBodyJointsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492375)

Комментарий исходника

```
Creates the section widget for showing the Body Joints properties
```

<a id="sym-492430"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsBodyMeshEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 207 · prototype

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsBodyMeshEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492376)

Комментарий исходника

```
True if the body mesh property should be enabled (disabled when bIsolateHeadFromBody is set).
```

<a id="sym-492431"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 210 · prototype

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsHeadMeshPropertyEnabledByClass(TSubclassOf<UStreamableRenderAsset> Class) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492377)

Комментарий исходника

```
True if the head mesh properties should be enabled.
```

<a id="sym-492432"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsAutoRigHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 213 · prototype

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsAutoRigHelperJointsEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492378)

Комментарий исходника

```
True if the auto rig helper joints property should be enabled.
```

<a id="sym-492433"></a>

## SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportHelperJointsEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorImportToolView.h, строка 216 · prototype

```
bool SMetaHumanCharacterEditorImportFromTemplateToolView::IsImportHelperJointsEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492379)

Комментарий исходника

```
True if the import helper joints property should be enabled.
```

<a id="sym-492434"></a>

## SMetaHumanCharacterEditorMakeupToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 18 · function

```
void SMetaHumanCharacterEditorMakeupToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorMakeupTool * InTool)
```

AST · строки 18–21

```
20 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492435"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 23 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorMakeupToolView::GetToolProperties() const
```

AST · строки 23–27

```
25 Объявляет — const UMetaHumanCharacterEditorMakeupTool* MakeupTool = Cast<UMetaHumanCharacterEditorMakeupTool>(Tool);
26 Возвращает IsValid(MakeupTool) ? MakeupTool->GetMakeupToolProperties() : nullptr
```

<a id="sym-492436"></a>

## SMetaHumanCharacterEditorMakeupToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 29 · function

```
void SMetaHumanCharacterEditorMakeupToolView::MakeToolView()
```

AST · строки 29–67

```
31 Если (ToolViewScrollBox.IsValid())
33   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMakeupToolViewFoundationSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMakeupToolViewEyesSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMakeupToolViewBlushSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMakeupToolViewLipsSection() ] ]
```

<a id="sym-492437"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewFoundationSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 69 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewFoundationSection()
```

AST · строки 69–159

```
71 Объявляет — UMetaHumanCharacterEditorMakeupTool* MakeupTool = Cast<UMetaHumanCharacterEditorMakeupTool>(Tool);
72 Объявляет — const UMetaHumanCharacter* Character = IsValid(MakeupTool) ? UE::ToolTarget::GetTargetMetaHumanCharacter(MakeupTool->GetTarget()) : nullptr;
74 Объявляет — UMetaHumanCharacterEditorMakeupToolProperties* MakeupToolProperties = Cast<UMetaHumanCharacterEditorMakeupToolProperties>(GetToolProperties());
75 Объявляет — void* FoundationProperties = IsValid(MakeupToolProperties) ? &MakeupToolProperties->Foundation : nullptr;
76 Если (!Character|| !FoundationProperties)
78   Возвращает SNullWidget::NullWidget
81 Объявляет — FProperty* ApplyFoundationProperty = FMetaHumanCharacterFoundationMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFoundationMakeupProperties, bApplyFoundation));
82 Объявляет — FProperty* ColorProperty = FMetaHumanCharacterFoundationMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFoundationMakeupProperties, Color));
83 Объявляет — FProperty* PresetIndexProperty = FMetaHumanCharacterFoundationMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFoundationMakeupProperties, PresetIndex));
84 Объявляет — FProperty* IntensityProperty = FMetaHumanCharacterFoundationMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFoundationMakeupProperties, Intensity));
85 Объявляет — FProperty* RoughnessProperty = FMetaHumanCharacterFoundationMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFoundationMakeupProperties, Roughness));
86 Объявляет — FProperty* ConcealerProperty = FMetaHumanCharacterFoundationMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFoundationMakeupProperties, Concealer));
88 Объявляет — const FVector2f UV = FVector2f(Character->SkinSettings.Skin.U, Character->SkinSettings.Skin.V);
89 Объявляет — const UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
91 Объявляет — FLinearColor DefaultPaletteColor = FLinearColor::Black;
93 Если (Subsystem->IsTextureSynthesisEnabled())
95   Записывает в DefaultPaletteColor значение Subsystem->GetSkinTone(UV)
98 Объявляет — const void* FoundationPropertiesDefault = &MakeupToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMakeupToolProperties>()->Foundation;
99 Объявляет — const TSharedRef<SWidget> FoundationSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FoundationSectionLabel", "Foundation")) .Content() [ SNew(SVerticalBox) // ApplyFoundation check box section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyCheckBoxWidget(ApplyFoundationProperty->GetDisplayNameText(), ApplyFoundationProperty, FoundationProperties, FoundationPropertiesDefault) ] // Foundation color picker section +SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyPalettePickerWidget(ColorProperty, PresetIndexProperty, FoundationProperties, FoundationPropertiesDefault, FMetaHumanCharacterSkinMaterials::FoundationPaletteColumns, FMetaHumanCharacterSkinMaterials::FoundationPaletteRows, ColorProperty->GetDisplayNameText(), DefaultPaletteColor) ] // Intensity spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(IntensityProperty->GetDisplayNameText(), IntensityProperty, FoundationProperties, FoundationPropertiesDefault) ] // Roughness spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(RoughnessProperty->GetDisplayNameText(), RoughnessProperty, FoundationProperties, FoundationPropertiesDefault) ] // Concealer spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(ConcealerProperty->GetDisplayNameText(), ConcealerProperty, FoundationProperties, FoundationPropertiesDefault) ] ];
158 Возвращает FoundationSectionWidget
```

<a id="sym-492438"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewEyesSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 161 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewEyesSection()
```

AST · строки 161–252

```
163 Объявляет — UMetaHumanCharacterEditorMakeupToolProperties* MakeupToolProperties = Cast<UMetaHumanCharacterEditorMakeupToolProperties>(GetToolProperties());
164 Объявляет — void* EyesProperties = IsValid(MakeupToolProperties) ? &MakeupToolProperties->Eyes : nullptr;
165 Если (!EyesProperties)
167   Возвращает SNullWidget::NullWidget
170 Объявляет — FProperty* TypeProperty = FMetaHumanCharacterEyeMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeMakeupProperties, Type));
171 Объявляет — FProperty* PrimaryColorProperty = FMetaHumanCharacterEyeMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeMakeupProperties, PrimaryColor));
172 Объявляет — FProperty* SecondaryColorProperty = FMetaHumanCharacterEyeMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeMakeupProperties, SecondaryColor));
173 Объявляет — FProperty* RoughnessProperty = FMetaHumanCharacterEyeMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeMakeupProperties, Roughness));
174 Объявляет — FProperty* OpacityProperty = FMetaHumanCharacterEyeMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeMakeupProperties, Opacity));
175 Объявляет — FProperty* MetalnessProperty = FMetaHumanCharacterEyeMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterEyeMakeupProperties, Metalness));
177 Объявляет — const void* EyesPropertiesDefault = &MakeupToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMakeupToolProperties>()->Eyes;
178 Объявляет — const TSharedRef<SWidget> EyesSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("EyesSectionLabel", "Eyes")) .Content() [ SNew(SVerticalBox) // Type tile view section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorTileView<EMetaHumanCharacterEyeMakeupType>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorMakeupToolView::GetEyesSectionBrush) .OnSelectionChanged(this, &SMetaHumanCharacterEditorMakeupToolView::OnEnumPropertyValueChanged, TypeProperty, EyesProperties) .InitiallySelectedItem(MakeupToolProperties->Eyes.Type) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ] // Primary Color color picker section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(PrimaryColorProperty->GetDisplayNameText(), PrimaryColorProperty, EyesProperties, EyesPropertiesDefault) ] // Secondary Color color picker section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(SecondaryColorProperty->GetDisplayNameText(), SecondaryColorProperty, EyesProperties, EyesPropertiesDefault) ] // Roughness spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(RoughnessProperty->GetDisplayNameText(), RoughnessProperty, EyesProperties, EyesPropertiesDefault) ] // Opacity spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(OpacityProperty->GetDisplayNameText(), OpacityProperty, EyesProperties, EyesPropertiesDefault) ] // Metalness spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(MetalnessProperty->GetDisplayNameText(), MetalnessProperty, EyesProperties, EyesPropertiesDefault) ] ];
251 Возвращает EyesSectionWidget
```

<a id="sym-492439"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewBlushSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 254 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewBlushSection()
```

AST · строки 254–325

```
256 Объявляет — UMetaHumanCharacterEditorMakeupToolProperties* MakeupToolProperties = Cast<UMetaHumanCharacterEditorMakeupToolProperties>(GetToolProperties());
257 Объявляет — void* BlushProperties = IsValid(MakeupToolProperties) ? &MakeupToolProperties->Blush : nullptr;
258 Если (!BlushProperties)
260   Возвращает SNullWidget::NullWidget
263 Объявляет — FProperty* TypeProperty = FMetaHumanCharacterBlushMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterBlushMakeupProperties, Type));
264 Объявляет — FProperty* ColorProperty = FMetaHumanCharacterBlushMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterBlushMakeupProperties, Color));
265 Объявляет — FProperty* IntensityProperty = FMetaHumanCharacterBlushMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterBlushMakeupProperties, Intensity));
266 Объявляет — FProperty* RoughnessProperty = FMetaHumanCharacterBlushMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterBlushMakeupProperties, Roughness));
268 Объявляет — const void* BlushPropertiesDefault = &MakeupToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMakeupToolProperties>()->Blush;
269 Объявляет — const TSharedRef<SWidget> BlushSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("BlushSectionLabel", "Blush")) .Content() [ SNew(SVerticalBox) // Type tile view section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorTileView<EMetaHumanCharacterBlushMakeupType>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorMakeupToolView::GetBlushSectionBrush) .OnSelectionChanged(this, &SMetaHumanCharacterEditorMakeupToolView::OnEnumPropertyValueChanged, TypeProperty, BlushProperties) .InitiallySelectedItem(MakeupToolProperties->Blush.Type) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ] // Color color picker section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(ColorProperty->GetDisplayNameText(), ColorProperty, BlushProperties, BlushPropertiesDefault) ] // Intensity spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(IntensityProperty->GetDisplayNameText(), IntensityProperty, BlushProperties, BlushPropertiesDefault) ] // Roughness spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(RoughnessProperty->GetDisplayNameText(), RoughnessProperty, BlushProperties, BlushPropertiesDefault) ] ];
324 Возвращает BlushSectionWidget
```

<a id="sym-492440"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewLipsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 327 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewLipsSection()
```

AST · строки 327–408

```
329 Объявляет — UMetaHumanCharacterEditorMakeupToolProperties* MakeupToolProperties = Cast<UMetaHumanCharacterEditorMakeupToolProperties>(GetToolProperties());
330 Объявляет — void* LipsProperties = IsValid(MakeupToolProperties) ? &MakeupToolProperties->Lips : nullptr;
331 Если (!LipsProperties)
333   Возвращает SNullWidget::NullWidget
336 Объявляет — FProperty* TypeProperty = FMetaHumanCharacterLipsMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterLipsMakeupProperties, Type));
337 Объявляет — FProperty* ColorProperty = FMetaHumanCharacterLipsMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterLipsMakeupProperties, Color));
338 Объявляет — FProperty* RoughnessProperty = FMetaHumanCharacterLipsMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterLipsMakeupProperties, Roughness));
339 Объявляет — FProperty* OpacityProperty = FMetaHumanCharacterLipsMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterLipsMakeupProperties, Opacity));
340 Объявляет — FProperty* MetalnessProperty = FMetaHumanCharacterLipsMakeupProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterLipsMakeupProperties, Metalness));
342 Объявляет — const void* LipsPropertiesDefault = &MakeupToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMakeupToolProperties>()->Lips;
343 Объявляет — const TSharedRef<SWidget> LipsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("LipsSectionLabel", "Lips")) .Content() [ SNew(SVerticalBox) // Type tile view section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorTileView<EMetaHumanCharacterLipsMakeupType>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorMakeupToolView::GetLipsSectionBrush) .OnSelectionChanged(this, &SMetaHumanCharacterEditorMakeupToolView::OnEnumPropertyValueChanged, TypeProperty, LipsProperties) .InitiallySelectedItem(MakeupToolProperties->Lips.Type) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ] // Color color picker section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(ColorProperty->GetDisplayNameText(), ColorProperty, LipsProperties, LipsPropertiesDefault) ] // Roughness spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(RoughnessProperty->GetDisplayNameText(), RoughnessProperty, LipsProperties, LipsPropertiesDefault) ] // Opacity spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(OpacityProperty->GetDisplayNameText(), OpacityProperty, LipsProperties, LipsPropertiesDefault) ] // Metalness spinbox + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(MetalnessProperty->GetDisplayNameText(), MetalnessProperty, LipsProperties, LipsPropertiesDefault) ] ];
407 Возвращает LipsSectionWidget
```

<a id="sym-492441"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetEyesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 410 · function

```
const FSlateBrush * SMetaHumanCharacterEditorMakeupToolView::GetEyesSectionBrush(uint8 InItem)
```

AST · строки 410–415

```
412 Объявляет — const FString EyesMaskName = StaticEnum<EMetaHumanCharacterEyeMakeupType>()->GetAuthoredNameStringByValue(InItem);
413 Объявляет — const FString EyesMaskBrushName = FString::Format(TEXT("Makeup.Eyes.{0}"), { EyesMaskName });
414 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*EyesMaskBrushName)
```

<a id="sym-492442"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetBlushSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 417 · function

```
const FSlateBrush * SMetaHumanCharacterEditorMakeupToolView::GetBlushSectionBrush(uint8 InItem)
```

AST · строки 417–422

```
419 Объявляет — const FString BlushMaskName = StaticEnum<EMetaHumanCharacterBlushMakeupType>()->GetAuthoredNameStringByValue(InItem);
420 Объявляет — const FString BlushMaskBrushName = FString::Format(TEXT("Makeup.Blush.{0}"), { BlushMaskName });
421 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*BlushMaskBrushName)
```

<a id="sym-492443"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetLipsSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.cpp, строка 424 · function

```
const FSlateBrush * SMetaHumanCharacterEditorMakeupToolView::GetLipsSectionBrush(uint8 InItem)
```

AST · строки 424–429

```
426 Объявляет — const FString LipsMaskName = StaticEnum<EMetaHumanCharacterLipsMakeupType>()->GetAuthoredNameStringByValue(InItem);
427 Объявляет — const FString LipsMaskBrushName = FString::Format(TEXT("Makeup.Lips.{0}"), { LipsMaskName });
428 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*LipsMaskBrushName)
```

<a id="sym-492444"></a>

## SMetaHumanCharacterEditorMakeupToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 15 · function

```
SMetaHumanCharacterEditorMakeupToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorMakeupToolView)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-492445"></a>

## SMetaHumanCharacterEditorMakeupToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 18 · prototype

```
SMetaHumanCharacterEditorMakeupToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492446"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 25 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorMakeupToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492435)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492447"></a>

## SMetaHumanCharacterEditorMakeupToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 26 · prototype

```
void SMetaHumanCharacterEditorMakeupToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492436)

<a id="sym-492448"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewFoundationSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 31 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewFoundationSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492437)

Комментарий исходника

```
Creates the section widget for showing the Foundation properties.
```

<a id="sym-492449"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewEyesSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 34 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewEyesSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492438)

Комментарий исходника

```
Creates the section widget for showing the Eyes properties.
```

<a id="sym-492450"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewBlushSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 37 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewBlushSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492439)

Комментарий исходника

```
Creates the section widget for showing the Blush properties.
```

<a id="sym-492451"></a>

## SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewLipsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 40 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMakeupToolView::CreateMakeupToolViewLipsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492440)

Комментарий исходника

```
Creates the section widget for showing the Lips properties.
```

<a id="sym-492452"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetEyesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 43 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorMakeupToolView::GetEyesSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492441)

Комментарий исходника

```
Gets the Eyes section brush according to the given item value.
```

<a id="sym-492453"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetBlushSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 46 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorMakeupToolView::GetBlushSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492442)

Комментарий исходника

```
Gets the Blush section brush according to the given item value.
```

<a id="sym-492454"></a>

## SMetaHumanCharacterEditorMakeupToolView::GetLipsSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMakeupToolView.h, строка 49 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorMakeupToolView::GetLipsSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492443)

Комментарий исходника

```
Gets the Lips section brush according to the given item value.
```

<a id="sym-492455"></a>

## SMetaHumanCharacterEditorMeshImportToolView::~SMetaHumanCharacterEditorMeshImportToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 21 · function

```
SMetaHumanCharacterEditorMeshImportToolView::~SMetaHumanCharacterEditorMeshImportToolView()
```

AST · строки 21–27

```
23 Если (AdvancedFeaturesWindow.IsValid())
25   Вызывает AdvancedFeaturesWindow->RequestDestroyWindow()
```

<a id="sym-492456"></a>

## SMetaHumanCharacterEditorMeshImportToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 29 · function

```
void SMetaHumanCharacterEditorMeshImportToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorMeshImportTool * InTool)
```

AST · строки 29–32

```
31 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492457"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 34 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorMeshImportToolView::GetToolProperties() const
```

AST · строки 34–38

```
36 Объявляет — const UMetaHumanCharacterEditorMeshImportTool* MeshImportTool = Cast<UMetaHumanCharacterEditorMeshImportTool>(Tool);
37 Возвращает IsValid(MeshImportTool) ? MeshImportTool->GetMeshImportProperties() : nullptr
```

<a id="sym-492458"></a>

## SMetaHumanCharacterEditorMeshImportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 40 · function

```
void SMetaHumanCharacterEditorMeshImportToolView::MakeToolView()
```

AST · строки 40–116

```
42 Если (ToolViewScrollBox.IsValid())
44   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportToolbarSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportWarningTextSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportLoadCustomMeshSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportLoadMeshPartsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportCustomMeshSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportMetaHumanMeshSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportKeyPointsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportFacialTrackingSection() ] ]
107 Если (ToolViewMainBox.IsValid())
109   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateMeshImportButtonSection() ]
```

<a id="sym-492459"></a>

## SMetaHumanCharacterEditorMeshImportToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 118 · function

```
void SMetaHumanCharacterEditorMeshImportToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 118–121

```
120 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, (PropertyAboutToChange) ? PropertyAboutToChange->GetName() : "")
```

<a id="sym-492460"></a>

## SMetaHumanCharacterEditorMeshImportToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 123 · function

```
void SMetaHumanCharacterEditorMeshImportToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 123–127

```
125 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
126 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492461"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolbarSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 129 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolbarSection()
```

AST · строки 129–171

```
131 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
132 Если (!MeshImportProperties)
134   Возвращает SNullWidget::NullWidget
137 Объявляет — TSharedRef<SSegmentedControl<EMetaHumanMeshImportMode>> ModeSelectionWidget = SNew(SSegmentedControl<EMetaHumanMeshImportMode>) .Value(this, &SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportMode) .OnValueChanged(this, &SMetaHumanCharacterEditorMeshImportToolView::OnMeshImportModeChanged);
142 Перебор — for (const EMetaHumanMeshImportMode Mode : TEnumRange<EMetaHumanMeshImportMode>())
144   Объявляет — FText SectionLabelText = FText::GetEmpty();
145   Выбор ветви — switch (Mode)
147     Ветка default
148     Ветка EMetaHumanMeshImportMode::Single
149       Записывает в SectionLabelText значение LOCTEXT("MeshImportMode_SingleMeshLabel", "Full Character")
150       Выходит из ближайшего цикла или switch — break;
151     Ветка EMetaHumanMeshImportMode::MeshParts
152       Записывает в SectionLabelText значение LOCTEXT("MeshImportMode_MeshPartsLabel", "Head and Body")
153       Выходит из ближайшего цикла или switch — break;
156   Вызывает ModeSelectionWidget->AddSlot(Mode) .Text(SectionLabelText)
160 Объявляет — const TSharedRef<SWidget> ToolbarSectionWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ ModeSelectionWidget ];
170 Возвращает ToolbarSectionWidget
```

<a id="sym-492462"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportWarningTextSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 173 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportWarningTextSection()
```

AST · строки 173–186

```
175 Объявляет — const TSharedRef<SWidget> WarningSectionWidget = SNew(SBox) .Padding(8.f) [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorMeshImportToolView::GetWarningText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .AutoWrapText(true) ];
185 Возвращает WarningSectionWidget
```

<a id="sym-492463"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadCustomMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 188 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadCustomMeshSection()
```

AST · строки 188–215

```
190 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
191 Если (!MeshImportProperties)
193   Возвращает SNullWidget::NullWidget
196 Объявляет — FProperty* CombinedMeshProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, CombinedMesh));
198 Объявляет — const TSharedRef<SWidget> LoadCustomMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportLoadCustomMeshSectionLabel", "Load Custom Mesh")) .Visibility(this, &SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportModeVisibility, EMetaHumanMeshImportMode::Single) .Content() [ SNew(SVerticalBox) // Combined Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyDefaultWidget(CombinedMeshProperty->GetDisplayNameText(), CombinedMeshProperty, MeshImportProperties, this) ] ];
214 Возвращает LoadCustomMeshSectionWidget
```

<a id="sym-492464"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadMeshPartsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 217 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadMeshPartsSection()
```

AST · строки 217–252

```
219 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
220 Если (!MeshImportProperties)
222   Возвращает SNullWidget::NullWidget
225 Объявляет — FProperty* BodyMeshProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, BodyMesh));
226 Объявляет — FProperty* HeadMeshProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, HeadMesh));
228 Объявляет — const TSharedRef<SWidget> LoadMeshPartsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportLoadMeshPartsSectionLabel", "Load Mesh Parts")) .Visibility(this, &SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportModeVisibility, EMetaHumanMeshImportMode::MeshParts) .Content() [ SNew(SVerticalBox) // Head Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyDefaultWidget(HeadMeshProperty->GetDisplayNameText(), HeadMeshProperty, MeshImportProperties, this) ] // Body Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyDefaultWidget(BodyMeshProperty->GetDisplayNameText(), BodyMeshProperty, MeshImportProperties, this) ] ];
251 Возвращает LoadMeshPartsSectionWidget
```

<a id="sym-492465"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 254 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection()
```

AST · строки 254–318

```
256 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
257 Если (!MeshImportProperties)
259   Возвращает SNullWidget::NullWidget
262 Объявляет — FProperty* UseGrayMaterialProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bUseGrayMaterialOnMesh));
263 Объявляет — FProperty* MeshColorProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, MeshColor));
264 Объявляет — FProperty* OpacityProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, MeshOpacity));
265 Объявляет — FProperty* MeshOffsetProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, MeshOffset));
267 Объявляет — const void* MeshImportPropertiesDefault = MeshImportProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshImportToolProperties>();
269 Объявляет — TSharedRef<SWidget> OpacityWidget = CreatePropertySpinBoxWidget(OpacityProperty->GetDisplayNameText(), OpacityProperty, MeshImportProperties, MeshImportPropertiesDefault);
270 Вызывает OpacityWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMesh; }))
275 Объявляет — TSharedRef<SWidget> MeshColorWidget = CreatePropertyColorPickerWidget(MeshColorProperty->GetDisplayNameText(), MeshColorProperty, MeshImportProperties, MeshImportPropertiesDefault);
276 Вызывает MeshColorWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMesh; }))
281 Объявляет — const TSharedRef<SWidget> CustomMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportCustomMeshSectionLabel", "Custom Mesh")) .Content() [ SNew(SVerticalBox) // Use Gray Material + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(UseGrayMaterialProperty->GetDisplayNameText(), UseGrayMaterialProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Mesh Color + SVerticalBox::Slot() .AutoHeight() [ MeshColorWidget ] // Mesh Opacity + SVerticalBox::Slot() .AutoHeight() [ OpacityWidget ] // Mesh Offset + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyDefaultWidget(MeshOffsetProperty->GetDisplayNameText(), MeshOffsetProperty, MeshImportProperties, this) ] ];
317 Возвращает CustomMeshSectionWidget
```

<a id="sym-492466"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection::__anonc69e50110102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 271 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection::__anonc69e50110102()
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [MeshImportProperties]
272 Возвращает MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMesh
```

<a id="sym-492467"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection::__anonc69e50110202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 277 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection::__anonc69e50110202()
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [MeshImportProperties]
278 Возвращает MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMesh
```

<a id="sym-492468"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 320 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection()
```

AST · строки 320–404

```
322 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
323 Если (!MeshImportProperties)
325   Возвращает SNullWidget::NullWidget
328 Объявляет — FProperty* ShowGuidesProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bUseGuidesTextureOnMetaHuman));
329 Объявляет — FProperty* UseGrayMaterialProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bUseGrayMaterialOnMetaHuman));
330 Объявляет — FProperty* MeshColorProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, MetaHumanMeshColor));
331 Объявляет — FProperty* OpacityProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, MetaHumanOpacity));
332 Объявляет — FProperty* OverlayProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, Overlay));
334 Объявляет — const void* MeshImportPropertiesDefault = MeshImportProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshImportToolProperties>();
335 Объявляет — TSharedRef<SWidget> ShowGuidesWidget = CreatePropertyCheckBoxWidget(ShowGuidesProperty->GetDisplayNameText(), ShowGuidesProperty, MeshImportProperties, MeshImportPropertiesDefault);
336 Вызывает ShowGuidesWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMetaHuman; }))
341 Объявляет — TSharedRef<SWidget> MetaHumanMeshColorWidget = CreatePropertyColorPickerWidget(MeshColorProperty->GetDisplayNameText(), MeshColorProperty, MeshImportProperties, MeshImportPropertiesDefault);
342 Вызывает MetaHumanMeshColorWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMetaHuman; }))
347 Объявляет — TSharedRef<SWidget> MetaHumanOpacityWidget = CreatePropertySpinBoxWidget(OpacityProperty->GetDisplayNameText(), OpacityProperty, MeshImportProperties, MeshImportPropertiesDefault);
348 Вызывает MetaHumanOpacityWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMetaHuman; }))
353 Объявляет — TSharedRef<SWidget> OverlayWidget = CreatePropertyComboBoxWidget<EMetaHumanCharacterOverlay>(OverlayProperty->GetDisplayNameText(), MeshImportProperties->Overlay, OverlayProperty, MeshImportProperties, MeshImportPropertiesDefault);
354 Вызывает OverlayWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMesh && MeshImportProperties->bUseGrayMaterialOnMetaHuman; }))
359 Объявляет — const TSharedRef<SWidget> MetaHumanMeshSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportMetaHumanMeshSectionLabel", "MetaHuman Mesh")) .Content() [ SNew(SVerticalBox) // Use Gray Material + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(UseGrayMaterialProperty->GetDisplayNameText(), UseGrayMaterialProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Mesh Color + SVerticalBox::Slot() .AutoHeight() [ MetaHumanMeshColorWidget ] // Guides texture + SVerticalBox::Slot() .AutoHeight() [ ShowGuidesWidget ] // MetaHuman Opacity + SVerticalBox::Slot() .AutoHeight() [ MetaHumanOpacityWidget ] // Overlay + SVerticalBox::Slot() .AutoHeight() [ OverlayWidget ] ];
403 Возвращает MetaHumanMeshSectionWidget
```

<a id="sym-492469"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 337 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110302()
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [MeshImportProperties]
338 Возвращает MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMetaHuman
```

<a id="sym-492470"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 343 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110402()
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [MeshImportProperties]
344 Возвращает MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMetaHuman
```

<a id="sym-492471"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 349 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110502()
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [MeshImportProperties]
350 Возвращает MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMetaHuman
```

<a id="sym-492472"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 355 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection::__anonc69e50110602()
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [MeshImportProperties]
356 Возвращает MeshImportProperties && MeshImportProperties->bUseGrayMaterialOnMesh && MeshImportProperties->bUseGrayMaterialOnMetaHuman
```

<a id="sym-492473"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportKeyPointsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 406 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportKeyPointsSection()
```

AST · строки 406–489

```
408 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
409 Если (!MeshImportProperties)
411   Возвращает SNullWidget::NullWidget
414 Объявляет — FProperty* KeyPointsScaleProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, KeyPointsScale));
415 Объявляет — FProperty* MHKeyPointsColorProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, MHKeyPointsColor));
416 Объявляет — FProperty* CustomKeyPointsColorProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, CustomKeyPointsColor));
417 Объявляет — FProperty* ShowConnectionLinesProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bShowConnectionLines));
418 Объявляет — FProperty* ShowPresetBodyKeyPointsProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bShowPresetKeyPoints));
419 Объявляет — FProperty* ShowCustomKeyPointsProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bShowCustomKeyPoints));
421 Объявляет — const void* MeshImportPropertiesDefault = MeshImportProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshImportToolProperties>();
423 Объявляет — const TSharedRef<SWidget> KeyPointsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportKeyPointsSectionLabel", "Key Points")) .Content() [ SNew(SVerticalBox) // MetaHuman Key Points Color + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyColorPickerWidget(MHKeyPointsColorProperty->GetDisplayNameText(), MHKeyPointsColorProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Custom Key Points Color + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyColorPickerWidget(CustomKeyPointsColorProperty->GetDisplayNameText(), CustomKeyPointsColorProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Key Points Scale + SVerticalBox::Slot() .AutoHeight() [ CreatePropertySpinBoxWidget(KeyPointsScaleProperty->GetDisplayNameText(), KeyPointsScaleProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Show Connection Lines + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowConnectionLinesProperty->GetDisplayNameText(), ShowConnectionLinesProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Show Preset Body Key Points + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowPresetBodyKeyPointsProperty->GetDisplayNameText(), ShowPresetBodyKeyPointsProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Show Custom Key Points + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowCustomKeyPointsProperty->GetDisplayNameText(), ShowCustomKeyPointsProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Delete Key Points button section + SVerticalBox::Slot() .Padding(10.f) .AutoHeight() [ CreateMeshImportToolButton ( LOCTEXT("DeleteKeyPoints_Text", "Delete Key Points"), LOCTEXT("DeleteKeyPoints_Tooltip", "Removes all manually placed custom key points, resetting to only the preset key points."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnDeleteKeyPointsButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsDeleteKeyPointsButtonEnabled), FAppStyle::GetBrush("Icons.Delete") ) ] ];
488 Возвращает KeyPointsSectionWidget
```

<a id="sym-492474"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportFacialTrackingSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 491 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportFacialTrackingSection()
```

AST · строки 491–544

```
493 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
494 Если (!MeshImportProperties)
496   Возвращает SNullWidget::NullWidget
499 Объявляет — FProperty* TrackingCurvesColorProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, TrackingCurvesColor));
500 Объявляет — FProperty* TrackingPointsColorProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, TrackingPointsColor));
501 Объявляет — FProperty* TrackingPointsSizeProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, TrackingPointsSize));
503 Объявляет — const void* MeshImportPropertiesDefault = MeshImportProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshImportToolProperties>();
505 Объявляет — TSharedRef<SWidget> TrackingCurvesColorWidget = CreatePropertyColorPickerWidget(TrackingCurvesColorProperty->GetDisplayNameText(), TrackingCurvesColorProperty, MeshImportProperties, MeshImportPropertiesDefault);
506 Вызывает TrackingCurvesColorWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled))
508 Объявляет — TSharedRef<SWidget> TrackingPointsColorWidget = CreatePropertyColorPickerWidget(TrackingPointsColorProperty->GetDisplayNameText(), TrackingPointsColorProperty, MeshImportProperties, MeshImportPropertiesDefault);
509 Вызывает TrackingPointsColorWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled))
511 Объявляет — TSharedRef<SWidget> TrackingPointsSizeWidget = CreatePropertySpinBoxWidget(TrackingPointsSizeProperty->GetDisplayNameText(), TrackingPointsSizeProperty, MeshImportProperties, MeshImportPropertiesDefault);
512 Вызывает TrackingPointsSizeWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled))
514 Объявляет — const TSharedRef<SWidget> FacialTrackingSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportFacialTrackingSectionLabel", "Facial Tracking")) .Content() [ SNew(SVerticalBox) // Tracking Curves Color + SVerticalBox::Slot() .AutoHeight() [ TrackingCurvesColorWidget ] // Tracking Points Color + SVerticalBox::Slot() .AutoHeight() [ TrackingPointsColorWidget ] // Tracking Points Size + SVerticalBox::Slot() .AutoHeight() [ TrackingPointsSizeWidget ] ];
543 Возвращает FacialTrackingSectionWidget
```

<a id="sym-492475"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 546 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection()
```

AST · строки 546–799

```
548 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
549 Если (!MeshImportProperties)
551   Возвращает SNullWidget::NullWidget
554 Объявляет — FProperty* HeadDeltaProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, HeadDelta));
555 Объявляет — FProperty* BodyDeltaProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, BodyDelta));
557 Объявляет — const void* MeshImportPropertiesDefault = MeshImportProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshImportToolProperties>();
559 Объявляет — TSharedRef<SWidget> HeadDeltaWidget = CreatePropertySpinBoxWidget(HeadDeltaProperty->GetDisplayNameText(), HeadDeltaProperty, MeshImportProperties, MeshImportPropertiesDefault);
560 Вызывает HeadDeltaWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->CanProcess(); }))
562 Объявляет — TSharedRef<SWidget> BodyDeltaWidget = CreatePropertySpinBoxWidget(BodyDeltaProperty->GetDisplayNameText(), BodyDeltaProperty, MeshImportProperties, MeshImportPropertiesDefault);
563 Вызывает BodyDeltaWidget->SetEnabled(TAttribute<bool>::CreateLambda([MeshImportProperties]() { return MeshImportProperties && MeshImportProperties->CanProcess(); }))
565 Объявляет — const TSharedRef<SWidget> ImportSectionWidget = SNew(SBorder) .Padding(-4.f, 4.f, -4.f, -4.f) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ActiveToolLabel")) [ SNew(SVerticalBox) // Manual Solve Action section + SVerticalBox::Slot() .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .IsExpanded(false) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Top) .RoundedBorders(false) .Label(LOCTEXT("MeshImportManualSolveActionsLabel", "Manual Solve Actions")) .Padding(12.f, 0.f) .Content() [ SNew(SVerticalBox) // Refinement Delta parameters section + SVerticalBox::Slot() .Padding(0.f, 2.f, 0.f, 0.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportRefinementDeltaSectionLabel", "Refinement Delta")) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .RoundedBorders(false) .Content() [ SNew(SVerticalBox) // Head Delta + SVerticalBox::Slot() .AutoHeight() [ HeadDeltaWidget ] // Body Delta + SVerticalBox::Slot() .AutoHeight() [ BodyDeltaWidget ] ] ] // Action buttons section + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) // Trace Facial Features / Delete Face Curves button section + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 2.f, 0.f) .FillWidth(1.f) [ CreateMeshImportToolButton ( LOCTEXT("TraceFacialFeaturesButton_Text", "Trace Facial Features"), LOCTEXT("TraceFacialFeaturesButton_Tooltip", "Analyzes the custom mesh head. Generates facial feature curves to improve the mesh fitting process."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnTraceFacialFeaturesButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsTraceFacialFeaturesButtonEnabled) ) ] + SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) .AutoWidth() [ CreateMeshImportToolButton ( FText::GetEmpty(), LOCTEXT("DeleteFaceCurvesButton_Tooltip", "Deletes all facial feature curves."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnDeleteFaceCurvesButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsDeleteFaceCurvesButtonEnabled), FAppStyle::GetBrush("Icons.Delete") ) ] ] // Solve buttons section + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) .FillWidth(.5f) [ CreateMeshImportToolButton ( LOCTEXT("SolveBodyButton_Text", "Solve Body"), LOCTEXT("SolveBodyButton_Tooltip", "Runs the solve pipeline on the body region only, leaving the head solve result unchanged."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnBodySolveStepButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsBodySolveStepButtonEnabled) ) ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, 2.f, 0.f) .FillWidth(.5f) [ CreateMeshImportToolButton ( LOCTEXT("SolveHeadButton_Text", "Solve Head"), LOCTEXT("SolveHeadButton_Tooltip", "Runs the solve pipeline on the head region only, leaving the body solve result unchanged."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnFaceSolveStepButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsFaceSolveStepButtonEnabled) ) ] ] // Reset buttons section + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) .FillWidth(.5f) [ CreateMeshImportToolButton ( LOCTEXT("ResetBody_Text", "Reset Body"), LOCTEXT("ResetBody_Tooltip", "Discards the current body solve result and resets the body mesh back to the standard MetaHuman body shape."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnResetBodyButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsResetBodyButtonEnabled), FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault") ) ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, 2.f, 0.f) .FillWidth(.5f) [ CreateMeshImportToolButton ( LOCTEXT("ResetHead_Text", "Reset Head"), LOCTEXT("ResetHead_Tooltip", "Discards the current head solve result and resets the head mesh back to the standard MetaHuman head shape."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnResetHeadButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsResetHeadButtonEnabled), FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault") ) ] ] // Refine Vertices button section + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportToolButton ( LOCTEXT("RefineVerticesButtonText", "Refine Vertices"), LOCTEXT("RefineVerticesButtonTooltip", "Applies an additional vertex-level refinement pass on top of the current solve result."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnRefineVerticesButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsRefineVerticesButtonEnabled) ) ] // Save Pose button section + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportToolButton ( LOCTEXT("SavePoseButton_Text", "Save Pose"), LOCTEXT("SavePoseButton_Tooltip", "Exports the current posed MetaHuman as a DNA asset."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnSavePoseButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsSavePoseButtonEnabled), FAppStyle::GetBrush("Icons.Export") ) ] // Advanced Features button section + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateMeshImportToolButton ( LOCTEXT("AdvancedFeaturesButton_Text", "Advanced Features"), LOCTEXT("AdvancedFeaturesButton_Tooltip", "Opens a window with advanced features to further customize the process."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesButtonClicked), /* bIsEnabled*/ true ) ] ] ] ] // Import button section + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(10.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ToolTipText(LOCTEXT("ImportButton_Tooltip", "Runs the full automated solve pipeline using the current imported custom mesh as input.")) .ForegroundColor(FLinearColor::White) .IsEnabled(this, &SMetaHumanCharacterEditorMeshImportToolView::IsImportButtonEnabled) .OnClicked(this, &SMetaHumanCharacterEditorMeshImportToolView::OnImportButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ImportButtonText", "Auto Solve")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ];
798 Возвращает ImportSectionWidget
```

<a id="sym-492476"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection::__anonc69e50110702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 560 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection::__anonc69e50110702()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [MeshImportProperties]
560 Возвращает MeshImportProperties && MeshImportProperties->CanProcess()
```

<a id="sym-492477"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection::__anonc69e50110802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 563 · function

```
SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection::__anonc69e50110802()
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [MeshImportProperties]
563 Возвращает MeshImportProperties && MeshImportProperties->CanProcess()
```

<a id="sym-492478"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateAdvancedPropertiesWindow

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 801 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateAdvancedPropertiesWindow()
```

AST · строки 801–902

```
803 Объявляет — UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
804 Если (!MeshImportProperties)
806   Возвращает SNullWidget::NullWidget
809 Объявляет — FProperty* ShowBodyModelMeshProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bShowBodyModelMesh));
810 Объявляет — FProperty* ShowBodyModelAPoseProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bShowBodyModelAPose));
811 Объявляет — FProperty* ShowMetaHumanAPoseProperty = UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bShowMetaHumanAPose));
813 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
814 Объявляет — FDetailsViewArgs DetailsViewArgs;
815 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
816 Записывает в DetailsViewArgs.bLockable значение false
817 Записывает в DetailsViewArgs.bAllowSearch значение false
818 Записывает в DetailsViewArgs.bHideSelectionTip значение true
819 Записывает в DetailsViewArgs.NotifyHook значение this
820 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
822 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
823 Записывает в StructureViewArgs.bShowObjects значение true
824 Записывает в StructureViewArgs.bShowAssets значение true
825 Записывает в StructureViewArgs.bShowClasses значение true
826 Записывает в StructureViewArgs.bShowInterfaces значение true
828 Объявляет — const TSharedRef<FStructOnScope> ConformSolveSettingsStructOnScope = MakeShared<FStructOnScope>(FBodyConformSolveSettings::StaticStruct(), (uint8*)&MeshImportProperties->BodySolveSettings);
829 Объявляет — const TSharedRef<FStructOnScope> RefinementSettingsStructOnScope = MakeShared<FStructOnScope>(FRefinementSettings::StaticStruct(), (uint8*)&MeshImportProperties->RefinementSettings);
831 Объявляет — const TSharedRef<IStructureDetailsView> ConformSolveSettingsDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, ConformSolveSettingsStructOnScope);
832 Объявляет — const TSharedRef<IStructureDetailsView> RefinementSettingsDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, RefinementSettingsStructOnScope);
834 Объявляет — const void* MeshImportPropertiesDefault = MeshImportProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorMeshImportToolProperties>();
836 Объявляет — const TSharedRef<SWidget> AdvancedSectionWidget = SNew(SScrollBox) + SScrollBox::Slot() .AutoSize() [ SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("MeshImportAdvancedSectionLabel", "Advanced")) .RoundedBorders(false) .Content() [ SNew(SVerticalBox) // Show Body Model Mesh + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowBodyModelMeshProperty->GetDisplayNameText(), ShowBodyModelMeshProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Show Body Model A-Pose + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowBodyModelAPoseProperty->GetDisplayNameText(), ShowBodyModelAPoseProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Show MetaHuman A-Pose + SVerticalBox::Slot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowMetaHumanAPoseProperty->GetDisplayNameText(), ShowMetaHumanAPoseProperty, MeshImportProperties, MeshImportPropertiesDefault) ] // Align Head button + SVerticalBox::Slot() .Padding(4.f, 8.f) .AutoHeight() [ CreateMeshImportToolButton ( LOCTEXT("AlignHeadButton_Text", "Align Head To Facial Tracking"), LOCTEXT("AlignHeadButton_Tooltip", "Aligns the head of the imported mesh to better match the facial tracking data."), FOnClicked::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnAlignHeadButtonClicked), TAttribute<bool>::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::IsAlignHeadButtonEnabled) ) ] // Body Solve Settings + SVerticalBox::Slot() .AutoHeight() [ ConformSolveSettingsDetailsView->GetWidget().ToSharedRef() ] // Refinement Settings + SVerticalBox::Slot() .AutoHeight() [ RefinementSettingsDetailsView->GetWidget().ToSharedRef() ] ] ];
901 Возвращает AdvancedSectionWidget
```

<a id="sym-492479"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolButton

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 904 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolButton(const FText & ButtonText,const FText & ToolTipText,const FOnClicked & OnClickedHandler,TAttribute<bool> IsEnabled,const FSlateBrush * Icon) const
```

AST · строки 904–949

```
907 Объявляет — TSharedPtr<SWidget> IconWidget = SNullWidget::NullWidget;
908 Если (Icon)
910   Записывает в IconWidget значение SNew(SImage) .Image(Icon) .DesiredSizeOverride(FVector2D(16.f, 8.f)) .ColorAndOpacity(FStyleColors::White)
916 Возвращает SNew(SBox) .HeightOverride(26.f) .HAlign(HAlign_Fill) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FLinearColor::White) .ToolTipText(ToolTipText) .IsEnabled(IsEnabled) .OnClicked(OnClickedHandler) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ IconWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 3.f, 2.f, 0.f) [ SNew(STextBlock) .Text(ButtonText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ]
```

<a id="sym-492480"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesWindowClosed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 951 · function

```
void SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesWindowClosed(const TSharedRef<SWindow> & Window)
```

Выполняет присваивание AdvancedFeaturesWindow из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 951–954

```
953 Записывает в AdvancedFeaturesWindow значение nullptr
```

<a id="sym-492481"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportMode

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 956 · function

```
EMetaHumanMeshImportMode SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportMode() const
```

AST · строки 956–964

```
958 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
960   Возвращает MeshImportProperties->Mode
963 Возвращает EMetaHumanMeshImportMode::Single
```

<a id="sym-492482"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnMeshImportModeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 966 · function

```
void SMetaHumanCharacterEditorMeshImportToolView::OnMeshImportModeChanged(EMetaHumanMeshImportMode Mode)
```

AST · строки 966–975

```
968 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
970   Записывает в MeshImportProperties->Mode значение Mode
971   Записывает в MeshImportProperties->bUseCharacterParts значение Mode == EMetaHumanMeshImportMode::MeshParts
972   Объявляет — FProperty* Property = FindFProperty<FProperty>(UMetaHumanCharacterEditorMeshImportToolProperties::StaticClass(), GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorMeshImportToolProperties, bUseCharacterParts));
973   Вызывает OnPostEditChangeProperty(Property, /*bIsInteractive*/false)
```

<a id="sym-492483"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnResetBodyButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 977 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnResetBodyButtonClicked()
```

AST · строки 977–985

```
979 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
981   Вызывает MeshImportProperties->ResetBody()
984 Возвращает FReply::Handled()
```

<a id="sym-492484"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnResetHeadButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 987 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnResetHeadButtonClicked()
```

AST · строки 987–995

```
989 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
991   Вызывает MeshImportProperties->ResetHead()
994 Возвращает FReply::Handled()
```

<a id="sym-492485"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnSavePoseButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 998 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnSavePoseButtonClicked()
```

AST · строки 998–1006

```
1000 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1002   Вызывает CastChecked<UMetaHumanCharacterEditorMeshImportTool>(GetTool())->ExportStateToDNA()
1005 Возвращает FReply::Handled()
```

<a id="sym-492486"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnDeleteKeyPointsButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1008 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnDeleteKeyPointsButtonClicked()
```

AST · строки 1008–1016

```
1010 Если (UMetaHumanCharacterEditorMeshImportTool* MeshImportTool = Cast<UMetaHumanCharacterEditorMeshImportTool>(Tool.Get()))
1012   Вызывает MeshImportTool->RemoveAllKeyPoints()
1015 Возвращает FReply::Handled()
```

<a id="sym-492487"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsResetBodyButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1018 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsResetBodyButtonEnabled() const
```

AST · строки 1018–1026

```
1020 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1022   Возвращает MeshImportProperties->CanReset()
1025 Возвращает false
```

<a id="sym-492488"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsResetHeadButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1028 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsResetHeadButtonEnabled() const
```

AST · строки 1028–1036

```
1030 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1032   Возвращает MeshImportProperties->CanReset()
1035 Возвращает false
```

<a id="sym-492489"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsSavePoseButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1038 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsSavePoseButtonEnabled() const
```

AST · строки 1038–1046

```
1040 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1042   Возвращает MeshImportProperties->CanProcess()
1045 Возвращает false
```

<a id="sym-492490"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsDeleteKeyPointsButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1048 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsDeleteKeyPointsButtonEnabled() const
```

AST · строки 1048–1056

```
1050 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1052   Возвращает MeshImportProperties->CanProcess()
1055 Возвращает false
```

<a id="sym-492491"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsTraceFacialFeaturesButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1058 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsTraceFacialFeaturesButtonEnabled() const
```

AST · строки 1058–1066

```
1060 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1062   Возвращает MeshImportProperties->CanTrackFace()
1065 Возвращает false
```

<a id="sym-492492"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1068 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled() const
```

AST · строки 1068–1076

```
1070 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1072   Возвращает MeshImportProperties->bShowFacialTracking
1075 Возвращает false
```

<a id="sym-492493"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnTraceFacialFeaturesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1078 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnTraceFacialFeaturesButtonClicked()
```

AST · строки 1078–1086

```
1080 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1082   Вызывает MeshImportProperties->TrackFace()
1085 Возвращает FReply::Handled()
```

<a id="sym-492494"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsDeleteFaceCurvesButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1088 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsDeleteFaceCurvesButtonEnabled() const
```

AST · строки 1088–1099

```
1090 Если (const UMetaHumanCharacterEditorMeshImportTool* MeshImportTool = Cast<UMetaHumanCharacterEditorMeshImportTool>(Tool.Get()))
1092   Если (MeshImportTool->GetMeshImportProperties())
1094     Возвращает MeshImportTool->HasFaceCurves() && MeshImportTool->GetMeshImportProperties()->CanProcess()
1098 Возвращает false
```

<a id="sym-492495"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnDeleteFaceCurvesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1101 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnDeleteFaceCurvesButtonClicked()
```

AST · строки 1101–1109

```
1103 Если (UMetaHumanCharacterEditorMeshImportTool* MeshImportTool = Cast<UMetaHumanCharacterEditorMeshImportTool>(Tool.Get()))
1105   Вызывает MeshImportTool->DeleteFaceCurves()
1108 Возвращает FReply::Handled()
```

<a id="sym-492496"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsAlignHeadButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1111 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsAlignHeadButtonEnabled() const
```

AST · строки 1111–1122

```
1113 Если (const UMetaHumanCharacterEditorMeshImportTool* MeshImportTool = Cast<UMetaHumanCharacterEditorMeshImportTool>(Tool.Get()))
1115   Если (MeshImportTool->GetMeshImportProperties())
1117     Возвращает MeshImportTool->HasFaceCurves() && MeshImportTool->GetMeshImportProperties()->CanProcess()
1121 Возвращает false
```

<a id="sym-492497"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnAlignHeadButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1124 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnAlignHeadButtonClicked()
```

AST · строки 1124–1132

```
1126 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1128   Вызывает MeshImportProperties->StartAlignHeadMeshConform()
1131 Возвращает FReply::Handled()
```

<a id="sym-492498"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsBodySolveStepButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1134 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsBodySolveStepButtonEnabled() const
```

AST · строки 1134–1142

```
1136 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1138   Возвращает MeshImportProperties->CanProcess()
1141 Возвращает false
```

<a id="sym-492499"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnBodySolveStepButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1144 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnBodySolveStepButtonClicked()
```

AST · строки 1144–1152

```
1146 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1148   Вызывает MeshImportProperties->StartBodyStepMeshConform()
1151 Возвращает FReply::Handled()
```

<a id="sym-492500"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsFaceSolveStepButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1154 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsFaceSolveStepButtonEnabled() const
```

AST · строки 1154–1162

```
1156 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1158   Возвращает MeshImportProperties->CanProcess()
1161 Возвращает false
```

<a id="sym-492501"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnFaceSolveStepButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1164 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnFaceSolveStepButtonClicked()
```

AST · строки 1164–1172

```
1166 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1168   Вызывает MeshImportProperties->StartFaceStepMeshConform()
1171 Возвращает FReply::Handled()
```

<a id="sym-492502"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsRefineVerticesButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1174 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsRefineVerticesButtonEnabled() const
```

AST · строки 1174–1182

```
1176 Если (const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1178   Возвращает MeshImportProperties->CanProcess()
1181 Возвращает false
```

<a id="sym-492503"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnRefineVerticesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1184 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnRefineVerticesButtonClicked()
```

AST · строки 1184–1192

```
1186 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1188   Вызывает MeshImportProperties->RefineVertices()
1191 Возвращает FReply::Handled()
```

<a id="sym-492504"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1194 · function

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsImportButtonEnabled() const
```

AST · строки 1194–1202

```
1196 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1198   Возвращает MeshImportProperties->CanProcess()
1201 Возвращает false
```

<a id="sym-492505"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1204 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesButtonClicked()
```

AST · строки 1204–1232

```
1206 Если (AdvancedFeaturesWindow.IsValid())
1208   Вызывает AdvancedFeaturesWindow->BringToFront()
1209   Возвращает FReply::Handled()
1212 Объявляет — const FText TitleText = LOCTEXT("AdvancedFeaturesWindow", "Advanced Features");
1213 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.0f, 600.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(true) .SupportsMaximize(true) .IsTopmostWindow(true) [ CreateAdvancedPropertiesWindow() ];
1226 Вызывает Window->SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesWindowClosed))
1228 Записывает в AdvancedFeaturesWindow значение Window
1229 Вызывает FSlateApplication::Get().AddWindow(Window)
1231 Возвращает FReply::Handled()
```

<a id="sym-492506"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1234 · function

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnImportButtonClicked()
```

AST · строки 1234–1242

```
1236 Если (UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties()))
1238   Вызывает MeshImportProperties->StartAutoMeshConform()
1241 Возвращает FReply::Handled()
```

<a id="sym-492507"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1244 · function

```
FText SMetaHumanCharacterEditorMeshImportToolView::GetWarningText() const
```

AST · строки 1244–1259

```
1246 Объявляет — const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
1247 Если (MeshImportProperties)
1249   Выбор ветви — switch (MeshImportProperties->Mode)
1251     Ветка EMetaHumanMeshImportMode::Single
1252       Возвращает LOCTEXT("MeshImportWarningText_SingleMesh", "Use a full body custom mesh to get an automatically rigged MetaHuman based on the closest match. Use this for creating a character from a scan or sculpt with a custom mesh that doesn’t match MetaHuman's topology.")
1253     Ветка EMetaHumanMeshImportMode::MeshParts
1254       Возвращает LOCTEXT("MeshImportWarningText_MeshParts", "Use a head and/or body custom mesh to get an automatically rigged MetaHuman based on the closest match. Use this for creating a character  from scans or sculpts with custom meshes that don’t match MetaHuman's topology.")
1258 Возвращает FText::GetEmpty()
```

<a id="sym-492508"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportModeVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.cpp, строка 1261 · function

```
EVisibility SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportModeVisibility(EMetaHumanMeshImportMode Mode) const
```

AST · строки 1261–1266

```
1263 Объявляет — const UMetaHumanCharacterEditorMeshImportToolProperties* MeshImportProperties = Cast<UMetaHumanCharacterEditorMeshImportToolProperties>(GetToolProperties());
1264 Объявляет — const bool bIsVisible = MeshImportProperties && MeshImportProperties->Mode == Mode;
1265 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-492509"></a>

## SMetaHumanCharacterEditorMeshImportToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 21 · function

```
SMetaHumanCharacterEditorMeshImportToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorToolView)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-492510"></a>

## SMetaHumanCharacterEditorMeshImportToolView::~SMetaHumanCharacterEditorMeshImportToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 25 · prototype

```
SLATE_END_ARGS () SMetaHumanCharacterEditorMeshImportToolView::~SMetaHumanCharacterEditorMeshImportToolView()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-492511"></a>

## SMetaHumanCharacterEditorMeshImportToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 28 · prototype

```
void SMetaHumanCharacterEditorMeshImportToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorMeshImportTool * InTool)
```

[Разбор связанной реализации](symbols-0493.md#sym-492456)

Комментарий исходника

```
Constructs the widget.
```

<a id="sym-492512"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 32 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorMeshImportToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492457)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492513"></a>

## SMetaHumanCharacterEditorMeshImportToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 33 · prototype

```
void SMetaHumanCharacterEditorMeshImportToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492458)

<a id="sym-492514"></a>

## SMetaHumanCharacterEditorMeshImportToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 37 · prototype

```
void SMetaHumanCharacterEditorMeshImportToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492459)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492515"></a>

## SMetaHumanCharacterEditorMeshImportToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 38 · prototype

```
void SMetaHumanCharacterEditorMeshImportToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492460)

<a id="sym-492516"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolbarSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 43 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolbarSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492461)

Комментарий исходника

```
Creates the section widget for showing the toolbar
```

<a id="sym-492517"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportWarningTextSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 46 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportWarningTextSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492462)

Комментарий исходника

```
Creates the section widget for showing the warning text
```

<a id="sym-492518"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadCustomMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 49 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadCustomMeshSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492463)

Комментарий исходника

```
Creates the section widget for showing the Load Custom Mesh properties
```

<a id="sym-492519"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadMeshPartsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 52 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportLoadMeshPartsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492464)

Комментарий исходника

```
Creates the section widget for showing the Load Mesh Parts properties
```

<a id="sym-492520"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 55 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportCustomMeshSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492465)

Комментарий исходника

```
Creates the section widget for showing the Custom Mesh properties
```

<a id="sym-492521"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 58 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportMetaHumanMeshSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492468)

Комментарий исходника

```
Creates the section widget for showing the MetaHuman Mesh properties
```

<a id="sym-492522"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportKeyPointsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 61 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportKeyPointsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492473)

Комментарий исходника

```
Creates the section widget for showing the Key Points properties
```

<a id="sym-492523"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportFacialTrackingSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 64 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportFacialTrackingSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492474)

Комментарий исходника

```
Creates the section widget for showing the Facial Tracking properties
```

<a id="sym-492524"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 67 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportButtonSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492475)

Комментарий исходника

```
Creates the section widget for showing the Import button section.
```

<a id="sym-492525"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateAdvancedPropertiesWindow

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 70 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateAdvancedPropertiesWindow()
```

[Разбор связанной реализации](symbols-0493.md#sym-492478)

Комментарий исходника

```
Creates the window content for showing the advanced parameters properties.
```

<a id="sym-492526"></a>

## SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolButton

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 73 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorMeshImportToolView::CreateMeshImportToolButton(const FText & ButtonText,const FText & ToolTipText,const FOnClicked & OnClickedHandler,TAttribute<bool> IsEnabled,const FSlateBrush * Icon=nullptr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492479)

Комментарий исходника

```
Helper function to create a button for the mesh import tool.
```

<a id="sym-492527"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesWindowClosed

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 76 · prototype

```
void SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0493.md#sym-492480)

Комментарий исходника

```
Called when the advanced features window is closed.
```

<a id="sym-492528"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportMode

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 79 · prototype

```
EMetaHumanMeshImportMode SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportMode() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492481)

Комментарий исходника

```
Gets the current mesh import mode from the tool properties.
```

<a id="sym-492529"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnMeshImportModeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 82 · prototype

```
void SMetaHumanCharacterEditorMeshImportToolView::OnMeshImportModeChanged(EMetaHumanMeshImportMode Mode)
```

[Разбор связанной реализации](symbols-0493.md#sym-492482)

Комментарий исходника

```
Called when the mesh import mode is changed by the user.
```

<a id="sym-492530"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnResetBodyButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 85 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnResetBodyButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492483)

Комментарий исходника

```
Called when the Reset Body button is clicked.
```

<a id="sym-492531"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsResetBodyButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 88 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsResetBodyButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492487)

Комментарий исходника

```
True if the Reset Body button is enabled.
```

<a id="sym-492532"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnResetHeadButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 91 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnResetHeadButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492484)

Комментарий исходника

```
Called when the Reset Head button is clicked.
```

<a id="sym-492533"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsResetHeadButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 94 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsResetHeadButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492488)

Комментарий исходника

```
True if the Reset Head button is enabled.
```

<a id="sym-492534"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnSavePoseButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 97 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnSavePoseButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492485)

Комментарий исходника

```
Called when the Save Pose button is clicked.
```

<a id="sym-492535"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsSavePoseButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 100 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsSavePoseButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492489)

Комментарий исходника

```
True if the Save Pose button is enabled.
```

<a id="sym-492536"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnDeleteKeyPointsButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 103 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnDeleteKeyPointsButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492486)

Комментарий исходника

```
Called when the Delete Key Points button is clicked.
```

<a id="sym-492537"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsDeleteKeyPointsButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 106 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsDeleteKeyPointsButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492490)

Комментарий исходника

```
True if the Delete Key Points button is enabled.
```

<a id="sym-492538"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsTraceFacialFeaturesButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 109 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsTraceFacialFeaturesButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492491)

Комментарий исходника

```
True if the Trace Facial Features button is enabled.
```

<a id="sym-492539"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 112 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsFacialCurvesEditingEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492492)

Комментарий исходника

```
True if the Facial Curves editing is enabled.
```

<a id="sym-492540"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnTraceFacialFeaturesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 115 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnTraceFacialFeaturesButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492493)

Комментарий исходника

```
Called when the Trace Facial Features button is clicked.
```

<a id="sym-492541"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsDeleteFaceCurvesButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 118 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsDeleteFaceCurvesButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492494)

Комментарий исходника

```
True if the Delete Face Curves button is enabled.
```

<a id="sym-492542"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnDeleteFaceCurvesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 121 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnDeleteFaceCurvesButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492495)

Комментарий исходника

```
Called when the Delete Face Curves button is clicked.
```

<a id="sym-492543"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsAlignHeadButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 124 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsAlignHeadButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492496)

Комментарий исходника

```
True if the Align Head button is enabled.
```

<a id="sym-492544"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnAlignHeadButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 127 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnAlignHeadButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492497)

Комментарий исходника

```
Called when the Align Head button is clicked.
```

<a id="sym-492545"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsBodySolveStepButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 130 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsBodySolveStepButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492498)

Комментарий исходника

```
True if the Body Solve Step button is enabled.
```

<a id="sym-492546"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnBodySolveStepButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 133 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnBodySolveStepButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492499)

Комментарий исходника

```
Called when the Body Solve Step button is clicked.
```

<a id="sym-492547"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsFaceSolveStepButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 136 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsFaceSolveStepButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492500)

Комментарий исходника

```
True if the Face Solve Step button is enabled.
```

<a id="sym-492548"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnFaceSolveStepButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 139 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnFaceSolveStepButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492501)

Комментарий исходника

```
Called when the Face Solve Step button is clicked.
```

<a id="sym-492549"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsRefineVerticesButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 142 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsRefineVerticesButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492502)

Комментарий исходника

```
True if the Refine Vertices button is enabled.
```

<a id="sym-492550"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnRefineVerticesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 145 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnRefineVerticesButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492503)

Комментарий исходника

```
Called when the Refine Vertices button is clicked.
```

<a id="sym-492551"></a>

## SMetaHumanCharacterEditorMeshImportToolView::IsImportButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 148 · prototype

```
bool SMetaHumanCharacterEditorMeshImportToolView::IsImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492504)

Комментарий исходника

```
True if the Import button is enabled.
```

<a id="sym-492552"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 151 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnAdvancedFeaturesButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492505)

Комментарий исходника

```
Called when the Advanced Features button is clicked.
```

<a id="sym-492553"></a>

## SMetaHumanCharacterEditorMeshImportToolView::OnImportButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 154 · prototype

```
FReply SMetaHumanCharacterEditorMeshImportToolView::OnImportButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492506)

Комментарий исходника

```
Called when the Import button is clicked.
```

<a id="sym-492554"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetWarningText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 157 · prototype

```
FText SMetaHumanCharacterEditorMeshImportToolView::GetWarningText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492507)

Комментарий исходника

```
Gets the text for the warning panel
```

<a id="sym-492555"></a>

## SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportModeVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorMeshImportToolView.h, строка 160 · prototype

```
EVisibility SMetaHumanCharacterEditorMeshImportToolView::GetMeshImportModeVisibility(EMetaHumanMeshImportMode Mode) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492508)

Комментарий исходника

```
Gets the visibility according to given the mesh import mode
```

<a id="sym-492556"></a>

## SMetaHumanCharacterEditorPipelineToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 17 · function

```
void SMetaHumanCharacterEditorPipelineToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorPipelineTool * InTool)
```

AST · строки 17–20

```
19 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492557"></a>

## SMetaHumanCharacterEditorPipelineToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 22 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorPipelineToolView::GetToolProperties() const
```

AST · строки 22–26

```
24 Объявляет — const UMetaHumanCharacterEditorPipelineTool* PipelineTool = Cast<UMetaHumanCharacterEditorPipelineTool>(Tool);
25 Возвращает IsValid(PipelineTool) ? PipelineTool->GetPipelineProperty() : nullptr
```

<a id="sym-492558"></a>

## SMetaHumanCharacterEditorPipelineToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 28 · function

```
void SMetaHumanCharacterEditorPipelineToolView::MakeToolView()
```

AST · строки 28–54

```
30 Если (ToolViewScrollBox.IsValid())
32   Операция — ToolViewScrollBox->AddSlot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f, 10.f) .AutoHeight() [ CreatePipelineToolViewDetailsViewSection() ] ]
45 Если (ToolViewMainBox.IsValid())
47   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreatePipelineToolViewAssembleSection() ]
```

<a id="sym-492559"></a>

## SMetaHumanCharacterEditorPipelineToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 56 · function

```
void SMetaHumanCharacterEditorPipelineToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 56–59

```
58 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492560"></a>

## SMetaHumanCharacterEditorPipelineToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 61 · function

```
void SMetaHumanCharacterEditorPipelineToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 61–65

```
63 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
64 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492561"></a>

## SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewDetailsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 67 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewDetailsViewSection()
```

AST · строки 67–87

```
69 Объявляет — UMetaHumanCharacterEditorPipelineToolProperties* Properties = Cast<UMetaHumanCharacterEditorPipelineToolProperties>(GetToolProperties());
70 Если (!Properties)
72   Возвращает SNullWidget::NullWidget
75 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(FName("PropertyEditor"));
76 Объявляет — FDetailsViewArgs DetailsViewArgs;
77 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
78 Записывает в DetailsViewArgs.bLockable значение false
79 Записывает в DetailsViewArgs.bAllowSearch значение false
80 Записывает в DetailsViewArgs.bHideSelectionTip значение true
81 Записывает в DetailsViewArgs.NotifyHook значение this
82 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
84 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
85 Вызывает DetailsView->SetObject(Properties)
86 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-492562"></a>

## SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewAssembleSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 89 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewAssembleSection()
```

AST · строки 89–137

```
91 Возвращает SNew(SBorder) .Padding(-4.f) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ActiveToolLabel")) [ SNew(SVerticalBox) // Build warning label +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(4.f) [ SNew(SWarningOrErrorBox) .AutoWrapText(true) .MessageStyle(EMessageStyle::Warning) .Visibility(this, &SMetaHumanCharacterEditorPipelineToolView::GetWarningVisibility) .Message_Lambda([this](){ return BuildErrorMsg; }) ] ] // Build button +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(10.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), FName("FlatButton.Success")) .ForegroundColor(FLinearColor::White) .IsEnabled(this, &SMetaHumanCharacterEditorPipelineToolView::IsAssembleButtonEnabled) .OnClicked(this, &SMetaHumanCharacterEditorPipelineToolView::OnAssembleButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMetaHumanCharacterEditorPipelineToolView::GetAssembleButtonText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ]
```

<a id="sym-492563"></a>

## SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewAssembleSection::__anonf0dc3fdf0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 109 · function

```
SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewAssembleSection::__anonf0dc3fdf0102()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [this]
109 Возвращает BuildErrorMsg
```

<a id="sym-492564"></a>

## SMetaHumanCharacterEditorPipelineToolView::IsAssembleButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 139 · function

```
bool SMetaHumanCharacterEditorPipelineToolView::IsAssembleButtonEnabled() const
```

AST · строки 139–148

```
141 Если (const UMetaHumanCharacterEditorPipelineTool* PipelineTool = Cast<UMetaHumanCharacterEditorPipelineTool>(Tool))
143   Объявляет — FText ErrorMsg;
144   Возвращает PipelineTool->CanBuild(ErrorMsg)
147 Возвращает false
```

<a id="sym-492565"></a>

## SMetaHumanCharacterEditorPipelineToolView::OnAssembleButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 150 · function

```
FReply SMetaHumanCharacterEditorPipelineToolView::OnAssembleButtonClicked()
```

AST · строки 150–158

```
152 Если (const UMetaHumanCharacterEditorPipelineTool* PipelineTool = Cast<UMetaHumanCharacterEditorPipelineTool>(Tool))
154   Вызывает PipelineTool->Build()
157 Возвращает FReply::Handled()
```

<a id="sym-492566"></a>

## SMetaHumanCharacterEditorPipelineToolView::GetAssembleButtonText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 160 · function

```
FText SMetaHumanCharacterEditorPipelineToolView::GetAssembleButtonText() const
```

Возвращает результат LOCTEXT с аргументами "AssembleButtonText", "Assemble". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–164

```
163 Возвращает LOCTEXT("AssembleButtonText", "Assemble")
```

<a id="sym-492567"></a>

## SMetaHumanCharacterEditorPipelineToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.cpp, строка 166 · function

```
EVisibility SMetaHumanCharacterEditorPipelineToolView::GetWarningVisibility() const
```

AST · строки 166–179

```
168 Если (const UMetaHumanCharacterEditorPipelineTool* PipelineTool = Cast<UMetaHumanCharacterEditorPipelineTool>(Tool))
170   Объявляет — SMetaHumanCharacterEditorPipelineToolView* MutableThis = const_cast<SMetaHumanCharacterEditorPipelineToolView*>(this);
172   Если (PipelineTool->CanBuild(MutableThis->BuildErrorMsg))
174     Возвращает EVisibility::Collapsed
178 Возвращает EVisibility::HitTestInvisible
```

<a id="sym-492568"></a>

## SMetaHumanCharacterEditorPipelineToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 18 · function

```
SMetaHumanCharacterEditorPipelineToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorToolView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-492569"></a>

## SMetaHumanCharacterEditorPipelineToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 19 · prototype

```
SMetaHumanCharacterEditorPipelineToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492570"></a>

## SMetaHumanCharacterEditorPipelineToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 25 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorPipelineToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492557)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492571"></a>

## SMetaHumanCharacterEditorPipelineToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 26 · prototype

```
void SMetaHumanCharacterEditorPipelineToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492558)

<a id="sym-492572"></a>

## SMetaHumanCharacterEditorPipelineToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 30 · prototype

```
void SMetaHumanCharacterEditorPipelineToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492559)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492573"></a>

## SMetaHumanCharacterEditorPipelineToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 31 · prototype

```
void SMetaHumanCharacterEditorPipelineToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492560)

<a id="sym-492574"></a>

## SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewDetailsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 36 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewDetailsViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492561)

Комментарий исходника

```
Creates the section widget for showing the main Details View.
```

<a id="sym-492575"></a>

## SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewAssembleSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 39 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPipelineToolView::CreatePipelineToolViewAssembleSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492562)

Комментарий исходника

```
Creates the section widget for showing the Assemble button.
```

<a id="sym-492576"></a>

## SMetaHumanCharacterEditorPipelineToolView::IsAssembleButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 42 · prototype

```
bool SMetaHumanCharacterEditorPipelineToolView::IsAssembleButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492564)

Комментарий исходника

```
True if the Assemble button is enabled.
```

<a id="sym-492577"></a>

## SMetaHumanCharacterEditorPipelineToolView::OnAssembleButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 45 · prototype

```
FReply SMetaHumanCharacterEditorPipelineToolView::OnAssembleButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492565)

Комментарий исходника

```
Called when the Assemble button is clicked.
```

<a id="sym-492578"></a>

## SMetaHumanCharacterEditorPipelineToolView::GetAssembleButtonText

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 48 · prototype

```
FText SMetaHumanCharacterEditorPipelineToolView::GetAssembleButtonText() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492566)

Комментарий исходника

```
Gets the Assemble button label text.
```

<a id="sym-492579"></a>

## SMetaHumanCharacterEditorPipelineToolView::GetWarningVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPipelineToolView.h, строка 51 · prototype

```
EVisibility SMetaHumanCharacterEditorPipelineToolView::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492567)

Комментарий исходника

```
Gets the warning message visibility.
```

<a id="sym-492580"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 39 · function

```
SLATE_IMPLEMENT_WIDGET(SMetaHumanCharacterEditorPresetsToolView)
```

Границы Ctags · строки 39–42

```
41 Пустое тело функции.
```

<a id="sym-492581"></a>

## SMetaHumanCharacterEditorPresetsToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 44 · function

```
void SMetaHumanCharacterEditorPresetsToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorPresetsTool * InTool)
```

AST · строки 44–47

```
46 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492582"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 49 · function

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsPanelStatus() const
```

AST · строки 49–59

```
51 Объявляет — FMetaHumanCharacterAssetViewsPanelStatus Status;
52 Если (AssetViewsPanel.IsValid())
54   Записывает в Status значение AssetViewsPanel->GetAssetViewsPanelStatus()
57 Записывает в Status.ToolViewName значение GetToolViewNameID()
58 Возвращает Status
```

<a id="sym-492583"></a>

## SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 61 · function

```
void SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

AST · строки 61–67

```
63 Если (AssetViewsPanel.IsValid() && Status.ToolViewName == GetToolViewNameID())
65   Вызывает AssetViewsPanel->UpdateAssetViewsPanelStatus(Status)
```

<a id="sym-492584"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 69 · function

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsStatusArray() const
```

AST · строки 69–78

```
71 Объявляет — TArray<FMetaHumanCharacterAssetViewStatus> StatusArray;
72 Если (AssetViewsPanel.IsValid())
74   Записывает в StatusArray значение AssetViewsPanel->GetAssetViewsStatusArray()
77 Возвращает StatusArray
```

<a id="sym-492585"></a>

## SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 80 · function

```
void SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

AST · строки 80–86

```
82 Если (AssetViewsPanel.IsValid() && !StatusArray.IsEmpty())
84   Вызывает AssetViewsPanel->UpdateAssetViewsStatus(StatusArray)
```

<a id="sym-492586"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 88 · function

```
const FName & SMetaHumanCharacterEditorPresetsToolView::GetToolViewNameID() const
```

Границы Ctags · строки 88–91

```
90 Возвращает UE::MetaHuman::Private::PresetsToolViewNameID
```

<a id="sym-492587"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 93 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorPresetsToolView::GetToolProperties() const
```

AST · строки 93–97

```
95 Объявляет — const UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
96 Возвращает IsValid(PresetsTool) ? PresetsTool->GetPresetsToolProperties() : nullptr
```

<a id="sym-492588"></a>

## SMetaHumanCharacterEditorPresetsToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 99 · function

```
void SMetaHumanCharacterEditorPresetsToolView::MakeToolView()
```

AST · строки 99–133

```
101 Если (ToolViewScrollBox.IsValid())
103   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreatePresetsToolViewPresetsViewSection() ] ]
117 Если (ToolViewMainBox.IsValid())
119   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreatePresetsToolViewManagementSection() ]
126   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreatePresetsToolViewLibrarySection() ]
```

<a id="sym-492589"></a>

## SMetaHumanCharacterEditorPresetsToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 135 · function

```
void SMetaHumanCharacterEditorPresetsToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 135–138

```
137 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492590"></a>

## SMetaHumanCharacterEditorPresetsToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 140 · function

```
void SMetaHumanCharacterEditorPresetsToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 140–144

```
142 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
143 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492591"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewPresetsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 146 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewPresetsViewSection()
```

AST · строки 146–220

```
148 Объявляет — UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
149 Объявляет — TWeakObjectPtr<UMetaHumanCharacter> Character = UE::ToolTarget::GetTargetMetaHumanCharacter(PresetsTool->GetTarget());
150 Если (!Character.IsValid())
152   Возвращает SNullWidget::NullWidget
155 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
156 Если (!MetaHumanEditorSettings->GetOnPresetsDirectoriesChanged().IsBoundToObject(this))
158   Вызывает MetaHumanEditorSettings->GetOnPresetsDirectoriesChanged().BindSP(this, &SMetaHumanCharacterEditorPresetsToolView::OnPresetsDirectoriesChanged)
161 Объявляет — const TSharedRef<SWidget> PresetsViewSectionWidget = SNew(SVerticalBox) // Presets View section + SVerticalBox::Slot() .Padding(4.f, 10.f) .AutoHeight() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(-2.f) .AutoHeight() [ SNew(SBox) .HeightOverride(30.f) [ SNew(SImage) .Image(FMetaHumanCharacterEditorStyle::Get().GetBrush(TEXT("MetaHumanCharacterEditorTools.Rounded.DefaultBrush"))) ] ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) [ SNew(SBox) ] ] + SOverlay::Slot() .Padding(0.f, 2.f) [ SAssignNew(AssetViewsPanel, SMetaHumanCharacterEditorAssetViewsPanel) .AutoHeight(true) .AllowDragging(false) .AllowSlots(false) .AllowMultiSelection(false) .AllowSlotMultiSelection(false) .ShowThumbnailType(true) .AssetViewSections(this, &SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections) .ExcludedObjects({ Character.Get() }) .VirtualFolderClassesToFilter({ UMetaHumanCharacter::StaticClass() }) .OnOverrideThumbnail(this, &SMetaHumanCharacterEditorPresetsToolView::OnOverrideItemThumbnailBrush) .OnPopulateAssetViewsItems(this, &SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems) .OnProcessDroppedFolders(this, &SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders) .OnItemActivated(this, &SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolItemActivated) .OnItemDeleted(this, &SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolVirtualItemDeleted) .CanDeleteItem(this, &SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsToolVirtualItem) .OnFolderDeleted(this, &SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted) .CanDeleteFolder(this, &SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder) .OnHadleVirtualItem(this, &SMetaHumanCharacterEditorPresetsToolView::OnHandlePresetsVirtualItem) ] ];
219 Возвращает PresetsViewSectionWidget
```

<a id="sym-492592"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewManagementSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 222 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewManagementSection()
```

AST · строки 222–279

```
224 Объявляет — const FMetaHumanCharacterEditorToolCommands& Commands = FMetaHumanCharacterEditorToolCommands::Get();
225 Записывает в CommandList значение MakeShareable(new FUICommandList)
227 Вызывает CommandList->MapAction ( Commands.PresetProperties, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow), FCanExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorPresetsToolView::IsPropertiesEditingEnabled), FIsActionChecked::CreateLambda([this]() { return PresetsPropertiesWindow.IsValid(); }) )
238 Вызывает CommandList->MapAction ( Commands.ApplyPreset, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorPresetsToolView::ApplyPreset), FCanExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorPresetsToolView::IsPropertiesEditingEnabled) )
245 Объявляет — const TSharedRef<FSlimHorizontalUniformToolBarBuilder> ToolbarBuilder = MakeShareable(new FSlimHorizontalUniformToolBarBuilder(CommandList, FMultiBoxCustomization(TEXT("SlimHorizontal"))));
246 Вызывает ToolbarBuilder->SetStyle(&FAppStyle::Get(), "SlimPaletteToolBar")
248 Объявляет — FButtonArgs PresetPropertiesArgs;
249 Записывает в PresetPropertiesArgs.CommandList значение CommandList
250 Записывает в PresetPropertiesArgs.Command значение Commands.PresetProperties
254 Объявляет — FButtonArgs ApplyPresetArgs;
255 Записывает в ApplyPresetArgs.CommandList значение CommandList
256 Записывает в ApplyPresetArgs.Command значение Commands.ApplyPreset
257 Вызывает ToolbarBuilder->AddToolBarButton(ApplyPresetArgs)
259 Объявляет — const TSharedRef<SWidget> ManagementSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("ManagementSectionLabel", "Presets Management")) .Padding(-4.f) .RoundedBorders(false) .Content() [ SNew(SVerticalBox) // Presets Management buttons section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(4.f, 4.f, 4.f, 8.f) .AutoHeight() [ ToolbarBuilder->MakeWidget() ] ];
278 Возвращает ManagementSectionWidget
```

<a id="sym-492593"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewManagementSection::__anon2f63868f0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 233 · function

```
SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewManagementSection::__anon2f63868f0102()
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Возвращает PresetsPropertiesWindow.IsValid()
```

<a id="sym-492594"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewLibrarySection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 281 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewLibrarySection()
```

AST · строки 281–348

```
283 Объявляет — UMetaHumanCharacterEditorPresetsToolProperties* PrestsToolProperties = Cast<UMetaHumanCharacterEditorPresetsToolProperties>(GetToolProperties());
284 Если (!PrestsToolProperties)
286   Возвращает SNullWidget::NullWidget
289 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
290 Объявляет — FDetailsViewArgs DetailsViewArgs;
291 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
292 Записывает в DetailsViewArgs.bLockable значение false
293 Записывает в DetailsViewArgs.bAllowSearch значение false
294 Записывает в DetailsViewArgs.bHideSelectionTip значение true
295 Записывает в DetailsViewArgs.NotifyHook значение this
296 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
298 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
299 Записывает в StructureViewArgs.bShowObjects значение true
300 Записывает в StructureViewArgs.bShowAssets значение true
301 Записывает в StructureViewArgs.bShowClasses значение true
302 Записывает в StructureViewArgs.bShowInterfaces значение true
304 Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FMetaHumanCharacterPresetsLibraryProperties::StaticStruct(), (uint8*)&PrestsToolProperties->LibraryManagement);
305 Объявляет — TSharedRef<IStructureDetailsView> StructDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, StructOnScope);
307 Объявляет — const TSharedRef<SWidget> LibrarySectionWidget = SNew(SBorder) .Padding(-4.f) .BorderImage(FMetaHumanCharacterEditorStyle::Get().GetBrush("MetaHumanCharacterEditorTools.ActiveToolLabel")) .Visibility(EVisibility::Collapsed) [ SNew(SVerticalBox) // Library Management details view section + SVerticalBox::Slot() .AutoHeight() [ StructDetailsView->GetWidget().ToSharedRef() ] // Inspect button section + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(10.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .IsEnabled(this, &SMetaHumanCharacterEditorPresetsToolView::IsInspectButtonEnabled) .OnClicked(this, &SMetaHumanCharacterEditorPresetsToolView::OnInspectButtonClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InspectPathPresetsToolButton", "Inspect Path")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ];
347 Возвращает LibrarySectionWidget
```

<a id="sym-492595"></a>

## SMetaHumanCharacterEditorPresetsToolView::MakePresetPropertiesWindow

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 350 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::MakePresetPropertiesWindow()
```

AST · строки 350–417

```
352 Объявляет — UMetaHumanCharacterEditorPresetsToolProperties* PrestsToolProperties = Cast<UMetaHumanCharacterEditorPresetsToolProperties>(GetToolProperties());
353 Если (!PrestsToolProperties)
355   Возвращает SNullWidget::NullWidget
358 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
359 Объявляет — FDetailsViewArgs DetailsViewArgs;
360 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
361 Записывает в DetailsViewArgs.bLockable значение false
362 Записывает в DetailsViewArgs.bAllowSearch значение false
363 Записывает в DetailsViewArgs.bHideSelectionTip значение true
364 Записывает в DetailsViewArgs.NotifyHook значение this
365 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
367 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
368 Записывает в StructureViewArgs.bShowObjects значение true
369 Записывает в StructureViewArgs.bShowAssets значение true
370 Записывает в StructureViewArgs.bShowClasses значение true
371 Записывает в StructureViewArgs.bShowInterfaces значение true
373 Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FMetaHumanCharacterPresetsManagementProperties::StaticStruct(), (uint8*)&PrestsToolProperties->PresetsManagement);
374 Объявляет — TSharedRef<IStructureDetailsView> StructDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, StructOnScope);
376 Объявляет — const TSharedRef<SWidget> PresetPropertiesContent = SNew(SVerticalBox) // Details View section + SVerticalBox::Slot() .FillHeight(.8f) [ StructDetailsView->GetWidget().ToSharedRef() ] // Dialog section + SVerticalBox::Slot() .FillHeight(.2f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(10.f, 0.f) [ SNew(SHorizontalBox) // Accept button section +SHorizontalBox::Slot() [ SNew(SPrimaryButton) .OnClicked(this, &SMetaHumanCharacterEditorPresetsToolView::OnAcceptPresetPropertiesClicked) .Text(LOCTEXT("PresetsPropertiesWindowAcceptButton", "Accept")) ] // Cancel button section + SHorizontalBox::Slot() [ SNew(SButton) .OnClicked(this, &SMetaHumanCharacterEditorPresetsToolView::OnCancelPresetPropertiesClicked) .Text(LOCTEXT("PresetsPropertiesWindowCancelButton", "Cancel")) ] ] ];
416 Возвращает PresetPropertiesContent
```

<a id="sym-492596"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnAcceptPresetPropertiesClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 419 · function

```
FReply SMetaHumanCharacterEditorPresetsToolView::OnAcceptPresetPropertiesClicked()
```

AST · строки 419–429

```
421 Если (PresetsPropertiesWindow.IsValid())
423   Вызывает FSlateApplication::Get().RequestDestroyWindow(PresetsPropertiesWindow.ToSharedRef())
428 Возвращает FReply::Handled()
```

<a id="sym-492597"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnCancelPresetPropertiesClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 431 · function

```
FReply SMetaHumanCharacterEditorPresetsToolView::OnCancelPresetPropertiesClicked()
```

AST · строки 431–441

```
433 Если (PresetsPropertiesWindow.IsValid())
435   Вызывает FSlateApplication::Get().RequestDestroyWindow(PresetsPropertiesWindow.ToSharedRef())
440 Возвращает FReply::Handled()
```

<a id="sym-492598"></a>

## SMetaHumanCharacterEditorPresetsToolView::IsPropertiesEditingEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 443 · function

```
bool SMetaHumanCharacterEditorPresetsToolView::IsPropertiesEditingEnabled() const
```

AST · строки 443–446

```
445 Возвращает AssetViewsPanel.IsValid() && !AssetViewsPanel->GetSelectedItems().IsEmpty()
```

<a id="sym-492599"></a>

## SMetaHumanCharacterEditorPresetsToolView::IsInspectButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 448 · function

```
bool SMetaHumanCharacterEditorPresetsToolView::IsInspectButtonEnabled() const
```

AST · строки 448–454

```
452 Объявляет — const UMetaHumanCharacterEditorPresetsToolProperties* PrestsToolProperties = Cast<UMetaHumanCharacterEditorPresetsToolProperties>(GetToolProperties());
453 Возвращает PrestsToolProperties && PrestsToolProperties->LibraryManagement.ProjectPath.Path.IsEmpty()
```

<a id="sym-492600"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnInspectButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 456 · function

```
FReply SMetaHumanCharacterEditorPresetsToolView::OnInspectButtonClicked()
```

AST · строки 456–473

```
458 Объявляет — const UMetaHumanCharacterEditorPresetsToolProperties* PrestsToolProperties = Cast<UMetaHumanCharacterEditorPresetsToolProperties>(GetToolProperties());
459 Объявляет — UMetaHumanCharacterEditorSettings* Settings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
460 Если (Settings && PrestsToolProperties)
462   Объявляет — FProperty* PresetsDirectoriesProperty = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, PresetsDirectories));
463   Вызывает Settings->PreEditChange(PresetsDirectoriesProperty)
465   Объявляет — const FDirectoryPath& NewPath = PrestsToolProperties->LibraryManagement.ProjectPath;
466   Вызывает Settings->PresetsDirectories.Add(NewPath)
468   Объявляет — FPropertyChangedEvent PropertyChangedEvent(PresetsDirectoriesProperty, EPropertyChangeType::ValueSet);
469   Вызывает Settings->PostEditChangeProperty(PropertyChangedEvent)
472 Возвращает FReply::Handled()
```

<a id="sym-492601"></a>

## SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 475 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow()
```

AST · строки 475–505

```
477 Если (PresetsPropertiesWindow.IsValid())
479   Вызывает PresetsPropertiesWindow->BringToFront()
480   Завершает вызов без значения
483 Объявляет — const FText TitleText = LOCTEXT("PresetsPropertiesWindow", "Presets Properties");
485 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.0f, 200.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(true) .SupportsMaximize(true) [ MakePresetPropertiesWindow() ];
497 Вызывает Window->SetOnWindowClosed(FOnWindowClosed::CreateLambda( [this](const TSharedRef<SWindow>& InWindow) { PresetsPropertiesWindow = nullptr; }))
503 Записывает в PresetsPropertiesWindow значение Window
504 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-492602"></a>

## SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow::__anon2f63868f0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 499 · function

```
SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow::__anon2f63868f0202(const TSharedRef<SWindow>& InWindow)
```

Лямбда AST · строки 499–501

```
498 Захват лямбды — [this]
500 Записывает в PresetsPropertiesWindow значение nullptr
```

<a id="sym-492603"></a>

## SMetaHumanCharacterEditorPresetsToolView::ApplyPreset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 507 · function

```
void SMetaHumanCharacterEditorPresetsToolView::ApplyPreset()
```

AST · строки 507–520

```
509 Объявляет — TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> Presets = AssetViewsPanel->GetSelectedItems();
510 Если (Presets.Num() > 0)
512   Объявляет — const TSharedPtr<FMetaHumanCharacterAssetViewItem> FirstPreset = Presets[0];
513   Если (FirstPreset.IsValid())
515     Объявляет — UMetaHumanCharacter* PresetCharacter = Cast<UMetaHumanCharacter>(FirstPreset->AssetData.GetAsset());
516     Объявляет — UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
517     Вызывает PresetsTool->ApplyPresetCharacter(PresetCharacter)
```

<a id="sym-492604"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetCharacterIndividualAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 522 · function

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorPresetsToolView::GetCharacterIndividualAssets() const
```

AST · строки 522–559

```
524 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
526 Объявляет — UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
527 Объявляет — const UMetaHumanCharacter* Character = PresetsTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(PresetsTool->GetTarget()) : nullptr;
528 Если (!Character)
530   Возвращает Items
533 Объявляет — const FMetaHumanCharacterIndividualAssets* IndividualAssets = Character->CharacterIndividualAssets.Find(PresetsLibraryAssetsSlotName);
534 Если (!IndividualAssets)
536   Возвращает Items
539 Перебор — for (TSoftObjectPtr<UMetaHumanCharacter> Item : IndividualAssets->Characters)
541   Если (!Item.IsValid())
543     Переходит к следующей итерации — continue;
546   Объявляет — const bool bIsItemValid = true;
547   Объявляет — const FAssetData AssetData = FAssetData(Item.Get());
548   Объявляет — const FMetaHumanCharacterAssetViewItem AssetItem(AssetData, NAME_None, FMetaHumanPaletteItemKey(), nullptr, bIsItemValid);
549   Вызывает Items.Add(AssetItem)
553 Вызывает Items.Sort([](const FMetaHumanCharacterAssetViewItem& ItemA, const FMetaHumanCharacterAssetViewItem& ItemB) { return ItemA.AssetData.AssetName.Compare(ItemB.AssetData.AssetName) < 0; })
558 Возвращает Items
```

<a id="sym-492605"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetCharacterIndividualAssets::__anon2f63868f0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 554 · function

```
SMetaHumanCharacterEditorPresetsToolView::GetCharacterIndividualAssets::__anon2f63868f0302(const FMetaHumanCharacterAssetViewItem& ItemA, const FMetaHumanCharacterAssetViewItem& ItemB)
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — []
555 Возвращает ItemA.AssetData.AssetName.Compare(ItemB.AssetData.AssetName) < 0
```

<a id="sym-492606"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 561 · function

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections() const
```

AST · строки 561–614

```
563 Объявляет — TArray<FMetaHumanCharacterAssetsSection> Sections;
565 Объявляет — auto MakeSection = [](const FDirectoryPath& PathToMonitor) { const TArray<TSubclassOf<UObject>> ClassesToFiler = { UMetaHumanCharacter::StaticClass() }; FMetaHumanCharacterAssetsSection Section; Section.ClassesToFilter = ClassesToFiler; Section.ContentDirectoryToMonitor = PathToMonitor; Section.SlotName = NAME_None; return Section; };
578 Если (FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled())
580   Объявляет — const UMetaHumanCharacterEditorWardrobeSettings* Settings = GetDefault<UMetaHumanCharacterEditorWardrobeSettings>();
581   Перебор — for (const FDirectoryPath& Path : Settings->PresetDirectories)
583     Вызывает Sections.AddUnique(MakeSection(Path))
588 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
589 Перебор — for (const FDirectoryPath& Path : Settings->PresetsDirectories)
591   Вызывает Sections.AddUnique(MakeSection(Path))
595 Возвращает Sections.FilterByPredicate([](const FMetaHumanCharacterAssetsSection& Section) { FString LongPackageName; // Check if we provided the long package name if (!FPackageName::TryConvertLongPackageNameToFilename( Section.ContentDirectoryToMonitor.Path, LongPackageName)) { return false; } if (Section.ClassesToFilter.IsEmpty()) { return false; } return true; })
```

<a id="sym-492607"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections::__anon2f63868f0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 566 · function

```
SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections::__anon2f63868f0402(const FDirectoryPath& PathToMonitor)
```

Лямбда AST · строки 566–575

```
565 Захват лямбды — []
567 Объявляет — const TArray<TSubclassOf<UObject>> ClassesToFiler = { UMetaHumanCharacter::StaticClass() };
569 Объявляет — FMetaHumanCharacterAssetsSection Section;
570 Записывает в Section.ClassesToFilter значение ClassesToFiler
571 Записывает в Section.ContentDirectoryToMonitor значение PathToMonitor
572 Записывает в Section.SlotName значение NAME_None
574 Возвращает Section
```

<a id="sym-492608"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections::__anon2f63868f0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 596 · function

```
SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections::__anon2f63868f0502(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 596–613

```
595 Захват лямбды — []
597 Объявляет — FString LongPackageName;
600 Если (!FPackageName::TryConvertLongPackageNameToFilename( Section.ContentDirectoryToMonitor.Path, LongPackageName))
604   Возвращает false
607 Если (Section.ClassesToFilter.IsEmpty())
609   Возвращает false
612 Возвращает true
```

<a id="sym-492609"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 616 · function

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems(const FMetaHumanCharacterAssetsSection & InSection,const FMetaHumanObserverChanges & InChanges)
```

AST · строки 616–645

```
618 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
620 Если (InSection.ContentDirectoryToMonitor.Path == TEXT("Individual Assets"))
622   Вызывает Items.Append(GetCharacterIndividualAssets())
623   Возвращает Items
626 Объявляет — TArray<FAssetData> FoundAssets;
627 Вызывает FMetaHumanCharacterAssetObserver::Get().GetAssets( FName(InSection.ContentDirectoryToMonitor.Path), TSet(InSection.ClassesToFilter), FoundAssets)
633 Вызывает FoundAssets.Sort([](const FAssetData& AssetA, const FAssetData& AssetB) { return AssetA.AssetName.Compare(AssetB.AssetName) < 0; })
638 Перебор — for (const FAssetData& Asset : FoundAssets)
640   Объявляет — const bool bIsItemValid = true;
641   Вызывает Items.Add(FMetaHumanCharacterAssetViewItem(Asset, InSection.SlotName, FMetaHumanPaletteItemKey(), nullptr, bIsItemValid))
644 Возвращает Items
```

<a id="sym-492610"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems::__anon2f63868f0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 634 · function

```
SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems::__anon2f63868f0602(const FAssetData& AssetA, const FAssetData& AssetB)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — []
635 Возвращает AssetA.AssetName.Compare(AssetB.AssetName) < 0
```

<a id="sym-492611"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 647 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders(const TArray<FContentBrowserItem> Items,const FMetaHumanCharacterAssetsSection & InSection) const
```

AST · строки 647–681

```
649 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
650 Если (!MetaHumanEditorSettings || Items.IsEmpty())
652   Завершает вызов без значения
655 Перебор — for (const FContentBrowserItem& Item : Items)
657   Если (!Item.IsFolder())
659     Переходит к следующей итерации — continue;
662   Объявляет — const FString Path = Item.GetInternalPath().ToString();
663   Объявляет — const bool bAlreadyContinsPath = MetaHumanEditorSettings->PresetsDirectories.ContainsByPredicate( [Path, InSection](const FDirectoryPath& DirectoryPath) { return DirectoryPath.Path == Path; });
670   Если (!bAlreadyContinsPath)
672     Объявляет — FProperty* Property = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, PresetsDirectories));
673     Вызывает MetaHumanEditorSettings->PreEditChange(Property)
675     Вызывает MetaHumanEditorSettings->PresetsDirectories.Add(FDirectoryPath(Path))
677     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
678     Вызывает MetaHumanEditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-492612"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders::__anon2f63868f0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 666 · function

```
SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders::__anon2f63868f0702(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — [Path, InSection]
667 Возвращает DirectoryPath.Path == Path
```

<a id="sym-492613"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolItemActivated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 683 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolItemActivated(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 683–689

```
685 Если (Item.IsValid())
687   Вызывает ApplyPreset()
```

<a id="sym-492614"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolVirtualItemDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 691 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolVirtualItemDeleted(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 691–714

```
693 Объявляет — UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
694 Объявляет — UMetaHumanCharacter* Character = PresetsTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(PresetsTool->GetTarget()) : nullptr;
695 Если (!AssetViewsPanel.IsValid() || !Character || !Item.IsValid())
697   Завершает вызов без значения
700 Объявляет — UMetaHumanCharacter* CharacterItem = Cast<UMetaHumanCharacter>(Item->AssetData.GetAsset());
701 Объявляет — FMetaHumanCharacterIndividualAssets* IndividualAssets = Character->CharacterIndividualAssets.Find(PresetsLibraryAssetsSlotName);
702 Если (!CharacterItem || !IndividualAssets)
704   Завершает вызов без значения
707 Если (IndividualAssets->Characters.Contains(CharacterItem))
709   Вызывает Character->Modify()
710   Вызывает IndividualAssets->Characters.Remove(TNotNull<UMetaHumanCharacter*>(CharacterItem))
712   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492615"></a>

## SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsToolVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 716 · function

```
bool SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsToolVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 716–733

```
718 Объявляет — UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
719 Объявляет — UMetaHumanCharacter* Character = PresetsTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(PresetsTool->GetTarget()) : nullptr;
720 Если (!Character || !Item.IsValid() || !Item->AssetData.IsAssetLoaded())
722   Возвращает false
725 Объявляет — UMetaHumanCharacter* CharacterItem = Cast<UMetaHumanCharacter>(Item->AssetData.GetAsset());
726 Объявляет — FMetaHumanCharacterIndividualAssets* IndividualAssets = Character->CharacterIndividualAssets.Find(PresetsLibraryAssetsSlotName);
727 Если (!CharacterItem || !IndividualAssets)
729   Возвращает false
732 Возвращает IndividualAssets->Characters.Contains(CharacterItem)
```

<a id="sym-492616"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 735 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted(const FMetaHumanCharacterAssetsSection & InSection)
```

AST · строки 735–754

```
737 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
738 Если (!MetaHumanEditorSettings)
740   Завершает вызов без значения
743 Объявляет — FProperty* Property = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, PresetsDirectories));
744 Вызывает MetaHumanEditorSettings->PreEditChange(Property)
746 Вызывает MetaHumanEditorSettings->PresetsDirectories.SetNum(Algo::RemoveIf(MetaHumanEditorSettings->PresetsDirectories, [InSection](const FDirectoryPath& DirectoryPath) { return DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path; }))
752 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
753 Вызывает MetaHumanEditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-492617"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted::__anon2f63868f0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 748 · function

```
SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted::__anon2f63868f0802(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 748–750

```
747 Захват лямбды — [InSection]
749 Возвращает DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path
```

<a id="sym-492618"></a>

## SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 756 · function

```
bool SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & InSection) const
```

AST · строки 756–769

```
758 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
759 Если (!MetaHumanEditorSettings)
761   Возвращает false
764 Возвращает Algo::FindByPredicate(MetaHumanEditorSettings->PresetsDirectories, [InSection](const FDirectoryPath& DirectoryPath) { return DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path; }) != nullptr
```

<a id="sym-492619"></a>

## SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder::__anon2f63868f0902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 766 · function

```
SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder::__anon2f63868f0902(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — [InSection]
767 Возвращает DirectoryPath.Path == InSection.ContentDirectoryToMonitor.Path
```

<a id="sym-492620"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnHandlePresetsVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 771 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnHandlePresetsVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 771–792

```
773 Объявляет — UMetaHumanCharacterEditorPresetsTool* PresetsTool = Cast<UMetaHumanCharacterEditorPresetsTool>(Tool);
774 Объявляет — UMetaHumanCharacter* Character = PresetsTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(PresetsTool->GetTarget()) : nullptr;
775 Если (!Character || !Item.IsValid() || Item->AssetData.AssetClassPath.ToString() != UMetaHumanCharacter::StaticClass()->GetPathName())
777   Завершает вызов без значения
780 Объявляет — UMetaHumanCharacter* CharacterItem = Cast<UMetaHumanCharacter>(Item->AssetData.GetAsset());
781 Если (!CharacterItem)
783   Завершает вызов без значения
786 Объявляет — FMetaHumanCharacterIndividualAssets& IndividualAssets = Character->CharacterIndividualAssets.FindOrAdd(PresetsLibraryAssetsSlotName);
787 Если (!IndividualAssets.Characters.Contains(CharacterItem))
789   Вызывает Character->Modify()
790   Вызывает IndividualAssets.Characters.Add(TNotNull<UMetaHumanCharacter*>(CharacterItem))
```

<a id="sym-492621"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnOverrideItemThumbnailBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 794 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnOverrideItemThumbnailBrush(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 794–811

```
796 Если (!Item.IsValid())
798   Завершает вызов без значения
801 Объявляет — EMetaHumanCharacterThumbnailCameraPosition ThumbnailType = EMetaHumanCharacterThumbnailCameraPosition::Character_Face;
802 Если (Item->ThumbnailType == EMetaHumanCharacterThumbnailCameraPosition::Body)
804   Записывает в ThumbnailType значение EMetaHumanCharacterThumbnailCameraPosition::Character_Body
807 Если (UTexture2D* Texture = SMetaHumanCharacterEditorAssetViewsPanel::LoadThumbnailAsTextureFromAssetData(Item->AssetData, ThumbnailType))
809   Записывает в Item->ThumbnailImageOverride значение FDeferredCleanupSlateBrush::CreateBrush(Texture)
```

<a id="sym-492622"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsDirectoriesChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.cpp, строка 813 · function

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsDirectoriesChanged()
```

AST · строки 813–819

```
815 Если (AssetViewsPanel.IsValid())
817   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492623"></a>

## SMetaHumanCharacterEditorPresetsToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 29 · function

```
SMetaHumanCharacterEditorPresetsToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorPresetsToolView)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-492624"></a>

## SMetaHumanCharacterEditorPresetsToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 32 · prototype

```
SMetaHumanCharacterEditorPresetsToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492625"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 38 · prototype

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsPanelStatus() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492582)

Комментарий исходника

```
Gets the status parameters of the asset views panel.
```

<a id="sym-492626"></a>

## SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 41 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

[Разбор связанной реализации](symbols-0493.md#sym-492583)

Комментарий исходника

```
Sets the status of the asset views panel according to the given parameters.
```

<a id="sym-492627"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 44 · prototype

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsStatusArray() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492584)

Комментарий исходника

```
Gets an array with the status parameters of all the asset views in the panel.
```

<a id="sym-492628"></a>

## SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 47 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::SetAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

[Разбор связанной реализации](symbols-0493.md#sym-492585)

Комментарий исходника

```
Sets the status of the asset views in the panel according to the given array.
```

<a id="sym-492629"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 50 · prototype

```
const FName & SMetaHumanCharacterEditorPresetsToolView::GetToolViewNameID() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492586)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492630"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 55 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorPresetsToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492587)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492631"></a>

## SMetaHumanCharacterEditorPresetsToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 56 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492588)

<a id="sym-492632"></a>

## SMetaHumanCharacterEditorPresetsToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 60 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492589)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492633"></a>

## SMetaHumanCharacterEditorPresetsToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 61 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492590)

<a id="sym-492634"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewPresetsViewSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 66 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewPresetsViewSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492591)

Комментарий исходника

```
Creates the section widget for showing the Presets View.
```

<a id="sym-492635"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewManagementSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 69 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewManagementSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492592)

Комментарий исходника

```
Creates the section widget for showing the Management properties.
```

<a id="sym-492636"></a>

## SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewLibrarySection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 72 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::CreatePresetsToolViewLibrarySection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492594)

Комментарий исходника

```
Creates the section widget for showing the Library properties.
```

<a id="sym-492637"></a>

## SMetaHumanCharacterEditorPresetsToolView::MakePresetPropertiesWindow

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 75 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorPresetsToolView::MakePresetPropertiesWindow()
```

[Разбор связанной реализации](symbols-0493.md#sym-492595)

Комментарий исходника

```
Creates the Preset Properties window content.
```

<a id="sym-492638"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnAcceptPresetPropertiesClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 78 · prototype

```
FReply SMetaHumanCharacterEditorPresetsToolView::OnAcceptPresetPropertiesClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492596)

Комментарий исходника

```
Called when the Accept button in the Preset Properties window is clicked.
```

<a id="sym-492639"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnCancelPresetPropertiesClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 81 · prototype

```
FReply SMetaHumanCharacterEditorPresetsToolView::OnCancelPresetPropertiesClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492597)

Комментарий исходника

```
Called when the Cancel button in the Preset Properties window is clicked.
```

<a id="sym-492640"></a>

## SMetaHumanCharacterEditorPresetsToolView::IsPropertiesEditingEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 84 · prototype

```
bool SMetaHumanCharacterEditorPresetsToolView::IsPropertiesEditingEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492598)

Комментарий исходника

```
True if properties editing is enabled.
```

<a id="sym-492641"></a>

## SMetaHumanCharacterEditorPresetsToolView::IsInspectButtonEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 87 · prototype

```
bool SMetaHumanCharacterEditorPresetsToolView::IsInspectButtonEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492599)

Комментарий исходника

```
True when the Inspect button is enabled.
```

<a id="sym-492642"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnInspectButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 90 · prototype

```
FReply SMetaHumanCharacterEditorPresetsToolView::OnInspectButtonClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492600)

Комментарий исходника

```
Called when the Inspect button is clicked.
```

<a id="sym-492643"></a>

## SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 93 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OpenPresetPropertiesWindow()
```

[Разбор связанной реализации](symbols-0493.md#sym-492601)

Комментарий исходника

```
Opens the preset properties window.
```

<a id="sym-492644"></a>

## SMetaHumanCharacterEditorPresetsToolView::ApplyPreset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 96 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::ApplyPreset()
```

[Разбор связанной реализации](symbols-0493.md#sym-492603)

Комментарий исходника

```
Applies the preset properties values.
```

<a id="sym-492645"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetCharacterIndividualAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 99 · prototype

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorPresetsToolView::GetCharacterIndividualAssets() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492604)

Комментарий исходника

```
Gets and array of items containing the stored Character individual assets.
```

<a id="sym-492646"></a>

## SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 102 · prototype

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorPresetsToolView::GetAssetViewsSections() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492606)

Комментарий исходника

```
Gets the sections array for the wardrobe asset views panel.
```

<a id="sym-492647"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 105 · prototype

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorPresetsToolView::OnPopulateAssetViewsItems(const FMetaHumanCharacterAssetsSection & InSection,const FMetaHumanObserverChanges & InChanges)
```

[Разбор связанной реализации](symbols-0493.md#sym-492609)

Комментарий исходника

```
Called when to populate asset views with items.
```

<a id="sym-492648"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 108 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnProcessDroppedFolders(const TArray<FContentBrowserItem> Items,const FMetaHumanCharacterAssetsSection & InSection) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492611)

Комментарий исходника

```
Called to process an array of dropped folders in the asset views panel.
```

<a id="sym-492649"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolItemActivated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 111 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolItemActivated(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492613)

Комментарий исходника

```
Called when the given item has been activated.
```

<a id="sym-492650"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolVirtualItemDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 114 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsToolVirtualItemDeleted(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492614)

Комментарий исходника

```
Called when the given item has been deleted.
```

<a id="sym-492651"></a>

## SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsToolVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 117 · prototype

```
bool SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsToolVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492615)

Комментарий исходника

```
True if the given item can be deleted.
```

<a id="sym-492652"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 120 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsPathsFolderDeleted(const FMetaHumanCharacterAssetsSection & InSection)
```

[Разбор связанной реализации](symbols-0493.md#sym-492616)

Комментарий исходника

```
Called when the folder has been deleted.
```

<a id="sym-492653"></a>

## SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 123 · prototype

```
bool SMetaHumanCharacterEditorPresetsToolView::CanDeletePresetsPathsFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & InSection) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492618)

Комментарий исходника

```
True if the given folder can be deleted.
```

<a id="sym-492654"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnHandlePresetsVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 126 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnHandlePresetsVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492620)

Комментарий исходника

```
Called when the given item has been moved in a virtual folder.
```

<a id="sym-492655"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnOverrideItemThumbnailBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 129 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnOverrideItemThumbnailBrush(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492621)

Комментарий исходника

```
Called to override the item thumbnail brush.
```

<a id="sym-492656"></a>

## SMetaHumanCharacterEditorPresetsToolView::OnPresetsDirectoriesChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorPresetsToolView.h, строка 132 · prototype

```
void SMetaHumanCharacterEditorPresetsToolView::OnPresetsDirectoriesChanged()
```

[Разбор связанной реализации](symbols-0493.md#sym-492622)

Комментарий исходника

```
Called when the Project Settings selected directory paths have been changed.
```

<a id="sym-492657"></a>

## UE::MetaHuman::Private::SaveDefaultConfig

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 44 · function

```
void UE::MetaHuman::Private::SaveDefaultConfig(TNotNull<UMetaHumanCharacterEditorSettings * > InSettings)
```

AST · строки 44–85

```
46 Вызывает check(InSettings->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
48 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(InSettings->GetDefaultConfigFilename());
52 Объявляет — const bool bFileExists = FPaths::FileExists(FullPath);
53 Объявляет — const bool bFileIsReadOnly = bFileExists && IFileManager::Get().IsReadOnly(*FullPath);
54 Объявляет — const bool bSourceControlEnabled = ISourceControlModule::Get().IsEnabled();
56 Если (bFileIsReadOnly && bSourceControlEnabled)
58   Объявляет — const bool bSilentCheckout = false;
59   Объявляет — const bool bCheckedOut = USourceControlHelpers::CheckOutOrAddFile(FullPath, bSilentCheckout);
60   Если (!bCheckedOut)
62     Вызывает UE_LOGF(LogMetaHumanCharacterEditor, Warning, "Could not check out '%ls' from source control; falling back to a local read-only override for this save.", *FullPath)
72 Объявляет — const bool bSetReadOnly = false;
73 Объявляет — TGuardValueAccessors<bool> ReadOnlyGuard( [&FullPath]() { return IFileManager::Get().IsReadOnly(*FullPath); }, [&FullPath](const bool bNewReadOnly) { FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, bNewReadOnly); }, bSetReadOnly);
84 Вызывает InSettings->TryUpdateDefaultConfigFile()
```

<a id="sym-492658"></a>

## UE::MetaHuman::Private::SaveDefaultConfig::__anona8ab6cb20102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 75 · function

```
UE::MetaHuman::Private::SaveDefaultConfig::__anona8ab6cb20102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&FullPath]
76 Возвращает IFileManager::Get().IsReadOnly(*FullPath)
```

<a id="sym-492659"></a>

## UE::MetaHuman::Private::SaveDefaultConfig::__anona8ab6cb20202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 79 · function

```
UE::MetaHuman::Private::SaveDefaultConfig::__anona8ab6cb20202(const bool bNewReadOnly)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&FullPath]
80 Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, bNewReadOnly)
```

<a id="sym-492660"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 88 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::Construct(const FArguments & InArgs,const int32 InActiveProfileIndex)
```

AST · строки 88–189

```
90 Записывает в OnRenderingQualityProfileUpdate значение InArgs._OnRenderingQualityProfileUpdate
92 Вызывает CreateSettingsView()
93 Вызывает RebuildProfileNames()
94 Вызывает SwitchToProfile(InActiveProfileIndex, /* bBroadcastSwitch */ false)
96 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f, 1.0f, 2.0f, 1.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) [ SAssignNew(ProfileComboBox, SMetaHumanCharacterEditorTextComboBox, ProfileNames, ProfileNames.IsValidIndex(Proxy->ActiveProfileIndex) ? ProfileNames[Proxy->ActiveProfileIndex] : nullptr) .ToolTipText(LOCTEXT("RenderingQualityProfileComboBoxToolTip", "Allows for switching between scene environment and lighting profiles.")) .OnSelectionChanged(this, &SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile) .IsEnabled_Lambda([this]() -> bool { return !ProfileNames.IsEmpty(); }) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("AddProfileButton", "Add Profile")) .ToolTipText(LOCTEXT("RenderingQualityProfileAddProfile", "Adds a new profile.")) .OnClicked(this, &SMetaHumanCharacterEditorRenderingQualityView::OnAddProfileClicked) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CloneProfileButton", "Clone Profile")) .ToolTipText(LOCTEXT("RenderingQualityProfileCloneProfile", "Clones this profile into a new profile.")) .OnClicked(this, &SMetaHumanCharacterEditorRenderingQualityView::OnCloneProfileClicked) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .Text_Lambda([this]() { if (Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault) { return LOCTEXT("ResetProfileButton", "Reset Profile"); } return LOCTEXT("RemoveProfileButton", "Remove Profile"); }) .ToolTipText_Lambda([this]() { if (Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault) { return LOCTEXT("RenderingQualityProfileResetProfile", "Resets the currently selected profile."); } return LOCTEXT("RenderingQualityProfileRemoveProfile", "Removes the currently selected profile."); }) .IsEnabled_Lambda([this]()->bool { // There should more than one profile to delete a profile return ProfileNames.Num() > 1 || Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault; }) .OnClicked(this, &SMetaHumanCharacterEditorRenderingQualityView::OnRemoveOrResetProfileClicked) ] ] + SVerticalBox::Slot() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SettingsView->AsShared() ] ] ]
173 Если (!Proxy->OnProfileNameUpdated.IsBoundToObject(this))
175   Вызывает Proxy->OnProfileNameUpdated.AddSPLambda(this, [this]() { RebuildProfileNames(); ProfileComboBox->SetOptions(ProfileNames); SetSelectedItem(Proxy->ActiveProfileIndex); })
182 Если (!Proxy->OnProfileUpdated.IsBoundToObject(this))
184   Вызывает Proxy->OnProfileUpdated.AddSPLambda(this, [this]() { OnRenderingQualityProfileUpdate.ExecuteIfBound(Proxy->ActiveProfileIndex); })
```

<a id="sym-492661"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 111 · function

```
bool SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20302()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Возвращает !ProfileNames.IsEmpty()
```

<a id="sym-492662"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 139 · function

```
SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20402()
```

Лямбда AST · строки 139–145

```
138 Захват лямбды — [this]
140 Если (Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault)
142   Возвращает LOCTEXT("ResetProfileButton", "Reset Profile")
144 Возвращает LOCTEXT("RemoveProfileButton", "Remove Profile")
```

<a id="sym-492663"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 147 · function

```
SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20502()
```

Лямбда AST · строки 147–153

```
146 Захват лямбды — [this]
148 Если (Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault)
150   Возвращает LOCTEXT("RenderingQualityProfileResetProfile", "Resets the currently selected profile.")
152 Возвращает LOCTEXT("RenderingQualityProfileRemoveProfile", "Removes the currently selected profile.")
```

<a id="sym-492664"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 155 · function

```
bool SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20602()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [this]
157 Возвращает ProfileNames.Num() > 1 || Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault
```

<a id="sym-492665"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 176 · function

```
SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20702()
```

Лямбда AST · строки 176–180

```
175 Захват лямбды — [this]
177 Вызывает RebuildProfileNames()
178 Вызывает ProfileComboBox->SetOptions(ProfileNames)
179 Вызывает SetSelectedItem(Proxy->ActiveProfileIndex)
```

<a id="sym-492666"></a>

## SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 185 · function

```
SMetaHumanCharacterEditorRenderingQualityView::Construct::__anona8ab6cb20802()
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this]
186 Вызывает OnRenderingQualityProfileUpdate.ExecuteIfBound(Proxy->ActiveProfileIndex)
```

<a id="sym-492667"></a>

## SMetaHumanCharacterEditorRenderingQualityView::AddReferencedObjects

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 191 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Collector.AddReferencedObject(Proxy)
```

<a id="sym-492668"></a>

## SMetaHumanCharacterEditorRenderingQualityView::GetReferencerName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 196 · function

```
FString SMetaHumanCharacterEditorRenderingQualityView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "MetaHumanCharacterEditorRenderingQualityView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает TEXT("MetaHumanCharacterEditorRenderingQualityView")
```

<a id="sym-492669"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SetSelectedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 201 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::SetSelectedItem(const int32 InIndex) const
```

Передаёт управление ProfileComboBox->SetSelectedItem с аргументами InIndex. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает ProfileComboBox->SetSelectedItem(InIndex)
```

<a id="sym-492670"></a>

## SMetaHumanCharacterEditorRenderingQualityView::CreateSettingsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 206 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::CreateSettingsView()
```

AST · строки 206–223

```
208 Записывает в Proxy значение NewObject<UMetaHumanCharacterRenderingQualityProfileProxy>()
211 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
213 Объявляет — FDetailsViewArgs DetailsViewArgs;
214 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
215 Записывает в DetailsViewArgs.bHideSelectionTip значение true
216 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
217 Записывает в DetailsViewArgs.bShowOptions значение false
218 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
220 Записывает в SettingsView значение EditModule.CreateDetailView(DetailsViewArgs)
222 Вызывает SettingsView->SetObject(Proxy)
```

<a id="sym-492671"></a>

## SMetaHumanCharacterEditorRenderingQualityView::RebuildProfileNames

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 225 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::RebuildProfileNames()
```

AST · строки 225–234

```
227 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
228 Вызывает check(Settings)
229 Вызывает ProfileNames.Empty()
230 Перебор — for (const FMetaHumanCharacterRenderingQualityProfile& RenderingQualityProfile: Settings->GetAllRenderingQualityProfiles())
232   Вызывает ProfileNames.Add(MakeShared<FString>(RenderingQualityProfile.ProfileName))
```

<a id="sym-492672"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 236 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile(const int32 InIndex) const
```

Передаёт управление SwitchToProfile с аргументами InIndex, /* bBroadcastSwitch */ true. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает SwitchToProfile(InIndex, /* bBroadcastSwitch */ true)
```

<a id="sym-492673"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 241 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile(const int32 InIndex,const bool bBroadcastSwitch) const
```

AST · строки 241–255

```
243 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
244 Вызывает check(Settings)
245 Если (Settings->IsValidRenderingQualityProfileIndex(InIndex))
247   Записывает в Proxy->ActiveProfileIndex значение InIndex
248   Вызывает Proxy->SetActiveProfile(Settings->GetRenderingQualityProfile(InIndex))
249   Вызывает SettingsView->ForceRefresh()
250   Если (bBroadcastSwitch)
252     Вызывает OnRenderingQualityProfileUpdate.ExecuteIfBound(Proxy->ActiveProfileIndex)
```

<a id="sym-492674"></a>

## SMetaHumanCharacterEditorRenderingQualityView::OnAddProfileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 257 · function

```
FReply SMetaHumanCharacterEditorRenderingQualityView::OnAddProfileClicked()
```

AST · строки 257–263

```
259 Объявляет — FMetaHumanCharacterRenderingQualityProfile RenderingQualityProfile (TEXT("NewProfile"));
260 Вызывает CreateAndSelectNewProfile(RenderingQualityProfile)
262 Возвращает FReply::Handled()
```

<a id="sym-492675"></a>

## SMetaHumanCharacterEditorRenderingQualityView::OnCloneProfileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 265 · function

```
FReply SMetaHumanCharacterEditorRenderingQualityView::OnCloneProfileClicked()
```

AST · строки 265–277

```
267 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
268 Вызывает check(Settings)
269 Если (Settings->IsValidRenderingQualityProfileIndex(Proxy->ActiveProfileIndex))
271   Объявляет — FMetaHumanCharacterRenderingQualityProfile RenderingQualityProfile = Settings->GetRenderingQualityProfile(Proxy->ActiveProfileIndex);
272   Обновляет RenderingQualityProfile.ProfileName операцией += с TEXT("_Clone")
273   Записывает в RenderingQualityProfile.bMetaHumanCharacterDefault значение false
274   Вызывает CreateAndSelectNewProfile(RenderingQualityProfile)
276 Возвращает FReply::Handled()
```

<a id="sym-492676"></a>

## SMetaHumanCharacterEditorRenderingQualityView::OnRemoveOrResetProfileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 279 · function

```
FReply SMetaHumanCharacterEditorRenderingQualityView::OnRemoveOrResetProfileClicked()
```

AST · строки 279–319

```
281 Объявляет — UMetaHumanCharacterEditorSettings* Settings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
282 Вызывает check(Settings)
284 Если (Proxy->RenderingQualityProfile.bMetaHumanCharacterDefault)
286   Если (Proxy->RenderingQualityProfile.ProfileName == FMetaHumanCharacterRenderingQualityProfile::Epic.ProfileName)
288     Вызывает Settings->SetRenderingQualityProfile(Proxy->ActiveProfileIndex, FMetaHumanCharacterRenderingQualityProfile::Epic)
290   Иначе
290     Если (Proxy->RenderingQualityProfile.ProfileName == FMetaHumanCharacterRenderingQualityProfile::High.ProfileName)
292       Вызывает Settings->SetRenderingQualityProfile(Proxy->ActiveProfileIndex, FMetaHumanCharacterRenderingQualityProfile::High)
294     Иначе
294       Если (Proxy->RenderingQualityProfile.ProfileName == FMetaHumanCharacterRenderingQualityProfile::Medium.ProfileName)
296         Вызывает Settings->SetRenderingQualityProfile(Proxy->ActiveProfileIndex, FMetaHumanCharacterRenderingQualityProfile::Medium)
299   Вызывает UE::MetaHuman::Private::SaveDefaultConfig(Settings)
300   Вызывает SwitchToProfile(Proxy->ActiveProfileIndex)
302 Иначе
304   Объявляет — const int32 UserProfileIndex = Settings->GetUserRenderingQualityProfileIndex(Proxy->ActiveProfileIndex);
305   Вызывает Settings->RemoveUserRenderingQualityProfile(UserProfileIndex)
307   Вызывает UE::MetaHuman::Private::SaveDefaultConfig(Settings)
309   Вызывает RebuildProfileNames()
310   Вызывает ProfileComboBox->SetOptions(ProfileNames)
312   Если (!ProfileNames.IsEmpty())
314     Вызывает SetSelectedItem(0)
318 Возвращает FReply::Handled()
```

<a id="sym-492677"></a>

## SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 321 · function

```
void SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile(FMetaHumanCharacterRenderingQualityProfile & InRenderingQuality)
```

AST · строки 321–346

```
323 Объявляет — UMetaHumanCharacterEditorSettings* Settings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
324 Вызывает check(Settings)
326 Объявляет — const TArray<FMetaHumanCharacterRenderingQualityProfile> AllProfiles = Settings->GetAllRenderingQualityProfiles();
327 Объявляет — const FString UniqueProfileName = UMetaHumanCharacterEditorSettings::MakeUniqueKey( InRenderingQuality.ProfileName, [&AllProfiles](const FString& Key) { return AllProfiles.ContainsByPredicate([&Key](const FMetaHumanCharacterRenderingQualityProfile& RenderingQualityProfile) { return RenderingQualityProfile.ProfileName == Key; }); } );
338 Записывает в InRenderingQuality.ProfileName значение UniqueProfileName
339 Вызывает Settings->AddUserRenderingQualityProfile(InRenderingQuality)
340 Вызывает UE::MetaHuman::Private::SaveDefaultConfig(Settings)
342 Вызывает RebuildProfileNames()
343 Вызывает ProfileComboBox->SetOptions(ProfileNames)
345 Вызывает SetSelectedItem(Settings->GetAllRenderingQualityProfilesNum() - 1)
```

<a id="sym-492678"></a>

## SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile::__anona8ab6cb20902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 330 · function

```
SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile::__anona8ab6cb20902(const FString& Key)
```

Лямбда AST · строки 330–335

```
329 Захват лямбды — [&AllProfiles]
331 Возвращает AllProfiles.ContainsByPredicate([&Key](const FMetaHumanCharacterRenderingQualityProfile& RenderingQualityProfile) { return RenderingQualityProfile.ProfileName == Key; })
```

<a id="sym-492679"></a>

## SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile::__anona8ab6cb20902::__anona8ab6cb20a02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.cpp, строка 332 · function

```
SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile::__anona8ab6cb20902::__anona8ab6cb20a02(const FMetaHumanCharacterRenderingQualityProfile& RenderingQualityProfile)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [&Key]
333 Возвращает RenderingQualityProfile.ProfileName == Key
```

<a id="sym-492680"></a>

## SMetaHumanCharacterEditorRenderingQualityView::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 17 · function

```
SMetaHumanCharacterEditorRenderingQualityView::DECLARE_DELEGATE_OneParam(FOnRenderingQualityProfileUpdate,int32)
```

Границы Ctags · строки 17–19

```
19 Пустое тело функции.
```

<a id="sym-492681"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SLATE_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 22 · prototype

```
SMetaHumanCharacterEditorRenderingQualityView::SLATE_EVENT(FOnRenderingQualityProfileUpdate,OnRenderingQualityProfileUpdate)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when render quality profile is updated.
```

<a id="sym-492682"></a>

## SMetaHumanCharacterEditorRenderingQualityView::AddReferencedObjects

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 29 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0493.md#sym-492667)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-492683"></a>

## SMetaHumanCharacterEditorRenderingQualityView::GetReferencerName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 30 · prototype

```
FString SMetaHumanCharacterEditorRenderingQualityView::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492668)

<a id="sym-492684"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SetSelectedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 33 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::SetSelectedItem(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492669)

<a id="sym-492685"></a>

## SMetaHumanCharacterEditorRenderingQualityView::CreateSettingsView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 36 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::CreateSettingsView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492670)

<a id="sym-492686"></a>

## SMetaHumanCharacterEditorRenderingQualityView::RebuildProfileNames

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 37 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::RebuildProfileNames()
```

[Разбор связанной реализации](symbols-0493.md#sym-492671)

<a id="sym-492687"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 38 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492672)

<a id="sym-492688"></a>

## SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 39 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::SwitchToProfile(const int32 InIndex,const bool bBroadcastSwitch) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492673)

<a id="sym-492689"></a>

## SMetaHumanCharacterEditorRenderingQualityView::OnAddProfileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 41 · prototype

```
FReply SMetaHumanCharacterEditorRenderingQualityView::OnAddProfileClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492674)

<a id="sym-492690"></a>

## SMetaHumanCharacterEditorRenderingQualityView::OnCloneProfileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 42 · prototype

```
FReply SMetaHumanCharacterEditorRenderingQualityView::OnCloneProfileClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492675)

<a id="sym-492691"></a>

## SMetaHumanCharacterEditorRenderingQualityView::OnRemoveOrResetProfileClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 43 · prototype

```
FReply SMetaHumanCharacterEditorRenderingQualityView::OnRemoveOrResetProfileClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492676)

<a id="sym-492692"></a>

## SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorRenderingQualityView.h, строка 44 · prototype

```
void SMetaHumanCharacterEditorRenderingQualityView::CreateAndSelectNewProfile(FMetaHumanCharacterRenderingQualityProfile & InRenderingQuality)
```

[Разбор связанной реализации](symbols-0493.md#sym-492677)

<a id="sym-492693"></a>

## UE::MetaHuman::Private::GetLocalizedSkinAttributeName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 33 · function

```
FText UE::MetaHuman::Private::GetLocalizedSkinAttributeName(const FString & AttributeName)
```

AST · строки 33–46

```
35 Объявляет — static const TMap<FString, FText> LocalizedNames = { { TEXT("Face Wrinkles"), LOCTEXT("SkinAttr_FaceWrinkles", "Face Wrinkles") }, { TEXT("Face Stubble"), LOCTEXT("SkinAttr_FaceStubble", "Face Stubble") }, { TEXT("Face Marks"), LOCTEXT("SkinAttr_FaceMarks", "Face Marks") }, };
41 Если (const FText* Found = LocalizedNames.Find(AttributeName))
43   Возвращает *Found
45 Возвращает FText::FromString(AttributeName)
```

<a id="sym-492694"></a>

## SMetaHumanCharacterEditorSkinToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 49 · function

```
void SMetaHumanCharacterEditorSkinToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorSkinTool * InTool)
```

AST · строки 49–52

```
51 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492695"></a>

## SMetaHumanCharacterEditorSkinToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 54 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorSkinToolView::GetToolProperties() const
```

AST · строки 54–58

```
56 Объявляет — const UMetaHumanCharacterEditorSkinTool* SkinTool = Cast<UMetaHumanCharacterEditorSkinTool>(Tool);
57 Возвращает IsValid(SkinTool) ? SkinTool->GetSkinToolProperties() : nullptr
```

<a id="sym-492696"></a>

## SMetaHumanCharacterEditorSkinToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 60 · function

```
void SMetaHumanCharacterEditorSkinToolView::MakeToolView()
```

AST · строки 60–99

```
62 Если (ToolViewScrollBox.IsValid())
64   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateSkinToolViewSkinSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateSkinToolViewFrecklesSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateSkinToolViewAccentsSection() ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateTextureSourceSection() ] ]
```

<a id="sym-492697"></a>

## SMetaHumanCharacterEditorSkinToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 101 · function

```
void SMetaHumanCharacterEditorSkinToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 101–104

```
103 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492698"></a>

## SMetaHumanCharacterEditorSkinToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 106 · function

```
void SMetaHumanCharacterEditorSkinToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 106–110

```
108 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
109 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492699"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 112 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection()
```

AST · строки 112–353

```
114 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
115 Объявляет — void* SkinProperties = IsValid(SkinToolProperties) ? &SkinToolProperties->Skin : nullptr;
116 Если (!SkinProperties)
118   Возвращает SNullWidget::NullWidget
121 Объявляет — void* FaceEvaluationProperties = IsValid(SkinToolProperties) ? &SkinToolProperties->FaceEvaluationSettings : nullptr;
122 Если (!FaceEvaluationProperties)
124   Возвращает SNullWidget::NullWidget
127 Объявляет — FProperty* UProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, U));
128 Объявляет — FProperty* VProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, V));
129 Объявляет — FProperty* ShowTopUnderwearProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, bShowTopUnderwear));
130 Объявляет — FProperty* BodyTextureIndexProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, BodyTextureIndex));
131 Объявляет — FProperty* FaceTextureIndexProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, FaceTextureIndex));
132 Объявляет — FProperty* RoughnessProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, Roughness));
133 Объявляет — FProperty* HighFrequencyDeltaProperty = FMetaHumanCharacterFaceEvaluationSettings::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFaceEvaluationSettings, HighFrequencyDelta));
134 Объявляет — FProperty* SkinFilterEnabledProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, bIsSkinFilterEnabled));
135 Объявляет — FProperty* SkinFilterIndexProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, SkinFilterIndex));
137 Объявляет — TNotNull<UMetaHumanCharacterEditorSubsystem*> MetaHumanCharacterSubsystem = UMetaHumanCharacterEditorSubsystem::Get();
138 Объявляет — int32 NumTextureAttributes = MetaHumanCharacterSubsystem->GetFaceTextureAttributeMap().NumAttributes();
139 Если (AttributeValueNames.Num() != NumTextureAttributes)
141   Вызывает AttributeValueNames.Reset()
142   Цикл — for (int32 Idx = 0; Idx < NumTextureAttributes; ++Idx)
144     Вызывает AttributeValueNames.Push(TArray<TSharedPtr<FString>>())
145     Вызывает AttributeValueNames.Last().Push(MakeShared<FString>("---"))
146     Цикл — for (int32 NameIdx = 0; NameIdx < MetaHumanCharacterSubsystem->GetFaceTextureAttributeMap().GetAttributeValueNames(Idx).Num(); ++NameIdx)
148       Вызывает AttributeValueNames.Last().Push(MakeShared<FString>(MetaHumanCharacterSubsystem->GetFaceTextureAttributeMap().GetAttributeValueNames(Idx)[NameIdx]))
153 Объявляет — const void* SkinToolPropertiesDefault = SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>();
154 Объявляет — const void* SkinPropertiesDefault = &SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>()->Skin;
155 Объявляет — const void* FaceEvaluationPropertiesDefault = &SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>()->FaceEvaluationSettings;
157 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox) .IsEnabled(this, &SMetaHumanCharacterEditorSkinToolView::IsSkinEditEnabled);
161 Операция — VerticalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoHeight() [ CreatePropertyUVColorPickerWidget(UProperty, VProperty, SkinProperties, SkinPropertiesDefault, LOCTEXT("SkinTonePicker", "Skin Tone"), MetaHumanCharacterSubsystem->GetOrCreateSkinToneTexture().Get()) ]
176 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .IsEnabled_UObject(SkinToolProperties, &UMetaHumanCharacterEditorSkinToolProperties::CanEditRigRestrictedProperties) [ CreatePropertySpinBoxWidget(BodyTextureIndexProperty->GetDisplayNameText(), BodyTextureIndexProperty, SkinProperties, SkinPropertiesDefault, 4) ] ]
188 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .IsEnabled_UObject(SkinToolProperties, &UMetaHumanCharacterEditorSkinToolProperties::CanEditRigRestrictedProperties) [ CreatePropertyCheckBoxWidget(SkinFilterEnabledProperty->GetDisplayNameText(), SkinFilterEnabledProperty, SkinToolProperties, SkinToolPropertiesDefault) ] ]
198 Цикл — for (int32 Idx = 0; Idx < NumTextureAttributes; ++Idx)
200   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) // Attribute combos drive FaceTextureIndex, so disable them while rigged. .IsEnabled_UObject(SkinToolProperties, &UMetaHumanCharacterEditorSkinToolProperties::CanEditRigRestrictedProperties) .Visibility_Lambda([this]() -> EVisibility { if (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties())) { return SkinToolProperties->bIsSkinFilterEnabled ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(.3f) .Padding(14.f, 0.f) [ SNew(STextBlock) .Text(UE::MetaHuman::Private::GetLocalizedSkinAttributeName(MetaHumanCharacterSubsystem->GetFaceTextureAttributeMap().GetAttributeName(Idx))) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(.7f) .Padding(4.f, 2.f, 40.f, 2.f) [ SNew(SMetaHumanCharacterEditorTextComboBox, AttributeValueNames[Idx], AttributeValueNames[Idx][0]) .OnSelectionChanged_Lambda([this, Idx](int32 ItemIdx) { if (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties())) { SkinToolProperties->SkinFilterValues[Idx] = ItemIdx - 1; FProperty* SkinFilterProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, SkinFilterValues)); OnPostEditChangeProperty(SkinFilterProperty, /*bIsInteractive*/false); } }) ] ]
243   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) .Visibility_Lambda([this]() -> EVisibility { if (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties())) { return SkinToolProperties->bIsSkinFilterEnabled ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ]
258 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) // Face Filter Index drives FaceTextureIndex so disable the whole row (label included) // when rigged. .IsEnabled_UObject(SkinToolProperties, &UMetaHumanCharacterEditorSkinToolProperties::CanEditRigRestrictedProperties) .Visibility_Lambda([this]() -> EVisibility { if (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties())) { return SkinToolProperties->bIsSkinFilterEnabled ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Hidden; }) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // SpinBox Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(.3f) .Padding(10.f, 0.f) [ SNew(STextBlock) .Text(SkinFilterIndexProperty->GetDisplayNameText()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] // SpinBox slider section + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(.7f) .Padding(4.f, 2.f, 40.f, 2.f) [ CreatePropertyNumericEntry(SkinFilterIndexProperty, SkinToolProperties, TEXT("Face Filter Index"), 4) ] ] ]
301 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .IsEnabled_UObject(SkinToolProperties, &UMetaHumanCharacterEditorSkinToolProperties::CanEditRigRestrictedProperties) [ CreatePropertySpinBoxWidget(FaceTextureIndexProperty->GetDisplayNameText(), FaceTextureIndexProperty, SkinProperties, SkinPropertiesDefault, 4) ] ]
313 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .IsEnabled_UObject(SkinToolProperties, &UMetaHumanCharacterEditorSkinToolProperties::CanEditRigRestrictedProperties) [ CreatePropertySpinBoxWidget(HighFrequencyDeltaProperty->GetDisplayNameText(), HighFrequencyDeltaProperty, FaceEvaluationProperties, FaceEvaluationPropertiesDefault) ] ]
324 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(RoughnessProperty, SkinProperties, SkinPropertiesDefault, 0.85f, 1.15f) ]
331 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertyCheckBoxWidget(ShowTopUnderwearProperty->GetDisplayNameText(), ShowTopUnderwearProperty, SkinProperties, SkinPropertiesDefault) ]
338 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreateSkinToolViewHandsAndFeetSkinSubSection() ]
344 Объявляет — TSharedRef<SWidget> SkinSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("SkinSectionLabel", "Skin")) .Content() [ VerticalBox ];
352 Возвращает SkinSectionWidget
```

<a id="sym-492700"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 207 · function

```
EVisibility SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0102()
```

Лямбда AST · строки 207–213

```
206 Захват лямбды — [this]
208 Если (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties()))
210   Возвращает SkinToolProperties->bIsSkinFilterEnabled ? EVisibility::Visible : EVisibility::Collapsed
212 Возвращает EVisibility::Collapsed
```

<a id="sym-492701"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 232 · function

```
SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0202(int32 ItemIdx)
```

Лямбда AST · строки 232–239

```
231 Захват лямбды — [this, Idx]
233 Если (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties()))
235   Записывает в SkinToolProperties->SkinFilterValues[Idx] значение ItemIdx - 1
236   Объявляет — FProperty* SkinFilterProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, SkinFilterValues));
237   Вызывает OnPostEditChangeProperty(SkinFilterProperty, /*bIsInteractive*/false)
```

<a id="sym-492702"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 248 · function

```
EVisibility SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0302()
```

Лямбда AST · строки 248–254

```
248 Захват лямбды — [this]
249 Если (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties()))
251   Возвращает SkinToolProperties->bIsSkinFilterEnabled ? EVisibility::Visible : EVisibility::Collapsed
253 Возвращает EVisibility::Collapsed
```

<a id="sym-492703"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 265 · function

```
EVisibility SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection::__anon04e22e7e0402()
```

Лямбда AST · строки 265–271

```
265 Захват лямбды — [this]
266 Если (UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties()))
268   Возвращает SkinToolProperties->bIsSkinFilterEnabled ? EVisibility::Visible : EVisibility::Collapsed
270 Возвращает EVisibility::Hidden
```

<a id="sym-492704"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewHandsAndFeetSkinSubSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 355 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewHandsAndFeetSkinSubSection()
```

AST · строки 355–482

```
357 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
358 Объявляет — void* SkinProperties = IsValid(SkinToolProperties) ? &SkinToolProperties->Skin : nullptr;
359 Если (!SkinProperties)
361   Возвращает SNullWidget::NullWidget
365 Объявляет — FProperty* PalmLightnessProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, PalmLightness));
366 Объявляет — FProperty* PalmTintProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, PalmTint));
367 Объявляет — FProperty* PalmCavityDarknessProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, PalmCavityDarkness));
370 Объявляет — FProperty* FingernailTintColorProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, FingernailTintColor));
371 Объявляет — FProperty* FingernailTintIntensityProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, FingernailTintIntensity));
372 Объявляет — FProperty* FingernailMetallicProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, FingernailMetallic));
373 Объявляет — FProperty* FingernailRoughnessProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, FingernailRoughness));
376 Объявляет — FProperty* ToenailTintColorProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, ToenailTintColor));
377 Объявляет — FProperty* ToenailTintIntensityProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, ToenailTintIntensity));
378 Объявляет — FProperty* ToenailMetallicProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, ToenailMetallic));
379 Объявляет — FProperty* ToenailRoughnessProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, ToenailRoughness));
381 Объявляет — const void* SkinPropertiesDefault = &SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>()->Skin;
382 Объявляет — const void* SkinToolPropertiesDefault = SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>();
383 Объявляет — FProperty* ShowHandsProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, bShowHands));
385 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox) .IsEnabled(this, &SMetaHumanCharacterEditorSkinToolView::IsSkinEditEnabled);
388 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .IsEnabled_Lambda([SkinToolProperties, ShowHandsProperty]() { return IsValid(SkinToolProperties) && SkinToolProperties->CanEditChange(ShowHandsProperty); }) [ CreatePropertyCheckBoxWidget(ShowHandsProperty->GetDisplayNameText(), ShowHandsProperty, SkinToolProperties, SkinToolPropertiesDefault) ] ]
401 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(PalmLightnessProperty->GetDisplayNameText(), PalmLightnessProperty, SkinProperties, SkinPropertiesDefault) ]
407 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(PalmTintProperty->GetDisplayNameText(), PalmTintProperty, SkinProperties, SkinPropertiesDefault) ]
413 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidgetNormalized(PalmCavityDarknessProperty, SkinProperties, SkinPropertiesDefault) ]
419 Операция — VerticalBox->AddSlot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(FingernailTintColorProperty->GetDisplayNameText(), FingernailTintColorProperty, SkinProperties, SkinPropertiesDefault) ]
427 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(FingernailTintIntensityProperty->GetDisplayNameText(), FingernailTintIntensityProperty, SkinProperties, SkinPropertiesDefault) ]
433 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(FingernailMetallicProperty->GetDisplayNameText(), FingernailMetallicProperty, SkinProperties, SkinPropertiesDefault) ]
439 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(FingernailRoughnessProperty->GetDisplayNameText(), FingernailRoughnessProperty, SkinProperties, SkinPropertiesDefault) ]
445 Операция — VerticalBox->AddSlot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertyColorPickerWidget(ToenailTintColorProperty->GetDisplayNameText(), ToenailTintColorProperty, SkinProperties, SkinPropertiesDefault) ]
453 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(ToenailTintIntensityProperty->GetDisplayNameText(), ToenailTintIntensityProperty, SkinProperties, SkinPropertiesDefault) ]
459 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(ToenailMetallicProperty->GetDisplayNameText(), ToenailMetallicProperty, SkinProperties, SkinPropertiesDefault) ]
465 Операция — VerticalBox->AddSlot() .AutoHeight() [ CreatePropertySpinBoxWidget(ToenailRoughnessProperty->GetDisplayNameText(), ToenailRoughnessProperty, SkinProperties, SkinPropertiesDefault) ]
471 Объявляет — TSharedRef<SWidget> HandsAndFeetSkinSubSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("HandsAndFeetSkinSubSectionLabel", "Hands & Feet")) .RoundedBorders(false) .HierarchyLevel(EMetaHumanCharacterEditorPanelHierarchyLevel::Middle) .Content() [ VerticalBox ];
481 Возвращает HandsAndFeetSkinSubSectionWidget
```

<a id="sym-492705"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewHandsAndFeetSkinSubSection::__anon04e22e7e0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 393 · function

```
SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewHandsAndFeetSkinSubSection::__anon04e22e7e0502()
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — [SkinToolProperties, ShowHandsProperty]
394 Возвращает IsValid(SkinToolProperties) && SkinToolProperties->CanEditChange(ShowHandsProperty)
```

<a id="sym-492706"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewFrecklesSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 485 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewFrecklesSection()
```

AST · строки 485–559

```
487 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
488 Объявляет — void* FrecklesProperties = IsValid(SkinToolProperties) ? &SkinToolProperties->Freckles : nullptr;
489 Если (!FrecklesProperties)
491   Возвращает SNullWidget::NullWidget
494 Объявляет — FProperty* DensityProperty = FMetaHumanCharacterFrecklesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFrecklesProperties, Density));
495 Объявляет — FProperty* StrengthProperty = FMetaHumanCharacterFrecklesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFrecklesProperties, Strength));
496 Объявляет — FProperty* SaturationProperty = FMetaHumanCharacterFrecklesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFrecklesProperties, Saturation));
497 Объявляет — FProperty* ToneShiftProperty = FMetaHumanCharacterFrecklesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFrecklesProperties, ToneShift));
498 Объявляет — FProperty* MaskProperty = FMetaHumanCharacterFrecklesProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterFrecklesProperties, Mask));
500 Объявляет — const void* FrecklesPropertiesDefault = &SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>()->Freckles;
501 Объявляет — const TSharedRef<SWidget> FrecklesSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("FrecklesSectionLabel", "Freckles")) .Content() [ SNew(SVerticalBox) .IsEnabled(this, &SMetaHumanCharacterEditorSkinToolView::IsEditEnabled) // Density spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(DensityProperty->GetDisplayNameText(), DensityProperty, FrecklesProperties, FrecklesPropertiesDefault) ] // Strength spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(StrengthProperty->GetDisplayNameText(), StrengthProperty, FrecklesProperties, FrecklesPropertiesDefault) ] // Saturation spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(SaturationProperty->GetDisplayNameText(), SaturationProperty, FrecklesProperties, FrecklesPropertiesDefault) ] // ToneShift spinbox section +SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreatePropertySpinBoxWidget(ToneShiftProperty->GetDisplayNameText(), ToneShiftProperty, FrecklesProperties, FrecklesPropertiesDefault) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(4.f) .AutoHeight() [ SNew(SMetaHumanCharacterEditorTileView<EMetaHumanCharacterFrecklesMask>) .OnGetSlateBrush(this, &SMetaHumanCharacterEditorSkinToolView::GetFreckesSectionBrush) .OnSelectionChanged(this, &SMetaHumanCharacterEditorSkinToolView::OnEnumPropertyValueChanged, MaskProperty, FrecklesProperties) .InitiallySelectedItem(SkinToolProperties->Freckles.Mask) ] ];
558 Возвращает FrecklesSectionWidget
```

<a id="sym-492707"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewAccentsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 561 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewAccentsSection()
```

AST · строки 561–621

```
563 Объявляет — FProperty* RednessProperty = FMetaHumanCharacterAccentRegionProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterAccentRegionProperties, Redness));
564 Объявляет — FProperty* SaturationProperty = FMetaHumanCharacterAccentRegionProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterAccentRegionProperties, Saturation));
565 Объявляет — FProperty* LightnessProperty = FMetaHumanCharacterAccentRegionProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterAccentRegionProperties, Lightness));
567 Объявляет — const TSharedRef<SWidget> AccentsSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("AccentsSectionLabel", "Accents")) .Content() [ SNew(SVerticalBox) .IsEnabled(this, &SMetaHumanCharacterEditorSkinToolView::IsEditEnabled) //Accent Regions panel section + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(8.f) .AutoHeight() [ SAssignNew(AccentRegionsPanel, SMetaHumanCharacterEditorAccentRegionsPanel) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ] // Redness spinbox section +SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreateAccentRegionPropertySpinBoxWidget(RednessProperty->GetDisplayNameText(), RednessProperty) ] // Saturation spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreateAccentRegionPropertySpinBoxWidget(SaturationProperty->GetDisplayNameText(), SaturationProperty) ] // Lightness spinbox section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(2.f, 0.f) .AutoHeight() [ CreateAccentRegionPropertySpinBoxWidget(LightnessProperty->GetDisplayNameText(), LightnessProperty) ] ];
620 Возвращает AccentsSectionWidget
```

<a id="sym-492708"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 623 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection()
```

AST · строки 623–726

```
625 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
626 Если (!SkinToolProperties)
628   Возвращает SNullWidget::NullWidget
631 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
632 Объявляет — FDetailsViewArgs DetailsViewArgs;
633 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
634 Записывает в DetailsViewArgs.bLockable значение false
635 Записывает в DetailsViewArgs.bAllowSearch значение false
636 Записывает в DetailsViewArgs.bHideSelectionTip значение true
637 Записывает в DetailsViewArgs.NotifyHook значение this
638 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
640 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
641 Записывает в StructureViewArgs.bShowObjects значение true
642 Записывает в StructureViewArgs.bShowAssets значение true
643 Записывает в StructureViewArgs.bShowClasses значение true
644 Записывает в StructureViewArgs.bShowInterfaces значение true
646 Объявляет — TSharedRef<FStructOnScope> TextureSourcesResolutionsStruct = MakeShared<FStructOnScope>(FMetaHumanCharacterTextureSourceResolutions::StaticStruct(), (uint8*) &SkinToolProperties->DesiredTextureSourcesResolutions);
647 Объявляет — TSharedRef<IStructureDetailsView> TextureSourcesDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, TextureSourcesResolutionsStruct);
648 Вызывает check(TextureSourcesDetailsView->GetWidget().IsValid())
651 Вызывает SkinToolProperties->OnSkinToolCommandChangeApplied.AddSPLambda(this, [WeakDetailsView = TWeakPtr<IStructureDetailsView>(TextureSourcesDetailsView)]() { if (const TSharedPtr<IStructureDetailsView> PinnedView = WeakDetailsView.Pin()) { if (IDetailsView* InnerView = PinnedView->GetDetailsView()) { InnerView->InvalidateCachedState(); } } })
663 Объявляет — TSharedRef<SHorizontalBox> ResolutionsPresetBox = SNew(SHorizontalBox);
665 Перебор — for (ERequestTextureResolution Resolution : TEnumRange<ERequestTextureResolution>())
667   Операция — ResolutionsPresetBox->AddSlot() [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .Type(ESlateCheckBoxType::ToggleButton) .IsChecked_Lambda([SkinToolProperties, Resolution] { return SkinToolProperties->DesiredTextureSourcesResolutions.AreAllResolutionsEqualTo(Resolution) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([SkinToolProperties, Resolution, WeakDetailsView = TWeakPtr<IStructureDetailsView>(TextureSourcesDetailsView)](ECheckBoxState NewState) { SkinToolProperties->DesiredTextureSourcesResolutions.SetAllResolutionsTo(Resolution); FProperty* TextureResolutionsProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, DesiredTextureSourcesResolutions)); FPropertyChangedEvent ChangeEvent(TextureResolutionsProperty, EPropertyChangeType::ValueSet); SkinToolProperties->PostEditChangeProperty(ChangeEvent); // Refresh after direct memory write. if (const TSharedPtr<IStructureDetailsView> PinnedView = WeakDetailsView.Pin()) { if (IDetailsView* InnerView = PinnedView->GetDetailsView()) { InnerView->InvalidateCachedState(); } } }) [ SNew(STextBlock) .Text(UEnum::GetDisplayValueAsText(Resolution)) ] ]
701 Объявляет — const TSharedRef<SWidget> TextureSourcesSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("TextureManagementSectionLabel", "Textures Sources")) .Content() [ SNew(SVerticalBox) // Resolution Presets + SVerticalBox::Slot() .MinHeight(24.f) .AutoHeight() [ ResolutionsPresetBox ] // Texture Sources section + SVerticalBox::Slot() .MinHeight(24.f) .AutoHeight() [ TextureSourcesDetailsView->GetWidget().ToSharedRef() ] ];
725 Возвращает TextureSourcesSectionWidget
```

<a id="sym-492709"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection::__anon04e22e7e0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 653 · function

```
SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection::__anon04e22e7e0602()
```

Лямбда AST · строки 653–661

```
652 Захват лямбды — [WeakDetailsView = TWeakPtr<IStructureDetailsView>(TextureSourcesDetailsView)]
654 Если (const TSharedPtr<IStructureDetailsView> PinnedView = WeakDetailsView.Pin())
656   Если (IDetailsView* InnerView = PinnedView->GetDetailsView())
658     Вызывает InnerView->InvalidateCachedState()
```

<a id="sym-492710"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection::__anon04e22e7e0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 673 · function

```
SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection::__anon04e22e7e0702
```

Лямбда AST · строки 673–675

```
672 Захват лямбды — [SkinToolProperties, Resolution]
674 Возвращает SkinToolProperties->DesiredTextureSourcesResolutions.AreAllResolutionsEqualTo(Resolution) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-492711"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection::__anon04e22e7e0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 677 · function

```
SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection::__anon04e22e7e0802(ECheckBoxState NewState)
```

Лямбда AST · строки 677–693

```
676 Захват лямбды — [SkinToolProperties, Resolution, WeakDetailsView = TWeakPtr<IStructureDetailsView>(TextureSourcesDetailsView)]
678 Вызывает SkinToolProperties->DesiredTextureSourcesResolutions.SetAllResolutionsTo(Resolution)
680 Объявляет — FProperty* TextureResolutionsProperty = UMetaHumanCharacterEditorSkinToolProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, DesiredTextureSourcesResolutions));
682 Объявляет — FPropertyChangedEvent ChangeEvent(TextureResolutionsProperty, EPropertyChangeType::ValueSet);
683 Вызывает SkinToolProperties->PostEditChangeProperty(ChangeEvent)
686 Если (const TSharedPtr<IStructureDetailsView> PinnedView = WeakDetailsView.Pin())
688   Если (IDetailsView* InnerView = PinnedView->GetDetailsView())
690     Вызывает InnerView->InvalidateCachedState()
```

<a id="sym-492712"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateAccentRegionPropertySpinBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 728 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateAccentRegionPropertySpinBoxWidget(const FText LabelText,FProperty * Property,const int32 FractionalDigits)
```

AST · строки 728–825

```
730 Если (!Property)
732   Возвращает SNullWidget::NullWidget
735 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Slider Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(120.f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .MinValue(this, &SMetaHumanCharacterEditorSkinToolView::GetFloatPropertyMinValue, Property) .MaxValue(this, &SMetaHumanCharacterEditorSkinToolView::GetFloatPropertyMaxValue, Property) .MinSliderValue(this, &SMetaHumanCharacterEditorSkinToolView::GetFloatPropertyMinValue, Property) .MaxSliderValue(this, &SMetaHumanCharacterEditorSkinToolView::GetFloatPropertyMaxValue, Property) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .Value(this, &SMetaHumanCharacterEditorSkinToolView::GetAccentRegionFloatPropertyValue, Property) .OnBeginSliderMovement(this, &SMetaHumanCharacterEditorSkinToolView::OnPreEditChangeProperty, Property, LabelText.ToString()) .OnEndSliderMovement(this, &SMetaHumanCharacterEditorSkinToolView::OnAccentRegionFloatPropertyValueChanged, /* bIsInteractive */ false, Property) .OnValueChanged(this, &SMetaHumanCharacterEditorSkinToolView::OnAccentRegionFloatPropertyValueChanged, /* bIsDragging */ true, Property) .PreventThrottling(true) .MaxFractionalDigits(FractionalDigits) .LinearDeltaSensitivity(1.0) .Delta(.001f) .LabelPadding(FMargin(3)) .LabelLocation(SNumericEntryBox<float>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<float>::BuildNarrowColorLabel(FLinearColor::Transparent) ] ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .Visibility(this, &SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyResetVisibility, Property) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SMetaHumanCharacterEditorSkinToolView::OnAccentRegionPropertyResetToDefaultClicked, Property) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492713"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyContainerFromSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 827 · function

```
void * SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyContainerFromSelection() const
```

AST · строки 827–857

```
829 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
830 Если (!SkinToolProperties || !AccentRegionsPanel.IsValid())
832   Возвращает nullptr
835 Объявляет — const EMetaHumanCharacterAccentRegion SelectedRegion = AccentRegionsPanel->GetSelectedRegion();
836 Выбор ветви — switch (SelectedRegion)
838   Ветка EMetaHumanCharacterAccentRegion::Scalp
839     Возвращает &SkinToolProperties->Accents.Scalp
840   Ветка EMetaHumanCharacterAccentRegion::Forehead
841     Возвращает &SkinToolProperties->Accents.Forehead
842   Ветка EMetaHumanCharacterAccentRegion::Nose
843     Возвращает &SkinToolProperties->Accents.Nose
844   Ветка EMetaHumanCharacterAccentRegion::UnderEye
845     Возвращает &SkinToolProperties->Accents.UnderEye
846   Ветка EMetaHumanCharacterAccentRegion::Ears
847     Возвращает &SkinToolProperties->Accents.Ears
848   Ветка EMetaHumanCharacterAccentRegion::Cheeks
849     Возвращает &SkinToolProperties->Accents.Cheeks
850   Ветка EMetaHumanCharacterAccentRegion::Lips
851     Возвращает &SkinToolProperties->Accents.Lips
852   Ветка EMetaHumanCharacterAccentRegion::Chin
853     Возвращает &SkinToolProperties->Accents.Chin
854   Ветка default
855     Возвращает nullptr
```

<a id="sym-492714"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionDefaultPropertyContainerFromSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 859 · function

```
const void * SMetaHumanCharacterEditorSkinToolView::GetAccentRegionDefaultPropertyContainerFromSelection() const
```

AST · строки 859–890

```
861 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
862 Если (!SkinToolProperties || !AccentRegionsPanel.IsValid())
864   Возвращает nullptr
867 Объявляет — const UMetaHumanCharacterEditorSkinToolProperties* SkinPropertiesDefault = SkinToolProperties->GetClass()->GetDefaultObject<UMetaHumanCharacterEditorSkinToolProperties>();
868 Объявляет — const EMetaHumanCharacterAccentRegion SelectedRegion = AccentRegionsPanel->GetSelectedRegion();
869 Выбор ветви — switch (SelectedRegion)
871   Ветка EMetaHumanCharacterAccentRegion::Scalp
872     Возвращает &SkinPropertiesDefault->Accents.Scalp
873   Ветка EMetaHumanCharacterAccentRegion::Forehead
874     Возвращает &SkinPropertiesDefault->Accents.Forehead
875   Ветка EMetaHumanCharacterAccentRegion::Nose
876     Возвращает &SkinPropertiesDefault->Accents.Nose
877   Ветка EMetaHumanCharacterAccentRegion::UnderEye
878     Возвращает &SkinPropertiesDefault->Accents.UnderEye
879   Ветка EMetaHumanCharacterAccentRegion::Ears
880     Возвращает &SkinPropertiesDefault->Accents.Ears
881   Ветка EMetaHumanCharacterAccentRegion::Cheeks
882     Возвращает &SkinPropertiesDefault->Accents.Cheeks
883   Ветка EMetaHumanCharacterAccentRegion::Lips
884     Возвращает &SkinPropertiesDefault->Accents.Lips
885   Ветка EMetaHumanCharacterAccentRegion::Chin
886     Возвращает &SkinPropertiesDefault->Accents.Chin
887   Ветка default
888     Возвращает nullptr
```

<a id="sym-492715"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionFloatPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 892 · function

```
TOptional<float> SMetaHumanCharacterEditorSkinToolView::GetAccentRegionFloatPropertyValue(FProperty * Property) const
```

AST · строки 892–902

```
894 Объявляет — TOptional<float> PropertyValue;
895 Объявляет — void* PropertyContainerPtr = GetAccentRegionPropertyContainerFromSelection();
896 Если (PropertyContainerPtr)
898   Записывает в PropertyValue значение GetFloatPropertyValue(Property, PropertyContainerPtr)
901 Возвращает PropertyValue
```

<a id="sym-492716"></a>

## SMetaHumanCharacterEditorSkinToolView::OnAccentRegionFloatPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 904 · function

```
void SMetaHumanCharacterEditorSkinToolView::OnAccentRegionFloatPropertyValueChanged(const float Value,bool bIsDragging,FProperty * Property)
```

AST · строки 904–911

```
906 Объявляет — void* PropertyContainerPtr = GetAccentRegionPropertyContainerFromSelection();
907 Если (PropertyContainerPtr)
909   Вызывает OnFloatPropertyValueChanged(Value, bIsDragging, Property, PropertyContainerPtr)
```

<a id="sym-492717"></a>

## SMetaHumanCharacterEditorSkinToolView::OnAccentRegionPropertyResetToDefaultClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 913 · function

```
FReply SMetaHumanCharacterEditorSkinToolView::OnAccentRegionPropertyResetToDefaultClicked(FProperty * Property)
```

AST · строки 913–923

```
915 Объявляет — void* PropertyContainerPtr = GetAccentRegionPropertyContainerFromSelection();
916 Объявляет — const void* DefaultPropertyContainerPtr = GetAccentRegionDefaultPropertyContainerFromSelection();
917 Если (Property && PropertyContainerPtr && DefaultPropertyContainerPtr)
919   Вызывает OnPropertyResetToDefaultClicked(Property, PropertyContainerPtr, DefaultPropertyContainerPtr)
922 Возвращает FReply::Handled()
```

<a id="sym-492718"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyResetVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 925 · function

```
EVisibility SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyResetVisibility(FProperty * Property) const
```

AST · строки 925–935

```
927 Объявляет — void* PropertyContainerPtr = GetAccentRegionPropertyContainerFromSelection();
928 Объявляет — const void* DefaultPropertyContainerPtr = GetAccentRegionDefaultPropertyContainerFromSelection();
929 Если (Property && PropertyContainerPtr && DefaultPropertyContainerPtr)
931   Возвращает GetPropertyResetVisibility(Property, PropertyContainerPtr, DefaultPropertyContainerPtr)
934 Возвращает EVisibility::Hidden
```

<a id="sym-492719"></a>

## SMetaHumanCharacterEditorSkinToolView::OnSkinUVChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 937 · function

```
void SMetaHumanCharacterEditorSkinToolView::OnSkinUVChanged(const FVector2f & UV,bool bIsDragging)
```

AST · строки 937–949

```
939 Объявляет — UMetaHumanCharacterEditorSkinToolProperties* ToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
940 Объявляет — void* SkinProperties = IsValid(ToolProperties) ? &ToolProperties->Skin : nullptr;
941 Если (ToolProperties)
943   Объявляет — FProperty* UProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, U));
944   Объявляет — FProperty* VProperty = FMetaHumanCharacterSkinProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, V));
946   Вызывает OnFloatPropertyValueChanged(UV.X, bIsDragging, UProperty, SkinProperties)
947   Вызывает OnFloatPropertyValueChanged(UV.Y, bIsDragging, VProperty, SkinProperties)
```

<a id="sym-492720"></a>

## SMetaHumanCharacterEditorSkinToolView::GetFreckesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 951 · function

```
const FSlateBrush * SMetaHumanCharacterEditorSkinToolView::GetFreckesSectionBrush(uint8 InItem)
```

AST · строки 951–956

```
953 Объявляет — const FString FrecklesMaskName = StaticEnum<EMetaHumanCharacterFrecklesMask>()->GetAuthoredNameStringByValue(InItem);
954 Объявляет — const FString FrecklesMaskBrushName = FString::Format(TEXT("Skin.Freckles.{0}"), { FrecklesMaskName });
955 Возвращает FMetaHumanCharacterEditorStyle::Get().GetBrush(*FrecklesMaskBrushName)
```

<a id="sym-492721"></a>

## SMetaHumanCharacterEditorSkinToolView::IsEditEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 958 · function

```
bool SMetaHumanCharacterEditorSkinToolView::IsEditEnabled() const
```

AST · строки 958–962

```
960 Объявляет — const UMetaHumanCharacterEditorSkinToolProperties* SkinToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
961 Возвращает SkinToolProperties != nullptr
```

<a id="sym-492722"></a>

## SMetaHumanCharacterEditorSkinToolView::IsSkinEditEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 964 · function

```
bool SMetaHumanCharacterEditorSkinToolView::IsSkinEditEnabled() const
```

AST · строки 964–968

```
966 Объявляет — TNotNull<UMetaHumanCharacterEditorSubsystem*> MetaHumanCharacterSubsystem = UMetaHumanCharacterEditorSubsystem::Get();
967 Возвращает MetaHumanCharacterSubsystem->IsTextureSynthesisEnabled()
```

<a id="sym-492723"></a>

## SMetaHumanCharacterEditorSkinToolView::GetPropertyVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 970 · function

```
EVisibility SMetaHumanCharacterEditorSkinToolView::GetPropertyVisibility(FProperty * Property,void * PropertyContainerPtr) const
```

Возвращает результат SMetaHumanCharacterEditorToolView::GetPropertyVisibility с аргументами Property, PropertyContainerPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–973

```
972 Возвращает SMetaHumanCharacterEditorToolView::GetPropertyVisibility(Property, PropertyContainerPtr)
```

<a id="sym-492724"></a>

## SMetaHumanCharacterEditorSkinToolView::IsPropertyEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.cpp, строка 975 · function

```
bool SMetaHumanCharacterEditorSkinToolView::IsPropertyEnabled(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 975–1004

```
979 Если (const UMetaHumanCharacterEditorSkinToolProperties* RiggedCheckProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties()))
981   Если (UMetaHumanCharacterEditorSkinToolProperties::IsRigRestrictedProperty(Property) && !RiggedCheckProperties->CanEditRigRestrictedProperties())
984     Возвращает false
988 Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSkinToolProperties, SkinFilterIndex))
990   Объявляет — UMetaHumanCharacterEditorSkinToolProperties* ToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
991   Если (IsValid(ToolProperties) && ToolProperties->bIsSkinFilterEnabled)
993     Объявляет — const UMetaHumanCharacterEditorSkinTool* SkinTool = Cast<UMetaHumanCharacterEditorSkinTool>(Tool);
994     Возвращает SkinTool->IsFilteredFaceTextureIndicesValid()
996   Возвращает false
998 Иначе
998   Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(FMetaHumanCharacterSkinProperties, FaceTextureIndex))
1000     Объявляет — UMetaHumanCharacterEditorSkinToolProperties* ToolProperties = Cast<UMetaHumanCharacterEditorSkinToolProperties>(GetToolProperties());
1001     Возвращает IsValid(ToolProperties) ? !ToolProperties->bIsSkinFilterEnabled : true
1003 Возвращает SMetaHumanCharacterEditorToolView::IsPropertyEnabled(Property, PropertyContainerPtr)
```

<a id="sym-492725"></a>

## SMetaHumanCharacterEditorSkinToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 19 · function

```
SMetaHumanCharacterEditorSkinToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorSkinToolView)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-492726"></a>

## SMetaHumanCharacterEditorSkinToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 22 · prototype

```
SMetaHumanCharacterEditorSkinToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492727"></a>

## SMetaHumanCharacterEditorSkinToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 29 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorSkinToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492695)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492728"></a>

## SMetaHumanCharacterEditorSkinToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 30 · prototype

```
void SMetaHumanCharacterEditorSkinToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492696)

<a id="sym-492729"></a>

## SMetaHumanCharacterEditorSkinToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 34 · prototype

```
void SMetaHumanCharacterEditorSkinToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492697)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492730"></a>

## SMetaHumanCharacterEditorSkinToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 35 · prototype

```
void SMetaHumanCharacterEditorSkinToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492698)

<a id="sym-492731"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 40 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewSkinSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492699)

Комментарий исходника

```
Creates the section widget for showing the Skin properties.
```

<a id="sym-492732"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewHandsAndFeetSkinSubSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 43 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewHandsAndFeetSkinSubSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492704)

Комментарий исходника

```
Creates the subsection widget for showing the Hands & Feet Skin properties.
```

<a id="sym-492733"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewFrecklesSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 46 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewFrecklesSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492706)

Комментарий исходника

```
Creates the section widget for showing the Freckles properties.
```

<a id="sym-492734"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewAccentsSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 49 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateSkinToolViewAccentsSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492707)

Комментарий исходника

```
Creates the section widget for showing the Accents properties.
```

<a id="sym-492735"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 52 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateTextureSourceSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492708)

Комментарий исходника

```
Creates the section widget for showing the Desired Texture Sources Resolution
```

<a id="sym-492736"></a>

## SMetaHumanCharacterEditorSkinToolView::CreateAccentRegionPropertySpinBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 55 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorSkinToolView::CreateAccentRegionPropertySpinBoxWidget(const FText LabelText,FProperty * Property,const int32 FractionalDigits=2)
```

[Разбор связанной реализации](symbols-0493.md#sym-492712)

Комментарий исходника

```
Creates a spin box widget for displaying accent region related Numeric Properties, if valid.
```

<a id="sym-492737"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyContainerFromSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 58 · prototype

```
void * SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyContainerFromSelection() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492713)

Комментарий исходника

```
Gets the specific accent region Property Container pointer from the current panel selection.
```

<a id="sym-492738"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionDefaultPropertyContainerFromSelection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 61 · prototype

```
const void * SMetaHumanCharacterEditorSkinToolView::GetAccentRegionDefaultPropertyContainerFromSelection() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492714)

Комментарий исходника

```
Gets the default accent region Property Container pointer from the current panel selection.
```

<a id="sym-492739"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionFloatPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 64 · prototype

```
TOptional<float> SMetaHumanCharacterEditorSkinToolView::GetAccentRegionFloatPropertyValue(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492715)

Комментарий исходника

```
Gets the value of the given accent region related Numeric Property, if valid.
```

<a id="sym-492740"></a>

## SMetaHumanCharacterEditorSkinToolView::OnAccentRegionFloatPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 67 · prototype

```
void SMetaHumanCharacterEditorSkinToolView::OnAccentRegionFloatPropertyValueChanged(const float Value,bool bIsDragging,FProperty * Property)
```

[Разбор связанной реализации](symbols-0493.md#sym-492716)

Комментарий исходника

```
Called when the value of an accent region related Numeric Property is changed, if valid.
```

<a id="sym-492741"></a>

## SMetaHumanCharacterEditorSkinToolView::OnAccentRegionPropertyResetToDefaultClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 70 · prototype

```
FReply SMetaHumanCharacterEditorSkinToolView::OnAccentRegionPropertyResetToDefaultClicked(FProperty * Property)
```

[Разбор связанной реализации](symbols-0493.md#sym-492717)

Комментарий исходника

```
Called when the reset to default button is clicked for an accent region related Property.
```

<a id="sym-492742"></a>

## SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyResetVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 73 · prototype

```
EVisibility SMetaHumanCharacterEditorSkinToolView::GetAccentRegionPropertyResetVisibility(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492718)

Комментарий исходника

```
Gets the visibility of the reset to default button for an accent region related Property.
```

<a id="sym-492743"></a>

## SMetaHumanCharacterEditorSkinToolView::OnSkinUVChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 76 · prototype

```
void SMetaHumanCharacterEditorSkinToolView::OnSkinUVChanged(const FVector2f & UV,bool bIsDragging)
```

[Разбор связанной реализации](symbols-0493.md#sym-492719)

Комментарий исходника

```
Called when the Skin UV values have changed.
```

<a id="sym-492744"></a>

## SMetaHumanCharacterEditorSkinToolView::GetFreckesSectionBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 79 · prototype

```
const FSlateBrush * SMetaHumanCharacterEditorSkinToolView::GetFreckesSectionBrush(uint8 InItem)
```

[Разбор связанной реализации](symbols-0493.md#sym-492720)

Комментарий исходника

```
Gets the Freckles section brush according to the given item value.
```

<a id="sym-492745"></a>

## SMetaHumanCharacterEditorSkinToolView::IsEditEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 82 · prototype

```
bool SMetaHumanCharacterEditorSkinToolView::IsEditEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492721)

Комментарий исходника

```
True if editing is enabled in this tool view.
```

<a id="sym-492746"></a>

## SMetaHumanCharacterEditorSkinToolView::IsSkinEditEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 85 · prototype

```
bool SMetaHumanCharacterEditorSkinToolView::IsSkinEditEnabled() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492722)

Комментарий исходника

```
True if skin editing is enabled in this tool view.
```

<a id="sym-492747"></a>

## SMetaHumanCharacterEditorSkinToolView::GetPropertyVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 88 · prototype

```
EVisibility SMetaHumanCharacterEditorSkinToolView::GetPropertyVisibility(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492723)

Комментарий исходника

```
Returns the visibility of a property.
```

<a id="sym-492748"></a>

## SMetaHumanCharacterEditorSkinToolView::IsPropertyEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorSkinToolView.h, строка 91 · prototype

```
bool SMetaHumanCharacterEditorSkinToolView::IsPropertyEnabled(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492724)

Комментарий исходника

```
Returns whether the property is enabled
```

<a id="sym-492749"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.cpp, строка 13 · function

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorTextureMaterialOverrideTool * InTool)
```

AST · строки 13–16

```
15 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492750"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.cpp, строка 18 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorTextureMaterialOverrideToolView::GetToolProperties() const
```

AST · строки 18–22

```
20 Объявляет — const UMetaHumanCharacterEditorTextureMaterialOverrideTool* OverrideTool = Cast<UMetaHumanCharacterEditorTextureMaterialOverrideTool>(Tool);
21 Возвращает IsValid(OverrideTool) ? OverrideTool->GetTextureMaterialOverrideToolProperties() : nullptr
```

<a id="sym-492751"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.cpp, строка 24 · function

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::MakeToolView()
```

AST · строки 24–49

```
26 Объявляет — UMetaHumanCharacterEditorTextureMaterialOverrideToolProperties* OverrideToolProperties = Cast<UMetaHumanCharacterEditorTextureMaterialOverrideToolProperties>(GetToolProperties());
27 Если (!OverrideToolProperties || !ToolViewScrollBox.IsValid())
29   Завершает вызов без значения
32 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
33 Объявляет — FDetailsViewArgs DetailsViewArgs;
34 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
35 Записывает в DetailsViewArgs.bLockable значение false
36 Записывает в DetailsViewArgs.bAllowSearch значение false
37 Записывает в DetailsViewArgs.bHideSelectionTip значение true
38 Записывает в DetailsViewArgs.NotifyHook значение this
39 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
41 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
42 Вызывает DetailsView->SetObject(OverrideToolProperties)
44 Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ DetailsView ]
```

<a id="sym-492752"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.cpp, строка 51 · function

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 51–54

```
53 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492753"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.cpp, строка 56 · function

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 56–60

```
58 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
59 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492754"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.h, строка 14 · function

```
SMetaHumanCharacterEditorTextureMaterialOverrideToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorTextureMaterialOverrideToolView)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-492755"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.h, строка 16 · prototype

```
SMetaHumanCharacterEditorTextureMaterialOverrideToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492756"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.h, строка 23 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorTextureMaterialOverrideToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492750)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492757"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.h, строка 24 · prototype

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492751)

<a id="sym-492758"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.h, строка 28 · prototype

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492752)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492759"></a>

## SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorTextureMaterialOverrideToolView.h, строка 29 · prototype

```
void SMetaHumanCharacterEditorTextureMaterialOverrideToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492753)

<a id="sym-492760"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 37 · function

```
SLATE_IMPLEMENT_WIDGET(SMetaHumanCharacterEditorToolView)
```

Границы Ctags · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-492761"></a>

## SMetaHumanCharacterEditorToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 42 · function

```
void SMetaHumanCharacterEditorToolView::Construct(const FArguments & InArgs,UInteractiveTool * InTool)
```

AST · строки 42–66

```
44 Если (!ensureMsgf(InTool, TEXT("Invalid interactive tool, can't construct the tool view correctly.")))
46   Завершает вызов без значения
49 Записывает в Tool значение InTool
50 Записывает в ToolViewHeightRatio значение 0.6f
52 Операция — ChildSlot [ SAssignNew(ToolViewMainBox, SVerticalBox) + SVerticalBox::Slot() [ SNew(SBox) [ SAssignNew(ToolViewScrollBox, SScrollBox) .Orientation(Orient_Vertical) ] ] ]
65 Вызывает MakeToolView()
```

<a id="sym-492762"></a>

## SMetaHumanCharacterEditorToolView::GetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 68 · function

```
float SMetaHumanCharacterEditorToolView::GetScrollOffset() const
```

AST · строки 68–71

```
70 Возвращает ToolViewScrollBox.IsValid() ? ToolViewScrollBox->GetScrollOffset() : 0.f
```

<a id="sym-492763"></a>

## SMetaHumanCharacterEditorToolView::SetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 73 · function

```
void SMetaHumanCharacterEditorToolView::SetScrollOffset(float NewScrollOffset)
```

AST · строки 73–79

```
75 Если (ToolViewScrollBox.IsValid())
77   Вызывает ToolViewScrollBox->SetScrollOffset(NewScrollOffset)
```

<a id="sym-492764"></a>

## SMetaHumanCharacterEditorToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 81 · function

```
const FName & SMetaHumanCharacterEditorToolView::GetToolViewNameID() const
```

Границы Ctags · строки 81–84

```
83 Возвращает UE::MetaHuman::Private::ToolViewNameID
```

<a id="sym-492765"></a>

## SMetaHumanCharacterEditorToolView::OnFocusChanging

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 86 · function

```
void SMetaHumanCharacterEditorToolView::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 86–97

```
88 Вызывает SCompoundWidget::OnFocusChanging(PreviousFocusPath, NewWidgetPath, InFocusEvent)
93 Если (PropertyChangeTransaction.IsValid() && PropertyChangeTransaction->IsOutstanding())
95   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SMetaHumanCharacterEditorToolView::CancelOutstandingTransaction))
```

<a id="sym-492766"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntry

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 99 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntry(FProperty * InProperty,void * PropertyContainerPtr,const FString & InLabelOverride,const int32 InFractionalDigits)
```

AST · строки 99–162

```
101 Если (!InProperty || !PropertyContainerPtr || !CastField<FNumericProperty>(InProperty))
103   Возвращает SNullWidget::NullWidget
106 Если (CastField<FNumericProperty>(InProperty)->IsInteger())
108   Возвращает SNew(SNumericEntryBox<int32>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .MinValue(this, &SMetaHumanCharacterEditorToolView::GetIntPropertyMinValue, InProperty) .MaxValue(this, &SMetaHumanCharacterEditorToolView::GetIntPropertyMaxValue, InProperty) .MinSliderValue(this, &SMetaHumanCharacterEditorToolView::GetIntPropertyMinValue, InProperty) .MaxSliderValue(this, &SMetaHumanCharacterEditorToolView::GetIntPropertyMaxValue, InProperty) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .Value(this, &SMetaHumanCharacterEditorToolView::GetIntPropertyValue, InProperty, PropertyContainerPtr) .OnBeginSliderMovement(this, &SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty, InProperty, InLabelOverride) .OnEndSliderMovement(this, &SMetaHumanCharacterEditorToolView::OnIntPropertyValueChanged, /* bIsInteractive */ false, InProperty, PropertyContainerPtr) .OnValueChanged(this, &SMetaHumanCharacterEditorToolView::OnIntPropertyValueChanged, /* bIsDragging */ true, InProperty, PropertyContainerPtr) .OnValueCommitted(this, &SMetaHumanCharacterEditorToolView::OnIntPropertyValueCommitted, InProperty, PropertyContainerPtr) .Visibility(this, &SMetaHumanCharacterEditorToolView::GetPropertyVisibility, InProperty, PropertyContainerPtr) .IsEnabled(this, &SMetaHumanCharacterEditorToolView::IsPropertyEnabled, InProperty, PropertyContainerPtr) .PreventThrottling(true) .LabelPadding(FMargin(3)) .LabelLocation(SNumericEntryBox<int32>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<int32>::BuildNarrowColorLabel(FLinearColor::Transparent) ]
133 Иначе
135   Возвращает SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .MinValue(this, &SMetaHumanCharacterEditorToolView::GetFloatPropertyMinValue, InProperty) .MaxValue(this, &SMetaHumanCharacterEditorToolView::GetFloatPropertyMaxValue, InProperty) .MinSliderValue(this, &SMetaHumanCharacterEditorToolView::GetFloatPropertyMinValue, InProperty) .MaxSliderValue(this, &SMetaHumanCharacterEditorToolView::GetFloatPropertyMaxValue, InProperty) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .Value(this, &SMetaHumanCharacterEditorToolView::GetFloatPropertyValue, InProperty, PropertyContainerPtr) .OnBeginSliderMovement(this, &SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty, InProperty, InLabelOverride) .OnEndSliderMovement(this, &SMetaHumanCharacterEditorToolView::OnFloatPropertyValueChanged, /* bIsInteractive */ false, InProperty, PropertyContainerPtr) .OnValueChanged(this, &SMetaHumanCharacterEditorToolView::OnFloatPropertyValueChanged, /* bIsDragging */ true, InProperty, PropertyContainerPtr) .OnValueCommitted(this, &SMetaHumanCharacterEditorToolView::OnFloatPropertyValueCommited, InProperty, PropertyContainerPtr) .Visibility(this, &SMetaHumanCharacterEditorToolView::GetPropertyVisibility, InProperty, PropertyContainerPtr) .IsEnabled(this, &SMetaHumanCharacterEditorToolView::IsPropertyEnabled, InProperty, PropertyContainerPtr) .PreventThrottling(true) .MaxFractionalDigits(InFractionalDigits) .LinearDeltaSensitivity(1.0) .LabelPadding(FMargin(3)) .LabelLocation(SNumericEntryBox<float>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<float>::BuildNarrowColorLabel(FLinearColor::Transparent) ]
```

<a id="sym-492767"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntryNormalized

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 164 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntryNormalized(FProperty * InProperty,void * InPropertyContainerPtr,float InMinValue,float InMaxValue,const FText & InLabelOverride)
```

AST · строки 164–197

```
166 Если (!InProperty || !InPropertyContainerPtr || !CastField<FNumericProperty>(InProperty))
168   Возвращает SNullWidget::NullWidget
171 Вызывает check(InMinValue < InMaxValue)
173 Возвращает SNew(SNumericEntryBox<float>) .AllowSpin(true) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .SpinBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .Value(this, &SMetaHumanCharacterEditorToolView::GetFloatPropertyValueNormalized, InProperty, InPropertyContainerPtr, InMinValue, InMaxValue) .OnBeginSliderMovement(this, &SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty, InProperty, InLabelOverride.ToString()) .OnEndSliderMovement(this, &SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueChanged, InMinValue, InMaxValue, /* bIsInteractive */ false, InProperty, InPropertyContainerPtr) .OnValueChanged(this, &SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueChanged, InMinValue, InMaxValue, /* bIsDragging */ true, InProperty, InPropertyContainerPtr) .OnValueCommitted(this, &SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueCommited, InMinValue, InMaxValue, InProperty, InPropertyContainerPtr) .PreventThrottling(true) .MaxFractionalDigits(2) .LinearDeltaSensitivity(1.0) .LabelPadding(FMargin(3)) .LabelLocation(SNumericEntryBox<float>::ELabelLocation::Inside) .Label() [ SNumericEntryBox<float>::BuildNarrowColorLabel(FLinearColor::Transparent) ]
```

<a id="sym-492768"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 199 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidget(const FText & LabelText,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr,const int32 FractionalDigits)
```

AST · строки 199–261

```
201 Если (!Property || !PropertyContainerPtr)
203   Возвращает SNullWidget::NullWidget
206 Объявляет — using namespace UE::MetaHuman::Private;
208 Возвращает SNew(SVerticalBox) .ToolTipText(Property->GetToolTipText()) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // SpinBox Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] // SpinBox slider section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(CustomPropertyWidgetWidth) [ CreatePropertyNumericEntry(Property, PropertyContainerPtr, LabelText.ToString(), FractionalDigits) ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(Property, PropertyContainerPtr, DefaultContainerPtr) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492769"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidgetNormalized

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 263 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidgetNormalized(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr,float InMinValue,float InMaxValue,const FText & InLabelOverride)
```

AST · строки 263–346

```
265 Если (!Property || !PropertyContainerPtr)
267   Возвращает SNullWidget::NullWidget
270 Если (InMinValue == InMaxValue)
272   Объявляет — const bool bHasRangeMin = Property->HasMetaData(TEXT("ClampMin"));
273   Объявляет — const bool bHasRangeMax = Property->HasMetaData(TEXT("ClampMax"));
275   Если (bHasRangeMin && bHasRangeMax)
277     Записывает в InMinValue значение Property->GetFloatMetaData(TEXT("ClampMin"))
278     Записывает в InMaxValue значение Property->GetFloatMetaData(TEXT("ClampMax"))
280   Иначе
282     Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Warning, "Property {Property} is trying to create a normalized spinbox widget but it doesn't define ClampMin and ClampMax metadata in its declaration. Default range [0,1] will be used", Property->GetName())
284     Записывает в InMinValue значение 0.0f
285     Записывает в InMaxValue значение 1.0f
289 Вызывает check(InMinValue < InMaxValue)
291 Объявляет — using namespace UE::MetaHuman::Private;
293 Возвращает SNew(SVerticalBox) .ToolTipText(Property->GetToolTipText()) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // SpinBox Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(InLabelOverride.IsEmptyOrWhitespace() ? Property->GetDisplayNameText() : InLabelOverride) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] // SpinBox slider section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(CustomPropertyWidgetWidth) [ CreatePropertyNumericEntryNormalized(Property, PropertyContainerPtr, InMinValue, InMaxValue, InLabelOverride) ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(Property, PropertyContainerPtr, DefaultContainerPtr) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492770"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyCheckBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 348 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyCheckBoxWidget(const FText & LabelText,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

AST · строки 348–404

```
350 Если (!Property || !PropertyContainerPtr)
352   Возвращает SNullWidget::NullWidget
355 Возвращает SNew(SVerticalBox) .ToolTipText(Property->GetToolTipText()) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SCheckBox) .IsChecked(this, &SMetaHumanCharacterEditorToolView::IsPropertyCheckBoxChecked, Property, PropertyContainerPtr) .OnCheckStateChanged(this, &SMetaHumanCharacterEditorToolView::OnPropertyCheckStateChanged, Property, PropertyContainerPtr) ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(Property, PropertyContainerPtr, DefaultContainerPtr) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492771"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyColorPickerWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 406 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyColorPickerWidget(const FText & LabelText,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

AST · строки 406–474

```
408 Если (!Property || !PropertyContainerPtr)
410   Возвращает SNullWidget::NullWidget
413 Объявляет — using namespace UE::MetaHuman::Private;
415 Возвращает SNew(SVerticalBox) .ToolTipText(Property->GetToolTipText()) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Color Picker Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] // Color Picker block section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(CustomPropertyWidgetWidth) [ SNew(SColorBlock) .Color(this, &SMetaHumanCharacterEditorToolView::GetColorPropertyValue, Property, PropertyContainerPtr) .OnMouseButtonDown(this, &SMetaHumanCharacterEditorToolView::OnColorBlockMouseButtonDown, Property, PropertyContainerPtr, LabelText.ToString()) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .ShowBackgroundForAlpha(true) .CornerRadius(FVector4(2.f, 2.f, 2.f, 2.f)) ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(Property, PropertyContainerPtr, DefaultContainerPtr) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492772"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 476 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget(FProperty * ColorProperty,FProperty * ColorIndexProperty,void * PropertyContainerPtr,const void * DefaultContainerPtr,int32 NumPaletteColumns,int32 NumPaletteRows,const FText & LabelText,const FLinearColor & DefaultColor,UTexture2D * CustomPickerTexture,const FText & ULabelOverride,const FText & VLabelOverride)
```

AST · строки 476–590

```
488 Если (!ColorProperty || !PropertyContainerPtr)
490   Возвращает SNullWidget::NullWidget
493 Объявляет — const FText ULabel = ULabelOverride.IsEmpty() ? LOCTEXT("ULabelOverride", "U") : ULabelOverride;
494 Объявляет — const FText VLabel = VLabelOverride.IsEmpty() ? LOCTEXT("VLabelOverride", "V") : VLabelOverride;
496 Объявляет — using namespace UE::MetaHuman::Private;
498 Возвращает SNew(SVerticalBox) .ToolTipText(ColorProperty->GetToolTipText()) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Color Picker Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] // Color Picker block section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(CustomPropertyWidgetWidth) [ SNew(SMetaHumanCharacterEditorColorPalettePicker) .PaletteDefaultColor(DefaultColor) .SelectedColor(this, &SMetaHumanCharacterEditorToolView::GetColorPropertyValue, ColorProperty, PropertyContainerPtr) .ColorPickerTexture(CustomPickerTexture) .PaletteLabel(LabelText) .PaletteColumns(NumPaletteColumns) .PaletteRows(NumPaletteRows) .ULabelOverride(ULabel) .VLabelOverride(VLabel) .UseSRGBInColorBlock(false) .OnPaletteColorSelectionChanged_Lambda([this, ColorProperty, ColorIndexProperty, PropertyContainerPtr](FLinearColor Color, int32 TileIndex) { const bool bIsInteractive = false; OnColorPropertyValueChanged(Color, bIsInteractive, ColorProperty, PropertyContainerPtr); OnIntPropertyValueChanged(TileIndex, bIsInteractive, ColorIndexProperty, PropertyContainerPtr); }) .OnComputeVariantColor_Static(&FMetaHumanCharacterSkinMaterials::ShiftFoundationColor) ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .Visibility(this, &SMetaHumanCharacterEditorToolView::GetPropertyResetVisibility, ColorProperty, PropertyContainerPtr, DefaultContainerPtr) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, ColorProperty, ColorIndexProperty, PropertyContainerPtr, DefaultContainerPtr]() { OnPropertyResetToDefaultClicked(ColorProperty, PropertyContainerPtr, DefaultContainerPtr); OnPropertyResetToDefaultClicked(ColorIndexProperty, PropertyContainerPtr, DefaultContainerPtr); return FReply::Handled(); }) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492773"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget::__anon3eef26e90102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 542 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget::__anon3eef26e90102(FLinearColor Color, int32 TileIndex)
```

Лямбда AST · строки 542–546

```
541 Захват лямбды — [this, ColorProperty, ColorIndexProperty, PropertyContainerPtr]
543 Объявляет — const bool bIsInteractive = false;
544 Вызывает OnColorPropertyValueChanged(Color, bIsInteractive, ColorProperty, PropertyContainerPtr)
545 Вызывает OnIntPropertyValueChanged(TileIndex, bIsInteractive, ColorIndexProperty, PropertyContainerPtr)
```

<a id="sym-492774"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget::__anon3eef26e90202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 567 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget::__anon3eef26e90202()
```

Лямбда AST · строки 567–572

```
566 Захват лямбды — [this, ColorProperty, ColorIndexProperty, PropertyContainerPtr, DefaultContainerPtr]
568 Вызывает OnPropertyResetToDefaultClicked(ColorProperty, PropertyContainerPtr, DefaultContainerPtr)
569 Вызывает OnPropertyResetToDefaultClicked(ColorIndexProperty, PropertyContainerPtr, DefaultContainerPtr)
571 Возвращает FReply::Handled()
```

<a id="sym-492775"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 592 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget(FProperty * PropertyU,FProperty * PropertyV,void * PropertyContainerPtr,const void * DefaultContainerPtr,const FText & ColorPickerLabel,TNotNull<UTexture2D * > ColorPickerTexture,const FText & ULabelOverride,const FText & VLabelOverride)
```

AST · строки 592–709

```
601 Если (!PropertyU || !PropertyV || !PropertyContainerPtr)
603   Возвращает SNullWidget::NullWidget
606 Объявляет — using namespace UE::MetaHuman::Private;
608 Возвращает SNew(SVerticalBox) .ToolTipText(PropertyU->GetToolTipText()) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Color Picker Label + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(ColorPickerLabel) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(CustomPropertyWidgetWidth) [ SNew(SUVColorPicker) .UV_Lambda([this, PropertyU, PropertyV, PropertyContainerPtr] { return FVector2f ( GetFloatPropertyValue(PropertyU, PropertyContainerPtr).GetValue(), GetFloatPropertyValue(PropertyV, PropertyContainerPtr).GetValue() ); }) .OnUVChanged_Lambda([this, PropertyU, PropertyV, PropertyContainerPtr](const FVector2f& InUV, bool bIsDragging) { OnPreEditChangeProperty(PropertyU); OnPreEditChangeProperty(PropertyV); OnFloatPropertyValueChanged(InUV.X, bIsDragging, PropertyU, PropertyContainerPtr); OnFloatPropertyValueChanged(InUV.Y, bIsDragging, PropertyV, PropertyContainerPtr); }) .ColorPickerLabel(ColorPickerLabel) .ULabelOverride(ULabelOverride) .VLabelOverride(VLabelOverride) .ColorPickerTexture(ColorPickerTexture) ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .Visibility_Lambda([this, PropertyU, PropertyV, PropertyContainerPtr, DefaultContainerPtr]() { const bool bIsVisible = GetPropertyResetVisibility(PropertyU, PropertyContainerPtr, DefaultContainerPtr) == EVisibility::Visible || GetPropertyResetVisibility(PropertyV, PropertyContainerPtr, DefaultContainerPtr) == EVisibility::Visible; return bIsVisible ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, PropertyU, PropertyV, PropertyContainerPtr, DefaultContainerPtr]() { OnPropertyResetToDefaultClicked(PropertyU, PropertyContainerPtr, DefaultContainerPtr); OnPropertyResetToDefaultClicked(PropertyV, PropertyContainerPtr, DefaultContainerPtr); return FReply::Handled(); }) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492776"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 642 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90302
```

Лямбда AST · строки 642–648

```
641 Захват лямбды — [this, PropertyU, PropertyV, PropertyContainerPtr]
643 Возвращает FVector2f ( GetFloatPropertyValue(PropertyU, PropertyContainerPtr).GetValue(), GetFloatPropertyValue(PropertyV, PropertyContainerPtr).GetValue() )
```

<a id="sym-492777"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 650 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90402(const FVector2f& InUV, bool bIsDragging)
```

Лямбда AST · строки 650–655

```
649 Захват лямбды — [this, PropertyU, PropertyV, PropertyContainerPtr]
651 Вызывает OnPreEditChangeProperty(PropertyU)
652 Вызывает OnPreEditChangeProperty(PropertyV)
653 Вызывает OnFloatPropertyValueChanged(InUV.X, bIsDragging, PropertyU, PropertyContainerPtr)
654 Вызывает OnFloatPropertyValueChanged(InUV.Y, bIsDragging, PropertyV, PropertyContainerPtr)
```

<a id="sym-492778"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 675 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90502()
```

Лямбда AST · строки 675–681

```
674 Захват лямбды — [this, PropertyU, PropertyV, PropertyContainerPtr, DefaultContainerPtr]
676 Объявляет — const bool bIsVisible = GetPropertyResetVisibility(PropertyU, PropertyContainerPtr, DefaultContainerPtr) == EVisibility::Visible || GetPropertyResetVisibility(PropertyV, PropertyContainerPtr, DefaultContainerPtr) == EVisibility::Visible;
680 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-492779"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 686 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget::__anon3eef26e90602()
```

Лямбда AST · строки 686–691

```
685 Захват лямбды — [this, PropertyU, PropertyV, PropertyContainerPtr, DefaultContainerPtr]
687 Вызывает OnPropertyResetToDefaultClicked(PropertyU, PropertyContainerPtr, DefaultContainerPtr)
688 Вызывает OnPropertyResetToDefaultClicked(PropertyV, PropertyContainerPtr, DefaultContainerPtr)
690 Возвращает FReply::Handled()
```

<a id="sym-492780"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyDefaultWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 711 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyDefaultWidget(const FText & LabelText,FProperty * Property,UObject * PropertyContainerObject,FNotifyHook * NotifyHook)
```

AST · строки 711–784

```
713 Если (!Property || !PropertyContainerObject)
715   Возвращает SNullWidget::NullWidget
718 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
719 Объявляет — FSinglePropertyParams PropertyParams;
720 Записывает в PropertyParams.NamePlacement значение EPropertyNamePlacement::Hidden
721 Записывает в PropertyParams.bHideResetToDefault значение true
722 Записывает в PropertyParams.NotifyHook значение NotifyHook
724 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = PropertyEditorModule.CreateSingleProperty(PropertyContainerObject, Property->NamePrivate, PropertyParams);
725 Если (!PropertyView.IsValid())
727   Возвращает SNullWidget::NullWidget
730 Объявляет — using namespace UE::MetaHuman::Private;
732 Возвращает SNew(SVerticalBox) .ToolTipText(Property->GetToolTipText()) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] // Single Property view section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(DefaultPropertyWidgetWidth) [ PropertyView.ToSharedRef() ] ] // Reset to default button section + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(Property, PropertyContainerObject, PropertyContainerObject->GetClass()->GetDefaultObject()) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492781"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyResetButton

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 786 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyResetButton(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

AST · строки 786–807

```
788 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .Visibility(this, &SMetaHumanCharacterEditorToolView::GetPropertyResetVisibility, Property, PropertyContainerPtr, DefaultContainerPtr) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SMetaHumanCharacterEditorToolView::OnPropertyResetToDefaultClicked, Property, PropertyContainerPtr, DefaultContainerPtr) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-492782"></a>

## SMetaHumanCharacterEditorToolView::IsPropertyCheckBoxChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 809 · function

```
ECheckBoxState SMetaHumanCharacterEditorToolView::IsPropertyCheckBoxChecked(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 809–818

```
811 Если (Property && PropertyContainerPtr)
813   Объявляет — const bool bIsChecked = GetBoolPropertyValue(Property, PropertyContainerPtr);
814   Возвращает bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
817 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-492783"></a>

## SMetaHumanCharacterEditorToolView::OnPropertyCheckStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 820 · function

```
void SMetaHumanCharacterEditorToolView::OnPropertyCheckStateChanged(ECheckBoxState CheckState,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 820–827

```
822 Объявляет — const bool bIsChecked = CheckState == ECheckBoxState::Checked;
823 Если (Property && PropertyContainerPtr)
825   Вызывает OnBoolPropertyValueChanged(bIsChecked, Property, PropertyContainerPtr)
```

<a id="sym-492784"></a>

## SMetaHumanCharacterEditorToolView::OnColorBlockMouseButtonDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 829 · function

```
FReply SMetaHumanCharacterEditorToolView::OnColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FProperty * Property,void * PropertyContainerPtr,const FString Label)
```

AST · строки 829–851

```
831 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
833   Возвращает FReply::Unhandled()
836 Объявляет — FColorPickerArgs Args;
837 Записывает в Args.bIsModal значение false
838 Записывает в Args.bOnlyRefreshOnMouseUp значение false
839 Записывает в Args.bOnlyRefreshOnOk значение false
840 Записывает в Args.bUseAlpha значение true
841 Записывает в Args.bOpenAsMenu значение true
842 Записывает в Args.InitialColor значение GetColorPropertyValue(Property, PropertyContainerPtr)
843 Записывает в Args.OnInteractivePickBegin значение FSimpleDelegate::CreateSP(this, &SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty, Property, Label)
844 Записывает в Args.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SMetaHumanCharacterEditorToolView::OnColorPropertyValueChanged, /* bIsInteractive */ true, Property, PropertyContainerPtr)
845 Записывает в Args.OnInteractivePickEnd значение FSimpleDelegate::CreateSP(this, &SMetaHumanCharacterEditorToolView::OnPostEditChangeProperty, Property, /* bIsInteractive */ false)
846 Записывает в Args.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SMetaHumanCharacterEditorToolView::OnColorPropertyValueChanged, /* bIsInteractive */ false, Property, PropertyContainerPtr)
848 Вызывает OpenColorPicker(Args)
850 Возвращает FReply::Handled()
```

<a id="sym-492785"></a>

## SMetaHumanCharacterEditorToolView::GetIntPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 853 · function

```
TOptional<int32> SMetaHumanCharacterEditorToolView::GetIntPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 853–864

```
855 Объявляет — TOptional<int32> PropertyValue;
856 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
857 Если (NumericProperty && PropertyContainerPtr)
859   Объявляет — const int32* PropertyValuePtr = NumericProperty->ContainerPtrToValuePtr<int32>(PropertyContainerPtr);
860   Записывает в PropertyValue значение NumericProperty->GetSignedIntPropertyValue(PropertyValuePtr)
863 Возвращает PropertyValue
```

<a id="sym-492786"></a>

## SMetaHumanCharacterEditorToolView::GetIntPropertyMinValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 866 · function

```
TOptional<int32> SMetaHumanCharacterEditorToolView::GetIntPropertyMinValue(FProperty * Property) const
```

AST · строки 866–878

```
868 Объявляет — const FName Key = TEXT("UIMin");
870 Объявляет — TOptional<int32> PropertyMinValue;
871 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
872 Если (NumericProperty && NumericProperty->HasMetaData(Key))
874   Записывает в PropertyMinValue значение NumericProperty->GetIntMetaData(Key)
877 Возвращает PropertyMinValue
```

<a id="sym-492787"></a>

## SMetaHumanCharacterEditorToolView::GetIntPropertyMaxValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 880 · function

```
TOptional<int32> SMetaHumanCharacterEditorToolView::GetIntPropertyMaxValue(FProperty * Property) const
```

AST · строки 880–892

```
882 Объявляет — const FName Key = TEXT("UIMax");
884 Объявляет — TOptional<int32> PropertyMaxValue;
885 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
886 Если (NumericProperty && NumericProperty->HasMetaData(Key))
888   Записывает в PropertyMaxValue значение NumericProperty->GetIntMetaData(Key)
891 Возвращает PropertyMaxValue
```

<a id="sym-492788"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 894 · function

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 894–905

```
896 Объявляет — TOptional<float> PropertyValue;
897 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
898 Если (NumericProperty && PropertyContainerPtr)
900   Объявляет — const float* PropertyValuePtr = NumericProperty->ContainerPtrToValuePtr<float>(PropertyContainerPtr);
901   Записывает в PropertyValue значение NumericProperty->GetFloatingPointPropertyValue(PropertyValuePtr)
904 Возвращает PropertyValue
```

<a id="sym-492789"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyValueNormalized

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 907 · function

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyValueNormalized(FProperty * InProperty,void * InPropertyContainerPtr,float InMinValue,float InMaxValue) const
```

AST · строки 907–915

```
909 Объявляет — TOptional<float> PropertyValue = GetFloatPropertyValue(InProperty, InPropertyContainerPtr);
910 Если (PropertyValue.IsSet())
912   Возвращает (PropertyValue.GetValue() - InMinValue) / (InMaxValue - InMinValue)
914 Возвращает PropertyValue
```

<a id="sym-492790"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyMinValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 917 · function

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyMinValue(FProperty * Property) const
```

AST · строки 917–928

```
919 Объявляет — TOptional<float> PropertyMinValue;
920 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
921 Если (NumericProperty)
923   Объявляет — const FString& MinValueAsString = Property->GetMetaData(TEXT("UIMin"));
924   Записывает в PropertyMinValue значение FCString::Atof(*MinValueAsString)
927 Возвращает PropertyMinValue
```

<a id="sym-492791"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyMaxValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 930 · function

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyMaxValue(FProperty * Property) const
```

AST · строки 930–941

```
932 Объявляет — TOptional<float> PropertyMaxValue;
933 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
934 Если (NumericProperty)
936   Объявляет — const FString& MaxValueAsString = Property->GetMetaData(TEXT("UIMax"));
937   Записывает в PropertyMaxValue значение FCString::Atof(*MaxValueAsString)
940 Возвращает PropertyMaxValue
```

<a id="sym-492792"></a>

## SMetaHumanCharacterEditorToolView::GetBoolPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 943 · function

```
bool SMetaHumanCharacterEditorToolView::GetBoolPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 943–953

```
945 Объявляет — bool PropertyValue = false;
946 Объявляет — const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
947 Если (BoolProperty && PropertyContainerPtr)
949   Записывает в PropertyValue значение BoolProperty->GetPropertyValue_InContainer(PropertyContainerPtr)
952 Возвращает PropertyValue
```

<a id="sym-492793"></a>

## SMetaHumanCharacterEditorToolView::GetColorPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 955 · function

```
FLinearColor SMetaHumanCharacterEditorToolView::GetColorPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 955–966

```
957 Объявляет — FLinearColor PropertyValue = FLinearColor::White;
958 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
959 Если (StructProperty && StructProperty->Struct->GetFName() == NAME_LinearColor && PropertyContainerPtr)
961   Объявляет — const FLinearColor* ColorPtr = StructProperty->ContainerPtrToValuePtr<FLinearColor>(PropertyContainerPtr);
962   Записывает в PropertyValue значение ColorPtr ? *ColorPtr : FLinearColor::White
965 Возвращает PropertyValue
```

<a id="sym-492794"></a>

## SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 968 · function

```
void SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty(FProperty * Property,const FString Label)
```

AST · строки 968–984

```
970 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
971 Если (!ToolProperties || !Property)
973   Завершает вызов без значения
976 Если (!PropertyChangeTransaction.IsValid())
978   Объявляет — const FString PropertyName = Label.IsEmpty() ? Property->GetName() : Label;
979   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("ToolPropertyChangeTransaction", "Edit {0}"), FText::FromString(PropertyName));
980   Записывает в PropertyChangeTransaction значение MakeUnique<FScopedTransaction>(TransactionText)
983 Вызывает ToolProperties->PreEditChange(Property)
```

<a id="sym-492795"></a>

## SMetaHumanCharacterEditorToolView::OnPostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 986 · function

```
void SMetaHumanCharacterEditorToolView::OnPostEditChangeProperty(FProperty * Property,bool bIsInteractive)
```

AST · строки 986–1002

```
988 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
989 Если (!ToolProperties || !Property)
991   Завершает вызов без значения
994 Объявляет — const EPropertyChangeType::Type PropertyFlags = bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet;
995 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, PropertyFlags);
996 Вызывает ToolProperties->PostEditChangeProperty(PropertyChangedEvent)
998 Если (!bIsInteractive && PropertyChangeTransaction.IsValid() && PropertyChangeTransaction->IsOutstanding())
1000   Вызывает PropertyChangeTransaction.Reset()
```

<a id="sym-492796"></a>

## SMetaHumanCharacterEditorToolView::OnIntPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1004 · function

```
void SMetaHumanCharacterEditorToolView::OnIntPropertyValueChanged(int32 Value,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1004–1033

```
1006 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
1007 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
1008 Если (ToolProperties && NumericProperty && PropertyContainerPtr)
1010   Если (bIsInteractive && !PropertyChangeTransaction.IsValid())
1012     Вызывает OnPreEditChangeProperty(Property, Property->GetName())
1015   Объявляет — const TOptional<int32> MinValue = GetIntPropertyMinValue(Property);
1016   Объявляет — const TOptional<int32> MaxValue = GetIntPropertyMaxValue(Property);
1018   Если (MinValue.IsSet())
1020     Записывает в Value значение FMath::Max(Value, MinValue.GetValue())
1023   Если (MaxValue.IsSet())
1025     Записывает в Value значение FMath::Min(Value, MaxValue.GetValue())
1028   Объявляет — int32* PropertyValuePtr = NumericProperty->ContainerPtrToValuePtr<int32>(PropertyContainerPtr);
1029   Вызывает NumericProperty->SetIntPropertyValue(PropertyValuePtr, static_cast<int64>(Value))
1031   Вызывает OnPostEditChangeProperty(Property, bIsInteractive)
```

<a id="sym-492797"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1035 · function

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyValueChanged(const float Value,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1035–1067

```
1037 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
1038 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
1039 Если (ToolProperties && NumericProperty && PropertyContainerPtr)
1041   Если (bIsInteractive && !PropertyChangeTransaction.IsValid())
1043     Вызывает OnPreEditChangeProperty(Property, Property->GetName())
1046   Объявляет — const TOptional<float> MinValue = GetFloatPropertyMinValue(Property);
1047   Объявляет — const TOptional<float> MaxValue = GetFloatPropertyMaxValue(Property);
1048   Объявляет — float ClampedValue = Value;
1049   Если (MinValue.IsSet() && MaxValue.IsSet())
1051     Записывает в ClampedValue значение FMath::Clamp(Value, MinValue.GetValue(), MaxValue.GetValue())
1053   Иначе
1053     Если (MinValue.IsSet())
1055       Записывает в ClampedValue значение FMath::Max(Value, MinValue.GetValue())
1057     Иначе
1057       Если (MaxValue.IsSet())
1059         Записывает в ClampedValue значение FMath::Min(Value, MaxValue.GetValue())
1062   Объявляет — float* PropertyValuePtr = NumericProperty->ContainerPtrToValuePtr<float>(PropertyContainerPtr);
1063   Вызывает NumericProperty->SetFloatingPointPropertyValue(PropertyValuePtr, ClampedValue)
1065   Вызывает OnPostEditChangeProperty(Property, bIsInteractive)
```

<a id="sym-492798"></a>

## SMetaHumanCharacterEditorToolView::OnIntPropertyValueCommitted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1069 · function

```
void SMetaHumanCharacterEditorToolView::OnIntPropertyValueCommitted(int32 Value,ETextCommit::Type Type,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1069–1073

```
1071 Объявляет — const bool bIsInteractive = false;
1072 Вызывает OnIntPropertyValueChanged(Value, bIsInteractive, Property, PropertyContainerPtr)
```

<a id="sym-492799"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1075 · function

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueChanged(float Value,float InMinValue,float InMaxValue,bool bIsInteractive,FProperty * InProperty,void * InPropertyContainerPtr)
```

AST · строки 1075–1088

```
1077 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
1078 Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty);
1079 Если (ToolProperties && NumericProperty && InPropertyContainerPtr)
1081   Объявляет — const float ActualValue = FMath::Lerp(InMinValue, InMaxValue, Value);
1083   Объявляет — float* PropertyValuePtr = NumericProperty->ContainerPtrToValuePtr<float>(InPropertyContainerPtr);
1084   Вызывает NumericProperty->SetFloatingPointPropertyValue(PropertyValuePtr, ActualValue)
1086   Вызывает OnPostEditChangeProperty(InProperty, bIsInteractive)
```

<a id="sym-492800"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyValueCommited

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1090 · function

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyValueCommited(const float Value,ETextCommit::Type Type,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1090–1094

```
1092 Объявляет — const bool bIsInteractive = false;
1093 Вызывает OnFloatPropertyValueChanged(Value, bIsInteractive, Property, PropertyContainerPtr)
```

<a id="sym-492801"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueCommited

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1096 · function

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueCommited(float InValue,ETextCommit::Type InType,float InMinValue,float InMaxValue,FProperty * InProperty,void * InPropertyContainerPtr)
```

AST · строки 1096–1100

```
1098 Объявляет — const bool bIsInteractive = false;
1099 Вызывает OnFloatPropertyNormalizedValueChanged(InValue, InMinValue, InMaxValue, bIsInteractive, InProperty, InPropertyContainerPtr)
```

<a id="sym-492802"></a>

## SMetaHumanCharacterEditorToolView::OnBoolPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1102 · function

```
void SMetaHumanCharacterEditorToolView::OnBoolPropertyValueChanged(const bool Value,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1102–1119

```
1104 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
1105 Объявляет — const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
1106 Если (ToolProperties && BoolProperty && PropertyContainerPtr)
1108   Объявляет — FString PropertyName = Property->GetName();
1109   Вызывает PropertyName.RemoveFromStart(TEXT("b"))
1110   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("ToolBoolPropertyChangeTransaction", "Edit {0}"), FText::FromString(PropertyName));
1111   Объявляет — const FScopedTransaction OnEnumPropertyChangedTransaction = FScopedTransaction(TransactionText);
1112   Вызывает ToolProperties->PreEditChange(Property)
1114   Вызывает BoolProperty->SetPropertyValue_InContainer(PropertyContainerPtr, Value)
1116   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1117   Вызывает ToolProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-492803"></a>

## SMetaHumanCharacterEditorToolView::OnEnumPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1121 · function

```
void SMetaHumanCharacterEditorToolView::OnEnumPropertyValueChanged(uint8 Value,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1121–1137

```
1123 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
1124 Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
1125 Если (ToolProperties && EnumProperty && PropertyContainerPtr)
1127   Объявляет — const FText TransactionText = FText::Format(LOCTEXT("ToolEnumPropertyChangeTransaction", "Edit {0}"), FText::FromString(Property->GetName()));
1128   Объявляет — const FScopedTransaction OnEnumPropertyChangedTransaction = FScopedTransaction(TransactionText);
1129   Вызывает ToolProperties->PreEditChange(Property)
1131   Объявляет — int64* PropertyValuePtr = EnumProperty->ContainerPtrToValuePtr<int64>(PropertyContainerPtr);
1132   Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(PropertyValuePtr, static_cast<int64>(Value))
1134   Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1135   Вызывает ToolProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-492804"></a>

## SMetaHumanCharacterEditorToolView::OnColorPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1139 · function

```
void SMetaHumanCharacterEditorToolView::OnColorPropertyValueChanged(FLinearColor Color,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

AST · строки 1139–1160

```
1141 Объявляет — UInteractiveToolPropertySet* ToolProperties = GetToolProperties();
1142 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
1143 Если (!ToolProperties || !StructProperty || !PropertyContainerPtr)
1145   Завершает вызов без значения
1148 Если (StructProperty->Struct->GetFName() != NAME_LinearColor)
1150   Завершает вызов без значения
1153 Объявляет — FLinearColor* ColorPtr = StructProperty->ContainerPtrToValuePtr<FLinearColor>(PropertyContainerPtr);
1154 Если (ColorPtr)
1156   Записывает в *ColorPtr значение Color
1158   Вызывает OnPostEditChangeProperty(Property, bIsInteractive)
```

<a id="sym-492805"></a>

## SMetaHumanCharacterEditorToolView::OnPropertyResetToDefaultClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1162 · function

```
FReply SMetaHumanCharacterEditorToolView::OnPropertyResetToDefaultClicked(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

AST · строки 1162–1172

```
1164 Если (Property && PropertyContainerPtr && DefaultContainerPtr)
1166   Вызывает OnPreEditChangeProperty(Property, Property->GetName())
1167   Вызывает Property->CopyCompleteValue_InContainer(PropertyContainerPtr, DefaultContainerPtr)
1168   Вызывает OnPostEditChangeProperty(Property, /* bIsInteractive */ false)
1171 Возвращает FReply::Handled()
```

<a id="sym-492806"></a>

## SMetaHumanCharacterEditorToolView::GetPropertyResetVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1174 · function

```
EVisibility SMetaHumanCharacterEditorToolView::GetPropertyResetVisibility(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr) const
```

AST · строки 1174–1183

```
1176 Объявляет — bool bIsVisible = false;
1177 Если (Property && PropertyContainerPtr && DefaultContainerPtr)
1179   Записывает в bIsVisible значение !Property->Identical_InContainer(PropertyContainerPtr, DefaultContainerPtr, 0, 0)
1182 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-492807"></a>

## SMetaHumanCharacterEditorToolView::GetPropertyVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1185 · function

```
EVisibility SMetaHumanCharacterEditorToolView::GetPropertyVisibility(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 1185–1188

```
1187 Возвращает EVisibility::Visible
```

<a id="sym-492808"></a>

## SMetaHumanCharacterEditorToolView::IsPropertyEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1190 · function

```
bool SMetaHumanCharacterEditorToolView::IsPropertyEnabled(FProperty * Property,void * PropertyContainerPtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1190–1193

```
1192 Возвращает true
```

<a id="sym-492809"></a>

## SMetaHumanCharacterEditorToolView::CancelOutstandingTransaction

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.cpp, строка 1195 · function

```
void SMetaHumanCharacterEditorToolView::CancelOutstandingTransaction()
```

AST · строки 1195–1202

```
1197 Если (PropertyChangeTransaction.IsValid() && PropertyChangeTransaction->IsOutstanding())
1199   Вызывает PropertyChangeTransaction->Cancel()
1200   Вызывает PropertyChangeTransaction.Reset()
```

<a id="sym-492810"></a>

## SMetaHumanCharacterEditorToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 33 · function

```
SMetaHumanCharacterEditorToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorToolView)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-492811"></a>

## SMetaHumanCharacterEditorToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 36 · prototype

```
SMetaHumanCharacterEditorToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492812"></a>

## SMetaHumanCharacterEditorToolView::GetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 42 · prototype

```
float SMetaHumanCharacterEditorToolView::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492762)

Комментарий исходника

```
Gets the current scroll offset of the view.
```

<a id="sym-492813"></a>

## SMetaHumanCharacterEditorToolView::SetScrollOffset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 45 · prototype

```
void SMetaHumanCharacterEditorToolView::SetScrollOffset(float NewScrollOffset)
```

[Разбор связанной реализации](symbols-0493.md#sym-492763)

Комментарий исходника

```
Sets the scroll offset of the view.
```

<a id="sym-492814"></a>

## SMetaHumanCharacterEditorToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 48 · prototype

```
const FName & SMetaHumanCharacterEditorToolView::GetToolViewNameID() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492764)

Комментарий исходника

```
Gets the name identifier of the view.
```

<a id="sym-492815"></a>

## SMetaHumanCharacterEditorToolView::OnFocusChanging

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 51 · prototype

```
void SMetaHumanCharacterEditorToolView::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0493.md#sym-492765)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-492816"></a>

## SMetaHumanCharacterEditorToolView::GetTool

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 56 · function

```
UInteractiveTool * SMetaHumanCharacterEditorToolView::GetTool() const
```

Возвращает результат Tool.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает Tool.Get()
```

<a id="sym-492817"></a>

## SMetaHumanCharacterEditorToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 59 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorToolView::GetToolProperties() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-492818"></a>

## SMetaHumanCharacterEditorToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 62 · prototype

```
void SMetaHumanCharacterEditorToolView::MakeToolView()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-492819"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntry

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 67 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntry(FProperty * InProperty,void * PropertyContainerPtr,const FString & InLabelOverride=TEXT (""),const int32 FractionalDigits=2)
```

[Разбор связанной реализации](symbols-0493.md#sym-492766)

Комментарий исходника

```
Creates a numeric entry widget for the given Numeric Property, if valid.
```

<a id="sym-492820"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntryNormalized

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 70 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyNumericEntryNormalized(FProperty * InProperty,void * InPropertyContainerPtr,float InMinValue,float InMaxValue,const FText & InLabelOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0493.md#sym-492767)

Комментарий исходника

```
Creates a numeric entry widget for the given Numeric Property that displays the normalized range [InMinValue, InMaxValue]
```

<a id="sym-492821"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 73 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidget(const FText & LabelText,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr,const int32 FractionalDigits=2)
```

[Разбор связанной реализации](symbols-0493.md#sym-492768)

Комментарий исходника

```
Creates a spin box widget for the given Numeric Property, if valid.
```

<a id="sym-492822"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidgetNormalized

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 76 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertySpinBoxWidgetNormalized(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr,float InMinValue=-1.0f,float InMaxValue=-1.0f,const FText & InLabelOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0493.md#sym-492769)

Комментарий исходника

```
Creates a spin box widget for the given Numeric Property showing the normalized value in the UI. When the value changes the value is converted to the range [InMinValue, InMaxValue] for storage
```

<a id="sym-492823"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyCheckBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 79 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyCheckBoxWidget(const FText & LabelText,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492770)

Комментарий исходника

```
Creates a check box widget for the given Bool Property, if valid.
```

<a id="sym-492824"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyComboBoxWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 83 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyComboBoxWidget(const FText & LabelText,TEnum SelectedItem,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

AST · строки 83–145

```
85 Если (!Property || !PropertyContainerPtr)
87   Возвращает SNullWidget::NullWidget
90 Возвращает SNew(SVerticalBox) .ToolTipText(Property->GetToolTipText()) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MinWidth(140.f) .Padding(10.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(2.f) .Padding(50.f, 2.f, 4.f, 2.f) [ SNew(SBox) .WidthOverride(120.f) [ SNew(SMetaHumanCharacterEditorComboBox<TEnum>) .CurrentValue_Lambda([this, Property, PropertyContainerPtr]() { return GetEnumPropertyValue<TEnum>(Property, PropertyContainerPtr); }) .OnSelectionChanged(this, &SMetaHumanCharacterEditorToolView::OnEnumPropertyValueChanged, Property, PropertyContainerPtr) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ CreatePropertyResetButton(Property, PropertyContainerPtr, DefaultContainerPtr) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) ]
```

<a id="sym-492825"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyComboBoxWidget::__anon5f0781ce0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 123 · function

```
SMetaHumanCharacterEditorToolView::CreatePropertyComboBoxWidget::__anon5f0781ce0102()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this, Property, PropertyContainerPtr]
124 Возвращает GetEnumPropertyValue<TEnum>(Property, PropertyContainerPtr)
```

<a id="sym-492826"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyColorPickerWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 148 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyColorPickerWidget(const FText & LabelText,FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492771)

Комментарий исходника

```
Creates a color picker widget for the given Color Property, if valid.
```

<a id="sym-492827"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 151 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyPalettePickerWidget(FProperty * ColorProperty,FProperty * ColorIndexProperty,void * PropertyContainerPtr,const void * DefaultContainerPtr,int32 NumPaletteColumns,int32 NumPaletteRows,const FText & LabelText,const FLinearColor & DefaultColor=FLinearColor::Transparent,UTexture2D * CustomPickerTexture=nullptr,const FText & ULabelOverride=FText::GetEmpty (),const FText & VLabelOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0493.md#sym-492772)

Комментарий исходника

```
Creates a color palette picker widget for the given Color Property, if valid.
```

<a id="sym-492828"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 164 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyUVColorPickerWidget(FProperty * PropertyU,FProperty * PropertyV,void * PropertyContainerPtr,const void * DefaultContainerPtr,const FText & ColorPickerLabel,TNotNull<UTexture2D * > InColorPickerTexture,const FText & ULabelOverride=FText::GetEmpty (),const FText & VLabelOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0493.md#sym-492775)

Комментарий исходника

```
Creates a color picker widget using the two properties that represent the UV values to sample a texture
```

<a id="sym-492829"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyDefaultWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 175 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyDefaultWidget(const FText & LabelText,FProperty * Property,UObject * PropertyContainerObject,FNotifyHook * NotifyHook=nullptr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492780)

Комментарий исходника

```
Creates the default widget for the given Property, if valid.
```

<a id="sym-492830"></a>

## SMetaHumanCharacterEditorToolView::CreatePropertyResetButton

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 178 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorToolView::CreatePropertyResetButton(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492781)

Комментарий исходника

```
Creates a reset to default button for the given Property, if valid.
```

<a id="sym-492831"></a>

## SMetaHumanCharacterEditorToolView::IsPropertyCheckBoxChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 181 · prototype

```
ECheckBoxState SMetaHumanCharacterEditorToolView::IsPropertyCheckBoxChecked(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492782)

Комментарий исходника

```
Gets the check box state according to the given Bool Property, if valid.
```

<a id="sym-492832"></a>

## SMetaHumanCharacterEditorToolView::OnPropertyCheckStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 184 · prototype

```
void SMetaHumanCharacterEditorToolView::OnPropertyCheckStateChanged(ECheckBoxState CheckState,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492783)

Комментарий исходника

```
Called when the check box state changes according to the given Bool Property, if valid.
```

<a id="sym-492833"></a>

## SMetaHumanCharacterEditorToolView::OnColorBlockMouseButtonDown

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 187 · prototype

```
FReply SMetaHumanCharacterEditorToolView::OnColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FProperty * Property,void * PropertyContainerPtr,const FString Label=TEXT (""))
```

[Разбор связанной реализации](symbols-0493.md#sym-492784)

Комментарий исходника

```
Called when the mouse button is pressed on the color block of a given Color Property, if valid.
```

<a id="sym-492834"></a>

## SMetaHumanCharacterEditorToolView::GetIntPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 190 · prototype

```
TOptional<int32> SMetaHumanCharacterEditorToolView::GetIntPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492785)

Комментарий исходника

```
Gets the value of the given Numeric Property as an integer, if valid.
```

<a id="sym-492835"></a>

## SMetaHumanCharacterEditorToolView::GetIntPropertyMinValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 193 · prototype

```
TOptional<int32> SMetaHumanCharacterEditorToolView::GetIntPropertyMinValue(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492786)

Комментарий исходника

```
Gets the min value of the given Numeric Property as an integer, if valid.
```

<a id="sym-492836"></a>

## SMetaHumanCharacterEditorToolView::GetIntPropertyMaxValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 196 · prototype

```
TOptional<int32> SMetaHumanCharacterEditorToolView::GetIntPropertyMaxValue(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492787)

Комментарий исходника

```
Gets the max value of the given Numeric Property as an integer, if valid.
```

<a id="sym-492837"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 199 · prototype

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492788)

Комментарий исходника

```
Gets the value of the given Numeric Property as a float, if valid.
```

<a id="sym-492838"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyValueNormalized

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 202 · prototype

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyValueNormalized(FProperty * InProperty,void * InPropertyContainerPtr,float InMinValue,float InMaxValue) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492789)

Комментарий исходника

```
Gets the value of the given Numeric Property as a normalized float
```

<a id="sym-492839"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyMinValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 205 · prototype

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyMinValue(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492790)

Комментарий исходника

```
Gets the min value of the given Numeric Property as a float, if valid.
```

<a id="sym-492840"></a>

## SMetaHumanCharacterEditorToolView::GetFloatPropertyMaxValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 208 · prototype

```
TOptional<float> SMetaHumanCharacterEditorToolView::GetFloatPropertyMaxValue(FProperty * Property) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492791)

Комментарий исходника

```
Gets the max value of the given Numeric Property as a float, if valid.
```

<a id="sym-492841"></a>

## SMetaHumanCharacterEditorToolView::GetBoolPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 211 · prototype

```
bool SMetaHumanCharacterEditorToolView::GetBoolPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492792)

Комментарий исходника

```
Gets the value of the given Bool Property, if valid.
```

<a id="sym-492842"></a>

## SMetaHumanCharacterEditorToolView::GetEnumPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 215 · function

```
TEnum SMetaHumanCharacterEditorToolView::GetEnumPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

AST · строки 215–235

```
217 Операция — static_assert(std::is_enum_v<TEnum>, "TEnum must be an enum type");
218 Операция — using UnderT = std::underlying_type_t<TEnum>;
220 Объявляет — uint64 PropertyValue = 0;
222 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
224   Объявляет — const FNumericProperty* UnderlyingProp = EnumProperty->GetUnderlyingProperty();
225   Объявляет — const void* ValuePtr = EnumProperty->ContainerPtrToValuePtr<void>(PropertyContainerPtr);
226   Записывает в PropertyValue значение UnderlyingProp->GetUnsignedIntPropertyValue(ValuePtr)
228 Иначе
228   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
230     Объявляет — const void* ValuePtr = ByteProperty->ContainerPtrToValuePtr<void>(PropertyContainerPtr);
231     Записывает в PropertyValue значение ByteProperty->GetPropertyValue(ValuePtr)
234 Возвращает static_cast<TEnum>(static_cast<UnderT>(PropertyValue))
```

<a id="sym-492843"></a>

## SMetaHumanCharacterEditorToolView::GetColorPropertyValue

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 238 · prototype

```
FLinearColor SMetaHumanCharacterEditorToolView::GetColorPropertyValue(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492793)

Комментарий исходника

```
Gets the value of the given Color Property, if valid.
```

<a id="sym-492844"></a>

## SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 241 · prototype

```
void SMetaHumanCharacterEditorToolView::OnPreEditChangeProperty(FProperty * Property,const FString Label=TEXT (""))
```

[Разбор связанной реализации](symbols-0493.md#sym-492794)

Комментарий исходника

```
Called before the value of a Property gets changed.
```

<a id="sym-492845"></a>

## SMetaHumanCharacterEditorToolView::OnPostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 244 · prototype

```
void SMetaHumanCharacterEditorToolView::OnPostEditChangeProperty(FProperty * Property,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0493.md#sym-492795)

Комментарий исходника

```
Called after the value of a Property has been changed.
```

<a id="sym-492846"></a>

## SMetaHumanCharacterEditorToolView::OnIntPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 247 · prototype

```
void SMetaHumanCharacterEditorToolView::OnIntPropertyValueChanged(int32 Value,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492796)

Комментарий исходника

```
Called when the value of a Numeric Property is changed, if valid.
```

<a id="sym-492847"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 250 · prototype

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyValueChanged(const float Value,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492797)

Комментарий исходника

```
Called when the value of a Numeric Property is changed, if valid.
```

<a id="sym-492848"></a>

## SMetaHumanCharacterEditorToolView::OnIntPropertyValueCommitted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 253 · prototype

```
void SMetaHumanCharacterEditorToolView::OnIntPropertyValueCommitted(int32 Value,ETextCommit::Type Type,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492798)

Комментарий исходника

```
Called when the value of the Numeric Property is committed
```

<a id="sym-492849"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 256 · prototype

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueChanged(float Value,float InMinValue,float InMaxValue,bool bIsInteractive,FProperty * InProperty,void * InPropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492799)

Комментарий исходника

```
called when the value of a Normalized Numeric Property is changed
```

<a id="sym-492850"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyValueCommited

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 259 · prototype

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyValueCommited(const float Value,ETextCommit::Type Type,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492800)

Комментарий исходника

```
Called when the value of a Numeric Property is committed, if valid.
```

<a id="sym-492851"></a>

## SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueCommited

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 262 · prototype

```
void SMetaHumanCharacterEditorToolView::OnFloatPropertyNormalizedValueCommited(float InValue,ETextCommit::Type InType,float InMinValue,float InMaxValue,FProperty * InProperty,void * InPropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492801)

Комментарий исходника

```
Called when the value of a Normalized Numeric Property is committed
```

<a id="sym-492852"></a>

## SMetaHumanCharacterEditorToolView::OnBoolPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 265 · prototype

```
void SMetaHumanCharacterEditorToolView::OnBoolPropertyValueChanged(const bool Value,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492802)

Комментарий исходника

```
Called when the value of a Bool Property is changed, if valid.
```

<a id="sym-492853"></a>

## SMetaHumanCharacterEditorToolView::OnEnumPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 268 · prototype

```
void SMetaHumanCharacterEditorToolView::OnEnumPropertyValueChanged(uint8 Value,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492803)

Комментарий исходника

```
Called when the value of an Enum Property is changed, if valid.
```

<a id="sym-492854"></a>

## SMetaHumanCharacterEditorToolView::OnColorPropertyValueChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 271 · prototype

```
void SMetaHumanCharacterEditorToolView::OnColorPropertyValueChanged(FLinearColor Color,bool bIsInteractive,FProperty * Property,void * PropertyContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492804)

Комментарий исходника

```
Called when the value of a Color Property is changed, if valid.
```

<a id="sym-492855"></a>

## SMetaHumanCharacterEditorToolView::OnPropertyResetToDefaultClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 274 · prototype

```
FReply SMetaHumanCharacterEditorToolView::OnPropertyResetToDefaultClicked(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr)
```

[Разбор связанной реализации](symbols-0493.md#sym-492805)

Комментарий исходника

```
Called when the reset to default button is clicked for a property.
```

<a id="sym-492856"></a>

## SMetaHumanCharacterEditorToolView::GetPropertyResetVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 277 · prototype

```
EVisibility SMetaHumanCharacterEditorToolView::GetPropertyResetVisibility(FProperty * Property,void * PropertyContainerPtr,const void * DefaultContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492806)

Комментарий исходника

```
Gets the visibility of the reset to default button for a property.
```

<a id="sym-492857"></a>

## SMetaHumanCharacterEditorToolView::GetPropertyVisibility

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 280 · prototype

```
EVisibility SMetaHumanCharacterEditorToolView::GetPropertyVisibility(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492807)

Комментарий исходника

```
Returns the visibility of a property.
```

<a id="sym-492858"></a>

## SMetaHumanCharacterEditorToolView::IsPropertyEnabled

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 283 · prototype

```
bool SMetaHumanCharacterEditorToolView::IsPropertyEnabled(FProperty * Property,void * PropertyContainerPtr) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492808)

Комментарий исходника

```
Returns whether the property is enabled.
```

<a id="sym-492859"></a>

## SMetaHumanCharacterEditorToolView::CancelOutstandingTransaction

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorToolView.h, строка 286 · prototype

```
void SMetaHumanCharacterEditorToolView::CancelOutstandingTransaction()
```

[Разбор связанной реализации](symbols-0493.md#sym-492809)

Комментарий исходника

```
Cancels any outstanding property change transaction.
```

<a id="sym-492860"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 77 · function

```
SLATE_IMPLEMENT_WIDGET(SMetaHumanCharacterEditorWardrobeToolView)
```

Границы Ctags · строки 77–80

```
79 Пустое тело функции.
```

<a id="sym-492861"></a>

## SMetaHumanCharacterEditorWardrobeToolView::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 82 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::Construct(const FArguments & InArgs,UMetaHumanCharacterEditorWardrobeTool * InTool)
```

AST · строки 82–85

```
84 Вызывает SMetaHumanCharacterEditorToolView::Construct(SMetaHumanCharacterEditorToolView::FArguments(), InTool)
```

<a id="sym-492862"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 87 · function

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsPanelStatus() const
```

AST · строки 87–97

```
89 Объявляет — FMetaHumanCharacterAssetViewsPanelStatus Status;
90 Если (AssetViewsPanel.IsValid())
92   Записывает в Status значение AssetViewsPanel->GetAssetViewsPanelStatus()
95 Записывает в Status.ToolViewName значение GetToolViewNameID()
96 Возвращает Status
```

<a id="sym-492863"></a>

## SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 99 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

AST · строки 99–105

```
101 Если (AssetViewsPanel.IsValid() && Status.ToolViewName == GetToolViewNameID())
103   Вызывает AssetViewsPanel->UpdateAssetViewsPanelStatus(Status)
```

<a id="sym-492864"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 107 · function

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsStatusArray() const
```

AST · строки 107–116

```
109 Объявляет — TArray<FMetaHumanCharacterAssetViewStatus> StatusArray;
110 Если (AssetViewsPanel.IsValid())
112   Записывает в StatusArray значение AssetViewsPanel->GetAssetViewsStatusArray()
115 Возвращает StatusArray
```

<a id="sym-492865"></a>

## SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 118 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

AST · строки 118–124

```
120 Если (AssetViewsPanel.IsValid() && !StatusArray.IsEmpty())
122   Вызывает AssetViewsPanel->UpdateAssetViewsStatus(StatusArray)
```

<a id="sym-492866"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 126 · function

```
const FName & SMetaHumanCharacterEditorWardrobeToolView::GetToolViewNameID() const
```

Границы Ctags · строки 126–129

```
128 Возвращает UE::MetaHuman::Private::WardrobeToolViewNameID
```

<a id="sym-492867"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 131 · function

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorWardrobeToolView::GetToolProperties() const
```

AST · строки 131–135

```
133 Объявляет — const UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
134 Возвращает IsValid(WardrobeTool) ? WardrobeTool->GetWardrobeToolProperties() : nullptr
```

<a id="sym-492868"></a>

## SMetaHumanCharacterEditorWardrobeToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 137 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::MakeToolView()
```

AST · строки 137–164

```
139 Если (ToolViewScrollBox.IsValid())
141   Операция — ToolViewScrollBox->AddSlot() .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateWardrobeToolViewAssetViewsPanelSection() ] ]
155 Если (ToolViewMainBox.IsValid())
157   Операция — ToolViewMainBox->AddSlot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ CreateWardrobeToolViewToolbarSection() ]
```

<a id="sym-492869"></a>

## SMetaHumanCharacterEditorWardrobeToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 166 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 166–169

```
168 Вызывает OnPreEditChangeProperty(PropertyAboutToChange, PropertyAboutToChange->GetName())
```

<a id="sym-492870"></a>

## SMetaHumanCharacterEditorWardrobeToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 171 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 171–175

```
173 Объявляет — const bool bIsInteractive = PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive;
174 Вызывает OnPostEditChangeProperty(PropertyThatChanged, bIsInteractive)
```

<a id="sym-492871"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PostUndo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 177 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::PostUndo(bool bSuccess)
```

AST · строки 177–183

```
179 Если (bSuccess)
181   Вызывает RebuildPreviewCollection()
```

<a id="sym-492872"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PostRedo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 185 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::PostRedo(bool bSuccess)
```

AST · строки 185–191

```
187 Если (bSuccess)
189   Вызывает RebuildPreviewCollection()
```

<a id="sym-492873"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewAssetViewsPanelSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 193 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewAssetViewsPanelSection()
```

AST · строки 193–245

```
195 Объявляет — UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
196 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
197 Объявляет — const UMetaHumanCharacter* Character = WardrobeTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(WardrobeTool->GetTarget()) : nullptr;
198 Если (!IsValid(Character) || !WardrobeToolProperties)
200   Возвращает SNullWidget::NullWidget
203 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
204 Если (!MetaHumanEditorSettings->OnWardrobePathsChanged.IsBoundToObject(this))
206   Вызывает MetaHumanEditorSettings->OnWardrobePathsChanged.AddSP(this, &SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsChanged)
209 Объявляет — const UMetaHumanCollectionEditorPipeline* EditorPipeline = WardrobeToolProperties->Collection->GetEditorPipeline();
210 Объявляет — const UMetaHumanCharacterEditorPipelineSpecification* Specification = EditorPipeline ? &*EditorPipeline->GetSpecification() : nullptr;
211 Объявляет — const TArray<FMetaHumanCharacterAssetsSection> Sections = GetWardrobeAssetViewsSections(Character, Specification);
212 Объявляет — const TSharedRef<SWidget> AssetsViewSectionWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SAssignNew(AssetViewsPanel, SMetaHumanCharacterEditorAssetViewsPanel) .AssetViewSections(this, &SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections, Character, Specification) .VirtualFolderClassesToFilter({ UMetaHumanWardrobeItem::StaticClass() }) .AllowDragging(false) .AllowSlots(true) .AllowMultiSelection(true) .AllowSlotMultiSelection(false) .IsItemAvailable(this, &SMetaHumanCharacterEditorWardrobeToolView::IsItemValid) .IsItemCompatible(this, &SMetaHumanCharacterEditorWardrobeToolView::IsItemCompatible) .IsItemChecked(this, &SMetaHumanCharacterEditorWardrobeToolView::IsItemChecked) .IsItemActive(this, &SMetaHumanCharacterEditorWardrobeToolView::IsItemActive) .OnOverrideSlotName(this, &SMetaHumanCharacterEditorWardrobeToolView::OnOverrideSlotName) .OnOverrideThumbnail(this, &SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush) .OnOverrideThumbnailName(this, &SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailName) .OnProcessDroppedItem(this, &SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem) .OnProcessDroppedFolders(this, &SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders) .OnPopulateAssetViewsItems(this, &SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems) .OnItemActivated(this, &SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolItemActivated) .OnItemDeleted(this, &SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolVirtualItemDeleted) .CanDeleteItem(this, &SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobeToolVirtualItem) .OnFolderDeleted(this, &SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted) .CanDeleteFolder(this, &SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder) .OnHadleVirtualItem(this, &SMetaHumanCharacterEditorWardrobeToolView::OnHandleWardrobeVirtualItem) ];
244 Возвращает AssetsViewSectionWidget
```

<a id="sym-492874"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewToolbarSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 247 · function

```
TSharedRef<SWidget> SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewToolbarSection()
```

AST · строки 247–300

```
249 Вызывает RegisterToolbarCommands()
251 Объявляет — const TSharedRef<FSlimHorizontalUniformToolBarBuilder> ToolbarBuilder = MakeShareable(new FSlimHorizontalUniformToolBarBuilder(CommandList, FMultiBoxCustomization(TEXT("SlimHorizontal"))));
252 Вызывает ToolbarBuilder->SetStyle(&FAppStyle::Get(), "SlimPaletteToolBar")
254 Объявляет — const FMetaHumanCharacterEditorToolCommands& Commands = FMetaHumanCharacterEditorToolCommands::Get();
255 Объявляет — FButtonArgs PrepareAccessoryArgs;
256 Записывает в PrepareAccessoryArgs.CommandList значение CommandList
257 Записывает в PrepareAccessoryArgs.Command значение Commands.PrepareAccessory
258 Вызывает ToolbarBuilder->AddToolBarButton(PrepareAccessoryArgs)
260 Объявляет — FButtonArgs UnprepareAccessoryArgs;
261 Записывает в UnprepareAccessoryArgs.CommandList значение CommandList
262 Записывает в UnprepareAccessoryArgs.Command значение Commands.UnprepareAccessory
263 Вызывает ToolbarBuilder->AddToolBarButton(UnprepareAccessoryArgs)
265 Объявляет — FButtonArgs WearAccessoryArgs;
266 Записывает в WearAccessoryArgs.CommandList значение CommandList
267 Записывает в WearAccessoryArgs.Command значение Commands.WearAcceessory
268 Вызывает ToolbarBuilder->AddToolBarButton(WearAccessoryArgs)
270 Объявляет — FButtonArgs RemoveAccessoryArgs;
271 Записывает в RemoveAccessoryArgs.CommandList значение CommandList
272 Записывает в RemoveAccessoryArgs.Command значение Commands.RemoveAccessory
273 Вызывает ToolbarBuilder->AddToolBarButton(RemoveAccessoryArgs)
275 Объявляет — FButtonArgs AccessoryPropertiesArgs;
276 Записывает в AccessoryPropertiesArgs.CommandList значение CommandList
277 Записывает в AccessoryPropertiesArgs.Command значение Commands.AccessoryProperties
278 Вызывает ToolbarBuilder->AddToolBarButton(AccessoryPropertiesArgs)
280 Объявляет — const TSharedRef<SWidget> ToolbarSectionWidget = SNew(SMetaHumanCharacterEditorToolPanel) .Label(LOCTEXT("WardrobeToolbarSectionLabel", "Accessory")) .Padding(-4.f) .RoundedBorders(false) .Content() [ SNew(SVerticalBox) // Toolbar buttons section + SVerticalBox::Slot() .MinHeight(24.f) .Padding(4.f, 4.f, 4.f, 8.f) .AutoHeight() [ ToolbarBuilder->MakeWidget() ] ];
299 Возвращает ToolbarSectionWidget
```

<a id="sym-492875"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeItemsForCompatibleAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 302 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeItemsForCompatibleAssets(const FMetaHumanCharacterAssetsSection & Section)
```

AST · строки 302–383

```
304 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
305 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
306 Если (!Collection || !IsValid(Collection))
308   Завершает вызов без значения
311 Объявляет — FString LocalFolderPath;
312 Если (!FPackageName::TryConvertGameRelativePackagePathToLocalPath(Section.ContentDirectoryToMonitor.Path, LocalFolderPath))
314   Завершает вызов без значения
317 Если (!IFileManager::Get().DirectoryExists(*LocalFolderPath))
319   Завершает вызов без значения
322 Объявляет — const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline();
323 Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = EditorPipeline ? EditorPipeline->GetSpecification()->SlotEditorData.Find(Section.SlotName) : nullptr;
324 Если (!SlotEditorEntry)
326   Завершает вызов без значения
329 Объявляет — TArray<FAssetData> FoundWardrobeItemAssets;
330 Вызывает FMetaHumanCharacterAssetObserver::Get().GetWardrobeAssets( FName(Section.ContentDirectoryToMonitor.Path), TSet(Section.ClassesToFilter), FoundWardrobeItemAssets)
335 Объявляет — UMetaHumanWardrobeItemFactory* WardrobeItemFactory = NewObject<UMetaHumanWardrobeItemFactory>();
336 Перебор — for (const TSoftClassPtr<UObject>& SupportedType : SlotEditorEntry->SupportedPrincipalAssetTypes)
338   Если (!SupportedType.IsValid())
340     Переходит к следующей итерации — continue;
343   Объявляет — TArray<FAssetData> FoundAssets;
344   Вызывает FMetaHumanCharacterAssetObserver::Get().GetAssets( FName(Section.ContentDirectoryToMonitor.Path), { SupportedType.Get() }, FoundAssets)
349   Перебор — for (const FAssetData& AssetData : FoundAssets)
351     Если (!AssetData.IsValid())
353       Переходит к следующей итерации — continue;
356     Объявляет — const bool bItemAlreadyExists = FoundWardrobeItemAssets.ContainsByPredicate( [AssetData](const FAssetData& ItemData) { const UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(ItemData.GetAsset()); if (WardrobeItem) { return WardrobeItem->PrincipalAsset.ToSoftObjectPath() == AssetData.ToSoftObjectPath(); } return false; });
368     Если (bItemAlreadyExists)
370       Переходит к следующей итерации — continue;
373     Объявляет — FString NewName = FString::Printf(TEXT("WI_%s"), *AssetData.AssetName.ToString());
375     Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
376     Объявляет — UObject* NewWardrobeItemObject = AssetTools.CreateAsset(NewName, Section.ContentDirectoryToMonitor.Path, UMetaHumanWardrobeItem::StaticClass(), WardrobeItemFactory);
377     Если (UMetaHumanWardrobeItem* NewWardrobeItem = Cast<UMetaHumanWardrobeItem>(NewWardrobeItemObject))
379       Записывает в NewWardrobeItem->PrincipalAsset значение AssetData.GetSoftObjectPath()
```

<a id="sym-492876"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeItemsForCompatibleAssets::__anon9e5676ff0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 358 · function

```
SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeItemsForCompatibleAssets::__anon9e5676ff0102(const FAssetData& ItemData)
```

Лямбда AST · строки 358–366

```
357 Захват лямбды — [AssetData]
359 Объявляет — const UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(ItemData.GetAsset());
360 Если (WardrobeItem)
362   Возвращает WardrobeItem->PrincipalAsset.ToSoftObjectPath() == AssetData.ToSoftObjectPath()
365 Возвращает false
```

<a id="sym-492877"></a>

## SMetaHumanCharacterEditorWardrobeToolView::RegisterToolbarCommands

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 385 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::RegisterToolbarCommands()
```

AST · строки 385–419

```
387 Объявляет — const FMetaHumanCharacterEditorToolCommands& Commands = FMetaHumanCharacterEditorToolCommands::Get();
388 Записывает в CommandList значение MakeShareable(new FUICommandList)
390 Вызывает CommandList->MapAction ( Commands.PrepareAccessory, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorWardrobeToolView::OnPrepareAccessory) )
396 Вызывает CommandList->MapAction ( Commands.UnprepareAccessory, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorWardrobeToolView::OnUnprepareAccessory) )
402 Вызывает CommandList->MapAction ( Commands.WearAcceessory, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorWardrobeToolView::OnWearAccessory) )
408 Вызывает CommandList->MapAction ( Commands.RemoveAccessory, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorWardrobeToolView::OnRemoveAccessory) )
414 Вызывает CommandList->MapAction ( Commands.AccessoryProperties, FExecuteAction::CreateSP(this, &SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties) )
```

<a id="sym-492878"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 421 · function

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets(const FName & SlotName) const
```

AST · строки 421–491

```
423 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
425 Объявляет — UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
426 Объявляет — const UMetaHumanCharacter* Character = WardrobeTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(WardrobeTool->GetTarget()) : nullptr;
427 Если (!Character)
429   Возвращает Items
432 Объявляет — const FMetaHumanCharacterWardrobeIndividualAssets* IndividualAssets = Character->WardrobeIndividualAssets.Find(SlotName);
433 Если (!IndividualAssets)
435   Возвращает Items
438 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
439 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
440 Если (!Collection)
442   Возвращает Items
445 Объявляет — const TArray<FMetaHumanCharacterPaletteItem>& PaletteItems = Collection->GetItems();
447 Объявляет — UMetaHumanCharacterValidationContext::FBeginReportParams ReportParams;
448 Записывает в ReportParams.ObjectToValidate значение WardrobeToolProperties->Character
449 Записывает в ReportParams.bSilent значение true
451 Объявляет — UMetaHumanCharacterValidationContext::FScopedReport ScopedValidationReport{ ReportParams };
452 Вызывает Collection->GetMutablePipeline()->GetMutableEditorPipeline()->SetValidationContext(ScopedValidationReport.Context.Get())
454 Перебор — for (TSoftObjectPtr<UMetaHumanWardrobeItem> Item : IndividualAssets->Items)
456   Если (!Item.IsValid())
458     Переходит к следующей итерации — continue;
461   Объявляет — const FAssetData AssetData = FAssetData(Item.Get());
462   Объявляет — FMetaHumanPaletteItemKey PaletteItemKey;
464   Объявляет — const FMetaHumanCharacterPaletteItem* FoundItem = PaletteItems.FindByPredicate( [&AssetData, SlotName](const FMetaHumanCharacterPaletteItem& Item) { return Item.SlotName == SlotName && Item.WardrobeItem && Item.WardrobeItem->IsExternal() && FSoftObjectPath(Item.WardrobeItem) == AssetData.ToSoftObjectPath(); });
474   Если (FoundItem)
476     Записывает в PaletteItemKey значение FoundItem->GetItemKey()
479   Объявляет — const bool bIsItemValid = Collection->GetEditorPipeline()->TestWardrobeItemCompatibilityWithSlot(SlotName, Item.Get()) == EMetaHumanWardrobeItemCompatibility::Add;
481   Вызывает Items.Emplace(FMetaHumanCharacterAssetViewItem(AssetData, SlotName, PaletteItemKey, nullptr, bIsItemValid))
485 Вызывает Items.Sort([](const FMetaHumanCharacterAssetViewItem& ItemA, const FMetaHumanCharacterAssetViewItem& ItemB) { return ItemA.AssetData.AssetName.Compare(ItemB.AssetData.AssetName) < 0; })
490 Возвращает Items
```

<a id="sym-492879"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets::__anon9e5676ff0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 466 · function

```
SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets::__anon9e5676ff0202(const FMetaHumanCharacterPaletteItem& Item)
```

Лямбда AST · строки 466–472

```
465 Захват лямбды — [&AssetData, SlotName]
467 Возвращает Item.SlotName == SlotName && Item.WardrobeItem && Item.WardrobeItem->IsExternal() && FSoftObjectPath(Item.WardrobeItem) == AssetData.ToSoftObjectPath()
```

<a id="sym-492880"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets::__anon9e5676ff0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 486 · function

```
SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets::__anon9e5676ff0302(const FMetaHumanCharacterAssetViewItem& ItemA, const FMetaHumanCharacterAssetViewItem& ItemB)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — []
487 Возвращает ItemA.AssetData.AssetName.Compare(ItemB.AssetData.AssetName) < 0
```

<a id="sym-492881"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 493 · function

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections(const UMetaHumanCharacter * InCharacter,const UMetaHumanCharacterEditorPipelineSpecification * InSpec) const
```

AST · строки 493–574

```
495 Если (!InSpec)
497   Возвращает TArray<FMetaHumanCharacterAssetsSection>()
501 Объявляет — TArray<FMetaHumanCharacterAssetsSection> Sections;
503 Если (FMetaHumanCharacterEditorModule::IsOptionalMetaHumanContentInstalled())
505   Объявляет — const UMetaHumanCharacterEditorWardrobeSettings* WardrobeSettings = GetDefault<UMetaHumanCharacterEditorWardrobeSettings>();
508   Перебор — for (const FMetaHumanCharacterAssetsSection& InSection : WardrobeSettings->WardrobeSections)
510     Вызывает Sections.AddUnique(InSection)
515 Перебор — for (const FMetaHumanCharacterAssetsSection& InSection : InCharacter->WardrobePaths)
517   Вызывает Sections.AddUnique(InSection)
521 Объявляет — const UMetaHumanCharacterEditorSettings* Settings = GetDefault<UMetaHumanCharacterEditorSettings>();
522 Перебор — for (const FMetaHumanCharacterAssetsSection& InSection : Settings->WardrobePaths)
524   Вызывает Sections.AddUnique(InSection)
528 Объявляет — TArray<FName> SpecificationSlotNames;
529 Вызывает InSpec->SlotEditorData.GetKeys(SpecificationSlotNames)
530 Возвращает Sections.FilterByPredicate([InSpec, SpecificationSlotNames](const FMetaHumanCharacterAssetsSection& Section) { if (Section.ClassesToFilter.IsEmpty()) { return false; } FString LongPackageName; // Check if the section is pure virtual or if we provided the long package name if (!Section.bPureVirtual && !FPackageName::TryConvertLongPackageNameToFilename( Section.ContentDirectoryToMonitor.Path, LongPackageName)) { return false; } if (Section.SlotName == NAME_None) { return true; } const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = InSpec->SlotEditorData.Find(Section.SlotName); if (!SlotEditorEntry) { return false; } if (!SpecificationSlotNames.Contains(Section.SlotName)) { return false; } // Check if filter classes are supported for (const TSubclassOf<UObject>& FilterClass : Section.ClassesToFilter) { if (!FilterClass || !SlotEditorEntry->SupportsAssetType(FilterClass)) { return false; } } return true; })
```

<a id="sym-492882"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections::__anon9e5676ff0402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 531 · function

```
SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections::__anon9e5676ff0402(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 531–573

```
530 Захват лямбды — [InSpec, SpecificationSlotNames]
532 Если (Section.ClassesToFilter.IsEmpty())
534   Возвращает false
537 Объявляет — FString LongPackageName;
539 Если (!Section.bPureVirtual && !FPackageName::TryConvertLongPackageNameToFilename( Section.ContentDirectoryToMonitor.Path, LongPackageName))
544   Возвращает false
547 Если (Section.SlotName == NAME_None)
549   Возвращает true
552 Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = InSpec->SlotEditorData.Find(Section.SlotName);
553 Если (!SlotEditorEntry)
555   Возвращает false
558 Если (!SpecificationSlotNames.Contains(Section.SlotName))
560   Возвращает false
564 Перебор — for (const TSubclassOf<UObject>& FilterClass : Section.ClassesToFilter)
566   Если (!FilterClass || !SlotEditorEntry->SupportsAssetType(FilterClass))
568     Возвращает false
572 Возвращает true
```

<a id="sym-492883"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 576 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemValid(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 576–579

```
578 Возвращает Item.IsValid() && Item->bIsValid
```

<a id="sym-492884"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemCompatible

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 581 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemCompatible(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & Section) const
```

AST · строки 581–615

```
583 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
584 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
585 Объявляет — const UObject* AssetObject = Item.IsValid() ? Item->AssetData.GetAsset() : nullptr;
586 Если (!Collection || !IsValid(Collection) || !IsValid(AssetObject))
588   Возвращает false
591 Объявляет — const UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(AssetObject);
592 Если (!IsValid(WardrobeItem))
594   Возвращает false
597 Если (const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline())
599   Если (const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = EditorPipeline->GetSpecification()->SlotEditorData.Find(Item->SlotName))
601     Объявляет — const FAssetData PrincipalAssetData = IAssetRegistry::GetChecked().GetAssetByObjectPath(WardrobeItem->PrincipalAsset.ToSoftObjectPath());
602     Если (PrincipalAssetData.IsValid())
604       Возвращает SlotEditorEntry->SupportsAsset(PrincipalAssetData)
609 Если (Item->SlotName == NAME_None)
611   Возвращает true
614 Возвращает false
```

<a id="sym-492885"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 617 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemChecked(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 617–620

```
619 Возвращает Item.IsValid() && !Item->PaletteItemKey.IsNull()
```

<a id="sym-492886"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemActive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 622 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemActive(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 622–633

```
624 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
625 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
626 Если (!Collection || !Item.IsValid())
628   Возвращает false
631 Объявляет — const FMetaHumanPipelineSlotSelection Selection(Item->SlotName, Item->PaletteItemKey);
632 Возвращает Collection->GetMutableDefaultInstance()->ContainsSlotSelection(Selection)
```

<a id="sym-492887"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 635 · function

```
FName SMetaHumanCharacterEditorWardrobeToolView::OnOverrideSlotName(const FName & SlotName)
```

AST · строки 635–644

```
637 Объявляет — const UMetaHumanCharacterEditorWardrobeSettings* WardrobeSettings = GetDefault<UMetaHumanCharacterEditorWardrobeSettings>();
638 Если (WardrobeSettings)
640   Возвращает *WardrobeSettings->SlotNameToCategoryName(SlotName, FText::FromName(SlotName)).ToString()
643 Возвращает SlotName
```

<a id="sym-492888"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 646 · function

```
FText SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailName(TSharedPtr<FMetaHumanCharacterAssetViewItem> InItem) const
```

AST · строки 646–657

```
648 Если (InItem.IsValid())
650   Если (UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(InItem->AssetData.GetAsset()))
652     Возвращает WardrobeItem->ThumbnailName
656 Возвращает FText::GetEmpty()
```

<a id="sym-492889"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 659 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 659–748

```
661 Если (!Item.IsValid())
663   Завершает вызов без значения
667 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Item->AssetData.GetAsset());
668 Если (!WardrobeItem)
670   Завершает вызов без значения
673 Если (WardrobeItem->ThumbnailImage.ToSoftObjectPath().IsValid())
675   Объявляет — UTexture2D* Tex = WardrobeItem->ThumbnailImage.LoadSynchronous();
676   Записывает в Item->ThumbnailImageOverride значение FDeferredCleanupSlateBrush::CreateBrush(Tex)
677   Завершает вызов без значения
680 Объявляет — auto GetThumbnailMapFromPackage = [](const FAssetData& AssetData, FThumbnailMap& OutThumbnailMap) { OutThumbnailMap.Empty(); FString PackageFilename; if (FPackageName::DoesPackageExist(AssetData.PackageName.ToString(), &PackageFilename)) { const FName ObjectFullName = FName(*AssetData.GetFullName()); TSet<FName> ObjectFullNames; ObjectFullNames.Add(ObjectFullName); ThumbnailTools::LoadThumbnailsFromPackage(PackageFilename, ObjectFullNames, OutThumbnailMap); } };
694 Объявляет — FAssetData PrincipalAssetData;
697 Если (IAssetRegistry::GetChecked().TryGetAssetByObjectPath(WardrobeItem->PrincipalAsset.ToSoftObjectPath(), PrincipalAssetData) != UE::AssetRegistry::EExists::Exists)
699   Завершает вызов без значения
703 Объявляет — FThumbnailMap ThumbnailMap;
710 Объявляет — const FObjectThumbnail* AssetThumbnail = ThumbnailTools::FindCachedThumbnail(PrincipalAssetData.GetFullName());
713 Если (!(AssetThumbnail && !AssetThumbnail->IsEmpty()))
715   Вызывает GetThumbnailMapFromPackage(PrincipalAssetData, ThumbnailMap)
717   Если (FObjectThumbnail* FoundThumbnail = ThumbnailMap.Find(*PrincipalAssetData.GetFullName()))
719     Записывает в AssetThumbnail значение FoundThumbnail
724 Если (AssetThumbnail && !AssetThumbnail->IsEmpty())
726   Объявляет — const TArray<uint8>& ImageData = AssetThumbnail->GetUncompressedImageData();
727   Если (ImageData.Num() > 0)
729     Объявляет — UTexture2D* Texture = UTexture2D::CreateTransient( AssetThumbnail->GetImageWidth(), AssetThumbnail->GetImageHeight(), FImageCoreUtils::GetPixelFormatForRawImageFormat(AssetThumbnail->GetImage().Format), NAME_None, ImageData);
736     Если (Texture)
738       Записывает в Item->ThumbnailImageOverride значение FDeferredCleanupSlateBrush::CreateBrush(Texture)
739       Завершает вызов без значения
745 Объявляет — const UClass* AssetClass = FClassIconFinder::GetIconClassForAssetData(PrincipalAssetData);
746 Объявляет — const FSlateBrush* ClassThumbBrush = FClassIconFinder::FindThumbnailForClass(AssetClass);
747 Записывает в Item->ThumbnailImageOverride значение FDeferredCleanupSlateBrush::CreateBrush(*ClassThumbBrush)
```

<a id="sym-492890"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush::__anon9e5676ff0502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 681 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush::__anon9e5676ff0502(const FAssetData& AssetData, FThumbnailMap& OutThumbnailMap)
```

Лямбда AST · строки 681–692

```
680 Захват лямбды — []
682 Вызывает OutThumbnailMap.Empty()
683 Объявляет — FString PackageFilename;
684 Если (FPackageName::DoesPackageExist(AssetData.PackageName.ToString(), &PackageFilename))
686   Объявляет — const FName ObjectFullName = FName(*AssetData.GetFullName());
687   Объявляет — TSet<FName> ObjectFullNames;
688   Вызывает ObjectFullNames.Add(ObjectFullName)
690   Вызывает ThumbnailTools::LoadThumbnailsFromPackage(PackageFilename, ObjectFullNames, OutThumbnailMap)
```

<a id="sym-492891"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 750 · function

```
UObject * SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem(const FAssetData & AssetData)
```

AST · строки 750–797

```
752 Объявляет — UObject* AssetObject = AssetData.GetAsset();
753 Если (!AssetObject || Cast<UMetaHumanWardrobeItem>(AssetObject))
755   Возвращает AssetObject
758 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
759 Объявляет — const UMetaHumanCollectionPipeline* CollectionPipeline = WardrobeToolProperties->Collection->GetPipeline();
760 Объявляет — const UMetaHumanCollectionEditorPipeline* EditorPipeline = WardrobeToolProperties->Collection->GetEditorPipeline();
761 Если (!EditorPipeline)
763   Возвращает nullptr
766 Перебор — for (const TPair<FName, FMetaHumanCharacterPipelineSlotEditorData>& SlotIt : EditorPipeline->GetSpecification()->SlotEditorData)
768   Объявляет — const FMetaHumanCharacterPipelineSlotEditorData& Slot = SlotIt.Value;
770   Если (Slot.SupportsAssetType(AssetObject->GetClass()))
772     Объявляет — const FString ObjectName = TEXT("WI_") + AssetObject->GetName();
773     Объявляет — UMetaHumanWardrobeItem* NewWardrobeItem = NewObject<UMetaHumanWardrobeItem>(GetTransientPackage(), *ObjectName);
774     Записывает в NewWardrobeItem->PrincipalAsset значение AssetObject
776     Объявляет — const TSoftClassPtr<UObject>* MatchedType = Slot.SupportedPrincipalAssetTypes.FindByPredicate( [AssetObject](const TSoftClassPtr<UObject>& SupportedType) { const UClass* SupportedClass = SupportedType.LoadSynchronous(); return SupportedClass && AssetObject->GetClass()->IsChildOf(SupportedClass); });
783     Если (MatchedType)
785       Если (const UMetaHumanItemPipeline* FallbackPipeline = CollectionPipeline->GetFallbackItemPipelineForAssetType(*MatchedType))
787         Объявляет — UMetaHumanItemPipeline* NewPipeline = NewObject<UMetaHumanItemPipeline>(NewWardrobeItem, FallbackPipeline->GetClass());
788         Вызывает NewWardrobeItem->SetPipeline(NewPipeline)
792     Возвращает NewWardrobeItem
796 Возвращает nullptr
```

<a id="sym-492892"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem::__anon9e5676ff0602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 778 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem::__anon9e5676ff0602(const TSoftClassPtr<UObject>& SupportedType)
```

Лямбда AST · строки 778–781

```
777 Захват лямбды — [AssetObject]
779 Объявляет — const UClass* SupportedClass = SupportedType.LoadSynchronous();
780 Возвращает SupportedClass && AssetObject->GetClass()->IsChildOf(SupportedClass)
```

<a id="sym-492893"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 799 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders(const TArray<FContentBrowserItem> Items,const FMetaHumanCharacterAssetsSection & InSection) const
```

AST · строки 799–861

```
801 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
802 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
803 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
804 Если (!Collection || !MetaHumanEditorSettings || Items.IsEmpty())
806   Завершает вызов без значения
809 Объявляет — const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline();
810 Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = EditorPipeline ? EditorPipeline->GetSpecification()->SlotEditorData.Find(InSection.SlotName) : nullptr;
811 Если (!SlotEditorEntry)
813   Завершает вызов без значения
816 Объявляет — const TArray<TSoftClassPtr<UObject>> SupportedTypes = SlotEditorEntry->SupportedPrincipalAssetTypes;
817 Объявляет — TArray<TSubclassOf<UObject>> SupportedClasses;
818 Вызывает Algo::TransformIf(SupportedTypes, SupportedClasses, [](const TSoftClassPtr<UObject>& SoftClassPtr) { return SoftClassPtr.IsValid(); }, [](const TSoftClassPtr<UObject>& SoftClassPtr) { return SoftClassPtr.Get(); })
828 Перебор — for (const FContentBrowserItem& Item : Items)
830   Если (!Item.IsFolder())
832     Переходит к следующей итерации — continue;
835   Объявляет — const FString Path = Item.GetInternalPath().ToString();
836   Объявляет — const bool bAlreadyContinsPath = MetaHumanEditorSettings->WardrobePaths.ContainsByPredicate( [Path, InSection](const FMetaHumanCharacterAssetsSection& Section) { return Section.ContentDirectoryToMonitor.Path == Path && Section.SlotName == InSection.SlotName; });
845   Если (!bAlreadyContinsPath)
847     Объявляет — FMetaHumanCharacterAssetsSection NewSection;
848     Записывает в NewSection.ContentDirectoryToMonitor значение FDirectoryPath(Path)
849     Записывает в NewSection.ClassesToFilter значение SupportedClasses
850     Записывает в NewSection.SlotName значение InSection.SlotName
852     Объявляет — FProperty* Property = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, WardrobePaths));
853     Вызывает MetaHumanEditorSettings->PreEditChange(Property)
855     Вызывает MetaHumanEditorSettings->WardrobePaths.AddUnique(NewSection)
857     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
858     Вызывает MetaHumanEditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-492894"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders::__anon9e5676ff0702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 820 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders::__anon9e5676ff0702(const TSoftClassPtr<UObject>& SoftClassPtr)
```

Лямбда AST · строки 820–822

```
819 Захват лямбды — []
821 Возвращает SoftClassPtr.IsValid()
```

<a id="sym-492895"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders::__anon9e5676ff0802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 824 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders::__anon9e5676ff0802(const TSoftClassPtr<UObject>& SoftClassPtr)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — []
825 Возвращает SoftClassPtr.Get()
```

<a id="sym-492896"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders::__anon9e5676ff0902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 839 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders::__anon9e5676ff0902(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 839–843

```
838 Захват лямбды — [Path, InSection]
840 Возвращает Section.ContentDirectoryToMonitor.Path == Path && Section.SlotName == InSection.SlotName
```

<a id="sym-492897"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 863 · function

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems(const FMetaHumanCharacterAssetsSection & InSection,const FMetaHumanObserverChanges & InChanges)
```

AST с фрагментами · строки 863–985

```
865 Объявляет — TArray<FMetaHumanCharacterAssetViewItem> Items;
866 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
867 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
868 Если (!Collection || !IsValid(Collection))
870   Возвращает Items
873 Объявляет — const TArray<FMetaHumanCharacterPaletteItem>& PaletteItems = Collection->GetItems();
874 Объявляет — const FName SlotName = InSection.SlotName;
877 Если (const TArray<TSoftObjectPtr<UObject>>* DeletedAssets = InChanges.Changes.Find(FMetaHumanObserverChanges::EChangeType::Removed))
879   Объявляет — bool bWasCollectionEdited = false;
881   Цикл — for (int32 Index = 0; Index < DeletedAssets->Num(); Index++)
883     Объявляет — const TSoftObjectPtr<UObject>& Asset = DeletedAssets->operator[](Index);
886     Цикл — for (int32 ItemIndex = PaletteItems.Num() - 1; ItemIndex >= 0; ItemIndex--)
888       Объявляет — const FMetaHumanCharacterPaletteItem& Item = PaletteItems[ItemIndex];
890       Если (Item.SlotName == InSection.SlotName && Item.WardrobeItem && Item.WardrobeItem->PrincipalAsset == Asset)
894         Вызывает ensure(Collection->TryRemoveItem(Item.GetItemKey()))
895         Записывает в bWasCollectionEdited значение true
900   Если (bWasCollectionEdited)
902     Вызывает OnCollectionModified()
906 Объявляет — const FMetaHumanCharacterPipelineSlot* Slot = Collection->GetPipeline()->GetSpecification()->Slots.Find(SlotName);
908 Если (!Slot && SlotName != NAME_None)
910   Возвращает Items
913 Если (InSection.bPureVirtual)
915   Вызывает Items.Append(GetWardrobeIndividualAssets(SlotName))
916   Возвращает Items
919 Вызывает CreateWardrobeItemsForCompatibleAssets(InSection)
920 Объявляет — TArray<FAssetData> FoundAssets;
921 Если (SlotName == NAME_None)
923   Вызывает FMetaHumanCharacterAssetObserver::Get().GetAssets( FName(InSection.ContentDirectoryToMonitor.Path), TSet(InSection.ClassesToFilter), FoundAssets)
928 Иначе
930   Вызывает FMetaHumanCharacterAssetObserver::Get().GetWardrobeAssets( FName(InSection.ContentDirectoryToMonitor.Path), TSet(InSection.ClassesToFilter), FoundAssets)
937 Вызывает FoundAssets.Sort([](const FAssetData& AssetA, const FAssetData& AssetB) { return AssetA.AssetName.Compare(AssetB.AssetName) < 0; })
943 Объявляет — UMetaHumanCharacterValidationContext::FBeginReportParams ReportParams;
944 Записывает в ReportParams.ObjectToValidate значение WardrobeToolProperties->Character
946 Объявляет — UMetaHumanCharacterValidationContext::FScopedReport ScopedValidationReport{ ReportParams };
947 Вызывает Collection->GetMutablePipeline()->GetMutableEditorPipeline()->SetValidationContext(ScopedValidationReport.Context.Get())
949 Перебор — for (const FAssetData& Asset : FoundAssets)
951   Объявляет — FMetaHumanPaletteItemKey PaletteItemKey;
953   Объявляет — const FMetaHumanCharacterPaletteItem* FoundItem = PaletteItems.FindByPredicate( [&Asset, SlotName](const FMetaHumanCharacterPaletteItem& Item) { return Item.SlotName == SlotName && Item.WardrobeItem && Item.WardrobeItem->IsExternal() && FSoftObjectPath(Item.WardrobeItem) == Asset.ToSoftObjectPath(); });
963   Если (FoundItem)
965     Записывает в PaletteItemKey значение FoundItem->GetItemKey()
968   Объявляет — bool bIsItemValid = true;
970   Если (Asset.IsInstanceOf<UMetaHumanWardrobeItem>() && Asset.IsAssetLoaded())
972     Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Asset.FastGetAsset());
974     Если (WardrobeItem->PrincipalAsset.IsValid() || FoundItem)
977       Записывает в bIsItemValid значение Collection->GetEditorPipeline()->TestWardrobeItemCompatibilityWithSlot(SlotName, WardrobeItem) == EMetaHumanWardrobeItemCompatibility::Add
981   Вызывает Items.Add(FMetaHumanCharacterAssetViewItem(Asset, InSection.SlotName, PaletteItemKey, nullptr, bIsItemValid))
984 Возвращает Items
```

<a id="sym-492898"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems::__anon9e5676ff0a02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 938 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems::__anon9e5676ff0a02(const FAssetData& AssetA, const FAssetData& AssetB)
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — []
939 Возвращает AssetA.AssetName.Compare(AssetB.AssetName) < 0
```

<a id="sym-492899"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems::__anon9e5676ff0b02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 955 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems::__anon9e5676ff0b02(const FMetaHumanCharacterPaletteItem& Item)
```

Лямбда AST · строки 955–961

```
954 Захват лямбды — [&Asset, SlotName]
956 Возвращает Item.SlotName == SlotName && Item.WardrobeItem && Item.WardrobeItem->IsExternal() && FSoftObjectPath(Item.WardrobeItem) == Asset.ToSoftObjectPath()
```

<a id="sym-492900"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolItemActivated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 987 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolItemActivated(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 987–996

```
989 Если (AssetViewsPanel.IsValid())
991   Если (ApplyWearRequest({ Item }, EWearRequest::Toggle))
993     Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492901"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolVirtualItemDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 998 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolVirtualItemDeleted(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 998–1034

```
1000 Объявляет — UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
1001 Объявляет — UMetaHumanCharacter* Character = WardrobeTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(WardrobeTool->GetTarget()) : nullptr;
1002 Если (!AssetViewsPanel.IsValid() || !Character || !Item.IsValid())
1004   Завершает вызов без значения
1007 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Item->AssetData.GetAsset());
1008 Объявляет — FMetaHumanCharacterWardrobeIndividualAssets* IndividualAssets = Character->WardrobeIndividualAssets.Find(Item->SlotName);
1009 Если (!WardrobeItem || !IndividualAssets)
1011   Завершает вызов без значения
1014 Если (IndividualAssets->Items.Contains(WardrobeItem))
1016   Объявляет — const FScopedTransaction DeleteWardrobeItemTransaction(LOCTEXT("DeleteWardrobeItem", "Delete Wardrobe Item"));
1020   Вызывает ApplyWearRequest({ Item }, EWearRequest::Unwear)
1023   Если (!Item->PaletteItemKey.IsNull())
1025     Вызывает UnprepareAsset(Item)
1029   Вызывает Character->Modify()
1030   Вызывает IndividualAssets->Items.Remove(TNotNull<UMetaHumanWardrobeItem*>(WardrobeItem))
1032   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492902"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobeToolVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1036 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobeToolVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

AST · строки 1036–1053

```
1038 Объявляет — UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
1039 Объявляет — UMetaHumanCharacter* Character = WardrobeTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(WardrobeTool->GetTarget()) : nullptr;
1040 Если (!Character || !Item.IsValid() || !Item->AssetData.IsAssetLoaded())
1042   Возвращает false
1045 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Item->AssetData.GetAsset());
1046 Объявляет — FMetaHumanCharacterWardrobeIndividualAssets* IndividualAssets = Character->WardrobeIndividualAssets.Find(Item->SlotName);
1047 Если (!WardrobeItem || !IndividualAssets)
1049   Возвращает false
1052 Возвращает IndividualAssets->Items.Contains(WardrobeItem)
```

<a id="sym-492903"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1055 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted(const FMetaHumanCharacterAssetsSection & InSection)
```

AST · строки 1055–1098

```
1057 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
1058 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1059 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
1060 Если (!Collection || !MetaHumanEditorSettings)
1062   Завершает вызов без значения
1065 Объявляет — const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline();
1066 Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = EditorPipeline ? EditorPipeline->GetSpecification()->SlotEditorData.Find(InSection.SlotName) : nullptr;
1067 Если (!SlotEditorEntry)
1069   Завершает вызов без значения
1072 Объявляет — const TArray<TSoftClassPtr<UObject>> SupportedTypes = SlotEditorEntry->SupportedPrincipalAssetTypes;
1073 Объявляет — TArray<TSubclassOf<UObject>> SupportedClasses;
1074 Вызывает Algo::TransformIf(SupportedTypes, SupportedClasses, [](const TSoftClassPtr<UObject>& SoftClassPtr) { return SoftClassPtr.IsValid(); }, [](const TSoftClassPtr<UObject>& SoftClassPtr) { return SoftClassPtr.Get(); })
1084 Объявляет — FProperty* Property = UMetaHumanCharacterEditorSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacterEditorSettings, WardrobePaths));
1085 Вызывает MetaHumanEditorSettings->PreEditChange(Property)
1087 Вызывает MetaHumanEditorSettings->WardrobePaths.SetNum(Algo::RemoveIf(MetaHumanEditorSettings->WardrobePaths, [InSection, SupportedClasses](const FMetaHumanCharacterAssetsSection& Section) { return Section.ContentDirectoryToMonitor.Path == InSection.ContentDirectoryToMonitor.Path && Section.ClassesToFilter == SupportedClasses && Section.SlotName == InSection.SlotName; }))
1096 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
1097 Вызывает MetaHumanEditorSettings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-492904"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted::__anon9e5676ff0c02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1076 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted::__anon9e5676ff0c02(const TSoftClassPtr<UObject>& SoftClassPtr)
```

Лямбда AST · строки 1076–1078

```
1075 Захват лямбды — []
1077 Возвращает SoftClassPtr.IsValid()
```

<a id="sym-492905"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted::__anon9e5676ff0d02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1080 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted::__anon9e5676ff0d02(const TSoftClassPtr<UObject>& SoftClassPtr)
```

Лямбда AST · строки 1080–1082

```
1079 Захват лямбды — []
1081 Возвращает SoftClassPtr.Get()
```

<a id="sym-492906"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted::__anon9e5676ff0e02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1089 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted::__anon9e5676ff0e02(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 1089–1094

```
1088 Захват лямбды — [InSection, SupportedClasses]
1090 Возвращает Section.ContentDirectoryToMonitor.Path == InSection.ContentDirectoryToMonitor.Path && Section.ClassesToFilter == SupportedClasses && Section.SlotName == InSection.SlotName
```

<a id="sym-492907"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1100 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & InSection) const
```

AST · строки 1100–1137

```
1102 Объявляет — UMetaHumanCharacterEditorSettings* MetaHumanEditorSettings = GetMutableDefault<UMetaHumanCharacterEditorSettings>();
1103 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1104 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
1105 Если (!Collection || !MetaHumanEditorSettings)
1107   Возвращает false
1110 Объявляет — const UMetaHumanCollectionEditorPipeline* EditorPipeline = Collection->GetEditorPipeline();
1111 Объявляет — const FMetaHumanCharacterPipelineSlotEditorData* SlotEditorEntry = EditorPipeline ? EditorPipeline->GetSpecification()->SlotEditorData.Find(InSection.SlotName) : nullptr;
1112 Если (!SlotEditorEntry)
1114   Возвращает false
1117 Объявляет — const TArray<TSoftClassPtr<UObject>> SupportedTypes = SlotEditorEntry->SupportedPrincipalAssetTypes;
1118 Объявляет — TArray<TSubclassOf<UObject>> SupportedClasses;
1119 Вызывает Algo::TransformIf(SupportedTypes, SupportedClasses, [](const TSoftClassPtr<UObject>& SoftClassPtr) { return SoftClassPtr.IsValid(); }, [](const TSoftClassPtr<UObject>& SoftClassPtr) { return SoftClassPtr.Get(); })
1129 Возвращает Algo::FindByPredicate(MetaHumanEditorSettings->WardrobePaths, [InSection, SupportedClasses](const FMetaHumanCharacterAssetsSection& Section) { return Section.ContentDirectoryToMonitor.Path == InSection.ContentDirectoryToMonitor.Path && Section.ClassesToFilter == SupportedClasses && Section.SlotName == InSection.SlotName; }) != nullptr
```

<a id="sym-492908"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder::__anon9e5676ff0f02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1121 · function

```
SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder::__anon9e5676ff0f02(const TSoftClassPtr<UObject>& SoftClassPtr)
```

Лямбда AST · строки 1121–1123

```
1120 Захват лямбды — []
1122 Возвращает SoftClassPtr.IsValid()
```

<a id="sym-492909"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder::__anon9e5676ff1002

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1125 · function

```
SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder::__anon9e5676ff1002(const TSoftClassPtr<UObject>& SoftClassPtr)
```

Лямбда AST · строки 1125–1127

```
1124 Захват лямбды — []
1126 Возвращает SoftClassPtr.Get()
```

<a id="sym-492910"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder::__anon9e5676ff1102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1131 · function

```
SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder::__anon9e5676ff1102(const FMetaHumanCharacterAssetsSection& Section)
```

Лямбда AST · строки 1131–1136

```
1130 Захват лямбды — [InSection, SupportedClasses]
1132 Возвращает Section.ContentDirectoryToMonitor.Path == InSection.ContentDirectoryToMonitor.Path && Section.ClassesToFilter == SupportedClasses && Section.SlotName == InSection.SlotName
```

<a id="sym-492911"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnHandleWardrobeVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1139 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnHandleWardrobeVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 1139–1160

```
1141 Объявляет — UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
1142 Объявляет — UMetaHumanCharacter* Character = WardrobeTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(WardrobeTool->GetTarget()) : nullptr;
1143 Если (!Character || !Item.IsValid())
1145   Завершает вызов без значения
1148 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Item->AssetData.GetAsset());
1149 Если (!WardrobeItem)
1151   Завершает вызов без значения
1154 Объявляет — FMetaHumanCharacterWardrobeIndividualAssets& IndividualAssets = Character->WardrobeIndividualAssets.FindOrAdd(Item->SlotName);
1155 Если (!IndividualAssets.Items.Contains(WardrobeItem))
1157   Вызывает Character->Modify()
1158   Вызывает IndividualAssets.Items.Add(TNotNull<UMetaHumanWardrobeItem*>(WardrobeItem))
```

<a id="sym-492912"></a>

## SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1162 · function

```
bool SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest(const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> & Items,EWearRequest WearRequest)
```

AST · строки 1162–1406

```
1164 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1166 Если (!WardrobeToolProperties)
1168   Возвращает false
1171 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
1173 Если (!Collection)
1175   Возвращает false
1178 Объявляет — const UMetaHumanCharacterPipelineSpecification* Specification = WardrobeToolProperties->Collection->GetPipeline()->GetSpecification();
1180 Если (!Specification)
1182   Возвращает false
1185 Объявляет — TNotNull<UMetaHumanInstance*> Instance = Collection->GetMutableDefaultInstance();
1188 Объявляет — TMap<FName, TArray<TSharedRef<FMetaHumanCharacterAssetViewItem>>> ItemsPerSlot;
1190 Перебор — for (const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item : Items)
1192   Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Item->AssetData.GetAsset());
1194   Если (!IsValid(WardrobeItem))
1196     Переходит к следующей итерации — continue;
1199   Объявляет — UMetaHumanCharacterValidationContext::FBeginReportParams ReportParams;
1200   Записывает в ReportParams.ObjectToValidate значение WardrobeItem
1202   Объявляет — UMetaHumanCharacterValidationContext::FScopedReport ScopedValidationReport{ ReportParams };
1203   Вызывает Collection->GetMutablePipeline()->GetMutableEditorPipeline()->SetValidationContext(ScopedValidationReport.Context.Get())
1205   Объявляет — const bool bIsWardrobeItemItemCompatible = Collection->GetEditorPipeline()->TestWardrobeItemCompatibilityWithSlot(Item->SlotName, WardrobeItem) == EMetaHumanWardrobeItemCompatibility::Add;
1208   Если (!bIsWardrobeItemItemCompatible)
1210     Записывает в Item->bIsValid значение false
1213     Если (WearRequest == EWearRequest::Wear)
1215       Переходит к следующей итерации — continue;
1219     Если (WearRequest == EWearRequest::Toggle)
1221       Объявляет — const FMetaHumanPipelineSlotSelection SlotSelection{ Item->SlotName, Item->PaletteItemKey };
1222       Объявляет — const bool bIsItemSelected = Instance->ContainsSlotSelection(SlotSelection);
1224       Если (!bIsItemSelected)
1226         Переходит к следующей итерации — continue;
1228       Иначе
1232         Вызывает ScopedValidationReport.Cancel()
1237   Вызывает ItemsPerSlot.FindOrAdd(Item->SlotName).Add(Item.ToSharedRef())
1240 Если (ItemsPerSlot.IsEmpty())
1242   Возвращает false
1245 Объявляет — auto TryPrepareItem = [this](const TSharedRef<FMetaHumanCharacterAssetViewItem>& ItemToPrepare) { if (ItemToPrepare->PaletteItemKey.IsNull()) { // This item isn't in the palette yet, so add it now PrepareAsset(ItemToPrepare); if (ItemToPrepare->PaletteItemKey.IsNull()) { UE_LOGFMT(LogMetaHumanCharacterEditor, Error, "Failed to prepare item {WardrobeItem}", GetFullNameSafe(ItemToPrepare->AssetData.GetAsset())); } } };
1260 Объявляет — bool bCollectionUpdated = false;
1262 Объявляет — const FScopedTransaction WearRequestTransaction(LOCTEXT("ApplyWearRequest", "Apply Wardrobe Wear"));
1263 Вызывает Instance->Modify()
1265 Операция — #define RECORD_WARDROBE_ITEM_WORN_EVENT()\ UE::MetaHuman::Analytics::RecordWardrobeItemWornEvent(WardrobeToolProperties->Character, SlotName, Item->AssetData.GetAsset()->GetFName())
1268 Перебор — for (const TPair<FName, TArray<TSharedRef<FMetaHumanCharacterAssetViewItem>>>& Kvp : ItemsPerSlot)
1270   Объявляет — const FName SlotName = Kvp.Key;
1272   Если (const FMetaHumanCharacterPipelineSlot* SlotSpec = Specification->Slots.Find(SlotName))
1274     Если (SlotSpec->bAllowsMultipleSelection)
1276       Перебор — for (const TSharedRef<FMetaHumanCharacterAssetViewItem>& Item : Kvp.Value)
1278         Выбор ветви — switch (WearRequest)
1280           Ветка EWearRequest::Wear
1282             Вызывает TryPrepareItem(Item)
1283             Объявляет — const FMetaHumanPipelineSlotSelection SlotSelectionItem(SlotName, Item->PaletteItemKey);
1285             Если (Instance->TryAddSlotSelection(SlotSelectionItem))
1287               Записывает в bCollectionUpdated значение true
1288               Вызывает RECORD_WARDROBE_ITEM_WORN_EVENT()
1290             Выходит из ближайшего цикла или switch — break;
1292           Ветка EWearRequest::Unwear
1294             Объявляет — FMetaHumanPipelineSlotSelection SlotSelectionItem(SlotName, Item->PaletteItemKey);
1295             Вызывает GetSlotSelectionItemForGivenItemPath(Item->AssetData.GetSoftObjectPath(), Instance->GetSlotSelectionData(), SlotSelectionItem)
1296             Если (Instance->TryRemoveSlotSelection(SlotSelectionItem))
1298               Записывает в bCollectionUpdated значение true
1300             Выходит из ближайшего цикла или switch — break;
1302           Ветка EWearRequest::Toggle
1304             Вызывает TryPrepareItem(Item)
1305             Объявляет — FMetaHumanPipelineSlotSelection SlotSelectionItem(SlotName, Item->PaletteItemKey);
1306             Вызывает GetSlotSelectionItemForGivenItemPath(Item->AssetData.GetSoftObjectPath(), Instance->GetSlotSelectionData(), SlotSelectionItem)
1308             Если (!Instance->TryRemoveSlotSelection(SlotSelectionItem))
1311               Если (!Instance->TryAddSlotSelection(SlotSelectionItem))
1313                 Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Error, "Failed to add item {WardrobeItem} to slot {SlotName}", GetFullNameSafe(Item->AssetData.GetAsset()), SlotName.ToString())
1316               Иначе
1318                 Записывает в bCollectionUpdated значение true
1319                 Вызывает RECORD_WARDROBE_ITEM_WORN_EVENT()
1322             Иначе
1324               Записывает в bCollectionUpdated значение true
1326             Выходит из ближайшего цикла или switch — break;
1331     Иначе
1333       Выбор ветви — switch (WearRequest)
1335         Ветка EWearRequest::Wear
1338           Объявляет — TSharedRef<FMetaHumanCharacterAssetViewItem> Item = Kvp.Value.Last();
1339           Вызывает TryPrepareItem(Item)
1340           Вызывает Instance->SetSingleSlotSelection(SlotName, Item->PaletteItemKey)
1341           Записывает в bCollectionUpdated значение true
1343           Вызывает UpdateAdditionalCharacterSettings(SlotName, Item)
1344           Вызывает RECORD_WARDROBE_ITEM_WORN_EVENT()
1345           Выходит из ближайшего цикла или switch — break;
1347         Ветка EWearRequest::Unwear
1349           Объявляет — FMetaHumanPaletteItemKey CurrentSelectionItemKey;
1351           Если (Instance->TryGetAnySlotSelection(SlotName, CurrentSelectionItemKey))
1353             Объявляет — const bool bHasItem = Kvp.Value.ContainsByPredicate( [CurrentSelectionItemKey](const TSharedRef<FMetaHumanCharacterAssetViewItem>& Item) { return CurrentSelectionItemKey == Item->PaletteItemKey; });
1359             Если (bHasItem)
1361               Вызывает Instance->SetSingleSlotSelection(SlotName, FMetaHumanPaletteItemKey())
1362               Записывает в bCollectionUpdated значение true
1363               Вызывает UpdateAdditionalCharacterSettings(SlotName, nullptr, /*bUnwear=*/true)
1364               Выходит из ближайшего цикла или switch — break;
1367           Выходит из ближайшего цикла или switch — break;
1369         Ветка EWearRequest::Toggle
1372           Объявляет — TSharedRef<FMetaHumanCharacterAssetViewItem> Item = Kvp.Value.Last();
1373           Объявляет — FMetaHumanPipelineSlotSelection SlotSelectionItem(SlotName, Item->PaletteItemKey);
1374           Вызывает GetSlotSelectionItemForGivenItemPath(Item->AssetData.GetSoftObjectPath(), Instance->GetSlotSelectionData(), SlotSelectionItem)
1376           Если (!Instance->TryRemoveSlotSelection(SlotSelectionItem))
1378             Вызывает TryPrepareItem(Item)
1379             Вызывает Instance->SetSingleSlotSelection(SlotName, Item->PaletteItemKey)
1380             Вызывает UpdateAdditionalCharacterSettings(SlotName, Item)
1381             Вызывает RECORD_WARDROBE_ITEM_WORN_EVENT()
1383           Иначе
1385             Вызывает UpdateAdditionalCharacterSettings(SlotName, nullptr, /*bUnwear=*/true)
1388           Записывает в bCollectionUpdated значение true
1390           Выходит из ближайшего цикла или switch — break;
1397 Если (!bCollectionUpdated)
1399   Возвращает false
1402 Вызывает OnCollectionModified()
1403 Вызывает RebuildPreviewCollection()
1405 Возвращает true
```

<a id="sym-492913"></a>

## SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest::__anon9e5676ff1202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1246 · function

```
SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest::__anon9e5676ff1202(const TSharedRef<FMetaHumanCharacterAssetViewItem>& ItemToPrepare)
```

Лямбда AST · строки 1246–1258

```
1245 Захват лямбды — [this]
1247 Если (ItemToPrepare->PaletteItemKey.IsNull())
1250   Вызывает PrepareAsset(ItemToPrepare)
1252   Если (ItemToPrepare->PaletteItemKey.IsNull())
1254     Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Error, "Failed to prepare item {WardrobeItem}", GetFullNameSafe(ItemToPrepare->AssetData.GetAsset()))
```

<a id="sym-492914"></a>

## SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest::__anon9e5676ff1302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1355 · function

```
SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest::__anon9e5676ff1302(const TSharedRef<FMetaHumanCharacterAssetViewItem>& Item)
```

Лямбда AST · строки 1355–1357

```
1354 Захват лямбды — [CurrentSelectionItemKey]
1356 Возвращает CurrentSelectionItemKey == Item->PaletteItemKey
```

<a id="sym-492915"></a>

## SMetaHumanCharacterEditorWardrobeToolView::UpdateAdditionalCharacterSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1408 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::UpdateAdditionalCharacterSettings(const FName & SlotName,TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,bool bUnwear)
```

AST · строки 1408–1446

```
1410 Если (SlotName == "Eyelashes")
1412   Объявляет — UMetaHumanCharacterEditorWardrobeTool* WardrobeTool = Cast<UMetaHumanCharacterEditorWardrobeTool>(Tool);
1413   Объявляет — UMetaHumanCharacter* Character = WardrobeTool ? UE::ToolTarget::GetTargetMetaHumanCharacter(WardrobeTool->GetTarget()) : nullptr;
1414   Если (!Character)
1416     Завершает вызов без значения
1419   Если (!bUnwear)
1421     Если (!Item.IsValid())
1423       Завершает вызов без значения
1426     Объявляет — const UMetaHumanCharacterEditorWardrobeSettings* WardrobeSettings = GetDefault<UMetaHumanCharacterEditorWardrobeSettings>();
1427     Перебор — for (const TPair<EMetaHumanCharacterEyelashesType, FSoftObjectPath>& EyelashesItem : WardrobeSettings->EyelashesTypeToAssetPath)
1429       Если (Item->AssetData.GetSoftObjectPath() == EyelashesItem.Value)
1431         Объявляет — UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
1432         Записывает в Character->HeadModelSettings.Eyelashes.Type значение EyelashesItem.Key
1433         Записывает в Character->HeadModelSettings.Eyelashes.bEnableGrooms значение true
1434         Вызывает Subsystem->ApplyHeadModelSettings(Character, Character->HeadModelSettings, /*bIgnoreGrooms=*/true)
1435         Выходит из ближайшего цикла или switch — break;
1439   Иначе
1441     Объявляет — UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
1442     Записывает в Character->HeadModelSettings.Eyelashes.Type значение EMetaHumanCharacterEyelashesType::None
1443     Вызывает Subsystem->ApplyHeadModelSettings(Character, Character->HeadModelSettings, /*bIgnoreGrooms=*/true)
```

<a id="sym-492916"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnCollectionModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1448 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnCollectionModified()
```

AST · строки 1448–1459

```
1450 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1451 Объявляет — UMetaHumanCharacter* Character = WardrobeToolProperties ? WardrobeToolProperties->Character.Get() : nullptr;
1453 Если (Character)
1455   Объявляет — UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
1457   Вызывает Subsystem->OnEditPreviewCollection(Character)
```

<a id="sym-492917"></a>

## SMetaHumanCharacterEditorWardrobeToolView::RebuildPreviewCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1461 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::RebuildPreviewCollection()
```

AST · строки 1461–1472

```
1463 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1464 Объявляет — UMetaHumanCharacter* Character = WardrobeToolProperties ? WardrobeToolProperties->Character.Get() : nullptr;
1466 Если (Character)
1468   Объявляет — UMetaHumanCharacterEditorSubsystem* Subsystem = UMetaHumanCharacterEditorSubsystem::Get();
1470   Вызывает Subsystem->RunCharacterEditorPipelineForPreview(Character)
```

<a id="sym-492918"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PrepareAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1474 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::PrepareAsset(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 1474–1516

```
1476 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1477 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
1478 Если (!Collection || !Item.IsValid())
1480   Завершает вызов без значения
1483 Объявляет — const FName SlotName = Item->SlotName;
1486 Объявляет — const FMetaHumanCharacterPaletteItem* FoundItem = Collection->GetItems().FindByPredicate( [&WardrobeItemAssetData = Item->AssetData, SlotName](const FMetaHumanCharacterPaletteItem& Item) { return Item.SlotName == SlotName && Item.WardrobeItem && Item.WardrobeItem->IsExternal() && FSoftObjectPath(Item.WardrobeItem) == WardrobeItemAssetData.ToSoftObjectPath(); });
1495 Если (FoundItem)
1498   Записывает в Item->PaletteItemKey значение FoundItem->GetItemKey()
1499   Завершает вызов без значения
1502 Объявляет — UMetaHumanWardrobeItem* WardrobeItem = Cast<UMetaHumanWardrobeItem>(Item->AssetData.GetAsset());
1503 Если (!WardrobeItem)
1505   Завершает вызов без значения
1508 Если (!Collection->TryAddItemFromWardrobeItem(SlotName, WardrobeItem, Item->PaletteItemKey))
1510   Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Error, "Failed to prepare asset {WardrobeItem}", GetFullNameSafe(WardrobeItem))
1513 Вызывает OnCollectionModified()
1515 Вызывает UE::MetaHuman::Analytics::RecordWardrobeItemPreparedEvent(WardrobeToolProperties->Character, Item->SlotName, Item->AssetData.GetAsset()->GetFName())
```

<a id="sym-492919"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PrepareAsset::__anon9e5676ff1402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1488 · function

```
SMetaHumanCharacterEditorWardrobeToolView::PrepareAsset::__anon9e5676ff1402(const FMetaHumanCharacterPaletteItem& Item)
```

Лямбда AST · строки 1488–1493

```
1487 Захват лямбды — [&WardrobeItemAssetData = Item->AssetData, SlotName]
1489 Возвращает Item.SlotName == SlotName && Item.WardrobeItem && Item.WardrobeItem->IsExternal() && FSoftObjectPath(Item.WardrobeItem) == WardrobeItemAssetData.ToSoftObjectPath()
```

<a id="sym-492920"></a>

## SMetaHumanCharacterEditorWardrobeToolView::UnprepareAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1518 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::UnprepareAsset(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

AST · строки 1518–1549

```
1520 Объявляет — UMetaHumanCharacterEditorWardrobeToolProperties* WardrobeToolProperties = Cast<UMetaHumanCharacterEditorWardrobeToolProperties>(GetToolProperties());
1521 Объявляет — UMetaHumanCollection* Collection = WardrobeToolProperties ? WardrobeToolProperties->Collection.Get() : nullptr;
1522 Если (!Collection || !Item.IsValid() || Item->PaletteItemKey.IsNull() )
1524   Завершает вызов без значения
1527 Объявляет — TNotNull<UMetaHumanInstance*> Instance = Collection->GetMutableDefaultInstance();
1529 Объявляет — FMetaHumanPaletteItemKey CurrentSelectionItemKey;
1532 Если (Instance->TryGetAnySlotSelection(Item->SlotName, CurrentSelectionItemKey))
1534   Если (CurrentSelectionItemKey == Item->PaletteItemKey)
1536     Завершает вызов без значения
1540 Вызывает ensure(Collection->TryRemoveItem(Item->PaletteItemKey))
1542 Объявляет — FMetaHumanPipelineSlotSelection SlotSelectionItem(Item->SlotName, Item->PaletteItemKey);
1543 Вызывает GetSlotSelectionItemForGivenItemPath(Item->AssetData.GetSoftObjectPath(), Instance->GetSlotSelectionData(), SlotSelectionItem)
1544 Вызывает Instance->TryRemoveSlotSelection(SlotSelectionItem)
1546 Вызывает Item->PaletteItemKey.Reset()
1548 Вызывает OnCollectionModified()
```

<a id="sym-492921"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1551 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsChanged()
```

AST · строки 1551–1557

```
1553 Если (AssetViewsPanel.IsValid())
1555   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492922"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnPrepareAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1559 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnPrepareAccessory()
```

AST · строки 1559–1583

```
1561 Если (!AssetViewsPanel.IsValid())
1563   Завершает вызов без значения
1566 Объявляет — bool bShouldUpdate = false;
1567 Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SelectedItems = AssetViewsPanel->GetSelectedItems();
1568 Перебор — for (const TSharedPtr<FMetaHumanCharacterAssetViewItem>& SelectedItem : SelectedItems)
1570   Если (SelectedItem.IsValid() && SelectedItem->PaletteItemKey.IsNull())
1572     Вызывает PrepareAsset(SelectedItem)
1573     Обновляет bShouldUpdate операцией |= с !SelectedItem->PaletteItemKey.IsNull()
1577 Если (bShouldUpdate)
1579   Вызывает RebuildPreviewCollection()
1581   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492923"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnUnprepareAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1585 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnUnprepareAccessory()
```

AST · строки 1585–1609

```
1587 Если (!AssetViewsPanel.IsValid())
1589   Завершает вызов без значения
1592 Объявляет — bool bShouldUpdate = false;
1593 Объявляет — const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> SelectedItems = AssetViewsPanel->GetSelectedItems();
1594 Перебор — for (const TSharedPtr<FMetaHumanCharacterAssetViewItem>& SelectedItem : SelectedItems)
1596   Если (SelectedItem.IsValid() && !SelectedItem->PaletteItemKey.IsNull())
1598     Вызывает UnprepareAsset(SelectedItem)
1599     Обновляет bShouldUpdate операцией |= с SelectedItem->PaletteItemKey.IsNull()
1603 Если (bShouldUpdate)
1605   Вызывает RebuildPreviewCollection()
1607   Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492924"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWearAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1611 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWearAccessory()
```

AST · строки 1611–1620

```
1613 Если (AssetViewsPanel.IsValid())
1615   Если (ApplyWearRequest(AssetViewsPanel->GetSelectedItems(), EWearRequest::Wear))
1617     Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492925"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnRemoveAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1622 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnRemoveAccessory()
```

AST · строки 1622–1631

```
1624 Если (AssetViewsPanel.IsValid())
1626   Если (ApplyWearRequest(AssetViewsPanel->GetSelectedItems(), EWearRequest::Unwear))
1628     Вызывает AssetViewsPanel->RequestRefresh()
```

<a id="sym-492926"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1633 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties()
```

AST · строки 1633–1651

```
1635 Если (!AssetViewsPanel.IsValid())
1637   Завершает вызов без значения
1640 Объявляет — TArray<UObject*> Assets;
1642 Вызывает Algo::Transform( AssetViewsPanel->GetSelectedItems(), Assets, [](const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item) { return Item->AssetData.GetAsset(); })
1650 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
```

<a id="sym-492927"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties::__anon9e5676ff1502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1646 · function

```
SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties::__anon9e5676ff1502(const TSharedPtr<FMetaHumanCharacterAssetViewItem>& Item)
```

Лямбда AST · строки 1646–1648

```
1645 Захват лямбды — []
1647 Возвращает Item->AssetData.GetAsset()
```

<a id="sym-492928"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetSlotSelectionItemForGivenItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.cpp, строка 1653 · function

```
void SMetaHumanCharacterEditorWardrobeToolView::GetSlotSelectionItemForGivenItemPath(const FSoftObjectPath & ItemPath,const TArray<FMetaHumanPipelineSlotSelectionData> & InSlotSelectionData,FMetaHumanPipelineSlotSelection & InOutSlotSelectionItem) const
```

AST · строки 1653–1664

```
1655 Перебор — for (const FMetaHumanPipelineSlotSelectionData& SlotSelectionData : InSlotSelectionData)
1657   Объявляет — FEditorOnlyAssetReference OutWardrobeItem;
1658   Если (SlotSelectionData.Selection.SelectedItem.TryGetExternalWardrobeItem(OutWardrobeItem) && OutWardrobeItem.IsValid() && OutWardrobeItem.ToSoftObjectPath() == ItemPath)
1660     Записывает в InOutSlotSelectionItem значение SlotSelectionData.Selection
1661     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-492929"></a>

## SMetaHumanCharacterEditorWardrobeToolView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 35 · function

```
SMetaHumanCharacterEditorWardrobeToolView::SLATE_BEGIN_ARGS(SMetaHumanCharacterEditorWardrobeToolView)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-492930"></a>

## SMetaHumanCharacterEditorWardrobeToolView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 38 · prototype

```
SMetaHumanCharacterEditorWardrobeToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492931"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 44 · prototype

```
FMetaHumanCharacterAssetViewsPanelStatus SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsPanelStatus() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492862)

Комментарий исходника

```
Gets the status parameters of the asset views panel.
```

<a id="sym-492932"></a>

## SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsPanelStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 47 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsPanelStatus(const FMetaHumanCharacterAssetViewsPanelStatus & Status)
```

[Разбор связанной реализации](symbols-0493.md#sym-492863)

Комментарий исходника

```
Sets the status of the asset views panel according to the given parameters.
```

<a id="sym-492933"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsStatusArray

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 50 · prototype

```
TArray<FMetaHumanCharacterAssetViewStatus> SMetaHumanCharacterEditorWardrobeToolView::GetAssetViewsStatusArray() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492864)

Комментарий исходника

```
Gets an array with the status parameters of all the asset views in the panel.
```

<a id="sym-492934"></a>

## SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsStatus

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 53 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::SetAssetViewsStatus(const TArray<FMetaHumanCharacterAssetViewStatus> & StatusArray)
```

[Разбор связанной реализации](symbols-0493.md#sym-492865)

Комментарий исходника

```
Sets the status of the asset views in the panel according to the given array.
```

<a id="sym-492935"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetToolViewNameID

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 56 · prototype

```
const FName & SMetaHumanCharacterEditorWardrobeToolView::GetToolViewNameID() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492866)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492936"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetToolProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 61 · prototype

```
UInteractiveToolPropertySet * SMetaHumanCharacterEditorWardrobeToolView::GetToolProperties() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492867)

Комментарий исходника

```
~ Begin SMetaHumanCharacterEditorToolView interface
```

<a id="sym-492937"></a>

## SMetaHumanCharacterEditorWardrobeToolView::MakeToolView

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 62 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::MakeToolView()
```

[Разбор связанной реализации](symbols-0493.md#sym-492868)

<a id="sym-492938"></a>

## SMetaHumanCharacterEditorWardrobeToolView::NotifyPreChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 66 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0493.md#sym-492869)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-492939"></a>

## SMetaHumanCharacterEditorWardrobeToolView::NotifyPostChange

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 67 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0493.md#sym-492870)

<a id="sym-492940"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PostUndo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 71 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0493.md#sym-492871)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-492941"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PostRedo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 72 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0493.md#sym-492872)

<a id="sym-492942"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewAssetViewsPanelSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 77 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewAssetViewsPanelSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492873)

Комментарий исходника

```
Creates the section widget for showing the Asset Views panel.
```

<a id="sym-492943"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewToolbarSection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 80 · prototype

```
TSharedRef<SWidget> SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeToolViewToolbarSection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492874)

Комментарий исходника

```
Creates the section widget for showing the main toolbar.
```

<a id="sym-492944"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeItemsForCompatibleAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 83 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::CreateWardrobeItemsForCompatibleAssets(const FMetaHumanCharacterAssetsSection & Section)
```

[Разбор связанной реализации](symbols-0493.md#sym-492875)

Комментарий исходника

```
Creates Wardrobe items for all compatible assets in the given section.
```

<a id="sym-492945"></a>

## SMetaHumanCharacterEditorWardrobeToolView::RegisterToolbarCommands

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 86 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::RegisterToolbarCommands()
```

[Разбор связанной реализации](symbols-0493.md#sym-492877)

Комментарий исходника

```
Registers the toolbar command actions.
```

<a id="sym-492946"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 89 · prototype

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeIndividualAssets(const FName & SlotName) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492878)

Комментарий исходника

```
Gets and array of items containing the stored Wardrobe individual assets.
```

<a id="sym-492947"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 92 · prototype

```
TArray<FMetaHumanCharacterAssetsSection> SMetaHumanCharacterEditorWardrobeToolView::GetWardrobeAssetViewsSections(const UMetaHumanCharacter * InCharacter,const UMetaHumanCharacterEditorPipelineSpecification * InSpec) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492881)

Комментарий исходника

```
Gets the sections array for the wardrobe asset views panel.
```

<a id="sym-492948"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 95 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemValid(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492883)

Комментарий исходника

```
True if item is considered valid to be applied in the character
```

<a id="sym-492949"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemCompatible

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 98 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemCompatible(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & Section) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492884)

Комментарий исходника

```
True is the item asset is compatible to the given section. Called when new items are dropped into the wardrobe panel
```

<a id="sym-492950"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemChecked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 101 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemChecked(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492885)

Комментарий исходника

```
True is the item asset is checked.
```

<a id="sym-492951"></a>

## SMetaHumanCharacterEditorWardrobeToolView::IsItemActive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 104 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::IsItemActive(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492886)

Комментарий исходника

```
True is the item asset is active.
```

<a id="sym-492952"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideSlotName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 107 · prototype

```
FName SMetaHumanCharacterEditorWardrobeToolView::OnOverrideSlotName(const FName & SlotName)
```

[Разбор связанной реализации](symbols-0493.md#sym-492887)

Комментарий исходника

```
Called to override the given slot name.
```

<a id="sym-492953"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 110 · prototype

```
FText SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailName(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492888)

Комментарий исходника

```
Called to override the name of the thumbnail
```

<a id="sym-492954"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 113 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnOverrideItemThumbnailBrush(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492889)

Комментарий исходника

```
Called to override the item thumbnail brush.
```

<a id="sym-492955"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 116 · prototype

```
UObject * SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedItem(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0493.md#sym-492891)

Комментарий исходника

```
Called to process a dropped item in the asset views panel.
```

<a id="sym-492956"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 119 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnProcessDroppedFolders(const TArray<FContentBrowserItem> Items,const FMetaHumanCharacterAssetsSection & InSection) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492893)

Комментарий исходника

```
Called to process an array of dropped folders in the asset views panel.
```

<a id="sym-492957"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 122 · prototype

```
TArray<FMetaHumanCharacterAssetViewItem> SMetaHumanCharacterEditorWardrobeToolView::OnPopulateAssetViewsItems(const FMetaHumanCharacterAssetsSection & InSection,const FMetaHumanObserverChanges & InChanges)
```

[Разбор связанной реализации](symbols-0493.md#sym-492897)

Комментарий исходника

```
Called when to populate asset views with items.
```

<a id="sym-492958"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolItemActivated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 125 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolItemActivated(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492900)

Комментарий исходника

```
Called when the given item has been activated.
```

<a id="sym-492959"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolVirtualItemDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 128 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobeToolVirtualItemDeleted(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492901)

Комментарий исходника

```
Called when the given item has been deleted.
```

<a id="sym-492960"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobeToolVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 131 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobeToolVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492902)

Комментарий исходника

```
True if the given item can be deleted.
```

<a id="sym-492961"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 134 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsFolderDeleted(const FMetaHumanCharacterAssetsSection & InSection)
```

[Разбор связанной реализации](symbols-0493.md#sym-492903)

Комментарий исходника

```
Called when the folder has been deleted.
```

<a id="sym-492962"></a>

## SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 137 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::CanDeleteWardrobePathsFolder(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,const FMetaHumanCharacterAssetsSection & InSection) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492907)

Комментарий исходника

```
True if the given folder can be deleted.
```

<a id="sym-492963"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnHandleWardrobeVirtualItem

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 140 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnHandleWardrobeVirtualItem(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492911)

Комментарий исходника

```
Called when the given item has been moved in a virtual folder.
```

<a id="sym-492964"></a>

## SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 150 · prototype

```
bool SMetaHumanCharacterEditorWardrobeToolView::ApplyWearRequest(const TArray<TSharedPtr<FMetaHumanCharacterAssetViewItem>> & Items,EWearRequest WearRequest)
```

[Разбор связанной реализации](symbols-0493.md#sym-492912)

Комментарий исходника

```
Tries to apply wear state to the given items. Returns true if collection was updated, false otherwise
```

<a id="sym-492965"></a>

## SMetaHumanCharacterEditorWardrobeToolView::UpdateAdditionalCharacterSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 153 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::UpdateAdditionalCharacterSettings(const FName & SlotName,TSharedPtr<FMetaHumanCharacterAssetViewItem> Item,bool bUnwear=false)
```

[Разбор связанной реализации](symbols-0493.md#sym-492915)

Комментарий исходника

```
Updates character model settings
```

<a id="sym-492966"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnCollectionModified

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 162 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnCollectionModified()
```

[Разбор связанной реализации](symbols-0493.md#sym-492916)

Комментарий исходника

```
Must be called when the collection or its default instance have been modified.

If the modifications are part of a transaction, this function must be called within the 
scope of the transaction, so that the edits to the Character's collection are also captured
(not just the preview collection).
```

<a id="sym-492967"></a>

## SMetaHumanCharacterEditorWardrobeToolView::RebuildPreviewCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 165 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::RebuildPreviewCollection()
```

[Разбор связанной реализации](symbols-0493.md#sym-492917)

Комментарий исходника

```
Rebuild the preview collection to update the preview viewport
```

<a id="sym-492968"></a>

## SMetaHumanCharacterEditorWardrobeToolView::PrepareAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 168 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::PrepareAsset(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492918)

Комментарий исходника

```
Prepares the asset in the given asset item, if valid.
```

<a id="sym-492969"></a>

## SMetaHumanCharacterEditorWardrobeToolView::UnprepareAsset

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 171 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::UnprepareAsset(TSharedPtr<FMetaHumanCharacterAssetViewItem> Item)
```

[Разбор связанной реализации](symbols-0493.md#sym-492920)

Комментарий исходника

```
Unprepares the asset in the given asset item, if valid.
```

<a id="sym-492970"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 174 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWardrobePathsChanged()
```

[Разбор связанной реализации](symbols-0493.md#sym-492921)

Комментарий исходника

```
Called when the wardrobe paths array in the project settings has changed.
```

<a id="sym-492971"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnPrepareAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 177 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnPrepareAccessory()
```

[Разбор связанной реализации](symbols-0493.md#sym-492922)

Комментарий исходника

```
Called when an accessory is prepared.
```

<a id="sym-492972"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnUnprepareAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 180 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnUnprepareAccessory()
```

[Разбор связанной реализации](symbols-0493.md#sym-492923)

Комментарий исходника

```
Called when an accessory is unprepared.
```

<a id="sym-492973"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnWearAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 183 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnWearAccessory()
```

[Разбор связанной реализации](symbols-0493.md#sym-492924)

Комментарий исходника

```
Called to wear an accessory.
```

<a id="sym-492974"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnRemoveAccessory

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 186 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnRemoveAccessory()
```

[Разбор связанной реализации](symbols-0493.md#sym-492925)

Комментарий исходника

```
Called when an accessory is removed.
```

<a id="sym-492975"></a>

## SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 189 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::OnOpenAccessoryProperties()
```

[Разбор связанной реализации](symbols-0493.md#sym-492926)

Комментарий исходника

```
Called to open accessory properties.
```

<a id="sym-492976"></a>

## SMetaHumanCharacterEditorWardrobeToolView::GetSlotSelectionItemForGivenItemPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Views/SMetaHumanCharacterEditorWardrobeToolView.h, строка 192 · prototype

```
void SMetaHumanCharacterEditorWardrobeToolView::GetSlotSelectionItemForGivenItemPath(const FSoftObjectPath & ItemPath,const TArray<FMetaHumanPipelineSlotSelectionData> & InSlotSelectionData,FMetaHumanPipelineSlotSelection & InOutSlotSelectionItem) const
```

[Разбор связанной реализации](symbols-0493.md#sym-492928)

Комментарий исходника

```
Extracts the SlotSelectionItem for a give ItemPath regardless of SlotName
```

<a id="sym-492977"></a>

## SDNAImportDialogWidget::Construct

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 18 · function

```
void SDNAImportDialogWidget::Construct(const FArguments & InArgs)
```

AST · строки 18–139

```
20 Записывает в MeshTypeOptions значение { MakeShared<FString>(TEXT("Face")), MakeShared<FString>(TEXT("Body")) }
21 Вызывает TextureSelectionOptions.Add(MakeShared<EMetaHumanCharacterSkinPreviewMaterial>(EMetaHumanCharacterSkinPreviewMaterial::Default))
22 Вызывает TextureSelectionOptions.Add(MakeShared<EMetaHumanCharacterSkinPreviewMaterial>(EMetaHumanCharacterSkinPreviewMaterial::Clay))
23 Записывает в CurrentTextureSelection значение TextureSelectionOptions[0]
24 Записывает в SelectedMeshType значение "Face"
27 Вызывает SWindow::Construct(SWindow::FArguments().Title(FText::FromString(TEXT("DNA Import"))) .ClientSize(FVector2D(600, 220)) .SupportsMinimize(false) .SupportsMaximize(false))
33 Вызывает SetContent( SNew(SVerticalBox) // File path row + SVerticalBox::Slot().AutoHeight().Padding(5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.0f) [ SAssignNew(FilePathBox, SEditableTextBox) .HintText(NSLOCTEXT("DNAImport", "FilePathHint", "Select .dna file")) ] + SHorizontalBox::Slot().AutoWidth().Padding(5, 0) [ SNew(SButton) .Text(FText::FromString("Browse")) .OnClicked_Lambda([this]() { OnBrowseButtonClicked(); return FReply::Handled(); }) ] ] // Name row + SVerticalBox::Slot().AutoHeight().Padding(5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString("Name:")) ] + SHorizontalBox::Slot().FillWidth(1.0f).Padding(5, 0) [ SAssignNew(NameBox, SEditableTextBox) ] ] // Path row + SVerticalBox::Slot().AutoHeight().Padding(5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString("Path:")) ] + SHorizontalBox::Slot().FillWidth(1.0f).Padding(5, 0) [ SAssignNew(PathBox, SEditableTextBox) .Text(FText::FromString("/Engine/ImportedMesh")) ] ] // Combo boxes + SVerticalBox::Slot().AutoHeight().Padding(5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(0.5f) [ SAssignNew(MeshTypeComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&MeshTypeOptions) .OnGenerateWidget(this, &SDNAImportDialogWidget::MakeComboWidget) .OnSelectionChanged(this, &SDNAImportDialogWidget::OnMeshTypeChanged) .InitiallySelectedItem(MeshTypeOptions[0]) [ SNew(STextBlock).Text_Lambda([this]() { return FText::FromString(SelectedMeshType); }) ] ] + SHorizontalBox::Slot().FillWidth(0.5f).Padding(5, 0) [ SAssignNew(TextureSelectionComboBox, SComboBox<TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial>>) .OptionsSource(&TextureSelectionOptions) .OnGenerateWidget_Lambda([](TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial> InItem) { FString Label = StaticEnum<EMetaHumanCharacterSkinPreviewMaterial>()->GetDisplayNameTextByValue((int64)*InItem).ToString(); return SNew(STextBlock).Text(FText::FromString(Label)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial> NewSelection, ESelectInfo::Type) { if (NewSelection.IsValid()) { CurrentTextureSelection = NewSelection; } }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(StaticEnum<EMetaHumanCharacterSkinPreviewMaterial>()->GetDisplayNameTextByValue((int64)*CurrentTextureSelection).ToString()); }) ] ] ] // Import button + SVerticalBox::Slot().AutoHeight().Padding(5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().HAlign(HAlign_Left) [ SNew(SButton) .Text(FText::FromString("Import")) .OnClicked(this, &SDNAImportDialogWidget::OnImportClicked) ] ] )
```

<a id="sym-492978"></a>

## SDNAImportDialogWidget::Construct::__anon6db5d3b40102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 50 · function

```
SDNAImportDialogWidget::Construct::__anon6db5d3b40102()
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [this]
51 Вызывает OnBrowseButtonClicked()
52 Возвращает FReply::Handled()
```

<a id="sym-492979"></a>

## SDNAImportDialogWidget::Construct::__anon6db5d3b40202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 98 · function

```
SDNAImportDialogWidget::Construct::__anon6db5d3b40202()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает FText::FromString(SelectedMeshType)
```

<a id="sym-492980"></a>

## SDNAImportDialogWidget::Construct::__anon6db5d3b40302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 106 · function

```
SDNAImportDialogWidget::Construct::__anon6db5d3b40302(TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial> InItem)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — []
107 Объявляет — FString Label = StaticEnum<EMetaHumanCharacterSkinPreviewMaterial>()->GetDisplayNameTextByValue((int64)*InItem).ToString();
108 Возвращает SNew(STextBlock).Text(FText::FromString(Label))
```

<a id="sym-492981"></a>

## SDNAImportDialogWidget::Construct::__anon6db5d3b40402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 111 · function

```
SDNAImportDialogWidget::Construct::__anon6db5d3b40402(TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial> NewSelection, ESelectInfo::Type)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [this]
112 Если (NewSelection.IsValid())
114   Записывает в CurrentTextureSelection значение NewSelection
```

<a id="sym-492982"></a>

## SDNAImportDialogWidget::Construct::__anon6db5d3b40502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 120 · function

```
SDNAImportDialogWidget::Construct::__anon6db5d3b40502()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Возвращает FText::FromString(StaticEnum<EMetaHumanCharacterSkinPreviewMaterial>()->GetDisplayNameTextByValue((int64)*CurrentTextureSelection).ToString())
```

<a id="sym-492983"></a>

## SDNAImportDialogWidget::OnBrowseButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 141 · function

```
void SDNAImportDialogWidget::OnBrowseButtonClicked() const
```

AST · строки 141–156

```
143 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
144 Объявляет — TArray<FString> OutFiles;
145 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
147 Если (DesktopPlatform && DesktopPlatform->OpenFileDialog(ParentWindowHandle, TEXT("Select DNA File"), TEXT(""), TEXT(""), TEXT("DNA files (*.dna)|*.dna"), EFileDialogFlags::None, OutFiles))
150   Если (OutFiles.Num() > 0)
152     Вызывает FilePathBox->SetText(FText::FromString(OutFiles[0]))
153     Вызывает NameBox->SetText(FText::FromString(FPaths::GetBaseFilename(OutFiles[0])))
```

<a id="sym-492984"></a>

## SDNAImportDialogWidget::MakeComboWidget

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 158 · function

```
TSharedRef<SWidget> SDNAImportDialogWidget::MakeComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 158–161

```
160 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-492985"></a>

## SDNAImportDialogWidget::OnMeshTypeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 163 · function

```
void SDNAImportDialogWidget::OnMeshTypeChanged(TSharedPtr<FString> InNewSelection,ESelectInfo::Type)
```

AST · строки 163–169

```
165 Если (InNewSelection.IsValid())
167   Записывает в SelectedMeshType значение *InNewSelection
```

<a id="sym-492986"></a>

## SDNAImportDialogWidget::OnImportClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 171 · function

```
FReply SDNAImportDialogWidget::OnImportClicked()
```

AST · строки 171–176

```
173 Вызывает RequestDestroyWindow()
175 Возвращает FReply::Handled()
```

<a id="sym-492987"></a>

## SDNAImportDialogWidget::GetFilePath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 178 · function

```
FString SDNAImportDialogWidget::GetFilePath() const
```

AST · строки 178–181

```
180 Возвращает FilePathBox.IsValid() ? FilePathBox->GetText().ToString() : FString()
```

<a id="sym-492988"></a>

## SDNAImportDialogWidget::GetImportName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 183 · function

```
FString SDNAImportDialogWidget::GetImportName() const
```

AST · строки 183–186

```
185 Возвращает NameBox.IsValid() ? NameBox->GetText().ToString() : FString()
```

<a id="sym-492989"></a>

## SDNAImportDialogWidget::GetImportPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 188 · function

```
FString SDNAImportDialogWidget::GetImportPath() const
```

AST · строки 188–191

```
190 Возвращает PathBox.IsValid() ? PathBox->GetText().ToString() : FString()
```

<a id="sym-492990"></a>

## SDNAImportDialogWidget::GetMeshType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 193 · function

```
FString SDNAImportDialogWidget::GetMeshType() const
```

AST · строки 193–196

```
195 Возвращает SelectedMeshType
```

<a id="sym-492991"></a>

## SDNAImportDialogWidget::GetSelectedMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.cpp, строка 198 · function

```
TSharedPtr<EMetaHumanCharacterSkinPreviewMaterial> SDNAImportDialogWidget::GetSelectedMaterial()
```

AST · строки 198–201

```
200 Возвращает CurrentTextureSelection
```

<a id="sym-492992"></a>

## SDNAImportDialogWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 17 · function

```
SDNAImportDialogWidget::SLATE_BEGIN_ARGS(SDNAImportDialogWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-492993"></a>

## SDNAImportDialogWidget::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 18 · prototype

```
SDNAImportDialogWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-492994"></a>

## SDNAImportDialogWidget::OnBrowseButtonClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 21 · prototype

```
void SDNAImportDialogWidget::OnBrowseButtonClicked() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492983)

<a id="sym-492995"></a>

## SDNAImportDialogWidget::OnMeshTypeChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 22 · prototype

```
void SDNAImportDialogWidget::OnMeshTypeChanged(TSharedPtr<FString> InNewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0493.md#sym-492985)

<a id="sym-492996"></a>

## SDNAImportDialogWidget::OnImportClicked

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 24 · prototype

```
FReply SDNAImportDialogWidget::OnImportClicked()
```

[Разбор связанной реализации](symbols-0493.md#sym-492986)

<a id="sym-492997"></a>

## SDNAImportDialogWidget::GetFilePath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 26 · prototype

```
FString SDNAImportDialogWidget::GetFilePath() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492987)

<a id="sym-492998"></a>

## SDNAImportDialogWidget::GetImportName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 27 · prototype

```
FString SDNAImportDialogWidget::GetImportName() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492988)

<a id="sym-492999"></a>

## SDNAImportDialogWidget::GetImportPath

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 28 · prototype

```
FString SDNAImportDialogWidget::GetImportPath() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492989)

<a id="sym-493000"></a>

## SDNAImportDialogWidget::GetMeshType

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/UI/Widgets/DNAImportDialogWidget.h, строка 29 · prototype

```
FString SDNAImportDialogWidget::GetMeshType() const
```

[Разбор связанной реализации](symbols-0493.md#sym-492990)

