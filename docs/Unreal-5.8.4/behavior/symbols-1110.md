# Записи 1109001–1110000

[По модулям](README.md) · [Предыдущий том](symbols-1109.md) · [Следующий том](symbols-1111.md)

<a id="sym-1109001"></a>

## MenuExtension_WidgetBlueprintGeneratedClass::ExecuteEditorUtilityEdit

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 61 · function

```
void MenuExtension_WidgetBlueprintGeneratedClass::ExecuteEditorUtilityEdit(const FToolMenuContext & InContext,TArray<FAssetData> AssetData)
```

AST · строки 61–75

```
63 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
65   Если (UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>())
67     Объявляет — TArray<UWidgetBlueprintGeneratedClass*> WidgetBlueprints = Context->LoadSelectedObjects<UWidgetBlueprintGeneratedClass>();
69     Перебор — for (UWidgetBlueprintGeneratedClass* WidgetBlueprint : WidgetBlueprints)
71       Вызывает EditorUtilitySubsystem->SpawnAndRegisterTabGeneratedClass(WidgetBlueprint)
```

<a id="sym-1109002"></a>

## MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 78 · function

```
MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102
```

Лямбда AST · строки 78–112

```
77 Захват лямбды — []
79 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UWidgetBlueprintGeneratedClass::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> SelectedAssets(Context->SelectedAssets); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { // Make sure this BP Generated Class is an actual EUW, and not just a UserWidget. return !(GetParentClass(AssetData) == UEditorUtilityWidget::StaticClass()); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Edit", "Run Editor Utility Widget"); const TAttribute<FText> ToolTip = LOCTEXT("EditorUtilityWidget_EditTooltip", "Opens the tab built by this Editor Utility Widget Blueprint."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityEdit, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction); } } })); }))
```

<a id="sym-1109003"></a>

## MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102::__anon7603447b0202

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 80 · function

```
MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102::__anon7603447b0202()
```

Лямбда AST · строки 80–111

```
79 Захват лямбды — []
81 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
82 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UWidgetBlueprintGeneratedClass::StaticClass());
84 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
85 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { TArray<FAssetData> SelectedAssets(Context->SelectedAssets); const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { // Make sure this BP Generated Class is an actual EUW, and not just a UserWidget. return !(GetParentClass(AssetData) == UEditorUtilityWidget::StaticClass()); }); SelectedAssets.SetNum(EndOfRange); if (!SelectedAssets.IsEmpty()) { const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Edit", "Run Editor Utility Widget"); const TAttribute<FText> ToolTip = LOCTEXT("EditorUtilityWidget_EditTooltip", "Opens the tab built by this Editor Utility Widget Blueprint."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityEdit, MoveTemp(SelectedAssets)); InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-1109004"></a>

## MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102::__anon7603447b0202::__anon7603447b0302

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 86 · function

```
MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102::__anon7603447b0202::__anon7603447b0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 86–110

```
85 Захват лямбды — []
87 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
89   Объявляет — TArray<FAssetData> SelectedAssets(Context->SelectedAssets);
91   Объявляет — const int32 EndOfRange = Algo::StableRemoveIf(SelectedAssets, [](const FAssetData& AssetData) { // Make sure this BP Generated Class is an actual EUW, and not just a UserWidget. return !(GetParentClass(AssetData) == UEditorUtilityWidget::StaticClass()); });
97   Вызывает SelectedAssets.SetNum(EndOfRange)
99   Если (!SelectedAssets.IsEmpty())
101     Объявляет — const TAttribute<FText> Label = LOCTEXT("EditorUtilityWidget_Edit", "Run Editor Utility Widget");
102     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("EditorUtilityWidget_EditTooltip", "Opens the tab built by this Editor Utility Widget Blueprint.");
103     Объявляет — const FSlateIcon Icon = FSlateIcon();
105     Объявляет — FToolUIAction UIAction;
106     Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteEditorUtilityEdit, MoveTemp(SelectedAssets))
107     Вызывает InSection.AddMenuEntry("EditorUtility_Run", Label, ToolTip, Icon, UIAction)
```

<a id="sym-1109005"></a>

## MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102::__anon7603447b0202::__anon7603447b0302::__anon7603447b0402

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 92 · function

```
MenuExtension_WidgetBlueprintGeneratedClass::__anon7603447b0102::__anon7603447b0202::__anon7603447b0302::__anon7603447b0402(const FAssetData& AssetData)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — []
94 Возвращает !(GetParentClass(AssetData) == UEditorUtilityWidget::StaticClass())
```

<a id="sym-1109006"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::UAssetDefinition_WidgetBlueprintGeneratedClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.h, строка 16 · prototype

```
UAssetDefinition_WidgetBlueprintGeneratedClass::UAssetDefinition_WidgetBlueprintGeneratedClass()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108994)

<a id="sym-1109007"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetDisplayName

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.h, строка 20 · prototype

```
FText UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108996)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1109008"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetColor

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.h, строка 21 · prototype

```
FLinearColor UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108997)

<a id="sym-1109009"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.h, строка 22 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1109010"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetCategories

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108999)

<a id="sym-1109011"></a>

## FWidgetBlueprintApplicationMode::FWidgetBlueprintApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationMode.cpp, строка 9 · function

```
FWidgetBlueprintApplicationMode::FWidgetBlueprintApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor,FName InModeName)
```

AST · строки 9–13

```
10 Инициализирует — : FBlueprintEditorApplicationMode(InWidgetEditor, InModeName, FWidgetBlueprintApplicationModes::GetLocalizedMode, false, false) , MyWidgetBlueprintEditor(InWidgetEditor)
12 Пустое тело функции.
```

<a id="sym-1109012"></a>

## FWidgetBlueprintApplicationMode::PreDeactivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationMode.cpp, строка 15 · function

```
void FWidgetBlueprintApplicationMode::PreDeactivateMode()
```

AST · строки 15–19

```
17 Вызывает FBlueprintEditorApplicationMode::PreDeactivateMode()
18 Вызывает OnPreDeactivateMode.Broadcast(*this)
```

<a id="sym-1109013"></a>

## FWidgetBlueprintApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationMode.cpp, строка 21 · function

```
void FWidgetBlueprintApplicationMode::PostActivateMode()
```

AST · строки 21–25

```
23 Вызывает OnPostActivateMode.Broadcast(*this)
24 Вызывает FBlueprintEditorApplicationMode::PostActivateMode()
```

<a id="sym-1109014"></a>

## FWidgetBlueprintApplicationMode::GetBlueprint

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationMode.cpp, строка 27 · function

```
UWidgetBlueprint * FWidgetBlueprintApplicationMode::GetBlueprint() const
```

AST · строки 27–37

```
29 Если ( FWidgetBlueprintEditor* Editor = MyWidgetBlueprintEditor.Pin().Get() )
31   Возвращает Editor->GetWidgetBlueprintObj()
33 Иначе
35   Возвращает NULL
```

<a id="sym-1109015"></a>

## FWidgetBlueprintApplicationMode::GetBlueprintEditor

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationMode.cpp, строка 39 · function

```
TSharedPtr<FWidgetBlueprintEditor> FWidgetBlueprintApplicationMode::GetBlueprintEditor() const
```

Возвращает результат MyWidgetBlueprintEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MyWidgetBlueprintEditor.Pin()
```

<a id="sym-1109016"></a>

## FWidgetBlueprintApplicationModes::GetLocalizedMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationModes.cpp, строка 14 · function

```
FText FWidgetBlueprintApplicationModes::GetLocalizedMode(const FName InMode)
```

AST · строки 14–29

```
16 Если (InMode == FWidgetBlueprintApplicationModes::DesignerMode)
18   Возвращает NSLOCTEXT("WidgetBlueprintModes", "DesignerMode", "Designer")
20 Иначе
20   Если (InMode == FWidgetBlueprintApplicationModes::GraphMode)
22     Возвращает NSLOCTEXT("WidgetBlueprintModes", "GraphMode", "Graph")
24   Иначе
24     Если (InMode == FWidgetBlueprintApplicationModes::PreviewMode)
26       Возвращает NSLOCTEXT("WidgetBlueprintModes", "PreviewMode", "Preview")
28 Возвращает FText::GetEmpty()
```

<a id="sym-1109017"></a>

## FWidgetBlueprintApplicationModes::IsPreviewModeEnabled

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetBlueprintApplicationModes.cpp, строка 38 · function

```
bool FWidgetBlueprintApplicationModes::IsPreviewModeEnabled()
```

AST · строки 38–41

```
40 Возвращает bEnablePreviewMode
```

<a id="sym-1109018"></a>

## FWidgetDesignerApplicationMode::FWidgetDesignerApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.cpp, строка 35 · function

```
FWidgetDesignerApplicationMode::FWidgetDesignerApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor)
```

AST · строки 35–222

```
36 Инициализирует — : FWidgetBlueprintApplicationMode(InWidgetEditor, FWidgetBlueprintApplicationModes::DesignerMode)
39 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_WidgetDesigner", "Widget Designer"))
41 Объявляет — FDisplayMetrics DisplayMetrics;
42 Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
44 Объявляет — const double DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(static_cast<float>(DisplayMetrics.PrimaryDisplayWorkAreaRect.Left), static_cast<float>(DisplayMetrics.PrimaryDisplayWorkAreaRect.Top));
46 Объявляет — const float CenterScale = 0.4f;
47 Объявляет — const FVector2D DisplaySize( DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
50 Объявляет — const FVector2D WindowSize = (CenterScale * DisplaySize) / DPIScale;
52 Объявляет — TSharedPtr<FTabManager::FStack> PaletteTab;
53 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnablePaletteWindow || FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableLibraryWindow)
55   Записывает в PaletteTab значение FTabManager::NewStack() ->SetSizeCoefficient(0.5f)
58   Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnablePaletteWindow)
60     Вызывает PaletteTab->SetForegroundTab(FPaletteTabSummoner::TabID) ->AddTab(FPaletteTabSummoner::TabID, ETabState::OpenedTab)
63   Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableLibraryWindow)
65     Вызывает PaletteTab->AddTab(FLibraryTabSummoner::TabID, ETabState::OpenedTab)
69 Объявляет — TSharedPtr<FTabManager::FStack> EnableHierarchyTab;
70 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableHierarchyWindow || FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableBindWidgetWindow)
72   Записывает в EnableHierarchyTab значение FTabManager::NewStack() ->SetSizeCoefficient(0.5f)
75   Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableHierarchyWindow)
77     Вызывает EnableHierarchyTab->SetForegroundTab(FHierarchyTabSummoner::TabID) ->AddTab(FHierarchyTabSummoner::TabID, ETabState::OpenedTab)
81   Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableBindWidgetWindow)
83     Вызывает EnableHierarchyTab->AddTab(FBindWidgetTabSummoner::TabID, ETabState::OpenedTab)
87 Объявляет — TSharedRef<FTabManager::FArea> MainArea = FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal);
89 Если (PaletteTab || EnableHierarchyTab)
91   Объявляет — TSharedRef<FTabManager::FSplitter> LeftSplit = FTabManager::NewSplitter() ->SetSizeCoefficient(0.15f) ->SetOrientation(Orient_Vertical);
94   Если (PaletteTab)
96     Вызывает LeftSplit->Split(PaletteTab.ToSharedRef())
98   Если (EnableHierarchyTab)
100     Вызывает LeftSplit->Split(EnableHierarchyTab.ToSharedRef())
102   Вызывает MainArea->Split(LeftSplit)
105 Вызывает MainArea->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.85f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.7f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.05f) ->AddTab(FDesignerTabSummoner::ToolPaletteTabID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.80f) ->AddTab(FDesignerTabSummoner::TabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.35f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FDetailsTabSummoner::TabID, ETabState::OpenedTab) ) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->SetForegroundTab(FAnimationTabSummoner::TabID) ->AddTab(FAnimationTabSummoner::TabID, ETabState::ClosedTab) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab) ) )
151 Записывает в TabLayout значение FTabManager::NewLayout("WidgetBlueprintEditor_Designer_Layout_v4_8") ->AddArea ( MainArea ) ->AddArea ( // Sequencer popup FTabManager::NewArea(WindowSize) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab("SequencerGraphEditor", ETabState::ClosedTab) ) )
171 Вызывает TabFactories.RegisterFactory(MakeShareable(new FDetailsTabSummoner(InWidgetEditor)))
172 Вызывает TabFactories.RegisterFactory(MakeShareable(new FDesignerTabSummoner(InWidgetEditor)))
173 Вызывает TabFactories.RegisterFactory(MakeShareable(new FCompilerResultsSummoner(InWidgetEditor)))
174 Вызывает TabFactories.RegisterFactory(MakeShareable(new FAnimationTabSummoner(InWidgetEditor)))
175 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableHierarchyWindow)
177   Вызывает TabFactories.RegisterFactory(MakeShareable(new FHierarchyTabSummoner(InWidgetEditor)))
179 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableBindWidgetWindow)
181   Вызывает TabFactories.RegisterFactory(MakeShareable(new FBindWidgetTabSummoner(InWidgetEditor)))
183 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnablePaletteWindow)
185   Вызывает TabFactories.RegisterFactory(MakeShareable(new FPaletteTabSummoner(InWidgetEditor)))
187 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableLibraryWindow)
189   Вызывает TabFactories.RegisterFactory(MakeShareable(new FLibraryTabSummoner(InWidgetEditor)))
191 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(InWidgetEditor)->bEnableNavigationSimulationWindow)
193   Вызывает TabFactories.RegisterFactory(MakeShareable(new FNavigationTabSummoner(InWidgetEditor)))
196 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
197 Вызывает UMGEditorModule.OnRegisterTabsForEditor().Broadcast(*this, TabFactories)
201 Если (LayoutExtender)
203   Вызывает UMGEditorModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
204   Вызывает TabLayout->ProcessExtensions(*LayoutExtender)
208 Записывает в ToolbarExtender значение UMGEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders()
210 Вызывает InWidgetEditor->GetWidgetToolbarBuilder()->AddWidgetBlueprintEditorModesToolbar(ToolbarExtender)
211 Вызывает InWidgetEditor->RegisterModeToolbarIfUnregistered(GetModeName())
213 Объявляет — FName OutParentToolbarName;
214 Объявляет — FName ToolBarname = InWidgetEditor->GetToolMenuToolbarNameForMode(GetModeName(), OutParentToolbarName);
215 Если (UToolMenu* Toolbar = UToolMenus::Get()->FindMenu(ToolBarname))
217   Вызывает InWidgetEditor->GetWidgetToolbarBuilder()->AddWidgetReflector(Toolbar)
218   Вызывает InWidgetEditor->GetWidgetToolbarBuilder()->AddToolPalettes(Toolbar)
219   Вызывает InWidgetEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
220   Вызывает InWidgetEditor->GetToolbarBuilder()->AddDebuggingToolbar(Toolbar)
```

<a id="sym-1109019"></a>

## FWidgetDesignerApplicationMode::RegisterTabFactories

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.cpp, строка 224 · function

```
void FWidgetDesignerApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 224–230

```
226 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BP = GetBlueprintEditor();
228 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
229 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-1109020"></a>

## FWidgetDesignerApplicationMode::PreDeactivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.cpp, строка 232 · function

```
void FWidgetDesignerApplicationMode::PreDeactivateMode()
```

AST · строки 232–246

```
236 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BP = GetBlueprintEditor();
237 Если (TSharedPtr<FTabManager> TabManager = BP->GetTabManager())
239   Если (TSharedPtr<SDockTab> PaletteTab = TabManager->FindExistingLiveTab(FDesignerTabSummoner::ToolPaletteTabID))
241     Вызывает PaletteTab->RequestCloseTab()
245 Вызывает OnPreDeactivateMode.Broadcast(*this)
```

<a id="sym-1109021"></a>

## FWidgetDesignerApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.cpp, строка 248 · function

```
void FWidgetDesignerApplicationMode::PostActivateMode()
```

AST · строки 248–281

```
251 Вызывает OnPostActivateMode.Broadcast(*this)
253 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BP = GetBlueprintEditor();
255 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(BP)->bEnableWidgetAnimationEditor)
257   Объявляет — FWidgetDrawerConfig WidgetAnimSequencerDrawer(FAnimationTabSummoner::WidgetAnimSequencerDrawerID);
258   Вызывает WidgetAnimSequencerDrawer.GetDrawerContentDelegate.BindSP(BP.Get(), &FWidgetBlueprintEditor::OnGetWidgetAnimSequencer)
259   Вызывает WidgetAnimSequencerDrawer.OnDrawerOpenedDelegate.BindSP(BP.Get(), &FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerOpened)
260   Вызывает WidgetAnimSequencerDrawer.OnDrawerDismissedDelegate.BindSP(BP.Get(), &FWidgetBlueprintEditor::OnWidgetAnimDrawerSequencerDismissed)
261   Записывает в WidgetAnimSequencerDrawer.ButtonText значение LOCTEXT("StatusBar_WidgetAnimSequencer", "Animations")
262   Записывает в WidgetAnimSequencerDrawer.ToolTipText значение LOCTEXT("StatusBar_WidgetAnimSequencerToolTip", "Opens animation sequencer (Ctrl+Shift+Space Bar).")
263   Записывает в WidgetAnimSequencerDrawer.Icon значение FAppStyle::Get().GetBrush("UMGEditor.AnimTabIcon")
264   Вызывает BP->RegisterDrawer(MoveTemp(WidgetAnimSequencerDrawer), 1)
268 Перебор — for (TSharedPtr<FUICommandInfo>& Command : BP->ToolPaletteCommands)
270   Если (Command && BP->GetToolkitCommands()->GetCheckState(Command.ToSharedRef()) == ECheckBoxState::Checked)
272     Вызывает BP->GetToolkitCommands()->TryExecuteAction(Command.ToSharedRef())
276     Вызывает BP->GetToolkitCommands()->TryExecuteAction(Command.ToSharedRef())
280 Вызывает BP->OnEnteringDesigner()
```

<a id="sym-1109022"></a>

## FWidgetDesignerApplicationMode::FWidgetDesignerApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.h, строка 14 · prototype

```
FWidgetDesignerApplicationMode::FWidgetDesignerApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109018)

<a id="sym-1109023"></a>

## FWidgetDesignerApplicationMode::RegisterTabFactories

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.h, строка 17 · prototype

```
void FWidgetDesignerApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109019)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1109024"></a>

## FWidgetDesignerApplicationMode::PreDeactivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.h, строка 18 · prototype

```
void FWidgetDesignerApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109020)

<a id="sym-1109025"></a>

## FWidgetDesignerApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetDesignerApplicationMode.h, строка 19 · prototype

```
void FWidgetDesignerApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109021)

<a id="sym-1109026"></a>

## FWidgetGraphApplicationMode::FWidgetGraphApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetGraphApplicationMode.cpp, строка 16 · function

```
FWidgetGraphApplicationMode::FWidgetGraphApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor)
```

AST · строки 16–96

```
17 Инициализирует — : FWidgetBlueprintApplicationMode(InWidgetEditor, FWidgetBlueprintApplicationModes::GraphMode)
19 Записывает в TabLayout значение FTabManager::NewLayout( "WidgetBlueprintEditor_Graph_Layout_v2x1" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.70f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.80f ) ->AddTab( "Document", ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab ) ->AddTab( FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->AddTab( FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab ) ) ) ) )
72 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::GetModuleChecked<IUMGEditorModule>("UMGEditor");
73 Вызывает UMGEditorModule.OnRegisterTabsForEditor().Broadcast(*this, TabFactories)
77 Если (LayoutExtender)
79   Вызывает UMGEditorModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
80   Вызывает TabLayout->ProcessExtensions(*LayoutExtender)
83 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
84 Вызывает InWidgetEditor->GetWidgetToolbarBuilder()->AddWidgetBlueprintEditorModesToolbar(ToolbarExtender)
85 Вызывает InWidgetEditor->RegisterModeToolbarIfUnregistered(GetModeName())
87 Объявляет — FName OutParentToolbarName;
88 Объявляет — FName ToolBarname = InWidgetEditor->GetToolMenuToolbarNameForMode(GetModeName(), OutParentToolbarName);
89 Если (UToolMenu* Toolbar = UToolMenus::Get()->FindMenu(ToolBarname))
91   Вызывает InWidgetEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
92   Вызывает InWidgetEditor->GetToolbarBuilder()->AddScriptingToolbar(Toolbar)
93   Вызывает InWidgetEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
94   Вызывает InWidgetEditor->GetToolbarBuilder()->AddDebuggingToolbar(Toolbar)
```

<a id="sym-1109027"></a>

## FWidgetGraphApplicationMode::RegisterTabFactories

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetGraphApplicationMode.cpp, строка 98 · function

```
void FWidgetGraphApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 98–106

```
100 Объявляет — TSharedPtr<FBlueprintEditor> BP = GetBlueprintEditor();
102 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
103 Вызывает BP->PushTabFactories(CoreTabFactories)
104 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
105 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-1109028"></a>

## FWidgetGraphApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetGraphApplicationMode.cpp, строка 108 · function

```
void FWidgetGraphApplicationMode::PostActivateMode()
```

AST · строки 108–125

```
110 Вызывает FWidgetBlueprintApplicationMode::PostActivateMode()
111 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BP = GetBlueprintEditor();
114 Объявляет — const TSet<FWidgetReference>& Selected = BP->GetSelectedWidgets();
115 Если (Selected.Num() == 1)
117   Перебор — for (const FWidgetReference& WidgetRef : Selected)
119     Если (WidgetRef.IsValid())
121       Вызывает BP->SelectGraphActionItemByName(WidgetRef.GetPreview()->GetFName())
```

<a id="sym-1109029"></a>

## FWidgetGraphApplicationMode::FWidgetGraphApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetGraphApplicationMode.h, строка 14 · prototype

```
FWidgetGraphApplicationMode::FWidgetGraphApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109026)

<a id="sym-1109030"></a>

## FWidgetGraphApplicationMode::RegisterTabFactories

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetGraphApplicationMode.h, строка 17 · prototype

```
void FWidgetGraphApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109027)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1109031"></a>

## FWidgetGraphApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetGraphApplicationMode.h, строка 18 · prototype

```
void FWidgetGraphApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109028)

<a id="sym-1109032"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::FWidgetPreviewApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.cpp, строка 17 · function

```
UE::UMG::Editor::FWidgetPreviewApplicationMode::FWidgetPreviewApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor)
```

AST · строки 17–59

```
18 Инициализирует — : FWidgetBlueprintApplicationMode(InWidgetEditor, FWidgetBlueprintApplicationModes::PreviewMode)
20 Записывает в TabLayout значение FTabManager::NewLayout( "WidgetBlueprintEditor_Preview_Layout_v1" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(FWidgetPreviewTabSummoner::TabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->AddTab(FPreviewDetailsTabSummoner::TabID, ETabState::OpenedTab) ) ) )
45 Вызывает TabFactories.RegisterFactory(MakeShareable(new FWidgetPreviewTabSummoner(InWidgetEditor)))
46 Вызывает TabFactories.RegisterFactory(MakeShareable(new FPreviewDetailsTabSummoner(InWidgetEditor)))
49 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
50 Вызывает UMGEditorModule.OnRegisterTabsForEditor().Broadcast(*this, TabFactories)
52 Записывает в ToolbarExtender значение UMGEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders()
53 Вызывает InWidgetEditor->GetWidgetToolbarBuilder()->AddWidgetBlueprintEditorModesToolbar(ToolbarExtender)
55 Если (UToolMenu* Toolbar = InWidgetEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
57   Вызывает InWidgetEditor->GetWidgetToolbarBuilder()->AddWidgetReflector(Toolbar)
```

<a id="sym-1109033"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::RegisterTabFactories

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.cpp, строка 61 · function

```
void UE::UMG::Editor::FWidgetPreviewApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 61–67

```
63 Объявляет — TSharedPtr<FBlueprintEditor> BP = GetBlueprintEditor();
65 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
66 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-1109034"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.cpp, строка 69 · function

```
void UE::UMG::Editor::FWidgetPreviewApplicationMode::PostActivateMode()
```

AST · строки 69–72

```
70 Пустое тело функции.
```

<a id="sym-1109035"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::FWidgetPreviewApplicationMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.h, строка 14 · prototype

```
UE::UMG::Editor::FWidgetPreviewApplicationMode::FWidgetPreviewApplicationMode(TSharedPtr<FWidgetBlueprintEditor> InWidgetEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109032)

<a id="sym-1109036"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::IsDebugModeEnabled

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.h, строка 16 · prototype

```
bool UE::UMG::Editor::FWidgetPreviewApplicationMode::IsDebugModeEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1109037"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::RegisterTabFactories

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.h, строка 19 · prototype

```
void UE::UMG::Editor::FWidgetPreviewApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109033)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1109038"></a>

## UE::UMG::Editor::FWidgetPreviewApplicationMode::PostActivateMode

Source/Editor/UMGEditor/Private/BlueprintModes/WidgetPreviewApplicationMode.h, строка 20 · prototype

```
void UE::UMG::Editor::FWidgetPreviewApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109034)

<a id="sym-1109039"></a>

## FAssetThumbnailWidgetSettings::ToThumbnailConfig

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 16 · function

```
FAssetThumbnailConfig FAssetThumbnailWidgetSettings::ToThumbnailConfig() const
```

AST с фрагментами · строки 16–36

```
18 Объявляет — FAssetThumbnailConfig Result;
19 Записывает в Result.bForceGenericThumbnail значение bForceGenericThumbnail
20 Записывает в Result.bAllowHintText значение bAllowHintText
21 Записывает в Result.bAllowRealTimeOnHovered значение bAllowRealTimeOnHovered
22 Записывает в Result.AllowAssetSpecificThumbnailOverlay значение bAllowAssetSpecificThumbnailOverlay
23 Записывает в Result.ThumbnailLabel значение static_cast<EThumbnailLabel::Type>(ThumbnailLabel)
24 Записывает в Result.HighlightedText значение TAttribute<FText>::CreateLambda([Delegate = HighlightedTextDelegate]() { return Delegate.IsBound() ? Delegate.Execute() : FText::GetEmpty(); })
28 Записывает в Result.HintColorAndOpacity значение HintColorAndOpacity
29 Записывает в Result.AssetTypeColorOverride значение bOverrideAssetTypeColor ? AssetTypeColorOverride : TOptional<FLinearColor>()
30 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Result.Padding = Padding;
32 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Result.GenericThumbnailSize = GenericThumbnailSize;
34 Записывает в Result.ColorStripOrientation значение static_cast<EThumbnailColorStripOrientation>(ColorStripOrientation)
35 Возвращает Result
```

<a id="sym-1109040"></a>

## FAssetThumbnailWidgetSettings::ToThumbnailConfig::__anon04e6e7320102

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 25 · function

```
FAssetThumbnailWidgetSettings::ToThumbnailConfig::__anon04e6e7320102()
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [Delegate = HighlightedTextDelegate]
26 Возвращает Delegate.IsBound() ? Delegate.Execute() : FText::GetEmpty()
```

<a id="sym-1109041"></a>

## UAssetThumbnailWidget::SetThumbnailSettings

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 37 · function

```
void UAssetThumbnailWidget::SetThumbnailSettings(const FAssetThumbnailWidgetSettings & InThumbnailSettings)
```

AST · строки 37–41

```
39 Записывает в ThumbnailSettings значение InThumbnailSettings
40 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-1109042"></a>

## UAssetThumbnailWidget::SetAsset

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 43 · function

```
void UAssetThumbnailWidget::SetAsset(const FAssetData & AssetData)
```

AST · строки 43–47

```
45 Записывает в AssetToShow значение AssetData
46 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-1109043"></a>

## UAssetThumbnailWidget::SetAssetByObject

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 49 · function

```
void UAssetThumbnailWidget::SetAssetByObject(UObject * Object)
```

AST · строки 49–53

```
51 Записывает в AssetToShow значение Object
52 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-1109044"></a>

## UAssetThumbnailWidget::SetResolution

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 55 · function

```
void UAssetThumbnailWidget::SetResolution(const FIntPoint & InResolution)
```

AST · строки 55–59

```
57 Записывает в Resolution значение InResolution
58 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-1109045"></a>

## UAssetThumbnailWidget::SynchronizeProperties

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 61 · function

```
void UAssetThumbnailWidget::SynchronizeProperties()
```

AST · строки 61–65

```
63 Вызывает Super::SynchronizeProperties()
64 Вызывает UpdateNativeAssetThumbnailWidget()
```

<a id="sym-1109046"></a>

## UAssetThumbnailWidget::ReleaseSlateResources

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 67 · function

```
void UAssetThumbnailWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 67–72

```
69 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
70 Вызывает DisplayedWidget.Reset()
71 Вызывает ThumbnailRenderer.Reset()
```

<a id="sym-1109047"></a>

## UAssetThumbnailWidget::RebuildWidget

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 74 · function

```
TSharedRef<SWidget> UAssetThumbnailWidget::RebuildWidget()
```

AST · строки 74–83

```
76 Записывает в DisplayedWidget значение SNew(SBorder) .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder"))
81 Вызывает UpdateNativeAssetThumbnailWidget()
82 Возвращает DisplayedWidget.ToSharedRef()
```

<a id="sym-1109048"></a>

## UAssetThumbnailWidget::GetPaletteCategory

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 85 · function

```
const FText UAssetThumbnailWidget::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Editor", "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает LOCTEXT("Editor", "Editor")
```

<a id="sym-1109049"></a>

## UAssetThumbnailWidget::UpdateNativeAssetThumbnailWidget

Source/Editor/UMGEditor/Private/Components/AssetThumbnailWidget.cpp, строка 90 · function

```
void UAssetThumbnailWidget::UpdateNativeAssetThumbnailWidget()
```

AST · строки 90–115

```
92 Если (!DisplayedWidget)
94   Завершает вызов без значения
97 Объявляет — const bool bCreateNewThumbnailRenderer = AssetToShow.IsValid() && (!ThumbnailRenderer || ThumbnailRenderer->GetSize() != Resolution);
98 Если (bCreateNewThumbnailRenderer)
100   Записывает в ThumbnailRenderer значение MakeShared<FAssetThumbnail>(AssetToShow, FMath::Clamp(Resolution.X, 1, 1024), FMath::Clamp(Resolution.Y, 1, 1024), UThumbnailManager::Get().GetSharedThumbnailPool())
102 Иначе
102   Если (ThumbnailRenderer && (AssetToShow.IsValid() && ThumbnailRenderer->GetAssetData() != AssetToShow))
104     Вызывает ThumbnailRenderer->SetAsset(AssetToShow)
107 Если (ThumbnailRenderer)
109   Вызывает DisplayedWidget->SetContent(ThumbnailRenderer->MakeThumbnailWidget(ThumbnailSettings.ToThumbnailConfig()))
111 Иначе
113   Вызывает DisplayedWidget->SetContent(SNew(STextBlock).Text(LOCTEXT("NoAssetData", "Call SetThumbnailAsset")))
```

<a id="sym-1109050"></a>

## SAnchorPreviewWidget::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 64 · function

```
SAnchorPreviewWidget::SLATE_BEGIN_ARGS(SAnchorPreviewWidget)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1109051"></a>

## SAnchorPreviewWidget::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 65 · function

```
SAnchorPreviewWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 65–128

```
74 Записывает в bIsHovered значение false
75 Записывает в ResizeCurve значение FCurveSequence(0, 0.40f)
77 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SAnchorPreviewWidget::UpdateAnimation))
79 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleSharpButton") .ButtonColorAndOpacity(FLinearColor(FColor(40, 40, 40))) .OnClicked(this, &SAnchorPreviewWidget::OnAnchorClicked, AnchorsHandle, AlignmentHandle, OffsetsHandle, Anchors) .AddMetaData<FTagMetaData>(FTagMetaData(FName{ LabelText.ToString() })) .ContentPadding(FMargin(2.0f, 2.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("UMGEditor.AnchorGrid")) .Padding(0) [ SNew(SBox) .WidthOverride(64.0f) .HeightOverride(64.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(this, &SAnchorPreviewWidget::GetCurrentWidth) .HeightOverride(this, &SAnchorPreviewWidget::GetCurrentHeight) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("AnimatedAnchorPreviewBox"))) [ SNew(SBorder) .Padding(1) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors(Anchors) .Offset(FMargin(0.0f, 0.0f, Anchors.IsStretchedHorizontal() ? 0.0f : 15.0f, Anchors.IsStretchedVertical() ? 0.0f : 15.0f)) .Alignment(FVector2D(Anchors.IsStretchedHorizontal() ? 0.0f : Anchors.Minimum.X, Anchors.IsStretchedVertical() ? 0.0f : Anchors.Minimum.Y)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("UMGEditor.AnchoredWidget")) ] ] ] ] ] ] ] ]
```

<a id="sym-1109052"></a>

## SAnchorPreviewWidget::UpdateAnimation

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 130 · function

```
EActiveTimerReturnType SAnchorPreviewWidget::UpdateAnimation(double InCurrentTime,float InDeltaTime)
```

AST · строки 130–153

```
132 Если ( bIsHovered )
134   Если ( !ResizeCurve.IsPlaying() )
136     Если ( ResizeCurve.IsAtStart() )
138       Вызывает ResizeCurve.Play( this->AsShared() )
140     Иначе
140       Если ( ResizeCurve.IsAtEnd() )
142         Вызывает ResizeCurve.Reverse()
147 Иначе
147   Если ( !ResizeCurve.IsAtStart() && !ResizeCurve.IsInReverse() )
149     Вызывает ResizeCurve.Reverse()
152 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1109053"></a>

## SAnchorPreviewWidget::OnMouseEnter

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 155 · function

```
void SAnchorPreviewWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Выполняет присваивание bIsHovered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в bIsHovered значение true
```

<a id="sym-1109054"></a>

## SAnchorPreviewWidget::OnMouseLeave

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 160 · function

```
void SAnchorPreviewWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Выполняет присваивание bIsHovered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в bIsHovered значение false
```

<a id="sym-1109055"></a>

## SAnchorPreviewWidget::GetCurrentWidth

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 166 · function

```
FOptionalSize SAnchorPreviewWidget::GetCurrentWidth() const
```

AST · строки 166–169

```
168 Возвращает 48 + ( 16 * ResizeCurve.GetLerp() )
```

<a id="sym-1109056"></a>

## SAnchorPreviewWidget::GetCurrentHeight

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 171 · function

```
FOptionalSize SAnchorPreviewWidget::GetCurrentHeight() const
```

AST · строки 171–174

```
173 Возвращает 48 + ( 16 * ResizeCurve.GetLerp() )
```

<a id="sym-1109057"></a>

## SAnchorPreviewWidget::OnAnchorClicked

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 176 · function

```
FReply SAnchorPreviewWidget::OnAnchorClicked(TSharedPtr<IPropertyHandle> AnchorsHandle,TSharedPtr<IPropertyHandle> AlignmentHandle,TSharedPtr<IPropertyHandle> OffsetsHandle,FAnchors Anchors)
```

AST · строки 176–211

```
182 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAnchors", "Changed Anchors"));
185 Объявляет — const FString Value = FString::Printf(TEXT("(Minimum=(X=%f,Y=%f),Maximum=(X=%f,Y=%f))"), Anchors.Minimum.X, Anchors.Minimum.Y, Anchors.Maximum.X, Anchors.Maximum.Y);
186 Вызывает AnchorsHandle->SetValueFromFormattedString(Value)
190 Если ( FSlateApplication::Get().GetModifierKeys().IsShiftDown() )
192   Объявляет — const FString Value = FString::Printf(TEXT("(X=%f,Y=%f)"), Anchors.IsStretchedHorizontal() ? 0.0f : Anchors.Minimum.X, Anchors.IsStretchedVertical() ? 0.0f : Anchors.Minimum.Y);
193   Вызывает AlignmentHandle->SetValueFromFormattedString(Value)
197 Если ( FSlateApplication::Get().GetModifierKeys().IsControlDown() )
199   Объявляет — TArray<void*> RawOffsetData;
200   Вызывает OffsetsHandle->AccessRawData(RawOffsetData)
201   Объявляет — FMargin* Offsets = reinterpret_cast<FMargin*>( RawOffsetData[0] );
203   Объявляет — const FString Value = FString::Printf(TEXT("(Left=%f,Top=%f,Right=%f,Bottom=%f)"), 0.0f, 0.0f, Anchors.IsStretchedHorizontal() ? 0.0f : Offsets->Right, Anchors.IsStretchedVertical() ? 0.0f : Offsets->Bottom);
204   Вызывает OffsetsHandle->SetValueFromFormattedString(Value)
208 Вызывает FSlateApplication::Get().DismissAllMenus()
210 Возвращает FReply::Handled()
```

<a id="sym-1109058"></a>

## FCanvasSlotCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 223 · function

```
void FCanvasSlotCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-1109059"></a>

## FCanvasSlotCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 227 · function

```
void FCanvasSlotCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 227–232

```
229 Вызывает CustomizeLayoutData(PropertyHandle, ChildBuilder, CustomizationUtils)
231 Вызывает FillOutChildren(PropertyHandle, ChildBuilder, CustomizationUtils)
```

<a id="sym-1109060"></a>

## FCanvasSlotCustomization::FillOutChildren

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 234 · function

```
void FCanvasSlotCustomization::FillOutChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 234–257

```
237 Объявляет — uint32 NumChildren;
238 Вызывает PropertyHandle->GetNumChildren(NumChildren)
240 Цикл — for ( uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++ )
242   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
243   Если ( ChildHandle->IsCustomized() )
245     Переходит к следующей итерации — continue;
248   Если ( ChildHandle->GetProperty() == NULL )
250     Вызывает FillOutChildren(ChildHandle, ChildBuilder, CustomizationUtils)
252   Иначе
254     Вызывает ChildBuilder.AddProperty(ChildHandle)
```

<a id="sym-1109061"></a>

## FCanvasSlotCustomization::CustomizeLayoutData

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 259 · function

```
void FCanvasSlotCustomization::CustomizeLayoutData(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST с фрагментами · строки 259–277

```
261 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName LayoutDataName = GET_MEMBER_NAME_CHECKED(UCanvasPanelSlot, LayoutData);
263 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<IPropertyHandle> LayoutData = PropertyHandle->GetChildHandle(LayoutDataName);
266 Если ( LayoutData.IsValid() )
268   Вызывает LayoutData->MarkHiddenByCustomization()
270   Вызывает CustomizeAnchors(LayoutData, ChildBuilder, CustomizationUtils)
271   Вызывает CustomizeOffsets(LayoutData, ChildBuilder, CustomizationUtils)
273   Объявляет — TSharedPtr<IPropertyHandle> AlignmentHandle = LayoutData->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnchorData, Alignment));
274   Вызывает AlignmentHandle->MarkHiddenByCustomization()
275   Вызывает ChildBuilder.AddProperty(AlignmentHandle.ToSharedRef())
```

<a id="sym-1109062"></a>

## FCanvasSlotCustomization::CustomizeOffsets

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 279 · function

```
void FCanvasSlotCustomization::CustomizeOffsets(TSharedPtr<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 279–305

```
281 Объявляет — TSharedPtr<IPropertyHandle> OffsetsHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnchorData, Offsets));
282 Объявляет — TSharedPtr<IPropertyHandle> AnchorsHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnchorData, Anchors));
284 Вызывает OffsetsHandle->MarkHiddenByCustomization()
286 Объявляет — TSharedPtr<IPropertyHandle> LeftHandle = OffsetsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMargin, Left));
287 Объявляет — TSharedPtr<IPropertyHandle> TopHandle = OffsetsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMargin, Top));
288 Объявляет — TSharedPtr<IPropertyHandle> RightHandle = OffsetsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMargin, Right));
289 Объявляет — TSharedPtr<IPropertyHandle> BottomHandle = OffsetsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMargin, Bottom));
291 Объявляет — IDetailPropertyRow& LeftRow = ChildBuilder.AddProperty(LeftHandle.ToSharedRef());
292 Объявляет — IDetailPropertyRow& TopRow = ChildBuilder.AddProperty(TopHandle.ToSharedRef());
293 Объявляет — IDetailPropertyRow& RightRow = ChildBuilder.AddProperty(RightHandle.ToSharedRef());
294 Объявляет — IDetailPropertyRow& BottomRow = ChildBuilder.AddProperty(BottomHandle.ToSharedRef());
296 Объявляет — TAttribute<FText> LeftLabel = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FCanvasSlotCustomization::GetOffsetLabel, PropertyHandle, Orient_Horizontal, LOCTEXT("PositionX", "Position X"), LOCTEXT("OffsetLeft", "Offset Left")));
297 Объявляет — TAttribute<FText> TopLabel = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FCanvasSlotCustomization::GetOffsetLabel, PropertyHandle, Orient_Vertical, LOCTEXT("PositionY", "Position Y"), LOCTEXT("OffsetTop", "Offset Top")));
298 Объявляет — TAttribute<FText> RightLabel = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FCanvasSlotCustomization::GetOffsetLabel, PropertyHandle, Orient_Horizontal, LOCTEXT("SizeX", "Size X"), LOCTEXT("OffsetRight", "Offset Right")));
299 Объявляет — TAttribute<FText> BottomLabel = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FCanvasSlotCustomization::GetOffsetLabel, PropertyHandle, Orient_Vertical, LOCTEXT("SizeY", "Size Y"), LOCTEXT("OffsetBottom", "Offset Bottom")));
301 Вызывает CreateEditorWithDynamicLabel(LeftRow, LeftLabel)
302 Вызывает CreateEditorWithDynamicLabel(TopRow, TopLabel)
303 Вызывает CreateEditorWithDynamicLabel(RightRow, RightLabel)
304 Вызывает CreateEditorWithDynamicLabel(BottomRow, BottomLabel)
```

<a id="sym-1109063"></a>

## FCanvasSlotCustomization::CreateEditorWithDynamicLabel

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 307 · function

```
void FCanvasSlotCustomization::CreateEditorWithDynamicLabel(IDetailPropertyRow & PropertyRow,TAttribute<FText> TextAttribute)
```

AST · строки 307–325

```
309 Объявляет — TSharedPtr<SWidget> NameWidget;
310 Объявляет — TSharedPtr<SWidget> ValueWidget;
311 Объявляет — FDetailWidgetRow Row;
312 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
314 Операция — PropertyRow.CustomWidget(/*bShowChildren*/ true) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(TextAttribute) ] .ValueContent() [ ValueWidget.ToSharedRef() ]
```

<a id="sym-1109064"></a>

## FCanvasSlotCustomization::GetOffsetLabel

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 327 · function

```
FText FCanvasSlotCustomization::GetOffsetLabel(TSharedPtr<IPropertyHandle> PropertyHandle,EOrientation Orientation,FText NonStretchingLabel,FText StretchingLabel)
```

AST · строки 327–349

```
329 Объявляет — TArray<UObject*> Objects;
330 Вызывает PropertyHandle->GetOuterObjects(Objects)
332 Если ( Objects.Num() == 1 && Objects[0] != nullptr )
334   Объявляет — TArray<void*> RawData;
335   Вызывает PropertyHandle->AccessRawData(RawData)
337   Объявляет — FAnchorData* AnchorData = reinterpret_cast<FAnchorData*>( RawData[0] );
339   Объявляет — const bool bStretching = ( Orientation == Orient_Horizontal && AnchorData->Anchors.IsStretchedHorizontal() ) || ( Orientation == Orient_Vertical && AnchorData->Anchors.IsStretchedVertical() );
343   Возвращает bStretching ? StretchingLabel : NonStretchingLabel
345 Иначе
347   Возвращает StretchingLabel
```

<a id="sym-1109065"></a>

## FCanvasSlotCustomization::CustomizeAnchors

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.cpp, строка 351 · function

```
void FCanvasSlotCustomization::CustomizeAnchors(TSharedPtr<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 351–536

```
353 Объявляет — TSharedPtr<IPropertyHandle> AnchorsHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnchorData, Anchors));
354 Объявляет — TSharedPtr<IPropertyHandle> AlignmentHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnchorData, Alignment));
355 Объявляет — TSharedPtr<IPropertyHandle> OffsetsHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnchorData, Offsets));
357 Вызывает AnchorsHandle->MarkHiddenByCustomization()
359 Объявляет — IDetailPropertyRow& AnchorsPropertyRow = ChildBuilder.AddProperty(AnchorsHandle.ToSharedRef());
361 Объявляет — const float FillDividePadding = 1;
363 Объявляет — FInputChord ShiftKey(EKeys::Invalid, true, false, false, false);
364 Объявляет — FInputChord CtrlKey(EKeys::Invalid, false, true, false, false);
366 Операция — AnchorsPropertyRow.CustomWidget(/*bShowChildren*/ true) .NameContent() [ SNew( STextBlock ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text( LOCTEXT("Anchors", "Anchors") ) ] .ValueContent() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AnchorsText", "Anchors")) ] .MenuContent() [ SNew(SBorder) //.BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder"))FAppStyle::GetBrush("WhiteBrush")/*FAppStyle::GetBrush("ToolPanel.GroupBorder")*/) .Padding(5) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(FColor(66, 139, 202))) .Padding(0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SUniformGridPanel) // Top Row + SUniformGridPanel::Slot(0, 0) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("TopLeft", "Top/Left"), FAnchors(0, 0, 0, 0)) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("TopCenter", "Top/Center"), FAnchors(0.5, 0, 0.5, 0)) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("TopRight", "Top/Right"), FAnchors(1, 0, 1, 0)) ] // Center Row + SUniformGridPanel::Slot(0, 1) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("CenterLeft", "Center/Left"), FAnchors(0, 0.5, 0, 0.5)) ] + SUniformGridPanel::Slot(1, 1) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("CenterCenter", "Center/Center"), FAnchors(0.5, 0.5, 0.5, 0.5)) ] + SUniformGridPanel::Slot(2, 1) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("CenterRight", "Center/Right"), FAnchors(1, 0.5, 1, 0.5)) ] // Bottom Row + SUniformGridPanel::Slot(0, 2) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("BottomLeft", "Bottom/Left"), FAnchors(0, 1, 0, 1)) ] + SUniformGridPanel::Slot(1, 2) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("BottomCenter", "Bottom/Center"), FAnchors(0.5, 1, 0.5, 1)) ] + SUniformGridPanel::Slot(2, 2) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("BottomRight", "Bottom/Right"), FAnchors(1, 1, 1, 1)) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FillDividePadding, 0, 0, 0) [ SNew(SUniformGridPanel) + SUniformGridPanel::Slot(0, 0) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("TopFill", "Top/Fill"), FAnchors(0, 0, 1, 0)) ] + SUniformGridPanel::Slot(0, 1) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("CenterFill", "Center/Fill"), FAnchors(0, 0.5f, 1, 0.5f)) ] + SUniformGridPanel::Slot(0, 2) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("BottomFill", "Bottom/Fill"), FAnchors(0, 1, 1, 1)) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, FillDividePadding, 0, 0) [ SNew(SHorizontalBox) // Fill Row + SHorizontalBox::Slot() .AutoWidth() [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("FillLeft", "Fill/Left"), FAnchors(0, 0, 0, 1)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("FillCenter", "Fill/Center"), FAnchors(0.5, 0, 0.5, 1)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("FillRight", "Fill/Right"), FAnchors(1, 0, 1, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FillDividePadding, 0, 0, 0) [ SNew(SAnchorPreviewWidget, AnchorsHandle, AlignmentHandle, OffsetsHandle, LOCTEXT("FillFill", "Fill/Fill"), FAnchors(0, 0, 1, 1)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.016f, 0.016f, 0.016f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ShiftResetsAlignment", "Hold {0} to update the alignment to match."), ShiftKey.GetInputText())) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ControlResetsPosition", "Hold {0} to update the position to match."), CtrlKey.GetInputText())) ] ] ] ] ] ] ]
```

<a id="sym-1109066"></a>

## FCanvasSlotCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 22 · function

```
TSharedRef<class IPropertyTypeCustomization> FCanvasSlotCustomization::MakeInstance(UBlueprint * Blueprint)
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FCanvasSlotCustomization(Blueprint))
```

<a id="sym-1109067"></a>

## FCanvasSlotCustomization::FCanvasSlotCustomization

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 27 · function

```
FCanvasSlotCustomization::FCanvasSlotCustomization(UBlueprint * InBlueprint)
```

AST · строки 27–30

```
28 Инициализирует — : Blueprint(Cast<UWidgetBlueprint>(InBlueprint))
29 Пустое тело функции.
```

<a id="sym-1109068"></a>

## FCanvasSlotCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 32 · prototype

```
void FCanvasSlotCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109058)

<a id="sym-1109069"></a>

## FCanvasSlotCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 34 · prototype

```
void FCanvasSlotCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109059)

<a id="sym-1109070"></a>

## FCanvasSlotCustomization::CustomizeLayoutData

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 38 · prototype

```
void FCanvasSlotCustomization::CustomizeLayoutData(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109061)

<a id="sym-1109071"></a>

## FCanvasSlotCustomization::CustomizeAnchors

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 39 · prototype

```
void FCanvasSlotCustomization::CustomizeAnchors(TSharedPtr<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109065)

<a id="sym-1109072"></a>

## FCanvasSlotCustomization::CustomizeOffsets

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 40 · prototype

```
void FCanvasSlotCustomization::CustomizeOffsets(TSharedPtr<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109062)

<a id="sym-1109073"></a>

## FCanvasSlotCustomization::FillOutChildren

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 42 · prototype

```
void FCanvasSlotCustomization::FillOutChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109060)

<a id="sym-1109074"></a>

## FCanvasSlotCustomization::CreateEditorWithDynamicLabel

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 44 · prototype

```
void FCanvasSlotCustomization::CreateEditorWithDynamicLabel(IDetailPropertyRow & PropertyRow,TAttribute<FText> TextAttribute)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109063)

<a id="sym-1109075"></a>

## FCanvasSlotCustomization::GetOffsetLabel

Source/Editor/UMGEditor/Private/Customizations/CanvasSlotCustomization.h, строка 46 · prototype

```
FText FCanvasSlotCustomization::GetOffsetLabel(TSharedPtr<IPropertyHandle> AnchorStructureHandle,EOrientation Orientation,FText NonStretchingLabel,FText StretchingLabel)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109064)

<a id="sym-1109076"></a>

## FDynamicEntryBoxBaseDetails::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FDynamicEntryBoxBaseDetails::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FDynamicEntryBoxBaseDetails())
```

<a id="sym-1109077"></a>

## FDynamicEntryBoxBaseDetails::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 19 · function

```
void FDynamicEntryBoxBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 19–47

```
21 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
22 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
23 Если (Objects.Num() != 1)
25   Завершает вызов без значения
27 Записывает в EntryBox значение Cast<UDynamicEntryBox>(Objects[0].Get())
28 Если (!EntryBox.IsValid())
30   Завершает вызов без значения
33 Объявляет — IDetailCategoryBuilder& EntryLayoutCategory = DetailLayout.EditCategory(TEXT("EntryLayout"));
35 Объявляет — const TAttribute<bool> CanEditAignmentAttribute(this, &FDynamicEntryBoxDetails::CanEditAlignment);
36 Вызывает EntryLayoutCategory.AddProperty(DetailLayout.GetProperty(TEXT("EntryHorizontalAlignment"))) .IsEnabled(CanEditAignmentAttribute)
38 Вызывает EntryLayoutCategory.AddProperty(DetailLayout.GetProperty(TEXT("EntryVerticalAlignment"))) .IsEnabled(CanEditAignmentAttribute)
41 Вызывает EntryLayoutCategory.AddProperty(DetailLayout.GetProperty(TEXT("MaxElementSize"))) .IsEnabled(TAttribute<bool>(this, &FDynamicEntryBoxDetails::CanEditMaxElementSize))
43 Вызывает EntryLayoutCategory.AddProperty(DetailLayout.GetProperty(TEXT("EntrySpacing"))) .IsEnabled(TAttribute<bool>(this, &FDynamicEntryBoxDetails::CanEditEntrySpacing))
45 Вызывает EntryLayoutCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDynamicEntryBoxBase, SpacingPattern))) .IsEnabled(TAttribute<bool>(this, &FDynamicEntryBoxDetails::CanEditSpacingPattern))
```

<a id="sym-1109078"></a>

## FDynamicEntryBoxBaseDetails::CanEditSpacingPattern

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 49 · function

```
bool FDynamicEntryBoxBaseDetails::CanEditSpacingPattern() const
```

AST · строки 49–56

```
51 Если (EntryBox.IsValid())
53   Возвращает EntryBox->GetBoxType() == EDynamicBoxType::Overlay
55 Возвращает false
```

<a id="sym-1109079"></a>

## FDynamicEntryBoxBaseDetails::CanEditEntrySpacing

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 58 · function

```
bool FDynamicEntryBoxBaseDetails::CanEditEntrySpacing() const
```

AST · строки 58–65

```
60 Если (EntryBox.IsValid())
62   Возвращает EntryBox->SpacingPattern.Num() == 0
64 Возвращает false
```

<a id="sym-1109080"></a>

## FDynamicEntryBoxBaseDetails::CanEditAlignment

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 67 · function

```
bool FDynamicEntryBoxBaseDetails::CanEditAlignment() const
```

AST · строки 67–74

```
69 Если (EntryBox.IsValid())
71   Возвращает EntryBox->GetBoxType() != EDynamicBoxType::Overlay || CanEditEntrySpacing()
73 Возвращает false
```

<a id="sym-1109081"></a>

## FDynamicEntryBoxBaseDetails::CanEditMaxElementSize

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 76 · function

```
bool FDynamicEntryBoxBaseDetails::CanEditMaxElementSize() const
```

AST · строки 76–84

```
78 Если (EntryBox.IsValid())
80   Объявляет — const EDynamicBoxType BoxType = EntryBox->GetBoxType();
81   Возвращает BoxType == EDynamicBoxType::Horizontal || BoxType == EDynamicBoxType::Vertical
83 Возвращает false
```

<a id="sym-1109082"></a>

## FDynamicEntryBoxDetails::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 90 · function

```
TSharedRef<IDetailCustomization> FDynamicEntryBoxDetails::MakeInstance()
```

AST · строки 90–93

```
92 Возвращает MakeShareable(new FDynamicEntryBoxDetails())
```

<a id="sym-1109083"></a>

## FDynamicEntryBoxDetails::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.cpp, строка 95 · function

```
void FDynamicEntryBoxDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 95–104

```
97 Вызывает FDynamicEntryBoxBaseDetails::CustomizeDetails(DetailLayout)
99 Если (EntryBox.IsValid())
101   Объявляет — IDetailCategoryBuilder& EntryLayoutCategory = DetailLayout.EditCategory(TEXT("EntryLayout"));
102   Вызывает AddEntryClassPicker(*EntryBox, EntryLayoutCategory, DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UDynamicEntryBox, EntryWidgetClass)))
```

<a id="sym-1109084"></a>

## FDynamicEntryBoxBaseDetails::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FDynamicEntryBoxBaseDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109076)

<a id="sym-1109085"></a>

## FDynamicEntryBoxBaseDetails::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 20 · prototype

```
void FDynamicEntryBoxBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109077)

Комментарий исходника

```
Main customization of details
```

<a id="sym-1109086"></a>

## FDynamicEntryBoxBaseDetails::CanEditSpacingPattern

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 26 · prototype

```
bool FDynamicEntryBoxBaseDetails::CanEditSpacingPattern() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109078)

<a id="sym-1109087"></a>

## FDynamicEntryBoxBaseDetails::CanEditEntrySpacing

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 27 · prototype

```
bool FDynamicEntryBoxBaseDetails::CanEditEntrySpacing() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109079)

<a id="sym-1109088"></a>

## FDynamicEntryBoxBaseDetails::CanEditAlignment

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 28 · prototype

```
bool FDynamicEntryBoxBaseDetails::CanEditAlignment() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109080)

<a id="sym-1109089"></a>

## FDynamicEntryBoxBaseDetails::CanEditMaxElementSize

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 29 · prototype

```
bool FDynamicEntryBoxBaseDetails::CanEditMaxElementSize() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109081)

<a id="sym-1109090"></a>

## FDynamicEntryBoxDetails::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 39 · prototype

```
TSharedRef<IDetailCustomization> FDynamicEntryBoxDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109082)

<a id="sym-1109091"></a>

## FDynamicEntryBoxDetails::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryBoxDetails.h, строка 42 · prototype

```
void FDynamicEntryBoxDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109083)

Комментарий исходника

```
Main customization of details
```

<a id="sym-1109092"></a>

## FDynamicEntryWidgetDetailsBase::GetSelectedEntryClass

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.cpp, строка 9 · function

```
const UClass * FDynamicEntryWidgetDetailsBase::GetSelectedEntryClass() const
```

AST · строки 9–19

```
11 Если (EntryClassHandle.IsValid())
13   Объявляет — const UObject* SelectedClassObj = nullptr;
14   Вызывает EntryClassHandle->GetValue(SelectedClassObj)
15   Возвращает Cast<UClass>(SelectedClassObj)
18 Возвращает nullptr
```

<a id="sym-1109093"></a>

## FDynamicEntryWidgetDetailsBase::HandleNewEntryClassSelected

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.cpp, строка 21 · function

```
void FDynamicEntryWidgetDetailsBase::HandleNewEntryClassSelected(const UClass * NewEntryClass) const
```

AST · строки 21–27

```
23 Если (EntryClassHandle.IsValid())
25   Вызывает EntryClassHandle->SetValueFromFormattedString(NewEntryClass->GetPathName())
```

<a id="sym-1109094"></a>

## FDynamicEntryWidgetDetailsBase::AddEntryClassPickerInternal

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.cpp, строка 29 · function

```
void FDynamicEntryWidgetDetailsBase::AddEntryClassPickerInternal(const UClass * EntryBaseClass,const UClass * RequiredEntryInterface,IDetailCategoryBuilder & CategoryBuilder) const
```

AST · строки 29–55

```
32 Объявляет — IDetailPropertyRow& EntryClassRow = CategoryBuilder.AddProperty(EntryClassHandle);
33 Объявляет — TSharedPtr<SWidget> NameWidget;
34 Объявляет — TSharedPtr<SWidget> ValueWidget;
35 Объявляет — FDetailWidgetRow Row;
36 Вызывает EntryClassRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
38 Операция — EntryClassRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SClassPropertyEntryBox) .AllowNone(false) .IsBlueprintBaseOnly(true) .RequiredInterface(RequiredEntryInterface) .MetaClass(EntryBaseClass ? EntryBaseClass : UUserWidget::StaticClass()) .SelectedClass(this, &FDynamicEntryWidgetDetailsBase::GetSelectedEntryClass) .OnSetClass(this, &FDynamicEntryWidgetDetailsBase::HandleNewEntryClassSelected) ]
```

<a id="sym-1109095"></a>

## FDynamicEntryWidgetDetailsBase::AddEntryClassPicker

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.h, строка 16 · function

```
void FDynamicEntryWidgetDetailsBase::AddEntryClassPicker(WidgetT & WidgetInstance,IDetailCategoryBuilder & CategoryBuilder,TSharedRef<IPropertyHandle> InEntryClassHandle)
```

AST · строки 16–65

```
18 Объявляет — static const FName EntryInterfaceMetaKey = TEXT("EntryInterface");
19 Объявляет — static const FName EntryClassMetaKey = TEXT("EntryClass");
21 Записывает в EntryClassHandle значение InEntryClassHandle
23 Объявляет — const UClass* RequiredInterface = nullptr;
24 Объявляет — const UClass* BaseClass = nullptr;
26 Если (UUserWidget* OwningUserWidget = WidgetInstance.template GetTypedOuter<UUserWidget>())
29   Цикл — for (TFieldIterator<FObjectProperty> PropertyIter(OwningUserWidget->GetClass()); PropertyIter; ++PropertyIter)
31     Объявляет — FObjectProperty* Property = *PropertyIter;
32     Если (Property->PropertyClass && Property->PropertyClass->IsChildOf<WidgetT>())
34       Объявляет — WidgetT** WidgetPropertyInstance = Property->ContainerPtrToValuePtr<WidgetT*>(OwningUserWidget);
35       Если (*WidgetPropertyInstance == &WidgetInstance)
37         Записывает в BaseClass значение Property->GetClassMetaData(EntryClassMetaKey)
38         Записывает в RequiredInterface значение Property->GetClassMetaData(EntryInterfaceMetaKey)
39         Выходит из ближайшего цикла или switch — break;
46 Объявляет — const UClass* WidgetClass = WidgetInstance.GetClass();
47 Цикл с условием — while (WidgetClass && WidgetClass->IsChildOf<UWidget>() && (!BaseClass || !RequiredInterface))
49   Если (!BaseClass)
51     Записывает в BaseClass значение WidgetClass->GetClassMetaData(EntryClassMetaKey)
53   Если (!RequiredInterface)
55     Записывает в RequiredInterface значение WidgetClass->GetClassMetaData(EntryInterfaceMetaKey)
57   Записывает в WidgetClass значение WidgetClass->GetSuperClass()
61 Если (BaseClass || RequiredInterface)
63   Вызывает AddEntryClassPickerInternal(BaseClass, RequiredInterface, CategoryBuilder)
```

<a id="sym-1109096"></a>

## FDynamicEntryWidgetDetailsBase::AddEntryClassPickerInternal

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.h, строка 68 · prototype

```
void FDynamicEntryWidgetDetailsBase::AddEntryClassPickerInternal(const UClass * EntryBaseClass,const UClass * RequiredEntryInterface,IDetailCategoryBuilder & CategoryBuilder) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109094)

<a id="sym-1109097"></a>

## FDynamicEntryWidgetDetailsBase::GetSelectedEntryClass

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.h, строка 70 · prototype

```
const UClass * FDynamicEntryWidgetDetailsBase::GetSelectedEntryClass() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109092)

<a id="sym-1109098"></a>

## FDynamicEntryWidgetDetailsBase::HandleNewEntryClassSelected

Source/Editor/UMGEditor/Private/Customizations/DynamicEntryWidgetDetailsBase.h, строка 71 · prototype

```
void FDynamicEntryWidgetDetailsBase::HandleNewEntryClassSelected(const UClass * NewEntryClass) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109093)

<a id="sym-1109099"></a>

## FHorizontalAlignmentCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.cpp, строка 21 · function

```
void FHorizontalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–50

```
23 Объявляет — const FMargin OuterPadding(2);
24 Объявляет — const FMargin ContentPadding(2);
26 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0) [ SNew(SSegmentedControl<EHorizontalAlignment>) .Value(this, &FHorizontalAlignmentCustomization::GetCurrentAlignment, PropertyHandle) .OnValueChanged(this, &FHorizontalAlignmentCustomization::OnCurrentAlignmentChanged, PropertyHandle) +SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Left) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Left")) .ToolTip(LOCTEXT("HAlignLeft", "Left Align Horizontally")) + SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Center) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Center")) .ToolTip(LOCTEXT("HAlignCenter", "Center Align Horizontally")) + SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Right) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Right")) .ToolTip(LOCTEXT("HAlignRight", "Right Align Horizontally")) + SSegmentedControl<EHorizontalAlignment>::Slot(EHorizontalAlignment::HAlign_Fill) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Fill")) .ToolTip(LOCTEXT("HAlignFill", "Fill Horizontally")) ]
```

<a id="sym-1109100"></a>

## FHorizontalAlignmentCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.cpp, строка 52 · function

```
void FHorizontalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1109101"></a>

## FHorizontalAlignmentCustomization::GetCurrentAlignment

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.cpp, строка 56 · function

```
EHorizontalAlignment FHorizontalAlignmentCustomization::GetCurrentAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 56–65

```
58 Объявляет — uint8 Value;
59 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Result::Success)
61   Возвращает (EHorizontalAlignment)Value
64 Возвращает HAlign_Fill
```

<a id="sym-1109102"></a>

## FHorizontalAlignmentCustomization::OnCurrentAlignmentChanged

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.cpp, строка 67 · function

```
void FHorizontalAlignmentCustomization::OnCurrentAlignmentChanged(EHorizontalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 67–70

```
69 Вызывает PropertyHandle->SetValue((uint8)NewAlignment)
```

<a id="sym-1109103"></a>

## FHorizontalAlignmentCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 16 · function

```
TSharedRef<class IPropertyTypeCustomization> FHorizontalAlignmentCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShareable(new FHorizontalAlignmentCustomization())
```

<a id="sym-1109104"></a>

## FHorizontalAlignmentCustomization::FHorizontalAlignmentCustomization

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 21 · function

```
FHorizontalAlignmentCustomization::FHorizontalAlignmentCustomization()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1109105"></a>

## FHorizontalAlignmentCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 25 · prototype

```
void FHorizontalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109099)

<a id="sym-1109106"></a>

## FHorizontalAlignmentCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 27 · prototype

```
void FHorizontalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109100)

<a id="sym-1109107"></a>

## FHorizontalAlignmentCustomization::HandleCheckStateChanged

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 29 · prototype

```
void FHorizontalAlignmentCustomization::HandleCheckStateChanged(ECheckBoxState InCheckboxState,TSharedRef<IPropertyHandle> PropertyHandle,EHorizontalAlignment ToAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1109108"></a>

## FHorizontalAlignmentCustomization::GetCheckState

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 31 · prototype

```
ECheckBoxState FHorizontalAlignmentCustomization::GetCheckState(TSharedRef<IPropertyHandle> PropertyHandle,EHorizontalAlignment ForAlignment) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1109109"></a>

## FHorizontalAlignmentCustomization::GetCurrentAlignment

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 33 · prototype

```
EHorizontalAlignment FHorizontalAlignmentCustomization::GetCurrentAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109101)

<a id="sym-1109110"></a>

## FHorizontalAlignmentCustomization::OnCurrentAlignmentChanged

Source/Editor/UMGEditor/Private/Customizations/HorizontalAlignmentCustomization.h, строка 35 · prototype

```
void FHorizontalAlignmentCustomization::OnCurrentAlignmentChanged(EHorizontalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109102)

<a id="sym-1109111"></a>

## FListViewBaseDetails::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/ListViewBaseDetails.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FListViewBaseDetails::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShareable(new FListViewBaseDetails())
```

<a id="sym-1109112"></a>

## FListViewBaseDetails::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/ListViewBaseDetails.cpp, строка 15 · function

```
void FListViewBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 15–31

```
17 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
18 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
19 Если (Objects.Num() != 1)
21   Завершает вызов без значения
23 Объявляет — UListViewBase* ListView = Cast<UListViewBase>(Objects[0].Get());
24 Если (!ListView)
26   Завершает вызов без значения
29 Объявляет — IDetailCategoryBuilder& ListEntriesCategory = DetailLayout.EditCategory(TEXT("ListEntries"));
30 Вызывает AddEntryClassPicker(*ListView, ListEntriesCategory, DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UListViewBase, EntryWidgetClass)))
```

<a id="sym-1109113"></a>

## FListViewBaseDetails::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/ListViewBaseDetails.h, строка 10 · prototype

```
TSharedRef<IDetailCustomization> FListViewBaseDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109111)

<a id="sym-1109114"></a>

## FListViewBaseDetails::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/ListViewBaseDetails.h, строка 12 · prototype

```
void FListViewBaseDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109112)

<a id="sym-1109115"></a>

## FSlateChildSizeCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 23 · function

```
void FSlateChildSizeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 23–69

```
25 Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateChildSize, Value));
26 Объявляет — TSharedPtr<IPropertyHandle> RuleHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSlateChildSize, SizeRule));
28 Если (!ValueHandle.IsValid() || !RuleHandle.IsValid())
30   Завершает вызов без значения
33 Объявляет — const FMargin OuterPadding(2, 0);
35 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(OuterPadding) [ SNew(SSegmentedControl<ESlateSizeRule::Type>) .Value(this, &FSlateChildSizeCustomization::GetCurrentSizeRule, RuleHandle) .OnValueChanged(this, &FSlateChildSizeCustomization::OnSizeRuleChanged, RuleHandle) + SSegmentedControl<ESlateSizeRule::Type>::Slot(ESlateSizeRule::Automatic) .Text(LOCTEXT("Auto", "Auto")) .ToolTip(LOCTEXT("Auto_ToolTip", "Only requests as much room as it needs based on the widgets desired size.")) + SSegmentedControl<ESlateSizeRule::Type>::Slot(ESlateSizeRule::Fill) .Text(LOCTEXT("Fill", "Fill")) .ToolTip(LOCTEXT("Fill_ToolTip", "Greedily attempts to fill all available room based on the percentage value 0..1")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(OuterPadding) [ SNew( SNumericEntryBox<float> ) .LabelVAlign(VAlign_Center) .Visibility(this, &FSlateChildSizeCustomization::GetValueVisiblity, RuleHandle) .Value(this, &FSlateChildSizeCustomization::GetValue, ValueHandle) .OnValueCommitted(this, &FSlateChildSizeCustomization::HandleValueComitted, ValueHandle) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) ] ]
```

<a id="sym-1109116"></a>

## FSlateChildSizeCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 71 · function

```
void FSlateChildSizeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-1109117"></a>

## FSlateChildSizeCustomization::OnSizeRuleChanged

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 76 · function

```
void FSlateChildSizeCustomization::OnSizeRuleChanged(ESlateSizeRule::Type ToRule,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 76–79

```
78 Вызывает PropertyHandle->SetValue((uint8)ToRule)
```

<a id="sym-1109118"></a>

## FSlateChildSizeCustomization::GetCurrentSizeRule

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 81 · function

```
ESlateSizeRule::Type FSlateChildSizeCustomization::GetCurrentSizeRule(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 81–90

```
83 Объявляет — uint8 Value;
84 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Result::Success)
86   Возвращает (ESlateSizeRule::Type)Value
89 Возвращает ESlateSizeRule::Automatic
```

<a id="sym-1109119"></a>

## FSlateChildSizeCustomization::GetValue

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 92 · function

```
TOptional<float> FSlateChildSizeCustomization::GetValue(TSharedPtr<IPropertyHandle> ValueHandle) const
```

AST · строки 92–101

```
94 Объявляет — float Value;
95 Если ( ValueHandle->GetValue(Value) == FPropertyAccess::Result::Success)
97   Возвращает Value
100 Возвращает TOptional<float>()
```

<a id="sym-1109120"></a>

## FSlateChildSizeCustomization::HandleValueComitted

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 103 · function

```
void FSlateChildSizeCustomization::HandleValueComitted(float NewValue,ETextCommit::Type CommitType,TSharedPtr<IPropertyHandle> ValueHandle)
```

Передаёт управление ValueHandle->SetValue с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает ValueHandle->SetValue(NewValue)
```

<a id="sym-1109121"></a>

## FSlateChildSizeCustomization::GetValueVisiblity

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.cpp, строка 108 · function

```
EVisibility FSlateChildSizeCustomization::GetValueVisiblity(TSharedPtr<IPropertyHandle> RuleHandle) const
```

AST · строки 108–117

```
110 Объявляет — uint8 Value;
111 Если ( RuleHandle->GetValue(Value) == FPropertyAccess::Result::Success)
113   Возвращает Value == ESlateSizeRule::Fill ? EVisibility::Visible : EVisibility::Collapsed
116 Возвращает EVisibility::Collapsed
```

<a id="sym-1109122"></a>

## FSlateChildSizeCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 18 · function

```
TSharedRef<class IPropertyTypeCustomization> FSlateChildSizeCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FSlateChildSizeCustomization())
```

<a id="sym-1109123"></a>

## FSlateChildSizeCustomization::FSlateChildSizeCustomization

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 23 · function

```
FSlateChildSizeCustomization::FSlateChildSizeCustomization()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1109124"></a>

## FSlateChildSizeCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 27 · prototype

```
void FSlateChildSizeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109115)

<a id="sym-1109125"></a>

## FSlateChildSizeCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 29 · prototype

```
void FSlateChildSizeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109116)

<a id="sym-1109126"></a>

## FSlateChildSizeCustomization::OnSizeRuleChanged

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 31 · prototype

```
void FSlateChildSizeCustomization::OnSizeRuleChanged(ESlateSizeRule::Type ToRule,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109117)

<a id="sym-1109127"></a>

## FSlateChildSizeCustomization::GetCurrentSizeRule

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 33 · prototype

```
ESlateSizeRule::Type FSlateChildSizeCustomization::GetCurrentSizeRule(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109118)

<a id="sym-1109128"></a>

## FSlateChildSizeCustomization::GetValue

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 35 · prototype

```
TOptional<float> FSlateChildSizeCustomization::GetValue(TSharedPtr<IPropertyHandle> ValueHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109119)

<a id="sym-1109129"></a>

## FSlateChildSizeCustomization::HandleValueComitted

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 37 · prototype

```
void FSlateChildSizeCustomization::HandleValueComitted(float NewValue,ETextCommit::Type CommitType,TSharedPtr<IPropertyHandle> ValueHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109120)

<a id="sym-1109130"></a>

## FSlateChildSizeCustomization::GetValueVisiblity

Source/Editor/UMGEditor/Private/Customizations/SlateChildSizeCustomization.h, строка 39 · prototype

```
EVisibility FSlateChildSizeCustomization::GetValueVisiblity(TSharedPtr<IPropertyHandle> RuleHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109121)

<a id="sym-1109131"></a>

## FTextJustifyCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.cpp, строка 22 · function

```
void FTextJustifyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–45

```
24 Операция — HeaderRow .IsEnabled(TAttribute<bool>(PropertyHandle, &IPropertyHandle::IsEditable)) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SSegmentedControl<ETextJustify::Type>) .Value(this, &FTextJustifyCustomization::GetCurrentJustification, PropertyHandle) .OnValueChanged(this, &FTextJustifyCustomization::OnJustificationChanged, PropertyHandle) + SSegmentedControl<ETextJustify::Type>::Slot(ETextJustify::Left) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Left")) .ToolTip(LOCTEXT("AlignTextLeft", "Align Text Left")) + SSegmentedControl<ETextJustify::Type>::Slot(ETextJustify::Center) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Center")) .ToolTip(LOCTEXT("AlignTextCenter", "Align Text Center")) + SSegmentedControl<ETextJustify::Type>::Slot(ETextJustify::Right) .Icon(FAppStyle::GetBrush("HorizontalAlignment_Right")) .ToolTip(LOCTEXT("AlignTextRight", "Align Text Right")) ]
```

<a id="sym-1109132"></a>

## FTextJustifyCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.cpp, строка 47 · function

```
void FTextJustifyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1109133"></a>

## FTextJustifyCustomization::OnJustificationChanged

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.cpp, строка 51 · function

```
void FTextJustifyCustomization::OnJustificationChanged(ETextJustify::Type NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 51–54

```
53 Вызывает PropertyHandle->SetValue((uint8)NewState)
```

<a id="sym-1109134"></a>

## FTextJustifyCustomization::GetCurrentJustification

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.cpp, строка 56 · function

```
ETextJustify::Type FTextJustifyCustomization::GetCurrentJustification(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 56–65

```
58 Объявляет — uint8 Value;
59 Если ( PropertyHandle->GetValue(Value) == FPropertyAccess::Result::Success)
61   Возвращает ETextJustify::Type(Value)
64 Возвращает ETextJustify::Left
```

<a id="sym-1109135"></a>

## FTextJustifyCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.h, строка 15 · function

```
TSharedRef<class IPropertyTypeCustomization> FTextJustifyCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FTextJustifyCustomization())
```

<a id="sym-1109136"></a>

## FTextJustifyCustomization::FTextJustifyCustomization

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.h, строка 20 · function

```
FTextJustifyCustomization::FTextJustifyCustomization()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1109137"></a>

## FTextJustifyCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.h, строка 24 · prototype

```
void FTextJustifyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109131)

<a id="sym-1109138"></a>

## FTextJustifyCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.h, строка 26 · prototype

```
void FTextJustifyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109132)

<a id="sym-1109139"></a>

## FTextJustifyCustomization::OnJustificationChanged

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.h, строка 28 · prototype

```
void FTextJustifyCustomization::OnJustificationChanged(ETextJustify::Type NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109133)

<a id="sym-1109140"></a>

## FTextJustifyCustomization::GetCurrentJustification

Source/Editor/UMGEditor/Private/Customizations/TextJustifyCustomization.h, строка 29 · prototype

```
ETextJustify::Type FTextJustifyCustomization::GetCurrentJustification(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109134)

<a id="sym-1109141"></a>

## FUIComponentCustomizationExtender::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.cpp, строка 23 · function

```
TSharedPtr<FUIComponentCustomizationExtender> FUIComponentCustomizationExtender::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FUIComponentCustomizationExtender>()
```

<a id="sym-1109142"></a>

## FUIComponentCustomizationExtender::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.cpp, строка 28 · function

```
void FUIComponentCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

AST · строки 28–119

```
30 Объявляет — const UUserWidget* PreviewUserWidget = InWidgetBlueprintEditor->GetPreview();
31 Если (InWidgets.Num() != 1 || !PreviewUserWidget)
33   Завершает вызов без значения
36 Записывает в Widget значение InWidgets[0]
37 Записывает в WidgetBlueprintEditor значение InWidgetBlueprintEditor
40 Если (const UUIComponentUserWidgetExtension* Extension = PreviewUserWidget->GetExtension<UUIComponentUserWidgetExtension>())
42   Вызывает CustomizeComponentPropertyTypes(InDetailLayout.GetDetailsViewSharedPtr())
44   Объявляет — TArray<UUIComponent*> ComponentsOnWidget = Extension->GetComponentsFor(Widget.Get());
45   Цикл — for (int32 Index = ComponentsOnWidget.Num() - 1; Index >= 0; Index--)
47     Если (UUIComponent* Component = ComponentsOnWidget[Index])
49       Объявляет — IDetailCategoryBuilder& ComponentCategory = InDetailLayout.EditCategory(Component->GetClass()->GetFName(), FText::GetEmpty(), ECategoryPriority::Important);
51       Объявляет — IDetailPropertyRow* PropertyRow = ComponentCategory.AddExternalObjects({ Component }, EPropertyLocation::Default, FAddPropertyParams() .CreateCategoryNodes(false) .AllowChildren(true) .HideRootObjectNode(true));
57       Объявляет — const FName WidgetName = Widget->GetFName();
58       Объявляет — const UClass* ComponentClass = Component->GetClass();
60       Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeDeleteButton( FSimpleDelegate::CreateLambda([this, WidgetName, ComponentClass]() { if (TSharedPtr<FWidgetBlueprintEditor> Editor = WidgetBlueprintEditor.Pin()) { UWidgetBlueprint* WidgetBlueprint = Editor->GetWidgetBlueprintObj(); FText RemoveErrorMessage; if (!FUIComponentUtils::RemoveComponent(Editor.Get(), WidgetBlueprint, ComponentClass, WidgetName, RemoveErrorMessage)) { UE_LOGF(LogUMGEditor, Error, "%ls", *RemoveErrorMessage.ToString()); } } }) , LOCTEXT("RemoveUIComponent", "Remove Component from Widget.") );
77       Объявляет — TSharedRef<SWidget> ComponentHeaderContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .Padding(4.0f, 4.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Component->GetClass()->GetDisplayNameText()) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(4.0f, 4.0f) .VAlign(VAlign_Center) [ RemoveButton ];
98       Вызывает ComponentCategory.HeaderContent(ComponentHeaderContent, true)
102 Иначе
104   Объявляет — TWeakPtr<IDetailsView> DetailsView = InDetailLayout.GetDetailsViewSharedPtr();
105   Если (!UpdateQueuedForDetailsView.Contains(DetailsView))
107     Объявляет — TFunction<void()> UpdateDetailsPanel = [this, DetailsView]() { if (TSharedPtr<IDetailsView> PinnedDetailsView = DetailsView.Pin()) { PinnedDetailsView->ForceRefresh(); } UpdateQueuedForDetailsView.Remove(DetailsView); };
115     Вызывает InWidgetBlueprintEditor->AddPostDesignerLayoutAction(UpdateDetailsPanel)
116     Вызывает UpdateQueuedForDetailsView.Add(DetailsView)
```

<a id="sym-1109143"></a>

## FUIComponentCustomizationExtender::CustomizeDetails::__anonb6ff21b90102

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.cpp, строка 63 · function

```
FUIComponentCustomizationExtender::CustomizeDetails::__anonb6ff21b90102()
```

Лямбда AST · строки 63–73

```
62 Захват лямбды — [this, WidgetName, ComponentClass]
64 Если (TSharedPtr<FWidgetBlueprintEditor> Editor = WidgetBlueprintEditor.Pin())
66   Объявляет — UWidgetBlueprint* WidgetBlueprint = Editor->GetWidgetBlueprintObj();
67   Объявляет — FText RemoveErrorMessage;
68   Если (!FUIComponentUtils::RemoveComponent(Editor.Get(), WidgetBlueprint, ComponentClass, WidgetName, RemoveErrorMessage))
70     Вызывает UE_LOGF(LogUMGEditor, Error, "%ls", *RemoveErrorMessage.ToString())
```

<a id="sym-1109144"></a>

## FUIComponentCustomizationExtender::CustomizeDetails::__anonb6ff21b90202

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.cpp, строка 108 · function

```
FUIComponentCustomizationExtender::CustomizeDetails::__anonb6ff21b90202()
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — [this, DetailsView]
109 Если (TSharedPtr<IDetailsView> PinnedDetailsView = DetailsView.Pin())
111   Вызывает PinnedDetailsView->ForceRefresh()
113 Вызывает UpdateQueuedForDetailsView.Remove(DetailsView)
```

<a id="sym-1109145"></a>

## FUIComponentCustomizationExtender::CustomizeComponentPropertyTypes

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.cpp, строка 121 · function

```
void FUIComponentCustomizationExtender::CustomizeComponentPropertyTypes(TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 121–129

```
123 Если (!InDetailsView.IsValid())
125   Завершает вызов без значения
128 Вызывает InDetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("NavigationUIComponent"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNavigationUIComponentCustomization::MakeInstance, WidgetBlueprintEditor, Widget->GetFName()))
```

<a id="sym-1109146"></a>

## FUIComponentCustomizationExtender::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.h, строка 15 · prototype

```
TSharedPtr<FUIComponentCustomizationExtender> FUIComponentCustomizationExtender::MakeInstance()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109141)

<a id="sym-1109147"></a>

## FUIComponentCustomizationExtender::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.h, строка 16 · prototype

```
void FUIComponentCustomizationExtender::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout,const TArrayView<UWidget * > InWidgets,const TSharedRef<FWidgetBlueprintEditor> & InWidgetBlueprintEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109142)

<a id="sym-1109148"></a>

## FUIComponentCustomizationExtender::CustomizeComponentPropertyTypes

Source/Editor/UMGEditor/Private/Customizations/UIComponentCustomizationExtender.h, строка 20 · prototype

```
void FUIComponentCustomizationExtender::CustomizeComponentPropertyTypes(TSharedPtr<IDetailsView> InDetailView)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109145)

<a id="sym-1109149"></a>

## SGraphSchemaActionButton::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 50 · function

```
SGraphSchemaActionButton::SLATE_BEGIN_ARGS(SGraphSchemaActionButton)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1109150"></a>

## SGraphSchemaActionButton::SLATE_DEFAULT_SLOT

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 52 · function

```
SGraphSchemaActionButton::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 52–73

```
57 Записывает в Editor значение InEditor
58 Записывает в Action значение InClickAction
60 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .TextStyle(FAppStyle::Get(), "NormalText") .HAlign(HAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(Action->GetTooltipDescription()) .OnClicked(this, &SGraphSchemaActionButton::AddOrViewEventBinding) [ InArgs._Content.Widget ] ]
```

<a id="sym-1109151"></a>

## SGraphSchemaActionButton::AddOrViewEventBinding

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 76 · function

```
FReply SGraphSchemaActionButton::AddOrViewEventBinding()
```

AST · строки 76–93

```
78 Объявляет — UBlueprint* Blueprint = Editor.Pin()->GetBlueprintObj();
80 Объявляет — UEdGraph* TargetGraph = Blueprint->GetLastEditedUberGraph();
82 Если ( TargetGraph != nullptr )
84   Вызывает Editor.Pin()->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode)
87   Объявляет — const FVector2f NewNodePos = TargetGraph->GetGoodPlaceForNewNode();
89   Вызывает Action->PerformAction(TargetGraph, nullptr, NewNodePos)
92 Возвращает FReply::Handled()
```

<a id="sym-1109152"></a>

## SGraphSchemaActionButton::AddReferencedObjects

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 95 · function

```
void SGraphSchemaActionButton::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Action->AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Action->AddReferencedObjects(Collector)
```

<a id="sym-1109153"></a>

## FBlueprintWidgetCustomization::IsBindableEvent

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 106 · function

```
bool FBlueprintWidgetCustomization::IsBindableEvent(const FProperty * Property)
```

AST · строки 106–120

```
108 Объявляет — static const FName IsBindableEventName(TEXT("IsBindableEvent"));
110 Если (const FDelegateProperty* DelegateProperty = CastField<FDelegateProperty>(Property))
113   Если (DelegateProperty->HasMetaData(IsBindableEventName) || DelegateProperty->GetName().EndsWith(TEXT("Event")))
115     Возвращает true
119 Возвращает false
```

<a id="sym-1109154"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 122 · function

```
TSharedRef<SWidget> FBlueprintWidgetCustomization::MakePropertyBindingWidget(TWeakPtr<FWidgetBlueprintEditor> InEditor,UFunction * SignatureFunction,TSharedRef<IPropertyHandle> InPropertyHandle,TWeakPtr<IDetailsView> InDetailsView,bool bInGeneratePureBindings,bool bAllowDetailsPanelLegacyBinding,EPropertyBindingMode Mode)
```

AST · строки 122–712

```
124 Если (!IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
126   Возвращает SNullWidget::NullWidget
129 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
131 Объявляет — TArray<UObject*> RawObjects;
132 Вызывает InPropertyHandle->GetOuterObjects(RawObjects)
134 Вызывает Objects.Reserve(RawObjects.Num())
135 Перебор — for (UObject* RawObject : RawObjects)
137   Вызывает Objects.Add(RawObject)
141 Объявляет — UWidget* Widget = Objects.Num() ? Cast<UWidget>(Objects[0]) : nullptr;
143 Объявляет — FString WidgetName;
144 Если (Widget && !Widget->IsGeneratedName())
146   Записывает в WidgetName значение TEXT("_") + Widget->GetName() + TEXT("_")
149 Объявляет — UWidgetBlueprint* WidgetBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
151 Объявляет — const bool bIsBindableEvent = IsBindableEvent(InPropertyHandle->GetProperty());
152 Объявляет — UUMGEditorProjectSettings* UMGEditorProjectSettings = GetMutableDefault<UUMGEditorProjectSettings>();
153 Объявляет — const bool bCanUseNewBinding = UMGEditorProjectSettings->bUseNewBindingFromDetailsView && !bIsBindableEvent;
155 Объявляет — TArray<TSharedPtr<FExtender>> MenuExtenders;
158 Объявляет — TArray<TSharedPtr<IPropertyBindingExtension>> ActiveExtensions;
160 Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
161 Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : EditorModule.GetPropertyBindingExtensibilityManager()->GetExtensions())
163   Если (Extension->CanExtend(WidgetBlueprint, Widget, InPropertyHandle))
165     Вызывает MenuExtenders.Add(Extension->CreateMenuExtender(WidgetBlueprint, Widget, InPropertyHandle))
166     Вызывает ActiveExtensions.Add(Extension)
170 Объявляет — FPropertyBindingWidgetArgs Args;
171 Записывает в Args.MenuExtender значение FExtender::Combine(MenuExtenders)
172 Записывает в Args.Property значение InPropertyHandle->GetProperty()
173 Записывает в Args.BindableSignature значение SignatureFunction
174 Записывает в Args.BindButtonStyle значение &FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button")
176 Записывает в Args.OnGenerateBindingName значение FOnGenerateBindingName::CreateLambda([WidgetName]() { return WidgetName; })
181 Записывает в Args.OnGotoBinding значение FOnGotoBinding::CreateLambda([InEditor, Objects](FName InPropertyName) { TSharedPtr<FWidgetBlueprintEditor> EditorPinned = InEditor.Pin(); UWidgetBlueprint* ThisBlueprint = EditorPinned->GetWidgetBlueprintObj(); //TODO UMG O(N) Isn't good for this, needs to be map, but map isn't serialized, need cached runtime map for fast lookups. for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings ) { if ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyName ) { if ( Binding.Kind == EBindingKind::Function ) { TArray<UEdGraph*> AllGraphs; ThisBlueprint->GetAllGraphs(AllGraphs); FGuid SearchForGuid = Binding.MemberGuid; if ( !Binding.SourcePath.IsEmpty() ) { SearchForGuid = Binding.SourcePath.Segments.Last().GetMemberGuid(); } for ( UEdGraph* Graph : AllGraphs ) { if ( Graph->GraphGuid == SearchForGuid ) { EditorPinned->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode); EditorPinned->OpenDocument(Graph, FDocumentTracker::OpenNewDocument); } } // Either way return return true; } } } } return false; })
232 Записывает в Args.OnCanGotoBinding значение FOnCanGotoBinding::CreateLambda([InEditor, Objects](FName InPropertyName) { UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings ) { if ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyName ) { if ( Binding.Kind == EBindingKind::Function ) { return true; } } } } return false; })
261 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda([SignatureFunction](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { if (SignatureFunction != nullptr) { if (FProperty* ReturnProperty = SignatureFunction->GetReturnProperty() ) { // Find the binder that can handle the delegate return type. TSubclassOf<UPropertyBinding> Binder = UWidget::FindBinderClassForDestination(ReturnProperty); if ( Binder != nullptr ) { // Ensure that the binder also can handle binding from the property we care about. return ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(InProperty) ); } } } return false; })
280 Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda([SignatureFunction](UFunction* InFunction) { auto HasFunctionBinder = [InFunction](UFunction* InBindableSignature) { if ( InFunction->NumParms == 1 && InBindableSignature->NumParms == 1 ) { if ( FProperty* FunctionReturn = InFunction->GetReturnProperty() ) { if ( FProperty* DelegateReturn = InBindableSignature->GetReturnProperty() ) { // Find the binder that can handle the delegate return type. TSubclassOf<UPropertyBinding> Binder = UWidget::FindBinderClassForDestination(DelegateReturn); if ( Binder != nullptr ) { // Ensure that the binder also can handle binding from the property we care about. if ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(FunctionReturn) ) { return true; } } } } } return false; }; if (SignatureFunction == nullptr) { return false; } // We ignore CPF_ReturnParm because all that matters for binding to script functions is that the number of out parameters match. return ( InFunction->IsSignatureCompatibleWith(SignatureFunction, UFunction::GetDefaultIgnoredSignatureCompatibilityFlags() | CPF_ReturnParm) || HasFunctionBinder(SignatureFunction) ); })
317 Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass) { if (InClass == UUserWidget::StaticClass() || InClass == AActor::StaticClass() || InClass == APawn::StaticClass() || InClass == UObject::StaticClass() || InClass == UPrimitiveComponent::StaticClass() || InClass == USceneComponent::StaticClass() || InClass == UActorComponent::StaticClass() || InClass == UWidgetComponent::StaticClass() || InClass == UStaticMeshComponent::StaticClass() || InClass == UWidgetAnimation::StaticClass() ) { return false; } return true; })
336 Записывает в Args.OnCanBindToSubObjectClass значение FOnCanBindToSubObjectClass::CreateLambda([](UClass* InClass) { // Ignore any properties that are widgets, we don't want users binding widgets to other widgets. return InClass->IsChildOf(UWidget::StaticClass()); })
342 Записывает в Args.OnHasAnyBindings значение FOnHasAnyBindings::CreateLambda([InEditor, InPropertyHandle]() { return HasPropertyBindings(InEditor, InPropertyHandle); })
347 Записывает в Args.OnCanUseCustomGenerateMenu значение FOnHasAnyBindings::CreateLambda([InEditor, InPropertyHandle, Mode, bCanUseNewBinding]() { UUMGEditorProjectSettings* UMGEditorProjectSettings = GetMutableDefault<UUMGEditorProjectSettings>(); return bCanUseNewBinding && ((Mode == EPropertyBindingMode::Value) || !HasPropertyBindings(InEditor, InPropertyHandle)); })
354 Записывает в Args.CurrentBindingColor значение MakeAttributeLambda([InEditor, Objects, InPropertyHandle, ActiveExtensions]() { UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if (Object == nullptr) { continue; } if (UWidget* Widget = Cast<UWidget>(Object)) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { TOptional<FLinearColor> Color = Extension->GetCurrentIconColor(ThisBlueprint, Widget, InPropertyHandle); if (Color.IsSet()) { return Color.GetValue(); } } } } return FLinearColor::White; })
382 Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda([InEditor, Objects](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); UBlueprintGeneratedClass* SkeletonClass = Cast<UBlueprintGeneratedClass>(ThisBlueprint->SkeletonGeneratedClass); ThisBlueprint->Modify(); TArray<FFieldVariant> FieldChain; Algo::Transform(InBindingChain, FieldChain, [](const FBindingChainElement& InElement) { return InElement.Field; }); UFunction* Function = FieldChain.Last().Get<UFunction>(); FProperty* Property = FieldChain.Last().Get<FProperty>(); check(Function != nullptr || Property != nullptr); for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } FDelegateEditorBinding Binding; Binding.ObjectName = Object->GetName(); Binding.PropertyName = InPropertyName; Binding.SourcePath = FEditorPropertyPath(FieldChain); if ( Function != nullptr) { Binding.FunctionName = Function->GetFName(); UBlueprint::GetGuidFromClassByFieldName<UFunction>( Function->GetOwnerClass(), Function->GetFName(), Binding.MemberGuid); Binding.Kind = EBindingKind::Function; } else if( Property != nullptr ) { Binding.SourceProperty = Property->GetFName(); UBlueprint::GetGuidFromClassByFieldName<FProperty>( SkeletonClass, Property->GetFName(), Binding.MemberGuid); Binding.Kind = EBindingKind::Property; } ThisBlueprint->Bindings.Remove(Binding); ThisBlueprint->Bindings.AddUnique(Binding); } FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ThisBlueprint); })
445 Записывает в Args.OnRemoveBinding значение FOnRemoveBinding::CreateLambda([InEditor, Objects, InPropertyHandle, ActiveExtensions](FName InPropertyName) { UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); ThisBlueprint->Modify(); for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } FDelegateEditorBinding Binding; Binding.ObjectName = Object->GetName(); Binding.PropertyName = InPropertyName; ThisBlueprint->Bindings.Remove(Binding); if (UWidget* Widget = Cast<UWidget>(Object)) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { Extension->ClearCurrentValue(ThisBlueprint, Widget, InPropertyHandle); } } } FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ThisBlueprint); })
479 Записывает в Args.OnCanRemoveBinding значение FOnCanRemoveBinding::CreateLambda([InEditor, Objects, InPropertyHandle, ActiveExtensions](FName InPropertyName) { UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings ) { if ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyName ) { return true; } } if (UWidget* Widget = Cast<UWidget>(Object)) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { TOptional<FName> Name = Extension->GetCurrentValue(ThisBlueprint, Widget, InPropertyHandle); if (Name.IsSet()) { return true; } } } } return false; })
517 Записывает в Args.OnDrop значение FOnDrop::CreateLambda([ActiveExtensions, InEditor, Objects, InPropertyHandle](const FGeometry& Geometry, const FDragDropEvent& DragDropEvent) { bool bDropHandled = false; UWidgetBlueprint* WidgetBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); UWidget* Widget = Objects.Num() ? Cast<UWidget>(Objects[0]) : nullptr; if (Widget && WidgetBlueprint) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { IPropertyBindingExtension::EDropResult Result = Extension->OnDrop(Geometry, DragDropEvent, WidgetBlueprint, Widget, InPropertyHandle); if (Result != IPropertyBindingExtension::EDropResult::Unhandled) { bDropHandled = true; } if (Result == IPropertyBindingExtension::EDropResult::HandledBreak) { break; } } } return bDropHandled ? FReply::Handled() : FReply::Unhandled(); })
541 Записывает в Args.CurrentBindingText значение MakeAttributeLambda([InEditor, Objects, InPropertyHandle, ActiveExtensions]() { UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); //TODO UMG O(N) Isn't good for this, needs to be map, but map isn't serialized, need cached runtime map for fast lookups. for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } //TODO UMG handle multiple things selected for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings ) { if ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyHandle->GetProperty()->GetFName()) { if ( !Binding.SourcePath.IsEmpty() ) { return Binding.SourcePath.GetDisplayText(); } else { if ( Binding.Kind == EBindingKind::Function ) { if ( Binding.MemberGuid.IsValid() ) { // Graph function, look up by Guid FName FoundName = ThisBlueprint->GetFieldNameFromClassByGuid<UFunction>(ThisBlueprint->GeneratedClass, Binding.MemberGuid); return FText::FromString(FName::NameToDisplayString(FoundName.ToString(), false)); } else { // No GUID, native function, return function name. return FText::FromName(Binding.FunctionName); } } else // Property { if ( Binding.MemberGuid.IsValid() ) { FName FoundName = ThisBlueprint->GetFieldNameFromClassByGuid<FProperty>(ThisBlueprint->GeneratedClass, Binding.MemberGuid); return FText::FromString(FName::NameToDisplayString(FoundName.ToString(), false)); } else { // No GUID, native property, return source property. return FText::FromName(Binding.SourceProperty); } } } } } if (UWidget* Widget = Cast<UWidget>(Object)) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { TOptional<FName> Name = Extension->GetCurrentValue(ThisBlueprint, Widget, InPropertyHandle); if (Name.IsSet()) { return FText::FromName(Name.GetValue()); } } } //TODO UMG Do something about missing functions, little exclamation points if they're missing and such. break; } return FText::GetEmpty(); })
620 Записывает в Args.CurrentBindingImage значение MakeAttributeLambda([InEditor, Objects, InPropertyHandle, ActiveExtensions]() -> const FSlateBrush* { static FName PropertyIcon(TEXT("Kismet.Tabs.Variables")); static FName FunctionIcon(TEXT("GraphEditor.Function_16x")); UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); //TODO UMG O(N) Isn't good for this, needs to be map, but map isn't serialized, need cached runtime map for fast lookups. for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects) { UObject* Object = ObjectPtr.Get(); // Ignore null outer objects if ( Object == nullptr ) { continue; } //TODO UMG handle multiple things selected for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings ) { if ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyHandle->GetProperty()->GetFName() ) { if ( Binding.Kind == EBindingKind::Function ) { return FAppStyle::Get().GetBrush(FunctionIcon); } else // Property { return FAppStyle::Get().GetBrush(PropertyIcon); } } } if (UWidget* Widget = Cast<UWidget>(Object)) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { const FSlateBrush* Brush = Extension->GetCurrentIcon(ThisBlueprint, Widget, InPropertyHandle); if (Brush != nullptr) { return Brush; } } } } return nullptr; })
672 Записывает в Args.bGeneratePureBindings значение bInGeneratePureBindings
673 Записывает в Args.bAllowNewBindings значение bAllowDetailsPanelLegacyBinding || bIsBindableEvent
674 Записывает в Args.bUseLinkIconStyle значение true
675 Записывает в Args.bAllowFunctionBindings значение !bCanUseNewBinding
676 Записывает в Args.bAllowPropertyBindings значение !bCanUseNewBinding
678 Если (Mode == EPropertyBindingMode::Extension && !bIsBindableEvent)
680   Записывает в Args.bLinkIconStyleCompactMode значение UMGEditorProjectSettings->bUseCompactLinkButtonInExtension
681   Записывает в Args.bCanDisplayLinkIcon значение true
683 Иначе
685   Записывает в Args.bLinkIconStyleCompactMode значение false
686   Записывает в Args.bCanDisplayLinkIcon значение bIsBindableEvent
689 Записывает в Args.OnGenerateMenu значение FOnGetContent::CreateLambda([InEditor, Objects, InPropertyHandle, ActiveExtensions, InDetailsView]() -> TSharedRef<SWidget> { UWidgetBlueprint* WidgetBlueprint = InEditor.Pin()->GetWidgetBlueprintObj(); UWidget* Widget = Objects.Num() ? Cast<UWidget>(Objects[0]) : nullptr; if (Widget && WidgetBlueprint) { for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions) { TSharedRef<SWidget> GeneratedWidget = Extension->OnGenerateMenu(WidgetBlueprint, Widget, InPropertyHandle, InDetailsView); if (GeneratedWidget != SNullWidget::NullWidget) { return GeneratedWidget; } } } return SNullWidget::NullWidget; } )
710 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
711 Возвращает PropertyAccessEditor.MakePropertyBindingWidget(InEditor.Pin()->GetBlueprintObj(), Args)
```

<a id="sym-1109155"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380102

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 177 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380102()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [WidgetName]
178 Возвращает WidgetName
```

<a id="sym-1109156"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380202

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 182 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380202(FName InPropertyName)
```

Лямбда AST · строки 182–230

```
181 Захват лямбды — [InEditor, Objects]
183 Объявляет — TSharedPtr<FWidgetBlueprintEditor> EditorPinned = InEditor.Pin();
184 Объявляет — UWidgetBlueprint* ThisBlueprint = EditorPinned->GetWidgetBlueprintObj();
188 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
190   Объявляет — UObject* Object = ObjectPtr.Get();
193   Если ( Object == nullptr )
195     Переходит к следующей итерации — continue;
198   Перебор — for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings )
200     Если ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyName )
202       Если ( Binding.Kind == EBindingKind::Function )
204         Объявляет — TArray<UEdGraph*> AllGraphs;
205         Вызывает ThisBlueprint->GetAllGraphs(AllGraphs)
207         Объявляет — FGuid SearchForGuid = Binding.MemberGuid;
208         Если ( !Binding.SourcePath.IsEmpty() )
210           Записывает в SearchForGuid значение Binding.SourcePath.Segments.Last().GetMemberGuid()
213         Перебор — for ( UEdGraph* Graph : AllGraphs )
215           Если ( Graph->GraphGuid == SearchForGuid )
217             Вызывает EditorPinned->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode)
218             Вызывает EditorPinned->OpenDocument(Graph, FDocumentTracker::OpenNewDocument)
223         Возвращает true
229 Возвращает false
```

<a id="sym-1109157"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380302

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 233 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380302(FName InPropertyName)
```

Лямбда AST · строки 233–259

```
232 Захват лямбды — [InEditor, Objects]
234 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
236 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
238   Объявляет — UObject* Object = ObjectPtr.Get();
241   Если ( Object == nullptr )
243     Переходит к следующей итерации — continue;
246   Перебор — for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings )
248     Если ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyName )
250       Если ( Binding.Kind == EBindingKind::Function )
252         Возвращает true
258 Возвращает false
```

<a id="sym-1109158"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380402

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 262 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380402(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 262–278

```
261 Захват лямбды — [SignatureFunction]
263 Если (SignatureFunction != nullptr)
265   Если (FProperty* ReturnProperty = SignatureFunction->GetReturnProperty() )
268     Объявляет — TSubclassOf<UPropertyBinding> Binder = UWidget::FindBinderClassForDestination(ReturnProperty);
269     Если ( Binder != nullptr )
272       Возвращает ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(InProperty) )
277 Возвращает false
```

<a id="sym-1109159"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380502

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 281 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380502(UFunction* InFunction)
```

Лямбда AST · строки 281–315

```
280 Захват лямбды — [SignatureFunction]
282 Объявляет — auto HasFunctionBinder = [InFunction](UFunction* InBindableSignature) { if ( InFunction->NumParms == 1 && InBindableSignature->NumParms == 1 ) { if ( FProperty* FunctionReturn = InFunction->GetReturnProperty() ) { if ( FProperty* DelegateReturn = InBindableSignature->GetReturnProperty() ) { // Find the binder that can handle the delegate return type. TSubclassOf<UPropertyBinding> Binder = UWidget::FindBinderClassForDestination(DelegateReturn); if ( Binder != nullptr ) { // Ensure that the binder also can handle binding from the property we care about. if ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(FunctionReturn) ) { return true; } } } } } return false; };
307 Если (SignatureFunction == nullptr)
309   Возвращает false
313 Возвращает ( InFunction->IsSignatureCompatibleWith(SignatureFunction, UFunction::GetDefaultIgnoredSignatureCompatibilityFlags() | CPF_ReturnParm) || HasFunctionBinder(SignatureFunction) )
```

<a id="sym-1109160"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380502::__anon43cabc380602

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 283 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380502::__anon43cabc380602(UFunction* InBindableSignature)
```

Лямбда AST · строки 283–305

```
282 Захват лямбды — [InFunction]
284 Если ( InFunction->NumParms == 1 && InBindableSignature->NumParms == 1 )
286   Если ( FProperty* FunctionReturn = InFunction->GetReturnProperty() )
288     Если ( FProperty* DelegateReturn = InBindableSignature->GetReturnProperty() )
291       Объявляет — TSubclassOf<UPropertyBinding> Binder = UWidget::FindBinderClassForDestination(DelegateReturn);
292       Если ( Binder != nullptr )
295         Если ( Binder->GetDefaultObject<UPropertyBinding>()->IsSupportedSource(FunctionReturn) )
297           Возвращает true
304 Возвращает false
```

<a id="sym-1109161"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380702

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 318 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380702(UClass* InClass)
```

Лямбда AST · строки 318–334

```
317 Захват лямбды — []
319 Если (InClass == UUserWidget::StaticClass() || InClass == AActor::StaticClass() || InClass == APawn::StaticClass() || InClass == UObject::StaticClass() || InClass == UPrimitiveComponent::StaticClass() || InClass == USceneComponent::StaticClass() || InClass == UActorComponent::StaticClass() || InClass == UWidgetComponent::StaticClass() || InClass == UStaticMeshComponent::StaticClass() || InClass == UWidgetAnimation::StaticClass() )
330   Возвращает false
333 Возвращает true
```

<a id="sym-1109162"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380802

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 337 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380802(UClass* InClass)
```

Лямбда AST · строки 337–340

```
336 Захват лямбды — []
339 Возвращает InClass->IsChildOf(UWidget::StaticClass())
```

<a id="sym-1109163"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380902

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 343 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380902()
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [InEditor, InPropertyHandle]
344 Возвращает HasPropertyBindings(InEditor, InPropertyHandle)
```

<a id="sym-1109164"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380a02

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 348 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380a02()
```

Лямбда AST · строки 348–352

```
347 Захват лямбды — [InEditor, InPropertyHandle, Mode, bCanUseNewBinding]
349 Объявляет — UUMGEditorProjectSettings* UMGEditorProjectSettings = GetMutableDefault<UUMGEditorProjectSettings>();
350 Возвращает bCanUseNewBinding && ((Mode == EPropertyBindingMode::Value) || !HasPropertyBindings(InEditor, InPropertyHandle))
```

<a id="sym-1109165"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380b02

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 355 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380b02()
```

Лямбда AST · строки 355–380

```
354 Захват лямбды — [InEditor, Objects, InPropertyHandle, ActiveExtensions]
356 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
357 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
359   Объявляет — UObject* Object = ObjectPtr.Get();
362   Если (Object == nullptr)
364     Переходит к следующей итерации — continue;
366   Если (UWidget* Widget = Cast<UWidget>(Object))
368     Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
370       Объявляет — TOptional<FLinearColor> Color = Extension->GetCurrentIconColor(ThisBlueprint, Widget, InPropertyHandle);
371       Если (Color.IsSet())
373         Возвращает Color.GetValue()
379 Возвращает FLinearColor::White
```

<a id="sym-1109166"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380c02

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 383 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380c02(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 383–443

```
382 Захват лямбды — [InEditor, Objects]
384 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
385 Объявляет — UBlueprintGeneratedClass* SkeletonClass = Cast<UBlueprintGeneratedClass>(ThisBlueprint->SkeletonGeneratedClass);
387 Вызывает ThisBlueprint->Modify()
389 Объявляет — TArray<FFieldVariant> FieldChain;
390 Вызывает Algo::Transform(InBindingChain, FieldChain, [](const FBindingChainElement& InElement) { return InElement.Field; })
395 Объявляет — UFunction* Function = FieldChain.Last().Get<UFunction>();
396 Объявляет — FProperty* Property = FieldChain.Last().Get<FProperty>();
398 Вызывает check(Function != nullptr || Property != nullptr)
400 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
402   Объявляет — UObject* Object = ObjectPtr.Get();
405   Если ( Object == nullptr )
407     Переходит к следующей итерации — continue;
410   Объявляет — FDelegateEditorBinding Binding;
411   Записывает в Binding.ObjectName значение Object->GetName()
412   Записывает в Binding.PropertyName значение InPropertyName
413   Записывает в Binding.SourcePath значение FEditorPropertyPath(FieldChain)
415   Если ( Function != nullptr)
417     Записывает в Binding.FunctionName значение Function->GetFName()
419     Вызывает UBlueprint::GetGuidFromClassByFieldName<UFunction>( Function->GetOwnerClass(), Function->GetFName(), Binding.MemberGuid)
424     Записывает в Binding.Kind значение EBindingKind::Function
426   Иначе
426     Если ( Property != nullptr )
428       Записывает в Binding.SourceProperty значение Property->GetFName()
430       Вызывает UBlueprint::GetGuidFromClassByFieldName<FProperty>( SkeletonClass, Property->GetFName(), Binding.MemberGuid)
435       Записывает в Binding.Kind значение EBindingKind::Property
438   Вызывает ThisBlueprint->Bindings.Remove(Binding)
439   Вызывает ThisBlueprint->Bindings.AddUnique(Binding)
442 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ThisBlueprint)
```

<a id="sym-1109167"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380c02::__anon43cabc380d02

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 391 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380c02::__anon43cabc380d02(const FBindingChainElement& InElement)
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — []
392 Возвращает InElement.Field
```

<a id="sym-1109168"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380e02

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 446 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380e02(FName InPropertyName)
```

Лямбда AST · строки 446–477

```
445 Захват лямбды — [InEditor, Objects, InPropertyHandle, ActiveExtensions]
447 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
449 Вызывает ThisBlueprint->Modify()
451 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
453   Объявляет — UObject* Object = ObjectPtr.Get();
456   Если ( Object == nullptr )
458     Переходит к следующей итерации — continue;
461   Объявляет — FDelegateEditorBinding Binding;
462   Записывает в Binding.ObjectName значение Object->GetName()
463   Записывает в Binding.PropertyName значение InPropertyName
465   Вызывает ThisBlueprint->Bindings.Remove(Binding)
467   Если (UWidget* Widget = Cast<UWidget>(Object))
469     Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
471       Вызывает Extension->ClearCurrentValue(ThisBlueprint, Widget, InPropertyHandle)
476 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ThisBlueprint)
```

<a id="sym-1109169"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380f02

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 480 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc380f02(FName InPropertyName)
```

Лямбда AST · строки 480–515

```
479 Захват лямбды — [InEditor, Objects, InPropertyHandle, ActiveExtensions]
481 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
483 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
485   Объявляет — UObject* Object = ObjectPtr.Get();
488   Если ( Object == nullptr )
490     Переходит к следующей итерации — continue;
493   Перебор — for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings )
495     Если ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyName )
497       Возвращает true
501   Если (UWidget* Widget = Cast<UWidget>(Object))
503     Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
505       Объявляет — TOptional<FName> Name = Extension->GetCurrentValue(ThisBlueprint, Widget, InPropertyHandle);
506       Если (Name.IsSet())
508         Возвращает true
514 Возвращает false
```

<a id="sym-1109170"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381002

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 518 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381002(const FGeometry& Geometry, const FDragDropEvent& DragDropEvent)
```

Лямбда AST · строки 518–539

```
517 Захват лямбды — [ActiveExtensions, InEditor, Objects, InPropertyHandle]
519 Объявляет — bool bDropHandled = false;
520 Объявляет — UWidgetBlueprint* WidgetBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
521 Объявляет — UWidget* Widget = Objects.Num() ? Cast<UWidget>(Objects[0]) : nullptr;
523 Если (Widget && WidgetBlueprint)
525   Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
527     Объявляет — IPropertyBindingExtension::EDropResult Result = Extension->OnDrop(Geometry, DragDropEvent, WidgetBlueprint, Widget, InPropertyHandle);
528     Если (Result != IPropertyBindingExtension::EDropResult::Unhandled)
530       Записывает в bDropHandled значение true
532     Если (Result == IPropertyBindingExtension::EDropResult::HandledBreak)
534       Выходит из ближайшего цикла или switch — break;
538 Возвращает bDropHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1109171"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381102

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 542 · function

```
FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381102()
```

Лямбда AST · строки 542–618

```
541 Захват лямбды — [InEditor, Objects, InPropertyHandle, ActiveExtensions]
543 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
547 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
549   Объявляет — UObject* Object = ObjectPtr.Get();
552   Если ( Object == nullptr )
554     Переходит к следующей итерации — continue;
559   Перебор — for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings )
561     Если ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyHandle->GetProperty()->GetFName())
563       Если ( !Binding.SourcePath.IsEmpty() )
565         Возвращает Binding.SourcePath.GetDisplayText()
567       Иначе
569         Если ( Binding.Kind == EBindingKind::Function )
571           Если ( Binding.MemberGuid.IsValid() )
574             Объявляет — FName FoundName = ThisBlueprint->GetFieldNameFromClassByGuid<UFunction>(ThisBlueprint->GeneratedClass, Binding.MemberGuid);
575             Возвращает FText::FromString(FName::NameToDisplayString(FoundName.ToString(), false))
577           Иначе
580             Возвращает FText::FromName(Binding.FunctionName)
583         Иначе
585           Если ( Binding.MemberGuid.IsValid() )
587             Объявляет — FName FoundName = ThisBlueprint->GetFieldNameFromClassByGuid<FProperty>(ThisBlueprint->GeneratedClass, Binding.MemberGuid);
588             Возвращает FText::FromString(FName::NameToDisplayString(FoundName.ToString(), false))
590           Иначе
593             Возвращает FText::FromName(Binding.SourceProperty)
600   Если (UWidget* Widget = Cast<UWidget>(Object))
602     Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
604       Объявляет — TOptional<FName> Name = Extension->GetCurrentValue(ThisBlueprint, Widget, InPropertyHandle);
605       Если (Name.IsSet())
607         Возвращает FText::FromName(Name.GetValue())
614   Выходит из ближайшего цикла или switch — break;
617 Возвращает FText::GetEmpty()
```

<a id="sym-1109172"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381202

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 621 · function

```
const FSlateBrush * FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381202()
```

Лямбда AST · строки 621–670

```
620 Захват лямбды — [InEditor, Objects, InPropertyHandle, ActiveExtensions]
622 Объявляет — static FName PropertyIcon(TEXT("Kismet.Tabs.Variables"));
623 Объявляет — static FName FunctionIcon(TEXT("GraphEditor.Function_16x"));
625 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
629 Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : Objects)
631   Объявляет — UObject* Object = ObjectPtr.Get();
634   Если ( Object == nullptr )
636     Переходит к следующей итерации — continue;
641   Перебор — for ( const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings )
643     Если ( Binding.ObjectName == Object->GetName() && Binding.PropertyName == InPropertyHandle->GetProperty()->GetFName() )
645       Если ( Binding.Kind == EBindingKind::Function )
647         Возвращает FAppStyle::Get().GetBrush(FunctionIcon)
649       Иначе
651         Возвращает FAppStyle::Get().GetBrush(PropertyIcon)
656   Если (UWidget* Widget = Cast<UWidget>(Object))
658     Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
660       Объявляет — const FSlateBrush* Brush = Extension->GetCurrentIcon(ThisBlueprint, Widget, InPropertyHandle);
661       Если (Brush != nullptr)
663         Возвращает Brush
669 Возвращает nullptr
```

<a id="sym-1109173"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381302

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 690 · function

```
TSharedRef<SWidget> FBlueprintWidgetCustomization::MakePropertyBindingWidget::__anon43cabc381302()
```

Лямбда AST · строки 690–707

```
689 Захват лямбды — [InEditor, Objects, InPropertyHandle, ActiveExtensions, InDetailsView]
691 Объявляет — UWidgetBlueprint* WidgetBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
692 Объявляет — UWidget* Widget = Objects.Num() ? Cast<UWidget>(Objects[0]) : nullptr;
694 Если (Widget && WidgetBlueprint)
696   Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : ActiveExtensions)
698     Объявляет — TSharedRef<SWidget> GeneratedWidget = Extension->OnGenerateMenu(WidgetBlueprint, Widget, InPropertyHandle, InDetailsView);
699     Если (GeneratedWidget != SNullWidget::NullWidget)
701       Возвращает GeneratedWidget
706 Возвращает SNullWidget::NullWidget
```

<a id="sym-1109174"></a>

## FBlueprintWidgetCustomization::HasPropertyBindings

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 714 · function

```
bool FBlueprintWidgetCustomization::HasPropertyBindings(TWeakPtr<FWidgetBlueprintEditor> InEditor,const TSharedRef<IPropertyHandle> & InPropertyHandle,bool bOnlyEditableValue)
```

AST · строки 714–782

```
716 Объявляет — TArray<UObject*> Objects;
717 Вызывает InPropertyHandle->GetOuterObjects(Objects)
719 Объявляет — UWidgetBlueprint* ThisBlueprint = InEditor.Pin()->GetWidgetBlueprintObj();
724 Объявляет — FName ParentPropertyName;
725 Цикл — for (TSharedPtr<const IPropertyHandle> CurrentPropertyHandle = InPropertyHandle; CurrentPropertyHandle && CurrentPropertyHandle->GetProperty(); CurrentPropertyHandle = CurrentPropertyHandle->GetParentHandle())
729   Записывает в ParentPropertyName значение CurrentPropertyHandle->GetProperty()->GetFName()
732 Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
735 Перебор — for (const UObject* Object : Objects)
738   Если (Object == nullptr)
740     Переходит к следующей итерации — continue;
743   Перебор — for (const FDelegateEditorBinding& Binding : ThisBlueprint->Bindings)
745     Если (Binding.ObjectName == Object->GetName() && Binding.PropertyName == ParentPropertyName)
747       Возвращает true
753 Перебор — for (const UObject* Object : Objects)
755   Объявляет — const UWidget* Widget = Cast<UWidget>(Object);
756   Если (Widget == nullptr)
758     Переходит к следующей итерации — continue;
761   Перебор — for (const TSharedPtr<IPropertyBindingExtension>& BindingExtension : EditorModule.GetPropertyBindingExtensibilityManager()->GetExtensions())
763     Если (BindingExtension->CanExtend(ThisBlueprint, Widget, InPropertyHandle))
765       Объявляет — TOptional<FName> CurrentValue = BindingExtension->GetCurrentValue(ThisBlueprint, Widget, InPropertyHandle);
766       Если (CurrentValue.IsSet())
768         Если (bOnlyEditableValue)
770           Возвращает BindingExtension->ShouldAllowEditingValue(ThisBlueprint, Widget, InPropertyHandle)
772         Иначе
774           Возвращает true
781 Возвращает false
```

<a id="sym-1109175"></a>

## FBlueprintWidgetCustomization::CreateEventCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 784 · function

```
void FBlueprintWidgetCustomization::CreateEventCustomization(IDetailLayoutBuilder & DetailLayout,FDelegateProperty * Property,UWidget * Widget)
```

AST · строки 784–837

```
786 Объявляет — TSharedRef<IPropertyHandle> DelegatePropertyHandle = DetailLayout.GetProperty(Property->GetFName(), Property->GetOwnerChecked<UClass>());
787 Объявляет — UWidgetBlueprint* BlueprintObj = Blueprint.Get();
788 Если (!BlueprintObj)
790   Завершает вызов без значения
793 Объявляет — const bool bHasValidHandle = DelegatePropertyHandle->IsValidHandle();
794 Если (!bHasValidHandle)
796   Завершает вызов без значения
799 Объявляет — IDetailCategoryBuilder& PropertyCategory = DetailLayout.EditCategory(FObjectEditorUtils::GetCategoryFName(Property), FText::GetEmpty(), ECategoryPriority::Uncommon);
801 Объявляет — IDetailPropertyRow& PropertyRow = PropertyCategory.AddProperty(DelegatePropertyHandle);
802 Вызывает PropertyRow.OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateSP(this, &FBlueprintWidgetCustomization::ResetToDefault_RemoveBinding)))
804 Объявляет — FString LabelStr = Property->GetDisplayNameText().ToString();
805 Вызывает LabelStr.RemoveFromEnd(TEXT("Event"))
807 Объявляет — FText Label = FText::FromString(LabelStr);
809 Объявляет — const bool bShowChildren = true;
810 Операция — PropertyRow.CustomWidget(bShowChildren) .NameContent() [ SNew(SHorizontalBox) .ToolTipText(Property->GetToolTipText()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0,0,5,0) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GraphEditor.Event_16x")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) ] ] .ValueContent() .MinDesiredWidth(200) .MaxDesiredWidth(250) [ MakePropertyBindingWidget(Editor.Pin(), Property->SignatureFunction, DelegatePropertyHandle, DetailLayout.GetDetailsViewSharedPtr(), false, true) ]
```

<a id="sym-1109176"></a>

## FBlueprintWidgetCustomization::ResetToDefault_RemoveBinding

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 839 · function

```
void FBlueprintWidgetCustomization::ResetToDefault_RemoveBinding(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 839–863

```
841 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindDelegate", "Remove Binding"));
843 Объявляет — UWidgetBlueprint* BlueprintObj = Blueprint.Get();
844 Если (BlueprintObj)
846   Вызывает BlueprintObj->Modify()
848   Объявляет — TArray<UObject*> OuterObjects;
849   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
850   Перебор — for (UObject* SelectedObject : OuterObjects)
852     Объявляет — FDelegateEditorBinding Binding;
853     Записывает в Binding.ObjectName значение SelectedObject->GetName()
854     Записывает в Binding.PropertyName значение PropertyHandle->GetProperty()->GetFName()
856     Вызывает BlueprintObj->Bindings.Remove(Binding)
859   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintObj)
```

<a id="sym-1109177"></a>

## FBlueprintWidgetCustomization::HandleAddOrViewEventForVariable

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 866 · function

```
FReply FBlueprintWidgetCustomization::HandleAddOrViewEventForVariable(const FName EventName,FName PropertyName,TWeakObjectPtr<UClass> PropertyClass)
```

AST · строки 866–875

```
868 Если (UWidgetBlueprint* BlueprintObj = Blueprint.Get())
870   Объявляет — FText ErrorMessage;
871   Вызывает FWidgetBlueprintOperationUtils::BindToEventProperty(BlueprintObj, EventName, PropertyName, PropertyClass.Get(), true, ErrorMessage)
874 Возвращает FReply::Handled()
```

<a id="sym-1109178"></a>

## FBlueprintWidgetCustomization::HandleAddOrViewIndexForButton

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 877 · function

```
int32 FBlueprintWidgetCustomization::HandleAddOrViewIndexForButton(const FName EventName,FName PropertyName) const
```

AST · строки 877–889

```
879 Если (UBlueprint* BlueprintObj = Blueprint.Get())
881   Если (FKismetEditorUtilities::FindBoundEventForComponent(BlueprintObj, EventName, PropertyName))
883     Возвращает 0
886   Возвращает 1
888 Возвращает 0
```

<a id="sym-1109179"></a>

## FBlueprintWidgetCustomization::CreateMulticastEventCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 891 · function

```
void FBlueprintWidgetCustomization::CreateMulticastEventCustomization(IDetailLayoutBuilder & DetailLayout,FName ThisComponentName,UClass * PropertyClass,FMulticastDelegateProperty * DelegateProperty)
```

AST · строки 891–985

```
893 Объявляет — UBlueprint* BlueprintObj = Blueprint.Get();
894 Если (BlueprintObj == nullptr)
896   Завершает вызов без значения
899 Объявляет — const FString AddString = FString(TEXT("Add "));
900 Объявляет — const FString ViewString = FString(TEXT("View "));
902 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
904 Если ( !K2Schema->CanUserKismetAccessVariable(DelegateProperty, PropertyClass, UEdGraphSchema_K2::MustBeDelegate) )
906   Завершает вызов без значения
909 Объявляет — FText PropertyTooltip = DelegateProperty->GetToolTipText();
910 Если ( PropertyTooltip.IsEmpty() )
912   Записывает в PropertyTooltip значение FText::FromString(DelegateProperty->GetName())
915 Объявляет — static FText EventCategoryText = LOCTEXT("Events", "Events");
916 Объявляет — IDetailCategoryBuilder& EventCategory = DetailLayout.EditCategory(TEXT("Events"), EventCategoryText, ECategoryPriority::Uncommon);
917 Объявляет — FObjectProperty* ComponentProperty = FindFProperty<FObjectProperty>(BlueprintObj->SkeletonGeneratedClass, ThisComponentName);
918 Если (ComponentProperty)
920   Объявляет — FName PropertyName = ComponentProperty->GetFName();
921   Объявляет — FName EventName = DelegateProperty->GetFName();
922   Объявляет — FText EventText = DelegateProperty->GetDisplayNameText();
924   Операция — EventCategory.AddCustomRow(EventText) .WholeRowContent() [ SNew(SHorizontalBox) .ToolTipText(DelegateProperty->GetToolTipText()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GraphEditor.Event_16x")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(EventText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f) [ SNew(SButton) .ContentPadding(FMargin(3.0f, 2.0f)) .OnClicked(this, &FBlueprintWidgetCustomization::HandleAddOrViewEventForVariable, EventName, PropertyName, MakeWeakObjectPtr(PropertyClass)) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FBlueprintWidgetCustomization::HandleAddOrViewIndexForButton, EventName, PropertyName) + SWidgetSwitcher::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.SelectInViewport")) ] + SWidgetSwitcher::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] ] ] ]
974 Иначе
974   Если (!bCreateMulticastEventCustomizationErrorAdded)
976     Записывает в bCreateMulticastEventCustomizationErrorAdded значение true
977     Операция — EventCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EventAvailableButNotVariable", "To see available events, enable the Is Variable setting for this widget.")) ]
```

<a id="sym-1109180"></a>

## FBlueprintWidgetCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 987 · function

```
void FBlueprintWidgetCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 987–1041

```
989 Объявляет — static const FName LayoutCategoryKey(TEXT("Layout"));
990 Объявляет — static const FName LocalizationCategoryKey(TEXT("Localization"));
992 Вызывает DetailLayout.EditCategory(LocalizationCategoryKey, FText::GetEmpty(), ECategoryPriority::Uncommon)
994 Объявляет — TArray< TWeakObjectPtr<UObject> > OutObjects;
995 Вызывает DetailLayout.GetObjectsBeingCustomized(OutObjects)
997 Объявляет — FMemMark Mark(FMemStack::Get());
998 Объявляет — TArray<UWidget*, TMemStackAllocator<>> CustomizedWidgets;
999 Вызывает CustomizedWidgets.Reserve(OutObjects.Num())
1001 Объявляет — UClass* SlotBaseClasses = nullptr;
1002 Перебор — for (const TWeakObjectPtr<UObject>& Obj : OutObjects)
1004   Если (UWidget* Widget = Cast<UWidget>(Obj.Get()))
1006     Вызывает CustomizedWidgets.Add(Widget)
1007     Если (Widget->Slot)
1009       Объявляет — UClass* SlotClass = Widget->Slot->GetClass();
1010       Если (!SlotBaseClasses)
1012         Записывает в SlotBaseClasses значение SlotClass
1014       Иначе
1014         Если (SlotBaseClasses != SlotClass)
1016           Записывает в SlotBaseClasses значение nullptr
1017           Выходит из ближайшего цикла или switch — break;
1020     Иначе
1022       Записывает в SlotBaseClasses значение nullptr
1023       Выходит из ближайшего цикла или switch — break;
1028 Если (SlotBaseClasses)
1030   Объявляет — FText LayoutCatName = FText::Format(LOCTEXT("SlotNameFmt", "Slot ({0})"), SlotBaseClasses->GetDisplayNameText());
1031   Вызывает DetailLayout.EditCategory(LayoutCategoryKey, LayoutCatName, ECategoryPriority::TypeSpecific)
1033 Иначе
1035   Вызывает DetailLayout.EditCategory(LayoutCategoryKey, FText(), ECategoryPriority::TypeSpecific)
1038 Вызывает PerformAccessibilityCustomization(DetailLayout)
1039 Вызывает PerformBindingCustomization(DetailLayout, CustomizedWidgets)
1040 Вызывает PerformCustomizationExtenders(DetailLayout, CustomizedWidgets)
```

<a id="sym-1109181"></a>

## FBlueprintWidgetCustomization::PerformBindingCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 1043 · function

```
void FBlueprintWidgetCustomization::PerformBindingCustomization(IDetailLayoutBuilder & DetailLayout,const TArrayView<UWidget * > Widgets)
```

AST · строки 1043–1068

```
1045 Записывает в bCreateMulticastEventCustomizationErrorAdded значение false
1046 Если ( Widgets.Num() == 1 )
1048   Объявляет — UWidget* Widget = Widgets[0];
1049   Объявляет — UClass* PropertyClass = Widget->GetClass();
1051   Цикл — for ( TFieldIterator<FProperty> PropertyIt(PropertyClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt )
1053     Объявляет — FProperty* Property = *PropertyIt;
1055     Если ( FDelegateProperty* DelegateProperty = CastField<FDelegateProperty>(*PropertyIt) )
1057       Если ( IsBindableEvent(Property))
1059         Вызывает CreateEventCustomization(DetailLayout, DelegateProperty, Widget)
1062     Иначе
1062       Если ( FMulticastDelegateProperty* MulticastDelegateProperty = CastField<FMulticastDelegateProperty>(Property) )
1064         Вызывает CreateMulticastEventCustomization(DetailLayout, Widget->GetFName(), PropertyClass, MulticastDelegateProperty)
```

<a id="sym-1109182"></a>

## FBlueprintWidgetCustomization::PerformAccessibilityCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 1070 · function

```
void FBlueprintWidgetCustomization::PerformAccessibilityCustomization(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1070–1077

```
1073 Вызывает DetailLayout.EditCategory("Accessibility").AddProperty("bOverrideAccessibleDefaults")
1074 Вызывает DetailLayout.EditCategory("Accessibility").AddProperty("bCanChildrenBeAccessible")
1075 Вызывает CustomizeAccessibilityProperty(DetailLayout, "AccessibleBehavior", "AccessibleText")
1076 Вызывает CustomizeAccessibilityProperty(DetailLayout, "AccessibleSummaryBehavior", "AccessibleSummaryText")
```

<a id="sym-1109183"></a>

## FBlueprintWidgetCustomization::CustomizeAccessibilityProperty

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 1079 · function

```
void FBlueprintWidgetCustomization::CustomizeAccessibilityProperty(IDetailLayoutBuilder & DetailLayout,const FName & BehaviorPropertyName,const FName & TextPropertyName)
```

AST · строки 1079–1145

```
1081 Объявляет — UWidgetBlueprint* BlueprintObj = Blueprint.Get();
1082 Если (!BlueprintObj)
1084   Завершает вызов без значения
1088 Объявляет — TSharedRef<IPropertyHandle> AccessibleBehaviorPropertyHandle = DetailLayout.GetProperty(BehaviorPropertyName);
1089 Объявляет — IDetailPropertyRow& AccessibilityRow = DetailLayout.EditCategory("Accessibility").AddProperty(AccessibleBehaviorPropertyHandle);
1091 Объявляет — TSharedRef<IPropertyHandle> AccessibleTextPropertyHandle = DetailLayout.GetProperty(TextPropertyName);
1092 Объявляет — const FName DelegateName(*(TextPropertyName.ToString() + "Delegate"));
1093 Объявляет — FDelegateProperty* AccessibleTextDelegateProperty = FindFieldChecked<FDelegateProperty>(CastChecked<UClass>(AccessibleTextPropertyHandle->GetProperty()->GetOwner<UObject>()), DelegateName);
1095 Вызывает DetailLayout.HideProperty(AccessibleTextPropertyHandle)
1097 Объявляет — TSharedRef<SWidget> ValueWidget = AccessibleTextPropertyHandle->CreatePropertyValueWidget();
1098 Объявляет — TWeakPtr<FWidgetBlueprintEditor> ThisEditor = Editor;
1099 Вызывает ValueWidget->SetEnabled(TAttribute<bool>::Create( [ThisEditor, AccessibleTextPropertyHandle]() { return !HasPropertyBindings(ThisEditor, AccessibleTextPropertyHandle); }))
1104 Объявляет — TSharedRef<SWidget> BindingWidget = MakePropertyBindingWidget(Editor, AccessibleTextDelegateProperty->SignatureFunction, AccessibleTextPropertyHandle, DetailLayout.GetDetailsViewSharedPtr(), false, BlueprintObj->ArePropertyBindingsAllowed());
1105 Объявляет — TSharedRef<SHorizontalBox> CustomTextLayout = SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::Create([AccessibleBehaviorPropertyHandle]() -> EVisibility { uint8 Behavior = 0; AccessibleBehaviorPropertyHandle->GetValue(Behavior); return (ESlateAccessibleBehavior)Behavior == ESlateAccessibleBehavior::Custom ? EVisibility::Visible : EVisibility::Hidden; })) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f)) [ ValueWidget ] +SHorizontalBox::Slot() .AutoWidth() [ BindingWidget ];
1123 Объявляет — TSharedPtr<SWidget> AccessibleBehaviorNameWidget, AccessibleBehaviorValueWidget;
1124 Вызывает AccessibilityRow.GetDefaultWidgets(AccessibleBehaviorNameWidget, AccessibleBehaviorValueWidget)
1126 Операция — AccessibilityRow.CustomWidget() .NameContent() [ AccessibleBehaviorNameWidget.ToSharedRef() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ AccessibleBehaviorValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() [ CustomTextLayout ] ]
```

<a id="sym-1109184"></a>

## FBlueprintWidgetCustomization::CustomizeAccessibilityProperty::__anon43cabc381402

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 1100 · function

```
FBlueprintWidgetCustomization::CustomizeAccessibilityProperty::__anon43cabc381402()
```

Лямбда AST · строки 1100–1102

```
1100 Захват лямбды — [ThisEditor, AccessibleTextPropertyHandle]
1101 Возвращает !HasPropertyBindings(ThisEditor, AccessibleTextPropertyHandle)
```

<a id="sym-1109185"></a>

## FBlueprintWidgetCustomization::CustomizeAccessibilityProperty::__anon43cabc381502

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 1107 · function

```
EVisibility FBlueprintWidgetCustomization::CustomizeAccessibilityProperty::__anon43cabc381502()
```

Лямбда AST · строки 1107–1111

```
1106 Захват лямбды — [AccessibleBehaviorPropertyHandle]
1108 Объявляет — uint8 Behavior = 0;
1109 Вызывает AccessibleBehaviorPropertyHandle->GetValue(Behavior)
1110 Возвращает (ESlateAccessibleBehavior)Behavior == ESlateAccessibleBehavior::Custom ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1109186"></a>

## FBlueprintWidgetCustomization::PerformCustomizationExtenders

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.cpp, строка 1147 · function

```
void FBlueprintWidgetCustomization::PerformCustomizationExtenders(IDetailLayoutBuilder & DetailLayout,const TArrayView<UWidget * > Widgets)
```

AST · строки 1147–1159

```
1149 Если (IUMGEditorModule* UMGEditorModule = FModuleManager::GetModulePtr<IUMGEditorModule>("UMGEditor"))
1151   Если (TSharedPtr<FWidgetBlueprintEditor> EditorPtr = Editor.Pin())
1153     Перебор — for (TSharedRef<IBlueprintWidgetCustomizationExtender>& CustomizationExtender : UMGEditorModule->GetAllWidgetCustomizationExtenders())
1155       Вызывает CustomizationExtender->CustomizeDetails(DetailLayout, Widgets, EditorPtr.ToSharedRef())
```

<a id="sym-1109187"></a>

## FBlueprintWidgetCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 21 · function

```
TSharedRef<class IDetailCustomization> FBlueprintWidgetCustomization::MakeInstance(TSharedRef<FWidgetBlueprintEditor> InEditor,UBlueprint * InBlueprint)
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FBlueprintWidgetCustomization(InEditor, InBlueprint))
```

<a id="sym-1109188"></a>

## FBlueprintWidgetCustomization::FBlueprintWidgetCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 26 · function

```
FBlueprintWidgetCustomization::FBlueprintWidgetCustomization(TSharedRef<FWidgetBlueprintEditor> InEditor,UBlueprint * InBlueprint)
```

AST · строки 26–30

```
27 Инициализирует — : Editor(InEditor) , Blueprint(CastChecked<UWidgetBlueprint>(InBlueprint))
29 Пустое тело функции.
```

<a id="sym-1109189"></a>

## FBlueprintWidgetCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 33 · prototype

```
void FBlueprintWidgetCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109180)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1109190"></a>

## FBlueprintWidgetCustomization::MakePropertyBindingWidget

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 41 · prototype

```
TSharedRef<SWidget> FBlueprintWidgetCustomization::MakePropertyBindingWidget(TWeakPtr<FWidgetBlueprintEditor> InEditor,UFunction * SignatureFunction,TSharedRef<IPropertyHandle> InDelegatePropertyHandle,TWeakPtr<IDetailsView> InDetailsView,bool bInGeneratePureBindings,bool bAllowDetailsPanelLegacyBinding,EPropertyBindingMode Mode=EPropertyBindingMode::Extension)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109154)

<a id="sym-1109191"></a>

## FBlueprintWidgetCustomization::HasPropertyBindings

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 47 · prototype

```
bool FBlueprintWidgetCustomization::HasPropertyBindings(TWeakPtr<FWidgetBlueprintEditor> InEditor,const TSharedRef<IPropertyHandle> & InPropertyHandle,bool bOnlyEditableValue=false)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109174)

Комментарий исходника

```
Whether the property (or its parent property, if this is an array/struct element) currently has bindings.
When bOnlyCompilableBindingsFilter is set to true, only bindings which have there Compile flag enable will be considered.
```

<a id="sym-1109192"></a>

## FBlueprintWidgetCustomization::IsBindableEvent

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 49 · prototype

```
bool FBlueprintWidgetCustomization::IsBindableEvent(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109153)

<a id="sym-1109193"></a>

## FBlueprintWidgetCustomization::PerformBindingCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 52 · prototype

```
void FBlueprintWidgetCustomization::PerformBindingCustomization(IDetailLayoutBuilder & DetailLayout,const TArrayView<UWidget * > Widgets)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109181)

<a id="sym-1109194"></a>

## FBlueprintWidgetCustomization::CreateEventCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 54 · prototype

```
void FBlueprintWidgetCustomization::CreateEventCustomization(IDetailLayoutBuilder & DetailLayout,FDelegateProperty * Property,UWidget * Widget)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109175)

<a id="sym-1109195"></a>

## FBlueprintWidgetCustomization::CreateMulticastEventCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 56 · prototype

```
void FBlueprintWidgetCustomization::CreateMulticastEventCustomization(IDetailLayoutBuilder & DetailLayout,FName ThisComponentName,UClass * PropertyClass,FMulticastDelegateProperty * Property)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109179)

<a id="sym-1109196"></a>

## FBlueprintWidgetCustomization::ResetToDefault_RemoveBinding

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 58 · prototype

```
void FBlueprintWidgetCustomization::ResetToDefault_RemoveBinding(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109176)

<a id="sym-1109197"></a>

## FBlueprintWidgetCustomization::HandleAddOrViewEventForVariable

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 60 · prototype

```
FReply FBlueprintWidgetCustomization::HandleAddOrViewEventForVariable(const FName EventName,FName PropertyName,TWeakObjectPtr<UClass> PropertyClass)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109177)

<a id="sym-1109198"></a>

## FBlueprintWidgetCustomization::HandleAddOrViewIndexForButton

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 62 · prototype

```
int32 FBlueprintWidgetCustomization::HandleAddOrViewIndexForButton(const FName EventName,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109178)

<a id="sym-1109199"></a>

## FBlueprintWidgetCustomization::PerformAccessibilityCustomization

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 64 · prototype

```
void FBlueprintWidgetCustomization::PerformAccessibilityCustomization(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109182)

<a id="sym-1109200"></a>

## FBlueprintWidgetCustomization::CustomizeAccessibilityProperty

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 65 · prototype

```
void FBlueprintWidgetCustomization::CustomizeAccessibilityProperty(IDetailLayoutBuilder & DetailLayout,const FName & BehaviorPropertyName,const FName & TextPropertyName)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109183)

<a id="sym-1109201"></a>

## FBlueprintWidgetCustomization::PerformCustomizationExtenders

Source/Editor/UMGEditor/Private/Customizations/UMGDetailCustomizations.h, строка 66 · prototype

```
void FBlueprintWidgetCustomization::PerformCustomizationExtenders(IDetailLayoutBuilder & DetailLayout,const TArrayView<UWidget * > Widgets)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109186)

<a id="sym-1109202"></a>

## FVerticalAlignmentCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.cpp, строка 20 · function

```
void FVerticalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–49

```
22 Объявляет — const FMargin OuterPadding(2);
23 Объявляет — const FMargin ContentPadding(2);
25 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0) [ SNew(SSegmentedControl<EVerticalAlignment>) .Value(this, &FVerticalAlignmentCustomization::GetCurrentAlignment, PropertyHandle) .OnValueChanged(this, &FVerticalAlignmentCustomization::OnCurrentAlignmentChanged, PropertyHandle) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Top) .Icon(FAppStyle::GetBrush("VerticalAlignment_Top")) .ToolTip(LOCTEXT("VAlignTop", "Top Align Vertically")) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Center) .Icon(FAppStyle::GetBrush("VerticalAlignment_Center")) .ToolTip(LOCTEXT("VAlignCenter", "Center Align Vertically")) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Bottom) .Icon(FAppStyle::GetBrush("VerticalAlignment_Bottom")) .ToolTip(LOCTEXT("VAlignBottom", "Bottom Align Vertically")) + SSegmentedControl<EVerticalAlignment>::Slot(EVerticalAlignment::VAlign_Fill) .Icon(FAppStyle::GetBrush("VerticalAlignment_Fill")) .ToolTip(LOCTEXT("VAlignFill", "Fill Vertically")) ]
```

<a id="sym-1109203"></a>

## FVerticalAlignmentCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.cpp, строка 51 · function

```
void FVerticalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1109204"></a>

## FVerticalAlignmentCustomization::GetCurrentAlignment

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.cpp, строка 55 · function

```
EVerticalAlignment FVerticalAlignmentCustomization::GetCurrentAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 55–64

```
57 Объявляет — uint8 Value;
58 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Result::Success)
60   Возвращает (EVerticalAlignment)Value
63 Возвращает VAlign_Fill
```

<a id="sym-1109205"></a>

## FVerticalAlignmentCustomization::OnCurrentAlignmentChanged

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.cpp, строка 66 · function

```
void FVerticalAlignmentCustomization::OnCurrentAlignmentChanged(EVerticalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 66–69

```
68 Вызывает PropertyHandle->SetValue((uint8)NewAlignment)
```

<a id="sym-1109206"></a>

## FVerticalAlignmentCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.h, строка 18 · function

```
TSharedRef<class IPropertyTypeCustomization> FVerticalAlignmentCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FVerticalAlignmentCustomization())
```

<a id="sym-1109207"></a>

## FVerticalAlignmentCustomization::FVerticalAlignmentCustomization

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.h, строка 23 · function

```
FVerticalAlignmentCustomization::FVerticalAlignmentCustomization()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1109208"></a>

## FVerticalAlignmentCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.h, строка 27 · prototype

```
void FVerticalAlignmentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109202)

<a id="sym-1109209"></a>

## FVerticalAlignmentCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.h, строка 29 · prototype

```
void FVerticalAlignmentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109203)

<a id="sym-1109210"></a>

## FVerticalAlignmentCustomization::GetCurrentAlignment

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.h, строка 31 · prototype

```
EVerticalAlignment FVerticalAlignmentCustomization::GetCurrentAlignment(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109204)

<a id="sym-1109211"></a>

## FVerticalAlignmentCustomization::OnCurrentAlignmentChanged

Source/Editor/UMGEditor/Private/Customizations/VerticalAlignmentCustomization.h, строка 33 · prototype

```
void FVerticalAlignmentCustomization::OnCurrentAlignmentChanged(EVerticalAlignment NewAlignment,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109205)

<a id="sym-1109212"></a>

## FWidgetChildTypeCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 28 · function

```
void FWidgetChildTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 28–51

```
30 Записывает в PropertyHandlePtr значение PropertyHandle
32 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(FDetailWidgetRow::DefaultValueMaxWidth * 2) [ SAssignNew(WidgetListComboButton, SComboButton) .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &FWidgetChildTypeCustomization::GetPopupContent) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWidgetChildTypeCustomization::GetCurrentValueText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1109213"></a>

## FWidgetChildTypeCustomization::SetWidgetChild

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 53 · function

```
void FWidgetChildTypeCustomization::SetWidgetChild(UUserWidget * OwnerUserWidget,FName WidgetChildName)
```

AST · строки 53–88

```
55 Если (ensure(OwnerUserWidget))
58   Если (TSharedPtr<IPropertyHandle> PropertyHandlePinnedPtr = PropertyHandlePtr.Pin())
60     Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandlePinnedPtr->GetProperty()))
62       Объявляет — TArray<void*> RawData;
63       Вызывает PropertyHandlePinnedPtr->AccessRawData(RawData)
64       Объявляет — FWidgetChild* PreviousWidgetChild = reinterpret_cast<FWidgetChild*>(RawData[0]);
68       Вызывает OwnerUserWidget->SetFlags(RF_Transactional)
69       Вызывает OwnerUserWidget->Modify()
71       Если (UWidgetBlueprintGeneratedClass* BGClass = OwnerUserWidget->GetWidgetTreeOwningClass())
73         Если (UUserWidget* UserWidgetCDO = BGClass->GetDefaultObject<UUserWidget>())
75           Вызывает UserWidgetCDO->SetFlags(RF_Transactional)
76           Вызывает UserWidgetCDO->Modify()
81       Объявляет — FString TextValue;
82       Объявляет — FWidgetChild WidgetChild(OwnerUserWidget, WidgetChildName);
83       Вызывает StructProperty->Struct->ExportText(TextValue, &WidgetChild, PreviousWidgetChild, OwnerUserWidget, EPropertyPortFlags::PPF_None, nullptr)
84       Вызывает ensure(PropertyHandlePinnedPtr->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-1109214"></a>

## FWidgetChildTypeCustomization::OnWidgetSelectionChanged

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 90 · function

```
void FWidgetChildTypeCustomization::OnWidgetSelectionChanged(FName SelectedName,ESelectInfo::Type SelectionType)
```

AST · строки 90–119

```
92 Если (TSharedPtr<IPropertyHandle> PropertyHandlePinnedPtr = PropertyHandlePtr.Pin())
94   Объявляет — TArray<UObject*> OuterObjects;
95   Вызывает PropertyHandlePinnedPtr->GetOuterObjects(OuterObjects)
97   Перебор — for (UObject* OuterObject : OuterObjects)
99     Если (UUserWidget* UserWidget = Cast<UUserWidget>(OuterObject))
101       Объявляет — const FScopedTransaction Transaction( FText::Format( LOCTEXT("SetWidgetChildProperty", "Set {0}"), PropertyHandlePinnedPtr->GetPropertyDisplayName()));
105       Если (UWidgetBlueprint* WidgetBlueprint = Editor.Pin()->GetWidgetBlueprintObj())
107         Если (SelectedName == WidgetBlueprint->GetFName())
109           Вызывает SetWidgetChild(UserWidget, FName())
110           Выходит из ближайшего цикла или switch — break;
113       Вызывает SetWidgetChild(UserWidget, SelectedName)
114       Выходит из ближайшего цикла или switch — break;
118 Вызывает WidgetListComboButton->SetIsOpen(false)
```

<a id="sym-1109215"></a>

## FWidgetChildTypeCustomization::GetPopupContent

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 121 · function

```
TSharedRef<SWidget> FWidgetChildTypeCustomization::GetPopupContent()
```

AST · строки 121–144

```
123 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BlueprintEditor = Editor.Pin();
124 Объявляет — UWidgetBlueprint* WidgetBlueprint = BlueprintEditor->GetWidgetBlueprintObj();
126 Объявляет — const float MinPopupWidth = 250.0f;
127 Объявляет — const float MinPopupHeight = 200.0f;
129 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(4.0f) [ SNew(SBox) .MinDesiredWidth(MinPopupWidth) .MinDesiredHeight(MinPopupHeight) [ SNew(SReadOnlyHierarchyView, WidgetBlueprint) .OnSelectionChanged(this, &FWidgetChildTypeCustomization::OnWidgetSelectionChanged) .ShowSearch(true) .RootSelectionMode(ERootSelectionMode::Self) .InheritedNamedSlotSelectionMode(EInheritedNamedSlotSelectionMode::Disabled) ] ]
```

<a id="sym-1109216"></a>

## FWidgetChildTypeCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 146 · function

```
void FWidgetChildTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 146–149

```
147 Пустое тело функции.
```

<a id="sym-1109217"></a>

## FWidgetChildTypeCustomization::GetCurrentValue

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 151 · function

```
UWidget * FWidgetChildTypeCustomization::GetCurrentValue() const
```

AST · строки 151–168

```
153 Если (TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin())
155   Объявляет — UObject* Object;
156   Выбор ветви — switch (PropertyHandle->GetValue(Object))
158     Ветка FPropertyAccess::Success
159       Если (UWidget* Widget = Cast<UWidget>(Object))
161         Возвращает Widget
163       Выходит из ближайшего цикла или switch — break;
167 Возвращает nullptr
```

<a id="sym-1109218"></a>

## FWidgetChildTypeCustomization::GetCurrentValueText

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.cpp, строка 170 · function

```
FText FWidgetChildTypeCustomization::GetCurrentValueText() const
```

AST · строки 170–203

```
172 Если (TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin())
174   Объявляет — UObject* Object;
175   Выбор ветви — switch (PropertyHandle->GetValue(Object))
177     Ветка FPropertyAccess::MultipleValues
178       Возвращает LOCTEXT("MultipleValues", "Multiple Values")
179     Ветка FPropertyAccess::Success
180       Если (UWidget* Widget = Cast<UWidget>(Object))
182         Возвращает Widget->GetLabelText()
184       Возвращает FText::GetEmpty()
185     Ветка FPropertyAccess::Fail
186       Выходит из ближайшего цикла или switch — break;
190   Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
192     Объявляет — TArray<void*> RawData;
193     Вызывает PropertyHandle->AccessRawData(RawData)
194     Если (FWidgetChild* ChildWidget = reinterpret_cast<FWidgetChild*>(RawData[0]))
196       Объявляет — FName WidgetName = ChildWidget->GetFName();
197       Возвращает WidgetName.IsNone()? LOCTEXT("SelfText", "Self") : FText::FromName(WidgetName)
202 Возвращает FText::GetEmpty()
```

<a id="sym-1109219"></a>

## FWidgetChildTypeCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 23 · function

```
TSharedRef<class IPropertyTypeCustomization> FWidgetChildTypeCustomization::MakeInstance(TSharedRef<FWidgetBlueprintEditor> InEditor)
```

AST · строки 23–26

```
25 Возвращает MakeShareable(new FWidgetChildTypeCustomization(InEditor))
```

<a id="sym-1109220"></a>

## FWidgetChildTypeCustomization::FWidgetChildTypeCustomization

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 28 · function

```
FWidgetChildTypeCustomization::FWidgetChildTypeCustomization(TSharedRef<FWidgetBlueprintEditor> InEditor)
```

AST · строки 28–31

```
29 Инициализирует — : Editor(InEditor)
30 Пустое тело функции.
```

<a id="sym-1109221"></a>

## FWidgetChildTypeCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 33 · prototype

```
void FWidgetChildTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109212)

<a id="sym-1109222"></a>

## FWidgetChildTypeCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 34 · prototype

```
void FWidgetChildTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109216)

<a id="sym-1109223"></a>

## FWidgetChildTypeCustomization::SetWidgetChild

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 38 · prototype

```
void FWidgetChildTypeCustomization::SetWidgetChild(UUserWidget * OwnerUserWidget,FName WidgetChildName)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109213)

<a id="sym-1109224"></a>

## FWidgetChildTypeCustomization::OnWidgetSelectionChanged

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 40 · prototype

```
void FWidgetChildTypeCustomization::OnWidgetSelectionChanged(FName SelectedName,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109214)

<a id="sym-1109225"></a>

## FWidgetChildTypeCustomization::GetPopupContent

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 42 · prototype

```
TSharedRef<SWidget> FWidgetChildTypeCustomization::GetPopupContent()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109215)

<a id="sym-1109226"></a>

## FWidgetChildTypeCustomization::HandleMenuOpen

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 43 · prototype

```
void FWidgetChildTypeCustomization::HandleMenuOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1109227"></a>

## FWidgetChildTypeCustomization::GetCurrentValue

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 45 · prototype

```
UWidget * FWidgetChildTypeCustomization::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109217)

<a id="sym-1109228"></a>

## FWidgetChildTypeCustomization::GetCurrentValueText

Source/Editor/UMGEditor/Private/Customizations/WidgetChildTypeCustomization.h, строка 46 · prototype

```
FText FWidgetChildTypeCustomization::GetCurrentValueText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109218)

<a id="sym-1109229"></a>

## FWidgetNavigationCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 41 · function

```
void FWidgetNavigationCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1109230"></a>

## FWidgetNavigationCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 45 · function

```
void FWidgetNavigationCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 45–91

```
47 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
49 Объявляет — TWeakPtr<IPropertyHandle> PropertyHandlePtr(PropertyHandle);
51 Вызывает MakeNavRow(PropertyHandlePtr, ChildBuilder, EUINavigation::Left, LOCTEXT("LeftNavigation", "Left"))
52 Вызывает MakeNavRow(PropertyHandlePtr, ChildBuilder, EUINavigation::Right, LOCTEXT("RightNavigation", "Right"))
53 Вызывает MakeNavRow(PropertyHandlePtr, ChildBuilder, EUINavigation::Up, LOCTEXT("UpNavigation", "Up"))
54 Вызывает MakeNavRow(PropertyHandlePtr, ChildBuilder, EUINavigation::Down, LOCTEXT("DownNavigation", "Down"))
55 Вызывает MakeNavRow(PropertyHandlePtr, ChildBuilder, EUINavigation::Next, LOCTEXT("NextNavigation", "Next"))
56 Вызывает MakeNavRow(PropertyHandlePtr, ChildBuilder, EUINavigation::Previous, LOCTEXT("PreviousNavigation", "Previous"))
58 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.Navigation.Experimental"));
59 Если (CVar && CVar->GetBool())
61   Вызывает MakeNavigationMethodStructPicker(PropertyHandlePtr, ChildBuilder)
63   Если (DoesWidgetSupportRoutingPolicy(PropertyHandlePtr))
65     Операция — ChildBuilder.AddCustomRow(LOCTEXT("RoutingPolicy", "Routing Policy")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RoutingPolicy", "Routing Policy")) ] .ValueContent() .MaxDesiredWidth(300) [ SNew(SComboButton) .HAlign(HAlign_Center) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWidgetNavigationCustomization::GetRoutingPolicyText, PropertyHandlePtr) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ContentPadding(FMargin(2.0f, 1.0f)) .MenuContent() [ MakeRoutingPolicyMenu(PropertyHandle) ] ]
```

<a id="sym-1109231"></a>

## FWidgetNavigationCustomization::GetNavigationRule

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 93 · function

```
EUINavigationRule FWidgetNavigationCustomization::GetNavigationRule(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

AST · строки 93–120

```
95 Объявляет — TArray<UObject*> OuterObjects;
96 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
97 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
99 Объявляет — EUINavigationRule Rule = EUINavigationRule::Invalid;
100 Перебор — for ( UObject* OuterObject : OuterObjects )
102   Если ( UWidget* Widget = Cast<UWidget>(OuterObject) )
104     Объявляет — EUINavigationRule CurRule = EUINavigationRule::Escape;
105     Объявляет — UWidgetNavigation* WidgetNavigation = Widget->Navigation;
106     Если ( Widget->Navigation != nullptr )
108       Записывает в CurRule значение WidgetNavigation->GetNavigationRule(Nav)
111     Если ( Rule != EUINavigationRule::Invalid && CurRule != Rule )
113       Возвращает EUINavigationRule::Invalid
115     Записывает в Rule значение CurRule
119 Возвращает Rule
```

<a id="sym-1109232"></a>

## FWidgetNavigationCustomization::GetNavigationText

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 122 · function

```
FText FWidgetNavigationCustomization::GetNavigationText(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

AST · строки 122–145

```
124 Объявляет — EUINavigationRule Rule = GetNavigationRule(PropertyHandle, Nav);
126 Выбор ветви — switch (Rule)
128   Ветка EUINavigationRule::Escape
129     Возвращает LOCTEXT("NavigationEscape", "Escape")
130   Ветка EUINavigationRule::Stop
131     Возвращает LOCTEXT("NavigationStop", "Stop")
132   Ветка EUINavigationRule::Wrap
133     Возвращает LOCTEXT("NavigationWrap", "Wrap")
134   Ветка EUINavigationRule::Explicit
135     Возвращает LOCTEXT("NavigationExplicit", "Explicit")
136   Ветка EUINavigationRule::Invalid
137     Возвращает LOCTEXT("NavigationMultipleValues", "Multiple Values")
138   Ветка EUINavigationRule::Custom
139     Возвращает LOCTEXT("NavigationCustom", "Custom")
140   Ветка EUINavigationRule::CustomBoundary
141     Возвращает LOCTEXT("NavigationCustomBoundary", "Custom Boundary")
144 Возвращает FText::GetEmpty()
```

<a id="sym-1109233"></a>

## FWidgetNavigationCustomization::DoesWidgetSupportRoutingPolicy

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 148 · function

```
bool FWidgetNavigationCustomization::DoesWidgetSupportRoutingPolicy(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 148–170

```
150 Объявляет — TArray<UObject*> OuterObjects;
151 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
152 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
154 Если (OuterObjects.Num() == 0)
156   Возвращает false
160 Перебор — for (UObject* OuterObject : OuterObjects)
162   Объявляет — UWidget* Widget = Cast<UWidget>(OuterObject);
163   Если (Widget == nullptr || !Widget->IsA<UPanelWidget>())
165     Возвращает false
169 Возвращает true
```

<a id="sym-1109234"></a>

## FWidgetNavigationCustomization::GetUniformNavigationTargetOrFunction

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 172 · function

```
TOptional<FName> FWidgetNavigationCustomization::GetUniformNavigationTargetOrFunction(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

AST · строки 172–206

```
174 Объявляет — TArray<UObject*> OuterObjects;
175 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
176 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
178 Объявляет — bool bFirst = true;
179 Объявляет — FName Rule = NAME_None;
180 Перебор — for ( UObject* OuterObject : OuterObjects )
182   Если ( UWidget* Widget = Cast<UWidget>(OuterObject) )
184     Объявляет — FName CurRule = NAME_None;
185     Объявляет — UWidgetNavigation* WidgetNavigation = Widget->Navigation;
186     Если ( Widget->Navigation != nullptr )
188       Записывает в CurRule значение WidgetNavigation->GetNavigationData(Nav).WidgetToFocus
189       Если ( bFirst )
191         Записывает в Rule значение CurRule
192         Записывает в bFirst значение false
196     Если ( CurRule != Rule )
198       Возвращает TOptional<FName>()
201     Записывает в Rule значение CurRule
205 Возвращает Rule
```

<a id="sym-1109235"></a>

## FWidgetNavigationCustomization::OnWidgetSelectedForExplicitNavigation

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 208 · function

```
void FWidgetNavigationCustomization::OnWidgetSelectedForExplicitNavigation(FName ExplictWidgetOrFunction,TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

AST · строки 208–241

```
210 Объявляет — TArray<UObject*> OuterObjects;
211 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
212 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
214 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InitializeNavigation", "Edit Widget Navigation"));
216 Перебор — for ( UObject* OuterObject : OuterObjects )
218   Если ( UWidget* Widget = Cast<UWidget>(OuterObject) )
220     Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = Editor.Pin();
221     Если (Widget == WidgetBlueprintEditor->GetPreview())
223       Вызывает SetNav(Widget, Nav, TOptional<EUINavigationRule>(), ExplictWidgetOrFunction)
225       Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj();
226       Если (WidgetBlueprint && WidgetBlueprint->GeneratedClass)
228         Вызывает SetNav(WidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>(), Nav, TOptional<EUINavigationRule>(), ExplictWidgetOrFunction)
229         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
232     Иначе
234       Объявляет — FWidgetReference WidgetReference = WidgetBlueprintEditor->GetReferenceFromPreview(Widget);
236       Вызывает SetNav(WidgetReference.GetPreview(), Nav, TOptional<EUINavigationRule>(), ExplictWidgetOrFunction)
237       Вызывает SetNav(WidgetReference.GetTemplate(), Nav, TOptional<EUINavigationRule>(), ExplictWidgetOrFunction)
```

<a id="sym-1109236"></a>

## FWidgetNavigationCustomization::GetExplictWidgetFieldVisibility

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 243 · function

```
EVisibility FWidgetNavigationCustomization::GetExplictWidgetFieldVisibility(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

AST · строки 243–253

```
245 Объявляет — EUINavigationRule Rule = GetNavigationRule(PropertyHandle, Nav);
246 Выбор ветви — switch (Rule)
248   Ветка EUINavigationRule::Explicit
249     Возвращает EVisibility::Visible
252 Возвращает EVisibility::Collapsed
```

<a id="sym-1109237"></a>

## FWidgetNavigationCustomization::GetCustomWidgetFieldVisibility

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 255 · function

```
EVisibility FWidgetNavigationCustomization::GetCustomWidgetFieldVisibility(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

AST · строки 255–266

```
257 Объявляет — EUINavigationRule Rule = GetNavigationRule(PropertyHandle, Nav);
258 Выбор ветви — switch (Rule)
260   Ветка EUINavigationRule::Custom
261   Ветка EUINavigationRule::CustomBoundary
262     Возвращает EVisibility::Visible
265 Возвращает EVisibility::Collapsed
```

<a id="sym-1109238"></a>

## FWidgetNavigationCustomization::MakeNavRow

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 268 · function

```
void FWidgetNavigationCustomization::MakeNavRow(TWeakPtr<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,EUINavigation Nav,FText NavName)
```

AST · строки 268–328

```
270 Объявляет — static UFunction* CustomWidgetNavSignature = FindObject<UFunction>(FindPackage(nullptr, TEXT("/Script/UMG")), TEXT("CustomWidgetNavigationDelegate__DelegateSignature"));
272 Операция — ChildBuilder.AddCustomRow(NavName) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(NavName) ] .ValueContent() .MaxDesiredWidth(300) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .HAlign(HAlign_Center) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWidgetNavigationCustomization::GetNavigationText, PropertyHandle, Nav) ] .ContentPadding(FMargin(2.0f, 1.0f)) .MenuContent() [ MakeNavMenu(PropertyHandle, Nav) ] ] // Explicit Navigation Widget + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SComboButton) .Visibility(this, &FWidgetNavigationCustomization::GetExplictWidgetFieldVisibility, PropertyHandle, Nav) .OnGetMenuContent(this, &FWidgetNavigationCustomization::OnGenerateWidgetList, PropertyHandle, Nav) .ContentPadding(1.0f) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWidgetNavigationCustomization::GetExplictWidget, PropertyHandle, Nav) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] // Custom Navigation Widget + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SFunctionSelector, Editor.Pin().ToSharedRef(), CustomWidgetNavSignature) .OnSelectedFunction(this, &FWidgetNavigationCustomization::HandleSelectedCustomNavigationFunction, PropertyHandle, Nav) .OnResetFunction(this, &FWidgetNavigationCustomization::HandleResetCustomNavigationFunction, PropertyHandle, Nav) .CurrentFunction(this, &FWidgetNavigationCustomization::GetUniformNavigationTargetOrFunction, PropertyHandle, Nav) .Visibility(this, &FWidgetNavigationCustomization::GetCustomWidgetFieldVisibility, PropertyHandle, Nav) ] ]
```

<a id="sym-1109239"></a>

## FWidgetNavigationCustomization::HandleSelectedCustomNavigationFunction

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 330 · function

```
void FWidgetNavigationCustomization::HandleSelectedCustomNavigationFunction(FName SelectedFunction,TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

Передаёт управление OnWidgetSelectedForExplicitNavigation с аргументами SelectedFunction, PropertyHandle, Nav. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает OnWidgetSelectedForExplicitNavigation(SelectedFunction, PropertyHandle, Nav)
```

<a id="sym-1109240"></a>

## FWidgetNavigationCustomization::HandleResetCustomNavigationFunction

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 335 · function

```
void FWidgetNavigationCustomization::HandleResetCustomNavigationFunction(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

Передаёт управление OnWidgetSelectedForExplicitNavigation с аргументами NAME_None, PropertyHandle, Nav. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает OnWidgetSelectedForExplicitNavigation(NAME_None, PropertyHandle, Nav)
```

<a id="sym-1109241"></a>

## FWidgetNavigationCustomization::OnGenerateWidgetList

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 340 · function

```
TSharedRef<SWidget> FWidgetNavigationCustomization::OnGenerateWidgetList(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

AST · строки 340–395

```
342 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
343 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
345 Объявляет — TArray<UWidget*> Widgets;
347 Объявляет — UWidgetTree* WidgetTree = Editor.Pin()->GetWidgetBlueprintObj()->WidgetTree;
348 Вызывает WidgetTree->GetAllWidgets(Widgets)
350 Вызывает Widgets.Sort([](const UWidget& LHS, const UWidget& RHS) { return LHS.GetName() > RHS.GetName(); })
355 Вызывает MenuBuilder.BeginSection("Actions")
357 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetFunction", "Reset"), LOCTEXT("ResetFunctionTooltip", "Reset this navigation option and clear it out."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cross"), FUIAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleResetCustomNavigationFunction, PropertyHandle, Nav)) )
364 Вызывает MenuBuilder.EndSection()
367 Вызывает MenuBuilder.BeginSection("Widgets", LOCTEXT("Widgets", "Widgets"))
369 Перебор — for (UWidget* Widget : Widgets)
371   Если (!Widget->IsGeneratedName())
373     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Widget->GetDisplayLabel()), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::OnWidgetSelectedForExplicitNavigation, Widget->GetFName(), PropertyHandle, Nav)) )
382 Вызывает MenuBuilder.EndSection()
384 Объявляет — FDisplayMetrics DisplayMetrics;
385 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
387 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplayMetrics.PrimaryDisplayHeight * 0.5) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1109242"></a>

## FWidgetNavigationCustomization::OnGenerateWidgetList::__anon0ed2709d0102

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 350 · function

```
FWidgetNavigationCustomization::OnGenerateWidgetList::__anon0ed2709d0102(const UWidget& LHS, const UWidget& RHS)
```

Лямбда AST · строки 350–352

```
350 Захват лямбды — []
351 Возвращает LHS.GetName() > RHS.GetName()
```

<a id="sym-1109243"></a>

## FWidgetNavigationCustomization::MakeNavMenu

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 397 · function

```
TSharedRef<class SWidget> FWidgetNavigationCustomization::MakeNavMenu(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

AST · строки 397–422

```
400 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
402 Объявляет — FUIAction EscapeAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleNavMenuEntryClicked, PropertyHandle, Nav, EUINavigationRule::Escape));
403 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NavigationRuleEscape", "Escape"), LOCTEXT("NavigationRuleEscapeHint", "Navigation is allowed to escape the bounds of this widget."), FSlateIcon(), EscapeAction)
405 Объявляет — FUIAction StopAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleNavMenuEntryClicked, PropertyHandle, Nav, EUINavigationRule::Stop));
406 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NavigationRuleStop", "Stop"), LOCTEXT("NavigationRuleStopHint", "Navigation stops at the bounds of this widget."), FSlateIcon(), StopAction)
408 Объявляет — FUIAction WrapAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleNavMenuEntryClicked, PropertyHandle, Nav, EUINavigationRule::Wrap));
409 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NavigationRuleWrap", "Wrap"), LOCTEXT("NavigationRuleWrapHint", "Navigation will wrap to the opposite bound of this object."), FSlateIcon(), WrapAction)
411 Объявляет — FUIAction ExplicitAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleNavMenuEntryClicked, PropertyHandle, Nav, EUINavigationRule::Explicit));
412 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NavigationRuleExplicit", "Explicit"), LOCTEXT("NavigationRuleExplicitHint", "Navigation will go to a specified widget."), FSlateIcon(), ExplicitAction)
414 Объявляет — FUIAction CustomAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleNavMenuEntryClicked, PropertyHandle, Nav, EUINavigationRule::Custom));
415 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NavigationRuleCustom", "Custom"), LOCTEXT("NavigationRuleCustomHint", "Custom function can determine what widget is navigated to. (Applied when the itself or any children are navigated from)"), FSlateIcon(), CustomAction)
417 Объявляет — FUIAction CustomBoundaryAction(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleNavMenuEntryClicked, PropertyHandle, Nav, EUINavigationRule::CustomBoundary));
418 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NavigationRuleCustomBoundary", "CustomBoundary"), LOCTEXT("NavigationRuleCustomBoundaryHint", "Custom function can determine what widget is navigated to. (Applied when the boundary is hit)"), FSlateIcon(), CustomBoundaryAction)
421 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1109244"></a>

## FWidgetNavigationCustomization::HandleNavMenuEntryClicked

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 425 · function

```
void FWidgetNavigationCustomization::HandleNavMenuEntryClicked(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav,EUINavigationRule Rule)
```

AST · строки 425–458

```
427 Объявляет — TArray<UObject*> OuterObjects;
428 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
429 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
431 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InitializeNavigation", "Edit Widget Navigation"));
433 Перебор — for (UObject* OuterObject : OuterObjects)
435   Если (UWidget* Widget = Cast<UWidget>(OuterObject))
437     Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = Editor.Pin();
438     Если (Widget == WidgetBlueprintEditor->GetPreview())
440       Вызывает SetNav(Widget, Nav, Rule, FName(NAME_None))
442       Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj();
443       Если (WidgetBlueprint && WidgetBlueprint->GeneratedClass)
445         Вызывает SetNav(WidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>(), Nav, Rule, FName(NAME_None))
446         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
449     Иначе
451       Объявляет — FWidgetReference WidgetReference = WidgetBlueprintEditor->GetReferenceFromPreview(Widget);
453       Вызывает SetNav(WidgetReference.GetPreview(), Nav, Rule, FName(NAME_None))
454       Вызывает SetNav(WidgetReference.GetTemplate(), Nav, Rule, FName(NAME_None))
```

<a id="sym-1109245"></a>

## FWidgetNavigationCustomization::SetNav

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 460 · function

```
void FWidgetNavigationCustomization::SetNav(UWidget * Widget,EUINavigation Nav,TOptional<EUINavigationRule> Rule,TOptional<FName> WidgetToFocus)
```

AST · строки 460–531

```
462 Если (!Widget)
464   Завершает вызов без значения
467 Вызывает Widget->Modify()
470 Объявляет — UWidgetNavigation* WidgetNavigation = Widget->Navigation;
471 Если (!Widget->Navigation)
473   Записывает в WidgetNavigation значение NewObject<UWidgetNavigation>(Widget)
474   Вызывает WidgetNavigation->SetFlags(RF_Transactional)
475   Если (Widget->IsTemplate())
477     Объявляет — EObjectFlags TemplateFlags = Widget->GetMaskedFlags(RF_PropagateToSubObjects) | RF_DefaultSubObject;
478     Вызывает WidgetNavigation->SetFlags(TemplateFlags)
483 Объявляет — FWidgetNavigationData* DirectionNavigation = nullptr;
485 Выбор ветви — switch ( Nav )
487   Ветка EUINavigation::Left
488     Записывает в DirectionNavigation значение &WidgetNavigation->Left
489     Выходит из ближайшего цикла или switch — break;
490   Ветка EUINavigation::Right
491     Записывает в DirectionNavigation значение &WidgetNavigation->Right
492     Выходит из ближайшего цикла или switch — break;
493   Ветка EUINavigation::Up
494     Записывает в DirectionNavigation значение &WidgetNavigation->Up
495     Выходит из ближайшего цикла или switch — break;
496   Ветка EUINavigation::Down
497     Записывает в DirectionNavigation значение &WidgetNavigation->Down
498     Выходит из ближайшего цикла или switch — break;
499   Ветка EUINavigation::Next
500     Записывает в DirectionNavigation значение &WidgetNavigation->Next
501     Выходит из ближайшего цикла или switch — break;
502   Ветка EUINavigation::Previous
503     Записывает в DirectionNavigation значение &WidgetNavigation->Previous
504     Выходит из ближайшего цикла или switch — break;
505   Ветка default
507     Вызывает check(false)
508     Завершает вызов без значения
511 Если ( Rule.IsSet() )
513   Записывает в DirectionNavigation->Rule значение Rule.GetValue()
516 Если ( WidgetToFocus.IsSet() )
518   Записывает в DirectionNavigation->WidgetToFocus значение WidgetToFocus.GetValue()
521 Если ( WidgetNavigation->IsDefaultNavigation() )
525   Записывает в Widget->Navigation значение nullptr
527 Иначе
529   Записывает в Widget->Navigation значение WidgetNavigation
```

<a id="sym-1109246"></a>

## FWidgetNavigationCustomization::GetRoutingPolicy

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 533 · function

```
EWidgetNavigationRoutingPolicy FWidgetNavigationCustomization::GetRoutingPolicy(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 533–560

```
535 Объявляет — TArray<UObject*> OuterObjects;
536 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
537 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
539 Объявляет — EWidgetNavigationRoutingPolicy Policy = EWidgetNavigationRoutingPolicy::Default;
540 Перебор — for ( UObject* OuterObject : OuterObjects )
542   Если ( UWidget* Widget = Cast<UWidget>(OuterObject) )
544     Объявляет — EWidgetNavigationRoutingPolicy CurrentPolicy = EWidgetNavigationRoutingPolicy::Default;
545     Объявляет — UWidgetNavigation* WidgetNavigation = Widget->Navigation;
546     Если ( Widget->Navigation != nullptr )
548       Записывает в CurrentPolicy значение WidgetNavigation->RoutingPolicy
551     Если ( Policy != EWidgetNavigationRoutingPolicy::Default && CurrentPolicy != Policy )
553       Возвращает EWidgetNavigationRoutingPolicy::Default
555     Записывает в Policy значение CurrentPolicy
559 Возвращает Policy
```

<a id="sym-1109247"></a>

## FWidgetNavigationCustomization::GetRoutingPolicyText

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 562 · function

```
FText FWidgetNavigationCustomization::GetRoutingPolicyText(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 562–570

```
564 Объявляет — EWidgetNavigationRoutingPolicy Rule = GetRoutingPolicy(PropertyHandle);
565 Если (UEnum* EnumPtr = StaticEnum<EWidgetNavigationRoutingPolicy>())
567   Возвращает EnumPtr->GetDisplayNameTextByValue(StaticCast<int32>(Rule))
569 Возвращает FText::GetEmpty()
```

<a id="sym-1109248"></a>

## FWidgetNavigationCustomization::GetExplictWidget

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 572 · function

```
FText FWidgetNavigationCustomization::GetExplictWidget(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

AST · строки 572–581

```
574 Объявляет — TOptional<FName> OptionalName = GetUniformNavigationTargetOrFunction(PropertyHandle, Nav);
575 Если (!OptionalName.IsSet())
577   Возвращает LOCTEXT("NavigationMultipleValues", "Multiple Values")
580 Возвращает FText::FromName(OptionalName.GetValue())
```

<a id="sym-1109249"></a>

## FWidgetNavigationCustomization::MakeRoutingPolicyMenu

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 583 · function

```
TSharedRef<class SWidget> FWidgetNavigationCustomization::MakeRoutingPolicyMenu(TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 583–605

```
585 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
587 Если (UEnum* EnumPtr = StaticEnum<EWidgetNavigationRoutingPolicy>())
589   Цикл — for (int32 Index = 0; Index < EnumPtr->NumEnums(); ++Index)
591     Если (!EnumPtr->HasMetaData(TEXT("Hidden"), Index))
593       Объявляет — const EWidgetNavigationRoutingPolicy Value = StaticCast<EWidgetNavigationRoutingPolicy>(EnumPtr->GetValueByIndex(Index));
595       Объявляет — const FText DisplayName = EnumPtr->GetDisplayNameTextByIndex(Index);
596       Объявляет — const FText Tooltip = EnumPtr->GetToolTipTextByIndex(Index);
598       Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FWidgetNavigationCustomization::HandleRoutingPolicyMenuEntryClicked, PropertyHandle, Value));
599       Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(), Action)
604 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1109250"></a>

## FWidgetNavigationCustomization::HandleRoutingPolicyMenuEntryClicked

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 607 · function

```
void FWidgetNavigationCustomization::HandleRoutingPolicyMenuEntryClicked(TWeakPtr<IPropertyHandle> PropertyHandle,EWidgetNavigationRoutingPolicy Policy)
```

AST · строки 607–640

```
609 Объявляет — TArray<UObject*> OuterObjects;
610 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
611 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
613 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InitializeNavigation", "Edit Widget Navigation"));
615 Перебор — for (UObject* OuterObject : OuterObjects)
617   Если (UWidget* Widget = Cast<UWidget>(OuterObject))
619     Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = Editor.Pin();
620     Если (Widget == WidgetBlueprintEditor->GetPreview())
622       Вызывает SetRoutingPolicy(Widget, Policy)
624       Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj();
625       Если (WidgetBlueprint && WidgetBlueprint->GeneratedClass)
627         Вызывает SetRoutingPolicy(WidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>(), Policy)
628         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
631     Иначе
633       Объявляет — FWidgetReference WidgetReference = WidgetBlueprintEditor->GetReferenceFromPreview(Widget);
635       Вызывает SetRoutingPolicy(WidgetReference.GetPreview(), Policy)
636       Вызывает SetRoutingPolicy(WidgetReference.GetTemplate(), Policy)
```

<a id="sym-1109251"></a>

## FWidgetNavigationCustomization::SetRoutingPolicy

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 642 · function

```
void FWidgetNavigationCustomization::SetRoutingPolicy(UWidget * Widget,EWidgetNavigationRoutingPolicy Policy)
```

AST · строки 642–675

```
644 Если (!Widget)
646   Завершает вызов без значения
649 Вызывает Widget->Modify()
651 Объявляет — UWidgetNavigation* WidgetNavigation = Widget->Navigation;
652 Если (!Widget->Navigation)
654   Записывает в WidgetNavigation значение NewObject<UWidgetNavigation>(Widget)
655   Вызывает WidgetNavigation->SetFlags(RF_Transactional)
656   Если (Widget->IsTemplate())
658     Объявляет — EObjectFlags TemplateFlags = Widget->GetMaskedFlags(RF_PropagateToSubObjects) | RF_DefaultSubObject;
659     Вызывает WidgetNavigation->SetFlags(TemplateFlags)
663 Записывает в WidgetNavigation->RoutingPolicy значение Policy
665 Если ( WidgetNavigation->IsDefaultNavigation() )
669   Записывает в Widget->Navigation значение nullptr
671 Иначе
673   Записывает в Widget->Navigation значение WidgetNavigation
```

<a id="sym-1109252"></a>

## FWidgetNavigationCustomization::OnNavigationMethodPrePropertyChange

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 677 · function

```
void FWidgetNavigationCustomization::OnNavigationMethodPrePropertyChange(TWeakPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 677–691

```
679 Объявляет — TArray<UObject*> OuterObjects;
680 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePtr = PropertyHandle.Pin();
681 Вызывает PropertyHandlePtr->GetOuterObjects(OuterObjects)
683 Объявляет — const UScriptStruct* Struct = nullptr;
684 Перебор — for (UObject* OuterObject : OuterObjects)
686   Если (UWidget* Widget = Cast<UWidget>(OuterObject))
688     Вызывает Widget->Modify()
```

<a id="sym-1109253"></a>

## FWidgetNavigationCustomization::MakeNavigationMethodStructPicker

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 693 · function

```
void FWidgetNavigationCustomization::MakeNavigationMethodStructPicker(TWeakPtr<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 693–768

```
695 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePinned = PropertyHandle.Pin();
696 Объявляет — TSharedPtr<IPropertyHandle> NavigationHandle = PropertyHandlePinned->GetChildHandle(GET_MEMBER_NAME_CHECKED(UWidgetNavigation, NavigationMethod));
698 Если (NavigationHandle)
700   Вызывает NavigationHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FWidgetNavigationCustomization::OnNavigationMethodPrePropertyChange, PropertyHandle))
701   Вызывает ChildBuilder.AddProperty(NavigationHandle.ToSharedRef())
702   Завершает вызов без значения
707 Объявляет — TSharedRef<FInstancedStructFilter> StructFilter = MakeShared<FInstancedStructFilter>();
708 Записывает в StructFilter->BaseStruct значение FNavigationMethod::StaticStruct()
709 Записывает в StructFilter->bAllowUserDefinedStructs значение false
710 Записывает в StructFilter->bAllowBaseStruct значение false
712 Объявляет — FStructViewerInitializationOptions Options;
713 Записывает в Options.bShowNoneOption значение true
714 Записывает в Options.StructFilter значение StructFilter
715 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
716 Записывает в Options.DisplayMode значение EStructViewerDisplayMode::ListView
717 Записывает в Options.bAllowViewOptions значение true
719 Объявляет — const FOnStructPicked OnPicked(FOnStructPicked::CreateSPLambda(this, [PropertyHandle, this](const UScriptStruct* SelectedStruct) { HandleNavigationMethodStructPicked(PropertyHandle, SelectedStruct); }));
723 Операция — ChildBuilder.AddCustomRow(LOCTEXT("NavigationMethod", "Navigation Method")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NavigationMethod", "Navigation Method")) ] .ValueContent() [ SNew(SComboButton) .ContentPadding(0) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(FNavigationMethod::StaticStruct(), "ClassIcon.Object")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NavigationMethodNoneText", "None")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .MenuContent() [ SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, OnPicked) ] ] ] ]
```

<a id="sym-1109254"></a>

## FWidgetNavigationCustomization::MakeNavigationMethodStructPicker::__anon0ed2709d0202

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 719 · function

```
FWidgetNavigationCustomization::MakeNavigationMethodStructPicker::__anon0ed2709d0202(const UScriptStruct* SelectedStruct)
```

Лямбда AST · строки 719–721

```
719 Захват лямбды — [PropertyHandle, this]
720 Вызывает HandleNavigationMethodStructPicked(PropertyHandle, SelectedStruct)
```

<a id="sym-1109255"></a>

## FWidgetNavigationCustomization::HandleNavigationMethodStructPicked

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 770 · function

```
void FWidgetNavigationCustomization::HandleNavigationMethodStructPicked(TWeakPtr<IPropertyHandle> PropertyHandle,const UScriptStruct * NavigationMethodStruct)
```

AST · строки 770–803

```
772 Объявляет — TArray<UObject*> OuterObjects;
773 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandlePinned = PropertyHandle.Pin();
774 Вызывает PropertyHandlePinned->GetOuterObjects(OuterObjects)
776 Объявляет — const FScopedTransaction Transaction(LOCTEXT("InitializeNavigation", "Edit Widget Navigation"));
778 Перебор — for (UObject* OuterObject : OuterObjects)
780   Если (UWidget* Widget = Cast<UWidget>(OuterObject))
782     Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = Editor.Pin();
783     Если (Widget == WidgetBlueprintEditor->GetPreview())
785       Вызывает SetNavigationMethodStruct(Widget, NavigationMethodStruct)
787       Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj();
788       Если (WidgetBlueprint && WidgetBlueprint->GeneratedClass)
790         Вызывает SetNavigationMethodStruct(WidgetBlueprint->GeneratedClass->GetDefaultObject<UUserWidget>(), NavigationMethodStruct)
791         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
794     Иначе
796       Объявляет — FWidgetReference WidgetReference = WidgetBlueprintEditor->GetReferenceFromPreview(Widget);
798       Вызывает SetNavigationMethodStruct(WidgetReference.GetPreview(), NavigationMethodStruct)
799       Вызывает SetNavigationMethodStruct(WidgetReference.GetTemplate(), NavigationMethodStruct)
```

<a id="sym-1109256"></a>

## FWidgetNavigationCustomization::SetNavigationMethodStruct

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.cpp, строка 805 · function

```
void FWidgetNavigationCustomization::SetNavigationMethodStruct(UWidget * Widget,const UScriptStruct * NavigationMethodStruct)
```

AST · строки 805–848

```
807 Если (!Widget)
809   Завершает вызов без значения
812 Вызывает Widget->Modify()
814 Объявляет — UWidgetNavigation* WidgetNavigation = Widget->Navigation;
815 Если (!Widget->Navigation)
817   Записывает в WidgetNavigation значение NewObject<UWidgetNavigation>(Widget)
818   Вызывает WidgetNavigation->SetFlags(RF_Transactional)
819   Если (Widget->IsTemplate())
821     Объявляет — EObjectFlags TemplateFlags = Widget->GetMaskedFlags(RF_PropagateToSubObjects) | RF_DefaultSubObject;
822     Вызывает WidgetNavigation->SetFlags(TemplateFlags)
826 Если (NavigationMethodStruct == nullptr)
828   Вызывает WidgetNavigation->NavigationMethod.Reset()
830 Иначе
832   Вызывает WidgetNavigation->NavigationMethod.InitializeAsScriptStruct(NavigationMethodStruct)
835 Если ( WidgetNavigation->IsDefaultNavigation() )
839   Записывает в Widget->Navigation значение nullptr
841 Иначе
843   Записывает в Widget->Navigation значение WidgetNavigation
847 Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-1109257"></a>

## FWidgetNavigationCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 19 · function

```
TSharedRef<class IPropertyTypeCustomization> FWidgetNavigationCustomization::MakeInstance(TSharedRef<FWidgetBlueprintEditor> InEditor)
```

AST · строки 19–22

```
21 Возвращает MakeShareable(new FWidgetNavigationCustomization(InEditor))
```

<a id="sym-1109258"></a>

## FWidgetNavigationCustomization::FWidgetNavigationCustomization

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 24 · function

```
FWidgetNavigationCustomization::FWidgetNavigationCustomization(TSharedRef<FWidgetBlueprintEditor> InEditor)
```

AST · строки 24–27

```
25 Инициализирует — : Editor(InEditor)
26 Пустое тело функции.
```

<a id="sym-1109259"></a>

## FWidgetNavigationCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 29 · prototype

```
void FWidgetNavigationCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109229)

<a id="sym-1109260"></a>

## FWidgetNavigationCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 31 · prototype

```
void FWidgetNavigationCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109230)

<a id="sym-1109261"></a>

## FWidgetNavigationCustomization::GetNavigationRule

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 35 · prototype

```
EUINavigationRule FWidgetNavigationCustomization::GetNavigationRule(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109231)

<a id="sym-1109262"></a>

## FWidgetNavigationCustomization::GetNavigationText

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 36 · prototype

```
FText FWidgetNavigationCustomization::GetNavigationText(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109232)

<a id="sym-1109263"></a>

## FWidgetNavigationCustomization::MakeNavRow

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 38 · prototype

```
void FWidgetNavigationCustomization::MakeNavRow(TWeakPtr<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,EUINavigation Nav,FText NavName)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109238)

<a id="sym-1109264"></a>

## FWidgetNavigationCustomization::MakeNavMenu

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 40 · prototype

```
TSharedRef<class SWidget> FWidgetNavigationCustomization::MakeNavMenu(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109243)

<a id="sym-1109265"></a>

## FWidgetNavigationCustomization::HandleNavMenuEntryClicked

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 42 · prototype

```
void FWidgetNavigationCustomization::HandleNavMenuEntryClicked(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav,EUINavigationRule Rule)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109244)

<a id="sym-1109266"></a>

## FWidgetNavigationCustomization::OnGenerateWidgetList

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 44 · prototype

```
TSharedRef<SWidget> FWidgetNavigationCustomization::OnGenerateWidgetList(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109241)

<a id="sym-1109267"></a>

## FWidgetNavigationCustomization::HandleSelectedCustomNavigationFunction

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 46 · prototype

```
void FWidgetNavigationCustomization::HandleSelectedCustomNavigationFunction(FName SelectedFunction,TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109239)

<a id="sym-1109268"></a>

## FWidgetNavigationCustomization::HandleResetCustomNavigationFunction

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 47 · prototype

```
void FWidgetNavigationCustomization::HandleResetCustomNavigationFunction(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109240)

<a id="sym-1109269"></a>

## FWidgetNavigationCustomization::GetExplictWidget

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 49 · prototype

```
FText FWidgetNavigationCustomization::GetExplictWidget(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109248)

<a id="sym-1109270"></a>

## FWidgetNavigationCustomization::GetUniformNavigationTargetOrFunction

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 50 · prototype

```
TOptional<FName> FWidgetNavigationCustomization::GetUniformNavigationTargetOrFunction(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109234)

<a id="sym-1109271"></a>

## FWidgetNavigationCustomization::OnWidgetSelectedForExplicitNavigation

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 51 · prototype

```
void FWidgetNavigationCustomization::OnWidgetSelectedForExplicitNavigation(FName ExplictWidgetOrFunction,TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109235)

<a id="sym-1109272"></a>

## FWidgetNavigationCustomization::GetCustomWidgetFieldVisibility

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 52 · prototype

```
EVisibility FWidgetNavigationCustomization::GetCustomWidgetFieldVisibility(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109237)

<a id="sym-1109273"></a>

## FWidgetNavigationCustomization::GetExplictWidgetFieldVisibility

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 53 · prototype

```
EVisibility FWidgetNavigationCustomization::GetExplictWidgetFieldVisibility(TWeakPtr<IPropertyHandle> PropertyHandle,EUINavigation Nav) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109236)

<a id="sym-1109274"></a>

## FWidgetNavigationCustomization::SetNav

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 55 · prototype

```
void FWidgetNavigationCustomization::SetNav(UWidget * Widget,EUINavigation Nav,TOptional<EUINavigationRule> Rule,TOptional<FName> WidgetToFocus)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109245)

<a id="sym-1109275"></a>

## FWidgetNavigationCustomization::DoesWidgetSupportRoutingPolicy

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 57 · prototype

```
bool FWidgetNavigationCustomization::DoesWidgetSupportRoutingPolicy(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109233)

<a id="sym-1109276"></a>

## FWidgetNavigationCustomization::GetRoutingPolicy

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 58 · prototype

```
EWidgetNavigationRoutingPolicy FWidgetNavigationCustomization::GetRoutingPolicy(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109246)

<a id="sym-1109277"></a>

## FWidgetNavigationCustomization::GetRoutingPolicyText

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 59 · prototype

```
FText FWidgetNavigationCustomization::GetRoutingPolicyText(TWeakPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109247)

<a id="sym-1109278"></a>

## FWidgetNavigationCustomization::MakeRoutingPolicyMenu

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 60 · prototype

```
TSharedRef<class SWidget> FWidgetNavigationCustomization::MakeRoutingPolicyMenu(TWeakPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109249)

<a id="sym-1109279"></a>

## FWidgetNavigationCustomization::HandleRoutingPolicyMenuEntryClicked

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 61 · prototype

```
void FWidgetNavigationCustomization::HandleRoutingPolicyMenuEntryClicked(TWeakPtr<IPropertyHandle> PropertyHandle,EWidgetNavigationRoutingPolicy Policy)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109250)

<a id="sym-1109280"></a>

## FWidgetNavigationCustomization::SetRoutingPolicy

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 62 · prototype

```
void FWidgetNavigationCustomization::SetRoutingPolicy(UWidget * Widget,EWidgetNavigationRoutingPolicy Policy)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109251)

<a id="sym-1109281"></a>

## FWidgetNavigationCustomization::OnNavigationMethodPrePropertyChange

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 64 · prototype

```
void FWidgetNavigationCustomization::OnNavigationMethodPrePropertyChange(TWeakPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109252)

<a id="sym-1109282"></a>

## FWidgetNavigationCustomization::MakeNavigationMethodStructPicker

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 65 · prototype

```
void FWidgetNavigationCustomization::MakeNavigationMethodStructPicker(TWeakPtr<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109253)

<a id="sym-1109283"></a>

## FWidgetNavigationCustomization::HandleNavigationMethodStructPicked

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 66 · prototype

```
void FWidgetNavigationCustomization::HandleNavigationMethodStructPicked(TWeakPtr<IPropertyHandle> PropertyHandle,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109255)

<a id="sym-1109284"></a>

## FWidgetNavigationCustomization::SetNavigationMethodStruct

Source/Editor/UMGEditor/Private/Customizations/WidgetNavigationCustomization.h, строка 67 · prototype

```
void FWidgetNavigationCustomization::SetNavigationMethodStruct(UWidget * Widget,const UScriptStruct * NavigationMethodStruct)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109256)

<a id="sym-1109285"></a>

## FWidgetThumbnailCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FWidgetThumbnailCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FWidgetThumbnailCustomization>()
```

<a id="sym-1109286"></a>

## FWidgetThumbnailCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.cpp, строка 24 · function

```
void FWidgetThumbnailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–60

```
26 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
27 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
28 Если (ObjectsBeingCustomized.Num() > 1)
30   Завершает вызов без значения
32 Записывает в WidgetBlueprint значение Cast<UWidgetBlueprint>(ObjectsBeingCustomized[0].Get())
33 Если (!WidgetBlueprint.IsValid())
35   Завершает вызов без значения
38 Объявляет — IDetailCategoryBuilder& ThumbnailCategory = DetailBuilder.EditCategory("ThumbnailSettings", FText::GetEmpty(), ECategoryPriority::Default);
39 Объявляет — TSharedRef< IPropertyHandle > ThumbnailImage = DetailBuilder.GetProperty("ThumbnailImage");
40 Объявляет — TSharedRef< IPropertyHandle > ThumbnailSizeMode = DetailBuilder.GetProperty("ThumbnailSizeMode");
41 Объявляет — TSharedRef< IPropertyHandle > ThumbnailCustomSize = DetailBuilder.GetProperty("ThumbnailCustomSize");
42 Вызывает ThumbnailCategory.AddProperty(ThumbnailSizeMode).IsEnabled(TAttribute<bool>(this, &FWidgetThumbnailCustomization::IsThumbnailAutomatic))
43 Вызывает ThumbnailCategory.AddProperty(ThumbnailCustomSize).IsEnabled(TAttribute<bool>(this, &FWidgetThumbnailCustomization::IsThumbnailAutomaticAndCustom))
44 Вызывает ThumbnailCategory.AddProperty(ThumbnailImage)
46 Операция — ThumbnailCategory.AddCustomRow(LOCTEXT("Browse_Thumbnail", "Custom Thumbnail")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &FWidgetThumbnailCustomization::LoadThumbnailFromFile) .ToolTipText(LOCTEXT("Button_Import_Tooltip", "Browse computer for an image to set as thumbnail.")) .ContentPadding(2.f) .Text(LOCTEXT("ImportImage", "Import Image")) ] ]
```

<a id="sym-1109287"></a>

## FWidgetThumbnailCustomization::LoadThumbnailFromFile

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.cpp, строка 61 · function

```
FReply FWidgetThumbnailCustomization::LoadThumbnailFromFile()
```

AST · строки 61–88

```
63 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
65 Если (DesktopPlatform)
67   Объявляет — TArray<FString> OpenFilenames;
68   Объявляет — TSharedPtr<SWindow> ParentWindow = FGlobalTabmanager::Get()->GetRootWindow();
69   Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( (ParentWindow.IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr, LOCTEXT("LoadSnapshotDialogTitle", "Load an Image to set as thumbnail for this widget blueprint.").ToString(), FPaths::GameAgnosticSavedDir(), TEXT(""), ImageWrapperHelper::GetImageFilesFilterString(false).GetData(), EFileDialogFlags::None, OpenFilenames );
79   Если (OpenFilenames.Num() > 0)
82     Объявляет — UTexture2D* ThumbnailTexture = FImageUtils::ImportFileAsTexture2D(*OpenFilenames[0]);
83     Вызывает FWidgetBlueprintEditorUtils::SetTextureAsAssetThumbnail(WidgetBlueprint.Get(), ThumbnailTexture)
87 Возвращает FReply::Handled()
```

<a id="sym-1109288"></a>

## FWidgetThumbnailCustomization::ClearThumbnail

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.cpp, строка 90 · function

```
void FWidgetThumbnailCustomization::ClearThumbnail()
```

Выполняет присваивание WidgetBlueprint->ThumbnailImage из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в WidgetBlueprint->ThumbnailImage значение nullptr
```

<a id="sym-1109289"></a>

## FWidgetThumbnailCustomization::IsThumbnailAutomatic

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.cpp, строка 95 · function

```
bool FWidgetThumbnailCustomization::IsThumbnailAutomatic() const
```

Результат определяет оператор == для левого операнда WidgetBlueprint->ThumbnailImage и правого операнда nullptr.

AST · строки 95–98

```
97 Возвращает WidgetBlueprint->ThumbnailImage == nullptr
```

<a id="sym-1109290"></a>

## FWidgetThumbnailCustomization::IsThumbnailAutomaticAndCustom

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.cpp, строка 100 · function

```
bool FWidgetThumbnailCustomization::IsThumbnailAutomaticAndCustom() const
```

AST · строки 100–103

```
102 Возвращает WidgetBlueprint->ThumbnailSizeMode == EThumbnailPreviewSizeMode::Custom && IsThumbnailAutomatic()
```

<a id="sym-1109291"></a>

## FWidgetThumbnailCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FWidgetThumbnailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109285)

<a id="sym-1109292"></a>

## FWidgetThumbnailCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.h, строка 16 · prototype

```
void FWidgetThumbnailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109286)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-1109293"></a>

## FWidgetThumbnailCustomization::LoadThumbnailFromFile

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.h, строка 20 · prototype

```
FReply FWidgetThumbnailCustomization::LoadThumbnailFromFile()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109287)

<a id="sym-1109294"></a>

## FWidgetThumbnailCustomization::ClearThumbnail

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.h, строка 21 · prototype

```
void FWidgetThumbnailCustomization::ClearThumbnail()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109288)

<a id="sym-1109295"></a>

## FWidgetThumbnailCustomization::IsThumbnailAutomatic

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.h, строка 22 · prototype

```
bool FWidgetThumbnailCustomization::IsThumbnailAutomatic() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109289)

<a id="sym-1109296"></a>

## FWidgetThumbnailCustomization::IsThumbnailAutomaticAndCustom

Source/Editor/UMGEditor/Private/Customizations/WidgetThumbnailCustomization.h, строка 23 · prototype

```
bool FWidgetThumbnailCustomization::IsThumbnailAutomaticAndCustom() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109290)

<a id="sym-1109297"></a>

## FWidgetTypeCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 27 · function

```
void FWidgetTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 27–52

```
29 Записывает в PropertyHandlePtr значение PropertyHandle
31 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(FDetailWidgetRow::DefaultValueMaxWidth * 2) [ SAssignNew(WidgetListComboButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnGetMenuContent(this, &FWidgetTypeCustomization::GetPopupContent) .ContentPadding(2.0f) .IsEnabled(!PropertyHandle->IsEditConst()) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWidgetTypeCustomization::GetCurrentValueText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1109298"></a>

## FWidgetTypeCustomization::GetPopupContent

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 54 · function

```
TSharedRef<SWidget> FWidgetTypeCustomization::GetPopupContent()
```

AST · строки 54–100

```
56 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
57 Объявляет — const bool bCloseSelfOnly = true;
58 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly);
60 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrowseHeader", "Browse"))
62 Вызывает SAssignNew(WidgetListView, SListView<TWeakObjectPtr<UWidget>>) .ListItemsSource(&ReferenceableWidgets) .OnSelectionChanged(this, &FWidgetTypeCustomization::OnSelectionChanged) .OnGenerateRow(this, &FWidgetTypeCustomization::OnGenerateListItem) .SelectionMode(ESelectionMode::Single)
69 Вызывает OnFilterTextChanged(FText::GetEmpty())
71 Вызывает WidgetListView->SetSelection(GetCurrentValue())
73 Объявляет — TSharedRef<SVerticalBox> MenuContent = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &FWidgetTypeCustomization::OnFilterTextChanged) ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(SBox) .MaxDesiredHeight(300.0f) [ WidgetListView.ToSharedRef() ] ];
93 Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
95 Вызывает WidgetListComboButton->SetMenuContentWidgetToFocus(SearchBox)
97 Вызывает MenuBuilder.EndSection()
99 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1109299"></a>

## FWidgetTypeCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 102 · function

```
void FWidgetTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-1109300"></a>

## FWidgetTypeCustomization::OnSelectionChanged

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 107 · function

```
void FWidgetTypeCustomization::OnSelectionChanged(TWeakObjectPtr<UWidget> InItem,ESelectInfo::Type SelectionInfo)
```

AST · строки 107–124

```
109 Если (SelectionInfo != ESelectInfo::Direct)
111   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
112   Если (PropertyHandle.IsValid())
114     Объявляет — TArray<FString> Refrences;
115     Цикл — for (int32 Index = 0; Index < PropertyHandle->GetNumPerObjectValues(); Index++)
117       Вызывает Refrences.Add(InItem.Get()->GetPathName())
119     Вызывает PropertyHandle->SetPerObjectValues(Refrences)
121     Вызывает WidgetListComboButton->SetIsOpen(false)
```

<a id="sym-1109301"></a>

## FWidgetTypeCustomization::GetCurrentValue

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 126 · function

```
UWidget * FWidgetTypeCustomization::GetCurrentValue() const
```

AST · строки 126–144

```
128 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
129 Если (PropertyHandle.IsValid())
131   Объявляет — UObject* Object;
132   Выбор ветви — switch (PropertyHandle->GetValue(Object))
134     Ветка FPropertyAccess::Success
135       Если (UWidget* Widget = Cast<UWidget>(Object))
137         Возвращает Widget
139       Выходит из ближайшего цикла или switch — break;
143 Возвращает nullptr
```

<a id="sym-1109302"></a>

## FWidgetTypeCustomization::GetCurrentValueText

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 146 · function

```
FText FWidgetTypeCustomization::GetCurrentValueText() const
```

AST · строки 146–166

```
148 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
149 Если (PropertyHandle.IsValid())
151   Объявляет — UObject* Object;
152   Выбор ветви — switch (PropertyHandle->GetValue(Object))
154     Ветка FPropertyAccess::MultipleValues
155       Возвращает LOCTEXT("MultipleValues", "Multiple Values")
156     Ветка FPropertyAccess::Success
157       Если (UWidget* Widget = Cast<UWidget>(Object))
159         Возвращает Widget->GetLabelText()
161       Выходит из ближайшего цикла или switch — break;
165 Возвращает FText::GetEmpty()
```

<a id="sym-1109303"></a>

## FWidgetTypeCustomization::OnGenerateListItem

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 168 · function

```
TSharedRef<ITableRow> FWidgetTypeCustomization::OnGenerateListItem(TWeakObjectPtr<UWidget> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 168–182

```
170 Если (UWidget* Widget = InItem.Get())
172   Возвращает SNew(STableRow<TWeakObjectPtr<UWidget>>, OwnerTable) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Widget->GetLabelText()) ]
181 Возвращает SNew(STableRow<TWeakObjectPtr<UWidget>>, OwnerTable)
```

<a id="sym-1109304"></a>

## FWidgetTypeCustomization::OnFilterTextChanged

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 184 · function

```
void FWidgetTypeCustomization::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 184–229

```
186 Объявляет — FString CurrentFilterText = InFilterText.ToString();
188 Вызывает ReferenceableWidgets.Reset()
190 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandlePtr.Pin();
191 Если (PropertyHandle.IsValid())
193   Объявляет — FObjectPropertyBase* ObjectProperty = CastFieldChecked<FObjectPropertyBase>(PropertyHandle->GetProperty());
194   Объявляет — UClass* FilterWidgetClass = ObjectProperty->PropertyClass;
196   Объявляет — UWidgetBlueprint* WidgetBlueprint = Editor.Pin()->GetWidgetBlueprintObj();
197   Если (WidgetBlueprint)
199     Объявляет — TArray<UWidget*> AllWidgets;
200     Вызывает WidgetBlueprint->WidgetTree->GetAllWidgets(AllWidgets)
202     Вызывает AllWidgets.Sort([](const UWidget& LHS, const UWidget& RHS) { return LHS.GetLabelText().CompareTo(RHS.GetLabelText()) < 0; })
206     Перебор — for (UWidget* Widget : AllWidgets)
208       Если (Widget->bIsVariable == false && Widget->GetDisplayLabel().IsEmpty())
210         Переходит к следующей итерации — continue;
213       Если (!Widget->IsA(FilterWidgetClass))
215         Переходит к следующей итерации — continue;
218       Если (CurrentFilterText.IsEmpty() || Widget->GetClass()->GetName().Contains(CurrentFilterText) || Widget->GetDisplayLabel().Contains(CurrentFilterText))
222         Вызывает ReferenceableWidgets.Add(Widget)
228 Вызывает WidgetListView->RequestListRefresh()
```

<a id="sym-1109305"></a>

## FWidgetTypeCustomization::OnFilterTextChanged::__anonf35002af0102

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.cpp, строка 202 · function

```
FWidgetTypeCustomization::OnFilterTextChanged::__anonf35002af0102(const UWidget& LHS, const UWidget& RHS)
```

Лямбда AST · строки 202–204

```
202 Захват лямбды — []
203 Возвращает LHS.GetLabelText().CompareTo(RHS.GetLabelText()) < 0
```

<a id="sym-1109306"></a>

## FWidgetTypeCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 22 · function

```
TSharedRef<class IPropertyTypeCustomization> FWidgetTypeCustomization::MakeInstance(TSharedRef<FWidgetBlueprintEditor> InEditor)
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FWidgetTypeCustomization(InEditor))
```

<a id="sym-1109307"></a>

## FWidgetTypeCustomization::FWidgetTypeCustomization

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 27 · function

```
FWidgetTypeCustomization::FWidgetTypeCustomization(TSharedRef<FWidgetBlueprintEditor> InEditor)
```

AST · строки 27–30

```
28 Инициализирует — : Editor(InEditor)
29 Пустое тело функции.
```

<a id="sym-1109308"></a>

## FWidgetTypeCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 32 · prototype

```
void FWidgetTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109297)

<a id="sym-1109309"></a>

## FWidgetTypeCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 34 · prototype

```
void FWidgetTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109299)

<a id="sym-1109310"></a>

## FWidgetTypeCustomization::GetPopupContent

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 38 · prototype

```
TSharedRef<SWidget> FWidgetTypeCustomization::GetPopupContent()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109298)

<a id="sym-1109311"></a>

## FWidgetTypeCustomization::HandleMenuOpen

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 39 · prototype

```
void FWidgetTypeCustomization::HandleMenuOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1109312"></a>

## FWidgetTypeCustomization::OnGenerateListItem

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 41 · prototype

```
TSharedRef<ITableRow> FWidgetTypeCustomization::OnGenerateListItem(TWeakObjectPtr<UWidget> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109303)

<a id="sym-1109313"></a>

## FWidgetTypeCustomization::OnSelectionChanged

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 43 · prototype

```
void FWidgetTypeCustomization::OnSelectionChanged(TWeakObjectPtr<UWidget> InItem,ESelectInfo::Type SelectionInfo)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109300)

<a id="sym-1109314"></a>

## FWidgetTypeCustomization::GetCurrentValue

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 45 · prototype

```
UWidget * FWidgetTypeCustomization::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109301)

<a id="sym-1109315"></a>

## FWidgetTypeCustomization::GetCurrentValueText

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 46 · prototype

```
FText FWidgetTypeCustomization::GetCurrentValueText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109302)

<a id="sym-1109316"></a>

## FWidgetTypeCustomization::OnFilterTextChanged

Source/Editor/UMGEditor/Private/Customizations/WidgetTypeCustomization.h, строка 48 · prototype

```
void FWidgetTypeCustomization::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109304)

<a id="sym-1109317"></a>

## FDesignTimeUtils::GetArrangedWidget

Source/Editor/UMGEditor/Private/Designer/DesignTimeUtils.cpp, строка 18 · function

```
bool FDesignTimeUtils::GetArrangedWidget(TSharedRef<SWidget> Widget,FArrangedWidget & ArrangedWidget)
```

AST · строки 18–36

```
20 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(Widget);
21 Если ( !WidgetWindow.IsValid() )
23   Возвращает false
26 Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
28 Объявляет — FWidgetPath WidgetPath;
29 Если ( FSlateApplication::Get().GeneratePathToWidgetUnchecked(Widget, WidgetPath) )
31   Записывает в ArrangedWidget значение WidgetPath.FindArrangedWidget(Widget).Get(FArrangedWidget::GetNullWidget())
32   Возвращает true
35 Возвращает false
```

<a id="sym-1109318"></a>

## FDesignTimeUtils::GetArrangedWidgetRelativeToWindow

Source/Editor/UMGEditor/Private/Designer/DesignTimeUtils.cpp, строка 38 · function

```
bool FDesignTimeUtils::GetArrangedWidgetRelativeToWindow(TSharedRef<SWidget> Widget,FArrangedWidget & ArrangedWidget)
```

AST · строки 38–69

```
40 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(Widget);
41 Если ( !WidgetWindow.IsValid() )
43   Возвращает false
46 Цикл с условием — while( WidgetWindow->GetParentWidget().IsValid() )
48   Объявляет — TSharedRef<SWidget> CurrentWidget = WidgetWindow->GetParentWidget().ToSharedRef();
49   Объявляет — TSharedPtr<SWindow> ParentWidgetWindow = FSlateApplication::Get().FindWidgetWindow(CurrentWidget);
50   Если ( !ParentWidgetWindow.IsValid() )
52     Выходит из ближайшего цикла или switch — break;
54   Записывает в WidgetWindow значение ParentWidgetWindow
57 Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
59 Объявляет — FWidgetPath WidgetPath;
60 Если ( FSlateApplication::Get().GeneratePathToWidgetUnchecked(Widget, WidgetPath) )
62   Записывает в ArrangedWidget значение WidgetPath.FindArrangedWidget(Widget).Get(FArrangedWidget::GetNullWidget())
63   Вызывает ArrangedWidget.Geometry.AppendTransform(FSlateLayoutTransform(Inverse(CurrentWindowRef->GetPositionInScreen())))
65   Возвращает true
68 Возвращает false
```

<a id="sym-1109319"></a>

## FDesignTimeUtils::GetArrangedWidget

Source/Editor/UMGEditor/Private/Designer/DesignTimeUtils.h, строка 18 · prototype

```
bool FDesignTimeUtils::GetArrangedWidget(TSharedRef<SWidget> Widget,FArrangedWidget & ArrangedWidget)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109317)

<a id="sym-1109320"></a>

## FDesignTimeUtils::GetArrangedWidgetRelativeToWindow

Source/Editor/UMGEditor/Private/Designer/DesignTimeUtils.h, строка 20 · prototype

```
bool FDesignTimeUtils::GetArrangedWidgetRelativeToWindow(TSharedRef<SWidget> Widget,FArrangedWidget & ArrangedWidget)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109318)

<a id="sym-1109321"></a>

## FDesignerCommands::RegisterCommands

Source/Editor/UMGEditor/Private/Designer/DesignerCommands.cpp, строка 11 · function

```
void FDesignerCommands::RegisterCommands()
```

AST · строки 11–22

```
13 Вызывает UI_COMMAND( LayoutTransform, "Layout Transform Mode", "Adjust widget layout transform", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::W) )
14 Вызывает UI_COMMAND( RenderTransform, "Render Transform Mode", "Adjust widget render transform", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::E) )
16 Вызывает UI_COMMAND( LocationGridSnap, "Grid Snap", "Enables or disables snapping to the grid when dragging objects around", EUserInterfaceActionType::ToggleButton, FInputChord() )
17 Вызывает UI_COMMAND( RotationGridSnap, "Rotation Snap", "Enables or disables snapping objects to a rotation grid", EUserInterfaceActionType::ToggleButton, FInputChord() )
19 Вызывает UI_COMMAND( ToggleOutlines, "Show Outlines", "Enables or disables showing the dashed outlines", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G) )
20 Вызывает UI_COMMAND( ToggleRespectLocks, "Respect Locks", "Enables or disables respecting locks placed on widgets.  Normally locked widgets prevent being selected in the designer.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::L) )
21 Вызывает UI_COMMAND( ToggleLocalizationPreview, "Toggle Localization Preview", "Enables or disables the localization preview for the current preview language (see Editor Settings -> Region & Language).", EUserInterfaceActionType::ToggleButton, FInputChord() )
```

<a id="sym-1109322"></a>

## FDesignerCommands::FDesignerCommands

Source/Editor/UMGEditor/Private/Designer/DesignerCommands.h, строка 21 · function

```
FDesignerCommands::FDesignerCommands()
```

AST · строки 21–30

```
22 Инициализирует — : TCommands<FDesignerCommands> ( TEXT("WidgetDesigner"), // Context name for fast lookup NSLOCTEXT("Contexts", "DesignerCommands", "UMG Designer Commands"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1109323"></a>

## FDesignerCommands::RegisterCommands

Source/Editor/UMGEditor/Private/Designer/DesignerCommands.h, строка 55 · prototype

```
void FDesignerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109321)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1109324"></a>

## FZoomLevelEntry::FZoomLevelEntry

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 18 · function

```
FZoomLevelEntry::FZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 18–23

```
19 Инициализирует — : DisplayText(FText::Format(LOCTEXT("Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
22 Пустое тело функции.
```

<a id="sym-1109325"></a>

## FFixedZoomLevelsContainerDesignSurface::FFixedZoomLevelsContainerDesignSurface

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 33 · function

```
FFixedZoomLevelsContainerDesignSurface::FFixedZoomLevelsContainerDesignSurface()
```

AST · строки 33–66

```
35 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.150f, FText::FromString("-10"), EGraphRenderingLOD::LowestDetail))
36 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.175f, FText::FromString("-9"), EGraphRenderingLOD::LowestDetail))
37 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.200f, FText::FromString("-8"), EGraphRenderingLOD::LowestDetail))
38 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.225f, FText::FromString("-7"), EGraphRenderingLOD::LowDetail))
39 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.250f, FText::FromString("-6"), EGraphRenderingLOD::LowDetail))
40 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.375f, FText::FromString("-5"), EGraphRenderingLOD::MediumDetail))
41 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.500f, FText::FromString("-4"), EGraphRenderingLOD::MediumDetail))
42 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.675f, FText::FromString("-3"), EGraphRenderingLOD::MediumDetail))
43 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.750f, FText::FromString("-2"), EGraphRenderingLOD::DefaultDetail))
44 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.875f, FText::FromString("-1"), EGraphRenderingLOD::DefaultDetail))
45 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.000f, FText::FromString("1:1"), EGraphRenderingLOD::DefaultDetail))
46 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.250f, FText::FromString("+1"), EGraphRenderingLOD::DefaultDetail))
47 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.500f, FText::FromString("+2"), EGraphRenderingLOD::DefaultDetail))
48 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.750f, FText::FromString("+3"), EGraphRenderingLOD::FullyZoomedIn))
49 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.000f, FText::FromString("+4"), EGraphRenderingLOD::FullyZoomedIn))
50 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.250f, FText::FromString("+5"), EGraphRenderingLOD::FullyZoomedIn))
51 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.500f, FText::FromString("+6"), EGraphRenderingLOD::FullyZoomedIn))
52 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.750f, FText::FromString("+7"), EGraphRenderingLOD::FullyZoomedIn))
53 Вызывает ZoomLevels.Add(FZoomLevelEntry(3.000f, FText::FromString("+8"), EGraphRenderingLOD::FullyZoomedIn))
54 Вызывает ZoomLevels.Add(FZoomLevelEntry(3.250f, FText::FromString("+9"), EGraphRenderingLOD::FullyZoomedIn))
55 Вызывает ZoomLevels.Add(FZoomLevelEntry(3.500f, FText::FromString("+10"), EGraphRenderingLOD::FullyZoomedIn))
56 Вызывает ZoomLevels.Add(FZoomLevelEntry(4.000f, FText::FromString("+11"), EGraphRenderingLOD::FullyZoomedIn))
57 Вызывает ZoomLevels.Add(FZoomLevelEntry(5.000f, FText::FromString("+12"), EGraphRenderingLOD::FullyZoomedIn))
58 Вызывает ZoomLevels.Add(FZoomLevelEntry(6.000f, FText::FromString("+13"), EGraphRenderingLOD::FullyZoomedIn))
59 Вызывает ZoomLevels.Add(FZoomLevelEntry(7.000f, FText::FromString("+14"), EGraphRenderingLOD::FullyZoomedIn))
60 Вызывает ZoomLevels.Add(FZoomLevelEntry(8.000f, FText::FromString("+15"), EGraphRenderingLOD::FullyZoomedIn))
61 Вызывает ZoomLevels.Add(FZoomLevelEntry(9.000f, FText::FromString("+16"), EGraphRenderingLOD::FullyZoomedIn))
62 Вызывает ZoomLevels.Add(FZoomLevelEntry(10.000f, FText::FromString("+17"), EGraphRenderingLOD::FullyZoomedIn))
63 Вызывает ZoomLevels.Add(FZoomLevelEntry(11.000f, FText::FromString("+18"), EGraphRenderingLOD::FullyZoomedIn))
64 Вызывает ZoomLevels.Add(FZoomLevelEntry(12.000f, FText::FromString("+19"), EGraphRenderingLOD::FullyZoomedIn))
65 Вызывает ZoomLevels.Add(FZoomLevelEntry(13.000f, FText::FromString("+20"), EGraphRenderingLOD::FullyZoomedIn))
```

<a id="sym-1109326"></a>

## FFixedZoomLevelsContainerDesignSurface::GetZoomAmount

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 68 · function

```
float FFixedZoomLevelsContainerDesignSurface::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 68–72

```
70 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
71 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

<a id="sym-1109327"></a>

## FFixedZoomLevelsContainerDesignSurface::GetNearestZoomLevel

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 74 · function

```
int32 FFixedZoomLevelsContainerDesignSurface::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 74–85

```
76 Цикл — for ( int32 ZoomLevelIndex=0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex )
78   Если ( InZoomAmount <= GetZoomAmount(ZoomLevelIndex) )
80     Возвращает ZoomLevelIndex
84 Возвращает GetDefaultZoomLevel()
```

<a id="sym-1109328"></a>

## FFixedZoomLevelsContainerDesignSurface::GetZoomText

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 87 · function

```
FText FFixedZoomLevelsContainerDesignSurface::GetZoomText(int32 InZoomLevel) const
```

AST · строки 87–91

```
89 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
90 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-1109329"></a>

## FFixedZoomLevelsContainerDesignSurface::GetNumZoomLevels

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 93 · function

```
int32 FFixedZoomLevelsContainerDesignSurface::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает ZoomLevels.Num()
```

<a id="sym-1109330"></a>

## FFixedZoomLevelsContainerDesignSurface::GetDefaultZoomLevel

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 98 · function

```
int32 FFixedZoomLevelsContainerDesignSurface::GetDefaultZoomLevel() const
```

AST · строки 98–101

```
100 Возвращает 10
```

<a id="sym-1109331"></a>

## FFixedZoomLevelsContainerDesignSurface::GetLOD

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 103 · function

```
EGraphRenderingLOD::Type FFixedZoomLevelsContainerDesignSurface::GetLOD(int32 InZoomLevel) const
```

AST · строки 103–107

```
105 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
106 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-1109332"></a>

## SDesignSurface::Construct

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 115 · function

```
void SDesignSurface::Construct(const FArguments & InArgs)
```

AST · строки 115–157

```
117 Если ( !ZoomLevels )
119   Записывает в ZoomLevels значение MakeUnique<FFixedZoomLevelsContainerDesignSurface>()
121 Записывает в ZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
122 Записывает в PreviousZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
123 Вызывает PostChangedZoom()
124 Записывает в AllowContinousZoomInterpolation значение InArgs._AllowContinousZoomInterpolation
125 Записывает в bIsPanning значение false
126 Записывает в bIsZooming значение false
128 Записывает в ViewOffset значение FVector2D::ZeroVector
129 Записывает в bDrawGridLines значение true
131 Записывает в ZoomLevelFade значение FCurveSequence(0.0f, 1.0f)
132 Вызывает ZoomLevelFade.Play( this->AsShared() )
134 Записывает в ZoomLevelGraphFade значение FCurveSequence(0.0f, 0.5f)
135 Вызывает ZoomLevelGraphFade.Play( this->AsShared() )
137 Записывает в bDeferredZoomToExtents значение false
139 Записывает в bAllowContinousZoomInterpolation значение false
140 Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение false
142 Записывает в bRequireControlToOverZoom значение false
144 Записывает в ZoomTargetTopLeft значение FVector2D::ZeroVector
145 Записывает в ZoomTargetBottomRight значение FVector2D::ZeroVector
147 Записывает в ZoomToFitPadding значение FVector2D(100, 100)
148 Записывает в TotalGestureMagnify значение 0.0f
150 Записывает в TotalMouseDelta значение 0.0f
151 Записывает в ZoomStartOffset значение FVector2D::ZeroVector
153 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1109333"></a>

## SDesignSurface::HandleZoomToFit

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 159 · function

```
EActiveTimerReturnType SDesignSurface::HandleZoomToFit(double InCurrentTime,float InDeltaTime)
```

AST · строки 159–177

```
161 Объявляет — const FVector2D DesiredViewCenter = ( ZoomTargetTopLeft + ZoomTargetBottomRight ) * 0.5f;
162 Объявляет — const bool bDoneScrolling = ScrollToLocation(GetCachedGeometry(), DesiredViewCenter, bTeleportInsteadOfScrollingWhenZoomingToFit ? 1000.0f : InDeltaTime);
163 Объявляет — const bool bDoneZooming = ZoomToLocation(GetCachedGeometry().GetLocalSize(), ZoomTargetBottomRight - ZoomTargetTopLeft, bDoneScrolling);
165 Если (bDoneZooming && bDoneScrolling)
168   Записывает в ViewOffset значение DesiredViewCenter - ( 0.5f * GetCachedGeometry().GetLocalSize() / GetZoomAmount() )
170   Записывает в ZoomTargetTopLeft значение FVector2D::ZeroVector
171   Записывает в ZoomTargetBottomRight значение FVector2D::ZeroVector
173   Возвращает EActiveTimerReturnType::Stop
176 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1109334"></a>

## SDesignSurface::Tick

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 179 · function

```
void SDesignSurface::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 179–194

```
182 Объявляет — FSlateRect Bounds = ComputeAreaBounds();
183 Если ( bDeferredZoomToExtents )
185   Записывает в bDeferredZoomToExtents значение false
186   Записывает в ZoomTargetTopLeft значение FVector2D(Bounds.Left, Bounds.Top)
187   Записывает в ZoomTargetBottomRight значение FVector2D(Bounds.Right, Bounds.Bottom)
189   Если (!ActiveTimerHandle.IsValid())
191     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SDesignSurface::HandleZoomToFit))
```

<a id="sym-1109335"></a>

## SDesignSurface::OnCursorQuery

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 196 · function

```
FCursorReply SDesignSurface::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 196–204

```
198 Если ( bIsPanning )
200   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
203 Возвращает SCompoundWidget::OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-1109336"></a>

## SDesignSurface::OnPaint

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 206 · function

```
int32 SDesignSurface::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 206–218

```
209 Объявляет — int32 SceneIndex = FSlateApplication::Get().GetRenderer()->GetCurrentSceneIndex();
211 Вызывает OnPaintBackground(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
212 Объявляет — int32 Result = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
215 Вызывает FSlateApplication::Get().GetRenderer()->SetCurrentSceneIndex(SceneIndex)
217 Возвращает Result
```

<a id="sym-1109337"></a>

## SDesignSurface::OnPaintBackground

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 220 · function

```
void SDesignSurface::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 220–224

```
222 Объявляет — const FSlateBrush* BackgroundImage = FAppStyle::GetBrush(TEXT("Graph.Panel.SolidBackground"));
223 Вызывает PaintBackgroundAsLines(BackgroundImage, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1109338"></a>

## SDesignSurface::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 226 · function

```
FReply SDesignSurface::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 226–245

```
228 Вызывает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
230 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton || MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
232   Записывает в bIsPanning значение false
234   Записывает в ViewOffsetStart значение ViewOffset
235   Записывает в MouseDownPositionAbsolute значение MouseEvent.GetLastScreenSpacePosition()
238 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton || FSlateApplication::Get().IsUsingTrackpad())
240   Записывает в TotalMouseDelta значение 0.0f
241   Записывает в ZoomStartOffset значение MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition())
244 Возвращает FReply::Unhandled()
```

<a id="sym-1109339"></a>

## SDesignSurface::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 247 · function

```
FReply SDesignSurface::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 247–258

```
249 Вызывает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
251 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton || MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
253   Записывает в bIsPanning значение false
254   Записывает в bIsZooming значение false
257 Возвращает FReply::Unhandled()
```

<a id="sym-1109340"></a>

## SDesignSurface::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 260 · function

```
FReply SDesignSurface::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 260–308

```
262 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
263 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
264 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
265 Объявляет — const FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
267 Если ( HasMouseCapture() )
269   Объявляет — const FVector2D CursorDelta = MouseEvent.GetCursorDelta();
271   Объявляет — const bool bShouldZoom = bIsRightMouseButtonDown && (bIsLeftMouseButtonDown || bIsMiddleMouseButtonDown || ModifierKeysState.IsAltDown() || FSlateApplication::Get().IsUsingTrackpad());
272   Если ( bShouldZoom )
274     Объявляет — const double MouseZoomScaling = 0.04f;
275     Объявляет — FReply ReplyState = FReply::Handled();
277     Обновляет TotalMouseDelta операцией += с CursorDelta.X + CursorDelta.Y
279     Объявляет — const int32 ZoomLevelDelta = FMath::RoundToInt32(TotalMouseDelta * MouseZoomScaling);
282     Если (ZoomLevelDelta != 0)
284       Обновляет TotalMouseDelta операцией -= с (ZoomLevelDelta / MouseZoomScaling)
285       Записывает в bIsZooming значение true
289     Вызывает ChangeZoomLevel(ZoomLevelDelta, ZoomStartOffset, MouseEvent.IsControlDown())
291     Записывает в bIsPanning значение false
293     Возвращает ReplyState
295   Иначе
295     Если ( bIsRightMouseButtonDown || bIsMiddleMouseButtonDown )
297       Объявляет — FReply ReplyState = FReply::Handled();
299       Записывает в bIsPanning значение true
300       Записывает в bIsZooming значение false
301       Записывает в ViewOffset значение ViewOffsetStart + ( (MouseDownPositionAbsolute - MouseEvent.GetScreenSpacePosition()) / MyGeometry.Scale) / GetZoomAmount()
303       Возвращает ReplyState
307 Возвращает FReply::Unhandled()
```

<a id="sym-1109341"></a>

## SDesignSurface::OnMouseWheel

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 310 · function

```
FReply SDesignSurface::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 310–319

```
313 Объявляет — const FVector2D WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
314 Объявляет — const int32 ZoomLevelDelta = FMath::FloorToInt(MouseEvent.GetWheelDelta());
315 Вызывает ChangeZoomLevel(ZoomLevelDelta, WidgetSpaceCursorPos, !bRequireControlToOverZoom || MouseEvent.IsControlDown())
316 Записывает в MouseDownPositionAbsolute значение MouseEvent.GetScreenSpacePosition()
318 Возвращает FReply::Handled()
```

<a id="sym-1109342"></a>

## SDesignSurface::OnTouchGesture

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 321 · function

```
FReply SDesignSurface::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

AST · строки 321–349

```
323 Объявляет — const EGestureEvent GestureType = GestureEvent.GetGestureType();
324 Объявляет — const FVector2D GestureDelta = GestureEvent.GetGestureDelta();
325 Если ( GestureType == EGestureEvent::Magnify )
327   Обновляет TotalGestureMagnify операцией += с static_cast<float>(GestureDelta.X)
328   Если ( FMath::Abs(TotalGestureMagnify) > 0.07f )
331     Объявляет — const FVector2D WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal(GestureEvent.GetScreenSpacePosition());
332     Объявляет — const int32 ZoomLevelDelta = TotalGestureMagnify > 0.0f ? 1 : -1;
333     Вызывает ChangeZoomLevel(ZoomLevelDelta, WidgetSpaceCursorPos, !bRequireControlToOverZoom || GestureEvent.IsControlDown())
334     Записывает в MouseDownPositionAbsolute значение GestureEvent.GetScreenSpacePosition()
335     Записывает в TotalGestureMagnify значение 0.0f
337   Возвращает FReply::Handled()
339 Иначе
339   Если ( GestureType == EGestureEvent::Scroll )
341     Объявляет — const EScrollGestureDirection DirectionSetting = GetDefault<ULevelEditorViewportSettings>()->ScrollGestureDirectionForOrthoViewports;
342     Объявляет — const bool bUseDirectionInvertedFromDevice = DirectionSetting == EScrollGestureDirection::Natural || (DirectionSetting == EScrollGestureDirection::UseSystemSetting && GestureEvent.IsDirectionInvertedFromDevice());
344     Записывает в this->bIsPanning значение true
345     Обновляет ViewOffset операцией -= с (bUseDirectionInvertedFromDevice == GestureEvent.IsDirectionInvertedFromDevice() ? GestureDelta : -GestureDelta) / GetZoomAmount()
346     Возвращает FReply::Handled()
348 Возвращает FReply::Unhandled()
```

<a id="sym-1109343"></a>

## SDesignSurface::OnTouchEnded

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 351 · function

```
FReply SDesignSurface::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 351–355

```
353 Записывает в TotalGestureMagnify значение 0.0f
354 Возвращает FReply::Unhandled()
```

<a id="sym-1109344"></a>

## FancyMod

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 357 · function

```
float FancyMod(float Value,float Size)
```

AST · строки 357–360

```
359 Возвращает ( ( Value >= 0 ) ? 0.0f : Size ) + FMath::Fmod(Value, Size)
```

<a id="sym-1109345"></a>

## SDesignSurface::GetZoomAmount

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 362 · function

```
float SDesignSurface::GetZoomAmount() const
```

AST · строки 362–372

```
364 Если ( AllowContinousZoomInterpolation.Get() )
366   Возвращает FMath::Lerp(ZoomLevels->GetZoomAmount(PreviousZoomLevel), ZoomLevels->GetZoomAmount(ZoomLevel), ZoomLevelGraphFade.GetLerp())
368 Иначе
370   Возвращает ZoomLevels->GetZoomAmount(ZoomLevel)
```

<a id="sym-1109346"></a>

## SDesignSurface::ChangeZoomLevel

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 374 · function

```
void SDesignSurface::ChangeZoomLevel(int32 ZoomLevelDelta,const FVector2D & WidgetSpaceZoomOrigin,bool bOverrideZoomLimiting)
```

AST · строки 374–419

```
377 Объявляет — const FVector2D PointToMaintainGraphSpace = PanelCoordToGraphCoord(WidgetSpaceZoomOrigin);
379 Объявляет — const int32 DefaultZoomLevel = ZoomLevels->GetDefaultZoomLevel();
380 Объявляет — const int32 NumZoomLevels = ZoomLevels->GetNumZoomLevels();
382 Объявляет — const bool bAllowFullZoomRange = // To zoom in past 1:1 the user must press control ( ZoomLevel == DefaultZoomLevel && ZoomLevelDelta > 0 && bOverrideZoomLimiting ) || // If they are already zoomed in past 1:1, user may zoom freely ( ZoomLevel > DefaultZoomLevel );
388 Объявляет — const int32 OldZoomLevel = ZoomLevel;
390 Если ( bAllowFullZoomRange )
392   Записывает в ZoomLevel значение FMath::Clamp(ZoomLevel + ZoomLevelDelta, 0, NumZoomLevels - 1)
394 Иначе
397   Записывает в ZoomLevel значение FMath::Clamp(ZoomLevel + ZoomLevelDelta, 0, DefaultZoomLevel)
400 Если ( OldZoomLevel != ZoomLevel )
402   Вызывает PostChangedZoom()
405   Вызывает ZoomLevelFade.Play( this->AsShared() )
409   Объявляет — const FVector2D NewViewOffset = PointToMaintainGraphSpace - WidgetSpaceZoomOrigin / GetZoomAmount();
412   Обновляет ViewOffsetStart операцией += с (NewViewOffset - ViewOffset)
414   Записывает в ViewOffset значение NewViewOffset
416   Записывает в TotalMouseDelta значение 0.0f
```

<a id="sym-1109347"></a>

## SDesignSurface::ComputeSensibleBounds

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 421 · function

```
FSlateRect SDesignSurface::ComputeSensibleBounds() const
```

AST · строки 421–433

```
424 Объявляет — const float Padding = 100.0f;
426 Объявляет — FSlateRect Bounds = ComputeAreaBounds();
427 Обновляет Bounds.Left операцией -= с Padding
428 Обновляет Bounds.Top операцией -= с Padding
429 Обновляет Bounds.Right операцией -= с Padding
430 Обновляет Bounds.Bottom операцией -= с Padding
432 Возвращает Bounds
```

<a id="sym-1109348"></a>

## SDesignSurface::PostChangedZoom

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 435 · function

```
void SDesignSurface::PostChangedZoom()
```

AST · строки 435–437

```
436 Пустое тело функции.
```

<a id="sym-1109349"></a>

## SDesignSurface::ScrollToLocation

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 439 · function

```
bool SDesignSurface::ScrollToLocation(const FGeometry & MyGeometry,FVector2D DesiredCenterPosition,const float InDeltaTime)
```

AST · строки 439–449

```
441 Объявляет — const FVector2D HalfOFScreenInGraphSpace = 0.5f * MyGeometry.GetLocalSize() / GetZoomAmount();
442 Объявляет — FVector2D CurrentPosition = ViewOffset + HalfOFScreenInGraphSpace;
444 Объявляет — FVector2D NewPosition = FMath::Vector2DInterpTo(CurrentPosition, DesiredCenterPosition, InDeltaTime, 10.f);
445 Записывает в ViewOffset значение NewPosition - HalfOFScreenInGraphSpace
448 Возвращает ( ( NewPosition - DesiredCenterPosition ).SizeSquared() < 1.f )
```

<a id="sym-1109350"></a>

## SDesignSurface::ZoomToLocation

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 451 · function

```
bool SDesignSurface::ZoomToLocation(const FVector2D & CurrentSizeWithoutZoom,const FVector2D & InDesiredSize,bool bDoneScrolling)
```

AST · строки 451–510

```
453 Если ( bAllowContinousZoomInterpolation && ZoomLevelGraphFade.IsPlaying() )
455   Возвращает false
458 Объявляет — const int32 DefaultZoomLevel = ZoomLevels->GetDefaultZoomLevel();
459 Объявляет — const int32 NumZoomLevels = ZoomLevels->GetNumZoomLevels();
460 Объявляет — int32 DesiredZoom = DefaultZoomLevel;
463 Цикл — for ( int32 Zoom = 0; Zoom < DefaultZoomLevel; ++Zoom )
465   Объявляет — const FVector2D SizeWithZoom = (CurrentSizeWithoutZoom - ZoomToFitPadding) / ZoomLevels->GetZoomAmount(Zoom);
466   Объявляет — const FVector2D LeftOverSize = SizeWithZoom - InDesiredSize;
468   Если ( ( InDesiredSize.X > SizeWithZoom.X ) || ( InDesiredSize.Y > SizeWithZoom.Y ) )
471     Записывает в DesiredZoom значение FMath::Max<int32>(0, Zoom - 1)
472     Выходит из ближайшего цикла или switch — break;
476 Если ( DesiredZoom != ZoomLevel )
478   Если ( bAllowContinousZoomInterpolation )
481     Записывает в PreviousZoomLevel значение ZoomLevel
482     Записывает в ZoomLevel значение FMath::Clamp(DesiredZoom, 0, NumZoomLevels - 1)
483     Вызывает ZoomLevelGraphFade.Play(this->AsShared())
484     Возвращает false
486   Иначе
489     Если ( DesiredZoom < ZoomLevel )
492       Записывает в ZoomLevel значение PreviousZoomLevel = DesiredZoom
493       Вызывает ZoomLevelFade.Play(this->AsShared())
495     Иначе
498       Если ( bDoneScrolling )
500         Записывает в ZoomLevel значение PreviousZoomLevel = DesiredZoom
501         Вызывает ZoomLevelFade.Play(this->AsShared())
506   Вызывает PostChangedZoom()
509 Возвращает true
```

<a id="sym-1109351"></a>

## SDesignSurface::ZoomToFit

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 512 · function

```
void SDesignSurface::ZoomToFit(bool bInstantZoom)
```

AST · строки 512–516

```
514 Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение bInstantZoom
515 Записывает в bDeferredZoomToExtents значение true
```

<a id="sym-1109352"></a>

## SDesignSurface::GetZoomText

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 518 · function

```
FText SDesignSurface::GetZoomText() const
```

Возвращает результат ZoomLevels->GetZoomText с аргументами ZoomLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает ZoomLevels->GetZoomText(ZoomLevel)
```

<a id="sym-1109353"></a>

## SDesignSurface::GetZoomTextColorAndOpacity

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 523 · function

```
FSlateColor SDesignSurface::GetZoomTextColorAndOpacity() const
```

AST · строки 523–526

```
525 Возвращает FLinearColor(1, 1, 1, 1.25f - ZoomLevelFade.GetLerp())
```

<a id="sym-1109354"></a>

## SDesignSurface::ComputeAreaBounds

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 528 · function

```
FSlateRect SDesignSurface::ComputeAreaBounds() const
```

Возвращает результат FSlateRect с аргументами 0, 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает FSlateRect(0, 0, 0, 0)
```

<a id="sym-1109355"></a>

## SDesignSurface::GetViewOffset

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 533 · function

```
FVector2D SDesignSurface::GetViewOffset() const
```

AST · строки 533–536

```
535 Возвращает ViewOffset
```

<a id="sym-1109356"></a>

## SDesignSurface::GraphCoordToPanelCoord

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 538 · function

```
FVector2D SDesignSurface::GraphCoordToPanelCoord(const FVector2D & GraphSpaceCoordinate) const
```

AST · строки 538–541

```
540 Возвращает ( GraphSpaceCoordinate - GetViewOffset() ) * GetZoomAmount()
```

<a id="sym-1109357"></a>

## SDesignSurface::PanelCoordToGraphCoord

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 543 · function

```
FVector2D SDesignSurface::PanelCoordToGraphCoord(const FVector2D & PanelSpaceCoordinate) const
```

AST · строки 543–546

```
545 Возвращает PanelSpaceCoordinate / GetZoomAmount() + GetViewOffset()
```

<a id="sym-1109358"></a>

## SDesignSurface::GetGraphRulePeriod

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 548 · function

```
int32 SDesignSurface::GetGraphRulePeriod() const
```

AST · строки 548–551

```
550 Возвращает (int32)FAppStyle::GetFloat("Graph.Panel.GridRulePeriod")
```

<a id="sym-1109359"></a>

## SDesignSurface::GetGridScaleAmount

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 553 · function

```
float SDesignSurface::GetGridScaleAmount() const
```

AST · строки 553–556

```
555 Возвращает 1
```

<a id="sym-1109360"></a>

## SDesignSurface::PaintBackgroundAsLines

Source/Editor/UMGEditor/Private/Designer/SDesignSurface.cpp, строка 558 · function

```
void SDesignSurface::PaintBackgroundAsLines(const FSlateBrush * BackgroundImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 558–658

```
560 Объявляет — const bool bAntialias = GetDefault<UEditorStyleSettings>()->bAntiAliasGrid;
562 Объявляет — const int32 RulePeriod = GetGraphRulePeriod();
563 Вызывает check(RulePeriod > 0)
565 Объявляет — const FLinearColor RegularColor(FAppStyle::GetColor("Graph.Panel.GridLineColor"));
566 Объявляет — const FLinearColor RuleColor(FAppStyle::GetColor("Graph.Panel.GridRuleColor"));
567 Объявляет — const FLinearColor CenterColor(FAppStyle::GetColor("Graph.Panel.GridCenterColor"));
568 Объявляет — const float GraphSmallestGridSize = 8.0f;
569 Объявляет — const float RawZoomFactor = GetZoomAmount();
570 Объявляет — const float NominalGridSize = GetSnapGridSize() * GetGridScaleAmount();
572 Объявляет — float ZoomFactor = RawZoomFactor;
573 Объявляет — float Inflation = 1.0f;
574 Цикл с условием — while ( ZoomFactor*Inflation*NominalGridSize <= GraphSmallestGridSize )
576   Обновляет Inflation операцией *= с 2.0f
579 Объявляет — const float GridCellSize = NominalGridSize * ZoomFactor * Inflation;
581 Объявляет — FVector2f LocalGridOrigin = AllottedGeometry.AbsoluteToLocal(GridOrigin);
583 Объявляет — float ImageOffsetX = LocalGridOrigin.X - ((GridCellSize*RulePeriod) * FMath::Max(FMath::CeilToInt(LocalGridOrigin.X / (GridCellSize*RulePeriod)), 0));
584 Объявляет — float ImageOffsetY = LocalGridOrigin.Y - ((GridCellSize*RulePeriod) * FMath::Max(FMath::CeilToInt(LocalGridOrigin.Y / (GridCellSize*RulePeriod)), 0));
587 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry(), BackgroundImage )
594 Если (bDrawGridLines)
596   Объявляет — TArray<FVector2D> LinePoints;
597   Операция — new (LinePoints)FVector2D(0.0f, 0.0f)
598   Операция — new (LinePoints)FVector2D(0.0f, 0.0f)
601   Цикл — for (int32 GridIndex = 0; ImageOffsetY < AllottedGeometry.GetLocalSize().Y; ImageOffsetY += GridCellSize, ++GridIndex)
603     Если (ImageOffsetY >= 0.0f)
605       Объявляет — const bool bIsRuleLine = (GridIndex % RulePeriod) == 0;
606       Объявляет — const int32 Layer = bIsRuleLine ? (DrawLayerId + 1) : DrawLayerId;
608       Объявляет — const FLinearColor* Color = bIsRuleLine ? &RuleColor : &RegularColor;
609       Если (FMath::IsNearlyEqual(LocalGridOrigin.Y, ImageOffsetY, 1.0f))
611         Записывает в Color значение &CenterColor
614       Записывает в LinePoints[0] значение FVector2D(0.0f, ImageOffsetY)
615       Записывает в LinePoints[1] значение FVector2D(AllottedGeometry.GetLocalSize().X, ImageOffsetY)
617       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, Layer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, *Color, bAntialias)
629   Цикл — for (int32 GridIndex = 0; ImageOffsetX < AllottedGeometry.GetLocalSize().X; ImageOffsetX += GridCellSize, ++GridIndex)
631     Если (ImageOffsetX >= 0.0f)
633       Объявляет — const bool bIsRuleLine = (GridIndex % RulePeriod) == 0;
634       Объявляет — const int32 Layer = bIsRuleLine ? (DrawLayerId + 1) : DrawLayerId;
636       Объявляет — const FLinearColor* Color = bIsRuleLine ? &RuleColor : &RegularColor;
637       Если (FMath::IsNearlyEqual(LocalGridOrigin.X, ImageOffsetX, 1.0f))
639         Записывает в Color значение &CenterColor
642       Записывает в LinePoints[0] значение FVector2D(ImageOffsetX, 0.0f)
643       Записывает в LinePoints[1] значение FVector2D(ImageOffsetX, AllottedGeometry.GetLocalSize().Y)
645       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, Layer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, *Color, bAntialias)
657 Обновляет DrawLayerId операцией += с 2
```

<a id="sym-1109361"></a>

## SDesignerToolBar::Construct

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 27 · function

```
void SDesignerToolBar::Construct(const FArguments & InArgs)
```

AST · строки 27–37

```
29 Записывает в CommandList значение InArgs._CommandList
31 Операция — ChildSlot [ MakeToolBar(InArgs._Extenders) ]
36 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-1109362"></a>

## SDesignerToolBar::MakeToolBar

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 39 · function

```
TSharedRef<SWidget> SDesignerToolBar::MakeToolBar(const TSharedPtr<FExtender> InExtenders)
```

AST · строки 39–109

```
41 Объявляет — FToolBarBuilder ToolbarBuilder( CommandList, FMultiBoxCustomization::None, InExtenders );
44 Объявляет — FName ToolBarStyle = "EditorViewportToolBar";
45 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
46 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
48 Вызывает ToolbarBuilder.BeginSection("Localization")
50 Объявляет — FUICommandInfo* ToggleLocalizationPreviewCommand = FDesignerCommands::Get().ToggleLocalizationPreview.Get();
52 Вызывает ToolbarBuilder.AddWidget(SNew(SViewportToolBarComboMenu) .Cursor(EMouseCursor::Default) .IsChecked(this, &SDesignerToolBar::IsLocalizationPreviewChecked) .OnCheckStateChanged(this, &SDesignerToolBar::HandleToggleLocalizationPreview) .Label(this, &SDesignerToolBar::GetLocalizationPreviewLabel) .OnGetMenuContent(this, &SDesignerToolBar::FillLocalizationPreviewMenu) .ToggleButtonToolTip(ToggleLocalizationPreviewCommand->GetDescription()) .MenuButtonToolTip(LOCTEXT("ToggleLocalizationPreview_MenuToolTip", "Choose the localization preview language")) .Icon(ToggleLocalizationPreviewCommand->GetIcon()) .ParentToolBar(SharedThis(this)) , "ToggleLocalizationPreview")
64 Вызывает ToolbarBuilder.EndSection()
67 Вызывает ToolbarBuilder.SetIsFocusable( false )
69 Вызывает ToolbarBuilder.BeginSection("View")
70 Вызывает ToolbarBuilder.BeginBlockGroup()
71 Вызывает ToolbarBuilder.AddToolBarButton(FDesignerCommands::Get().ToggleOutlines, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), "ToggleOutlines")
72 Вызывает ToolbarBuilder.AddToolBarButton(FDesignerCommands::Get().ToggleRespectLocks, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), "ToggleRespectLocks")
73 Вызывает ToolbarBuilder.AddToolBarButton(FSequencerCommands::Get().ToggleLimitViewportSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), "ToggleLimitViewportSelection")
74 Вызывает ToolbarBuilder.EndBlockGroup()
75 Вызывает ToolbarBuilder.EndSection()
77 Вызывает ToolbarBuilder.BeginSection("Transform")
78 Вызывает ToolbarBuilder.BeginBlockGroup()
80 Вызывает ToolbarBuilder.AddToolBarButton( FDesignerCommands::Get().LayoutTransform, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), "LayoutTransform" )
81 Вызывает ToolbarBuilder.AddToolBarButton( FDesignerCommands::Get().RenderTransform, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), "RenderTransform" )
83 Вызывает ToolbarBuilder.EndBlockGroup()
84 Вызывает ToolbarBuilder.EndSection()
86 Вызывает ToolbarBuilder.BeginSection("LocationGridSnap")
89 Объявляет — FUICommandInfo* Command = FDesignerCommands::Get().LocationGridSnap.Get();
91 Объявляет — static FName PositionSnapName = FName(TEXT("PositionSnap"));
94 Вызывает ToolbarBuilder.AddWidget(SNew(SViewportToolBarComboMenu) .Cursor(EMouseCursor::Default) .IsChecked(this, &SDesignerToolBar::IsLocationGridSnapChecked) .OnCheckStateChanged(this, &SDesignerToolBar::HandleToggleLocationGridSnap) .Label(this, &SDesignerToolBar::GetLocationGridLabel) .OnGetMenuContent(this, &SDesignerToolBar::FillLocationGridSnapMenu) .ToggleButtonToolTip(Command->GetDescription()) .MenuButtonToolTip(LOCTEXT("LocationGridSnap_ToolTip", "Set the Position Grid Snap value")) .Icon(Command->GetIcon()) .ParentToolBar(SharedThis(this)) , PositionSnapName)
106 Вызывает ToolbarBuilder.EndSection()
108 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-1109363"></a>

## SDesignerToolBar::IsLocationGridSnapChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 111 · function

```
ECheckBoxState SDesignerToolBar::IsLocationGridSnapChecked() const
```

AST · строки 111–114

```
113 Возвращает GetDefault<UWidgetDesignerSettings>()->GridSnapEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1109364"></a>

## SDesignerToolBar::HandleToggleLocationGridSnap

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 116 · function

```
void SDesignerToolBar::HandleToggleLocationGridSnap(ECheckBoxState InState)
```

AST · строки 116–120

```
118 Объявляет — UWidgetDesignerSettings* ViewportSettings = GetMutableDefault<UWidgetDesignerSettings>();
119 Записывает в ViewportSettings->GridSnapEnabled значение !ViewportSettings->GridSnapEnabled
```

<a id="sym-1109365"></a>

## SDesignerToolBar::GetLocationGridLabel

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 122 · function

```
FText SDesignerToolBar::GetLocationGridLabel() const
```

AST · строки 122–126

```
124 Объявляет — const UWidgetDesignerSettings* ViewportSettings = GetDefault<UWidgetDesignerSettings>();
125 Возвращает FText::AsNumber(ViewportSettings->GridSnapSize)
```

<a id="sym-1109366"></a>

## SDesignerToolBar::FillLocationGridSnapMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 128 · function

```
TSharedRef<SWidget> SDesignerToolBar::FillLocationGridSnapMenu()
```

AST · строки 128–175

```
130 Объявляет — TArray<float> GridSizes;
131 Вызывает GridSizes.Add(1)
132 Вызывает GridSizes.Add(2)
133 Вызывает GridSizes.Add(3)
134 Вызывает GridSizes.Add(4)
135 Вызывает GridSizes.Add(5)
136 Вызывает GridSizes.Add(10)
137 Вызывает GridSizes.Add(15)
138 Вызывает GridSizes.Add(25)
140 Объявляет — UE::UnrealEd::FLocationGridCheckboxListExecuteActionDelegate ExecuteDelegate = UE::UnrealEd::FLocationGridCheckboxListExecuteActionDelegate::CreateLambda( [GridSizes](int CurrGridSizeIndex) { UWidgetDesignerSettings* ViewportSettings = GetMutableDefault<UWidgetDesignerSettings>(); const int32 CurrGridSize = GridSizes[CurrGridSizeIndex]; ViewportSettings->GridSnapSize = CurrGridSize; } );
150 Объявляет — UE::UnrealEd::FLocationGridCheckboxListIsCheckedDelegate IsCheckedDelegate = UE::UnrealEd::FLocationGridCheckboxListIsCheckedDelegate::CreateLambda( [GridSizes](int CurrGridSizeIndex) { const UWidgetDesignerSettings* ViewportSettings = GetDefault<UWidgetDesignerSettings>(); const int32 CurrGridSize = GridSizes[CurrGridSizeIndex]; return (ViewportSettings->GridSnapSize == CurrGridSize); } );
160 Объявляет — UE::UnrealEd::FLocationGridValuesArrayDelegate GridSizesDelegate = UE::UnrealEd::FLocationGridValuesArrayDelegate::CreateLambda( [GridSizes]() { return GridSizes; } );
168 Объявляет — UE::UnrealEd::FLocationGridSnapMenuOptions MenuOptions;
169 Записывает в MenuOptions.MenuName значение "UMG_LocationGridCheckboxList"
170 Записывает в MenuOptions.ExecuteDelegate значение ExecuteDelegate
171 Записывает в MenuOptions.IsCheckedDelegate значение IsCheckedDelegate
172 Записывает в MenuOptions.GridValuesArrayDelegate значение GridSizesDelegate
173 Записывает в MenuOptions.CommandList значение CommandList
174 Возвращает UE::UnrealEd::CreateLocationGridSnapMenu(MenuOptions)
```

<a id="sym-1109367"></a>

## SDesignerToolBar::FillLocationGridSnapMenu::__anon3d9e304c0102

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 143 · function

```
SDesignerToolBar::FillLocationGridSnapMenu::__anon3d9e304c0102(int CurrGridSizeIndex)
```

Лямбда AST · строки 143–147

```
142 Захват лямбды — [GridSizes]
144 Объявляет — UWidgetDesignerSettings* ViewportSettings = GetMutableDefault<UWidgetDesignerSettings>();
145 Объявляет — const int32 CurrGridSize = GridSizes[CurrGridSizeIndex];
146 Записывает в ViewportSettings->GridSnapSize значение CurrGridSize
```

<a id="sym-1109368"></a>

## SDesignerToolBar::FillLocationGridSnapMenu::__anon3d9e304c0202

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 153 · function

```
SDesignerToolBar::FillLocationGridSnapMenu::__anon3d9e304c0202(int CurrGridSizeIndex)
```

Лямбда AST · строки 153–157

```
152 Захват лямбды — [GridSizes]
154 Объявляет — const UWidgetDesignerSettings* ViewportSettings = GetDefault<UWidgetDesignerSettings>();
155 Объявляет — const int32 CurrGridSize = GridSizes[CurrGridSizeIndex];
156 Возвращает (ViewportSettings->GridSnapSize == CurrGridSize)
```

<a id="sym-1109369"></a>

## SDesignerToolBar::FillLocationGridSnapMenu::__anon3d9e304c0302

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 163 · function

```
SDesignerToolBar::FillLocationGridSnapMenu::__anon3d9e304c0302()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [GridSizes]
164 Возвращает GridSizes
```

<a id="sym-1109370"></a>

## SDesignerToolBar::SetGridSize

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 177 · function

```
void SDesignerToolBar::SetGridSize(int32 InGridSize)
```

AST · строки 177–181

```
179 Объявляет — UWidgetDesignerSettings* ViewportSettings = GetMutableDefault<UWidgetDesignerSettings>();
180 Записывает в ViewportSettings->GridSnapSize значение InGridSize
```

<a id="sym-1109371"></a>

## SDesignerToolBar::IsGridSizeChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 183 · function

```
bool SDesignerToolBar::IsGridSizeChecked(int32 InGridSnapSize)
```

AST · строки 183–187

```
185 Объявляет — const UWidgetDesignerSettings* ViewportSettings = GetDefault<UWidgetDesignerSettings>();
186 Возвращает ( ViewportSettings->GridSnapSize == InGridSnapSize )
```

<a id="sym-1109372"></a>

## SDesignerToolBar::IsLocalizationPreviewChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 189 · function

```
ECheckBoxState SDesignerToolBar::IsLocalizationPreviewChecked() const
```

AST · строки 189–192

```
191 Возвращает FTextLocalizationManager::Get().IsGameLocalizationPreviewEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1109373"></a>

## SDesignerToolBar::HandleToggleLocalizationPreview

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 194 · function

```
void SDesignerToolBar::HandleToggleLocalizationPreview(ECheckBoxState InState)
```

AST · строки 194–204

```
196 Если (InState == ECheckBoxState::Checked)
198   Вызывает FTextLocalizationManager::Get().EnableGameLocalizationPreview()
200 Иначе
202   Вызывает FTextLocalizationManager::Get().DisableGameLocalizationPreview()
```

<a id="sym-1109374"></a>

## SDesignerToolBar::GetLocalizationPreviewLabel

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 206 · function

```
FText SDesignerToolBar::GetLocalizationPreviewLabel() const
```

AST · строки 206–210

```
208 Объявляет — const FString PreviewGameLanguage = FTextLocalizationManager::Get().GetConfiguredGameLocalizationPreviewLanguage();
209 Возвращает PreviewGameLanguage.IsEmpty() ? LOCTEXT("LocalizationPreviewLanguage_None", "None") : FText::AsCultureInvariant(PreviewGameLanguage)
```

<a id="sym-1109375"></a>

## SDesignerToolBar::FillLocalizationPreviewMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 212 · function

```
TSharedRef<SWidget> SDesignerToolBar::FillLocalizationPreviewMenu()
```

AST · строки 212–267

```
214 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
215 Объявляет — FMenuBuilder LocationGridMenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
217 Объявляет — TArray<FCultureRef> GameCultures;
219 Объявляет — const TArray<FString> LocalizedCultureNames = FTextLocalizationManager::Get().GetLocalizedCultureNames(ELocalizationLoadFlags::Game);
220 Записывает в GameCultures значение FInternationalization::Get().GetAvailableCultures(LocalizedCultureNames, false)
223 Вызывает LocationGridMenuBuilder.BeginSection("LocalizationPreviewLanguage", LOCTEXT("LocalizationPreviewLanguage", "Preview Language"))
224 Вызывает LocationGridMenuBuilder.AddMenuEntry( LOCTEXT("LocalizationPreviewLanguage_None", "None"), LOCTEXT("LocalizationPreviewLanguage_None_ToolTip", "Clear the active localization preview language"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&SDesignerToolBar::SetLocalizationPreviewLanguage, FString()), FCanExecuteAction(), FIsActionChecked::CreateStatic(&SDesignerToolBar::IsLocalizationPreviewLanguageChecked, FString()) ), NAME_None, EUserInterfaceActionType::RadioButton )
236 Перебор — for (const FCultureRef& GameCulture : GameCultures)
238   Вызывает LocationGridMenuBuilder.AddMenuEntry( FText::AsCultureInvariant(GameCulture->GetDisplayName()), FText::Format(LOCTEXT("LocalizationPreviewLanguage_ToolTip", "Set the active localization preview language to '{0}'"), FText::AsCultureInvariant(GameCulture->GetName())), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&SDesignerToolBar::SetLocalizationPreviewLanguage, GameCulture->GetName()), FCanExecuteAction(), FIsActionChecked::CreateStatic(&SDesignerToolBar::IsLocalizationPreviewLanguageChecked, GameCulture->GetName()) ), NAME_None, EUserInterfaceActionType::RadioButton )
251 Вызывает LocationGridMenuBuilder.EndSection()
253 Вызывает LocationGridMenuBuilder.BeginSection("LocalizationSettings", LOCTEXT("LocalizationSettings", "Settings"))
254 Вызывает LocationGridMenuBuilder.AddMenuEntry( LOCTEXT("LocalizationSettings_RegionAndLanguage", "Region & Language"), LOCTEXT("LocalizationSettings_RegionAndLanguage_ToolTip", "Open the 'Region & Language' settings for the editor"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&SDesignerToolBar::OpenRegionAndLanguageSettings) ), NAME_None, EUserInterfaceActionType::Button )
264 Вызывает LocationGridMenuBuilder.EndSection()
266 Возвращает LocationGridMenuBuilder.MakeWidget()
```

<a id="sym-1109376"></a>

## SDesignerToolBar::SetLocalizationPreviewLanguage

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 269 · function

```
void SDesignerToolBar::SetLocalizationPreviewLanguage(FString InCulture)
```

AST · строки 269–273

```
271 Вызывает FTextLocalizationManager::Get().ConfigureGameLocalizationPreviewLanguage(InCulture)
272 Вызывает FTextLocalizationManager::Get().EnableGameLocalizationPreview()
```

<a id="sym-1109377"></a>

## SDesignerToolBar::IsLocalizationPreviewLanguageChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 275 · function

```
bool SDesignerToolBar::IsLocalizationPreviewLanguageChecked(FString InCulture)
```

AST · строки 275–279

```
277 Объявляет — const FString PreviewGameLanguage = FTextLocalizationManager::Get().GetConfiguredGameLocalizationPreviewLanguage();
278 Возвращает PreviewGameLanguage == InCulture
```

<a id="sym-1109378"></a>

## SDesignerToolBar::OpenRegionAndLanguageSettings

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.cpp, строка 281 · function

```
void SDesignerToolBar::OpenRegionAndLanguageSettings()
```

AST · строки 281–284

```
283 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Internationalization")
```

<a id="sym-1109379"></a>

## SDesignerToolBar::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 26 · function

```
SDesignerToolBar::SLATE_BEGIN_ARGS(SDesignerToolBar)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1109380"></a>

## SDesignerToolBar::SLATE_ARGUMENT

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 27 · prototype

```
SDesignerToolBar::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1109381"></a>

## SDesignerToolBar::MakeToolBar

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 38 · prototype

```
TSharedRef<SWidget> SDesignerToolBar::MakeToolBar(const TSharedPtr<FExtender> InExtenders)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109362)

Комментарий исходника

```
Static: Creates a widget for the main tool bar

@return	New widget
```

<a id="sym-1109382"></a>

## SDesignerToolBar::IsLocationGridSnapChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 42 · prototype

```
ECheckBoxState SDesignerToolBar::IsLocationGridSnapChecked() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109363)

Комментарий исходника

```
Begin Grid Snapping
```

<a id="sym-1109383"></a>

## SDesignerToolBar::HandleToggleLocationGridSnap

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 43 · prototype

```
void SDesignerToolBar::HandleToggleLocationGridSnap(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109364)

<a id="sym-1109384"></a>

## SDesignerToolBar::GetLocationGridLabel

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 44 · prototype

```
FText SDesignerToolBar::GetLocationGridLabel() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109365)

<a id="sym-1109385"></a>

## SDesignerToolBar::FillLocationGridSnapMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 45 · prototype

```
TSharedRef<SWidget> SDesignerToolBar::FillLocationGridSnapMenu()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109366)

<a id="sym-1109386"></a>

## SDesignerToolBar::SetGridSize

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 46 · prototype

```
void SDesignerToolBar::SetGridSize(int32 InGridSize)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109370)

<a id="sym-1109387"></a>

## SDesignerToolBar::IsGridSizeChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 47 · prototype

```
bool SDesignerToolBar::IsGridSizeChecked(int32 InGridSnapSize)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109371)

<a id="sym-1109388"></a>

## SDesignerToolBar::IsLocalizationPreviewChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 51 · prototype

```
ECheckBoxState SDesignerToolBar::IsLocalizationPreviewChecked() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109372)

Комментарий исходника

```
Begin Localization Preview
```

<a id="sym-1109389"></a>

## SDesignerToolBar::HandleToggleLocalizationPreview

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 52 · prototype

```
void SDesignerToolBar::HandleToggleLocalizationPreview(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109373)

<a id="sym-1109390"></a>

## SDesignerToolBar::GetLocalizationPreviewLabel

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 53 · prototype

```
FText SDesignerToolBar::GetLocalizationPreviewLabel() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109374)

<a id="sym-1109391"></a>

## SDesignerToolBar::FillLocalizationPreviewMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 54 · prototype

```
TSharedRef<SWidget> SDesignerToolBar::FillLocalizationPreviewMenu()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109375)

<a id="sym-1109392"></a>

## SDesignerToolBar::SetLocalizationPreviewLanguage

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 55 · prototype

```
void SDesignerToolBar::SetLocalizationPreviewLanguage(FString InCulture)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109376)

<a id="sym-1109393"></a>

## SDesignerToolBar::IsLocalizationPreviewLanguageChecked

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 56 · prototype

```
bool SDesignerToolBar::IsLocalizationPreviewLanguageChecked(FString InCulture)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109377)

<a id="sym-1109394"></a>

## SDesignerToolBar::OpenRegionAndLanguageSettings

Source/Editor/UMGEditor/Private/Designer/SDesignerToolBar.h, строка 57 · prototype

```
void SDesignerToolBar::OpenRegionAndLanguageSettings()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109378)

<a id="sym-1109395"></a>

## SResizeDesignerHandle::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 96 · function

```
SResizeDesignerHandle::SLATE_BEGIN_ARGS(SResizeDesignerHandle)
```

AST · строки 96–99

```
97 Записывает в _Visibility значение EVisibility::Visible
98 Записывает в _Cursor значение EMouseCursor::ResizeSouthEast
```

<a id="sym-1109396"></a>

## SResizeDesignerHandle::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 100 · function

```
SResizeDesignerHandle::SLATE_END_ARGS()
```

Границы Ctags · строки 100–112

```
104 Записывает в Designer значение InDesigner
105 Записывает в bResizing значение false
107 Операция — ChildSlot [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("UMGEditor.ResizeAreaHandle")) ]
```

<a id="sym-1109397"></a>

## SResizeDesignerHandle::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 115 · function

```
FReply SResizeDesignerHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–125

```
117 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
119   Записывает в bResizing значение true
120   Записывает в AbsoluteOffset значение MouseEvent.GetScreenSpacePosition() - FVector2D(MyGeometry.AbsolutePosition)
121   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
124 Возвращает FReply::Unhandled()
```

<a id="sym-1109398"></a>

## SResizeDesignerHandle::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 127 · function

```
FReply SResizeDesignerHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 127–138

```
129 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
131   Объявляет — TSharedPtr<SDesignerView> DesignerView = Designer.Pin();
132   Записывает в bResizing значение false
133   Вызывает DesignerView->EndResizingArea()
134   Возвращает FReply::Handled().ReleaseMouseCapture()
137 Возвращает FReply::Unhandled()
```

<a id="sym-1109399"></a>

## SResizeDesignerHandle::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 140 · function

```
FReply SResizeDesignerHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 140–176

```
142 Если (bResizing)
144   Объявляет — TSharedPtr<SDesignerView> DesignerView = Designer.Pin();
145   Если (!DesignerView)
147     Возвращает FReply::Unhandled()
150   Вызывает DesignerView->BeginResizingArea()
152   Объявляет — const float ZoomAmount = DesignerView->GetZoomAmount();
154   Объявляет — FVector2D AreaSize = (MouseEvent.GetScreenSpacePosition() - AbsoluteOffset) - DesignerView->GetWidgetOriginAbsolute();
155   Обновляет AreaSize операцией /= с ZoomAmount
156   Обновляет AreaSize операцией /= с MyGeometry.Scale
158   Если (const UWidgetEditingProjectSettings* Settings = DesignerView->GetRelevantSettings())
160     Перебор — for (const FDebugResolution& Resolution : Settings->DebugResolutions)
162       Если (((AreaSize - FVector2D(Resolution.Width, Resolution.Height)) * ZoomAmount).Size() < 10.0f)
164         Записывает в AreaSize значение FVector2D(Resolution.Width, Resolution.Height)
165         Выходит из ближайшего цикла или switch — break;
170   Вызывает DesignerView->SetPreviewAreaSize((int32)AreaSize.X, (int32)AreaSize.Y)
172   Возвращает FReply::Handled()
175 Возвращает FReply::Unhandled()
```

<a id="sym-1109400"></a>

## FWidgetHitResult::FWidgetHitResult

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 197 · function

```
FWidgetHitResult::FWidgetHitResult()
```

AST · строки 197–201

```
198 Инициализирует — : WidgetArranged(SNullWidget::NullWidget, FGeometry()) , NamedSlotArranged(SNullWidget::NullWidget, FGeometry())
200 Пустое тело функции.
```

<a id="sym-1109401"></a>

## SDesignerView::GetWidgetInDesignScopeFromSlateWidget

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 206 · function

```
UWidget * SDesignerView::GetWidgetInDesignScopeFromSlateWidget(TSharedRef<SWidget> & InWidget)
```

AST · строки 206–223

```
208 Объявляет — TSharedPtr<FReflectionMetaData> ReflectionMetadata = InWidget->GetMetaData<FReflectionMetaData>();
209 Если ( ReflectionMetadata.IsValid() )
211   Если ( UObject* SourceWidget = ReflectionMetadata->SourceObject.Get() )
215     Если ( SourceWidget->GetTypedOuter<UUserWidget>() == PreviewWidget )
217       Возвращает Cast<UWidget>(SourceWidget)
222 Возвращает nullptr
```

<a id="sym-1109402"></a>

## SDesignerView::Construct

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 232 · function

```
void SDesignerView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 232–401

```
234 Записывает в ScopedTransaction значение nullptr
236 Записывает в PreviewWidget значение nullptr
237 Записывает в BlueprintEditor значение InBlueprintEditor
239 Записывает в TransformMode значение ETransformMode::Layout
241 Записывает в bShowResolutionOutlines значение false
243 Записывает в HeightReadFromSettings значение 0
244 Записывает в WidthReadFromSettings значение 0
245 Вызывает SetStartupResolution()
247 Записывает в CachedPreviewDesiredSize значение FVector2D(0, 0)
249 Записывает в ResolutionTextFade значение FCurveSequence(0.0f, 1.0f)
250 Вызывает ResolutionTextFade.Play(this->AsShared())
252 Записывает в HoveredWidgetOutlineFade значение FCurveSequence(0.0f, 0.15f)
254 Записывает в SelectedWidgetContextMenuLocation значение FVector2D(0, 0)
256 Записывает в bMovingExistingWidget значение false
258 Вызывает RegisterExtensions()
260 Вызывает GEditor->OnBlueprintReinstanced().AddRaw(this, &SDesignerView::OnPreviewNeedsRecreation)
262 Вызывает BindCommands()
264 Вызывает SDesignSurface::Construct(SDesignSurface::FArguments() .AllowContinousZoomInterpolation(false) .Content() [ SNew(SGridPanel) .FillColumn(1, 1.0f) .FillRow(1, 1.0f) // Corner + SGridPanel::Slot(0, 0) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .BorderBackgroundColor(FLinearColor(FColor(48, 48, 48))) ] // Top Ruler + SGridPanel::Slot(1, 0) [ SAssignNew(TopRuler, SRuler) .Orientation(Orient_Horizontal) .Visibility(this, &SDesignerView::GetRulerVisibility) ] // Side Ruler + SGridPanel::Slot(0, 1) [ SAssignNew(SideRuler, SRuler) .Orientation(Orient_Vertical) .Visibility(this, &SDesignerView::GetRulerVisibility) ] // Designer content area + SGridPanel::Slot(1, 1) [ SAssignNew(PreviewHitTestRoot, SOverlay) .Visibility(EVisibility::Visible) .Clipping(EWidgetClipping::ClipToBoundsAlways) // The bottom layer of the overlay where the actual preview widget appears. + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SZoomPan) .Visibility(EVisibility::HitTestInvisible) .ZoomAmount(this, &SDesignerView::GetZoomAmount) .ViewOffset(this, &SDesignerView::GetViewOffset) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(this, &SDesignerView::GetPreviewBackground) [ SAssignNew(PreviewAreaConstraint, SBox) .WidthOverride(this, &SDesignerView::GetPreviewAreaWidth) .HeightOverride(this, &SDesignerView::GetPreviewAreaHeight) [ SAssignNew(PreviewSurface, SDPIScaler) .DPIScale(this, &SDesignerView::GetPreviewDPIScale) [ SAssignNew(PreviewSizeConstraint, SBox) .WidthOverride(this, &SDesignerView::GetPreviewSizeWidth) .HeightOverride(this, &SDesignerView::GetPreviewSizeHeight) ] ] ] ] ] ] // A layer in the overlay where we draw effects, like the highlight effects. + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(EffectsLayer, SPaintSurface) .OnPaintHandler(this, &SDesignerView::HandleEffectsPainting) .AddMetaData<FInvisibleToWidgetReflectorMetaData>(FInvisibleToWidgetReflectorMetaData()) ] // + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(DesignerWidgetCanvas, SCanvas) .Visibility(EVisibility::SelfHitTestInvisible) + SCanvas::Slot() .Size(FVector2D(20, 20)) .Position(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(this, &SDesignerView::GetAreaResizeHandlePosition))) [ SNew(SResizeDesignerHandle, SharedThis(this)) .Visibility(this, &SDesignerView::GetAreaResizeHandleVisibility) ] ] // A layer in the overlay where we put all the user intractable widgets, like the reorder widgets. + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ExtensionWidgetCanvas, SCanvas) .Visibility(this, &SDesignerView::GetExtensionCanvasVisibility) ] // Designer overlay UI, toolbar, status messages, zoom level...etc + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateOverlayUI() ] ] ] )
384 Вызывает InBlueprintEditor->OnSelectedWidgetsChanged.AddSP(this, &SDesignerView::OnEditorSelectionChanged)
385 Вызывает InBlueprintEditor->OnHoveredWidgetSet.AddSP(this, &SDesignerView::OnHoveredWidgetSet)
386 Вызывает InBlueprintEditor->OnHoveredWidgetCleared.AddSP(this, &SDesignerView::OnHoveredWidgetCleared)
387 Вызывает InBlueprintEditor->OnWidgetPreviewUpdated.AddSP(this, &SDesignerView::OnPreviewNeedsRecreation)
388 Вызывает InBlueprintEditor->OnSelectedAnimationChanged.AddSP(this, &SDesignerView::OnSelectedAnimationChanged)
390 Если (const TSharedPtr<ISequencer>& Sequencer = InBlueprintEditor->GetSequencer())
392   Вызывает Sequencer->OnViewportSelectionLimitedChanged().AddSP(this, &SDesignerView::OnSelectionLimitedChanged)
395 Записывает в DesignerHittestGrid значение MakeShared<FHittestGrid>()
397 Вызывает ZoomToFit(/*bInstantZoom*/ true)
399 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.AddSP(this, &SDesignerView::SwapSafeZoneTypes)
```

<a id="sym-1109403"></a>

## SDesignerView::GetExtensionCanvasVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 403 · function

```
EVisibility SDesignerView::GetExtensionCanvasVisibility() const
```

AST · строки 403–418

```
409 Перебор — for (const FWidgetReference& Widget : GetSelectedWidgets())
411   Объявляет — UWidget* Preview = Widget.GetPreview();
412   Если (!Preview || !Preview->IsVisibleInDesigner())
414     Возвращает EVisibility::Hidden
417 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-1109404"></a>

## SDesignerView::EnsureTick

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 420 · function

```
EActiveTimerReturnType SDesignerView::EnsureTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 420–423

```
422 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1109405"></a>

## SDesignerView::CreateOverlayUI

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 425 · function

```
TSharedRef<SWidget> SDesignerView::CreateOverlayUI()
```

AST · строки 425–772

```
427 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar");
429 Возвращает SNew(SOverlay) // Outline and text for important state. + SOverlay::Slot() .Padding(0.0f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) .Visibility(this, &SDesignerView::GetDesignerOutlineVisibility) // Top-right corner text indicating PIE is active + SOverlay::Slot() .Padding(0.0f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(this, &SDesignerView::GetDesignerOutlineColor) .Image(FAppStyle::GetBrush(TEXT("UMGEditor.DesignerMessageBorder"))) ] // Top-right corner text indicating PIE is active + SOverlay::Slot() .Padding(20.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.SimulatingText") .ColorAndOpacity(this, &SDesignerView::GetDesignerOutlineColor) .Text(this, &SDesignerView::GetDesignerOutlineText) ] ] // Top bar with buttons for changing the designer + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.0f, 2.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Graph.ZoomText")) .Text(this, &SDesignerView::GetZoomText) .ColorAndOpacity(this, &SDesignerView::GetZoomTextColorAndOpacity) .Visibility(EVisibility::SelfHitTestInvisible) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(40.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Font(FCoreStyle::GetDefaultFontStyle(TEXT("BoldCondensed"), 14)) .Text(this, &SDesignerView::GetCursorPositionText) .ColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 0.25f)) .Visibility(this, &SDesignerView::GetCursorPositionTextVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(40.0f, 2.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Font(FCoreStyle::GetDefaultFontStyle(TEXT("BoldCondensed"), 14)) .Text(this, &SDesignerView::GetSelectedWidgetDimensionsText) .ColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 0.25f)) .Visibility(this, &SDesignerView::GetSelectedWidgetDimensionsVisibility) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) [ SNew(SSpacer) .Size(FVector2D(1.0f, 1.0f)) ] + SHorizontalBox::Slot() .Padding(0.0f, 1.0f) .AutoWidth() .VAlign(VAlign_Top) [ SNew(SDesignerToolBar) .CommandList(CommandList) ] + SHorizontalBox::Slot() .Padding(0.0f, 1.0f) .AutoWidth() .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ToolTipText(LOCTEXT("ZoomToFit_ToolTip", "Zoom To Fit")) .OnClicked(this, &SDesignerView::HandleZoomToFitClicked) .ContentPadding(ToolBarStyle.ButtonPadding) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("UMGEditor.ZoomToFit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ToolTipText(LOCTEXT("SwapAspectRatio_ToolTip", "Switch between Landscape and Portrait")) .OnClicked(this, &SDesignerView::HandleSwapAspectRatioClicked) .ContentPadding(ToolBarStyle.ButtonPadding) .IsEnabled(this, &SDesignerView::GetAspectRatioSwitchEnabled) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SDesignerView::GetAspectRatioSwitchImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ToolTipText(LOCTEXT("Mirror_ToolTip", "Flip the current safe zones")) .OnClicked(this, &SDesignerView::HandleFlipSafeZonesClicked) .ContentPadding(ToolBarStyle.ButtonPadding) .IsEnabled(this, &SDesignerView::GetFlipDeviceEnabled) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("UMGEditor.Mirror")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Preview Screen Size + SHorizontalBox::Slot() .Padding(2.0f,0.0f) .AutoWidth() .VAlign(VAlign_Top) [ SNew(SComboButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .OnGetMenuContent(this, &SDesignerView::GetResolutionsMenu) .ContentPadding(ToolBarStyle.ButtonPadding) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("ScreenSize", "Screen Size")) .ToolTipText(LOCTEXT("ScreenSize_ToolTip", "Change the size of the designer canvas to the screen resolution.")) .TextStyle(&ToolBarStyle.LabelStyle) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Screen Fill Size Rule + SHorizontalBox::Slot() .Padding(2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Top) [ SNew(SComboButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .OnGetMenuContent(this, &SDesignerView::GetScreenSizingFillMenu) .ContentPadding(ToolBarStyle.ButtonPadding) .ButtonContent() [ SNew(STextBlock) .Text(this, &SDesignerView::GetScreenSizingFillText) .ToolTipText(LOCTEXT("ScreenFill_ToolTip", "Adjust how the widget content fills the selected Screen Size.")) .TextStyle(&ToolBarStyle.LabelStyle) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SDesignerView::GetCustomResolutionEntryVisibility) .Text(LOCTEXT("Width", "Width")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .Delta(1) .MinSliderValue(1) .MinValue(0) .MaxSliderValue(TOptional<int32>(10000)) .Value(this, &SDesignerView::GetCustomResolutionWidth) .OnValueChanged(this, &SDesignerView::OnCustomResolutionWidthChanged) .Visibility(this, &SDesignerView::GetCustomResolutionEntryVisibility) .MinDesiredValueWidth(50.0f) .ToolTipText(LOCTEXT("CustomSize_WidthTooltip", "1+\tSets the width of the widget in the designer.\n0\tThe width will match the desired width of the widget.")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SDesignerView::GetCustomResolutionEntryVisibility) .Text(LOCTEXT("Height", "Height")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .Delta(1) .MinSliderValue(1) .MaxSliderValue(TOptional<int32>(10000)) .MinValue(0) .Value(this, &SDesignerView::GetCustomResolutionHeight) .OnValueChanged(this, &SDesignerView::OnCustomResolutionHeightChanged) .Visibility(this, &SDesignerView::GetCustomResolutionEntryVisibility) .MinDesiredValueWidth(50) .ToolTipText(LOCTEXT("CustomSize_HeightTooltip", "1+\tSets the height of the widget in the designer.\n0\tThe height will match the desired height of the widget.")) ] ] // Info Bar, displays heads up information about some actions. + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SDisappearingBar) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.10f, 0.10f, 0.10f, 0.75f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 5.0f)) .Visibility(this, &SDesignerView::GetInfoBarVisibility) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDesignerView::GetInfoBarText) ] ] ] // Bottom bar to show current resolution & AR + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Visibility(this, &SDesignerView::GetResolutionTextVisibility) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDesignerView::GetCurrentScaleFactorText) .ColorAndOpacity(this, &SDesignerView::GetResolutionTextColorAndOpacity) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Visibility(this, &SDesignerView::GetResolutionTextVisibility) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDesignerView::GetCurrentSafeZoneText) .ColorAndOpacity(this, &SDesignerView::GetResolutionTextColorAndOpacity) ] +SVerticalBox::Slot() [ SNew(STextBlock) .Visibility(this, &SDesignerView::GetResolutionTextVisibility) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDesignerView::GetCurrentResolutionText) .ColorAndOpacity(this, &SDesignerView::GetResolutionTextColorAndOpacity) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .Padding(0.0f, 0.0f, 6.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDesignerView::GetCurrentDPIScaleText) .ColorAndOpacity(this, &SDesignerView::GetCurrentDPIScaleColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Bottom) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(3, 1)) .OnClicked(this, &SDesignerView::HandleDPISettingsClicked) .ToolTipText(LOCTEXT("DPISettingsTooltip", "Configure the UI Scale Curve to control how the UI is scaled on different resolutions.")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("UMGEditor.DPISettings")) ] ] ] ]
```

<a id="sym-1109406"></a>

## SDesignerView::~SDesignerView

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 774 · function

```
SDesignerView::~SDesignerView()
```

AST · строки 774–808

```
776 Перебор — for (const TSharedRef<FDesignerExtension>& Ext : DesignerExtensions)
778   Вызывает Ext->Uninitialize()
780 Вызывает DesignerExtensions.Reset()
782 Объявляет — UWidgetBlueprint* Blueprint = GetBlueprint();
783 Если ( Blueprint )
785   Вызывает Blueprint->OnChanged().RemoveAll(this)
786   Вызывает Blueprint->OnCompiled().RemoveAll(this)
789 Если ( BlueprintEditor.IsValid() )
791   Объявляет — auto PinnedEditor = BlueprintEditor.Pin();
792   Вызывает PinnedEditor->OnSelectedWidgetsChanged.RemoveAll(this)
793   Вызывает PinnedEditor->OnHoveredWidgetSet.RemoveAll(this)
794   Вызывает PinnedEditor->OnHoveredWidgetCleared.RemoveAll(this)
795   Вызывает PinnedEditor->OnWidgetPreviewUpdated.RemoveAll(this)
796   Вызывает PinnedEditor->OnSelectedAnimationChanged.RemoveAll(this)
798   Если (const TSharedPtr<ISequencer> Sequencer = PinnedEditor->GetSequencer())
800     Вызывает Sequencer->OnViewportSelectionLimitedChanged().RemoveAll(this)
804 Если ( GEditor )
806   Вызывает GEditor->OnBlueprintReinstanced().RemoveAll(this)
```

<a id="sym-1109407"></a>

## SDesignerView::BindCommands

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 810 · function

```
void SDesignerView::BindCommands()
```

AST · строки 810–850

```
812 Записывает в CommandList значение MakeShareable(new FUICommandList)
814 Объявляет — const FDesignerCommands& Commands = FDesignerCommands::Get();
816 Вызывает CommandList->MapAction( Commands.LayoutTransform, FExecuteAction::CreateSP(this, &SDesignerView::SetTransformMode, ETransformMode::Layout), FCanExecuteAction::CreateSP(this, &SDesignerView::CanSetTransformMode, ETransformMode::Layout), FIsActionChecked::CreateSP(this, &SDesignerView::IsTransformModeActive, ETransformMode::Layout) )
823 Вызывает CommandList->MapAction( Commands.RenderTransform, FExecuteAction::CreateSP(this, &SDesignerView::SetTransformMode, ETransformMode::Render), FCanExecuteAction::CreateSP(this, &SDesignerView::CanSetTransformMode, ETransformMode::Render), FIsActionChecked::CreateSP(this, &SDesignerView::IsTransformModeActive, ETransformMode::Render) )
830 Вызывает CommandList->MapAction( Commands.ToggleOutlines, FExecuteAction::CreateSP(this, &SDesignerView::ToggleShowingOutlines), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDesignerView::IsShowingOutlines) )
837 Вызывает CommandList->MapAction( Commands.ToggleRespectLocks, FExecuteAction::CreateSP(this, &SDesignerView::ToggleRespectingLocks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDesignerView::IsRespectingLocks) )
844 Вызывает CommandList->MapAction( FSequencerCommands::Get().ToggleLimitViewportSelection, FExecuteAction::CreateSP(this, &SDesignerView::ToggleViewportSelectionLimited), FCanExecuteAction::CreateSP(this, &SDesignerView::CanToggleViewportSelectionLimited), FIsActionChecked::CreateSP(this, &SDesignerView::IsViewportSelectionLimited) )
```

<a id="sym-1109408"></a>

## SDesignerView::AddReferencedObjects

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 852 · function

```
void SDesignerView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 852–870

```
854 Если ( PreviewWidget )
856   Вызывает Collector.AddReferencedObject(PreviewWidget)
859 Перебор — for (auto& DropPreview : DropPreviews)
861   Если (DropPreview.Widget)
863     Вызывает Collector.AddReferencedObject(DropPreview.Widget)
865   Если (DropPreview.Parent)
867     Вызывает Collector.AddReferencedObject(DropPreview.Parent)
```

<a id="sym-1109409"></a>

## SDesignerView::SetTransformMode

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 872 · function

```
void SDesignerView::SetTransformMode(ETransformMode::Type InTransformMode)
```

AST · строки 872–878

```
874 Если ( !InTransaction() )
876   Записывает в TransformMode значение InTransformMode
```

<a id="sym-1109410"></a>

## SDesignerView::CanSetTransformMode

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 880 · function

```
bool SDesignerView::CanSetTransformMode(ETransformMode::Type InTransformMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 880–883

```
882 Возвращает true
```

<a id="sym-1109411"></a>

## SDesignerView::IsTransformModeActive

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 885 · function

```
bool SDesignerView::IsTransformModeActive(ETransformMode::Type InTransformMode) const
```

Результат определяет оператор == для левого операнда TransformMode и правого операнда InTransformMode.

AST · строки 885–888

```
887 Возвращает TransformMode == InTransformMode
```

<a id="sym-1109412"></a>

## SDesignerView::ToggleShowingOutlines

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 890 · function

```
void SDesignerView::ToggleShowingOutlines()
```

AST · строки 890–896

```
892 Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
894 Вызывает Editor->SetShowDashedOutlines(!Editor->GetShowDashedOutlines())
895 Вызывает Editor->InvalidatePreview()
```

<a id="sym-1109413"></a>

## SDesignerView::IsShowingOutlines

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 898 · function

```
bool SDesignerView::IsShowingOutlines() const
```

AST · строки 898–901

```
900 Возвращает BlueprintEditor.Pin()->GetShowDashedOutlines()
```

<a id="sym-1109414"></a>

## SDesignerView::ToggleRespectingLocks

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 903 · function

```
void SDesignerView::ToggleRespectingLocks()
```

AST · строки 903–908

```
905 Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
907 Вызывает Editor->SetIsRespectingLocks(!Editor->GetIsRespectingLocks())
```

<a id="sym-1109415"></a>

## SDesignerView::IsRespectingLocks

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 910 · function

```
bool SDesignerView::IsRespectingLocks() const
```

AST · строки 910–913

```
912 Возвращает BlueprintEditor.Pin()->GetIsRespectingLocks()
```

<a id="sym-1109416"></a>

## SDesignerView::SetStartupResolution

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 915 · function

```
void SDesignerView::SetStartupResolution()
```

AST · строки 915–991

```
918 Если (!GConfig->GetBool(*ConfigSectionName, TEXT("bCommonResolutionSelected"), bCommonResolutionSelected, GEditorPerProjectIni))
920   Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCommonResolutionSelected"), false, GEditorPerProjectIni)
921   Записывает в bCommonResolutionSelected значение false
924 Объявляет — const UWidgetDesignerSettings* DesignerSettings = GetDefault<const UWidgetDesignerSettings>();
925 Объявляет — const FUintVector2 DefaultPreviewResolution = DesignerSettings->DefaultPreviewResolution;
927 Если (!GConfig->GetInt(*ConfigSectionName, TEXT("PreviewWidth"), PreviewWidth, GEditorPerProjectIni) || !bCommonResolutionSelected)
929   Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewWidth"), DefaultPreviewResolution.X, GEditorPerProjectIni)
930   Записывает в PreviewWidth значение DefaultPreviewResolution.X
933 Записывает в WidthReadFromSettings значение PreviewWidth
935 Записывает в PreviewOverrideName значение DefaultPreviewOverrideName
936 Если (!GConfig->GetInt(*ConfigSectionName, TEXT("PreviewHeight"), PreviewHeight, GEditorPerProjectIni) || !bCommonResolutionSelected)
938   Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewHeight"), DefaultPreviewResolution.Y, GEditorPerProjectIni)
939   Записывает в PreviewHeight значение DefaultPreviewResolution.Y
942 Записывает в HeightReadFromSettings значение PreviewHeight
944 Если (!GConfig->GetString(*ConfigSectionName, TEXT("PreviewAspectRatio"), PreviewAspectRatio, GEditorPerProjectIni) || !bCommonResolutionSelected)
946   Объявляет — const int32 GCD = FMath::GreatestCommonDivisor(PreviewWidth, PreviewHeight);
947   Записывает в PreviewAspectRatio значение FString::Printf(TEXT("%d:%d"), PreviewWidth / GCD, PreviewHeight / GCD)
948   Вызывает GConfig->SetString(*ConfigSectionName, TEXT("PreviewAspectRatio"), *PreviewAspectRatio, GEditorPerProjectIni)
951 Если (!GConfig->GetBool(*ConfigSectionName, TEXT("bIsInPortraitMode"), bPreviewIsPortrait, GEditorPerProjectIni))
953   Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bIsInPortraitMode"), false, GEditorPerProjectIni)
954   Записывает в bPreviewIsPortrait значение false
957 Если (!GConfig->GetString(*ConfigSectionName, TEXT("ProfileName"), PreviewOverrideName, GEditorPerProjectIni))
959   Вызывает GConfig->SetString(*ConfigSectionName, TEXT("ProfileName"), *DefaultPreviewOverrideName, GEditorPerProjectIni)
960   Записывает в PreviewOverrideName значение DefaultPreviewOverrideName
963 Если (!GConfig->GetFloat(*ConfigSectionName, TEXT("ScaleFactor"), ScaleFactor, GEditorPerProjectIni))
965   Вызывает GConfig->SetFloat(*ConfigSectionName, TEXT("ScaleFactor"), 1.0f, GEditorPerProjectIni)
966   Записывает в ScaleFactor значение 1.0f
968 Если (!GConfig->GetBool(*ConfigSectionName, TEXT("bCanPreviewSwapAspectRatio"), bCanPreviewSwapAspectRatio, GEditorPerProjectIni))
970   Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCanPreviewSwapAspectRatio"), false, GEditorPerProjectIni)
971   Записывает в bCanPreviewSwapAspectRatio значение false
974 Если (!PreviewOverrideName.IsEmpty())
976   Объявляет — ULevelEditorPlaySettings* PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>();
977   Записывает в DesignerSafeZoneOverride значение PlaySettings->CalculateCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
979 Иначе
981   Вызывает FSlateApplication::Get().ResetCustomSafeZone()
982   Вызывает FSlateApplication::Get().GetSafeZoneSize(DesignerSafeZoneOverride, FVector2D(PreviewWidth, PreviewHeight))
984 Объявляет — FMargin SafeZoneRatio = DesignerSafeZoneOverride;
985 Обновляет SafeZoneRatio.Left операцией /= с (PreviewWidth / 2.0f)
986 Обновляет SafeZoneRatio.Right операцией /= с (PreviewWidth / 2.0f)
987 Обновляет SafeZoneRatio.Bottom операцией /= с (PreviewHeight / 2.0f)
988 Обновляет SafeZoneRatio.Top операцией /= с (PreviewHeight / 2.0f)
989 Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.Broadcast(SafeZoneRatio, true)
```

<a id="sym-1109417"></a>

## SDesignerView::GetPreviewScale

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 993 · function

```
float SDesignerView::GetPreviewScale() const
```

AST · строки 993–996

```
995 Возвращает GetZoomAmount() * GetPreviewDPIScale()
```

<a id="sym-1109418"></a>

## SDesignerView::GetSelectedWidgets

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 998 · function

```
const TSet<FWidgetReference> & SDesignerView::GetSelectedWidgets() const
```

Границы Ctags · строки 998–1001

```
1000 Возвращает BlueprintEditor.Pin()->GetSelectedWidgets()
```

<a id="sym-1109419"></a>

## SDesignerView::GetSelectedWidget

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1003 · function

```
FWidgetReference SDesignerView::GetSelectedWidget() const
```

AST · строки 1003–1015

```
1005 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = BlueprintEditor.Pin()->GetSelectedWidgets();
1008 Если ( SelectedWidgets.Num() == 1 )
1010   Объявляет — TSet<FWidgetReference>::TConstIterator SetIt(SelectedWidgets);
1011   Возвращает *SetIt
1014 Возвращает FWidgetReference()
```

<a id="sym-1109420"></a>

## SDesignerView::GetTransformMode

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1017 · function

```
ETransformMode::Type SDesignerView::GetTransformMode() const
```

AST · строки 1017–1020

```
1019 Возвращает TransformMode
```

<a id="sym-1109421"></a>

## SDesignerView::GetPreviewAreaWidth

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1022 · function

```
FOptionalSize SDesignerView::GetPreviewAreaWidth() const
```

AST · строки 1022–1028

```
1024 Объявляет — TTuple<FVector2D, FVector2D> AreaAndSize = FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize(GetDefaultWidget(), CachedPreviewDesiredSize, FVector2D(PreviewWidth, PreviewHeight), GetDefaultWidget()->DesignSizeMode, TOptional<FVector2D>());
1025 Объявляет — FVector2D Area = AreaAndSize.Get<0>();
1027 Возвращает static_cast<float>(Area.X)
```

<a id="sym-1109422"></a>

## SDesignerView::GetPreviewAreaHeight

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1030 · function

```
FOptionalSize SDesignerView::GetPreviewAreaHeight() const
```

AST · строки 1030–1036

```
1032 Объявляет — TTuple<FVector2D, FVector2D> AreaAndSize = FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize(GetDefaultWidget(), CachedPreviewDesiredSize, FVector2D(PreviewWidth, PreviewHeight), GetDefaultWidget()->DesignSizeMode, TOptional<FVector2D>());
1033 Объявляет — FVector2D Area = AreaAndSize.Get<0>();
1033 Операция — ;
1035 Возвращает static_cast<float>(Area.Y)
```

<a id="sym-1109423"></a>

## SDesignerView::GetPreviewSizeWidth

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1038 · function

```
FOptionalSize SDesignerView::GetPreviewSizeWidth() const
```

AST · строки 1038–1044

```
1040 Объявляет — TTuple<FVector2D, FVector2D> AreaAndSize = FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize(GetDefaultWidget(), CachedPreviewDesiredSize, FVector2D(PreviewWidth, PreviewHeight), GetDefaultWidget()->DesignSizeMode, TOptional<FVector2D>());
1041 Объявляет — FVector2D Size = AreaAndSize.Get<1>();
1043 Возвращает static_cast<float>(Size.X)
```

<a id="sym-1109424"></a>

## SDesignerView::GetPreviewSizeHeight

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1046 · function

```
FOptionalSize SDesignerView::GetPreviewSizeHeight() const
```

AST · строки 1046–1052

```
1048 Объявляет — TTuple<FVector2D, FVector2D> AreaAndSize = FWidgetBlueprintEditorUtils::GetWidgetPreviewAreaAndSize(GetDefaultWidget(), CachedPreviewDesiredSize, FVector2D(PreviewWidth, PreviewHeight), GetDefaultWidget()->DesignSizeMode, TOptional<FVector2D>());
1049 Объявляет — FVector2D Size = AreaAndSize.Get<1>();
1051 Возвращает static_cast<float>(Size.Y)
```

<a id="sym-1109425"></a>

## SDesignerView::BeginResizingArea

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1054 · function

```
void SDesignerView::BeginResizingArea()
```

AST · строки 1054–1058

```
1056 Записывает в bDrawGridLines значение false
1057 Записывает в bShowResolutionOutlines значение true
```

<a id="sym-1109426"></a>

## SDesignerView::EndResizingArea

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1060 · function

```
void SDesignerView::EndResizingArea()
```

AST · строки 1060–1064

```
1062 Записывает в bDrawGridLines значение true
1063 Записывает в bShowResolutionOutlines значение false
```

<a id="sym-1109427"></a>

## SDesignerView::GetRelevantSettings

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1066 · function

```
const UWidgetEditingProjectSettings * SDesignerView::GetRelevantSettings() const
```

AST · строки 1066–1074

```
1068 Если (UWidgetBlueprint* WidgetBlueprint = GetBlueprint())
1070   Возвращает WidgetBlueprint->GetRelevantSettings()
1073 Возвращает GetDefault<UUMGEditorProjectSettings>()
```

<a id="sym-1109428"></a>

## SDesignerView::SetPreviewAreaSize

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1076 · function

```
void SDesignerView::SetPreviewAreaSize(int32 Width,int32 Height)
```

AST · строки 1076–1119

```
1078 Если (UUserWidget* DefaultWidget = GetDefaultWidget())
1080   Записывает в Width значение FMath::Max(Width, 1)
1081   Записывает в Height значение FMath::Max(Height, 1)
1083   Выбор ветви — switch (DefaultWidget->DesignSizeMode)
1085     Ветка EDesignPreviewSizeMode::Custom
1086     Ветка EDesignPreviewSizeMode::CustomOnScreen
1088       Записывает в DefaultWidget->DesignTimeSize значение FVector2D(Width, Height)
1089       Выходит из ближайшего цикла или switch — break;
1091     Ветка default
1093       Объявляет — int32 GCD = FMath::GreatestCommonDivisor(Width, Height);
1095       Записывает в PreviewWidth значение Width
1096       Записывает в PreviewHeight значение Height
1097       Записывает в PreviewAspectRatio значение FString::Printf(TEXT("%d:%d"), Width / GCD, Height / GCD)
1099       Объявляет — const bool bSaveChanges = false;
1100       Если (bSaveChanges)
1102         Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewWidth"), Width, GEditorPerProjectIni)
1103         Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewHeight"), Height, GEditorPerProjectIni)
1104         Вызывает GConfig->SetString(*ConfigSectionName, TEXT("PreviewAspectRatio"), *PreviewAspectRatio, GEditorPerProjectIni)
1105         Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bIsInPortraitMode"), bPreviewIsPortrait, GEditorPerProjectIni)
1106         Вызывает GConfig->SetString(*ConfigSectionName, TEXT("ProfileName"), *PreviewOverrideName, GEditorPerProjectIni)
1107         Вызывает GConfig->SetFloat(*ConfigSectionName, TEXT("ScaleFactor"), ScaleFactor, GEditorPerProjectIni)
1108         Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCanPreviewSwapAspectRatio"), bCanPreviewSwapAspectRatio, GEditorPerProjectIni)
1109         Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCommonResolutionSelected"), false, GEditorPerProjectIni)
1111       Выходит из ближайшего цикла или switch — break;
1116 Вызывает BroadcastDesignerChanged()
1118 Вызывает ResolutionTextFade.Play(this->AsShared())
```

<a id="sym-1109429"></a>

## SDesignerView::GetAreaResizeHandlePosition

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1121 · function

```
FVector2D SDesignerView::GetAreaResizeHandlePosition() const
```

AST · строки 1121–1129

```
1123 Объявляет — FGeometry PreviewAreaGeometry = PreviewAreaConstraint->GetTickSpaceGeometry();
1124 Объявляет — FGeometry DesignerOverlayGeometry = DesignerWidgetCanvas->GetTickSpaceGeometry();
1126 Объявляет — FVector2D AbsoluteResizeHandlePosition = PreviewAreaGeometry.LocalToAbsolute(PreviewAreaGeometry.GetLocalSize() + FVector2D(2, 2));
1128 Возвращает DesignerOverlayGeometry.AbsoluteToLocal(AbsoluteResizeHandlePosition)
```

<a id="sym-1109430"></a>

## SDesignerView::GetAreaResizeHandleVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1131 · function

```
EVisibility SDesignerView::GetAreaResizeHandleVisibility() const
```

AST · строки 1131–1145

```
1133 Если (UUserWidget* DefaultWidget = GetDefaultWidget())
1135   Выбор ветви — switch (DefaultWidget->DesignSizeMode)
1137     Ветка EDesignPreviewSizeMode::Desired
1138       Возвращает EVisibility::Collapsed
1139     Ветка default
1140       Возвращает EVisibility::Visible
1144 Возвращает EVisibility::Collapsed
```

<a id="sym-1109431"></a>

## SDesignerView::GetPreviewBackground

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1147 · function

```
const FSlateBrush * SDesignerView::GetPreviewBackground() const
```

AST · строки 1147–1159

```
1149 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
1151   Если ( DefaultWidget->PreviewBackground )
1153     Вызывает BackgroundImage.SetResourceObject(DefaultWidget->PreviewBackground)
1154     Возвращает &BackgroundImage
1158 Возвращает nullptr
```

<a id="sym-1109432"></a>

## SDesignerView::GetPreviewDPIScale

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1161 · function

```
float SDesignerView::GetPreviewDPIScale() const
```

AST · строки 1161–1164

```
1163 Возвращает FWidgetBlueprintEditorUtils::GetWidgetPreviewDPIScale(GetDefaultWidget(), FVector2D(PreviewWidth,PreviewHeight))
```

<a id="sym-1109433"></a>

## SDesignerView::ComputeAreaBounds

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1166 · function

```
FSlateRect SDesignerView::ComputeAreaBounds() const
```

AST · строки 1166–1169

```
1168 Возвращает FSlateRect(0, 0, GetPreviewAreaWidth().Get(), GetPreviewAreaHeight().Get())
```

<a id="sym-1109434"></a>

## SDesignerView::GetSnapGridSize

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1171 · function

```
int32 SDesignerView::GetSnapGridSize() const
```

AST · строки 1171–1175

```
1173 Объявляет — const UWidgetDesignerSettings* DesignerSettings = GetDefault<UWidgetDesignerSettings>();
1174 Возвращает DesignerSettings->GridSnapSize
```

<a id="sym-1109435"></a>

## SDesignerView::GetGraphRulePeriod

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1177 · function

```
int32 SDesignerView::GetGraphRulePeriod() const
```

AST · строки 1177–1180

```
1179 Возвращает 10
```

<a id="sym-1109436"></a>

## SDesignerView::GetGridScaleAmount

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1182 · function

```
float SDesignerView::GetGridScaleAmount() const
```

Возвращает результат GetPreviewDPIScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает GetPreviewDPIScale()
```

<a id="sym-1109437"></a>

## SDesignerView::GetInfoBarVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1187 · function

```
EVisibility SDesignerView::GetInfoBarVisibility() const
```

AST · строки 1187–1195

```
1189 Если ( DesignerMessageStack.Num() > 0 )
1191   Возвращает EVisibility::Visible
1194 Возвращает EVisibility::Hidden
```

<a id="sym-1109438"></a>

## SDesignerView::GetInfoBarText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1197 · function

```
FText SDesignerView::GetInfoBarText() const
```

AST · строки 1197–1205

```
1199 Если ( DesignerMessageStack.Num() > 0 )
1201   Возвращает DesignerMessageStack.Top()
1204 Возвращает FText::GetEmpty()
```

<a id="sym-1109439"></a>

## SDesignerView::PushDesignerMessage

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1207 · function

```
void SDesignerView::PushDesignerMessage(const FText & Message)
```

Передаёт управление DesignerMessageStack.Push с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 1207–1210

```
1209 Вызывает DesignerMessageStack.Push(Message)
```

<a id="sym-1109440"></a>

## SDesignerView::PopDesignerMessage

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1212 · function

```
void SDesignerView::PopDesignerMessage()
```

AST · строки 1212–1218

```
1214 Если ( DesignerMessageStack.Num() > 0)
1216   Вызывает DesignerMessageStack.Pop()
```

<a id="sym-1109441"></a>

## SDesignerView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1220 · function

```
void SDesignerView::OnEditorSelectionChanged()
```

AST · строки 1220–1270

```
1222 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
1223 Объявляет — TSet<FWidgetReference> PendingSelectedWidgets = BPEd->GetSelectedWidgets();
1226 Перебор — for ( FWidgetReference& WidgetRef : SelectedWidgetsCache )
1228   Если ( WidgetRef.IsValid() && !PendingSelectedWidgets.Contains(WidgetRef) )
1230     Вызывает WidgetRef.GetPreview()->DeselectByDesigner()
1233   Если (UWidget* WidgetTemplate = WidgetRef.GetTemplate())
1236     Объявляет — TArray<FWidgetReference> AncestorSlotHostWidgets;
1237     Вызывает FWidgetBlueprintEditorUtils::FindAllAncestorNamedSlotHostWidgetsForContent(AncestorSlotHostWidgets, WidgetTemplate, BPEd.ToSharedRef())
1239     Перебор — for (FWidgetReference SlotHostWidget : AncestorSlotHostWidgets)
1241       Вызывает SlotHostWidget.GetPreview()->DeselectByDesigner()
1247 Перебор — for ( FWidgetReference& WidgetRef : PendingSelectedWidgets )
1249   Если ( WidgetRef.IsValid() && !SelectedWidgetsCache.Contains(WidgetRef) )
1251     Вызывает WidgetRef.GetPreview()->SelectByDesigner()
1253     Если (UWidget* WidgetTemplate = WidgetRef.GetTemplate())
1256       Объявляет — TArray<FWidgetReference> AncestorSlotHostWidgets;
1257       Вызывает FWidgetBlueprintEditorUtils::FindAllAncestorNamedSlotHostWidgetsForContent(AncestorSlotHostWidgets, WidgetTemplate, BPEd.ToSharedRef())
1259       Перебор — for (FWidgetReference SlotHostWidget : AncestorSlotHostWidgets)
1261         Вызывает SlotHostWidget.GetPreview()->SelectByDesigner()
1267 Записывает в SelectedWidgetsCache значение PendingSelectedWidgets
1269 Вызывает CreateExtensionWidgetsForSelection()
```

<a id="sym-1109442"></a>

## SDesignerView::OnHoveredWidgetSet

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1272 · function

```
void SDesignerView::OnHoveredWidgetSet(const FWidgetReference & InHoveredWidget)
```

AST · строки 1272–1275

```
1274 Вызывает HoveredWidgetOutlineFade.Play(this->AsShared())
```

<a id="sym-1109443"></a>

## SDesignerView::OnHoveredWidgetCleared

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1277 · function

```
void SDesignerView::OnHoveredWidgetCleared()
```

Передаёт управление HoveredWidgetOutlineFade.JumpToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1277–1280

```
1279 Вызывает HoveredWidgetOutlineFade.JumpToEnd()
```

<a id="sym-1109444"></a>

## SDesignerView::GetDesignerGeometry

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1282 · function

```
FGeometry SDesignerView::GetDesignerGeometry() const
```

Возвращает результат PreviewHitTestRoot->GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1282–1285

```
1284 Возвращает PreviewHitTestRoot->GetTickSpaceGeometry()
```

<a id="sym-1109445"></a>

## SDesignerView::GetWidgetOriginAbsolute

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1287 · function

```
FVector2D SDesignerView::GetWidgetOriginAbsolute() const
```

AST · строки 1287–1299

```
1289 Если (PreviewWidget)
1291   Объявляет — FGeometry Geometry;
1292   Если (GetWidgetGeometry(PreviewWidget, Geometry))
1294     Возвращает FVector2D(Geometry.AbsolutePosition)
1298 Возвращает FVector2D::ZeroVector
```

<a id="sym-1109446"></a>

## SDesignerView::MarkDesignModifed

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1301 · function

```
void SDesignerView::MarkDesignModifed(bool bRequiresRecompile)
```

AST · строки 1301–1311

```
1303 Если ( bRequiresRecompile )
1305   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
1307 Иначе
1309   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprint())
```

<a id="sym-1109447"></a>

## SDesignerView::GetWidgetParentGeometry

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1313 · function

```
bool SDesignerView::GetWidgetParentGeometry(const FWidgetReference & Widget,FGeometry & Geometry) const
```

AST · строки 1313–1325

```
1315 Если ( UWidget* WidgetPreview = Widget.GetPreview() )
1317   Если ( UPanelWidget* Parent = WidgetPreview->GetParent() )
1319     Возвращает GetWidgetGeometry(Parent, Geometry)
1323 Записывает в Geometry значение GetDesignerGeometry()
1324 Возвращает true
```

<a id="sym-1109448"></a>

## SDesignerView::GetWidgetGeometry

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1327 · function

```
bool SDesignerView::GetWidgetGeometry(const FWidgetReference & Widget,FGeometry & Geometry) const
```

AST · строки 1327–1335

```
1329 Если ( const UWidget* WidgetPreview = Widget.GetPreview() )
1331   Возвращает GetWidgetGeometry(WidgetPreview, Geometry)
1334 Возвращает false
```

<a id="sym-1109449"></a>

## SDesignerView::GetWidgetGeometry

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1337 · function

```
bool SDesignerView::GetWidgetGeometry(const UWidget * InPreviewWidget,FGeometry & Geometry) const
```

AST · строки 1337–1350

```
1339 Если (TSharedPtr<SWidget> CachedPreviewWidget = InPreviewWidget->GetCachedWrappedWidget())
1341   Объявляет — const FArrangedWidget* ArrangedWidget = CachedWidgetGeometry.Find(CachedPreviewWidget.ToSharedRef());
1342   Если ( ArrangedWidget )
1344     Записывает в Geometry значение ArrangedWidget->Geometry
1345     Возвращает true
1349 Возвращает false
```

<a id="sym-1109450"></a>

## SDesignerView::MakeGeometryWindowLocal

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1352 · function

```
FGeometry SDesignerView::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

AST · строки 1352–1365

```
1354 Объявляет — FGeometry NewGeometry = WidgetGeometry;
1356 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
1357 Если ( WidgetWindow.IsValid() )
1359   Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
1361   Вызывает NewGeometry.AppendTransform(FSlateLayoutTransform(Inverse(CurrentWindowRef->GetPositionInScreen())))
1364 Возвращает NewGeometry
```

<a id="sym-1109451"></a>

## SDesignerView::ClearExtensionWidgets

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1367 · function

```
void SDesignerView::ClearExtensionWidgets()
```

Передаёт управление ExtensionWidgetCanvas->ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1367–1370

```
1369 Вызывает ExtensionWidgetCanvas->ClearChildren()
```

<a id="sym-1109452"></a>

## SDesignerView::CreateExtensionWidgetsForSelection

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1372 · function

```
void SDesignerView::CreateExtensionWidgetsForSelection()
```

AST · строки 1372–1418

```
1375 Вызывает ClearExtensionWidgets()
1378 Объявляет — TArray<FWidgetReference> Selected = GetSelectedWidgets().Array();
1380 Объявляет — TArray< TSharedRef<FDesignerSurfaceElement> > ExtensionElements;
1382 Если ( Selected.Num() > 0 )
1384   Объявляет — const float Offset = 10;
1387   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::TopLeft), EExtensionLayoutLocation::TopLeft, FVector2D(-Offset, -Offset))))
1388   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::TopCenter), EExtensionLayoutLocation::TopCenter, FVector2D(0, -Offset))))
1389   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::TopRight), EExtensionLayoutLocation::TopRight, FVector2D(Offset, -Offset))))
1391   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::CenterLeft), EExtensionLayoutLocation::CenterLeft, FVector2D(-Offset, 0))))
1392   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::CenterRight), EExtensionLayoutLocation::CenterRight, FVector2D(Offset, 0))))
1394   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::BottomLeft), EExtensionLayoutLocation::BottomLeft, FVector2D(-Offset, Offset))))
1395   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::BottomCenter), EExtensionLayoutLocation::BottomCenter, FVector2D(0, Offset))))
1396   Вызывает ExtensionElements.Add(MakeShareable(new FDesignerSurfaceElement(SNew(STransformHandle, this, ETransformDirection::BottomRight), EExtensionLayoutLocation::BottomRight, FVector2D(Offset, Offset))))
1399   Перебор — for ( TSharedRef<FDesignerExtension>& Ext : DesignerExtensions )
1401     Если ( Ext->CanExtendSelection(Selected) )
1403       Вызывает Ext->ExtendSelection(Selected, ExtensionElements)
1408   Перебор — for ( TSharedRef<FDesignerSurfaceElement>& ExtElement : ExtensionElements )
1410     Операция — ExtensionWidgetCanvas->AddSlot() .Position(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(this, &SDesignerView::GetExtensionPosition, ExtElement))) .Size(TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(this, &SDesignerView::GetExtensionSize, ExtElement))) [ ExtElement->GetWidget() ]
```

<a id="sym-1109453"></a>

## SDesignerView::GetExtensionPosition

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1420 · function

```
FVector2D SDesignerView::GetExtensionPosition(TSharedRef<FDesignerSurfaceElement> ExtensionElement) const
```

AST · строки 1420–1501

```
1422 Объявляет — FWidgetReference SelectedWidget = GetSelectedWidget();
1424 Если ( SelectedWidget.IsValid() )
1426   Объявляет — FGeometry SelectedWidgetGeometry;
1427   Объявляет — FGeometry SelectedWidgetParentGeometry;
1429   Если ( GetWidgetGeometry(SelectedWidget, SelectedWidgetGeometry) && GetWidgetParentGeometry(SelectedWidget, SelectedWidgetParentGeometry) )
1431     Объявляет — const FVector2D ParentPostion_DesignerSpace = FVector2D(SelectedWidgetParentGeometry.AbsolutePosition - GetDesignerGeometry().AbsolutePosition) / GetDesignerGeometry().Scale;
1432     Объявляет — const FVector2D ParentSize = SelectedWidgetParentGeometry.Size * GetPreviewScale();
1434     Объявляет — FVector2D FinalPosition(0, 0);
1436     Если (ExtensionElement->GetLocation() == EExtensionLayoutLocation::RelativeFromParent)
1438       Записывает в FinalPosition значение GetDesignerGeometry().AbsoluteToLocal(SelectedWidgetParentGeometry.LocalToAbsolute(FVector2D(0, 0)))
1439       Обновляет FinalPosition операцией += с ExtensionElement->GetOffset()
1441     Иначе
1443       Объявляет — FVector2D WidgetPosition = FVector2D::ZeroVector;
1446       Выбор ветви — switch (ExtensionElement->GetLocation())
1448         Ветка EExtensionLayoutLocation::TopLeft
1449           Записывает в WidgetPosition значение FVector2D(0, 0)
1450           Выходит из ближайшего цикла или switch — break;
1451         Ветка EExtensionLayoutLocation::TopCenter
1452           Записывает в WidgetPosition значение FVector2D(SelectedWidgetGeometry.GetLocalSize().X * 0.5f, 0)
1453           Выходит из ближайшего цикла или switch — break;
1454         Ветка EExtensionLayoutLocation::TopRight
1455           Записывает в WidgetPosition значение FVector2D(SelectedWidgetGeometry.GetLocalSize().X, 0)
1456           Выходит из ближайшего цикла или switch — break;
1458         Ветка EExtensionLayoutLocation::CenterLeft
1459           Записывает в WidgetPosition значение FVector2D(0, SelectedWidgetGeometry.GetLocalSize().Y * 0.5f)
1460           Выходит из ближайшего цикла или switch — break;
1461         Ветка EExtensionLayoutLocation::CenterCenter
1462           Записывает в WidgetPosition значение FVector2D(SelectedWidgetGeometry.GetLocalSize().X * 0.5f, SelectedWidgetGeometry.GetLocalSize().Y * 0.5f)
1463           Выходит из ближайшего цикла или switch — break;
1464         Ветка EExtensionLayoutLocation::CenterRight
1465           Записывает в WidgetPosition значение FVector2D(SelectedWidgetGeometry.GetLocalSize().X, SelectedWidgetGeometry.GetLocalSize().Y * 0.5f)
1466           Выходит из ближайшего цикла или switch — break;
1468         Ветка EExtensionLayoutLocation::BottomLeft
1469           Записывает в WidgetPosition значение FVector2D(0, SelectedWidgetGeometry.GetLocalSize().Y)
1470           Выходит из ближайшего цикла или switch — break;
1471         Ветка EExtensionLayoutLocation::BottomCenter
1472           Записывает в WidgetPosition значение FVector2D(SelectedWidgetGeometry.GetLocalSize().X * 0.5f, SelectedWidgetGeometry.GetLocalSize().Y)
1473           Выходит из ближайшего цикла или switch — break;
1474         Ветка EExtensionLayoutLocation::BottomRight
1475           Записывает в WidgetPosition значение SelectedWidgetGeometry.GetLocalSize()
1476           Выходит из ближайшего цикла или switch — break;
1479       Объявляет — FVector2D SelectedWidgetScale = FVector2D(SelectedWidgetGeometry.GetAccumulatedRenderTransform().GetMatrix().GetScale().GetVector());
1481       Объявляет — FVector2D ApplicationScaledOffset = ExtensionElement->GetOffset() * GetDesignerGeometry().Scale;
1483       Объявляет — FVector2D LocalOffsetFull = ApplicationScaledOffset / SelectedWidgetScale;
1484       Объявляет — FVector2D PositionFullOffset = GetDesignerGeometry().AbsoluteToLocal(SelectedWidgetGeometry.LocalToAbsolute(WidgetPosition + LocalOffsetFull));
1485       Объявляет — FVector2D LocalOffsetHalf = (ApplicationScaledOffset / 2.0f) / SelectedWidgetScale;
1486       Объявляет — FVector2D PositionHalfOffset = GetDesignerGeometry().AbsoluteToLocal(SelectedWidgetGeometry.LocalToAbsolute(WidgetPosition + LocalOffsetHalf));
1488       Объявляет — FVector2D PivotCorrection = PositionHalfOffset - (PositionFullOffset + FVector2D(5.0f, 5.0f));
1490       Записывает в FinalPosition значение PositionFullOffset + PivotCorrection
1494     Обновляет FinalPosition операцией += с ParentSize * ExtensionElement->GetAlignment()
1496     Возвращает FinalPosition
1500 Возвращает FVector2D(0, 0)
```

<a id="sym-1109454"></a>

## SDesignerView::GetExtensionSize

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1503 · function

```
FVector2D SDesignerView::GetExtensionSize(TSharedRef<FDesignerSurfaceElement> ExtensionElement) const
```

AST · строки 1503–1506

```
1505 Возвращает ExtensionElement->GetWidget()->GetDesiredSize()
```

<a id="sym-1109455"></a>

## SDesignerView::ClearDropPreviews

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1508 · function

```
void SDesignerView::ClearDropPreviews()
```

AST · строки 1508–1529

```
1510 Объявляет — UWidgetBlueprint* BP = GetBlueprint();
1511 Перебор — for (const auto& DropPreview : DropPreviews)
1513   Если (DropPreview.Parent)
1515     Вызывает DropPreview.Parent->RemoveChild(DropPreview.Widget)
1518   Вызывает BP->WidgetTree->RemoveWidget(DropPreview.Widget)
1522   Если (DropPreview.Widget->GetOutermost() != GetTransientPackage())
1524     Вызывает DropPreview.Widget->SetFlags(RF_NoFlags)
1525     Вызывает DropPreview.Widget->Rename(nullptr, GetTransientPackage())
1528 Вызывает DropPreviews.Empty()
```

<a id="sym-1109456"></a>

## SDesignerView::GetBlueprint

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1531 · function

```
UWidgetBlueprint * SDesignerView::GetBlueprint() const
```

AST · строки 1531–1540

```
1533 Если ( BlueprintEditor.IsValid() )
1535   Объявляет — UBlueprint* BP = BlueprintEditor.Pin()->GetBlueprintObj();
1536   Возвращает Cast<UWidgetBlueprint>(BP)
1539 Возвращает nullptr
```

<a id="sym-1109457"></a>

## SDesignerView::Register

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1542 · function

```
void SDesignerView::Register(TSharedRef<FDesignerExtension> Extension)
```

AST · строки 1542–1549

```
1544 Если (!DesignerExtensions.Contains(Extension))
1546   Вызывает Extension->Initialize(this, GetBlueprint())
1547   Вызывает DesignerExtensions.Add(Extension)
```

<a id="sym-1109458"></a>

## SDesignerView::Unregister

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1551 · function

```
void SDesignerView::Unregister(TSharedRef<FDesignerExtension> Extension)
```

AST · строки 1551–1558

```
1553 Если (DesignerExtensions.Contains(Extension))
1555   Вызывает DesignerExtensions.RemoveSingle(Extension)
1556   Вызывает Extension->Uninitialize()
```

<a id="sym-1109459"></a>

## DesignerView::RegisterDeprecatedExtensions

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1563 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void DesignerView::RegisterDeprecatedExtensions(SDesignerView * Self,TSharedPtr<FDesignerExtensibilityManager> DesignerExtensibilityManager)
```

AST · строки 1563–1569

```
1565 Перебор — for (const TSharedRef<FDesignerExtension>& Extension : DesignerExtensibilityManager->GetExternalDesignerExtensions())
1567   Вызывает Self->Register(Extension)
```

<a id="sym-1109460"></a>

## SDesignerView::RegisterExtensions

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1573 · function

```
void SDesignerView::RegisterExtensions()
```

AST · строки 1573–1591

```
1575 Вызывает Register(MakeShareable(new FVerticalSlotExtension()))
1576 Вызывает Register(MakeShareable(new FHorizontalSlotExtension()))
1577 Вызывает Register(MakeShareable(new FStackBoxSlotExtension()))
1578 Вызывает Register(MakeShareable(new FCanvasSlotExtension()))
1579 Вызывает Register(MakeShareable(new FUniformGridSlotExtension()))
1580 Вызывает Register(MakeShareable(new FGridSlotExtension()))
1583 Объявляет — IUMGEditorModule& UMGEditorInterface = FModuleManager::GetModuleChecked<IUMGEditorModule>("UMGEditor");
1584 Объявляет — TSharedPtr<FDesignerExtensibilityManager> DesignerExtensibilityManager = UMGEditorInterface.GetDesignerExtensibilityManager();
1586 Вызывает DesignerView::RegisterDeprecatedExtensions(this, DesignerExtensibilityManager)
1587 Перебор — for (const TSharedRef<IDesignerExtensionFactory>& ExtensionFactory : DesignerExtensibilityManager->GetExternalDesignerExtensionFactories())
1589   Вызывает Register(ExtensionFactory->CreateDesignerExtension())
```

<a id="sym-1109461"></a>

## SDesignerView::OnPreviewNeedsRecreation

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1593 · function

```
void SDesignerView::OnPreviewNeedsRecreation()
```

AST · строки 1593–1608

```
1598 Вызывает CachedWidgetGeometry.Reset()
1600 Записывает в PreviewWidget значение nullptr
1601 Вызывает PreviewSizeConstraint->SetContent(SNullWidget::NullWidget)
1604 Перебор — for (const TSharedRef<FDesignerExtension>& Ext : DesignerExtensions)
1606   Вызывает Ext->PreviewContentChanged(SNullWidget::NullWidget)
```

<a id="sym-1109462"></a>

## SDesignerView::FWidgetHitResult::FWidgetHitResult

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1610 · function

```
SDesignerView::FWidgetHitResult::FWidgetHitResult()
```

Границы Ctags · строки 1610–1615

```
1614 Пустое тело функции.
```

<a id="sym-1109463"></a>

## SDesignerView::FindWidgetUnderCursor

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1617 · function

```
bool SDesignerView::FindWidgetUnderCursor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSubclassOf<UWidget> FindType,FWidgetHitResult & HitResult)
```

AST · строки 1617–1684

```
1622 Объявляет — TArray<FWidgetAndPointer> BubblePath = DesignerHittestGrid->GetBubblePath(MouseEvent.GetScreenSpacePosition(), 0.0f, true, INDEX_NONE);
1624 Записывает в HitResult.Widget значение FWidgetReference()
1625 Записывает в HitResult.NamedSlot значение NAME_None
1627 Объявляет — UUserWidget* PreviewUserWidget = BlueprintEditor.Pin()->GetPreview();
1628 Если ( PreviewUserWidget )
1630   Объявляет — UWidget* WidgetUnderCursor = nullptr;
1633   Цикл — for ( int32 ChildIndex = BubblePath.Num() - 1; ChildIndex >= 0; ChildIndex-- )
1635     Объявляет — FArrangedWidget& Child = BubblePath[ChildIndex];
1636     Записывает в WidgetUnderCursor значение PreviewUserWidget->GetWidgetHandle(Child.Widget)
1638     Если (WidgetUnderCursor == nullptr)
1640       Переходит к следующей итерации — continue;
1644     Если (DropPreviews.ContainsByPredicate([WidgetUnderCursor](const FDropPreview& Preview){ return Preview.Widget == WidgetUnderCursor; }))
1646       Записывает в WidgetUnderCursor значение nullptr
1647       Переходит к следующей итерации — continue;
1651     Если ( WidgetUnderCursor->GetClass()->IsChildOf(FindType) == false )
1653       Записывает в WidgetUnderCursor значение nullptr
1654       Переходит к следующей итерации — continue;
1658     Если ( WidgetUnderCursor )
1660       Записывает в HitResult.Widget значение BlueprintEditor.Pin()->GetReferenceFromPreview(WidgetUnderCursor)
1661       Записывает в HitResult.WidgetArranged значение Child
1663       Если ( UUserWidget* UserWidgetUnderCursor = Cast<UUserWidget>(WidgetUnderCursor) )
1666         Цикл — for ( int32 SubChildIndex = BubblePath.Num() - 1; SubChildIndex > ChildIndex; SubChildIndex-- )
1668           Объявляет — FArrangedWidget& SubChild = BubblePath[SubChildIndex];
1669           Объявляет — UNamedSlot* NamedSlot = Cast<UNamedSlot>(UserWidgetUnderCursor->GetWidgetHandle(SubChild.Widget));
1670           Если ( NamedSlot )
1672             Записывает в HitResult.NamedSlot значение NamedSlot->GetFName()
1673             Выходит из ближайшего цикла или switch — break;
1678       Возвращает true
1683 Возвращает false
```

<a id="sym-1109464"></a>

## SDesignerView::FindWidgetUnderCursor::__anondfa67e540102

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1644 · function

```
SDesignerView::FindWidgetUnderCursor::__anondfa67e540102(const FDropPreview& Preview)
```

Лямбда AST · строки 1644–1644

```
1644 Захват лямбды — [WidgetUnderCursor]
1644 Возвращает Preview.Widget == WidgetUnderCursor
```

<a id="sym-1109465"></a>

## SDesignerView::ResolvePendingSelectedWidgets

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1686 · function

```
void SDesignerView::ResolvePendingSelectedWidgets()
```

AST · строки 1686–1697

```
1688 Если ( PendingSelectedWidget.IsValid() )
1690   Объявляет — TSet<FWidgetReference> SelectedTemplates;
1691   Вызывает SelectedTemplates.Add(PendingSelectedWidget)
1692   Объявляет — bool AppendOrToggle = FSlateApplication::Get().GetModifierKeys().IsControlDown() || FSlateApplication::Get().GetModifierKeys().IsShiftDown();
1693   Вызывает BlueprintEditor.Pin()->SelectWidgets(SelectedTemplates, AppendOrToggle)
1695   Записывает в PendingSelectedWidget значение FWidgetReference()
```

<a id="sym-1109466"></a>

## SDesignerView::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1699 · function

```
FReply SDesignerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1699–1771

```
1701 Вызывает SDesignSurface::OnMouseButtonDown(MyGeometry, MouseEvent)
1705 Объявляет — bool bFoundWidgetUnderCursor = false;
1708 Объявляет — FWidgetHitResult HitResult;
1709 Записывает в bFoundWidgetUnderCursor значение FindWidgetUnderCursor(MyGeometry, MouseEvent, UWidget::StaticClass(), HitResult)
1710 Если (bFoundWidgetUnderCursor)
1712   Записывает в SelectedWidgetContextMenuLocation значение HitResult.WidgetArranged.Geometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1713   Записывает в PendingSelectedWidget значение HitResult.Widget
1717 Если (bFoundWidgetUnderCursor)
1719   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
1721     Если (IsSelectableInSequencer(PendingSelectedWidget.GetPreview()))
1723       Объявляет — const TSet<FWidgetReference>& SelectedWidgets = GetSelectedWidgets();
1725       Объявляет — bool bResolvePendingSelectionImmediately = true;
1727       Если (SelectedWidgets.Num() > 0)
1729         Перебор — for (const auto& SelectedWidget : SelectedWidgets)
1731           Объявляет — auto PendingTemplate = PendingSelectedWidget.GetTemplate();
1732           Объявляет — auto SelectedTemplate = SelectedWidget.GetTemplate();
1734           Если ( PendingSelectedWidget == SelectedWidget || ( PendingTemplate && SelectedTemplate && PendingTemplate->IsChildOf( SelectedTemplate ) ) )
1736             Записывает в bResolvePendingSelectionImmediately значение false
1737             Выходит из ближайшего цикла или switch — break;
1746       Если ( bResolvePendingSelectionImmediately )
1748         Вызывает ResolvePendingSelectedWidgets()
1751       Записывает в DraggingStartPositionScreenSpace значение MouseEvent.GetScreenSpacePosition()
1753     Иначе
1755       Записывает в PendingSelectedWidget значение FWidgetReference()
1759 Иначе
1762   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1764     Объявляет — TSet<FWidgetReference> SelectedTemplates;
1765     Вызывает BlueprintEditor.Pin()->SelectWidgets(SelectedTemplates, false)
1770 Возвращает FReply::Handled().PreventThrottling().SetUserFocus(AsShared(), EFocusCause::Mouse).CaptureMouse(AsShared())
```

<a id="sym-1109467"></a>

## SDesignerView::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1773 · function

```
FReply SDesignerView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1773–1796

```
1775 Если ( HasMouseCapture() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
1777   Вызывает ResolvePendingSelectedWidgets()
1779   Записывает в bMovingExistingWidget значение false
1781   Вызывает EndTransaction(false)
1783 Иначе
1783   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
1785     Если ( !bIsPanning && !bIsZooming )
1787       Вызывает ResolvePendingSelectedWidgets()
1789       Вызывает ShowContextMenu(MyGeometry, MouseEvent)
1793 Вызывает SDesignSurface::OnMouseButtonUp(MyGeometry, MouseEvent)
1795 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1109468"></a>

## SDesignerView::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1798 · function

```
FReply SDesignerView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1798–1894

```
1800 Если ( MouseEvent.GetCursorDelta().IsZero() )
1802   Возвращает FReply::Unhandled()
1805 Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition()
1807 Объявляет — FReply SurfaceHandled = SDesignSurface::OnMouseMove(MyGeometry, MouseEvent);
1808 Если ( SurfaceHandled.IsEventHandled() )
1810   Возвращает SurfaceHandled
1813 Если ( MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && HasMouseCapture() )
1815   Объявляет — const TSet<FWidgetReference>& SelectedWidgets = GetSelectedWidgets();
1817   Если (SelectedWidgets.Num() > 0 && !bMovingExistingWidget)
1819     Если ( TransformMode == ETransformMode::Layout )
1821       Объявляет — bool bIsRootWidgetSelected = false;
1822       Перебор — for (const auto& SelectedWidget : SelectedWidgets)
1824         Объявляет — UWidget* ParentWidget = SelectedWidget.GetTemplate()->GetParent();
1825         Если (!ParentWidget || Cast<UNamedSlot>(ParentWidget))
1827           Записывает в bIsRootWidgetSelected значение true
1828           Выходит из ближайшего цикла или switch — break;
1832       Если (!bIsRootWidgetSelected)
1834         Записывает в bMovingExistingWidget значение true
1836         Возвращает FReply::Handled().DetectDrag(AsShared(), EKeys::LeftMouseButton)
1839     Иначе
1841       Вызывает checkSlow(TransformMode == ETransformMode::Render)
1842       Вызывает checkSlow(bMovingExistingWidget == false)
1844       Если (SelectedWidgets.Num() == 1)
1846         Вызывает BeginTransaction(LOCTEXT("MoveWidgetRT", "Move Widget (Render Transform)"))
1848       Иначе
1850         Вызывает check(SelectedWidgets.Num() > 1)
1851         Вызывает BeginTransaction(LOCTEXT("MoveWidgetsRT", "Move Widgets (Render Transform)"))
1854       Перебор — for (const auto& SelectedWidget : SelectedWidgets)
1856         Если (UWidget* WidgetPreview = SelectedWidget.GetPreview())
1858           Объявляет — FGeometry ParentGeometry;
1859           Если (GetWidgetParentGeometry(SelectedWidget, ParentGeometry))
1861             Объявляет — const FSlateRenderTransform& AbsoluteToLocalTransform = Inverse(ParentGeometry.GetAccumulatedRenderTransform());
1863             Объявляет — FWidgetTransform WidgetRenderTransform = WidgetPreview->GetRenderTransform();
1864             Обновляет WidgetRenderTransform.Translation операцией += с TransformVector(AbsoluteToLocalTransform, MouseEvent.GetCursorDelta())
1866             Объявляет — static const FName RenderTransformName(TEXT("RenderTransform"));
1868             Вызывает FObjectEditorUtils::SetPropertyValue<UWidget, FWidgetTransform>(WidgetPreview, RenderTransformName, WidgetRenderTransform)
1869             Вызывает FObjectEditorUtils::SetPropertyValue<UWidget, FWidgetTransform>(SelectedWidget.GetTemplate(), RenderTransformName, WidgetRenderTransform)
1879 Если (const TSharedPtr<FWidgetBlueprintEditor> PinnedBlueprintEditor = BlueprintEditor.Pin())
1881   Объявляет — FWidgetHitResult HitResult;
1882   Если (FindWidgetUnderCursor(MyGeometry, MouseEvent, UWidget::StaticClass(), HitResult) && IsSelectableInSequencer(HitResult.Widget.GetPreview()))
1885     Вызывает PinnedBlueprintEditor->SetHoveredWidget(HitResult.Widget)
1887   Иначе
1887     Если (PinnedBlueprintEditor->GetHoveredWidget().IsValid())
1889       Вызывает PinnedBlueprintEditor->ClearHoveredWidget()
1893 Возвращает FReply::Unhandled()
```

<a id="sym-1109469"></a>

## SDesignerView::OnMouseEnter

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1896 · function

```
void SDesignerView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1896–1901

```
1898 Вызывает SDesignSurface::OnMouseEnter(MyGeometry, MouseEvent)
1900 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
```

<a id="sym-1109470"></a>

## SDesignerView::OnMouseLeave

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1903 · function

```
void SDesignerView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1903–1908

```
1905 Вызывает SDesignSurface::OnMouseLeave(MouseEvent)
1907 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
```

<a id="sym-1109471"></a>

## SDesignerView::OnKeyDown

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1910 · function

```
FReply SDesignerView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1910–1961

```
1912 Объявляет — UWidget* SelectedWidget = GetSelectedWidget().GetPreview();
1916 Если (SelectedWidget)
1918   Если (SelectedWidget->IsA(UPanelWidget::StaticClass()))
1920     Записывает в BlueprintEditor.Pin()->PasteDropLocation значение SelectedWidget->GetTickSpaceGeometry().AbsoluteToLocal(CachedMousePosition)
1922   Иначе
1924     Объявляет — UCanvasPanelSlot* WidgetSlot = Cast<UCanvasPanelSlot>(SelectedWidget->Slot);
1925     Если (WidgetSlot)
1927       Записывает в BlueprintEditor.Pin()->PasteDropLocation значение WidgetSlot->GetPosition() + FVector2D(25, 25)
1931 Если ( BlueprintEditor.Pin()->DesignerCommandList->ProcessCommandBindings(InKeyEvent) )
1933   Возвращает FReply::Handled()
1936 Если ( CommandList->ProcessCommandBindings(InKeyEvent) )
1938   Возвращает FReply::Handled()
1941 Объявляет — const UWidgetDesignerSettings* DesignerSettings = GetDefault<UWidgetDesignerSettings>();
1943 Если ( InKeyEvent.GetKey() == EKeys::Up )
1945   Возвращает NudgeSelectedWidget(FVector2D(0, -DesignerSettings->GridSnapSize))
1947 Иначе
1947   Если ( InKeyEvent.GetKey() == EKeys::Down )
1949     Возвращает NudgeSelectedWidget(FVector2D(0, DesignerSettings->GridSnapSize))
1951   Иначе
1951     Если ( InKeyEvent.GetKey() == EKeys::Left )
1953       Возвращает NudgeSelectedWidget(FVector2D(-DesignerSettings->GridSnapSize, 0))
1955     Иначе
1955       Если ( InKeyEvent.GetKey() == EKeys::Right )
1957         Возвращает NudgeSelectedWidget(FVector2D(DesignerSettings->GridSnapSize, 0))
1960 Возвращает FReply::Unhandled()
```

<a id="sym-1109472"></a>

## SDesignerView::OnKeyUp

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1963 · function

```
FReply SDesignerView::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1963–1966

```
1965 Возвращает FReply::Unhandled()
```

<a id="sym-1109473"></a>

## SDesignerView::NudgeSelectedWidget

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 1968 · function

```
FReply SDesignerView::NudgeSelectedWidget(FVector2D Nudge)
```

AST · строки 1968–2007

```
1970 Перебор — for ( const FWidgetReference& WidgetRef : GetSelectedWidgets() )
1972   Если ( WidgetRef.IsValid() )
1974     Объявляет — UWidget* CurrentTemplateWidget = WidgetRef.GetTemplate();
1975     Объявляет — UWidget* CurrentPreviewWidget = WidgetRef.GetPreview();
1977     Если (CurrentTemplateWidget && CurrentPreviewWidget)
1979       Объявляет — UPanelSlot* TemplateSlot = CurrentTemplateWidget->Slot;
1980       Объявляет — UPanelSlot* PreviewSlot = CurrentPreviewWidget->Slot;
1982       Если ( TemplateSlot && PreviewSlot )
1984         Объявляет — FScopedTransaction Transaction(LOCTEXT("Designer_NudgeWidget", "Nudge Widget"));
1986         Объявляет — const UWidgetDesignerSettings* const WidgetDesignerSettings = GetDefault<UWidgetDesignerSettings>();
1989         Если (TemplateSlot->NudgeByDesigner(Nudge, WidgetDesignerSettings->GridSnapEnabled ? TOptional<int32>(WidgetDesignerSettings->GridSnapSize) : TOptional<int32>()))
1991           Вызывает PreviewSlot->SynchronizeFromTemplate(TemplateSlot)
1993           Объявляет — UWidgetBlueprint* Blueprint = GetBlueprint();
1994           Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
1997         Иначе
1999           Вызывает Transaction.Cancel()
2006 Возвращает FReply::Handled()
```

<a id="sym-1109474"></a>

## SDesignerView::ShowContextMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2009 · function

```
void SDesignerView::ShowContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2009–2023

```
2011 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2013 Вызывает FWidgetBlueprintEditorUtils::CreateWidgetContextMenu(MenuBuilder, BlueprintEditor.Pin().ToSharedRef(), SelectedWidgetContextMenuLocation)
2015 Объявляет — TSharedPtr<SWidget> MenuContent = MenuBuilder.MakeWidget();
2017 Если ( MenuContent.IsValid() )
2019   Объявляет — FVector2D SummonLocation = MouseEvent.GetScreenSpacePosition();
2020   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
2021   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-1109475"></a>

## SDesignerView::PopulateWidgetGeometryCache

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2025 · function

```
void SDesignerView::PopulateWidgetGeometryCache(FArrangedWidget & Root)
```

AST · строки 2025–2033

```
2027 Объявляет — const FSlateRect Rect = PreviewHitTestRoot->GetTickSpaceGeometry().GetLayoutBoundingRect();
2028 Объявляет — const FSlateRect PaintRect = PreviewHitTestRoot->GetPaintSpaceGeometry().GetLayoutBoundingRect();
2029 Вызывает DesignerHittestGrid->SetHittestArea(Rect.GetTopLeft(), Rect.GetSize(), PaintRect.GetTopLeft())
2030 Вызывает DesignerHittestGrid->Clear()
2032 Вызывает PopulateWidgetGeometryCache_Loop(Root)
```

<a id="sym-1109476"></a>

## SDesignerView::PopulateWidgetGeometryCache_Loop

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2035 · function

```
void SDesignerView::PopulateWidgetGeometryCache_Loop(FArrangedWidget & CurrentWidget)
```

AST · строки 2035–2090

```
2039 Объявляет — bool bClipToBounds, bAlwaysClip, bIntersectClipBounds;
2040 Объявляет — FSlateRect CullingBounds = CurrentWidget.Widget->CalculateCullingAndClippingRules(CurrentWidget.Geometry, FSlateRect(), bClipToBounds, bAlwaysClip, bIntersectClipBounds);
2045 Если (bClipToBounds)
2048   Объявляет — FSlateClippingZone DesktopClippingZone(CurrentWidget.Geometry);
2049   Вызывает DesktopClippingZone.SetShouldIntersectParent(bIntersectClipBounds)
2050   Вызывает DesktopClippingZone.SetAlwaysClip(bAlwaysClip)
2053 Объявляет — bool bIncludeInHitTestGrid = false;
2056 Объявляет — UWidget* CandidateUWidget = GetWidgetInDesignScopeFromSlateWidget(CurrentWidget.Widget);
2057 Если (CandidateUWidget)
2059   Объявляет — bool bRespectLocks = IsRespectingLocks();
2061   Если (!CandidateUWidget->IsVisibleInDesigner())
2063     Записывает в bIncludeInHitTestGrid значение false
2065   Иначе
2065     Если (bRespectLocks && CandidateUWidget->IsLockedInDesigner())
2067       Записывает в bIncludeInHitTestGrid значение false
2069     Иначе
2071       Записывает в bIncludeInHitTestGrid значение true
2075 Если (bIncludeInHitTestGrid)
2077   Вызывает DesignerHittestGrid->AddWidget(&(CurrentWidget.Widget.Get()), 0, 0, FSlateInvalidationWidgetSortOrder())
2080 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::All);
2081 Вызывает CurrentWidget.Widget->ArrangeChildren(CurrentWidget.Geometry, ArrangedChildren)
2083 Вызывает CachedWidgetGeometry.Add(CurrentWidget.Widget, CurrentWidget)
2085 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
2087   Объявляет — FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
2088   Вызывает PopulateWidgetGeometryCache_Loop(SomeChild)
```

<a id="sym-1109477"></a>

## SDesignerView::HandleEffectsPainting

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2092 · function

```
int32 SDesignerView::HandleEffectsPainting(const FOnPaintHandlerParams & PaintArgs)
```

AST · строки 2092–2098

```
2094 Вызывает DrawSelectionAndHoverOutline(PaintArgs)
2095 Вызывает DrawSafeZone(PaintArgs)
2097 Возвращает PaintArgs.Layer + 1
```

<a id="sym-1109478"></a>

## SDesignerView::DrawSelectionAndHoverOutline

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2100 · function

```
void SDesignerView::DrawSelectionAndHoverOutline(const FOnPaintHandlerParams & PaintArgs)
```

AST · строки 2100–2185

```
2102 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = GetSelectedWidgets();
2105 Перебор — for ( const TSharedRef<FDesignerExtension>& Ext : DesignerExtensions )
2107   Вызывает Ext->Paint(SelectedWidgets, PaintArgs.Geometry, PaintArgs.ClippingRect, PaintArgs.OutDrawElements, PaintArgs.Layer)
2110 Объявляет — const FLinearColor SelectedTint(0, 1, 0);
2111 Объявляет — const bool bAntiAlias = false;
2113 Перебор — for ( const FWidgetReference& SelectedWidget : SelectedWidgets )
2115   Объявляет — TSharedPtr<SWidget> SelectedSlateWidget = SelectedWidget.GetPreviewSlate();
2117   Если ( SelectedSlateWidget.IsValid() )
2119     Объявляет — TSharedRef<SWidget> Widget = SelectedSlateWidget.ToSharedRef();
2121     Объявляет — FArrangedWidget ArrangedWidget(SNullWidget::NullWidget, FGeometry());
2122     Вызывает FDesignTimeUtils::GetArrangedWidgetRelativeToWindow(Widget, ArrangedWidget)
2125     Объявляет — const FVector2D OutlinePixelSize = FVector2D(2.0f, 2.0f) / FVector2D(ArrangedWidget.Geometry.GetAccumulatedRenderTransform().GetMatrix().GetScale().GetVector());
2126     Объявляет — FPaintGeometry SelectionGeometry = ArrangedWidget.Geometry.ToInflatedPaintGeometry(OutlinePixelSize);
2128     Объявляет — FSlateClippingZone SelectionZone(SelectionGeometry);
2130     Объявляет — TArray<FVector2D> Points;
2131     Вызывает Points.Add(FVector2D(SelectionZone.TopLeft))
2132     Вызывает Points.Add(FVector2D(SelectionZone.TopRight))
2133     Вызывает Points.Add(FVector2D(SelectionZone.BottomRight))
2134     Вызывает Points.Add(FVector2D(SelectionZone.BottomLeft))
2135     Вызывает Points.Add(FVector2D(SelectionZone.TopLeft))
2137     Вызывает FSlateDrawElement::MakeLines( PaintArgs.OutDrawElements, PaintArgs.Layer, FPaintGeometry(), Points, ESlateDrawEffect::None, SelectedTint, bAntiAlias, 2.0f)
2149 Объявляет — const FWidgetReference& HoveredWidget = BlueprintEditor.Pin()->GetHoveredWidget();
2150 Объявляет — TSharedPtr<SWidget> HoveredSlateWidget = HoveredWidget.GetPreviewSlate();
2153 Если ( HoveredSlateWidget.IsValid() && !SelectedWidgets.Contains(HoveredWidget) )
2155   Объявляет — const FLinearColor HoveredTint(0, 0.5, 1, HoveredWidgetOutlineFade.GetLerp());
2157   Объявляет — TSharedRef<SWidget> Widget = HoveredSlateWidget.ToSharedRef();
2159   Объявляет — FArrangedWidget ArrangedWidget(SNullWidget::NullWidget, FGeometry());
2160   Вызывает FDesignTimeUtils::GetArrangedWidgetRelativeToWindow(Widget, ArrangedWidget)
2163   Объявляет — const FVector2D OutlinePixelSize = FVector2D(2.0f, 2.0f) / FVector2D(ArrangedWidget.Geometry.GetAccumulatedRenderTransform().GetMatrix().GetScale().GetVector());
2164   Объявляет — FPaintGeometry HoveredGeometry = ArrangedWidget.Geometry.ToInflatedPaintGeometry(OutlinePixelSize);
2166   Объявляет — FSlateClippingZone HoveredZone(HoveredGeometry);
2168   Объявляет — TArray<FVector2D> Points;
2169   Вызывает Points.Add(FVector2D(HoveredZone.TopLeft))
2170   Вызывает Points.Add(FVector2D(HoveredZone.TopRight))
2171   Вызывает Points.Add(FVector2D(HoveredZone.BottomRight))
2172   Вызывает Points.Add(FVector2D(HoveredZone.BottomLeft))
2173   Вызывает Points.Add(FVector2D(HoveredZone.TopLeft))
2175   Вызывает FSlateDrawElement::MakeLines( PaintArgs.OutDrawElements, PaintArgs.Layer, FPaintGeometry(), Points, ESlateDrawEffect::None, HoveredTint, bAntiAlias, 2.0f)
```

<a id="sym-1109479"></a>

## SDesignerView::DrawSafeZone

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2187 · function

```
void SDesignerView::DrawSafeZone(const FOnPaintHandlerParams & PaintArgs)
```

AST · строки 2187–2288

```
2189 Объявляет — bool bCanShowSafeZone = false;
2191 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
2193   Выбор ветви — switch ( DefaultWidget->DesignSizeMode )
2195     Ветка EDesignPreviewSizeMode::CustomOnScreen
2196     Ветка EDesignPreviewSizeMode::DesiredOnScreen
2197     Ветка EDesignPreviewSizeMode::FillScreen
2198       Записывает в bCanShowSafeZone значение true
2199       Выходит из ближайшего цикла или switch — break;
2203 Если ( bCanShowSafeZone )
2205   Объявляет — const float UnsafeZoneAlpha = 0.2f;
2206   Объявляет — const FLinearColor UnsafeZoneColor(1.0f, 0.5f, 0.5f, UnsafeZoneAlpha);
2207   Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
2209   Объявляет — FGeometry PreviewGeometry = PreviewAreaConstraint->GetTickSpaceGeometry();
2210   Вызывает PreviewGeometry.AppendTransform(FSlateLayoutTransform(Inverse(PaintArgs.Args.GetWindowToDesktopTransform())))
2212   Объявляет — const float Width = static_cast<float>(PreviewWidth);
2213   Объявляет — const float Height = static_cast<float>(PreviewHeight);
2214   Если (PreviewOverrideName.IsEmpty())
2216     Объявляет — FMargin SafeMargin;
2217     Вызывает FSlateApplication::Get().ResetCustomSafeZone()
2218     Вызывает FSlateApplication::Get().GetSafeZoneSize(SafeMargin, FVector2f(Width, Height))
2219     Объявляет — const float HeightOfSides = Height - SafeMargin.GetTotalSpaceAlong<Orient_Vertical>();
2221     Вызывает FSlateDrawElement::MakeBox( PaintArgs.OutDrawElements, PaintArgs.Layer, PreviewGeometry.ToPaintGeometry(FVector2f(Width, SafeMargin.Top), FSlateLayoutTransform()), WhiteBrush, ESlateDrawEffect::None, UnsafeZoneColor )
2231     Вызывает FSlateDrawElement::MakeBox( PaintArgs.OutDrawElements, PaintArgs.Layer, PreviewGeometry.ToPaintGeometry(FVector2f(Width, SafeMargin.Bottom), FSlateLayoutTransform(FVector2f(0.0f, Height - SafeMargin.Bottom))), WhiteBrush, ESlateDrawEffect::None, UnsafeZoneColor )
2241     Вызывает FSlateDrawElement::MakeBox( PaintArgs.OutDrawElements, PaintArgs.Layer, PreviewGeometry.ToPaintGeometry(FVector2f(SafeMargin.Left, HeightOfSides), FSlateLayoutTransform(FVector2f(0.0f, SafeMargin.Top))), WhiteBrush, ESlateDrawEffect::None, UnsafeZoneColor )
2251     Вызывает FSlateDrawElement::MakeBox( PaintArgs.OutDrawElements, PaintArgs.Layer, PreviewGeometry.ToPaintGeometry(FVector2f(SafeMargin.Right, HeightOfSides), FSlateLayoutTransform(FVector2f(Width - SafeMargin.Right, SafeMargin.Top))), WhiteBrush, ESlateDrawEffect::None, UnsafeZoneColor )
2261   Иначе
2263     Объявляет — ULevelEditorPlaySettings* PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>();
2264     Если (bSafeZoneFlipped)
2266       Записывает в DesignerSafeZoneOverride значение PlaySettings->FlipCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
2268     Иначе
2270       Записывает в DesignerSafeZoneOverride значение PlaySettings->CalculateCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
2273     Цикл — for (int ZoneIndex = 0; ZoneIndex < CustomSafeZoneStarts.Num(); ZoneIndex++)
2275       Объявляет — FVector2D Start = CustomSafeZoneStarts[ZoneIndex];
2276       Объявляет — FVector2D Dimensions = CustomSafeZoneDimensions[ZoneIndex];
2277       Вызывает FSlateDrawElement::MakeBox( PaintArgs.OutDrawElements, PaintArgs.Layer, PreviewGeometry.ToPaintGeometry(Dimensions, FSlateLayoutTransform(Start)), WhiteBrush, ESlateDrawEffect::None, UnsafeZoneColor )
```

<a id="sym-1109480"></a>

## SDesignerView::UpdatePreviewWidget

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2290 · function

```
void SDesignerView::UpdatePreviewWidget(bool bForceUpdate)
```

AST · строки 2290–2346

```
2292 Объявляет — UUserWidget* LatestPreviewWidget = BlueprintEditor.Pin()->GetPreview();
2294 Если ( LatestPreviewWidget != PreviewWidget || bForceUpdate )
2296   Записывает в PreviewWidget значение LatestPreviewWidget
2297   Если ( PreviewWidget )
2300     Перебор — for (const TSharedRef<FDesignerExtension>& Ext : DesignerExtensions)
2302       Вызывает Ext->PreviewContentCreated(PreviewWidget)
2305     Объявляет — TSharedRef<SWidget> NewPreviewSlateWidget = PreviewWidget->TakeWidget();
2306     Вызывает NewPreviewSlateWidget->SlatePrepass(PreviewSizeConstraint->GetCachedGeometry().Scale)
2308     Записывает в PreviewSlateWidget значение NewPreviewSlateWidget
2310     Вызывает PreviewSizeConstraint->SetContent(NewPreviewSlateWidget)
2313     Перебор — for (const TSharedRef<FDesignerExtension>& Ext : DesignerExtensions)
2315       Вызывает Ext->PreviewContentChanged(NewPreviewSlateWidget)
2321     Перебор — for ( const FWidgetReference& WidgetRef : GetSelectedWidgets() )
2323       Если ( WidgetRef.IsValid() )
2325         Вызывает WidgetRef.GetPreview()->SelectByDesigner()
2329     Вызывает BroadcastDesignerChanged()
2331   Иначе
2333     Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoWidgetPreview", "No Widget Preview")) ] ]
```

<a id="sym-1109481"></a>

## SDesignerView::BroadcastDesignerChanged

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2348 · function

```
void SDesignerView::BroadcastDesignerChanged()
```

AST · строки 2348–2377

```
2350 Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
2351 Объявляет — UUserWidget* LatestPreviewWidget = WidgetBlueprintEditor->GetPreview();
2352 Объявляет — ULevelEditorPlaySettings* PlayInSettings = GetMutableDefault<ULevelEditorPlaySettings>();
2354 Если ( LatestPreviewWidget )
2356   Объявляет — FDesignerChangedEventArgs EventArgs;
2357   Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
2359     Выбор ветви — switch ( DefaultWidget->DesignSizeMode )
2361       Ветка EDesignPreviewSizeMode::CustomOnScreen
2362       Ветка EDesignPreviewSizeMode::DesiredOnScreen
2363       Ветка EDesignPreviewSizeMode::FillScreen
2364         Записывает в EventArgs.bScreenPreview значение true
2365         Выходит из ближайшего цикла или switch — break;
2366       Ветка default
2367         Записывает в EventArgs.bScreenPreview значение false
2371   Записывает в EventArgs.Size значение FVector2D(PreviewWidth, PreviewHeight)
2372   Записывает в EventArgs.DpiScale значение GetPreviewDPIScale()
2374   Вызывает LatestPreviewWidget->OnDesignerChanged(EventArgs)
2375   Вызывает WidgetBlueprintEditor->OnWidgetPreviewReady.Broadcast()
```

<a id="sym-1109482"></a>

## SDesignerView::Tick

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2379 · function

```
void SDesignerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2379–2471

```
2381 Объявляет — UUserWidget* DefaultWidget = GetDefaultWidget();
2382 Если ( DefaultWidget && ( DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::CustomOnScreen || DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::DesiredOnScreen ) )
2384   Вызывает PreviewAreaConstraint->SetHAlign(HAlign_Left)
2385   Вызывает PreviewAreaConstraint->SetVAlign(VAlign_Top)
2387 Иначе
2389   Вызывает PreviewAreaConstraint->SetHAlign(HAlign_Fill)
2390   Вызывает PreviewAreaConstraint->SetVAlign(VAlign_Fill)
2394 Вызывает SDesignSurface::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
2396 Объявляет — const bool bForceUpdate = false;
2397 Вызывает UpdatePreviewWidget(bForceUpdate)
2401 Объявляет — TOptional<EFlowDirectionPreference> FlowDirectionOverride;
2402 Если (FTextLocalizationManager::Get().IsGameLocalizationPreviewEnabled())
2404   Если (FCulturePtr PreviewLanguage = FInternationalization::Get().GetCulture(FTextLocalizationManager::Get().GetConfiguredGameLocalizationPreviewLanguage()))
2406     Записывает в FlowDirectionOverride значение PreviewLanguage->IsRightToLeft() ? EFlowDirectionPreference::RightToLeft : EFlowDirectionPreference::LeftToRight
2409 Вызывает PreviewSizeConstraint->SetFlowDirectionPreference(FlowDirectionOverride.Get(EFlowDirectionPreference::Inherit))
2414 Вызывает CachedWidgetGeometry.Reset()
2415 Объявляет — FArrangedWidget WindowWidgetGeometry(PreviewHitTestRoot.ToSharedRef(), GetDesignerGeometry());
2416 Вызывает PopulateWidgetGeometryCache(WindowWidgetGeometry)
2419 Объявляет — TArray< TFunction<void()> >& QueuedActions = BlueprintEditor.Pin()->GetQueuedDesignerActions();
2420 Перебор — for ( TFunction<void()>& Action : QueuedActions )
2422   Вызывает Action()
2425 Если ( QueuedActions.Num() > 0 )
2427   Вызывает QueuedActions.Reset()
2429   Вызывает CachedWidgetGeometry.Reset()
2430   Объявляет — FArrangedWidget WindowWidgetGeometry(PreviewHitTestRoot.ToSharedRef(), GetDesignerGeometry());
2431   Вызывает PopulateWidgetGeometryCache(WindowWidgetGeometry)
2435 Перебор — for ( const TSharedRef<FDesignerExtension>& Ext : DesignerExtensions )
2437   Вызывает Ext->Tick(GetDesignerGeometry(), InCurrentTime, InDeltaTime)
2441 Объявляет — FGeometry RootGeometry = CachedWidgetGeometry.FindChecked(PreviewSurface.ToSharedRef()).Geometry;
2442 Объявляет — FVector2D AbsoluteOrigin = MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(FVector2D::ZeroVector);
2444 Записывает в GridOrigin значение AbsoluteOrigin
2446 Вызывает TopRuler->SetRuling(AbsoluteOrigin, 1.0f / GetPreviewScale())
2447 Вызывает SideRuler->SetRuling(AbsoluteOrigin, 1.0f / GetPreviewScale())
2449 Если ( IsHovered() )
2452   Объявляет — FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
2453   Записывает в CursorPos значение MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(RootGeometry.AbsoluteToLocal(CursorPos))
2455   Вызывает TopRuler->SetCursor(CursorPos)
2456   Вызывает SideRuler->SetCursor(CursorPos)
2458 Иначе
2460   Вызывает TopRuler->SetCursor(TOptional<FVector2D>())
2461   Вызывает SideRuler->SetCursor(TOptional<FVector2D>())
2464 Если ( PreviewWidget )
2466   Если (TSharedPtr<SWidget> CachedWidget = PreviewWidget->GetCachedWrappedWidget())
2468     Записывает в CachedPreviewDesiredSize значение CachedWidget->GetDesiredSize()
```

<a id="sym-1109483"></a>

## SDesignerView::OnPaint

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2473 · function

```
int32 SDesignerView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 2473–2491

```
2478 Объявляет — UE::Slate::FSceneRegistrationScope SceneScope;
2479 Если (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = BlueprintEditor.Pin())
2481   Если (FPreviewScene* Preview = BlueprintEditorPtr->GetPreviewScene())
2483     Если (FSceneInterface* Scene = Preview->GetWorld()->Scene)
2485       Записывает в SceneScope значение FSlateApplication::Get().GetRenderer()->RegisterCurrentScene(Scene)
2490 Возвращает SDesignSurface::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1109484"></a>

## SDesignerView::OnPaintBackground

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2493 · function

```
void SDesignerView::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 2493–2513

```
2496 Если (SWindow* ParentWindow = OutDrawElements.GetPaintWindow())
2498   Вызывает ParentWindow->SetViewportScaleUIOverride(GetZoomAmount())
2501 Вызывает SDesignSurface::OnPaintBackground(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
2503 Если (bShowResolutionOutlines)
2505   Если (const UWidgetEditingProjectSettings* Settings = FWidgetBlueprintEditorUtils::GetRelevantSettings(BlueprintEditor))
2507     Перебор — for (const FDebugResolution& Resolution : Settings->DebugResolutions)
2509       Вызывает DrawResolution(Resolution, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1109485"></a>

## SDesignerView::DrawResolution

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2515 · function

```
void SDesignerView::DrawResolution(const FDebugResolution & Resolution,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 2515–2556

```
2517 Объявляет — const float Scale = GetZoomAmount();
2518 Объявляет — const FVector2D ZeroSpace = AllottedGeometry.AbsoluteToLocal(GridOrigin);
2520 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
2522 Объявляет — FVector2D ResolutionSize(Resolution.Width, Resolution.Height);
2524 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(ResolutionSize * Scale, FSlateLayoutTransform(ZeroSpace)), WhiteBrush, ESlateDrawEffect::None, Resolution.Color )
2533 Объявляет — FSlateFontInfo FontInfo = FAppStyle::GetFontStyle("UMGEditor.ResizeResolutionFont");
2535 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
2537 Объявляет — FString ResolutionString;
2538 Если (Resolution.Description.IsEmpty())
2540   Записывает в ResolutionString значение FString::Printf(TEXT("%d x %d"), Resolution.Width, Resolution.Height)
2542 Иначе
2544   Записывает в ResolutionString значение FString::Printf(TEXT("%d x %d - %s"), Resolution.Width, Resolution.Height, *Resolution.Description)
2547 Объявляет — FVector2D ResolutionStringSize = FontMeasureService->Measure(ResolutionString, FontInfo);
2548 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(ZeroSpace + ResolutionSize * Scale - (ResolutionStringSize + FVector2D(2, 2))), ResolutionString, FontInfo, ESlateDrawEffect::None, FLinearColor::Black)
```

<a id="sym-1109486"></a>

## SDesignerView::OnDragDetected

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2558 · function

```
FReply SDesignerView::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2558–2639

```
2560 Операция — typedef FSelectedWidgetDragDropOp::FDraggingWidgetReference FDragWidget;
2562 Вызывает SDesignSurface::OnDragDetected(MyGeometry, MouseEvent)
2564 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = GetSelectedWidgets();
2566 Если (SelectedWidgets.Num() > 0)
2568   Объявляет — TArray<FDragWidget> DraggingWidgetCandidates;
2571   Записывает в PendingSelectedWidget значение FWidgetReference()
2573   Перебор — for (const FWidgetReference& SelectedWidget : SelectedWidgets)
2575     Если (UWidget* WidgetPreview = SelectedWidget.GetPreview())
2577       Если (TSharedPtr<SWidget> CachedWidget = WidgetPreview->GetCachedWrappedWidget())
2580         Объявляет — FArrangedWidget ArrangedWidget(SNullWidget::NullWidget, FGeometry());
2581         Вызывает FDesignTimeUtils::GetArrangedWidget(CachedWidget.ToSharedRef(), ArrangedWidget)
2582         Записывает в SelectedWidgetContextMenuLocation значение ArrangedWidget.Geometry.AbsoluteToLocal(DraggingStartPositionScreenSpace)
2584         Объявляет — FDragWidget DraggingWidget;
2585         Записывает в DraggingWidget.Widget значение SelectedWidget
2586         Записывает в DraggingWidget.DraggedOffset значение SelectedWidgetContextMenuLocation / ArrangedWidget.Geometry.GetLocalSize()
2587         Вызывает DraggingWidgetCandidates.Add(DraggingWidget)
2592   Объявляет — TArray<FDragWidget> DraggingWidgets;
2594   Перебор — for (const FDragWidget& Candidate : DraggingWidgetCandidates)
2597     Объявляет — bool bIsChild = false;
2598     Цикл — for (auto CursorPtr = Candidate.Widget.GetTemplate()->GetParent(); CursorPtr != nullptr; CursorPtr = CursorPtr->GetParent())
2600       Если (DraggingWidgetCandidates.ContainsByPredicate([CursorPtr](const FDragWidget& W){ return W.Widget.GetTemplate() == CursorPtr; }))
2602         Записывает в bIsChild значение true
2603         Выходит из ближайшего цикла или switch — break;
2607     Если (!bIsChild)
2609       Вызывает DraggingWidgets.Add(Candidate)
2613   Вызывает ClearExtensionWidgets()
2615   Объявляет — TSharedRef<FSelectedWidgetDragDropOp> DragOp = FSelectedWidgetDragDropOp::New(BlueprintEditor.Pin(), this, DraggingWidgets);
2616   Объявляет — TWeakPtr<SDesignerView> WeakDesignerView = SharedThis(this);
2617   Вызывает DragOp->OnDragDropEnded.AddLambda([WeakDesignerView, WeakDragOp = DragOp.ToWeakPtr()]() { if (TSharedPtr<SDesignerView> DesignerViewPtr = WeakDesignerView.Pin()) { if (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = DesignerViewPtr->BlueprintEditor.Pin()) { if (DesignerViewPtr->DropPreviews.Num() == 0) { DesignerViewPtr->bMovingExistingWidget = false; if (WeakDragOp.IsValid() && WeakDragOp.Pin()->DraggedWidgets.Num() > 0) { BlueprintEditorPtr->RefreshPreview(); } } } } })
2635   Возвращает FReply::Handled().BeginDragDrop(DragOp)
2638 Возвращает FReply::Unhandled()
```

<a id="sym-1109487"></a>

## SDesignerView::OnDragDetected::__anondfa67e540202

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2600 · function

```
SDesignerView::OnDragDetected::__anondfa67e540202(const FDragWidget& W)
```

Лямбда AST · строки 2600–2600

```
2600 Захват лямбды — [CursorPtr]
2600 Возвращает W.Widget.GetTemplate() == CursorPtr
```

<a id="sym-1109488"></a>

## SDesignerView::OnDragDetected::__anondfa67e540302

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2618 · function

```
SDesignerView::OnDragDetected::__anondfa67e540302()
```

Лямбда AST · строки 2618–2633

```
2617 Захват лямбды — [WeakDesignerView, WeakDragOp = DragOp.ToWeakPtr()]
2619 Если (TSharedPtr<SDesignerView> DesignerViewPtr = WeakDesignerView.Pin())
2621   Если (TSharedPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = DesignerViewPtr->BlueprintEditor.Pin())
2623     Если (DesignerViewPtr->DropPreviews.Num() == 0)
2625       Записывает в DesignerViewPtr->bMovingExistingWidget значение false
2626       Если (WeakDragOp.IsValid() && WeakDragOp.Pin()->DraggedWidgets.Num() > 0)
2628         Вызывает BlueprintEditorPtr->RefreshPreview()
```

<a id="sym-1109489"></a>

## SDesignerView::OnDragEnter

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2641 · function

```
void SDesignerView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2641–2648

```
2643 Вызывает SDesignSurface::OnDragEnter(MyGeometry, DragDropEvent)
2645 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
```

<a id="sym-1109490"></a>

## SDesignerView::OnDragLeave

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2650 · function

```
void SDesignerView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 2650–2664

```
2652 Вызывает SDesignSurface::OnDragLeave(DragDropEvent)
2654 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
2656 Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
2657 Если ( DecoratedDragDropOp.IsValid() )
2659   Вызывает DecoratedDragDropOp->SetCursorOverride(TOptional<EMouseCursor::Type>())
2660   Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
2663 Вызывает ClearDropPreviews()
```

<a id="sym-1109491"></a>

## SDesignerView::OnDragOver

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2666 · function

```
FReply SDesignerView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2666–2707

```
2668 Вызывает SDesignSurface::OnDragOver(MyGeometry, DragDropEvent)
2670 Объявляет — const bool bIsPreview = true;
2671 Объявляет — bool bFoundChangingParent = false;
2672 Объявляет — TSharedPtr<FSelectedWidgetDragDropOp> SelectedDragDropOp = DragDropEvent.GetOperationAs<FSelectedWidgetDragDropOp>();
2673 Если (SelectedDragDropOp.IsValid())
2675   Перебор — for (const auto& DraggedWidget : SelectedDragDropOp->DraggedWidgets)
2677     Если (!DraggedWidget.bStayingInParent)
2679       Записывает в bFoundChangingParent значение true
2680       Выходит из ближайшего цикла или switch — break;
2684   Если (bFoundChangingParent)
2686     Вызывает ClearDropPreviews()
2687     Вызывает ProcessDropAndAddWidget(MyGeometry, DragDropEvent, bIsPreview)
2689   Иначе
2691     Вызывает MoveWidgets(MyGeometry, DragDropEvent, bIsPreview, nullptr, false)
2694 Иначе
2696   Вызывает ClearDropPreviews()
2697   Вызывает ProcessDropAndAddWidget(MyGeometry, DragDropEvent, bIsPreview)
2700 Если ( DropPreviews.Num() > 0 )
2703   Возвращает FReply::Handled()
2706 Возвращает FReply::Unhandled()
```

<a id="sym-1109492"></a>

## SDesignerView::DetermineDragDropPreviewWidgets

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2709 · function

```
void SDesignerView::DetermineDragDropPreviewWidgets(TArray<UWidget * > & OutWidgets,const FDragDropEvent & DragDropEvent,UWidgetTree * RootWidgetTree)
```

AST · строки 2709–2732

```
2711 Вызывает OutWidgets.Empty()
2712 Объявляет — UWidgetBlueprint* Blueprint = GetBlueprint();
2714 Если (RootWidgetTree == nullptr)
2716   Завершает вызов без значения
2719 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = DragDropEvent.GetOperation();
2720 Объявляет — UWidget* Widget = FWidgetBlueprintEditorUtils::GetWidgetTemplateFromDragDrop(Blueprint, RootWidgetTree, DragDropOp);
2722 Если (Widget)
2724   Вызывает OutWidgets.Add(Widget)
2728 Перебор — for (UWidget* OutWidget : OutWidgets)
2730   Вызывает OutWidget->SetDesignerFlags(BlueprintEditor.Pin()->GetCurrentDesignerFlags())
```

<a id="sym-1109493"></a>

## SDesignerView::SwapSafeZoneTypes

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2734 · function

```
void SDesignerView::SwapSafeZoneTypes()
```

AST · строки 2734–2740

```
2736 Если (FDisplayMetrics::GetDebugTitleSafeZoneRatio() < 1.f)
2738   Записывает в PreviewOverrideName значение FString()
```

<a id="sym-1109494"></a>

## SDesignerView::ProcessDropAndAddWidget

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2742 · function

```
void SDesignerView::ProcessDropAndAddWidget(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,const bool bIsPreview)
```

AST · строки 2742–2927

```
2744 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = DragDropEvent.GetOperation();
2748 Объявляет — TSharedPtr<FSelectedWidgetDragDropOp> SelectedDragDropOp = DragDropEvent.GetOperationAs<FSelectedWidgetDragDropOp>();
2749 Если (SelectedDragDropOp.IsValid())
2751   Вызывает DropPreviews.Empty()
2753   Перебор — for (const auto& DraggedWidget : SelectedDragDropOp->DraggedWidgets)
2755     Объявляет — FDropPreview DropPreview;
2756     Записывает в DropPreview.Parent значение nullptr
2757     Записывает в DropPreview.Widget значение DraggedWidget.Preview
2758     Записывает в DropPreview.DragOperation значение DragOperation
2759     Вызывает DropPreviews.Add(DropPreview)
2763 Вызывает ClearDropPreviews()
2765 Объявляет — UWidgetBlueprint* BP = GetBlueprint();
2767 Объявляет — UWidget* Target = nullptr;
2768 Объявляет — UWidgetTree* TargetTree = nullptr;
2770 Объявляет — FWidgetHitResult HitResult;
2771 Если (FindWidgetUnderCursor(MyGeometry, DragDropEvent, UPanelWidget::StaticClass(), HitResult))
2773   Записывает в Target значение bIsPreview ? HitResult.Widget.GetPreview() : HitResult.Widget.GetTemplate()
2774   Записывает в TargetTree значение (bIsPreview && Target) ? Cast<UWidgetTree>(Target->GetOuter()) : ToRawPtr(BP->WidgetTree)
2776 Иначе
2776   Если (BP->WidgetTree->RootWidget == nullptr || !bIsPreview)
2778     Записывает в TargetTree значение BP->WidgetTree
2781 Объявляет — FGeometry WidgetUnderCursorGeometry = HitResult.WidgetArranged.Geometry;
2783 Объявляет — FScopedTransaction DragAndDropTransaction(LOCTEXT("Designer_DragAddDrop", "Drag and Drop Widget"));
2784 Объявляет — TArray<UWidget*> DragDropPreviewWidgets;
2786 Если ( SelectedDragDropOp.IsValid() && SelectedDragDropOp->Designer != this)
2789   Вызывает SelectedDragDropOp.Reset()
2791 Иначе
2793   Вызывает DetermineDragDropPreviewWidgets(DragDropPreviewWidgets, DragDropEvent, TargetTree)
2796 Если ( DragDropPreviewWidgets.Num() > 0 )
2798   Вызывает BlueprintEditor.Pin()->SetHoveredWidget(HitResult.Widget)
2800   Вызывает DragOperation->SetCursorOverride(TOptional<EMouseCursor::Type>())
2802   Объявляет — FScopedTransaction Transaction(LOCTEXT("Designer_AddWidget", "Add Widget"));
2804   Объявляет — FText DropOnTargetFailureText = FText::GetEmpty();
2805   Объявляет — const bool bShouldPreventDropOnTargetExtensions = FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions(Target, SelectedDragDropOp, DropOnTargetFailureText);
2806   Если ( bShouldPreventDropOnTargetExtensions )
2808     Вызывает DragOperation->SetCursorOverride(EMouseCursor::SlashedCircle)
2809     Вызывает DragAndDropTransaction.Cancel()
2812   Иначе
2812     Если ( BP->WidgetTree->RootWidget == nullptr )
2814       Если ( !bIsPreview )
2816         Вызывает BP->WidgetTree->SetFlags(RF_Transactional)
2817         Вызывает BP->WidgetTree->Modify()
2823       Записывает в BP->WidgetTree->RootWidget значение DragDropPreviewWidgets[0]
2825       Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
2827         Объявляет — FDropPreview DropPreview;
2828         Записывает в DropPreview.Widget значение Widget
2829         Записывает в DropPreview.Parent значение nullptr
2830         Записывает в DropPreview.DragOperation значение DragOperation
2831         Вызывает DropPreviews.Add(DropPreview)
2834       Если (!bIsPreview && BP->WidgetTree->RootWidget)
2837         Вызывает BP->OnVariableAdded(BP->WidgetTree->RootWidget->GetFName())
2841     Иначе
2841       Если ( Target && Target->IsA(UPanelWidget::StaticClass()) )
2843         Объявляет — UPanelWidget* Parent = Cast<UPanelWidget>(Target);
2846         Если ( !bIsPreview )
2848           Вызывает Parent->SetFlags(RF_Transactional)
2849           Вызывает Parent->Modify()
2851           Вызывает BP->WidgetTree->SetFlags(RF_Transactional)
2852           Вызывает BP->WidgetTree->Modify()
2856         Объявляет — FVector2D LocalPosition = WidgetUnderCursorGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
2858         Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
2860           Если (UPanelSlot* Slot = Parent->AddChild(Widget))
2862             Объявляет — const UWidgetDesignerSettings* const WidgetDesignerSettings = GetDefault<UWidgetDesignerSettings>();
2863             Объявляет — const TOptional<int32> GridSnapSize = WidgetDesignerSettings->GridSnapEnabled ? TOptional<int32>(WidgetDesignerSettings->GridSnapSize) : TOptional<int32>();
2864             Вызывает Slot->DragDropPreviewByDesigner(LocalPosition, GridSnapSize, GridSnapSize)
2866             Объявляет — FDropPreview DropPreview;
2867             Записывает в DropPreview.Widget значение Widget
2868             Записывает в DropPreview.Parent значение Parent
2869             Записывает в DropPreview.DragOperation значение DragOperation
2870             Вызывает DropPreviews.Add(DropPreview)
2872             Если (!bIsPreview && Widget)
2875               Вызывает BP->OnVariableAdded(Widget->GetFName())
2878           Иначе
2881             Если (Widget == DragDropPreviewWidgets[0])
2883               Вызывает DragOperation->SetCursorOverride(EMouseCursor::SlashedCircle)
2885             Выходит из ближайшего цикла или switch — break;
2892       Иначе
2894         Вызывает DragOperation->SetCursorOverride(EMouseCursor::SlashedCircle)
2897         Вызывает DragAndDropTransaction.Cancel()
2900   Если (bIsPreview)
2902     Вызывает DragAndDropTransaction.Cancel()
2906   Перебор — for (const FDropPreview& DropPreview : DropPreviews)
2908     Вызывает DragDropPreviewWidgets.RemoveSwap(DropPreview.Widget)
2912   Перебор — for (UWidget* Widget : DragDropPreviewWidgets)
2914     Если (Widget->GetOutermost() != GetTransientPackage())
2916       Вызывает Widget->SetFlags(RF_NoFlags)
2917       Вызывает Widget->Rename(nullptr, GetTransientPackage())
2922   Завершает вызов без значения
2926 Вызывает MoveWidgets(MyGeometry, DragDropEvent, bIsPreview, Target, true)
```

<a id="sym-1109495"></a>

## SDesignerView::MoveWidgets

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 2929 · function

```
void SDesignerView::MoveWidgets(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,const bool bIsPreview,UWidget * Target,const bool bAnyWidgetChangingParent)
```

AST · строки 2929–3217

```
2931 Объявляет — TSharedPtr<FSelectedWidgetDragDropOp> SelectedDragDropOp = DragDropEvent.GetOperationAs<FSelectedWidgetDragDropOp>();
2932 Объявляет — TSharedPtr<FDragDropOperation> DragOperation = DragDropEvent.GetOperation();
2933 Объявляет — FScopedTransaction DragAndDropTransaction(LOCTEXT("Designer_DragAddDrop", "Drag and Drop Widget"));
2935 Если (SelectedDragDropOp.IsValid() && SelectedDragDropOp->DraggedWidgets.Num() > 0)
2937   Вызывает SelectedDragDropOp->SetCursorOverride(TOptional<EMouseCursor::Type>())
2939   Объявляет — FText TransactionText;
2940   Если (SelectedDragDropOp->DraggedWidgets.Num() == 1)
2942     Записывает в TransactionText значение LOCTEXT("Designer_MoveWidget", "Move Widget")
2944   Иначе
2946     Записывает в TransactionText значение LOCTEXT("Designer_MoveWidgets", "Move Widgets")
2949   Объявляет — FScopedTransaction Transaction(TransactionText);
2950   Объявляет — bool bWidgetMoved = false;
2952   Перебор — for (auto& DraggedWidget : SelectedDragDropOp->DraggedWidgets)
2956     Если (DragDropEvent.IsAltDown() && DraggedWidget.bStayingInParent)
2958       Записывает в DraggedWidget.bStayingInParent значение false
2959       Если (SelectedDragDropOp->bShowingMessage)
2961         Записывает в SelectedDragDropOp->bShowingMessage значение false
2962         Вызывает PopDesignerMessage()
2966     Объявляет — FWidgetHitResult HitResult;
2967     Объявляет — FGeometry WidgetUnderCursorGeometry;
2969     Объявляет — bool bFoundWidgetUnderCursor = FindWidgetUnderCursor(MyGeometry, DragDropEvent, UPanelWidget::StaticClass(), HitResult);
2973     Объявляет — UWidgetBlueprint* BP = GetBlueprint();
2975     Если (DraggedWidget.bStayingInParent)
2978       Если (!bAnyWidgetChangingParent)
2980         Вызывает DropPreviews.Empty()
2982       Записывает в WidgetUnderCursorGeometry значение GetDesignerGeometry()
2983       Если (GetWidgetGeometry(DraggedWidget.ParentWidget, WidgetUnderCursorGeometry))
2985         Записывает в Target значение bIsPreview ? DraggedWidget.ParentWidget.GetPreview() : DraggedWidget.ParentWidget.GetTemplate()
2988     Иначе
2988       Если (bFoundWidgetUnderCursor)
2990         Записывает в WidgetUnderCursorGeometry значение HitResult.WidgetArranged.Geometry
2994     Если (!DraggedWidget.bStayingInParent && !bAnyWidgetChangingParent)
2996       Вызывает ClearDropPreviews()
2997       Записывает в Target значение bIsPreview ? HitResult.Widget.GetPreview() : HitResult.Widget.GetTemplate()
3000     Объявляет — FWidgetReference TargetReference = bIsPreview ? BlueprintEditor.Pin()->GetReferenceFromPreview(Target) : BlueprintEditor.Pin()->GetReferenceFromTemplate(Target);
3001     Вызывает BlueprintEditor.Pin()->SetHoveredWidget(TargetReference)
3003     Объявляет — FText DropOnTargetFailureText = FText::GetEmpty();
3004     Объявляет — const bool bShouldPreventDropOnTargetExtensions = FWidgetBlueprintEditorUtils::ShouldPreventDropOnTargetExtensions(Target, SelectedDragDropOp, DropOnTargetFailureText);
3007     Если (Target && Target->IsA(UPanelWidget::StaticClass()) && !bShouldPreventDropOnTargetExtensions)
3009       Записывает в bWidgetMoved значение true
3011       Объявляет — UWidget* Widget = bIsPreview ? DraggedWidget.Preview : DraggedWidget.Template;
3012       Объявляет — UWidget* ParentWidget = bIsPreview ? DraggedWidget.ParentWidget.GetPreview() : DraggedWidget.ParentWidget.GetTemplate();
3013       Если (ensure(Widget))
3015         Объявляет — UPanelWidget* NewParent = Cast<UPanelWidget>(Target);
3017         Объявляет — const bool bIsChangingParent = ParentWidget != Target;
3018         Если (bIsChangingParent)
3020           Вызывает check(ParentWidget != nullptr)
3021           Объявляет — UBlueprint* OriginalBP = nullptr;
3024           Если (!bIsPreview)
3026             Вызывает NewParent->SetFlags(RF_Transactional)
3027             Вызывает NewParent->Modify()
3029             Вызывает BP->WidgetTree->SetFlags(RF_Transactional)
3030             Вызывает BP->WidgetTree->Modify()
3033             Объявляет — UWidgetTree* OriginalWidgetTree = Cast<UWidgetTree>(Widget->GetOuter());
3035             Если (UWidgetTree::TryMoveWidgetToNewTree(Widget, BP->WidgetTree))
3038               Записывает в OriginalBP значение OriginalWidgetTree ? OriginalWidgetTree->GetTypedOuter<UBlueprint>() : nullptr
3041             Вызывает Widget->SetFlags(RF_Transactional)
3042             Вызывает Widget->Modify()
3044             Вызывает ParentWidget->SetFlags(RF_Transactional)
3045             Вызывает ParentWidget->Modify()
3050           Если (OriginalBP && OriginalBP != BP)
3052             Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(OriginalBP)
3055         Иначе
3055           Если (!bIsPreview)
3057             Вызывает Widget->SetFlags(RF_Transactional)
3058             Вызывает Widget->Modify()
3060             Вызывает ParentWidget->SetFlags(RF_Transactional)
3061             Вызывает ParentWidget->Modify()
3064         Объявляет — FVector2D ScreenSpacePosition = DragDropEvent.GetScreenSpacePosition();
3066         Объявляет — const UWidgetDesignerSettings* DesignerSettings = GetDefault<UWidgetDesignerSettings>();
3067         Объявляет — bool bGridSnapX, bGridSnapY;
3068         Записывает в bGridSnapX значение bGridSnapY = DesignerSettings->GridSnapEnabled
3072         Объявляет — const bool bLockToAxis = FSlateApplication::Get().GetModifierKeys().IsShiftDown() && DraggedWidget.bStayingInParent;
3076         Если (bLockToAxis)
3079           Объявляет — FVector2D DragDelta = ScreenSpacePosition - DraggingStartPositionScreenSpace;
3080           Если (FMath::Abs(DragDelta.X) > FMath::Abs(DragDelta.Y))
3083             Записывает в ScreenSpacePosition.Y значение DraggingStartPositionScreenSpace.Y
3084             Записывает в bGridSnapY значение false
3086           Иначе
3089             Записывает в ScreenSpacePosition.X значение DraggingStartPositionScreenSpace.X
3090             Записывает в bGridSnapX значение false
3093         Объявляет — FVector2D LocalPosition = WidgetUnderCursorGeometry.AbsoluteToLocal(ScreenSpacePosition);
3094         Объявляет — UPanelSlot* Slot = nullptr;
3098         Если (bAnyWidgetChangingParent || bIsChangingParent)
3101           Если (bIsChangingParent)
3103             Записывает в Slot значение NewParent->AddChild(Widget)
3105           Иначе
3105             Если (UPanelWidget* ParentWidgetAsPanel = Cast<UPanelWidget>(ParentWidget))
3107               Записывает в Slot значение ParentWidgetAsPanel->InsertChildAt(ParentWidgetAsPanel->GetChildIndex(Widget), Widget)
3110         Иначе
3112           Если (UPanelWidget* ParentWidgetAsPanel = Cast<UPanelWidget>(ParentWidget))
3114             Записывает в Slot значение Widget->Slot
3117             Если (Slot == nullptr)
3119               Записывает в Slot значение ParentWidgetAsPanel->AddChild(Widget)
3124         Если (Slot != nullptr)
3126           Вызывает FWidgetBlueprintEditorUtils::ImportPropertiesFromText(Slot, DraggedWidget.ExportedSlotProperties)
3128           Объявляет — bool HasChangedLayout = false;
3134           Если (UCanvasPanelSlot* CanvasSlot = Cast<UCanvasPanelSlot>(Slot))
3136             Если (bIsPreview)
3138               Если (TSharedPtr<SWidget> CachedWidget = Widget->GetCachedWrappedWidget())
3140                 Вызывает CanvasSlot->SaveBaseLayout()
3142                 Объявляет — FArrangedWidget ArrangedWidget(SNullWidget::NullWidget, FGeometry());
3144                 Вызывает FDesignTimeUtils::GetArrangedWidget(CachedWidget.ToSharedRef(), ArrangedWidget)
3145                 Объявляет — FVector2D Offset = DraggedWidget.DraggedOffset * ArrangedWidget.Geometry.GetLocalSize();
3147                 Объявляет — FVector2D NewPosition;
3148                 Если (bAnyWidgetChangingParent || bIsChangingParent)
3150                   Записывает в NewPosition значение LocalPosition - Offset
3152                 Иначе
3154                   Записывает в NewPosition значение LocalPosition - DragDropEvent.GetCursorDelta() - Offset
3158                 Если (bGridSnapX)
3160                   Записывает в NewPosition.X значение ((int32)NewPosition.X) - (((int32)NewPosition.X) % DesignerSettings->GridSnapSize)
3162                 Если (bGridSnapY)
3164                   Записывает в NewPosition.Y значение ((int32)NewPosition.Y) - (((int32)NewPosition.Y) % DesignerSettings->GridSnapSize)
3166                 Вызывает CanvasSlot->SetDesiredPosition(NewPosition)
3168                 Вызывает CanvasSlot->RebaseLayout()
3169                 Записывает в HasChangedLayout значение true
3173           Иначе
3175             Объявляет — const TOptional<int32> XGridSnapSize = bGridSnapX ? TOptional<int32>(DesignerSettings->GridSnapSize) : TOptional<int32>();
3176             Объявляет — const TOptional<int32> YGridSnapSize = bGridSnapY ? TOptional<int32>(DesignerSettings->GridSnapSize) : TOptional<int32>();
3177             Записывает в HasChangedLayout значение Slot->DragDropPreviewByDesigner(LocalPosition, XGridSnapSize, YGridSnapSize)
3181           Если (HasChangedLayout)
3183             Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(Slot, DraggedWidget.ExportedSlotProperties)
3186           Объявляет — FDropPreview DropPreview;
3187           Записывает в DropPreview.Widget значение Widget
3188           Записывает в DropPreview.Parent значение NewParent
3189           Вызывает DropPreviews.Add(DropPreview)
3191         Иначе
3193           Вызывает SelectedDragDropOp->SetCursorOverride(EMouseCursor::SlashedCircle)
3200     Иначе
3202       Вызывает SelectedDragDropOp->SetCursorOverride(EMouseCursor::SlashedCircle)
3206   Если (bIsPreview || !bWidgetMoved)
3208     Вызывает DragAndDropTransaction.Cancel()
3213 Если (DropPreviews.Num() == 0)
3215   Вызывает DragOperation->SetCursorOverride(EMouseCursor::SlashedCircle)
```

<a id="sym-1109496"></a>

## SDesignerView::OnDrop

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3219 · function

```
FReply SDesignerView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3219–3283

```
3221 Вызывает SDesignSurface::OnDrop(MyGeometry, DragDropEvent)
3223 Записывает в bMovingExistingWidget значение false
3224 Объявляет — const bool bIsPreview = false;
3225 Объявляет — bool bFoundChangingParent = false;
3226 Объявляет — TSharedPtr<FSelectedWidgetDragDropOp> SelectedDragDropOp = DragDropEvent.GetOperationAs<FSelectedWidgetDragDropOp>();
3228 Если (SelectedDragDropOp.IsValid())
3230   Перебор — for (const auto& DraggedWidget : SelectedDragDropOp->DraggedWidgets)
3232     Если (!DraggedWidget.bStayingInParent)
3234       Записывает в bFoundChangingParent значение true
3235       Выходит из ближайшего цикла или switch — break;
3238   Если (bFoundChangingParent)
3240     Вызывает ClearDropPreviews()
3241     Вызывает ProcessDropAndAddWidget(MyGeometry, DragDropEvent, bIsPreview)
3243   Иначе
3245     Вызывает MoveWidgets(MyGeometry, DragDropEvent, bIsPreview, nullptr, false)
3248 Иначе
3250   Записывает в bFoundChangingParent значение true
3251   Вызывает ClearDropPreviews()
3252   Вызывает ProcessDropAndAddWidget(MyGeometry, DragDropEvent, bIsPreview)
3255 Если (DropPreviews.Num() > 0)
3257   Объявляет — UWidgetBlueprint* BP = GetBlueprint();
3258   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
3260   Объявляет — TSet<FWidgetReference> SelectedTemplates;
3261   Перебор — for (const auto& DropPreview : DropPreviews)
3263     Вызывает SelectedTemplates.Add(BlueprintEditor.Pin()->GetReferenceFromTemplate(DropPreview.Widget))
3266   Вызывает BlueprintEditor.Pin()->SelectWidgets(SelectedTemplates, false)
3268   Вызывает CreateExtensionWidgetsForSelection()
3270   Вызывает DropPreviews.Empty()
3271   Возвращает FReply::Handled().SetUserFocus(SharedThis(this))
3273 Иначе
3273   Если (SelectedDragDropOp.IsValid())
3277     Если (SelectedDragDropOp->DraggedWidgets.Num() > 0)
3279       Вызывает BlueprintEditor.Pin().Get()->RefreshPreview()
3282 Возвращает FReply::Unhandled()
```

<a id="sym-1109497"></a>

## SDesignerView::GetResolutionText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3285 · function

```
FText SDesignerView::GetResolutionText(int32 Width,int32 Height,const FString & AspectRatio) const
```

AST · строки 3285–3293

```
3287 Объявляет — FFormatNamedArguments Args;
3288 Вызывает Args.Add(TEXT("Width"), FText::AsNumber(Width, &FNumberFormattingOptions::DefaultNoGrouping()))
3289 Вызывает Args.Add(TEXT("Height"), FText::AsNumber(Height, &FNumberFormattingOptions::DefaultNoGrouping()))
3290 Вызывает Args.Add(TEXT("AspectRatio"), FText::FromString(AspectRatio))
3292 Возвращает FText::Format(LOCTEXT("CommonResolutionFormat", "{Width} x {Height} ({AspectRatio})"), Args)
```

<a id="sym-1109498"></a>

## SDesignerView::GetCurrentResolutionText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3295 · function

```
FText SDesignerView::GetCurrentResolutionText() const
```

Возвращает результат GetResolutionText с аргументами PreviewWidth, PreviewHeight, PreviewAspectRatio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3295–3298

```
3297 Возвращает GetResolutionText(PreviewWidth, PreviewHeight, PreviewAspectRatio)
```

<a id="sym-1109499"></a>

## SDesignerView::GetCurrentDPIScaleText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3300 · function

```
FText SDesignerView::GetCurrentDPIScaleText() const
```

AST · строки 3300–3320

```
3302 Объявляет — FNumberFormattingOptions Options = FNumberFormattingOptions::DefaultNoGrouping();
3303 Записывает в Options.MinimumIntegralDigits значение 1
3304 Записывает в Options.MaximumFractionalDigits значение 2
3305 Записывает в Options.MinimumFractionalDigits значение 1
3307 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
3308 Если (UISettings->UIScaleRule == EUIScalingRule::Custom)
3310   Объявляет — UClass* CustomScalingRuleClassInstance = UISettings->CustomScalingRuleClass.TryLoadClass<UDPICustomScalingRule>();
3312   Если (CustomScalingRuleClassInstance == nullptr)
3314     Возвращает LOCTEXT("NoCustomRuleWarning", "Warning: Using Custom DPI Rule with no rules class set. Set a class in User Interface Project Settings. ")
3318 Объявляет — FText DPIString = FText::AsNumber(GetPreviewDPIScale(), &Options);
3319 Возвращает FText::Format(LOCTEXT("CurrentDPIScaleFormat", "DPI Scale {0}"), DPIString)
```

<a id="sym-1109500"></a>

## SDesignerView::GetCurrentDPIScaleColor

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3322 · function

```
FSlateColor SDesignerView::GetCurrentDPIScaleColor() const
```

AST · строки 3322–3336

```
3324 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
3325 Если (UISettings->UIScaleRule == EUIScalingRule::Custom)
3327   Объявляет — UClass* CustomScalingRuleClassInstance = UISettings->CustomScalingRuleClass.TryLoadClass<UDPICustomScalingRule>();
3329   Если (CustomScalingRuleClassInstance == nullptr)
3331     Возвращает FSlateColor(FLinearColor::Yellow)
3335 Возвращает FSlateColor(FLinearColor(1, 1, 1, 0.25f))
```

<a id="sym-1109501"></a>

## SDesignerView::GetCurrentScaleFactorText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3338 · function

```
FText SDesignerView::GetCurrentScaleFactorText() const
```

AST · строки 3338–3347

```
3340 Объявляет — FNumberFormattingOptions Options = FNumberFormattingOptions::DefaultNoGrouping();
3341 Записывает в Options.MinimumIntegralDigits значение 1
3342 Записывает в Options.MaximumFractionalDigits значение 2
3343 Записывает в Options.MinimumFractionalDigits значение 1
3345 Объявляет — FText DPIString = FText::AsNumber(ScaleFactor, &Options);
3346 Возвращает FText::Format(LOCTEXT("CurrentContentScale", "Device Content Scale {0}"), DPIString)
```

<a id="sym-1109502"></a>

## SDesignerView::GetCurrentSafeZoneText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3349 · function

```
FText SDesignerView::GetCurrentSafeZoneText() const
```

AST · строки 3349–3361

```
3351 Если (PreviewOverrideName.IsEmpty())
3353   Объявляет — float SafeZone = FDisplayMetrics::GetDebugTitleSafeZoneRatio();
3354   Если (FMath::IsNearlyEqual(SafeZone, 1.0f))
3356     Возвращает LOCTEXT("NoSafeZoneSet", "No Device Safe Zone Set")
3358   Возвращает FText::Format(LOCTEXT("UniformSafeZone", "Uniform Safe Zone: {0}"), FText::AsNumber(SafeZone))
3360 Возвращает FText::FromString(PreviewOverrideName)
```

<a id="sym-1109503"></a>

## SDesignerView::GetResolutionTextColorAndOpacity

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3363 · function

```
FSlateColor SDesignerView::GetResolutionTextColorAndOpacity() const
```

AST · строки 3363–3366

```
3365 Возвращает FLinearColor(1, 1, 1, 1.25f - ResolutionTextFade.GetLerp())
```

<a id="sym-1109504"></a>

## SDesignerView::GetResolutionTextVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3368 · function

```
EVisibility SDesignerView::GetResolutionTextVisibility() const
```

AST · строки 3368–3384

```
3371 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3373   Объявляет — const bool bScreenlessSizing = DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Custom || DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Desired;
3377   Если ( bScreenlessSizing )
3379     Возвращает EVisibility::Collapsed
3383 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-1109505"></a>

## SDesignerView::GetDesignerOutlineVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3386 · function

```
EVisibility SDesignerView::GetDesignerOutlineVisibility() const
```

AST · строки 3386–3409

```
3388 Если ( GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr )
3390   Возвращает EVisibility::HitTestInvisible
3393 Объявляет — TSharedPtr<ISequencer> Sequencer = BlueprintEditor.Pin()->GetSequencer();
3394 Если ( Sequencer.IsValid() && Sequencer->GetAutoChangeMode() != EAutoChangeMode::None )
3396   Возвращает EVisibility::HitTestInvisible
3399 Если ( Sequencer.IsValid() )
3401   Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(Sequencer->GetFocusedMovieSceneSequence());
3402   Если ( WidgetAnimation != UWidgetAnimation::GetNullAnimation() )
3404     Возвращает EVisibility::HitTestInvisible
3408 Возвращает EVisibility::Hidden
```

<a id="sym-1109506"></a>

## SDesignerView::GetDesignerOutlineColor

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3411 · function

```
FSlateColor SDesignerView::GetDesignerOutlineColor() const
```

AST · строки 3411–3437

```
3413 Если ( GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr )
3415   Объявляет — FLinearColor SimulatingIndicatorColor = FLinearColor(0.863f, 0.407f, 0.0f);
3416   Возвращает SimulatingIndicatorColor
3419 Объявляет — TSharedPtr<ISequencer> Sequencer = BlueprintEditor.Pin()->GetSequencer();
3420 Если ( Sequencer.IsValid() && Sequencer->GetAutoChangeMode() != EAutoChangeMode::None )
3422   Объявляет — FLinearColor AnimRecordingIndicatorColor = FLinearColor::FromSRGBColor(FColor(251, 37, 0));
3423   Возвращает AnimRecordingIndicatorColor
3426 Если ( Sequencer.IsValid() )
3428   Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(Sequencer->GetFocusedMovieSceneSequence());
3429   Если ( WidgetAnimation != UWidgetAnimation::GetNullAnimation() )
3431     Объявляет — FLinearColor AnimSelectedIndicatorColor = FLinearColor::FromSRGBColor(FColor(0, 67, 240));
3432     Возвращает AnimSelectedIndicatorColor
3436 Возвращает FLinearColor::Transparent
```

<a id="sym-1109507"></a>

## SDesignerView::GetDesignerOutlineText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3439 · function

```
FText SDesignerView::GetDesignerOutlineText() const
```

AST · строки 3439–3464

```
3441 Если ( GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr )
3443   Возвращает LOCTEXT("SIMULATING", "SIMULATING")
3446 Объявляет — TSharedPtr<ISequencer> Sequencer = BlueprintEditor.Pin()->GetSequencer();
3447 Если ( Sequencer.IsValid() && Sequencer->GetAutoChangeMode() != EAutoChangeMode::None )
3449   Возвращает LOCTEXT("RECORDING", "RECORDING")
3452 Если ( Sequencer.IsValid() )
3454   Объявляет — UWidgetAnimation* WidgetAnimation = Cast<UWidgetAnimation>(Sequencer->GetFocusedMovieSceneSequence());
3455   Если ( WidgetAnimation != UWidgetAnimation::GetNullAnimation() )
3457     Объявляет — FFormatNamedArguments Args;
3458     Вызывает Args.Add(TEXT("Name"), FText::FromString(WidgetAnimation->GetDisplayLabel()))
3459     Возвращает FText::Format(LOCTEXT("SELECTED", "SELECTED: {Name}"), Args)
3463 Возвращает FText::GetEmpty()
```

<a id="sym-1109508"></a>

## SDesignerView::GetCursorPositionText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3466 · function

```
FText SDesignerView::GetCursorPositionText() const
```

AST · строки 3466–3476

```
3468 Если (const FArrangedWidget* CachedPreviewSurface = CachedWidgetGeometry.Find(PreviewSurface.ToSharedRef()))
3470   Объявляет — const FGeometry& RootGeometry = CachedPreviewSurface->Geometry;
3471   Объявляет — const FVector2D CursorPos = RootGeometry.AbsoluteToLocal(FSlateApplication::Get().GetCursorPos()) / GetPreviewDPIScale();
3473   Возвращает FText::Format(LOCTEXT("CursorPositionFormat", "{0} x {1}"), FText::AsNumber(FMath::RoundToInt(CursorPos.X)), FText::AsNumber(FMath::RoundToInt(CursorPos.Y)))
3475 Возвращает FText()
```

<a id="sym-1109509"></a>

## SDesignerView::GetCursorPositionTextVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3478 · function

```
EVisibility SDesignerView::GetCursorPositionTextVisibility() const
```

AST · строки 3478–3481

```
3480 Возвращает IsHovered() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1109510"></a>

## SDesignerView::GetSelectedWidgetDimensionsText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3483 · function

```
FText SDesignerView::GetSelectedWidgetDimensionsText() const
```

AST · строки 3483–3506

```
3485 Объявляет — const FWidgetReference SelectedWidget = GetSelectedWidget();
3486 Если ( SelectedWidget.IsValid() )
3488   Объявляет — const UWidget* WidgetPreview = SelectedWidget.GetPreview();
3489   Объявляет — const FVector2D& Size = WidgetPreview->GetCachedGeometry().GetLocalSize();
3491   Объявляет — FNumberFormattingOptions FmtOptions;
3492   Вызывает FmtOptions.SetMaximumFractionalDigits(2)
3493   Объявляет — const FText ScaleFactorText = FText::Format( LOCTEXT("SelectionDimensionsScaleFormat", "(Render Scale: {0} x {1})"), FText::AsNumber(WidgetPreview->GetRenderTransform().Scale.X, &FmtOptions), FText::AsNumber(WidgetPreview->GetRenderTransform().Scale.Y, &FmtOptions));
3498   Объявляет — bool bShowScaleFactor = !FMath::IsNearlyEqual(WidgetPreview->GetRenderTransform().Scale.X, 1.f) || !FMath::IsNearlyEqual(WidgetPreview->GetRenderTransform().Scale.Y, 1.f);
3499   Возвращает FText::Format( LOCTEXT("SelectionDimensionsFormat", "Selection: {0} x {1} {2}"), FText::AsNumber(Size.X, &FmtOptions), FText::AsNumber(Size.Y, &FmtOptions), bShowScaleFactor ? ScaleFactorText : FText())
3505 Возвращает FText()
```

<a id="sym-1109511"></a>

## SDesignerView::GetSelectedWidgetDimensionsVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3508 · function

```
EVisibility SDesignerView::GetSelectedWidgetDimensionsVisibility() const
```

AST · строки 3508–3512

```
3510 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = BlueprintEditor.Pin()->GetSelectedWidgets();
3511 Возвращает SelectedWidgets.Num() == 1 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1109512"></a>

## SDesignerView::HandleDPISettingsClicked

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3514 · function

```
FReply SDesignerView::HandleDPISettingsClicked()
```

AST · строки 3514–3519

```
3516 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Engine", "UI")
3518 Возвращает FReply::Handled()
```

<a id="sym-1109513"></a>

## SDesignerView::HandleOnCommonResolutionSelected

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3521 · function

```
void SDesignerView::HandleOnCommonResolutionSelected(const FPlayScreenResolution InResolution)
```

AST · строки 3521–3596

```
3523 Записывает в bSafeZoneFlipped значение false
3524 Записывает в bCanPreviewSwapAspectRatio значение InResolution.bCanSwapAspectRatio
3525 Записывает в WidthReadFromSettings значение InResolution.Width
3526 Записывает в HeightReadFromSettings значение InResolution.Height
3528 Если (bCanPreviewSwapAspectRatio && (bPreviewIsPortrait != (InResolution.Width < InResolution.Height)))
3530   Записывает в PreviewWidth значение InResolution.LogicalHeight
3531   Записывает в PreviewHeight значение InResolution.LogicalWidth
3533 Иначе
3535   Записывает в PreviewWidth значение InResolution.LogicalWidth
3536   Записывает в PreviewHeight значение InResolution.LogicalHeight
3538 Записывает в bPreviewIsPortrait значение PreviewWidth < PreviewHeight
3539 Записывает в PreviewAspectRatio значение InResolution.AspectRatio
3541 Записывает в PreviewOverrideName значение InResolution.ProfileName
3543 Записывает в ScaleFactor значение InResolution.ScaleFactor
3545 Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewWidth"), PreviewWidth, GEditorPerProjectIni)
3546 Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewHeight"), PreviewHeight, GEditorPerProjectIni)
3547 Вызывает GConfig->SetString(*ConfigSectionName, TEXT("PreviewAspectRatio"), *PreviewAspectRatio, GEditorPerProjectIni)
3548 Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bIsInPortraitMode"), bPreviewIsPortrait, GEditorPerProjectIni)
3549 Вызывает GConfig->SetString(*ConfigSectionName, TEXT("ProfileName"), *PreviewOverrideName, GEditorPerProjectIni)
3550 Вызывает GConfig->SetFloat(*ConfigSectionName, TEXT("ScaleFactor"), ScaleFactor, GEditorPerProjectIni)
3551 Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCanPreviewSwapAspectRatio"), bCanPreviewSwapAspectRatio, GEditorPerProjectIni)
3552 Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCommonResolutionSelected"), true, GEditorPerProjectIni)
3553 Если (!PreviewOverrideName.IsEmpty())
3555   Объявляет — ULevelEditorPlaySettings* PlayInSettings = GetMutableDefault<ULevelEditorPlaySettings>();
3556   Записывает в DesignerSafeZoneOverride значение PlayInSettings->CalculateCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
3558 Иначе
3560   Вызывает FSlateApplication::Get().ResetCustomSafeZone()
3561   Вызывает FSlateApplication::Get().GetSafeZoneSize(DesignerSafeZoneOverride, FVector2D(PreviewWidth, PreviewHeight))
3563 Объявляет — FMargin SafeZoneRatio = DesignerSafeZoneOverride;
3564 Обновляет SafeZoneRatio.Left операцией /= с (PreviewWidth / 2.0f)
3565 Обновляет SafeZoneRatio.Right операцией /= с (PreviewWidth / 2.0f)
3566 Обновляет SafeZoneRatio.Bottom операцией /= с (PreviewHeight / 2.0f)
3567 Обновляет SafeZoneRatio.Top операцией /= с (PreviewHeight / 2.0f)
3568 Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.Broadcast(SafeZoneRatio, true)
3570 Если (UUserWidget* DefaultWidget = GetDefaultWidget())
3575   Если (DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Custom)
3577     Записывает в DefaultWidget->DesignSizeMode значение EDesignPreviewSizeMode::CustomOnScreen
3579   Иначе
3579     Если (DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Desired)
3581       Записывает в DefaultWidget->DesignSizeMode значение EDesignPreviewSizeMode::DesiredOnScreen
3584   Вызывает MarkDesignModifed(/*bRequiresRecompile*/ false)
3590 Если (TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin())
3592   Вызывает Editor->RefreshPreview()
3595 Вызывает ResolutionTextFade.Play(this->AsShared())
```

<a id="sym-1109514"></a>

## SDesignerView::HandleIsCommonResolutionSelected

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3598 · function

```
bool SDesignerView::HandleIsCommonResolutionSelected(const FPlayScreenResolution InResolution) const
```

AST · строки 3598–3630

```
3601 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3603   Если ( DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Custom || DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Desired )
3605     Возвращает false
3609 Объявляет — int32 TestHeight = InResolution.Height;
3610 Объявляет — int32 TestWidth = InResolution.Width;
3613 Если ((InResolution.bCanSwapAspectRatio) && (PreviewWidth > PreviewHeight))
3615   Записывает в TestHeight значение InResolution.Width
3616   Записывает в TestWidth значение InResolution.Height
3620 Объявляет — const bool bSizeMatches = (((TestWidth == WidthReadFromSettings) && (TestHeight == HeightReadFromSettings)) || (((bCanPreviewSwapAspectRatio && (PreviewWidth > PreviewHeight)) || InResolution.bCanSwapAspectRatio) && (TestHeight == WidthReadFromSettings) && (TestWidth == HeightReadFromSettings)));
3623 Если (!PreviewOverrideName.IsEmpty() || !InResolution.ProfileName.IsEmpty())
3626   Возвращает InResolution.ProfileName.Equals(PreviewOverrideName) && bSizeMatches
3629 Возвращает bSizeMatches
```

<a id="sym-1109515"></a>

## SDesignerView::GetResolutionMenuAction

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3632 · function

```
FUIAction SDesignerView::GetResolutionMenuAction(const FPlayScreenResolution & ScreenResolution)
```

AST · строки 3632–3637

```
3634 Объявляет — FExecuteAction OnResolutionSelected = FExecuteAction::CreateRaw( this, &SDesignerView::HandleOnCommonResolutionSelected, ScreenResolution );
3635 Объявляет — FIsActionChecked OnIsResolutionSelected = FIsActionChecked::CreateRaw( this, &SDesignerView::HandleIsCommonResolutionSelected, ScreenResolution );
3636 Возвращает FUIAction( OnResolutionSelected, FCanExecuteAction(), OnIsResolutionSelected )
```

<a id="sym-1109516"></a>

## SDesignerView::GetCustomResolutionWidth

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3639 · function

```
TOptional<int32> SDesignerView::GetCustomResolutionWidth() const
```

AST · строки 3639–3647

```
3641 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3643   Возвращает FMath::TruncToInt32(DefaultWidget->DesignTimeSize.X)
3646 Возвращает 1
```

<a id="sym-1109517"></a>

## SDesignerView::GetCustomResolutionHeight

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3649 · function

```
TOptional<int32> SDesignerView::GetCustomResolutionHeight() const
```

AST · строки 3649–3657

```
3651 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3653   Возвращает FMath::TruncToInt32(DefaultWidget->DesignTimeSize.Y)
3656 Возвращает 1
```

<a id="sym-1109518"></a>

## SDesignerView::OnCustomResolutionWidthChanged

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3659 · function

```
void SDesignerView::OnCustomResolutionWidthChanged(int32 InValue)
```

AST · строки 3659–3666

```
3661 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3663   Записывает в DefaultWidget->DesignTimeSize.X значение InValue
3664   Вызывает MarkDesignModifed(/*bRequiresRecompile*/ false)
```

<a id="sym-1109519"></a>

## SDesignerView::OnCustomResolutionHeightChanged

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3668 · function

```
void SDesignerView::OnCustomResolutionHeightChanged(int32 InValue)
```

AST · строки 3668–3675

```
3670 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3672   Записывает в DefaultWidget->DesignTimeSize.Y значение InValue
3673   Вызывает MarkDesignModifed(/*bRequiresRecompile*/ false)
```

<a id="sym-1109520"></a>

## SDesignerView::GetCustomResolutionEntryVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3677 · function

```
EVisibility SDesignerView::GetCustomResolutionEntryVisibility() const
```

AST · строки 3677–3689

```
3679 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3681   Объявляет — const bool bCustomSizing = DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::Custom || DefaultWidget->DesignSizeMode == EDesignPreviewSizeMode::CustomOnScreen;
3685   Возвращает bCustomSizing ? EVisibility::Visible : EVisibility::Collapsed
3688 Возвращает EVisibility::Collapsed
```

<a id="sym-1109521"></a>

## SDesignerView::GetDefaultWidget

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3691 · function

```
UUserWidget * SDesignerView::GetDefaultWidget() const
```

AST · строки 3691–3700

```
3693 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
3694 Если (UUserWidget* Default = BPEd->GetWidgetBlueprintObj()->GeneratedClass->GetDefaultObject<UUserWidget>())
3696   Возвращает Default
3699 Возвращает nullptr
```

<a id="sym-1109522"></a>

## SDesignerView::GetResolutionsMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3702 · function

```
TSharedRef<SWidget> SDesignerView::GetResolutionsMenu()
```

AST · строки 3702–3708

```
3704 Объявляет — UCommonResolutionMenuContext* CommonResolutionMenuContext = NewObject<UCommonResolutionMenuContext>();
3705 Записывает в CommonResolutionMenuContext->GetUIActionFromLevelPlaySettings значение UCommonResolutionMenuContext::FGetUIActionFromLevelPlaySettings::CreateRaw(this, &SDesignerView::GetResolutionMenuAction)
3707 Возвращает UToolMenus::Get()->GenerateWidget(ULevelEditorPlaySettings::GetCommonResolutionsMenuName(), CommonResolutionMenuContext)
```

<a id="sym-1109523"></a>

## SDesignerView::GetScreenSizingFillMenu

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3710 · function

```
TSharedRef<SWidget> SDesignerView::GetScreenSizingFillMenu()
```

AST · строки 3710–3721

```
3712 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
3714 Вызывает CreateScreenFillEntry(MenuBuilder, EDesignPreviewSizeMode::FillScreen)
3715 Вызывает CreateScreenFillEntry(MenuBuilder, EDesignPreviewSizeMode::Custom)
3716 Вызывает CreateScreenFillEntry(MenuBuilder, EDesignPreviewSizeMode::CustomOnScreen)
3717 Вызывает CreateScreenFillEntry(MenuBuilder, EDesignPreviewSizeMode::Desired)
3718 Вызывает CreateScreenFillEntry(MenuBuilder, EDesignPreviewSizeMode::DesiredOnScreen)
3720 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1109524"></a>

## SDesignerView::CreateScreenFillEntry

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3723 · function

```
void SDesignerView::CreateScreenFillEntry(FMenuBuilder & MenuBuilder,EDesignPreviewSizeMode SizeMode)
```

AST · строки 3723–3735

```
3725 Объявляет — const static UEnum* PreviewSizeEnum = StaticEnum<EDesignPreviewSizeMode>();
3728 Объявляет — FUIAction DesiredSizeAction( FExecuteAction::CreateRaw(this, &SDesignerView::OnScreenFillRuleSelected, SizeMode), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SDesignerView::GetIsScreenFillRuleSelected, SizeMode));
3733 Объявляет — FText EntryText = PreviewSizeEnum->GetDisplayNameTextByValue((int64)SizeMode);
3734 Вызывает MenuBuilder.AddMenuEntry(EntryText, FText::GetEmpty(), FSlateIcon(), DesiredSizeAction, NAME_None, EUserInterfaceActionType::Check)
```

<a id="sym-1109525"></a>

## SDesignerView::GetScreenSizingFillText

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3737 · function

```
FText SDesignerView::GetScreenSizingFillText() const
```

AST · строки 3737–3747

```
3739 Объявляет — const static UEnum* PreviewSizeEnum = StaticEnum<EDesignPreviewSizeMode>();
3741 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3743   Возвращает PreviewSizeEnum->GetDisplayNameTextByValue((int64)DefaultWidget->DesignSizeMode)
3746 Возвращает FText::GetEmpty()
```

<a id="sym-1109526"></a>

## SDesignerView::GetIsScreenFillRuleSelected

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3749 · function

```
bool SDesignerView::GetIsScreenFillRuleSelected(EDesignPreviewSizeMode SizeMode) const
```

AST · строки 3749–3757

```
3751 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3753   Возвращает DefaultWidget->DesignSizeMode == SizeMode
3756 Возвращает false
```

<a id="sym-1109527"></a>

## SDesignerView::OnScreenFillRuleSelected

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3759 · function

```
void SDesignerView::OnScreenFillRuleSelected(EDesignPreviewSizeMode SizeMode)
```

AST · строки 3759–3766

```
3761 Если ( UUserWidget* DefaultWidget = GetDefaultWidget() )
3763   Записывает в DefaultWidget->DesignSizeMode значение SizeMode
3764   Вызывает MarkDesignModifed(/*bRequiresRecompile*/ false)
```

<a id="sym-1109528"></a>

## SDesignerView::GetAspectRatioSwitchImage

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3768 · function

```
const FSlateBrush * SDesignerView::GetAspectRatioSwitchImage() const
```

AST · строки 3768–3775

```
3770 Если (PreviewHeight > PreviewWidth)
3772   Возвращает FAppStyle::Get().GetBrush("UMGEditor.OrientPortrait")
3774 Возвращает FAppStyle::Get().GetBrush("UMGEditor.OrientLandscape")
```

<a id="sym-1109529"></a>

## SDesignerView::GetAspectRatioSwitchEnabled

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3777 · function

```
bool SDesignerView::GetAspectRatioSwitchEnabled() const
```

AST · строки 3777–3780

```
3779 Возвращает bCanPreviewSwapAspectRatio
```

<a id="sym-1109530"></a>

## SDesignerView::GetFlipDeviceEnabled

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3782 · function

```
bool SDesignerView::GetFlipDeviceEnabled() const
```

AST · строки 3782–3785

```
3784 Возвращает PreviewWidth > PreviewHeight && !PreviewOverrideName.IsEmpty()
```

<a id="sym-1109531"></a>

## SDesignerView::BeginTransaction

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3787 · function

```
void SDesignerView::BeginTransaction(const FText & SessionName)
```

AST · строки 3787–3802

```
3789 Если ( ScopedTransaction == nullptr )
3791   Записывает в ScopedTransaction значение new FScopedTransaction(SessionName)
3793   Перебор — for ( const FWidgetReference& SelectedWidget : GetSelectedWidgets() )
3795     Если ( SelectedWidget.IsValid() )
3797       Вызывает SelectedWidget.GetPreview()->Modify()
3798       Вызывает SelectedWidget.GetTemplate()->Modify()
```

<a id="sym-1109532"></a>

## SDesignerView::InTransaction

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3804 · function

```
bool SDesignerView::InTransaction() const
```

Результат определяет оператор != для левого операнда ScopedTransaction и правого операнда nullptr.

AST · строки 3804–3807

```
3806 Возвращает ScopedTransaction != nullptr
```

<a id="sym-1109533"></a>

## SDesignerView::EndTransaction

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3809 · function

```
void SDesignerView::EndTransaction(bool bCancel)
```

AST · строки 3809–3821

```
3811 Если ( ScopedTransaction != nullptr )
3813   Если ( bCancel )
3815     Вызывает ScopedTransaction->Cancel()
3818   Операция — delete ScopedTransaction
3819   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-1109534"></a>

## SDesignerView::HandleZoomToFitClicked

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3823 · function

```
FReply SDesignerView::HandleZoomToFitClicked()
```

AST · строки 3823–3827

```
3825 Вызывает ZoomToFit(/*bInstantZoom*/ false)
3826 Возвращает FReply::Handled()
```

<a id="sym-1109535"></a>

## SDesignerView::HandleSwapAspectRatioClicked

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3829 · function

```
FReply SDesignerView::HandleSwapAspectRatioClicked()
```

AST · строки 3829–3895

```
3831 Записывает в bSafeZoneFlipped значение false
3833 Если ((WidthReadFromSettings < HeightReadFromSettings) == (PreviewWidth < PreviewHeight))
3835   Записывает в PreviewHeight значение WidthReadFromSettings
3836   Записывает в PreviewWidth значение HeightReadFromSettings
3838 Иначе
3840   Записывает в PreviewHeight значение HeightReadFromSettings
3841   Записывает в PreviewWidth значение WidthReadFromSettings
3844 Объявляет — ULevelEditorPlaySettings* PlayInSettings = GetMutableDefault<ULevelEditorPlaySettings>();
3845 Объявляет — const UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(PreviewOverrideName, false);
3848 Если (DeviceProfile)
3850   Объявляет — float TempScaleFactor = 1.0f;
3851   Вызывает PlayInSettings->RescaleForMobilePreview(DeviceProfile, PreviewWidth, PreviewHeight, TempScaleFactor)
3854 Записывает в bPreviewIsPortrait значение (PreviewHeight > PreviewWidth)
3855 Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewWidth"), PreviewWidth, GEditorPerProjectIni)
3856 Вызывает GConfig->SetInt(*ConfigSectionName, TEXT("PreviewHeight"), PreviewHeight, GEditorPerProjectIni)
3857 Вызывает GConfig->SetString(*ConfigSectionName, TEXT("PreviewAspectRatio"), *PreviewAspectRatio, GEditorPerProjectIni)
3858 Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bIsInPortraitMode"), bPreviewIsPortrait, GEditorPerProjectIni)
3859 Вызывает GConfig->SetString(*ConfigSectionName, TEXT("ProfileName"), *PreviewOverrideName, GEditorPerProjectIni)
3860 Вызывает GConfig->SetFloat(*ConfigSectionName, TEXT("ScaleFactor"), ScaleFactor, GEditorPerProjectIni)
3861 Вызывает GConfig->SetBool(*ConfigSectionName, TEXT("bCanPreviewSwapAspectRatio"), bCanPreviewSwapAspectRatio, GEditorPerProjectIni)
3863 Если (!PreviewOverrideName.IsEmpty())
3865   Записывает в DesignerSafeZoneOverride значение PlayInSettings->CalculateCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
3867 Иначе
3869   Вызывает FSlateApplication::Get().ResetCustomSafeZone()
3870   Вызывает FSlateApplication::Get().GetSafeZoneSize(DesignerSafeZoneOverride, FVector2D(PreviewWidth, PreviewHeight))
3872 Объявляет — FMargin SafeZoneRatio = DesignerSafeZoneOverride;
3873 Обновляет SafeZoneRatio.Left операцией /= с (PreviewWidth / 2.0f)
3874 Обновляет SafeZoneRatio.Right операцией /= с (PreviewWidth / 2.0f)
3875 Обновляет SafeZoneRatio.Bottom операцией /= с (PreviewHeight / 2.0f)
3876 Обновляет SafeZoneRatio.Top операцией /= с (PreviewHeight / 2.0f)
3877 Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.Broadcast(SafeZoneRatio, true)
3879 Если (UUserWidget* DefaultWidget = GetDefaultWidget())
3881   Вызывает MarkDesignModifed(/*bRequiresRecompile*/ false)
3887 Если (TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin())
3889   Вызывает Editor->RefreshPreview()
3892 Вызывает ResolutionTextFade.Play(this->AsShared())
3894 Возвращает FReply::Handled()
```

<a id="sym-1109536"></a>

## SDesignerView::HandleFlipSafeZonesClicked

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3897 · function

```
FReply SDesignerView::HandleFlipSafeZonesClicked()
```

AST · строки 3897–3930

```
3899 Если (!PreviewOverrideName.IsEmpty())
3901   Объявляет — ULevelEditorPlaySettings* PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>();
3902   Если (!bSafeZoneFlipped)
3904     Записывает в DesignerSafeZoneOverride значение PlaySettings->FlipCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
3905     Записывает в bSafeZoneFlipped значение true
3907   Иначе
3909     Записывает в DesignerSafeZoneOverride значение PlaySettings->CalculateCustomUnsafeZones(CustomSafeZoneStarts, CustomSafeZoneDimensions, PreviewOverrideName, FVector2D(PreviewWidth, PreviewHeight))
3910     Записывает в bSafeZoneFlipped значение false
3914 Объявляет — FMargin SafeZoneRatio = DesignerSafeZoneOverride;
3915 Обновляет SafeZoneRatio.Left операцией /= с (PreviewWidth / 2.0f)
3916 Обновляет SafeZoneRatio.Right операцией /= с (PreviewWidth / 2.0f)
3917 Обновляет SafeZoneRatio.Bottom операцией /= с (PreviewHeight / 2.0f)
3918 Обновляет SafeZoneRatio.Top операцией /= с (PreviewHeight / 2.0f)
3919 Вызывает FSlateApplication::Get().OnDebugSafeZoneChanged.Broadcast(SafeZoneRatio, true)
3921 Если (UUserWidget* DefaultWidget = GetDefaultWidget())
3923   Вызывает MarkDesignModifed(/*bRequiresRecompile*/ false)
3925 Вызывает BroadcastDesignerChanged()
3927 Вызывает ResolutionTextFade.Play(this->AsShared())
3929 Возвращает FReply::Handled()
```

<a id="sym-1109537"></a>

## SDesignerView::GetRulerVisibility

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3932 · function

```
EVisibility SDesignerView::GetRulerVisibility() const
```

AST · строки 3932–3935

```
3934 Возвращает EVisibility::Visible
```

<a id="sym-1109538"></a>

## SDesignerView::IsSelectableInSequencer

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3937 · function

```
bool SDesignerView::IsSelectableInSequencer(UWidget * const InWidget) const
```

AST · строки 3937–3953

```
3939 Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
3940 Если (!WidgetBlueprintEditor.IsValid() || WidgetBlueprintEditor->GetCurrentAnimation() == UWidgetAnimation::GetNullAnimation())
3943   Возвращает true
3946 Объявляет — const TSharedPtr<ISequencer>& Sequencer = WidgetBlueprintEditor->GetSequencer();
3947 Если (!Sequencer.IsValid() || !Sequencer->IsViewportSelectionLimited())
3949   Возвращает true
3952 Возвращает Sequencer->IsObjectSelectableInViewport(InWidget)
```

<a id="sym-1109539"></a>

## SDesignerView::OnSelectedAnimationChanged

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3955 · function

```
void SDesignerView::OnSelectedAnimationChanged()
```

AST · строки 3955–3973

```
3957 Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
3958 Если (!WidgetBlueprintEditor.IsValid())
3960   Завершает вызов без значения
3963 Объявляет — const TSharedPtr<ISequencer>& ActiveSequencer = WidgetBlueprintEditor->GetSequencer();
3964 Если (!ActiveSequencer.IsValid())
3966   Завершает вызов без значения
3969 Если (ActiveSequencer->IsViewportSelectionLimited())
3971   Вызывает DeselectNonSequencerWidgets()
```

<a id="sym-1109540"></a>

## SDesignerView::OnSelectionLimitedChanged

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3975 · function

```
void SDesignerView::OnSelectionLimitedChanged(const bool bInEnabled)
```

AST · строки 3975–3981

```
3977 Если (bInEnabled)
3979   Вызывает DeselectNonSequencerWidgets()
```

<a id="sym-1109541"></a>

## SDesignerView::DeselectNonSequencerWidgets

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 3983 · function

```
void SDesignerView::DeselectNonSequencerWidgets()
```

AST · строки 3983–4022

```
3985 Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
3986 Если (!WidgetBlueprintEditor.IsValid())
3988   Завершает вызов без значения
3991 Объявляет — const TSharedPtr<ISequencer>& ActiveSequencer = WidgetBlueprintEditor->GetSequencer();
3992 Если (!ActiveSequencer.IsValid())
3994   Завершает вызов без значения
3997 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = WidgetBlueprintEditor->GetSelectedWidgets();
3998 Если (SelectedWidgets.IsEmpty())
4000   Завершает вызов без значения
4003 Объявляет — TSet<FWidgetReference> NewSelection;
4005 Перебор — for (const FWidgetReference& WidgetReference : SelectedWidgets)
4007   Объявляет — UWidget* const Widget = WidgetReference.GetPreview();
4008   Если (!IsValid(Widget))
4010     Переходит к следующей итерации — continue;
4013   Если (!ActiveSequencer->IsViewportSelectionLimited() || WidgetBlueprintEditor->GetCurrentAnimation() == UWidgetAnimation::GetNullAnimation() || ActiveSequencer->IsObjectSelectableInViewport(Widget))
4017     Вызывает NewSelection.Add(WidgetReference)
4021 Вызывает WidgetBlueprintEditor->SelectWidgets(NewSelection, false)
```

<a id="sym-1109542"></a>

## SDesignerView::ToggleViewportSelectionLimited

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 4024 · function

```
void SDesignerView::ToggleViewportSelectionLimited()
```

AST · строки 4024–4039

```
4026 Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
4027 Если (!WidgetBlueprintEditor.IsValid() || WidgetBlueprintEditor->GetCurrentAnimation() == UWidgetAnimation::GetNullAnimation())
4029   Завершает вызов без значения
4032 Объявляет — const TSharedPtr<ISequencer>& ActiveSequencer = WidgetBlueprintEditor->GetSequencer();
4033 Если (!ActiveSequencer.IsValid())
4035   Завершает вызов без значения
4038 Вызывает ActiveSequencer->SetViewportSelectionLimited(!ActiveSequencer->IsViewportSelectionLimited())
```

<a id="sym-1109543"></a>

## SDesignerView::CanToggleViewportSelectionLimited

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 4041 · function

```
bool SDesignerView::CanToggleViewportSelectionLimited() const
```

AST · строки 4041–4056

```
4043 Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
4044 Если (!WidgetBlueprintEditor.IsValid() || WidgetBlueprintEditor->GetCurrentAnimation() == UWidgetAnimation::GetNullAnimation())
4046   Возвращает false
4049 Объявляет — const TSharedPtr<ISequencer>& ActiveSequencer = WidgetBlueprintEditor->GetSequencer();
4050 Если (!ActiveSequencer.IsValid())
4052   Возвращает false
4055 Возвращает true
```

<a id="sym-1109544"></a>

## SDesignerView::IsViewportSelectionLimited

Source/Editor/UMGEditor/Private/Designer/SDesignerView.cpp, строка 4058 · function

```
bool SDesignerView::IsViewportSelectionLimited() const
```

AST · строки 4058–4073

```
4060 Объявляет — const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
4061 Если (!WidgetBlueprintEditor.IsValid() || WidgetBlueprintEditor->GetCurrentAnimation() == UWidgetAnimation::GetNullAnimation())
4063   Возвращает false
4066 Объявляет — const TSharedPtr<ISequencer>& ActiveSequencer = WidgetBlueprintEditor->GetSequencer();
4067 Если (!ActiveSequencer.IsValid())
4069   Возвращает false
4072 Возвращает ActiveSequencer->IsViewportSelectionLimited()
```

<a id="sym-1109545"></a>

## SDisappearingBar::Construct

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.cpp, строка 16 · function

```
void SDisappearingBar::Construct(const FArguments & InArgs)
```

AST · строки 16–25

```
18 Записывает в FadeCurve значение FCurveSequence(0, 0.25f)
19 Вызывает SetColorAndOpacity(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &SDisappearingBar::GetFadeColorAndOpacity)))
21 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1109546"></a>

## SDisappearingBar::OnDragEnter

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.cpp, строка 27 · function

```
void SDisappearingBar::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 27–41

```
29 Если ( !FadeCurve.IsAtEnd() )
32   Если ( FadeCurve.IsInReverse() && FadeCurve.IsPlaying() )
34     Вызывает FadeCurve.Reverse()
36   Иначе
36     Если ( !FadeCurve.IsPlaying() )
38       Вызывает FadeCurve.Play( this->AsShared() )
```

<a id="sym-1109547"></a>

## SDisappearingBar::OnDragLeave

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.cpp, строка 43 · function

```
void SDisappearingBar::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 43–57

```
45 Если ( !FadeCurve.IsAtStart() )
48   Если ( !FadeCurve.IsInReverse() && FadeCurve.IsPlaying() )
50     Вызывает FadeCurve.Reverse()
52   Иначе
52     Если ( !FadeCurve.IsPlaying() )
54       Вызывает FadeCurve.PlayReverse( this->AsShared() )
```

<a id="sym-1109548"></a>

## SDisappearingBar::GetFadeColorAndOpacity

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.cpp, строка 59 · function

```
FLinearColor SDisappearingBar::GetFadeColorAndOpacity() const
```

AST · строки 59–62

```
61 Возвращает FLinearColor(1, 1, 1, 1 - FadeCurve.GetLerp())
```

<a id="sym-1109549"></a>

## SDisappearingBar::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.h, строка 24 · function

```
SDisappearingBar::SLATE_BEGIN_ARGS(SDisappearingBar)
```

Выполняет присваивание _Visibility из EVisibility::HitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в _Visibility значение EVisibility::HitTestInvisible
```

<a id="sym-1109550"></a>

## SDisappearingBar::SLATE_DEFAULT_SLOT

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.h, строка 30 · prototype

```
SDisappearingBar::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this designers content (optional)
```

<a id="sym-1109551"></a>

## SDisappearingBar::OnDragEnter

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.h, строка 36 · prototype

```
void SDisappearingBar::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109546)

<a id="sym-1109552"></a>

## SDisappearingBar::OnDragLeave

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.h, строка 37 · prototype

```
void SDisappearingBar::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109547)

<a id="sym-1109553"></a>

## SDisappearingBar::GetFadeColorAndOpacity

Source/Editor/UMGEditor/Private/Designer/SDisappearingBar.h, строка 40 · prototype

```
FLinearColor SDisappearingBar::GetFadeColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109548)

<a id="sym-1109554"></a>

## FOnPaintHandlerParams::FOnPaintHandlerParams

Source/Editor/UMGEditor/Private/Designer/SPaintSurface.h, строка 22 · function

```
FOnPaintHandlerParams::FOnPaintHandlerParams(const FPaintArgs & InArgs,const FGeometry & InGeometry,const FSlateRect & InClippingRect,FSlateWindowElementList & InOutDrawElements,int32 InLayer,bool bInEnabled)
```

AST · строки 22–30

```
23 Инициализирует — : Args(InArgs) , Geometry( InGeometry ) , ClippingRect( InClippingRect ) , OutDrawElements( InOutDrawElements ) , Layer( InLayer ) , bEnabled( bInEnabled )
29 Пустое тело функции.
```

<a id="sym-1109555"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UMGEditor/Private/Designer/SPaintSurface.h, строка 35 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FOnPaintHandler,const FOnPaintHandlerParams &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnPaintHandler,const FOnPaintHandlerParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1109556"></a>

## SPaintSurface::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Designer/SPaintSurface.h, строка 47 · function

```
SPaintSurface::SLATE_BEGIN_ARGS(SPaintSurface)
```

AST · строки 47–51

```
48 Инициализирует — : _OnPaintHandler()
50 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1109557"></a>

## SPaintSurface::SLATE_EVENT

Source/Editor/UMGEditor/Private/Designer/SPaintSurface.h, строка 53 · function

```
SPaintSurface::SLATE_EVENT(FOnPaintHandler,OnPaintHandler)
```

Выполняет присваивание OnPaintHandler из InArgs._OnPaintHandler. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 53–64

```
63 Записывает в OnPaintHandler значение InArgs._OnPaintHandler
```

<a id="sym-1109558"></a>

## SPaintSurface::ComputeDesiredSize

Source/Editor/UMGEditor/Private/Designer/SPaintSurface.h, строка 66 · function

```
FVector2D SPaintSurface::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 128, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FVector2D(128, 128)
```

<a id="sym-1109559"></a>

## SPaintSurface::OnPaint

Source/Editor/UMGEditor/Private/Designer/SPaintSurface.h, строка 71 · function

```
int32 SPaintSurface::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 71–88

```
73 Если ( OnPaintHandler.IsBound() )
75   Объявляет — FOnPaintHandlerParams Params(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, bParentEnabled && IsEnabled() );
76   Вызывает OnPaintHandler.Execute( Params )
78 Иначе
80   Вызывает FSlateDrawElement::MakeDebugQuad( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry() )
87 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled() )
```

<a id="sym-1109560"></a>

## SRuler::FScrubRangeToScreen::FScrubRangeToScreen

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 47 · function

```
SRuler::FScrubRangeToScreen::FScrubRangeToScreen(TRange<float> InViewInput,const float InRulerLengthSlateUnits)
```

AST · строки 47–58

```
49 Записывает в RulerLengthSlateUnits значение InRulerLengthSlateUnits
51 Записывает в ViewInput значение InViewInput
52 Записывает в ViewInputRange значение ViewInput.Size<float>()
53 Записывает в PixelsPerInput значение ViewInputRange > 0 ? ( RulerLengthSlateUnits / ViewInputRange ) : 0
57 Записывает в PixelsPerInput значение FMath::RoundToFloat(PixelsPerInput * 10000.0f) / 10000.0f
```

<a id="sym-1109561"></a>

## SRuler::FScrubRangeToScreen::LocalXToInput

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 61 · function

```
float SRuler::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 61–65

```
63 Объявляет — float LocalX = ScreenX;
64 Возвращает ( LocalX / PixelsPerInput ) + ViewInput.GetLowerBoundValue()
```

<a id="sym-1109562"></a>

## SRuler::FScrubRangeToScreen::InputToLocalX

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 68 · function

```
float SRuler::FScrubRangeToScreen::InputToLocalX(float Input) const
```

AST · строки 68–71

```
70 Возвращает ( Input - ViewInput.GetLowerBoundValue() ) * PixelsPerInput
```

<a id="sym-1109563"></a>

## GetNextSpacing

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 101 · function

```
float GetNextSpacing(uint32 CurrentStep)
```

AST · строки 101–113

```
103 Если (CurrentStep & 0x01)
106   Возвращает FMath::Pow( 10.f, 0.5f*((float)(CurrentStep-1)) + 1.f )
108 Иначе
111   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(CurrentStep)) + 1.f )
```

<a id="sym-1109564"></a>

## SRuler::Construct

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 118 · function

```
void SRuler::Construct(const SRuler::FArguments & InArgs)
```

AST · строки 118–125

```
120 Записывает в Orientation значение InArgs._Orientation
121 Записывает в AbsoluteOrigin значение FVector2D(0, 0)
122 Записывает в SlateToUnitScale значение 1
124 Записывает в MouseButtonDownHandler значение InArgs._OnMouseButtonDown
```

<a id="sym-1109565"></a>

## SRuler::DetermineOptimalSpacing

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 127 · function

```
float SRuler::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

AST · строки 127–144

```
129 Если (InPixelsPerInput == 0.0f)
130   Возвращает MinTickSpacing
132 Объявляет — uint32 CurStep = 0;
135 Объявляет — float Spacing = MinTickSpacing;
137 Цикл с условием — while( Spacing * InPixelsPerInput < MinTick )
139   Записывает в Spacing значение MinTickSpacing * GetNextSpacing( CurStep )
140   Операция — CurStep++
143 Возвращает Spacing
```

<a id="sym-1109566"></a>

## SRuler::SetRuling

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 146 · function

```
void SRuler::SetRuling(FVector2D InAbsoluteOrigin,float InSlateToUnitScale)
```

AST · строки 146–150

```
148 Записывает в AbsoluteOrigin значение InAbsoluteOrigin
149 Записывает в SlateToUnitScale значение InSlateToUnitScale
```

<a id="sym-1109567"></a>

## SRuler::SetCursor

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 152 · function

```
void SRuler::SetCursor(TOptional<FVector2D> InAbsoluteCursor)
```

Выполняет присваивание AbsoluteCursor из InAbsoluteCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в AbsoluteCursor значение InAbsoluteCursor
```

<a id="sym-1109568"></a>

## SRuler::DrawTicks

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 157 · function

```
int32 SRuler::DrawTicks(FSlateWindowElementList & OutDrawElements,const struct FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 157–301

```
159 Объявляет — const float Spacing = DetermineOptimalSpacing( RangeToScreen.PixelsPerInput, ScrubConstants::MinPixelsPerDisplayTick, ScrubConstants::MinDisplayTickSpacing );
163 Объявляет — const int32 Divider = 10;
165 Объявляет — const int32 HalfDivider = Divider / 2;
167 Объявляет — int32 OffsetNum = FMath::FloorToInt(RangeToScreen.ViewInput.GetLowerBoundValue() / Spacing);
169 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 7);
171 Объявляет — TArray<FVector2D> LinePoints;
172 Вызывает LinePoints.AddUninitialized(2)
175 Объявляет — const bool bAntiAliasLines = false;
177 Объявляет — float Number = 0;
178 Цикл с условием — while ( ( Number = OffsetNum*Spacing ) < RangeToScreen.ViewInput.GetUpperBoundValue() )
181   Объявляет — float XPos = RangeToScreen.InputToLocalX(Number);
182   Объявляет — uint32 AbsOffsetNum = FMath::Abs(OffsetNum);
184   Если ( AbsOffsetNum % Divider == 0 )
186     Объявляет — FVector2D Offset = Orientation == Orient_Horizontal ? FVector2D(XPos, InArgs.TickOffset) : FVector2D(InArgs.TickOffset, XPos);
187     Объявляет — FVector2D TickSize = Orientation == Orient_Horizontal ? FVector2D(1.0f, InArgs.MajorTickHeight) : FVector2D(InArgs.MajorTickHeight, 1.0f);
189     Записывает в LinePoints[0] значение FVector2D(1.0f, 1.0f)
190     Записывает в LinePoints[1] значение TickSize
193     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
203     Если ( !InArgs.bOnlyDrawMajorTicks )
205       Объявляет — float TextNumber = FMath::Abs(Number);
207       Объявляет — FString FrameString = Spacing == ScrubConstants::MinDisplayTickSpacing ? FString::Printf(TEXT("%.1f"), TextNumber) : FString::Printf(TEXT("%.0f"), TextNumber);
210       Если ( Orientation == Orient_Vertical )
212         Цикл — for ( int32 CharIndex = 0; CharIndex < FrameString.Len() - 1; CharIndex += 2 )
214           Вызывает FrameString.InsertAt(CharIndex + 1, '\n')
219       Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
220       Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
221       Объявляет — FVector2D TextOffset = Orientation == Orient_Horizontal ? FVector2D(XPos - ( TextSize.X*0.5f ), FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().Y - ( InArgs.MajorTickHeight + TextSize.Y ))) : FVector2D(FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().X - ( InArgs.MajorTickHeight + TextSize.X )), XPos - ( TextSize.Y*0.5f ));
226       Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TextColor )
237   Иначе
237     Если ( !InArgs.bOnlyDrawMajorTicks )
240       Объявляет — const float MinorTickHeight = AbsOffsetNum % HalfDivider == 0 ? 7.0f : 4.0f;
242       Объявляет — FVector2D Offset = Orientation == Orient_Horizontal ? FVector2D(XPos, FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().Y - MinorTickHeight)) : FVector2D(FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().X - MinorTickHeight), XPos);
243       Объявляет — FVector2D TickSize = Orientation == Orient_Horizontal ? FVector2D(1, MinorTickHeight) : FVector2D(MinorTickHeight, 1);
245       Записывает в LinePoints[0] значение FVector2D(1.0f,1.0f)
246       Записывает в LinePoints[1] значение TickSize
249       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
260   Операция — ++OffsetNum
265 Записывает в LinePoints[0] значение Orientation == Orient_Horizontal ? FVector2D(0, InArgs.AllottedGeometry.Size.Y) : FVector2D(InArgs.AllottedGeometry.Size.X, 0)
266 Записывает в LinePoints[1] значение FVector2D(InArgs.AllottedGeometry.Size.X, InArgs.AllottedGeometry.Size.Y)
269 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
281 Если ( AbsoluteCursor.IsSet() )
283   Объявляет — FVector2D LocalCursor = InArgs.AllottedGeometry.AbsoluteToLocal(AbsoluteCursor.GetValue());
285   Записывает в LinePoints[0] значение Orientation == Orient_Horizontal ? FVector2D(LocalCursor.X, 0) : FVector2D(0, LocalCursor.Y)
286   Записывает в LinePoints[1] значение Orientation == Orient_Horizontal ? FVector2D(LocalCursor.X, InArgs.AllottedGeometry.Size.Y) : FVector2D(InArgs.AllottedGeometry.Size.X, LocalCursor.Y)
289   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, FLinearColor(FColor(0x19, 0xD1, 0x19)), bAntiAliasLines )
300 Возвращает InArgs.StartLayer
```

<a id="sym-1109569"></a>

## SRuler::OnPaint

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 303 · function

```
int32 SRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 303–348

```
305 Объявляет — const bool bEnabled = bParentEnabled;
306 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
308 Объявляет — static const FSlateBrush* WhiteBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
311 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), WhiteBrush, DrawEffects, FLinearColor(FColor(48,48,48)) )
320 Объявляет — FVector2f LocalOrigin = AllottedGeometry.AbsoluteToLocal(AbsoluteOrigin);
322 Объявляет — float Scale = SlateToUnitScale < ScrubConstants::MinDisplayTickSpacing ? ScrubConstants::MinDisplayTickSpacing : SlateToUnitScale;
324 Объявляет — float Origin = Orientation == Orient_Horizontal ? LocalOrigin.X : LocalOrigin.Y;
325 Объявляет — float Min = 0 - ( Origin * SlateToUnitScale );
326 Объявляет — float Max = Orientation == Orient_Horizontal ? AllottedGeometry.Size.X : AllottedGeometry.Size.Y;
327 Записывает в Max значение (Max - Origin) * SlateToUnitScale
329 Объявляет — TRange<float> LocalViewRange(Min, Max);
330 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y);
332 Объявляет — const float MajorTickHeight = 9.0f;
334 Объявляет — FDrawTickArgs TickArgs;
335 Записывает в TickArgs.AllottedGeometry значение AllottedGeometry
336 Записывает в TickArgs.bOnlyDrawMajorTicks значение false
337 Записывает в TickArgs.TickColor значение FLinearColor(FColor(97, 97, 97))
338 Записывает в TickArgs.TextColor значение FLinearColor(FColor(165, 165, 165))
339 Записывает в TickArgs.ClippingRect значение MyCullingRect
340 Записывает в TickArgs.DrawEffects значение DrawEffects
341 Записывает в TickArgs.StartLayer значение LayerId + 1
342 Записывает в TickArgs.TickOffset значение Orientation == Orient_Horizontal ? FMath::Abs(AllottedGeometry.GetLocalSize().Y - MajorTickHeight) : FMath::Abs(AllottedGeometry.GetLocalSize().X - MajorTickHeight)
343 Записывает в TickArgs.MajorTickHeight значение MajorTickHeight
345 Записывает в LayerId значение DrawTicks(OutDrawElements, RangeToScreen, TickArgs)
347 Возвращает LayerId
```

<a id="sym-1109570"></a>

## SRuler::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 350 · function

```
FReply SRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 350–362

```
352 Если ( MouseButtonDownHandler.IsBound() )
355   Возвращает MouseButtonDownHandler.Execute(MyGeometry, MouseEvent)
357 Иначе
360   Возвращает FReply::Unhandled()
```

<a id="sym-1109571"></a>

## SRuler::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 364 · function

```
FReply SRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает FReply::Unhandled()
```

<a id="sym-1109572"></a>

## SRuler::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 369 · function

```
FReply SRuler::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает FReply::Unhandled()
```

<a id="sym-1109573"></a>

## SRuler::ComputeDesiredSize

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 374 · function

```
FVector2D SRuler::ComputeDesiredSize(float) const
```

AST · строки 374–377

```
376 Возвращает Orientation == Orient_Horizontal ? FVector2D(100, 18) : FVector2D(18, 100)
```

<a id="sym-1109574"></a>

## SRuler::OnMouseWheel

Source/Editor/UMGEditor/Private/Designer/SRuler.cpp, строка 379 · function

```
FReply SRuler::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает FReply::Unhandled()
```

<a id="sym-1109575"></a>

## SRuler::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 26 · function

```
SRuler::SLATE_BEGIN_ARGS(SRuler)
```

AST · строки 26–31

```
27 Инициализирует — : _Orientation(Orient_Horizontal) , _OnMouseButtonDown()
30 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1109576"></a>

## SRuler::SLATE_ARGUMENT

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 33 · prototype

```
SRuler::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1109577"></a>

## SRuler::DetermineOptimalSpacing

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 56 · prototype

```
float SRuler::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109565)

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density
Increments until a minimum amount of slate units specified by MinTick is reached

@param InPixelsPerInput	The density of pixels between each input
@param MinTick			The minimum slate units per tick allowed
@param MinTickSpacing	The minimum tick spacing in time units allowed
@return the optimal spacing in time units
```

<a id="sym-1109578"></a>

## SRuler::SetRuling

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 65 · prototype

```
void SRuler::SetRuling(FVector2D AbsoluteOrigin,float SlateToUnitScale)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109566)

Комментарий исходника

```
Sets the rules to use when rendering the ruler.

@param AbsoluteOrigin The origin of the ruler in absolute window space.
@param SlateToUnitScale The scaler applied to slate units to get the same number 
of units currently being displayed by the rule marks.
```

<a id="sym-1109579"></a>

## SRuler::SetCursor

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 72 · prototype

```
void SRuler::SetCursor(TOptional<FVector2D> AbsoluteCursor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109567)

Комментарий исходника

```
Sets the cursor position in window absolute space.

@param AbsoluteCursor The position of the cursor in absolute window space.
```

<a id="sym-1109580"></a>

## SRuler::ComputeDesiredSize

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 76 · prototype

```
FVector2D SRuler::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109573)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1109581"></a>

## SRuler::OnPaint

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 77 · prototype

```
int32 SRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109569)

<a id="sym-1109582"></a>

## SRuler::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 78 · prototype

```
FReply SRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109570)

<a id="sym-1109583"></a>

## SRuler::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 79 · prototype

```
FReply SRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109571)

<a id="sym-1109584"></a>

## SRuler::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 80 · prototype

```
FReply SRuler::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109572)

<a id="sym-1109585"></a>

## SRuler::OnMouseWheel

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 81 · prototype

```
FReply SRuler::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109574)

<a id="sym-1109586"></a>

## SRuler::DrawTicks

Source/Editor/UMGEditor/Private/Designer/SRuler.h, строка 89 · prototype

```
int32 SRuler::DrawTicks(FSlateWindowElementList & OutDrawElements,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109568)

Комментарий исходника

```
Draws the ticks on the track
```

<a id="sym-1109587"></a>

## STransformHandle::Construct

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 24 · function

```
void STransformHandle::Construct(const FArguments & InArgs,IUMGDesigner * InDesigner,ETransformDirection::Type InTransformDirection)
```

AST · строки 24–41

```
26 Записывает в TransformDirection значение InTransformDirection
27 Записывает в Designer значение InDesigner
29 Записывает в Action значение ETransformAction::None
30 Записывает в ScopedTransaction значение nullptr
32 Записывает в DragDirection значение ComputeDragDirection(InTransformDirection)
33 Записывает в DragOrigin значение ComputeOrigin(InTransformDirection)
35 Операция — ChildSlot [ SNew(SImage) .Visibility(this, &STransformHandle::GetHandleVisibility) .Image(FAppStyle::Get().GetBrush("UMGEditor.TransformHandle")) ]
```

<a id="sym-1109588"></a>

## STransformHandle::GetHandleVisibility

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 43 · function

```
EVisibility STransformHandle::GetHandleVisibility() const
```

AST · строки 43–73

```
45 Объявляет — ETransformMode::Type TransformMode = Designer->GetTransformMode();
48 Объявляет — FWidgetReference SelectedWidget = Designer->GetSelectedWidget();
49 Если ( SelectedWidget.IsValid() )
51   Если ( !SelectedWidget.GetTemplate()->bHiddenInDesigner )
53     Выбор ветви — switch ( TransformMode )
55       Ветка ETransformMode::Layout
57         Если ( UPanelSlot* TemplateSlot = SelectedWidget.GetTemplate()->Slot )
59           Если ( CanResize(TemplateSlot, DragDirection) )
61             Возвращает EVisibility::Visible
64         Выходит из ближайшего цикла или switch — break;
66       Ветка ETransformMode::Render
67         Возвращает EVisibility::Visible
72 Возвращает EVisibility::Collapsed
```

<a id="sym-1109589"></a>

## STransformHandle::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 75 · function

```
FReply STransformHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 75–99

```
77 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
79   Записывает в Action значение ComputeActionAtLocation(MyGeometry, MouseEvent)
81   Объявляет — FWidgetReference SelectedWidget = Designer->GetSelectedWidget();
82   Объявляет — UWidget* Preview = SelectedWidget.GetPreview();
83   Объявляет — UWidget* Template = SelectedWidget.GetTemplate();
85   Если ( UCanvasPanelSlot* Slot = Cast<UCanvasPanelSlot>(Preview->Slot) )
87     Записывает в StartingOffsets значение Slot->GetOffsets()
90   Записывает в MouseDownPosition значение MouseEvent.GetScreenSpacePosition()
92   Записывает в ScopedTransaction значение new FScopedTransaction(LOCTEXT("ResizeWidget", "Resize Widget"))
93   Вызывает Template->Modify()
95   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
98 Возвращает FReply::Unhandled()
```

<a id="sym-1109590"></a>

## STransformHandle::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 101 · function

```
FReply STransformHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–119

```
103 Если ( HasMouseCapture() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
105   Объявляет — const bool bRequiresRecompile = false;
106   Вызывает Designer->MarkDesignModifed(bRequiresRecompile)
108   Если ( ScopedTransaction )
110     Операция — delete ScopedTransaction
111     Записывает в ScopedTransaction значение nullptr
114   Записывает в Action значение ETransformAction::None
115   Возвращает FReply::Handled().ReleaseMouseCapture()
118 Возвращает FReply::Unhandled()
```

<a id="sym-1109591"></a>

## STransformHandle::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 121 · function

```
FReply STransformHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 121–151

```
123 Если ( Action != ETransformAction::None )
125   Объявляет — FWidgetReference SelectedWidget = Designer->GetSelectedWidget();
127   Объявляет — UWidget* Template = SelectedWidget.GetTemplate();
128   Объявляет — UWidget* Preview = SelectedWidget.GetPreview();
131   Объявляет — const FVector2D Delta = MouseEvent.GetScreenSpacePosition() - MouseDownPosition;
132   Объявляет — const FVector2D TranslateAmount = Delta * (1.0f / (Designer->GetPreviewScale() * MyGeometry.Scale));
134   Вызывает Resize(Cast<UCanvasPanelSlot>(Preview->Slot), DragDirection, TranslateAmount)
135   Вызывает Resize(Cast<UCanvasPanelSlot>(Template->Slot), DragDirection, TranslateAmount)
138   Объявляет — ETransformMode::Type TransformMode = Designer->GetTransformMode();
139   Если ( TransformMode == ETransformMode::Render )
141     Объявляет — FWidgetTransform PreviewRenderTransform = Preview->GetRenderTransform();
143     Объявляет — static const FName RenderTransformName(TEXT("RenderTransform"));
145     Вызывает FObjectEditorUtils::SetPropertyValue<UWidget, FWidgetTransform>(Preview, RenderTransformName, PreviewRenderTransform)
146     Вызывает FObjectEditorUtils::SetPropertyValue<UWidget, FWidgetTransform>(Template, RenderTransformName, PreviewRenderTransform)
150 Возвращает FReply::Unhandled()
```

<a id="sym-1109592"></a>

## STransformHandle::CanResize

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 153 · function

```
bool STransformHandle::CanResize(UPanelSlot * Slot,const FVector2D & Direction) const
```

AST · строки 153–156

```
155 Возвращает Cast<UCanvasPanelSlot>(Slot) != nullptr
```

<a id="sym-1109593"></a>

## STransformHandle::Resize

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 158 · function

```
void STransformHandle::Resize(UCanvasPanelSlot * Slot,const FVector2D & InDirection,const FVector2D & InAmount)
```

AST · строки 158–232

```
160 Если ( Slot == nullptr )
162   Завершает вызов без значения
165 Объявляет — FMargin Offsets = StartingOffsets;
166 Объявляет — const FAnchorData LayoutData = Slot->GetLayout();
167 Объявляет — FVector2f Alignment = UE::Slate::CastToVector2f(LayoutData.Alignment);
169 Объявляет — FVector2f Direction = UE::Slate::CastToVector2f(InDirection);
170 Объявляет — FVector2f Amount = UE::Slate::CastToVector2f(InAmount);
172 Объявляет — FVector2f Movement = Amount * Direction;
173 Объявляет — FVector2f PositionMovement = Movement * ( FVector2f(1.0f, 1.0f) - Alignment);
174 Объявляет — FVector2f SizeMovement = Movement;
176 Если ( Direction.X < 0 )
178   Если ( LayoutData.Anchors.IsStretchedHorizontal() )
180     Обновляет Offsets.Left операцией -= с Amount.X * Direction.X
182   Иначе
184     Обновляет Offsets.Left операцией -= с PositionMovement.X
185     Обновляет Offsets.Right операцией += с SizeMovement.X
189 Если ( Direction.Y < 0 )
191   Если ( LayoutData.Anchors.IsStretchedVertical() )
193     Обновляет Offsets.Top операцией -= с Amount.Y * Direction.Y
195   Иначе
197     Обновляет Offsets.Top операцией -= с PositionMovement.Y
198     Обновляет Offsets.Bottom операцией += с SizeMovement.Y
202 Если ( Direction.X > 0 )
204   Если ( LayoutData.Anchors.IsStretchedHorizontal() )
206     Обновляет Offsets.Right операцией -= с Amount.X * Direction.X
208   Иначе
210     Обновляет Offsets.Left операцией += с (Movement * Alignment).X
211     Обновляет Offsets.Right операцией += с Amount.X * Direction.X
215 Если ( Direction.Y > 0 )
217   Если ( LayoutData.Anchors.IsStretchedVertical() )
219     Обновляет Offsets.Bottom операцией -= с Amount.Y * Direction.Y
221   Иначе
223     Обновляет Offsets.Top операцией += с ( Movement * Alignment ).Y
224     Обновляет Offsets.Bottom операцией += с Amount.Y * Direction.Y
228 Объявляет — FAnchorData NewLayoutData = LayoutData;
229 Записывает в NewLayoutData.Offsets значение Offsets
230 Объявляет — static const FName LayoutDataName(TEXT("LayoutData"));
231 Вызывает FObjectEditorUtils::SetPropertyValue<UCanvasPanelSlot, FAnchorData>(Slot, LayoutDataName, NewLayoutData)
```

<a id="sym-1109594"></a>

## STransformHandle::OnCursorQuery

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 234 · function

```
FCursorReply STransformHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 234–261

```
236 Объявляет — ETransformAction CurrentAction = Action;
237 Если ( CurrentAction == ETransformAction::None )
239   Записывает в CurrentAction значение ComputeActionAtLocation(MyGeometry, MouseEvent)
242 Объявляет — ETransformMode::Type TransformMode = Designer->GetTransformMode();
244 Выбор ветви — switch ( TransformDirection )
246   Ветка ETransformDirection::TopLeft
247   Ветка ETransformDirection::BottomRight
248     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeSouthEast)
249   Ветка ETransformDirection::TopRight
250   Ветка ETransformDirection::BottomLeft
251     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeSouthWest)
252   Ветка ETransformDirection::TopCenter
253   Ветка ETransformDirection::BottomCenter
254     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
255   Ветка ETransformDirection::CenterLeft
256   Ветка ETransformDirection::CenterRight
257     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
260 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1109595"></a>

## STransformHandle::ComputeDragDirection

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 263 · function

```
FVector2D STransformHandle::ComputeDragDirection(ETransformDirection::Type InTransformDirection) const
```

AST · строки 263–288

```
265 Выбор ветви — switch ( InTransformDirection )
267   Ветка ETransformDirection::TopLeft
268     Возвращает FVector2D(-1, -1)
269   Ветка ETransformDirection::TopCenter
270     Возвращает FVector2D(0, -1)
271   Ветка ETransformDirection::TopRight
272     Возвращает FVector2D(1, -1)
274   Ветка ETransformDirection::CenterLeft
275     Возвращает FVector2D(-1, 0)
276   Ветка ETransformDirection::CenterRight
277     Возвращает FVector2D(1, 0)
279   Ветка ETransformDirection::BottomLeft
280     Возвращает FVector2D(-1, 1)
281   Ветка ETransformDirection::BottomCenter
282     Возвращает FVector2D(0, 1)
283   Ветка ETransformDirection::BottomRight
284     Возвращает FVector2D(1, 1)
287 Возвращает FVector2D(0, 0)
```

<a id="sym-1109596"></a>

## STransformHandle::ComputeOrigin

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 290 · function

```
FVector2D STransformHandle::ComputeOrigin(ETransformDirection::Type InTransformDirection) const
```

AST · строки 290–317

```
292 Объявляет — FVector2D Size(10, 10);
294 Выбор ветви — switch ( InTransformDirection )
296   Ветка ETransformDirection::TopLeft
297     Возвращает Size * FVector2D(1, 1)
298   Ветка ETransformDirection::TopCenter
299     Возвращает Size * FVector2D(0.5, 1)
300   Ветка ETransformDirection::TopRight
301     Возвращает Size * FVector2D(0, 1)
303   Ветка ETransformDirection::CenterLeft
304     Возвращает Size * FVector2D(1, 0.5)
305   Ветка ETransformDirection::CenterRight
306     Возвращает Size * FVector2D(0, 0.5)
308   Ветка ETransformDirection::BottomLeft
309     Возвращает Size * FVector2D(1, 0)
310   Ветка ETransformDirection::BottomCenter
311     Возвращает Size * FVector2D(0.5, 0)
312   Ветка ETransformDirection::BottomRight
313     Возвращает Size * FVector2D(0, 0)
316 Возвращает FVector2D(0, 0)
```

<a id="sym-1109597"></a>

## STransformHandle::ComputeActionAtLocation

Source/Editor/UMGEditor/Private/Designer/STransformHandle.cpp, строка 319 · function

```
ETransformAction STransformHandle::ComputeActionAtLocation(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 319–331

```
321 Объявляет — FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
322 Объявляет — FVector2D GrabOriginOffset = LocalPosition - DragOrigin;
323 Если ( GrabOriginOffset.SizeSquared() < 36.f )
325   Возвращает ETransformAction::Primary
327 Иначе
329   Возвращает ETransformAction::Secondary
```

<a id="sym-1109598"></a>

## STransformHandle::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 50 · function

```
STransformHandle::SLATE_BEGIN_ARGS(STransformHandle)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1109599"></a>

## STransformHandle::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 51 · prototype

```
STransformHandle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1109600"></a>

## STransformHandle::OnMouseButtonDown

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 56 · prototype

```
FReply STransformHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109589)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1109601"></a>

## STransformHandle::OnMouseButtonUp

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 57 · prototype

```
FReply STransformHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109590)

<a id="sym-1109602"></a>

## STransformHandle::OnMouseMove

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 58 · prototype

```
FReply STransformHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109591)

<a id="sym-1109603"></a>

## STransformHandle::OnCursorQuery

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 59 · prototype

```
FCursorReply STransformHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109594)

<a id="sym-1109604"></a>

## STransformHandle::GetHandleVisibility

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 63 · prototype

```
EVisibility STransformHandle::GetHandleVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109588)

<a id="sym-1109605"></a>

## STransformHandle::CanResize

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 65 · prototype

```
bool STransformHandle::CanResize(UPanelSlot * Slot,const FVector2D & Direction) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109592)

<a id="sym-1109606"></a>

## STransformHandle::Resize

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 66 · prototype

```
void STransformHandle::Resize(UCanvasPanelSlot * Slot,const FVector2D & Direction,const FVector2D & Amount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109593)

<a id="sym-1109607"></a>

## STransformHandle::ComputeActionAtLocation

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 68 · prototype

```
ETransformAction STransformHandle::ComputeActionAtLocation(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109597)

<a id="sym-1109608"></a>

## STransformHandle::ComputeDragDirection

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 71 · prototype

```
FVector2D STransformHandle::ComputeDragDirection(ETransformDirection::Type InTransformDirection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109595)

<a id="sym-1109609"></a>

## STransformHandle::ComputeOrigin

Source/Editor/UMGEditor/Private/Designer/STransformHandle.h, строка 72 · prototype

```
FVector2D STransformHandle::ComputeOrigin(ETransformDirection::Type InTransformDirection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109596)

<a id="sym-1109610"></a>

## SZoomPan::Construct

Source/Editor/UMGEditor/Private/Designer/SZoomPan.cpp, строка 17 · function

```
void SZoomPan::Construct(const FArguments & InArgs)
```

AST · строки 17–28

```
19 Записывает в bHasRelativeLayoutScale значение true
21 Записывает в ViewOffset значение InArgs._ViewOffset
22 Записывает в ZoomAmount значение InArgs._ZoomAmount
24 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1109611"></a>

## SZoomPan::SetContent

Source/Editor/UMGEditor/Private/Designer/SZoomPan.cpp, строка 30 · function

```
void SZoomPan::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 30–36

```
32 Операция — ChildSlot [ InContent ]
```

<a id="sym-1109612"></a>

## SZoomPan::OnArrangeChildren

Source/Editor/UMGEditor/Private/Designer/SZoomPan.cpp, строка 38 · function

```
void SZoomPan::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 38–54

```
40 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
41 Если ( ArrangedChildren.Accepts(ChildVisibility) )
43   Объявляет — const FMargin SlotPadding(ChildSlot.GetPadding());
44   Объявляет — AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AllottedGeometry.Size.X, ChildSlot, SlotPadding, 1);
45   Объявляет — AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.Size.Y, ChildSlot, SlotPadding, 1);
47   Вызывает ArrangedChildren.AddWidget( ChildVisibility, AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(XResult.Offset, YResult.Offset) - ViewOffset.Get(), ChildSlot.GetWidget()->GetDesiredSize(), ZoomAmount.Get() ) )
```

<a id="sym-1109613"></a>

## SZoomPan::GetRelativeLayoutScale

Source/Editor/UMGEditor/Private/Designer/SZoomPan.cpp, строка 56 · function

```
float SZoomPan::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

Возвращает результат ZoomAmount.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает ZoomAmount.Get()
```

<a id="sym-1109614"></a>

## FDetailWidgetExtensionHandler::FDetailWidgetExtensionHandler

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.cpp, строка 14 · function

```
FDetailWidgetExtensionHandler::FDetailWidgetExtensionHandler(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 14–16

```
15 Инициализирует — : BlueprintEditor( InBlueprintEditor )
16 Пустое тело функции.
```

<a id="sym-1109615"></a>

## Private::FindDelegateProperty

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.cpp, строка 20 · function

```
FDelegateProperty * Private::FindDelegateProperty(const IPropertyHandle & PropertyHandle)
```

AST · строки 20–46

```
24 Объявляет — TSharedPtr<const IPropertyHandle> ParentPropertyHandle;
25 Цикл — for (TSharedPtr<const IPropertyHandle> CurrentPropertyHandle = PropertyHandle.AsShared(); CurrentPropertyHandle && CurrentPropertyHandle->GetProperty(); CurrentPropertyHandle = CurrentPropertyHandle->GetParentHandle())
29   Записывает в ParentPropertyHandle значение CurrentPropertyHandle
33 Если (ParentPropertyHandle)
35   Объявляет — FProperty* ParentProperty = ParentPropertyHandle->GetProperty();
36   Объявляет — FString DelegateName = ParentProperty->GetName() + "Delegate";
38   Если (UClass* ContainerClass = ParentProperty->GetOwner<UClass>())
40     Объявляет — FDelegateProperty* DelegateProperty = FindFProperty<FDelegateProperty>(ContainerClass, FName(*DelegateName));
41     Возвращает DelegateProperty
45 Возвращает nullptr
```

<a id="sym-1109616"></a>

## Private::ShouldShowOldBindingWidget

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.cpp, строка 48 · function

```
bool Private::ShouldShowOldBindingWidget(const UWidgetBlueprint * WidgetBlueprint,const IPropertyHandle & PropertyHandle)
```

AST · строки 48–76

```
50 Объявляет — FProperty* Property = PropertyHandle.GetProperty();
51 Объявляет — FString DelegateName = Property->GetName() + "Delegate";
52 Объявляет — FDelegateProperty* DelegateProperty = FindDelegateProperty(PropertyHandle);
53 Если (DelegateProperty == nullptr)
55   Возвращает false
58 Объявляет — const bool bIsEditable = Property->HasAnyPropertyFlags(CPF_Edit | CPF_EditConst);
59 Объявляет — const bool bDoSignaturesMatch = DelegateProperty->SignatureFunction->GetReturnProperty()->SameType(Property);
61 Если (!bIsEditable || !bDoSignaturesMatch)
63   Возвращает false
66 Если (!WidgetBlueprint->ArePropertyBindingsAllowed())
69   Если (WidgetBlueprint->Bindings.Num() == 0)
71     Возвращает false
75 Возвращает true
```

<a id="sym-1109617"></a>

## FDetailWidgetExtensionHandler::IsPropertyExtendable

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.cpp, строка 79 · function

```
bool FDetailWidgetExtensionHandler::IsPropertyExtendable(const UClass * ObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 79–124

```
81 Если (PropertyHandle.GetNumOuterObjects() != 1)
83   Возвращает false
86 Объявляет — TArray<UObject*> Objects;
87 Вызывает PropertyHandle.GetOuterObjects(Objects)
90 Если (Objects[0] != nullptr && Objects[0]->HasAnyFlags(RF_ClassDefaultObject))
92   Возвращает false
95 Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEd = BlueprintEditor.Pin();
96 Если (BPEd == nullptr)
98   Возвращает false
101 Если (FDelegateProperty* DelegateProperty = Private::FindDelegateProperty(PropertyHandle))
103   Возвращает true
106 Объявляет — const UWidget* Widget = Cast<UWidget>(Objects[0]);
107 Если (Widget == nullptr)
109   Возвращает false
112 Объявляет — const UWidgetBlueprint* WidgetBlueprint = BPEd->GetWidgetBlueprintObj();
114 Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
115 Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : EditorModule.GetPropertyBindingExtensibilityManager()->GetExtensions())
117   Если (Extension->CanExtend(WidgetBlueprint, Widget, PropertyHandle.AsShared()))
119     Возвращает true
123 Возвращает false
```

<a id="sym-1109618"></a>

## FDetailWidgetExtensionHandler::ExtendWidgetRow

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.cpp, строка 126 · function

```
void FDetailWidgetExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 126–218

```
132 Объявляет — UWidgetBlueprint* WidgetBlueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
133 Объявляет — const TWeakPtr<FWidgetBlueprintEditor> BlueprintEditorPtr = BlueprintEditor;
134 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandleRef = InPropertyHandle.ToSharedRef();
135 Объявляет — const IPropertyHandle& PropertyHandle = PropertyHandleRef.Get();
137 Объявляет — const bool bShouldShowOldBindingWidget = Private::ShouldShowOldBindingWidget(WidgetBlueprint, PropertyHandle);
139 Объявляет — UUMGEditorProjectSettings* UMGEditorProjectSettings = GetMutableDefault<UUMGEditorProjectSettings>();
140 Объявляет — const bool bShouldReplaceValue = UMGEditorProjectSettings->bUseNewBindingFromDetailsView && !FBlueprintWidgetCustomization::IsBindableEvent(PropertyHandle.GetProperty());
142 Объявляет — bool bShouldShowWidget = false;
143 Обновляет bShouldShowWidget операцией |= с bShouldShowOldBindingWidget
145 Объявляет — TArray<UObject*> Objects;
146 Вызывает InPropertyHandle->GetOuterObjects(Objects)
148 Перебор — for (const UObject* Object : Objects)
150   Объявляет — const UWidget* Widget = Cast<UWidget>(Object);
151   Если (Widget == nullptr)
153     Переходит к следующей итерации — continue;
156   Объявляет — IUMGEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
157   Перебор — for (const TSharedPtr<IPropertyBindingExtension>& Extension : EditorModule.GetPropertyBindingExtensibilityManager()->GetExtensions())
159     Обновляет bShouldShowWidget операцией |= с Extension->CanExtend(WidgetBlueprint, Widget, InPropertyHandle)
163 Если (bShouldReplaceValue)
165   Вызывает InWidgetRow.IsValueEnabled(true)
167 Иначе
169   Вызывает InWidgetRow.IsValueEnabled(TAttribute<bool>::Create( [BlueprintEditorPtr, PropertyHandleRef]() { // NOTE: HasPropertyBindings is potentially expensive (see its implementation) and this will // get called for every bindable property's row, on every frame. // However, this is not currently a big concern because we only extend the widget row // in cases where there is one OuterObject (see IsPropertyExtendable above). // But the performance might degrade if we extend the widget row with the property binding // widget for a multiple-selection. constexpr bool bOnlyEditableValue = true; return !FBlueprintWidgetCustomization::HasPropertyBindings(BlueprintEditorPtr, PropertyHandleRef, bOnlyEditableValue); }))
182 Если (!bShouldShowWidget)
184   Завершает вызов без значения
187 Если (Objects.Num() > 0)
189   Если (UWidget* Widget = Cast<UWidget>(Objects[0]))
191     Вызывает InWidgetRow.DragDropHandler(MakeShared<FWidgetPropertyDragDropHandler>(Widget, InPropertyHandle, WidgetBlueprint))
193     Если (Widget != BlueprintEditor.Pin()->GetPreview())
195       Объявляет — UFunction* SignatureFunction = nullptr;
196       Если (FDelegateProperty* DelegateProperty = Private::FindDelegateProperty(PropertyHandleRef.Get()))
198         Записывает в SignatureFunction значение DelegateProperty->SignatureFunction
201       Объявляет — TWeakPtr<const IDetailsView> DetailsView = InDetailBuilder.GetDetailsViewSharedPtr().ToWeakPtr();
202       Операция — InWidgetRow.ExtensionContent() [ FBlueprintWidgetCustomization::MakePropertyBindingWidget(BlueprintEditor, SignatureFunction, InPropertyHandle.ToSharedRef(), ConstCastWeakPtr<IDetailsView>(DetailsView), true, bShouldShowOldBindingWidget, FBlueprintWidgetCustomization::EPropertyBindingMode::Extension) ]
208       Если (bShouldReplaceValue && FBlueprintWidgetCustomization::HasPropertyBindings(BlueprintEditorPtr, PropertyHandleRef))
210         Операция — InWidgetRow.ValueContent() [ FBlueprintWidgetCustomization::MakePropertyBindingWidget(BlueprintEditor, SignatureFunction, InPropertyHandle.ToSharedRef(), ConstCastWeakPtr<IDetailsView>(DetailsView), true, bShouldShowOldBindingWidget, FBlueprintWidgetCustomization::EPropertyBindingMode::Value) ]
```

<a id="sym-1109619"></a>

## FDetailWidgetExtensionHandler::ExtendWidgetRow::__anondc669ddc0102

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.cpp, строка 170 · function

```
FDetailWidgetExtensionHandler::ExtendWidgetRow::__anondc669ddc0102()
```

Лямбда AST · строки 170–179

```
170 Захват лямбды — [BlueprintEditorPtr, PropertyHandleRef]
177 Объявляет — constexpr bool bOnlyEditableValue = true;
178 Возвращает !FBlueprintWidgetCustomization::HasPropertyBindings(BlueprintEditorPtr, PropertyHandleRef, bOnlyEditableValue)
```

<a id="sym-1109620"></a>

## FDetailWidgetExtensionHandler::FDetailWidgetExtensionHandler

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.h, строка 13 · prototype

```
FDetailWidgetExtensionHandler::FDetailWidgetExtensionHandler(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109614)

<a id="sym-1109621"></a>

## FDetailWidgetExtensionHandler::IsPropertyExtendable

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.h, строка 15 · prototype

```
bool FDetailWidgetExtensionHandler::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109617)

<a id="sym-1109622"></a>

## FDetailWidgetExtensionHandler::ExtendWidgetRow

Source/Editor/UMGEditor/Private/Details/DetailWidgetExtensionHandler.h, строка 17 · prototype

```
void FDetailWidgetExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109618)

<a id="sym-1109623"></a>

## SFunctionSelector::Construct

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 38 · function

```
void SFunctionSelector::Construct(const FArguments & InArgs,TSharedRef<FWidgetBlueprintEditor> InEditor,UFunction * InAllowedSignature)
```

AST · строки 38–89

```
40 Записывает в Editor значение InEditor
41 Записывает в Blueprint значение InEditor->GetWidgetBlueprintObj()
43 Записывает в CurrentFunction значение InArgs._CurrentFunction
44 Записывает в SelectedFunctionEvent значение InArgs._OnSelectedFunction
45 Записывает в ResetFunctionEvent значение InArgs._OnResetFunction
47 Записывает в BindableSignature значение InAllowedSignature
49 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &SFunctionSelector::OnGenerateDelegateMenu) .ContentPadding(1.0f) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SFunctionSelector::GetCurrentBindingText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Visibility(this, &SFunctionSelector::GetGotoBindingVisibility) .OnClicked(this, &SFunctionSelector::HandleGotoBindingClicked) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("GotoFunction", "Goto Function")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] ]
```

<a id="sym-1109624"></a>

## SFunctionSelector::ForEachBindableFunction

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 92 · function

```
void SFunctionSelector::ForEachBindableFunction(UClass * FromClass,Predicate Pred) const
```

AST · строки 92–116

```
95 Цикл — for ( TFieldIterator<UFunction> FuncIt(FromClass, EFieldIteratorFlags::IncludeSuper); FuncIt; ++FuncIt )
97   Объявляет — UFunction* Function = *FuncIt;
100   Если ( !UEdGraphSchema_K2::CanUserKismetCallFunction(Function) )
102     Переходит к следующей итерации — continue;
106   Если ( Function->IsSignatureCompatibleWith(BindableSignature, UFunction::GetDefaultIgnoredSignatureCompatibilityFlags() | CPF_ReturnParm) )
108     Объявляет — TSharedPtr<FFunctionInfo> Info = MakeShareable(new FFunctionInfo());
109     Записывает в Info->DisplayName значение FText::FromName(Function->GetFName())
110     Записывает в Info->Tooltip значение Function->GetMetaData("Tooltip")
111     Записывает в Info->FuncName значение Function->GetFName()
113     Вызывает Pred(Info)
```

<a id="sym-1109625"></a>

## SFunctionSelector::OnGenerateDelegateMenu

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 118 · function

```
TSharedRef<SWidget> SFunctionSelector::OnGenerateDelegateMenu()
```

AST · строки 118–163

```
120 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
121 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
123 Вызывает MenuBuilder.BeginSection("BindingActions")
125 Если ( CanReset() )
127   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetFunction", "Reset"), LOCTEXT("ResetFunctionTooltip", "Reset this function and clear it out."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cross"), FUIAction(FExecuteAction::CreateSP(this, &SFunctionSelector::HandleRemoveBinding)) )
135 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateFunction", "Create Function"), LOCTEXT("CreateBindingToolTip", "Creates a new function"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Plus"), FUIAction(FExecuteAction::CreateSP(this, &SFunctionSelector::HandleCreateAndAddBinding)) )
142 Вызывает MenuBuilder.EndSection()
147 Объявляет — UBlueprintGeneratedClass* SkeletonClass = Cast<UBlueprintGeneratedClass>(Blueprint->SkeletonGeneratedClass);
149 Вызывает FillPropertyMenu(MenuBuilder, SkeletonClass)
152 Объявляет — FDisplayMetrics DisplayMetrics;
153 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
155 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplayMetrics.PrimaryDisplayHeight * 0.5) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1109626"></a>

## SFunctionSelector::FillPropertyMenu

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 165 · function

```
void SFunctionSelector::FillPropertyMenu(FMenuBuilder & MenuBuilder,UStruct * OwnerStruct)
```

AST · строки 165–201

```
167 Объявляет — bool bFoundEntry = false;
172 Если ( UClass* OwnerClass = Cast<UClass>(OwnerStruct) )
174   Объявляет — static FName FunctionIcon(TEXT("GraphEditor.Function_16x"));
176   Вызывает MenuBuilder.BeginSection("Functions", LOCTEXT("Functions", "Functions"))
178   Вызывает ForEachBindableFunction(OwnerClass, [&] (TSharedPtr<FFunctionInfo> Info) { bFoundEntry = true; MenuBuilder.AddMenuEntry( Info->DisplayName, FText::FromString(Info->Tooltip), FSlateIcon(FAppStyle::GetAppStyleSetName(), FunctionIcon), FUIAction(FExecuteAction::CreateSP(this, &SFunctionSelector::HandleAddFunctionBinding, Info)) ); })
189   Вызывает MenuBuilder.EndSection()
193 Объявляет — UBlueprintGeneratedClass* SkeletonClass = Cast<UBlueprintGeneratedClass>(Blueprint->GeneratedClass);
195 Если ( bFoundEntry == false && OwnerStruct != SkeletonClass )
197   Вызывает MenuBuilder.BeginSection("None", OwnerStruct->GetDisplayNameText())
198   Вызывает MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("None", "None")), FText::GetEmpty())
199   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1109627"></a>

## SFunctionSelector::FillPropertyMenu::__anon975d55040102

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 178 · function

```
SFunctionSelector::FillPropertyMenu::__anon975d55040102(TSharedPtr<FFunctionInfo> Info)
```

Лямбда AST · строки 178–187

```
178 Захват лямбды — [&]
179 Записывает в bFoundEntry значение true
181 Вызывает MenuBuilder.AddMenuEntry( Info->DisplayName, FText::FromString(Info->Tooltip), FSlateIcon(FAppStyle::GetAppStyleSetName(), FunctionIcon), FUIAction(FExecuteAction::CreateSP(this, &SFunctionSelector::HandleAddFunctionBinding, Info)) )
```

<a id="sym-1109628"></a>

## SFunctionSelector::GetCurrentBindingText

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 203 · function

```
FText SFunctionSelector::GetCurrentBindingText() const
```

AST · строки 203–220

```
205 Объявляет — TOptional<FName> Current = CurrentFunction.Get();
207 Если (Current.IsSet())
209   Если (Current.GetValue() == NAME_None)
211     Возвращает LOCTEXT("SelectFunction", "Select Function")
213   Иначе
215     Возвращает FText::FromName(Current.GetValue())
219 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-1109629"></a>

## SFunctionSelector::CanReset

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 222 · function

```
bool SFunctionSelector::CanReset()
```

AST · строки 222–231

```
224 Объявляет — TOptional<FName> Current = CurrentFunction.Get();
225 Если (Current.IsSet())
227   Возвращает Current.GetValue() != NAME_None
230 Возвращает true
```

<a id="sym-1109630"></a>

## SFunctionSelector::HandleRemoveBinding

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 233 · function

```
void SFunctionSelector::HandleRemoveBinding()
```

Передаёт управление ResetFunctionEvent.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает ResetFunctionEvent.ExecuteIfBound()
```

<a id="sym-1109631"></a>

## SFunctionSelector::HandleAddFunctionBinding

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 238 · function

```
void SFunctionSelector::HandleAddFunctionBinding(TSharedPtr<FFunctionInfo> SelectedFunction)
```

Передаёт управление SelectedFunctionEvent.ExecuteIfBound с аргументами SelectedFunction->FuncName. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает SelectedFunctionEvent.ExecuteIfBound(SelectedFunction->FuncName)
```

<a id="sym-1109632"></a>

## SFunctionSelector::HandleCreateAndAddBinding

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 243 · function

```
void SFunctionSelector::HandleCreateAndAddBinding()
```

AST · строки 243–267

```
245 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateDelegate", "Create Binding"));
247 Вызывает Blueprint->Modify()
250 Объявляет — FString FunctionName = TEXT("DoCustomNavigation");
251 Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::CreateNewGraph( Blueprint, FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, FunctionName), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
258 Объявляет — TSharedPtr<FFunctionInfo> SelectedFunction = MakeShareable(new FFunctionInfo());
259 Записывает в SelectedFunction->FuncName значение FunctionGraph->GetFName()
261 Вызывает HandleAddFunctionBinding(SelectedFunction)
263 Объявляет — const bool bUserCreated = true;
264 Вызывает FBlueprintEditorUtils::AddFunctionGraph(Blueprint, FunctionGraph, bUserCreated, BindableSignature)
266 Вызывает GotoFunction(FunctionGraph)
```

<a id="sym-1109633"></a>

## SFunctionSelector::GetGotoBindingVisibility

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 269 · function

```
EVisibility SFunctionSelector::GetGotoBindingVisibility() const
```

AST · строки 269–281

```
271 Объявляет — TOptional<FName> Current = CurrentFunction.Get();
272 Если (Current.IsSet())
274   Если (Current.GetValue() != NAME_None)
276     Возвращает EVisibility::Visible
280 Возвращает EVisibility::Collapsed
```

<a id="sym-1109634"></a>

## SFunctionSelector::HandleGotoBindingClicked

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 283 · function

```
FReply SFunctionSelector::HandleGotoBindingClicked()
```

AST · строки 283–304

```
285 Объявляет — TOptional<FName> Current = CurrentFunction.Get();
286 Если (ensure(Current.IsSet()))
288   Если (ensure(Current.GetValue() != NAME_None))
290     Объявляет — TArray<UEdGraph*> AllGraphs;
291     Вызывает Blueprint->GetAllGraphs(AllGraphs)
293     Перебор — for (UEdGraph* Graph : AllGraphs)
295       Если ( Graph->GetFName() == Current)
297         Вызывает GotoFunction(Graph)
303 Возвращает FReply::Handled()
```

<a id="sym-1109635"></a>

## SFunctionSelector::GotoFunction

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.cpp, строка 306 · function

```
void SFunctionSelector::GotoFunction(UEdGraph * FunctionGraph)
```

AST · строки 306–310

```
308 Вызывает Editor.Pin()->SetCurrentMode(FWidgetBlueprintApplicationModes::GraphMode)
309 Вызывает Editor.Pin()->OpenDocument(FunctionGraph, FDocumentTracker::OpenNewDocument)
```

<a id="sym-1109636"></a>

## SFunctionSelector::DECLARE_DELEGATE_OneParam

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 23 · prototype

```
SFunctionSelector::DECLARE_DELEGATE_OneParam(FFunctionDelegate,FName)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FFunctionDelegate,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1109637"></a>

## SFunctionSelector::DECLARE_DELEGATE

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 24 · prototype

```
SFunctionSelector::DECLARE_DELEGATE(FResetDelegate)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FResetDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1109638"></a>

## SFunctionSelector::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 26 · function

```
SFunctionSelector::SLATE_BEGIN_ARGS(SFunctionSelector)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1109639"></a>

## SFunctionSelector::SLATE_ATTRIBUTE

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 29 · prototype

```
SFunctionSelector::SLATE_ATTRIBUTE(TOptional<FName>,CurrentFunction)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1109640"></a>

## SFunctionSelector::FFunctionInfo::FFunctionInfo

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 41 · function

```
SFunctionSelector::FFunctionInfo::FFunctionInfo()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1109641"></a>

## SFunctionSelector::OnGenerateDelegateMenu

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 50 · prototype

```
TSharedRef<SWidget> SFunctionSelector::OnGenerateDelegateMenu()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109625)

<a id="sym-1109642"></a>

## SFunctionSelector::FillPropertyMenu

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 51 · prototype

```
void SFunctionSelector::FillPropertyMenu(FMenuBuilder & MenuBuilder,UStruct * OwnerStruct)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109626)

<a id="sym-1109643"></a>

## SFunctionSelector::GetCurrentBindingText

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 53 · prototype

```
FText SFunctionSelector::GetCurrentBindingText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109628)

<a id="sym-1109644"></a>

## SFunctionSelector::CanReset

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 55 · prototype

```
bool SFunctionSelector::CanReset()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109629)

<a id="sym-1109645"></a>

## SFunctionSelector::HandleRemoveBinding

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 56 · prototype

```
void SFunctionSelector::HandleRemoveBinding()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109630)

<a id="sym-1109646"></a>

## SFunctionSelector::HandleAddFunctionBinding

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 58 · prototype

```
void SFunctionSelector::HandleAddFunctionBinding(TSharedPtr<FFunctionInfo> SelectedFunction)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109631)

<a id="sym-1109647"></a>

## SFunctionSelector::HandleCreateAndAddBinding

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 60 · prototype

```
void SFunctionSelector::HandleCreateAndAddBinding()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109632)

<a id="sym-1109648"></a>

## SFunctionSelector::GotoFunction

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 61 · prototype

```
void SFunctionSelector::GotoFunction(UEdGraph * FunctionGraph)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109635)

<a id="sym-1109649"></a>

## SFunctionSelector::GetGotoBindingVisibility

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 63 · prototype

```
EVisibility SFunctionSelector::GetGotoBindingVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109633)

<a id="sym-1109650"></a>

## SFunctionSelector::HandleGotoBindingClicked

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 65 · prototype

```
FReply SFunctionSelector::HandleGotoBindingClicked()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109634)

<a id="sym-1109651"></a>

## SFunctionSelector::ForEachBindableFunction

Source/Editor/UMGEditor/Private/Details/SFunctionSelector.h, строка 70 · prototype

```
void SFunctionSelector::ForEachBindableFunction(UClass * FromClass,Predicate Pred) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109624)

<a id="sym-1109652"></a>

## FUIComponentListItem::FUIComponentListItem

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 36 · function

```
FUIComponentListItem::FUIComponentListItem(UUIComponent * InComponent,UWidget * InWidget)
```

AST · строки 36–39

```
37 Инициализирует — : Component(InComponent), Widget(InWidget)
39 Пустое тело функции.
```

<a id="sym-1109653"></a>

## FUIComponentDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 48 · prototype

```
FUIComponentDragDropOp::DRAG_DROP_OPERATOR_TYPE(FUIComponentDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1109654"></a>

## FUIComponentDragDropOp::New

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 54 · function

```
TSharedRef<FUIComponentDragDropOp> FUIComponentDragDropOp::New(const TSharedPtr<FUIComponentListItem> & InListItem,FText InDragText)
```

AST · строки 54–63

```
56 Объявляет — TSharedRef<FUIComponentDragDropOp> Operation = MakeShared<FUIComponentDragDropOp>();
57 Записывает в Operation->ListItem значение InListItem
58 Записывает в Operation->DefaultHoverText значение InDragText
59 Записывает в Operation->CurrentHoverText значение InDragText
60 Вызывает Operation->Construct()
62 Возвращает Operation
```

<a id="sym-1109655"></a>

## SUIComponentListItem::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 69 · function

```
SUIComponentListItem::SLATE_BEGIN_ARGS(SUIComponentListView)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1109656"></a>

## SUIComponentListItem::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 70 · function

```
SUIComponentListItem::SLATE_END_ARGS()
```

Границы Ctags · строки 70–94

```
74 Записывает в ListItem значение InListItem
75 Записывает в BlueprintEditor значение InBlueprintEditor
77 Вызывает STableRow<TSharedPtr<FUIComponentListItem>>::Construct( STableRow<TSharedPtr<FUIComponentListItem>>::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .Padding(FMargin(3.0f, 2.0f)) .OnDragDetected(this, &SUIComponentListItem::OnDragDetected) .OnCanAcceptDrop(this, &SUIComponentListItem::OnCanAcceptDrop) .OnAcceptDrop(this, &SUIComponentListItem::OnAcceptDrop) .Content() [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Font(FCoreStyle::Get().GetFontStyle("NormalFont")) .Text(this, &SUIComponentListItem::GetComponentName) .IsReadOnly(true) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .IsSelected(this, &SUIComponentListItem::IsSelectedExclusively) ], InOwnerTableView)
```

<a id="sym-1109657"></a>

## SUIComponentListItem::BeginRename

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 96 · function

```
void SUIComponentListItem::BeginRename()
```

Передаёт управление InlineTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-1109658"></a>

## SUIComponentListItem::GetComponentName

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 103 · function

```
FText SUIComponentListItem::GetComponentName() const
```

AST · строки 103–114

```
105 Если ( TSharedPtr<FUIComponentListItem> Item = ListItem.Pin() )
107   Если (Item->Component != nullptr)
109     Возвращает Item->Component->GetClass()->GetDisplayNameText()
113 Возвращает FText::GetEmpty()
```

<a id="sym-1109659"></a>

## SUIComponentListItem::OnDragDetected

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 117 · function

```
FReply SUIComponentListItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 117–126

```
119 Объявляет — TSharedPtr<FUIComponentListItem> ListItemPinned = ListItem.Pin();
120 Если (ListItemPinned.IsValid())
122   Объявляет — FText DefaultText = LOCTEXT("DefaultDragDropFormat", "Move 1 item(s)");
123   Возвращает FReply::Handled().BeginDragDrop(FUIComponentDragDropOp::New(ListItemPinned, DefaultText))
125 Возвращает FReply::Unhandled()
```

<a id="sym-1109660"></a>

## SUIComponentListItem::OnCanAcceptDrop

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 129 · function

```
TOptional<EItemDropZone> SUIComponentListItem::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FUIComponentListItem> InListItem)
```

AST · строки 129–145

```
131 Объявляет — TSharedPtr<FUIComponentDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FUIComponentDragDropOp>();
132 Если (DragDropOp.IsValid())
134   Если (InItemDropZone == EItemDropZone::OntoItem)
136     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
138   Иначе
140     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Ok"))
142   Возвращает InItemDropZone
144 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1109661"></a>

## SUIComponentListItem::OnAcceptDrop

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 148 · function

```
FReply SUIComponentListItem::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FUIComponentListItem> InListItem)
```

AST · строки 148–185

```
150 Объявляет — TSharedPtr<FUIComponentDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FUIComponentDragDropOp>();
151 Если (DragDropOp.IsValid() && DragDropOp->ListItem.IsValid() && DragDropOp->ListItem->Component != nullptr && InListItem.IsValid() && InListItem->Component != nullptr && DragDropOp->ListItem->Component != InListItem->Component && InListItem->Widget != nullptr )
161   Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin();
162   Если (UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor ? WidgetBlueprintEditor->GetWidgetBlueprintObj() : nullptr)
166     Объявляет — const bool bMoveAfter = InItemDropZone == EItemDropZone::BelowItem;
168     Объявляет — FText MoveErrorMessage;
169     Если (!FUIComponentUtils::MoveComponent(WidgetBlueprintEditor.Get(), WidgetBlueprint, DragDropOp->ListItem->Component.Get()->GetClass(), InListItem->Component.Get()->GetClass(), InListItem->Widget.Get()->GetFName(), bMoveAfter, MoveErrorMessage ))
178       Вызывает UE_LOGF(LogUMGEditor, Error, "%ls", *MoveErrorMessage.ToString())
181     Возвращает FReply::Handled()
184 Возвращает FReply::Unhandled()
```

<a id="sym-1109662"></a>

## SUIComponentView::~SUIComponentView

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 193 · function

```
SUIComponentView::~SUIComponentView()
```

AST · строки 193–201

```
195 Если (TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin())
197   Вызывает WidgetBlueprintEditorPin->OnWidgetPreviewReady.RemoveAll(this)
198   Вызывает WidgetBlueprintEditorPin->OnSelectedWidgetsChanged.RemoveAll(this)
199   Вызывает WidgetBlueprintEditorPin->GetOnWidgetBlueprintTransaction().RemoveAll(this)
```

<a id="sym-1109663"></a>

## SUIComponentView::Construct

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 203 · function

```
void SUIComponentView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 203–250

```
205 Записывает в BlueprintEditor значение InBlueprintEditor
207 Вызывает InBlueprintEditor->GetOnWidgetBlueprintTransaction().AddSP(this, &SUIComponentView::OnWidgetBlueprintTransaction)
208 Вызывает InBlueprintEditor->OnSelectedWidgetsChanged.AddSP(this, &SUIComponentView::OnEditorSelectionChanged)
209 Вызывает InBlueprintEditor->OnWidgetPreviewReady.AddSP(this, &SUIComponentView::OnWidgetPreviewReady)
211 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(4.0f, 0.0f) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddComponentLabel", "Add Component")) .ToolTipText(LOCTEXT("AddComponentToolTip", "Add a Component to this widget.")) .OnClicked(this, &SUIComponentView::OnAddComponentButtonClicked) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(4.f) [ SNew(SBox) .MinDesiredHeight(60) [ SNew(SScrollBorder, ComponentListView.ToSharedRef()) [ SAssignNew(ComponentListView, SUIComponentListView) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SUIComponentView::OnGenerateWidgetForComponent) .OnContextMenuOpening(this, &SUIComponentView::OnContextMenuOpening) .ListItemsSource(&Components) ] ] ] ] ]
248 Вызывает UpdateComponentList()
249 Вызывает CreateCommandList()
```

<a id="sym-1109664"></a>

## SUIComponentView::CreateCommandList

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 252 · function

```
void SUIComponentView::CreateCommandList()
```

AST · строки 252–261

```
254 Записывает в CommandList значение MakeShareable(new FUICommandList)
256 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SUIComponentView::OnDeleteSelectedComponent), FCanExecuteAction::CreateSP(this, &SUIComponentView::CanExecuteDeleteSelectedComponent) )
```

<a id="sym-1109665"></a>

## SUIComponentView::OnKeyDown

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 263 · function

```
FReply SUIComponentView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 263–272

```
265 Объявляет — FReply Reply = FReply::Unhandled();
266 Если (CommandList->ProcessCommandBindings(InKeyEvent))
268   Записывает в Reply значение FReply::Handled()
271 Возвращает Reply
```

<a id="sym-1109666"></a>

## SUIComponentView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 274 · function

```
void SUIComponentView::OnEditorSelectionChanged()
```

Передаёт управление UpdateComponentList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 274–278

```
277 Вызывает UpdateComponentList()
```

<a id="sym-1109667"></a>

## SUIComponentView::OnWidgetPreviewReady

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 279 · function

```
void SUIComponentView::OnWidgetPreviewReady()
```

Передаёт управление UpdateComponentList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–283

```
282 Вызывает UpdateComponentList()
```

<a id="sym-1109668"></a>

## SUIComponentView::OnWidgetBlueprintTransaction

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 285 · function

```
void SUIComponentView::OnWidgetBlueprintTransaction()
```

AST · строки 285–289

```
287 Объявляет — TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditorPin = BlueprintEditor.Pin();
288 Вызывает UpdateComponentList()
```

<a id="sym-1109669"></a>

## SUIComponentView::OnAddComponentButtonClicked

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 291 · function

```
FReply SUIComponentView::OnAddComponentButtonClicked()
```

AST · строки 291–335

```
293 Если (const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin())
296   Объявляет — TSet<const UClass*> ExistingComponentClasses;
297   Если (const UUserWidget* PreviewUserWidget = WidgetBlueprintEditor->GetPreview())
299     Если (const UUIComponentUserWidgetExtension* Extension = PreviewUserWidget->GetExtension<UUIComponentUserWidgetExtension>())
301       Если (UWidget* SelectedWidget = GetSelectedWidget())
303         Перебор — for (const UUIComponent* Component : Extension->GetComponentsFor(SelectedWidget))
305           Если (Component)
307             Вызывает ExistingComponentClasses.Add(Component->GetClass())
314   Объявляет — UClass* ChosenClass = nullptr;
315   Объявляет — const FText TitleText = LOCTEXT("AddComponentClassPickerTitle", "Pick a component to add to the widget.");
316   Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, FUIComponentUtils::CreateClassViewerInitializationOptions(ExistingComponentClasses), ChosenClass, UUIComponent::StaticClass());
317   Если (ChosenClass)
319     Объявляет — const TSet<FWidgetReference>& SelectedWidgets = WidgetBlueprintEditor->GetSelectedWidgets();
320     Перебор — for (const FWidgetReference& SelectedObject : SelectedWidgets)
322       Если (const UWidget* SelectedWidget = Cast<UWidget>(SelectedObject.GetPreview()))
324         Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj();
325         Объявляет — FText AddErrorMessage;
326         Если (!FUIComponentUtils::AddComponent(WidgetBlueprintEditor.Get(), WidgetBlueprint, ChosenClass, SelectedWidget->GetFName(), AddErrorMessage))
328           Вызывает UE_LOGF(LogUMGEditor, Error, "%ls", *AddErrorMessage.ToString())
334 Возвращает FReply::Handled()
```

<a id="sym-1109670"></a>

## SUIComponentView::OnContextMenuOpening

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 337 · function

```
TSharedPtr<SWidget> SUIComponentView::OnContextMenuOpening()
```

AST · строки 337–348

```
339 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
341 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("Edit", "Edit"))
343 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
345 Вызывает MenuBuilder.EndSection()
347 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1109671"></a>

## SUIComponentView::CanExecuteDeleteSelectedComponent

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 350 · function

```
bool SUIComponentView::CanExecuteDeleteSelectedComponent() const
```

AST · строки 350–359

```
352 Если (ComponentListView)
355   Возвращает ComponentListView->GetNumItemsSelected() > 0
358 Возвращает false
```

<a id="sym-1109672"></a>

## SUIComponentView::OnDeleteSelectedComponent

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 361 · function

```
void SUIComponentView::OnDeleteSelectedComponent()
```

AST · строки 361–386

```
363 Если (!ComponentListView)
365   Завершает вызов без значения
368 Если (const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin())
370   Если (UWidget* SelectedWidget = GetSelectedWidget())
372     Перебор — for (TSharedPtr<FUIComponentListItem>& Item : ComponentListView->GetSelectedItems())
374       Если (Item && Item->Component != nullptr)
376         Объявляет — UWidgetBlueprint* WidgetBlueprint = WidgetBlueprintEditor->GetWidgetBlueprintObj();
377         Объявляет — FText RemoveErrorMessage;
378         Если (!FUIComponentUtils::RemoveComponent(WidgetBlueprintEditor.Get(), WidgetBlueprint, Item->Component->GetClass(), SelectedWidget->GetFName(), RemoveErrorMessage))
380           Вызывает UE_LOGF(LogUMGEditor, Error, "%ls", *RemoveErrorMessage.ToString())
```

<a id="sym-1109673"></a>

## SUIComponentView::OnGenerateWidgetForComponent

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 388 · function

```
TSharedRef<ITableRow> SUIComponentView::OnGenerateWidgetForComponent(TSharedPtr<FUIComponentListItem> InListItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 388–391

```
390 Возвращает SNew(SUIComponentListItem, InOwnerTableView, BlueprintEditor.Pin(), InListItem)
```

<a id="sym-1109674"></a>

## SUIComponentView::GetSelectedWidget

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 393 · function

```
UWidget * SUIComponentView::GetSelectedWidget() const
```

AST · строки 393–407

```
395 Объявляет — UWidget* SelectedPreviewWidget = nullptr;
396 Если (const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin())
398   Объявляет — const TSet<FWidgetReference>& SelectedWidgets = WidgetBlueprintEditor->GetSelectedWidgets();
399   Если (SelectedWidgets.Num() == 1)
402     Объявляет — const TSet<FWidgetReference>::TConstIterator SetIt(SelectedWidgets);
403     Записывает в SelectedPreviewWidget значение SetIt->GetPreview()
406 Возвращает SelectedPreviewWidget
```

<a id="sym-1109675"></a>

## SUIComponentView::UpdateComponentList

Source/Editor/UMGEditor/Private/Details/SUIComponentView.cpp, строка 409 · function

```
void SUIComponentView::UpdateComponentList()
```

AST · строки 409–433

```
411 Вызывает Components.Reset()
413 Если (const TSharedPtr<FWidgetBlueprintEditor> WidgetBlueprintEditor = BlueprintEditor.Pin())
415   Объявляет — UWidget* SelectedPreviewWidget = GetSelectedWidget();
416   Объявляет — const UUserWidget* PreviewUserWidget = WidgetBlueprintEditor->GetPreview();
417   Объявляет — const UUIComponentUserWidgetExtension* UserWidgetExtension = PreviewUserWidget? PreviewUserWidget->GetExtension<UUIComponentUserWidgetExtension>() : nullptr;
419   Если (SelectedPreviewWidget && UserWidgetExtension)
421     Объявляет — TArray<UUIComponent*> ListOfComponents = UserWidgetExtension->GetComponentsFor(SelectedPreviewWidget);
422     Вызывает Components.Reserve(ListOfComponents.Num())
423     Перебор — for (UUIComponent* Component : ListOfComponents)
425       Вызывает Components.Emplace(MakeShared<FUIComponentListItem>(Component, SelectedPreviewWidget))
429 Если (ComponentListView.IsValid())
431   Вызывает ComponentListView->RequestListRefresh()
```

<a id="sym-1109676"></a>

## SUIComponentView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 20 · function

```
SUIComponentView::SLATE_BEGIN_ARGS(SUIComponentView)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1109677"></a>

## SUIComponentView::~SUIComponentView

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 23 · prototype

```
SLATE_END_ARGS () SUIComponentView::~SUIComponentView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1109678"></a>

## SUIComponentView::Construct

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 25 · prototype

```
void SUIComponentView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109663)

<a id="sym-1109679"></a>

## SUIComponentView::CreateCommandList

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 26 · prototype

```
void SUIComponentView::CreateCommandList()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109664)

<a id="sym-1109680"></a>

## SUIComponentView::OnKeyDown

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 28 · prototype

```
FReply SUIComponentView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109665)

<a id="sym-1109681"></a>

## SUIComponentView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 31 · prototype

```
void SUIComponentView::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109666)

<a id="sym-1109682"></a>

## SUIComponentView::OnWidgetPreviewReady

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 32 · prototype

```
void SUIComponentView::OnWidgetPreviewReady()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109667)

<a id="sym-1109683"></a>

## SUIComponentView::OnWidgetBlueprintTransaction

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 33 · prototype

```
void SUIComponentView::OnWidgetBlueprintTransaction()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109668)

<a id="sym-1109684"></a>

## SUIComponentView::OnAddComponentButtonClicked

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 35 · prototype

```
FReply SUIComponentView::OnAddComponentButtonClicked()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109669)

<a id="sym-1109685"></a>

## SUIComponentView::OnContextMenuOpening

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 37 · prototype

```
TSharedPtr<SWidget> SUIComponentView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109670)

<a id="sym-1109686"></a>

## SUIComponentView::CanExecuteDeleteSelectedComponent

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 39 · prototype

```
bool SUIComponentView::CanExecuteDeleteSelectedComponent() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109671)

<a id="sym-1109687"></a>

## SUIComponentView::OnDeleteSelectedComponent

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 40 · prototype

```
void SUIComponentView::OnDeleteSelectedComponent()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109672)

<a id="sym-1109688"></a>

## SUIComponentView::OnGenerateWidgetForComponent

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 42 · prototype

```
TSharedRef<ITableRow> SUIComponentView::OnGenerateWidgetForComponent(TSharedPtr<FUIComponentListItem> InListItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109673)

<a id="sym-1109689"></a>

## SUIComponentView::GetSelectedWidget

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 44 · prototype

```
UWidget * SUIComponentView::GetSelectedWidget() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109674)

<a id="sym-1109690"></a>

## SUIComponentView::UpdateComponentList

Source/Editor/UMGEditor/Private/Details/SUIComponentView.h, строка 45 · prototype

```
void SUIComponentView::UpdateComponentList()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109675)

<a id="sym-1109691"></a>

## SWidgetDetailsView::Construct

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 42 · function

```
void SWidgetDetailsView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 42–216

```
44 Записывает в BlueprintEditor значение InBlueprintEditor
47 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
49 Объявляет — FDetailsViewArgs DetailsViewArgs;
50 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
51 Записывает в DetailsViewArgs.bHideSelectionTip значение true
52 Записывает в DetailsViewArgs.NotifyHook значение this
54 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
57 Если (FWidgetBlueprintEditorUtils::GetRelevantSettings(BlueprintEditor)->bEnableWidgetAnimationEditor)
59   Объявляет — TSharedRef<IDetailKeyframeHandler> KeyframeHandler = MakeShareable(new FUMGDetailKeyframeHandler(InBlueprintEditor));
60   Вызывает PropertyView->SetKeyframeHandler(KeyframeHandler)
64 Объявляет — TSharedRef<FDetailWidgetExtensionHandler> BindingHandler = MakeShareable( new FDetailWidgetExtensionHandler( InBlueprintEditor ) );
65 Вызывает PropertyView->SetExtensionHandler(BindingHandler)
68 Вызывает PropertyView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SWidgetDetailsView::IsPropertyVisible))
71 Вызывает PropertyView->SetOnObjectArrayChanged(FOnObjectArrayChanged::CreateSP(this, &SWidgetDetailsView::OnPropertyViewObjectArrayChanged))
73 Вызывает PropertyView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SWidgetDetailsView::IsDetailsPanelEditingAllowed))
75 Объявляет — TSharedRef<SWidget> IsVariableCheckbox = SNew(SCheckBox) .IsChecked(this, &SWidgetDetailsView::GetIsVariable) .OnCheckStateChanged(this, &SWidgetDetailsView::HandleIsVariableChanged) .IsEnabled(this, &SWidgetDetailsView::IsDetailsPanelEditingAllowed) .Padding(FMargin(3.0f, 1.0f, 18.0f, 1.0f)) .AddMetaData<FTagMetaData>(TEXT("Details.IsVariable")) [ SNew(STextBlock) .Text(LOCTEXT("IsVariable", "Is Variable")) ];
87 Объявляет — const UWidgetEditingProjectSettings* UMGEditorProjectSettings = FWidgetBlueprintEditorUtils::GetRelevantSettings(InBlueprintEditor);
88 Объявляет — const bool bEnableUIComponent = UMGEditorProjectSettings ? UMGEditorProjectSettings->bEnableUIComponentsProperty : true;
90 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SAssignNew(BorderArea, SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) .Visibility(this, &SWidgetDetailsView::GetCategoryAreaVisibility) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("UMGEditor.CategoryIcon"))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(SBox) .WidthOverride(200.0f) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .SelectAllTextWhenFocused(true) .ToolTipText(LOCTEXT("CategoryToolTip", "Sets the category of the widget")) .HintText(LOCTEXT("Category", "Category")) .Text(this, &SWidgetDetailsView::GetCategoryText) .OnTextCommitted(this, &SWidgetDetailsView::HandleCategoryTextCommitted) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) .Visibility(this, &SWidgetDetailsView::GetNameAreaVisibility) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SWidgetDetailsView::GetNameIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(SBox) .WidthOverride(200.0f) .VAlign(VAlign_Center) [ SAssignNew(NameTextBox, SEditableTextBox) .SelectAllTextWhenFocused(true) .HintText(LOCTEXT("Name", "Name")) .Text(this, &SWidgetDetailsView::GetNameText) .IsEnabled(this, &SWidgetDetailsView::IsWidgetNameFieldEnabled) .OnTextChanged(this, &SWidgetDetailsView::HandleNameTextChanged) .OnTextCommitted(this, &SWidgetDetailsView::HandleNameTextCommitted) .AddMetaData<FTagMetaData>(TEXT("Details.WidgetName")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ FWidgetBlueprintEditorUtils::GetRelevantSettings(BlueprintEditor)->bEnableMakeVariable ? IsVariableCheckbox : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(ClassLinkArea, SBox) ] ] // Only if not the user widget + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Fill) .Padding(bEnableUIComponent ? 4.0f : 0.0f, 0.0f) [ bEnableUIComponent ? SNew(SUIComponentView, InBlueprintEditor) .IsEnabled(this, &SWidgetDetailsView::IsWidgetNameFieldEnabled) .Visibility(this, &SWidgetDetailsView::GetComponentAreaVisibility) : SNullWidget::NullWidget ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ PropertyView.ToSharedRef() ] ]
209 Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanging.AddRaw(this, &SWidgetDetailsView::OnEditorSelectionChanging)
210 Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanged.AddRaw(this, &SWidgetDetailsView::OnEditorSelectionChanged)
212 Вызывает RegisterCustomizations()
215 Вызывает OnEditorSelectionChanged()
```

<a id="sym-1109692"></a>

## SWidgetDetailsView::~SWidgetDetailsView

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 218 · function

```
SWidgetDetailsView::~SWidgetDetailsView()
```

AST · строки 218–237

```
220 Если ( BlueprintEditor.IsValid() )
222   Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanging.RemoveAll(this)
223   Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanged.RemoveAll(this)
227 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("Widget"))
228 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("WidgetChild"))
229 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("WidgetNavigation"))
230 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("PanelSlot"))
231 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("EHorizontalAlignment"))
232 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("EVerticalAlignment"))
233 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("SlateChildSize"))
234 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("SlateBrush"))
235 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("SlateFontInfo"))
236 Вызывает PropertyView->UnregisterInstancedCustomPropertyTypeLayout(TEXT("ETextJustify"))
```

<a id="sym-1109693"></a>

## SWidgetDetailsView::RegisterCustomizations

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 239 · function

```
void SWidgetDetailsView::RegisterCustomizations()
```

AST · строки 239–268

```
241 Вызывает check(BlueprintEditor.Pin())
242 Объявляет — TSharedRef<FWidgetBlueprintEditor> BlueprintEditorRef = BlueprintEditor.Pin().ToSharedRef();
244 Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UWidget::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintWidgetCustomization::MakeInstance, BlueprintEditorRef, BlueprintEditorRef->GetBlueprintObj()))
245 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("Widget"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWidgetTypeCustomization::MakeInstance, BlueprintEditorRef), nullptr)
246 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("WidgetChild"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWidgetChildTypeCustomization::MakeInstance, BlueprintEditor.Pin().ToSharedRef()), nullptr)
247 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("WidgetNavigation"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWidgetNavigationCustomization::MakeInstance, BlueprintEditorRef))
248 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("PanelSlot"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCanvasSlotCustomization::MakeInstance, BlueprintEditorRef->GetBlueprintObj()))
249 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("EHorizontalAlignment"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FHorizontalAlignmentCustomization::MakeInstance))
250 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("EVerticalAlignment"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FVerticalAlignmentCustomization::MakeInstance))
251 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("SlateChildSize"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateChildSizeCustomization::MakeInstance))
252 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("SlateBrush"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateBrushStructCustomization::MakeInstance, false))
253 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("SlateFontInfo"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSlateFontInfoStructCustomization::MakeInstance))
254 Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(TEXT("ETextJustify"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTextJustifyCustomization::MakeInstance))
256 Объявляет — TWeakPtr<FWidgetBlueprintEditor> WeakBlueprintEditor = BlueprintEditor;
257 Объявляет — IUMGEditorModule& UMGEditorModule = FModuleManager::LoadModuleChecked<IUMGEditorModule>("UMGEditor");
258 Перебор — for (const IUMGEditorModule::FCustomPropertyTypeLayout& Layout : UMGEditorModule.GetAllInstancedCustomPropertyTypeLayout())
260   Если (Layout.Type.GetAssetName().IsValid() && Layout.Delegate.IsBound())
262     Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(Layout.Type.GetAssetName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([LocalDelegate = Layout.Delegate, WeakBlueprintEditor] { return LocalDelegate.Execute(WeakBlueprintEditor); }))
```

<a id="sym-1109694"></a>

## SWidgetDetailsView::RegisterCustomizations::__anon40b3d5220102

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 263 · function

```
SWidgetDetailsView::RegisterCustomizations::__anon40b3d5220102
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [LocalDelegate = Layout.Delegate, WeakBlueprintEditor]
264 Возвращает LocalDelegate.Execute(WeakBlueprintEditor)
```

<a id="sym-1109695"></a>

## SWidgetDetailsView::OnEditorSelectionChanging

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 270 · function

```
void SWidgetDetailsView::OnEditorSelectionChanging()
```

AST · строки 270–278

```
272 Вызывает ClearFocusIfOwned()
276 Вызывает SelectedObjects.Empty()
277 Вызывает PropertyView->SetObjects(SelectedObjects)
```

<a id="sym-1109696"></a>

## SWidgetDetailsView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 280 · function

```
void SWidgetDetailsView::OnEditorSelectionChanged()
```

AST · строки 280–327

```
283 Вызывает SelectedObjects.Empty()
284 Вызывает PropertyView->SetObjects(SelectedObjects)
286 Объявляет — TOptional<bool> bIsWidgetSelection;
289 Объявляет — const TSet<FWidgetReference>& SelectedWidgets = BlueprintEditor.Pin()->GetSelectedWidgets();
290 Перебор — for ( const FWidgetReference& WidgetRef : SelectedWidgets )
294   Вызывает SelectedObjects.Add(WidgetRef.GetPreview())
295   Записывает в bIsWidgetSelection значение true
299 Объявляет — const TSet<TWeakObjectPtr<UObject>>& Selection = BlueprintEditor.Pin()->GetSelectedObjects();
300 Перебор — for ( const TWeakObjectPtr<UObject> Selected : Selection )
302   Если ( UObject* S = Selected.Get() )
304     Вызывает SelectedObjects.Add(S)
305     Записывает в bIsWidgetSelection значение bIsWidgetSelection.Get(true) && Cast<UWidget>(S) != nullptr
309 Вызывает BorderArea->SetVisibility(bIsWidgetSelection.Get(false) ? EVisibility::Visible : EVisibility::Collapsed)
312 Если ( SelectedObjects.Num() == 1 && SelectedObjects[0].IsValid() )
314   Объявляет — FEditorClassUtils::FSourceLinkParams SourceLinkParams;
315   Записывает в SourceLinkParams.bUseDefaultFormat значение true
317   Вызывает ClassLinkArea->SetContent(FEditorClassUtils::GetSourceLink(SelectedObjects[0]->GetClass(), SourceLinkParams))
319 Иначе
321   Вызывает ClassLinkArea->SetContent(SNullWidget::NullWidget)
325 Объявляет — const bool bForceRefresh = false;
326 Вызывает PropertyView->SetObjects(SelectedObjects, bForceRefresh)
```

<a id="sym-1109697"></a>

## SWidgetDetailsView::OnPropertyViewObjectArrayChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 329 · function

```
void SWidgetDetailsView::OnPropertyViewObjectArrayChanged(const FString & InTitle,const TArray<UObject * > & InObjects)
```

AST · строки 329–348

```
332 Объявляет — UBlueprint* UMGBlueprint = BlueprintEditor.Pin()->GetBlueprintObj();
333 Если (UMGBlueprint)
335   Объявляет — UPackage* UMGPackage = UMGBlueprint->GetOutermost();
336   Если (UMGPackage)
338     Объявляет — TMap<TWeakObjectPtr<UObject>, TWeakObjectPtr<UPackage>> ObjectToPackageMapping;
340     Перебор — for (const TWeakObjectPtr<UObject> Object : InObjects)
342       Вызывает ObjectToPackageMapping.Add(Object, UMGPackage)
345     Вызывает PropertyView->SetObjectPackageOverrides(ObjectToPackageMapping)
```

<a id="sym-1109698"></a>

## SWidgetDetailsView::ClearFocusIfOwned

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 350 · function

```
void SWidgetDetailsView::ClearFocusIfOwned()
```

AST · строки 350–364

```
352 Объявляет — static bool bIsReentrant = false;
353 Если ( !bIsReentrant )
355   Записывает в bIsReentrant значение true
358   Если ( FSlateApplication::Get().HasFocusedDescendants(AsShared()) )
360     Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
362   Записывает в bIsReentrant значение false
```

<a id="sym-1109699"></a>

## SWidgetDetailsView::IsDetailsPanelEditingAllowed

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 366 · function

```
bool SWidgetDetailsView::IsDetailsPanelEditingAllowed() const
```

AST · строки 366–379

```
368 Возвращает !SelectedObjects.ContainsByPredicate([](const TWeakObjectPtr<UObject> WeakObj) { if (UObject* ObjPtr = WeakObj.Get()) { if (UWidget* Widget = Cast<UWidget>(ObjPtr)) { return Widget->IsLockedInDesigner(); } } return false; })
```

<a id="sym-1109700"></a>

## SWidgetDetailsView::IsDetailsPanelEditingAllowed::__anon40b3d5220202

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 369 · function

```
SWidgetDetailsView::IsDetailsPanelEditingAllowed::__anon40b3d5220202(const TWeakObjectPtr<UObject> WeakObj)
```

Лямбда AST · строки 369–378

```
368 Захват лямбды — []
370 Если (UObject* ObjPtr = WeakObj.Get())
372   Если (UWidget* Widget = Cast<UWidget>(ObjPtr))
374     Возвращает Widget->IsLockedInDesigner()
377 Возвращает false
```

<a id="sym-1109701"></a>

## SWidgetDetailsView::IsWidgetNameFieldEnabled

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 381 · function

```
bool SWidgetDetailsView::IsWidgetNameFieldEnabled() const
```

AST · строки 381–384

```
383 Возвращает IsSingleObjectSelected() && IsDetailsPanelEditingAllowed()
```

<a id="sym-1109702"></a>

## SWidgetDetailsView::IsPropertyVisible

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 386 · function

```
bool SWidgetDetailsView::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 386–402

```
388 Объявляет — const FProperty& Property = PropertyAndParent.Property;
390 Объявляет — const bool bIsEditDefaultsOnly = Property.HasAnyPropertyFlags(CPF_DisableEditOnInstance);
391 Объявляет — const bool bIsEditInstanceOnly = Property.HasAnyPropertyFlags(CPF_DisableEditOnTemplate);
392 Если (bIsEditDefaultsOnly || bIsEditInstanceOnly)
395   Объявляет — const bool bIsCDOSelected = IsWidgetCDOSelected();
396   Если ((bIsEditDefaultsOnly && !bIsCDOSelected) || (bIsEditInstanceOnly && bIsCDOSelected))
398     Возвращает false
401 Возвращает true
```

<a id="sym-1109703"></a>

## SWidgetDetailsView::IsWidgetCDOSelected

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 404 · function

```
bool SWidgetDetailsView::IsWidgetCDOSelected() const
```

AST · строки 404–419

```
406 Если ( SelectedObjects.Num() == 1 )
408   Объявляет — UWidget* Widget = Cast<UWidget>(SelectedObjects[0].Get());
412   Если (Widget && Widget == BlueprintEditor.Pin()->GetPreview())
414     Возвращает true
418 Возвращает false
```

<a id="sym-1109704"></a>

## SWidgetDetailsView::GetNameAreaVisibility

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 421 · function

```
EVisibility SWidgetDetailsView::GetNameAreaVisibility() const
```

AST · строки 421–424

```
423 Возвращает IsWidgetCDOSelected() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1109705"></a>

## SWidgetDetailsView::GetCategoryAreaVisibility

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 426 · function

```
EVisibility SWidgetDetailsView::GetCategoryAreaVisibility() const
```

AST · строки 426–429

```
428 Возвращает IsWidgetCDOSelected() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1109706"></a>

## SWidgetDetailsView::GetComponentAreaVisibility

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 431 · function

```
EVisibility SWidgetDetailsView::GetComponentAreaVisibility() const
```

AST · строки 431–439

```
433 Если (IsWidgetCDOSelected() || SelectedObjects.Num() > 1)
435   Возвращает EVisibility::Collapsed
438 Возвращает EVisibility::Visible
```

<a id="sym-1109707"></a>

## SWidgetDetailsView::HandleCategoryTextCommitted

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 441 · function

```
void SWidgetDetailsView::HandleCategoryTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 441–471

```
443 Если ( SelectedObjects.Num() == 1 && !Text.IsEmptyOrWhitespace() )
445   Если ( UUserWidget* Widget = Cast<UUserWidget>(SelectedObjects[0].Get()) )
447     Вызывает ensureMsgf(IsWidgetCDOSelected(), TEXT("You can ony change the category if you are the preview widget."))
449     Объявляет — UUserWidget* WidgetCDO = Widget->GetClass()->GetDefaultObject<UUserWidget>();
450     Записывает в WidgetCDO->PaletteCategory значение Text
453     Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
454     Записывает в Blueprint->PaletteCategory значение Text.ToString()
457     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
460     Если (TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin())
462       Если (Editor->GetPreview())
464         Объявляет — TSet<UObject*> NewSelectedObjects;
465         Вызывает NewSelectedObjects.Add(Editor->GetPreview())
466         Вызывает Editor->SelectObjects(NewSelectedObjects)
```

<a id="sym-1109708"></a>

## SWidgetDetailsView::GetCategoryText

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 473 · function

```
FText SWidgetDetailsView::GetCategoryText() const
```

AST · строки 473–493

```
475 Если ( SelectedObjects.Num() == 1 )
477   Если ( UUserWidget* Widget = Cast<UUserWidget>(SelectedObjects[0].Get()) )
479     Объявляет — UUserWidget* WidgetCDO = Widget->GetClass()->GetDefaultObject<UUserWidget>();
480     Объявляет — FText Category = WidgetCDO->PaletteCategory;
481     Если ( Category.EqualToCaseIgnored(UUserWidget::StaticClass()->GetDefaultObject<UUserWidget>()->PaletteCategory) )
483       Возвращает FText::GetEmpty()
485     Иначе
487       Возвращает Category
492 Возвращает FText::GetEmpty()
```

<a id="sym-1109709"></a>

## SWidgetDetailsView::GetNameIcon

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 495 · function

```
const FSlateBrush * SWidgetDetailsView::GetNameIcon() const
```

AST · строки 495–511

```
497 Если (SelectedObjects.Num() == 1)
499   Объявляет — const UWidget* Widget = Cast<UWidget>(SelectedObjects[0].Get());
500   Если (Widget)
502     Объявляет — const UClass* WidgetClass = Widget->GetClass();
503     Если (WidgetClass)
505       Возвращает FSlateIconFinder::FindIconBrushForClass(WidgetClass)
510 Возвращает nullptr
```

<a id="sym-1109710"></a>

## SWidgetDetailsView::GetNameText

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 513 · function

```
FText SWidgetDetailsView::GetNameText() const
```

AST · строки 513–530

```
515 Если ( SelectedObjects.Num() == 1 )
517   Объявляет — UWidget* Widget = Cast<UWidget>(SelectedObjects[0].Get());
518   Если ( Widget )
520     Возвращает Widget->IsGeneratedName() ? FText::FromName(Widget->GetFName()) : Widget->GetLabelText()
524 Если (SelectedObjects.Num() > 1)
526   Возвращает LOCTEXT("MultipleWidgetsSelected", "Multiple Values")
529 Возвращает FText::GetEmpty()
```

<a id="sym-1109711"></a>

## SWidgetDetailsView::IsSingleObjectSelected

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 532 · function

```
bool SWidgetDetailsView::IsSingleObjectSelected() const
```

AST · строки 532–535

```
534 Возвращает SelectedObjects.Num() == 1
```

<a id="sym-1109712"></a>

## SWidgetDetailsView::HandleNameTextChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 537 · function

```
void SWidgetDetailsView::HandleNameTextChanged(const FText & Text)
```

AST · строки 537–558

```
539 Объявляет — FText OutErrorMessage;
540 Если ( HandleVerifyNameTextChanged(Text, OutErrorMessage) )
542   Записывает в OutErrorMessage значение FText::GetEmpty()
547 Объявляет — TWeakPtr<SEditableTextBox> WeakNameTextBox = NameTextBox;
548 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda( [OutErrorMessage = MoveTemp(OutErrorMessage), WeakNameTextBox = MoveTemp(WeakNameTextBox)](double InCurrentTime, float InDeltaTime) { if (TSharedPtr<SEditableTextBox> NameTextBox = WeakNameTextBox.Pin()) { NameTextBox->SetError(OutErrorMessage); } return EActiveTimerReturnType::Stop; }) )
```

<a id="sym-1109713"></a>

## SWidgetDetailsView::HandleNameTextChanged::__anon40b3d5220302

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 550 · function

```
SWidgetDetailsView::HandleNameTextChanged::__anon40b3d5220302(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 550–556

```
549 Захват лямбды — [OutErrorMessage = MoveTemp(OutErrorMessage), WeakNameTextBox = MoveTemp(WeakNameTextBox)]
551 Если (TSharedPtr<SEditableTextBox> NameTextBox = WeakNameTextBox.Pin())
553   Вызывает NameTextBox->SetError(OutErrorMessage)
555 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1109714"></a>

## SWidgetDetailsView::HandleVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 560 · function

```
bool SWidgetDetailsView::HandleVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 560–576

```
562 Если ( SelectedObjects.Num() == 1 )
564   Объявляет — UWidget* PreviewWidget = Cast<UWidget>(SelectedObjects[0].Get());
566   Объявляет — TSharedRef<class FWidgetBlueprintEditor> BlueprintEditorRef = BlueprintEditor.Pin().ToSharedRef();
568   Объявляет — FWidgetReference WidgetRef = BlueprintEditorRef->GetReferenceFromPreview(PreviewWidget);
570   Возвращает FWidgetBlueprintEditorUtils::VerifyWidgetRename(BlueprintEditorRef, WidgetRef, InText, OutErrorMessage)
572 Иначе
574   Возвращает false
```

<a id="sym-1109715"></a>

## SWidgetDetailsView::HandleNameTextCommitted

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 578 · function

```
void SWidgetDetailsView::HandleNameTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 578–604

```
580 Объявляет — static bool IsReentrant = false;
582 Если ( !IsReentrant )
584   Записывает в IsReentrant значение true
585   Если ( SelectedObjects.Num() == 1 )
587     Объявляет — FText DummyText;
588     Если ( HandleVerifyNameTextChanged(Text, DummyText) )
590       Объявляет — UWidget* Widget = Cast<UWidget>(SelectedObjects[0].Get());
591       Если (Widget && !Widget->GetLabelText().EqualTo(Text))
593         Вызывает FWidgetBlueprintEditorUtils::RenameWidget(BlueprintEditor.Pin().ToSharedRef(), Widget->GetFName(), Text.ToString())
597   Записывает в IsReentrant значение false
599   Если (CommitType == ETextCommit::OnUserMovedFocus || CommitType == ETextCommit::OnCleared)
601     Вызывает NameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1109716"></a>

## SWidgetDetailsView::GetIsVariable

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 606 · function

```
ECheckBoxState SWidgetDetailsView::GetIsVariable() const
```

AST · строки 606–622

```
608 Объявляет — TOptional<ECheckBoxState> Result;
609 Перебор — for (const TWeakObjectPtr<UObject>& Obj : SelectedObjects)
611   Если (UWidget* Widget = Cast<UWidget>(Obj.Get()))
613     Объявляет — ECheckBoxState WidgetState = Widget->bIsVariable ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
614     Если (Result.IsSet() && WidgetState != Result.GetValue())
616       Возвращает ECheckBoxState::Undetermined
618     Записывает в Result значение WidgetState
621 Возвращает Result.IsSet() ? Result.GetValue() : ECheckBoxState::Unchecked
```

<a id="sym-1109717"></a>

## SWidgetDetailsView::HandleIsVariableChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 624 · function

```
void SWidgetDetailsView::HandleIsVariableChanged(ECheckBoxState CheckState)
```

AST · строки 624–660

```
626 Если (SelectedObjects.Num() > 0)
628   Объявляет — UWidgetBlueprint* Blueprint = BlueprintEditor.Pin()->GetWidgetBlueprintObj();
629   Вызывает check(Blueprint)
630   Объявляет — TSharedPtr<FWidgetBlueprintEditor> BPEditor = BlueprintEditor.Pin();
631   Вызывает check(BPEditor)
633   Объявляет — TArray<UWidget*, TInlineAllocator<16>> WidgetToModify;
634   Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
636     Если (UWidget* Widget = Cast<UWidget>(SelectedObject.Get()))
638       Вызывает check(Blueprint->WidgetTree)
639       Объявляет — FWidgetReference WidgetRef = BPEditor->GetReferenceFromTemplate(Blueprint->WidgetTree->FindWidget(Widget->GetFName()));
640       Если (WidgetRef.IsValid())
642         Вызывает WidgetToModify.Add(WidgetRef.GetTemplate())
643         Вызывает WidgetToModify.Add(WidgetRef.GetPreview())
648   Если (WidgetToModify.Num() > 0)
650     Объявляет — const FScopedTransaction Transaction(LOCTEXT("VariableToggle", "Variable Toggle"));
651     Перебор — for (UWidget* Widget : WidgetToModify)
653       Вызывает FWidgetBlueprintOperationUtils::ToggleWidgetAsVariable(Blueprint, Widget, CheckState == ECheckBoxState::Checked, false)
657     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-1109718"></a>

## SWidgetDetailsView::NotifyPreChange

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 664 · function

```
void SWidgetDetailsView::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 664–674

```
667 Если ( BlueprintEditor.Pin()->GetSequencer()->GetAutoChangeMode() == EAutoChangeMode::None )
669   Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
671   Объявляет — const bool bIsModify = true;
672   Вызывает Editor->MigrateFromChain(nullptr, PropertyAboutToChange, bIsModify)
```

<a id="sym-1109719"></a>

## SWidgetDetailsView::NotifyPostChange

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.cpp, строка 676 · function

```
void SWidgetDetailsView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

AST · строки 676–704

```
678 Объявляет — const static FName DesignerRebuildName("DesignerRebuild");
680 Если ( PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive && BlueprintEditor.Pin()->GetSequencer()->GetAutoChangeMode() == EAutoChangeMode::None )
682   Объявляет — TSharedPtr<FWidgetBlueprintEditor> Editor = BlueprintEditor.Pin();
684   Объявляет — const bool bIsModify = false;
685   Вызывает Editor->MigrateFromChain(&PropertyChangedEvent, PropertyThatChanged, bIsModify)
689   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BlueprintEditor.Pin()->GetBlueprintObj())
691   Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet)
693     Вызывает ClearFocusIfOwned()
699 Если ( PropertyChangedEvent.Property->HasMetaData(DesignerRebuildName) || PropertyThatChanged->GetActiveMemberNode()->GetValue()->HasMetaData(DesignerRebuildName) )
701   Объявляет — const bool bViewOnly = true;
702   Вызывает BlueprintEditor.Pin()->InvalidatePreview(bViewOnly)
```

<a id="sym-1109720"></a>

## SWidgetDetailsView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 22 · function

```
SWidgetDetailsView::SLATE_BEGIN_ARGS(SWidgetDetailsView)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1109721"></a>

## SWidgetDetailsView::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 23 · prototype

```
SWidgetDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1109722"></a>

## SWidgetDetailsView::~SWidgetDetailsView

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 26 · prototype

```
SWidgetDetailsView::~SWidgetDetailsView()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109692)

<a id="sym-1109723"></a>

## SWidgetDetailsView::GetPropertyView

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 29 · function

```
TSharedPtr<class IDetailsView> SWidgetDetailsView::GetPropertyView() const
```

AST · строки 29–29

```
29 Возвращает PropertyView
```

<a id="sym-1109724"></a>

## SWidgetDetailsView::NotifyPreChange

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 32 · prototype

```
void SWidgetDetailsView::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109718)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1109725"></a>

## SWidgetDetailsView::NotifyPostChange

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 33 · prototype

```
void SWidgetDetailsView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109719)

<a id="sym-1109726"></a>

## SWidgetDetailsView::RegisterCustomizations

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 38 · prototype

```
void SWidgetDetailsView::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109693)

Комментарий исходника

```
Registers the designer specific customizations
```

<a id="sym-1109727"></a>

## SWidgetDetailsView::OnEditorSelectionChanging

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 41 · prototype

```
void SWidgetDetailsView::OnEditorSelectionChanging()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109695)

Комментарий исходника

```
Handles the widget selection changing event in the editor, updates the details panel accordingly.
```

<a id="sym-1109728"></a>

## SWidgetDetailsView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 44 · prototype

```
void SWidgetDetailsView::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109696)

Комментарий исходника

```
Handles the widget selection changed event in the editor, updates the details panel accordingly.
```

<a id="sym-1109729"></a>

## SWidgetDetailsView::OnPropertyViewObjectArrayChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 47 · prototype

```
void SWidgetDetailsView::OnPropertyViewObjectArrayChanged(const FString & InTitle,const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109697)

Комментарий исходника

```
Handles the callback from the property detail view confirming the list of objects being edited has changed
```

<a id="sym-1109730"></a>

## SWidgetDetailsView::IsDetailsPanelEditingAllowed

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 49 · prototype

```
bool SWidgetDetailsView::IsDetailsPanelEditingAllowed() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109699)

<a id="sym-1109731"></a>

## SWidgetDetailsView::IsWidgetNameFieldEnabled

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 51 · prototype

```
bool SWidgetDetailsView::IsWidgetNameFieldEnabled() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109701)

<a id="sym-1109732"></a>

## SWidgetDetailsView::ClearFocusIfOwned

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 53 · prototype

```
void SWidgetDetailsView::ClearFocusIfOwned()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109698)

<a id="sym-1109733"></a>

## SWidgetDetailsView::IsPropertyVisible

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 55 · prototype

```
bool SWidgetDetailsView::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109702)

<a id="sym-1109734"></a>

## SWidgetDetailsView::IsWidgetCDOSelected

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 57 · prototype

```
bool SWidgetDetailsView::IsWidgetCDOSelected() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109703)

<a id="sym-1109735"></a>

## SWidgetDetailsView::GetNameAreaVisibility

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 59 · prototype

```
EVisibility SWidgetDetailsView::GetNameAreaVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109704)

<a id="sym-1109736"></a>

## SWidgetDetailsView::GetComponentAreaVisibility

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 61 · prototype

```
EVisibility SWidgetDetailsView::GetComponentAreaVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109706)

<a id="sym-1109737"></a>

## SWidgetDetailsView::GetNameIcon

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 63 · prototype

```
const FSlateBrush * SWidgetDetailsView::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109709)

<a id="sym-1109738"></a>

## SWidgetDetailsView::GetNameText

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 65 · prototype

```
FText SWidgetDetailsView::GetNameText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109710)

<a id="sym-1109739"></a>

## SWidgetDetailsView::IsSingleObjectSelected

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 67 · prototype

```
bool SWidgetDetailsView::IsSingleObjectSelected() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109711)

<a id="sym-1109740"></a>

## SWidgetDetailsView::HandleVerifyNameTextChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 69 · prototype

```
bool SWidgetDetailsView::HandleVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109714)

<a id="sym-1109741"></a>

## SWidgetDetailsView::HandleNameTextChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 71 · prototype

```
void SWidgetDetailsView::HandleNameTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109712)

<a id="sym-1109742"></a>

## SWidgetDetailsView::HandleNameTextCommitted

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 72 · prototype

```
void SWidgetDetailsView::HandleNameTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109715)

<a id="sym-1109743"></a>

## SWidgetDetailsView::GetIsVariable

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 74 · prototype

```
ECheckBoxState SWidgetDetailsView::GetIsVariable() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109716)

<a id="sym-1109744"></a>

## SWidgetDetailsView::HandleIsVariableChanged

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 76 · prototype

```
void SWidgetDetailsView::HandleIsVariableChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109717)

<a id="sym-1109745"></a>

## SWidgetDetailsView::GetCategoryAreaVisibility

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 78 · prototype

```
EVisibility SWidgetDetailsView::GetCategoryAreaVisibility() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109705)

<a id="sym-1109746"></a>

## SWidgetDetailsView::GetCategoryText

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 79 · prototype

```
FText SWidgetDetailsView::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109708)

<a id="sym-1109747"></a>

## SWidgetDetailsView::HandleCategoryTextCommitted

Source/Editor/UMGEditor/Private/Details/SWidgetDetailsView.h, строка 80 · prototype

```
void SWidgetDetailsView::HandleCategoryTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109707)

<a id="sym-1109748"></a>

## FWidgetPropertyDragDropHandler::FWidgetPropertyDragDropHandler

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.cpp, строка 15 · function

```
FWidgetPropertyDragDropHandler::FWidgetPropertyDragDropHandler(UWidget * InWidget,TSharedPtr<IPropertyHandle> InPropertyHandle,UWidgetBlueprint * InWidgetBP)
```

AST · строки 15–20

```
17 Записывает в OwnerWidget значение InWidget
18 Записывает в PropertyHandle значение InPropertyHandle
19 Записывает в WidgetBP значение InWidgetBP
```

<a id="sym-1109749"></a>

## FWidgetPropertyDragDropHandler::CreateDragDropOperation

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.cpp, строка 22 · function

```
TSharedPtr<FDragDropOperation> FWidgetPropertyDragDropHandler::CreateDragDropOperation() const
```

AST · строки 22–51

```
24 Если (!PropertyHandle.IsValid())
26   Возвращает MakeShared<FDragDropOperation>()
29 Объявляет — FProperty* WidgetProperty = PropertyHandle->GetProperty();
30 Если (WidgetProperty == nullptr)
32   Возвращает MakeShared<FDragDropOperation>()
34 Если (UWidget* WidgetPtr = OwnerWidget.Get())
36   Если (UWidgetBlueprint* WidgetBPPtr = WidgetBP.Get())
38     Объявляет — FCachedPropertyPath CachedPropertyPath(PropertyHandle->GeneratePathToProperty());
39     Вызывает CachedPropertyPath.Resolve(WidgetPtr)
40     Объявляет — TArray<FFieldVariant> FieldPath;
42     Цикл — for (int32 SegNum = 0; SegNum < CachedPropertyPath.GetNumSegments(); SegNum++)
44       Вызывает FieldPath.Add(CachedPropertyPath.GetSegment(SegNum).GetField())
46     Объявляет — TSharedPtr<FWidgetPropertyDragDropOp> DragOp = FWidgetPropertyDragDropOp::New(WidgetPtr, WidgetProperty->GetFName(), FieldPath, WidgetBPPtr);
47     Возвращает DragOp
50 Возвращает MakeShared<FDragDropOperation>()
```

<a id="sym-1109750"></a>

## FWidgetPropertyDragDropHandler::ComputeNewIndex

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.cpp, строка 53 · function

```
int32 FWidgetPropertyDragDropHandler::ComputeNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone)
```

AST · строки 53–56

```
55 Возвращает 0
```

<a id="sym-1109751"></a>

## FWidgetPropertyDragDropHandler::AcceptDrop

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.cpp, строка 58 · function

```
bool FWidgetPropertyDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-1109752"></a>

## FWidgetPropertyDragDropHandler::CanAcceptDrop

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.cpp, строка 63 · function

```
TOptional<EItemDropZone> FWidgetPropertyDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 63–66

```
65 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1109753"></a>

## FWidgetPropertyDragDropHandler::FWidgetPropertyDragDropHandler

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.h, строка 18 · prototype

```
FWidgetPropertyDragDropHandler::FWidgetPropertyDragDropHandler(UWidget * InWidget,TSharedPtr<IPropertyHandle> InPropertyHandle,UWidgetBlueprint * InWidgetBP)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109748)

<a id="sym-1109754"></a>

## FWidgetPropertyDragDropHandler::CreateDragDropOperation

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.h, строка 20 · prototype

```
TSharedPtr<FDragDropOperation> FWidgetPropertyDragDropHandler::CreateDragDropOperation() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109749)

<a id="sym-1109755"></a>

## FWidgetPropertyDragDropHandler::ComputeNewIndex

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.h, строка 22 · prototype

```
int32 FWidgetPropertyDragDropHandler::ComputeNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109750)

<a id="sym-1109756"></a>

## FWidgetPropertyDragDropHandler::AcceptDrop

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.h, строка 24 · prototype

```
bool FWidgetPropertyDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109751)

<a id="sym-1109757"></a>

## FWidgetPropertyDragDropHandler::CanAcceptDrop

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropHandler.h, строка 26 · prototype

```
TOptional<EItemDropZone> FWidgetPropertyDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109752)

<a id="sym-1109758"></a>

## FWidgetPropertyDragDropOp::FWidgetPropertyDragDropOp

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropOp.cpp, строка 11 · function

```
FWidgetPropertyDragDropOp::FWidgetPropertyDragDropOp()
```

AST · строки 11–16

```
12 Инициализирует — : OwnerWidget(nullptr) , WidgetBP(nullptr) , Transaction(nullptr)
15 Пустое тело функции.
```

<a id="sym-1109759"></a>

## FWidgetPropertyDragDropOp::OnDrop

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropOp.cpp, строка 18 · function

```
void FWidgetPropertyDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 18–25

```
20 Если (!bDropWasHandled)
22   Вызывает check(Transaction)
23   Вызывает Transaction->Cancel()
```

<a id="sym-1109760"></a>

## FWidgetPropertyDragDropOp::New

Source/Editor/UMGEditor/Private/Details/WidgetPropertyDragDropOp.cpp, строка 28 · function

```
TSharedRef<FWidgetPropertyDragDropOp> FWidgetPropertyDragDropOp::New(UWidget * InOwnerWidget,FName InPropertyName,TArray<FFieldVariant> InPropertyPath,UWidgetBlueprint * InWidgetBP)
```

AST · строки 28–41

```
30 Объявляет — TSharedRef<FWidgetPropertyDragDropOp> Operation = MakeShared<FWidgetPropertyDragDropOp>();
33 Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText = FText::FromName(InPropertyName)
34 Записывает в Operation->Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("Designer_DragWidgetProperty", "Drag Widget Property"))
35 Записывает в Operation->OwnerWidget значение InOwnerWidget
36 Записывает в Operation->DraggedPropertyPath значение InPropertyPath
37 Записывает в Operation->WidgetBP значение InWidgetBP
39 Вызывает Operation->Construct()
40 Возвращает Operation
```

<a id="sym-1109761"></a>

## FSelectedWidgetDragDropOp::~FSelectedWidgetDragDropOp

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.cpp, строка 11 · function

```
FSelectedWidgetDragDropOp::~FSelectedWidgetDragDropOp()
```

AST · строки 11–17

```
13 Если (bShowingMessage)
15   Вызывает Designer->PopDesignerMessage()
```

<a id="sym-1109762"></a>

## FSelectedWidgetDragDropOp::OnDrop

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.cpp, строка 19 · function

```
void FSelectedWidgetDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 19–23

```
21 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
22 Вызывает OnDragDropEnded.Broadcast()
```

<a id="sym-1109763"></a>

## FSelectedWidgetDragDropOp::New

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.cpp, строка 25 · function

```
TSharedRef<FSelectedWidgetDragDropOp> FSelectedWidgetDragDropOp::New(TSharedPtr<FWidgetBlueprintEditor> Editor,IUMGDesigner * InDesigner,const TArray<FDraggingWidgetReference> & InWidgets)
```

AST · строки 25–79

```
27 Объявляет — TSharedRef<FSelectedWidgetDragDropOp> Operation = MakeShareable(new FSelectedWidgetDragDropOp());
28 Записывает в Operation->bShowingMessage значение false
29 Записывает в Operation->Designer значение InDesigner
31 Перебор — for (const FDraggingWidgetReference& InDraggedWidget : InWidgets)
33   Объявляет — FItem DraggedWidget;
34   Записывает в DraggedWidget.bStayingInParent значение false
36   Если (UPanelWidget* PanelTemplate = InDraggedWidget.Widget.GetTemplate()->GetParent())
38     Записывает в DraggedWidget.ParentWidget значение Editor->GetReferenceFromTemplate(PanelTemplate)
39     Записывает в DraggedWidget.bStayingInParent значение PanelTemplate->LockToPanelOnDrag() || GetDefault<UWidgetDesignerSettings>()->bLockToPanelOnDragByDefault
41     Если (DraggedWidget.bStayingInParent)
43       Записывает в Operation->bShowingMessage значение true
49   Записывает в DraggedWidget.Preview значение InDraggedWidget.Widget.GetPreview()
50   Записывает в DraggedWidget.Template значение InDraggedWidget.Widget.GetTemplate()
52   Записывает в DraggedWidget.DraggedOffset значение InDraggedWidget.DraggedOffset
54   Вызывает FWidgetBlueprintEditorUtils::ExportPropertiesToText(InDraggedWidget.Widget.GetTemplate()->Slot, DraggedWidget.ExportedSlotProperties)
56   Вызывает Operation->DraggedWidgets.Add(DraggedWidget)
60 Если (InWidgets.Num() == 1)
62   Объявляет — FText DisplayText = InWidgets[0].Widget.GetTemplate()->GetLabelText();
64   Записывает в Operation->DefaultHoverText значение DisplayText
65   Записывает в Operation->CurrentHoverText значение DisplayText
67 Иначе
69   Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText = LOCTEXT("DragMultipleWidgets", "Multiple Widgets")
72 Если (Operation->bShowingMessage)
74   Вызывает InDesigner->PushDesignerMessage(LOCTEXT("PressAltToMoveFromParent", "Press [Alt] to move the widget out of the current parent"))
77 Вызывает Operation->Construct()
78 Возвращает Operation
```

<a id="sym-1109764"></a>

## FSelectedWidgetDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.h, строка 21 · prototype

```
FSelectedWidgetDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSelectedWidgetDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1109765"></a>

## FSelectedWidgetDragDropOp::DECLARE_MULTICAST_DELEGATE

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.h, строка 23 · prototype

```
FSelectedWidgetDragDropOp::DECLARE_MULTICAST_DELEGATE(FOnDragDropEnded)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDragDropEnded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1109766"></a>

## FSelectedWidgetDragDropOp::~FSelectedWidgetDragDropOp

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.h, строка 26 · prototype

```
FSelectedWidgetDragDropOp::~FSelectedWidgetDragDropOp()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109761)

<a id="sym-1109767"></a>

## FSelectedWidgetDragDropOp::OnDrop

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.h, строка 28 · prototype

```
void FSelectedWidgetDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109762)

<a id="sym-1109768"></a>

## FSelectedWidgetDragDropOp::New

Source/Editor/UMGEditor/Private/DragDrop/SelectedWidgetDragDropOp.h, строка 64 · prototype

```
TSharedRef<FSelectedWidgetDragDropOp> FSelectedWidgetDragDropOp::New(TSharedPtr<FWidgetBlueprintEditor> Editor,IUMGDesigner * InDesigner,const TArray<FDraggingWidgetReference> & InWidgets)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109763)

<a id="sym-1109769"></a>

## FWidgetTemplateDragDropOp::New

Source/Editor/UMGEditor/Private/DragDrop/WidgetTemplateDragDropOp.cpp, строка 10 · function

```
TSharedRef<FWidgetTemplateDragDropOp> FWidgetTemplateDragDropOp::New(const TSharedPtr<FWidgetTemplate> & InTemplate)
```

AST · строки 10–19

```
12 Объявляет — TSharedRef<FWidgetTemplateDragDropOp> Operation = MakeShareable(new FWidgetTemplateDragDropOp());
13 Записывает в Operation->Template значение InTemplate
14 Записывает в Operation->DefaultHoverText значение InTemplate->Name
15 Записывает в Operation->CurrentHoverText значение InTemplate->Name
16 Вызывает Operation->Construct()
18 Возвращает Operation
```

<a id="sym-1109770"></a>

## SEventShim::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 33 · function

```
SEventShim::SLATE_BEGIN_ARGS(SEventShim)
```

AST · строки 33–37

```
34 Инициализирует — : _Content() , _OnMouseEnter() , _OnMouseLeave()
37 Пустое тело функции.
```

<a id="sym-1109771"></a>

## SEventShim::SLATE_DEFAULT_SLOT

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 39 · function

```
SEventShim::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 39–55

```
48 Записывает в MouseEnter значение InArgs._OnMouseEnter
49 Записывает в MouseLeave значение InArgs._OnMouseLeave
51 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1109772"></a>

## SEventShim::OnMouseEnter

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 57 · function

```
void SEventShim::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 57–62

```
59 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
61 Вызывает MouseEnter.ExecuteIfBound()
```

<a id="sym-1109773"></a>

## SEventShim::OnMouseLeave

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 64 · function

```
void SEventShim::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 64–69

```
66 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
68 Вызывает MouseLeave.ExecuteIfBound()
```

<a id="sym-1109774"></a>

## DistancePointToLine2D

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 81 · function

```
double DistancePointToLine2D(const FVector2D & LinePointA,const FVector2D & LinePointB,const FVector2D & PointC)
```

AST · строки 81–88

```
83 Объявляет — FVector2D AB = LinePointB - LinePointA;
84 Объявляет — FVector2D AC = PointC - LinePointA;
86 Объявляет — double Distance = FVector2D::CrossProduct(AB, AC) / FVector2D::Distance(LinePointA, LinePointB);
87 Возвращает FMath::Abs(Distance)
```

<a id="sym-1109775"></a>

## FCanvasSlotExtension::FCanvasSlotExtension

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 90 · function

```
FCanvasSlotExtension::FCanvasSlotExtension()
```

AST · строки 90–95

```
91 Инициализирует — : bMovingAnchor(false) , bHoveringAnchor(false)
94 Записывает в ExtensionId значение FName(TEXT("CanvasSlot"))
```

<a id="sym-1109776"></a>

## FCanvasSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 97 · function

```
bool FCanvasSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

AST · строки 97–108

```
99 Перебор — for ( const FWidgetReference& Widget : Selection )
101   Если ( !Widget.GetTemplate()->Slot || !Widget.GetTemplate()->Slot->IsA(UCanvasPanelSlot::StaticClass()) )
103     Возвращает false
107 Возвращает Selection.Num() == 1
```

<a id="sym-1109777"></a>

## FCanvasSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 110 · function

```
void FCanvasSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 110–153

```
112 Записывает в SelectionCache значение Selection
114 Вызывает AnchorWidgets.SetNumZeroed((uint8)EAnchorWidget::Count)
115 Записывает в AnchorWidgets[(uint8)EAnchorWidget::Center] значение MakeAnchorWidget(EAnchorWidget::Center, 16, 16)
117 Записывает в AnchorWidgets[(uint8)EAnchorWidget::Left] значение MakeAnchorWidget(EAnchorWidget::Left, 32, 16)
118 Записывает в AnchorWidgets[(uint8)EAnchorWidget::Right] значение MakeAnchorWidget(EAnchorWidget::Right, 32, 16)
119 Записывает в AnchorWidgets[(uint8)EAnchorWidget::Top] значение MakeAnchorWidget(EAnchorWidget::Top, 16, 32)
120 Записывает в AnchorWidgets[(uint8)EAnchorWidget::Bottom] значение MakeAnchorWidget(EAnchorWidget::Bottom, 16, 32)
122 Записывает в AnchorWidgets[(uint8)EAnchorWidget::TopLeft] значение MakeAnchorWidget(EAnchorWidget::TopLeft, 24, 24)
123 Записывает в AnchorWidgets[(uint8)EAnchorWidget::TopRight] значение MakeAnchorWidget(EAnchorWidget::TopRight, 24, 24)
124 Записывает в AnchorWidgets[(uint8)EAnchorWidget::BottomLeft] значение MakeAnchorWidget(EAnchorWidget::BottomLeft, 24, 24)
125 Записывает в AnchorWidgets[(uint8)EAnchorWidget::BottomRight] значение MakeAnchorWidget(EAnchorWidget::BottomRight, 24, 24)
128 Объявляет — TArray<FVector2D> AnchorPos;
129 Вызывает AnchorPos.SetNumZeroed((uint8)EAnchorWidget::Count)
130 Записывает в AnchorPos[(uint8)EAnchorWidget::Center] значение FVector2D(-8, -8)
132 Записывает в AnchorPos[(uint8)EAnchorWidget::Left] значение FVector2D(-32, -8)
133 Записывает в AnchorPos[(uint8)EAnchorWidget::Right] значение FVector2D(0, -8)
134 Записывает в AnchorPos[(uint8)EAnchorWidget::Top] значение FVector2D(-8, -32)
135 Записывает в AnchorPos[(uint8)EAnchorWidget::Bottom] значение FVector2D(-8, 0)
137 Записывает в AnchorPos[(uint8)EAnchorWidget::TopLeft] значение FVector2D(-24, -24)
138 Записывает в AnchorPos[(uint8)EAnchorWidget::TopRight] значение FVector2D(0, -24)
139 Записывает в AnchorPos[(uint8)EAnchorWidget::BottomLeft] значение FVector2D(-24, 0)
140 Записывает в AnchorPos[(uint8)EAnchorWidget::BottomRight] значение FVector2D(0, 0)
142 Цикл — for ( int32 AnchorIndex = (int32)EAnchorWidget::Count - 1; AnchorIndex >= 0; AnchorIndex-- )
144   Если ( !AnchorWidgets[AnchorIndex].IsValid() )
146     Переходит к следующей итерации — continue;
149   Вызывает AnchorWidgets[AnchorIndex]->SlatePrepass()
150   Объявляет — TAttribute<FVector2D> AnchorAlignment = TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP(SharedThis(this), &FCanvasSlotExtension::GetAnchorAlignment, (EAnchorWidget)AnchorIndex));
151   Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(AnchorWidgets[AnchorIndex].ToSharedRef(), EExtensionLayoutLocation::RelativeFromParent, AnchorPos[AnchorIndex], AnchorAlignment)))
```

<a id="sym-1109778"></a>

## FCanvasSlotExtension::MakeAnchorWidget

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 155 · function

```
TSharedRef<SWidget> FCanvasSlotExtension::MakeAnchorWidget(EAnchorWidget AnchorType,float Width,float Height)
```

AST · строки 155–181

```
157 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBrush")) .OnMouseButtonDown(this, &FCanvasSlotExtension::HandleAnchorBeginDrag, AnchorType) .OnMouseButtonUp(this, &FCanvasSlotExtension::HandleAnchorEndDrag, AnchorType) .OnMouseMove(this, &FCanvasSlotExtension::HandleAnchorDragging, AnchorType) .Visibility(this, &FCanvasSlotExtension::GetAnchorVisibility, AnchorType) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("AnchorMedallion"))) .Padding(FMargin(0)) [ SNew(SEventShim) .OnMouseEnter(this, &FCanvasSlotExtension::OnMouseEnterAnchor) .OnMouseLeave(this, &FCanvasSlotExtension::OnMouseLeaveAnchor) [ SNew(SBox) .WidthOverride(Width) .HeightOverride(Height) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(this, &FCanvasSlotExtension::GetAnchorBrush, AnchorType) ] ] ]
```

<a id="sym-1109779"></a>

## FCanvasSlotExtension::OnMouseEnterAnchor

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 183 · function

```
void FCanvasSlotExtension::OnMouseEnterAnchor()
```

Выполняет присваивание bHoveringAnchor из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в bHoveringAnchor значение true
```

<a id="sym-1109780"></a>

## FCanvasSlotExtension::OnMouseLeaveAnchor

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 188 · function

```
void FCanvasSlotExtension::OnMouseLeaveAnchor()
```

Выполняет присваивание bHoveringAnchor из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в bHoveringAnchor значение false
```

<a id="sym-1109781"></a>

## FCanvasSlotExtension::GetAnchorBrush

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 193 · function

```
const FSlateBrush * FCanvasSlotExtension::GetAnchorBrush(EAnchorWidget AnchorType) const
```

AST · строки 193–218

```
195 Выбор ветви — switch ( AnchorType )
197   Ветка EAnchorWidget::Center
198     Возвращает AnchorWidgets[(uint8)EAnchorWidget::Center]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Center.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Center")
199   Ветка EAnchorWidget::Left
200     Возвращает AnchorWidgets[(uint8)EAnchorWidget::Left]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Left.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Left")
201   Ветка EAnchorWidget::Right
202     Возвращает AnchorWidgets[(uint8)EAnchorWidget::Right]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Right.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Right")
203   Ветка EAnchorWidget::Top
204     Возвращает AnchorWidgets[(uint8)EAnchorWidget::Top]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Top.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Top")
205   Ветка EAnchorWidget::Bottom
206     Возвращает AnchorWidgets[(uint8)EAnchorWidget::Bottom]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Bottom.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.Bottom")
207   Ветка EAnchorWidget::TopLeft
208     Возвращает AnchorWidgets[(uint8)EAnchorWidget::TopLeft]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.TopLeft.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.TopLeft")
209   Ветка EAnchorWidget::BottomRight
210     Возвращает AnchorWidgets[(uint8)EAnchorWidget::BottomRight]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.BottomRight.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.BottomRight")
211   Ветка EAnchorWidget::TopRight
212     Возвращает AnchorWidgets[(uint8)EAnchorWidget::TopRight]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.TopRight.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.TopRight")
213   Ветка EAnchorWidget::BottomLeft
214     Возвращает AnchorWidgets[(uint8)EAnchorWidget::BottomLeft]->IsHovered() ? FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.BottomLeft.Hovered") : FAppStyle::Get().GetBrush("UMGEditor.AnchorGizmo.BottomLeft")
217 Возвращает FCoreStyle::Get().GetBrush("Selection")
```

<a id="sym-1109782"></a>

## FCanvasSlotExtension::GetAnchorVisibility

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 220 · function

```
EVisibility FCanvasSlotExtension::GetAnchorVisibility(EAnchorWidget AnchorType) const
```

AST · строки 220–248

```
222 Перебор — for ( const FWidgetReference& Selection : SelectionCache )
224   Объявляет — UWidget* PreviewWidget = Selection.GetPreview();
225   Если ( PreviewWidget && PreviewWidget->Slot && !PreviewWidget->bHiddenInDesigner )
227     Если ( UCanvasPanelSlot* PreviewCanvasSlot = Cast<UCanvasPanelSlot>(PreviewWidget->Slot) )
229       Объявляет — FAnchorData PreviewLayout = PreviewCanvasSlot->GetLayout();
230       Выбор ветви — switch ( AnchorType )
232         Ветка EAnchorWidget::Center
233           Возвращает PreviewLayout.Anchors.Minimum == PreviewLayout.Anchors.Maximum ? EVisibility::Visible : EVisibility::Collapsed
234         Ветка EAnchorWidget::Left
235         Ветка EAnchorWidget::Right
236           Возвращает PreviewLayout.Anchors.Minimum.Y == PreviewLayout.Anchors.Maximum.Y ? EVisibility::Visible : EVisibility::Collapsed
237         Ветка EAnchorWidget::Top
238         Ветка EAnchorWidget::Bottom
239           Возвращает PreviewLayout.Anchors.Minimum.X == PreviewLayout.Anchors.Maximum.X ? EVisibility::Visible : EVisibility::Collapsed
242       Возвращает EVisibility::Visible
247 Возвращает EVisibility::Collapsed
```

<a id="sym-1109783"></a>

## FCanvasSlotExtension::GetAnchorAlignment

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 250 · function

```
FVector2D FCanvasSlotExtension::GetAnchorAlignment(EAnchorWidget AnchorType) const
```

AST · строки 250–283

```
252 Перебор — for ( const FWidgetReference& Selection : SelectionCache )
254   Объявляет — UWidget* PreviewWidget = Selection.GetPreview();
255   Если ( PreviewWidget && PreviewWidget->Slot )
257     Если ( UCanvasPanelSlot* PreviewCanvasSlot = Cast<UCanvasPanelSlot>(PreviewWidget->Slot) )
259       Объявляет — FVector2D Minimum = PreviewCanvasSlot->GetLayout().Anchors.Minimum;
260       Объявляет — FVector2D Maximum = PreviewCanvasSlot->GetLayout().Anchors.Maximum;
262       Выбор ветви — switch ( AnchorType )
264         Ветка EAnchorWidget::Center
265         Ветка EAnchorWidget::Left
266         Ветка EAnchorWidget::Top
267         Ветка EAnchorWidget::TopLeft
268           Возвращает Minimum
269         Ветка EAnchorWidget::Right
270         Ветка EAnchorWidget::Bottom
271         Ветка EAnchorWidget::BottomRight
272           Возвращает Maximum
273         Ветка EAnchorWidget::TopRight
274           Возвращает FVector2D(Maximum.X, Minimum.Y)
275         Ветка EAnchorWidget::BottomLeft
276           Возвращает FVector2D(Minimum.X, Maximum.Y)
282 Возвращает FVector2D(0, 0)
```

<a id="sym-1109784"></a>

## FCanvasSlotExtension::GetCollisionSegmentsForSlot

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 285 · function

```
bool FCanvasSlotExtension::GetCollisionSegmentsForSlot(UCanvasPanel * Canvas,int32 SlotIndex,TArray<FVector2D> & Segments)
```

AST · строки 285–294

```
287 Объявляет — FGeometry ArrangedGeometry;
288 Если ( Canvas->GetGeometryForSlot(SlotIndex, ArrangedGeometry) )
290   Вызывает GetCollisionSegmentsFromGeometry(ArrangedGeometry, Segments)
291   Возвращает true
293 Возвращает false
```

<a id="sym-1109785"></a>

## FCanvasSlotExtension::GetCollisionSegmentsForSlot

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 296 · function

```
bool FCanvasSlotExtension::GetCollisionSegmentsForSlot(UCanvasPanel * Canvas,UCanvasPanelSlot * Slot,TArray<FVector2D> & Segments)
```

AST · строки 296–305

```
298 Объявляет — FGeometry ArrangedGeometry;
299 Если ( Canvas->GetGeometryForSlot(Slot, ArrangedGeometry) )
301   Вызывает GetCollisionSegmentsFromGeometry(ArrangedGeometry, Segments)
302   Возвращает true
304 Возвращает false
```

<a id="sym-1109786"></a>

## FCanvasSlotExtension::GetCollisionSegmentsFromGeometry

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 307 · function

```
void FCanvasSlotExtension::GetCollisionSegmentsFromGeometry(FGeometry ArrangedGeometry,TArray<FVector2D> & Segments)
```

AST · строки 307–326

```
309 Вызывает Segments.SetNumUninitialized(8)
312 Записывает в Segments[0] значение FVector2D(ArrangedGeometry.Position)
313 Записывает в Segments[1] значение FVector2D(ArrangedGeometry.Position) + FVector2D(0, ArrangedGeometry.GetLocalSize().Y)
316 Записывает в Segments[2] значение FVector2D(ArrangedGeometry.Position)
317 Записывает в Segments[3] значение FVector2D(ArrangedGeometry.Position) + FVector2D(ArrangedGeometry.GetLocalSize().X, 0)
320 Записывает в Segments[4] значение FVector2D(ArrangedGeometry.Position) + FVector2D(ArrangedGeometry.GetLocalSize().X, 0)
321 Записывает в Segments[5] значение FVector2D(ArrangedGeometry.Position) + ArrangedGeometry.GetLocalSize()
324 Записывает в Segments[6] значение FVector2D(ArrangedGeometry.Position) + FVector2D(0, ArrangedGeometry.GetLocalSize().Y)
325 Записывает в Segments[7] значение FVector2D(ArrangedGeometry.Position) + ArrangedGeometry.GetLocalSize()
```

<a id="sym-1109787"></a>

## FCanvasSlotExtension::Paint

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 328 · function

```
void FCanvasSlotExtension::Paint(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

Передаёт управление PaintDragPercentages с аргументами Selection, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId. Сам вызов записан как отдельная инструкция.

AST · строки 328–332

```
331 Вызывает PaintDragPercentages(Selection, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1109788"></a>

## FCanvasSlotExtension::HandleAnchorBeginDrag

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 334 · function

```
FReply FCanvasSlotExtension::HandleAnchorBeginDrag(const FGeometry & Geometry,const FPointerEvent & Event,EAnchorWidget AnchorType)
```

AST · строки 334–352

```
336 Если (Event.GetEffectingButton() == EKeys::LeftMouseButton && AnchorWidgets[(int32)AnchorType].IsValid())
338   Вызывает BeginTransaction(LOCTEXT("MoveAnchor", "Move Anchor"))
340   Записывает в bMovingAnchor значение true
341   Записывает в MouseDownPosition значение Event.GetScreenSpacePosition()
343   Объявляет — UCanvasPanelSlot* PreviewCanvasSlot = Cast<UCanvasPanelSlot>(SelectionCache[0].GetPreview()->Slot);
344   Записывает в BeginAnchors значение PreviewCanvasSlot->GetLayout().Anchors
346   Вызывает Designer->PushDesignerMessage(LOCTEXT("CenterAnchorControls", "Hold [Ctrl] to update widget position"))
348   Возвращает FReply::Handled().CaptureMouse(AnchorWidgets[(int32)AnchorType].ToSharedRef())
351 Возвращает FReply::Unhandled()
```

<a id="sym-1109789"></a>

## FCanvasSlotExtension::HandleAnchorEndDrag

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 354 · function

```
FReply FCanvasSlotExtension::HandleAnchorEndDrag(const FGeometry & Geometry,const FPointerEvent & Event,EAnchorWidget AnchorType)
```

AST · строки 354–368

```
356 Если (AnchorWidgets[(int32)AnchorType].IsValid() && AnchorWidgets[(int32)AnchorType]->HasMouseCapture() && Event.GetEffectingButton() == EKeys::LeftMouseButton)
358   Вызывает EndTransaction()
360   Записывает в bMovingAnchor значение false
362   Вызывает Designer->PopDesignerMessage()
364   Возвращает FReply::Handled().ReleaseMouseCapture()
367 Возвращает FReply::Unhandled()
```

<a id="sym-1109790"></a>

## FCanvasSlotExtension::ProximitySnapValue

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 370 · function

```
void FCanvasSlotExtension::ProximitySnapValue(float SnapFrequency,float SnapProximity,FVector2D::FReal & Value)
```

AST · строки 370–379

```
372 Объявляет — double MajorAnchorDiv = Value / SnapFrequency;
373 Объявляет — double SubAnchorLinePos = MajorAnchorDiv - FMath::RoundToDouble(MajorAnchorDiv);
375 Если ( FMath::Abs(SubAnchorLinePos) <= SnapProximity )
377   Записывает в Value значение FMath::RoundToDouble(MajorAnchorDiv) * SnapFrequency
```

<a id="sym-1109791"></a>

## FCanvasSlotExtension::HandleAnchorDragging

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 381 · function

```
FReply FCanvasSlotExtension::HandleAnchorDragging(const FGeometry & Geometry,const FPointerEvent & Event,EAnchorWidget AnchorType)
```

AST · строки 381–555

```
383 Если ( bMovingAnchor && !Event.GetCursorDelta().IsZero() )
385   Объявляет — float InverseSize = 1.0f / Designer->GetPreviewScale();
387   Если (SelectionCache.Num() >0)
389     Объявляет — FWidgetReference& Selection = SelectionCache[0];
390     Объявляет — UWidget* PreviewWidget = Selection.GetPreview();
391     Если ( UCanvasPanel* Canvas = Cast<UCanvasPanel>(PreviewWidget->GetParent()) )
393       Объявляет — UCanvasPanelSlot* PreviewCanvasSlot = Cast<UCanvasPanelSlot>(PreviewWidget->Slot);
395       Объявляет — FGeometry GeometryForSlot;
396       Если ( Canvas->GetGeometryForSlot(PreviewCanvasSlot, GeometryForSlot) )
398         Объявляет — FGeometry CanvasGeometry = Canvas->GetCanvasWidget()->GetCachedGeometry();
399         Объявляет — FVector2D StartLocalPosition = CanvasGeometry.AbsoluteToLocal(MouseDownPosition);
400         Объявляет — FVector2D NewLocalPosition = CanvasGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition());
401         Объявляет — FVector2D LocalPositionDelta = NewLocalPosition - StartLocalPosition;
403         Объявляет — FVector2D AnchorDelta = LocalPositionDelta / CanvasGeometry.GetLocalSize();
405         Объявляет — const FAnchorData OldLayoutData = PreviewCanvasSlot->GetLayout();
406         Объявляет — FAnchorData LayoutData = OldLayoutData;
408         Выбор ветви — switch ( AnchorType )
410           Ветка EAnchorWidget::Center
411             Записывает в LayoutData.Anchors.Maximum значение BeginAnchors.Maximum + AnchorDelta
412             Записывает в LayoutData.Anchors.Minimum значение BeginAnchors.Minimum + AnchorDelta
413             Записывает в LayoutData.Anchors.Minimum.X значение FMath::Clamp(LayoutData.Anchors.Minimum.X, 0.0f, 1.0f)
414             Записывает в LayoutData.Anchors.Maximum.X значение FMath::Clamp(LayoutData.Anchors.Maximum.X, 0.0f, 1.0f)
415             Записывает в LayoutData.Anchors.Minimum.Y значение FMath::Clamp(LayoutData.Anchors.Minimum.Y, 0.0f, 1.0f)
416             Записывает в LayoutData.Anchors.Maximum.Y значение FMath::Clamp(LayoutData.Anchors.Maximum.Y, 0.0f, 1.0f)
417             Выходит из ближайшего цикла или switch — break;
420         Выбор ветви — switch ( AnchorType )
422           Ветка EAnchorWidget::Left
423           Ветка EAnchorWidget::TopLeft
424           Ветка EAnchorWidget::BottomLeft
425             Записывает в LayoutData.Anchors.Minimum.X значение BeginAnchors.Minimum.X + AnchorDelta.X
426             Записывает в LayoutData.Anchors.Minimum.X значение FMath::Clamp(LayoutData.Anchors.Minimum.X, 0.0f, LayoutData.Anchors.Maximum.X)
427             Выходит из ближайшего цикла или switch — break;
430         Выбор ветви — switch ( AnchorType )
432           Ветка EAnchorWidget::Right
433           Ветка EAnchorWidget::TopRight
434           Ветка EAnchorWidget::BottomRight
435             Записывает в LayoutData.Anchors.Maximum.X значение BeginAnchors.Maximum.X + AnchorDelta.X
436             Записывает в LayoutData.Anchors.Maximum.X значение FMath::Clamp(LayoutData.Anchors.Maximum.X, LayoutData.Anchors.Minimum.X, 1.0f)
437             Выходит из ближайшего цикла или switch — break;
440         Выбор ветви — switch ( AnchorType )
442           Ветка EAnchorWidget::Top
443           Ветка EAnchorWidget::TopLeft
444           Ветка EAnchorWidget::TopRight
445             Записывает в LayoutData.Anchors.Minimum.Y значение BeginAnchors.Minimum.Y + AnchorDelta.Y
446             Записывает в LayoutData.Anchors.Minimum.Y значение FMath::Clamp(LayoutData.Anchors.Minimum.Y, 0.0f, LayoutData.Anchors.Maximum.Y)
447             Выходит из ближайшего цикла или switch — break;
450         Выбор ветви — switch ( AnchorType )
452           Ветка EAnchorWidget::Bottom
453           Ветка EAnchorWidget::BottomLeft
454           Ветка EAnchorWidget::BottomRight
455             Записывает в LayoutData.Anchors.Maximum.Y значение BeginAnchors.Maximum.Y + AnchorDelta.Y
456             Записывает в LayoutData.Anchors.Maximum.Y значение FMath::Clamp(LayoutData.Anchors.Maximum.Y, LayoutData.Anchors.Minimum.Y, 1.0f)
457             Выходит из ближайшего цикла или switch — break;
461         Если ( !FSlateApplication::Get().GetModifierKeys().IsShiftDown() )
463           Объявляет — const float MajorAnchorLine = 0.1f;
464           Объявляет — const float MajorAnchorLineSnapDistance = 0.1f;
466           Если ( LayoutData.Anchors.Minimum.X != OldLayoutData.Anchors.Minimum.X )
468             Вызывает ProximitySnapValue(MajorAnchorLine, MajorAnchorLineSnapDistance, LayoutData.Anchors.Minimum.X)
471           Если ( LayoutData.Anchors.Minimum.Y != OldLayoutData.Anchors.Minimum.Y )
473             Вызывает ProximitySnapValue(MajorAnchorLine, MajorAnchorLineSnapDistance, LayoutData.Anchors.Minimum.Y)
476           Если ( LayoutData.Anchors.Maximum.X != OldLayoutData.Anchors.Maximum.X )
478             Вызывает ProximitySnapValue(MajorAnchorLine, MajorAnchorLineSnapDistance, LayoutData.Anchors.Maximum.X)
481           Если ( LayoutData.Anchors.Maximum.Y != OldLayoutData.Anchors.Maximum.Y )
483             Вызывает ProximitySnapValue(MajorAnchorLine, MajorAnchorLineSnapDistance, LayoutData.Anchors.Maximum.Y)
490         Вызывает PreviewCanvasSlot->SaveBaseLayout()
491         Вызывает PreviewCanvasSlot->SetLayout(LayoutData)
492         Вызывает PreviewCanvasSlot->RebaseLayout()
494         Записывает в LayoutData значение PreviewCanvasSlot->GetLayout()
495         Вызывает PreviewCanvasSlot->SetLayout(OldLayoutData)
499         Если ( FSlateApplication::Get().GetModifierKeys().IsControlDown() )
501           Объявляет — FMargin NewOffsets = LayoutData.Offsets;
503           Выбор ветви — switch ( AnchorType )
505             Ветка EAnchorWidget::Center
506               Записывает в NewOffsets значение FMargin(0, 0, LayoutData.Anchors.IsStretchedHorizontal() ? 0 : LayoutData.Offsets.Right, LayoutData.Anchors.IsStretchedVertical() ? 0 : LayoutData.Offsets.Bottom)
507               Выходит из ближайшего цикла или switch — break;
508             Ветка EAnchorWidget::Left
509               Записывает в NewOffsets.Left значение 0
510               Выходит из ближайшего цикла или switch — break;
511             Ветка EAnchorWidget::Right
512               Записывает в NewOffsets.Right значение 0
513               Выходит из ближайшего цикла или switch — break;
514             Ветка EAnchorWidget::Top
515               Записывает в NewOffsets.Top значение 0
516               Выходит из ближайшего цикла или switch — break;
517             Ветка EAnchorWidget::TopLeft
518               Записывает в NewOffsets.Top значение 0
519               Записывает в NewOffsets.Left значение 0
520               Выходит из ближайшего цикла или switch — break;
521             Ветка EAnchorWidget::TopRight
522               Записывает в NewOffsets.Top значение 0
523               Записывает в NewOffsets.Right значение 0
524               Выходит из ближайшего цикла или switch — break;
525             Ветка EAnchorWidget::Bottom
526               Записывает в NewOffsets.Bottom значение 0
527               Выходит из ближайшего цикла или switch — break;
528             Ветка EAnchorWidget::BottomLeft
529               Записывает в NewOffsets.Bottom значение 0
530               Записывает в NewOffsets.Left значение 0
531               Выходит из ближайшего цикла или switch — break;
532             Ветка EAnchorWidget::BottomRight
533               Записывает в NewOffsets.Bottom значение 0
534               Записывает в NewOffsets.Right значение 0
535               Выходит из ближайшего цикла или switch — break;
537           Записывает в LayoutData.Offsets значение NewOffsets
540         Объявляет — UWidget* TemplateWidget = Selection.GetTemplate();
541         Объявляет — UCanvasPanelSlot* TemplateCanvasSlot = CastChecked<UCanvasPanelSlot>(TemplateWidget->Slot);
543         Объявляет — static const FName LayoutDataName(TEXT("LayoutData"));
545         Вызывает FObjectEditorUtils::SetPropertyValue<UCanvasPanelSlot, FAnchorData>(PreviewCanvasSlot, LayoutDataName, LayoutData)
546         Вызывает FObjectEditorUtils::SetPropertyValue<UCanvasPanelSlot, FAnchorData>(TemplateCanvasSlot, LayoutDataName, LayoutData)
548     Операция — ;
550     Возвращает FReply::Handled()
554 Возвращает FReply::Unhandled()
```

<a id="sym-1109792"></a>

## FCanvasSlotExtension::PaintDragPercentages

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 557 · function

```
void FCanvasSlotExtension::PaintDragPercentages(const TSet<FWidgetReference> & InSelection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 557–639

```
560 Если ( !(bMovingAnchor || bHoveringAnchor) )
562   Завершает вызов без значения
565 Перебор — for ( const FWidgetReference& Selection : SelectionCache )
567   Если ( UWidget* PreviewWidget = Selection.GetPreview() )
569     Если ( UCanvasPanel* Canvas = Cast<UCanvasPanel>(PreviewWidget->GetParent()) )
571       Объявляет — UCanvasPanelSlot* PreviewCanvasSlot = CastChecked<UCanvasPanelSlot>(PreviewWidget->Slot);
573       Объявляет — FGeometry CanvasGeometry;
574       Вызывает Designer->GetWidgetGeometry(Canvas, CanvasGeometry)
576       Объявляет — const FGeometry IgnoreScale = CanvasGeometry.MakeChild( CanvasGeometry.GetLocalSize(), Inverse(CanvasGeometry.GetAccumulatedLayoutTransform().GetScale()) * Designer->GetPreviewScale() * AllottedGeometry.Scale );
579       Записывает в CanvasGeometry значение Designer->MakeGeometryWindowLocal(IgnoreScale)
581       Объявляет — FVector2D CanvasSize = CanvasGeometry.GetLocalSize();
583       Объявляет — const FAnchorData LayoutData = PreviewCanvasSlot->GetLayout();
584       Объявляет — const FVector2D AnchorMin = LayoutData.Anchors.Minimum;
585       Объявляет — const FVector2D AnchorMax = LayoutData.Anchors.Maximum;
587       Объявляет — auto DrawSegment =[&] (FVector2D Offset, FVector2D Start, FVector2D End, double Value, FVector2D TextTransform, bool InHorizontalLine) { PaintLineWithText( Start + Offset, End + Offset, FText::FromString(FString::Printf(TEXT("%.1f%%"), Value)), TextTransform, InHorizontalLine, CanvasGeometry, MyCullingRect, OutDrawElements, LayerId); };
599       Объявляет — auto DrawHorizontalSegment =[&] (FVector2D Offset, FVector2D TextTransform) { DrawSegment(Offset, FVector2D::ZeroVector, FVector2D(AnchorMin.X * CanvasSize.X, 0.f), AnchorMin.X * 100.f, FVector2D(1.f, TextTransform.Y), true); // Left DrawSegment(Offset, FVector2D(AnchorMax.X * CanvasSize.X, 0.f), FVector2D(CanvasSize.X, 0.f), AnchorMax.X * 100.f, FVector2D(0.f, TextTransform.Y), true); // Right if ( LayoutData.Anchors.IsStretchedHorizontal() ) { DrawSegment(Offset, FVector2D(AnchorMin.X * CanvasSize.X, 0.f), FVector2D(AnchorMax.X * CanvasSize.X, 0.f), ( AnchorMax.X - AnchorMin.X ) * 100.f, FVector2D(0.5f, TextTransform.Y), true); // Center } };
609       Вызывает DrawHorizontalSegment(FVector2D(0.f, AnchorMin.Y * CanvasSize.Y), FVector2D(0.f, -1.f))
611       Если ( LayoutData.Anchors.IsStretchedVertical() )
613         Вызывает DrawHorizontalSegment(FVector2D(0.f, AnchorMax.Y * CanvasSize.Y), FVector2D::ZeroVector)
619       Объявляет — auto DrawVerticalSegment =[&] (FVector2D Offset, FVector2D TextTransform) { DrawSegment(Offset, FVector2D::ZeroVector, FVector2D(0, AnchorMin.Y * CanvasSize.Y), AnchorMin.Y * 100.f, FVector2D(TextTransform.X, 1.f), false); // Top DrawSegment(Offset, FVector2D(0.f, AnchorMax.Y * CanvasSize.Y), FVector2D(0, CanvasSize.Y), AnchorMax.Y * 100.f, FVector2D(TextTransform.X, 0.f), false); // Bottom if ( LayoutData.Anchors.IsStretchedVertical() ) { DrawSegment(Offset, FVector2D(0.f, AnchorMin.Y * CanvasSize.Y), FVector2D(0.f, AnchorMax.Y * CanvasSize.Y), (AnchorMax.Y - AnchorMin.Y) * 100.f, FVector2D(TextTransform.X, 0.5f), false); // Center } };
629       Вызывает DrawVerticalSegment(FVector2D(AnchorMin.X * CanvasSize.X, 0.f), FVector2D(-1.f, 0.f))
631       Если ( LayoutData.Anchors.IsStretchedHorizontal() )
633         Вызывает DrawVerticalSegment(FVector2D(AnchorMax.X * CanvasSize.X, 0.f), FVector2D::ZeroVector)
```

<a id="sym-1109793"></a>

## FCanvasSlotExtension::PaintDragPercentages::__anon4e7de96f0102

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 587 · function

```
FCanvasSlotExtension::PaintDragPercentages::__anon4e7de96f0102(FVector2D Offset, FVector2D Start, FVector2D End, double Value, FVector2D TextTransform, bool InHorizontalLine)
```

Лямбда AST · строки 587–595

```
587 Захват лямбды — [&]
588 Вызывает PaintLineWithText( Start + Offset, End + Offset, FText::FromString(FString::Printf(TEXT("%.1f%%"), Value)), TextTransform, InHorizontalLine, CanvasGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1109794"></a>

## FCanvasSlotExtension::PaintDragPercentages::__anon4e7de96f0202

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 599 · function

```
FCanvasSlotExtension::PaintDragPercentages::__anon4e7de96f0202(FVector2D Offset, FVector2D TextTransform)
```

Лямбда AST · строки 599–607

```
599 Захват лямбды — [&]
600 Вызывает DrawSegment(Offset, FVector2D::ZeroVector, FVector2D(AnchorMin.X * CanvasSize.X, 0.f), AnchorMin.X * 100.f, FVector2D(1.f, TextTransform.Y), true)
601 Вызывает DrawSegment(Offset, FVector2D(AnchorMax.X * CanvasSize.X, 0.f), FVector2D(CanvasSize.X, 0.f), AnchorMax.X * 100.f, FVector2D(0.f, TextTransform.Y), true)
603 Если ( LayoutData.Anchors.IsStretchedHorizontal() )
605   Вызывает DrawSegment(Offset, FVector2D(AnchorMin.X * CanvasSize.X, 0.f), FVector2D(AnchorMax.X * CanvasSize.X, 0.f), ( AnchorMax.X - AnchorMin.X ) * 100.f, FVector2D(0.5f, TextTransform.Y), true)
```

<a id="sym-1109795"></a>

## FCanvasSlotExtension::PaintDragPercentages::__anon4e7de96f0302

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 619 · function

```
FCanvasSlotExtension::PaintDragPercentages::__anon4e7de96f0302(FVector2D Offset, FVector2D TextTransform)
```

Лямбда AST · строки 619–627

```
619 Захват лямбды — [&]
620 Вызывает DrawSegment(Offset, FVector2D::ZeroVector, FVector2D(0, AnchorMin.Y * CanvasSize.Y), AnchorMin.Y * 100.f, FVector2D(TextTransform.X, 1.f), false)
621 Вызывает DrawSegment(Offset, FVector2D(0.f, AnchorMax.Y * CanvasSize.Y), FVector2D(0, CanvasSize.Y), AnchorMax.Y * 100.f, FVector2D(TextTransform.X, 0.f), false)
623 Если ( LayoutData.Anchors.IsStretchedVertical() )
625   Вызывает DrawSegment(Offset, FVector2D(0.f, AnchorMin.Y * CanvasSize.Y), FVector2D(0.f, AnchorMax.Y * CanvasSize.Y), (AnchorMax.Y - AnchorMin.Y) * 100.f, FVector2D(TextTransform.X, 0.5f), false)
```

<a id="sym-1109796"></a>

## FCanvasSlotExtension::PaintLineWithText

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 641 · function

```
void FCanvasSlotExtension::PaintLineWithText(FVector2D Start,FVector2D End,FText Text,FVector2D TextTransform,bool InHorizontalLine,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 641–706

```
643 Объявляет — TArray<FVector2D> LinePoints;
644 Вызывает LinePoints.AddUninitialized(2)
645 Записывает в LinePoints[0] значение Start
646 Записывает в LinePoints[1] значение End
648 Объявляет — FLinearColor Color(0.5f, 0.75f, 1);
649 Объявляет — const bool bAntialias = true;
651 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Color, bAntialias)
660 Объявляет — const float InverseDesignerScale = (1.f / Designer->GetPreviewScale());
662 Объявляет — const FSlateFontInfo AnchorFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
663 Объявляет — const FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(Text, AnchorFont);
664 Объявляет — FVector2D Offset = FVector2D::ZeroVector;
666 Если (InHorizontalLine)
670   Обновляет Offset.X операцией += с ((End - Start).X - TextSize.X) * TextTransform.X
672   Обновляет Offset.Y операцией += с (TextSize.Y * TextTransform.Y) + (20.f * (TextTransform.Y >= 0.f ? 1.f : -1.f))
674 Иначе
679   Обновляет Offset.X операцией += с (TextSize.X * TextTransform.X) + (20.f * (TextTransform.X >= 0.f ? 1.f : -1.f))
680   Обновляет Offset.Y операцией += с ((End - Start).Y - TextSize.Y) * TextTransform.Y
683 Объявляет — const FGeometry ChildGeometry = AllottedGeometry.MakeChild(AllottedGeometry.GetLocalSize(), FSlateLayoutTransform(Start + Offset));
686 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, ChildGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(InverseDesignerScale, FVector2f(1.f, 1.f))), Text, AnchorFont, ESlateDrawEffect::None, FLinearColor::Black )
697 Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, ChildGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(InverseDesignerScale)), Text, AnchorFont, ESlateDrawEffect::None, FLinearColor::White )
```

<a id="sym-1109797"></a>

## FCanvasSlotExtension::PaintCollisionLines

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.cpp, строка 708 · function

```
void FCanvasSlotExtension::PaintCollisionLines(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 708–800

```
710 Перебор — for ( const FWidgetReference& WidgetRef : Selection )
712   Если ( !WidgetRef.IsValid() )
714     Переходит к следующей итерации — continue;
717   Объявляет — UWidget* Widget = WidgetRef.GetPreview();
719   Если ( UCanvasPanelSlot* CanvasSlot = Cast<UCanvasPanelSlot>(Widget->Slot) )
721     Если ( UCanvasPanel* Canvas = CastChecked<UCanvasPanel>(CanvasSlot->Parent) )
724       Ветка препроцессора — #if 0
726         Объявляет — FGeometry MyArrangedGeometry;
727         Если ( !Canvas->GetGeometryForSlot(CanvasSlot, MyArrangedGeometry) )
729           Переходит к следующей итерации — continue;
732         Объявляет — TArray<FVector2D> LinePoints;
733         Вызывает LinePoints.AddUninitialized(2)
736         Объявляет — TArray<FVector2D> MySegments;
737         Если ( GetCollisionSegmentsForSlot(Canvas, CanvasSlot, MySegments) )
739           Цикл — for ( int32 MySegmentIndex = 0; MySegmentIndex < MySegments.Num(); MySegmentIndex += 2 )
741             Объявляет — FVector2D MySegmentBase = MySegments[MySegmentIndex];
743             Цикл — for ( int32 SlotIndex = 0; SlotIndex < Canvas->GetChildrenCount(); SlotIndex++ )
746               Если ( Canvas->GetSlots()[SlotIndex] == CanvasSlot )
748                 Переходит к следующей итерации — continue;
752               Объявляет — TArray<FVector2D> Segments;
753               Если ( GetCollisionSegmentsForSlot(Canvas, SlotIndex, Segments) )
755                 Цикл — for ( int32 SegmentBase = 0; SegmentBase < Segments.Num(); SegmentBase += 2 )
757                   Объявляет — FVector2D PointA = Segments[SegmentBase];
758                   Объявляет — FVector2D PointB = Segments[SegmentBase + 1];
760                   Объявляет — FVector2D CollisionPoint = MySegmentBase;
763                   Объявляет — double Distance = DistancePointToLine2D(PointA, PointB, CollisionPoint);
764                   Если ( Distance <= SnapDistance )
766                     Объявляет — FVector2D FarthestPoint = FVector2D::Distance(PointA, CollisionPoint) > FVector2D::Distance(PointB, CollisionPoint) ? PointA : PointB;
767                     Объявляет — FVector2D NearestPoint = FVector2D::Distance(PointA, CollisionPoint) > FVector2D::Distance(PointB, CollisionPoint) ? PointB : PointA;
769                     Записывает в LinePoints[0] значение FarthestPoint
770                     Записывает в LinePoints[1] значение FarthestPoint + ( NearestPoint - FarthestPoint ) * 100000
772                     Записывает в LinePoints[0].X значение FMath::Clamp(LinePoints[0].X, 0.0f, MyCullingRect.Right - MyCullingRect.Left)
773                     Записывает в LinePoints[0].Y значение FMath::Clamp(LinePoints[0].Y, 0.0f, MyCullingRect.Bottom - MyCullingRect.Top)
775                     Записывает в LinePoints[1].X значение FMath::Clamp(LinePoints[1].X, 0.0f, MyCullingRect.Right - MyCullingRect.Left)
776                     Записывает в LinePoints[1].Y значение FMath::Clamp(LinePoints[1].Y, 0.0f, MyCullingRect.Bottom - MyCullingRect.Top)
778                     Объявляет — FLinearColor Color(0.5f, 0.75, 1);
779                     Объявляет — const bool bAntialias = true;
781                     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Color, bAntialias)
```

<a id="sym-1109798"></a>

## FCanvasSlotExtension::FCanvasSlotExtension

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 40 · prototype

```
FCanvasSlotExtension::FCanvasSlotExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109775)

<a id="sym-1109799"></a>

## FCanvasSlotExtension::~FCanvasSlotExtension

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 42 · prototype

```
FCanvasSlotExtension::~FCanvasSlotExtension()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109800"></a>

## FCanvasSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 44 · prototype

```
bool FCanvasSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109776)

<a id="sym-1109801"></a>

## FCanvasSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 46 · prototype

```
void FCanvasSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109777)

<a id="sym-1109802"></a>

## FCanvasSlotExtension::Paint

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 47 · prototype

```
void FCanvasSlotExtension::Paint(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109787)

<a id="sym-1109803"></a>

## FCanvasSlotExtension::HandleAnchorBeginDrag

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 51 · prototype

```
FReply FCanvasSlotExtension::HandleAnchorBeginDrag(const FGeometry & Geometry,const FPointerEvent & Event,EAnchorWidget AnchorType)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109788)

<a id="sym-1109804"></a>

## FCanvasSlotExtension::HandleAnchorEndDrag

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 52 · prototype

```
FReply FCanvasSlotExtension::HandleAnchorEndDrag(const FGeometry & Geometry,const FPointerEvent & Event,EAnchorWidget AnchorType)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109789)

<a id="sym-1109805"></a>

## FCanvasSlotExtension::HandleAnchorDragging

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 53 · prototype

```
FReply FCanvasSlotExtension::HandleAnchorDragging(const FGeometry & Geometry,const FPointerEvent & Event,EAnchorWidget AnchorType)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109791)

<a id="sym-1109806"></a>

## FCanvasSlotExtension::MakeAnchorWidget

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 55 · prototype

```
TSharedRef<SWidget> FCanvasSlotExtension::MakeAnchorWidget(EAnchorWidget AnchorType,float Width,float Height)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109778)

<a id="sym-1109807"></a>

## FCanvasSlotExtension::OnMouseEnterAnchor

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 57 · prototype

```
void FCanvasSlotExtension::OnMouseEnterAnchor()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109779)

<a id="sym-1109808"></a>

## FCanvasSlotExtension::OnMouseLeaveAnchor

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 58 · prototype

```
void FCanvasSlotExtension::OnMouseLeaveAnchor()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109780)

<a id="sym-1109809"></a>

## FCanvasSlotExtension::GetAnchorBrush

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 60 · prototype

```
const FSlateBrush * FCanvasSlotExtension::GetAnchorBrush(EAnchorWidget AnchorType) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109781)

<a id="sym-1109810"></a>

## FCanvasSlotExtension::GetAnchorVisibility

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 61 · prototype

```
EVisibility FCanvasSlotExtension::GetAnchorVisibility(EAnchorWidget AnchorType) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109782)

<a id="sym-1109811"></a>

## FCanvasSlotExtension::GetAnchorAlignment

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 62 · prototype

```
FVector2D FCanvasSlotExtension::GetAnchorAlignment(EAnchorWidget AnchorType) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109783)

<a id="sym-1109812"></a>

## FCanvasSlotExtension::GetCollisionSegmentsForSlot

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 64 · prototype

```
bool FCanvasSlotExtension::GetCollisionSegmentsForSlot(UCanvasPanel * Canvas,int32 SlotIndex,TArray<FVector2D> & Segments)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109784)

<a id="sym-1109813"></a>

## FCanvasSlotExtension::GetCollisionSegmentsForSlot

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 65 · prototype

```
bool FCanvasSlotExtension::GetCollisionSegmentsForSlot(UCanvasPanel * Canvas,UCanvasPanelSlot * Slot,TArray<FVector2D> & Segments)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109785)

<a id="sym-1109814"></a>

## FCanvasSlotExtension::GetCollisionSegmentsFromGeometry

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 66 · prototype

```
void FCanvasSlotExtension::GetCollisionSegmentsFromGeometry(FGeometry ArrangedGeometry,TArray<FVector2D> & Segments)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109786)

<a id="sym-1109815"></a>

## FCanvasSlotExtension::PaintCollisionLines

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 68 · prototype

```
void FCanvasSlotExtension::PaintCollisionLines(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109797)

<a id="sym-1109816"></a>

## FCanvasSlotExtension::PaintDragPercentages

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 69 · prototype

```
void FCanvasSlotExtension::PaintDragPercentages(const TSet<FWidgetReference> & Selection,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109792)

<a id="sym-1109817"></a>

## FCanvasSlotExtension::PaintLineWithText

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 70 · prototype

```
void FCanvasSlotExtension::PaintLineWithText(FVector2D Start,FVector2D End,FText Text,FVector2D TextTransform,bool InHorizontalLine,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109796)

<a id="sym-1109818"></a>

## FCanvasSlotExtension::ProximitySnapValue

Source/Editor/UMGEditor/Private/Extensions/CanvasSlotExtension.h, строка 72 · prototype

```
void FCanvasSlotExtension::ProximitySnapValue(float SnapFrequency,float SnapProximity,FVector2D::FReal & Value)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109790)

<a id="sym-1109819"></a>

## FDesignerExtension::FDesignerExtension

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 18 · function

```
FDesignerExtension::FDesignerExtension()
```

AST · строки 18–22

```
19 Инициализирует — : ScopedTransaction(nullptr)
20 Пустое тело функции.
```

<a id="sym-1109820"></a>

## FDesignerExtension::~FDesignerExtension

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 24 · function

```
FDesignerExtension::~FDesignerExtension()
```

AST · строки 24–28

```
26 Вызывает ensure(Designer == nullptr)
27 Вызывает ensure(ScopedTransaction == nullptr)
```

<a id="sym-1109821"></a>

## FDesignerExtension::Initialize

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 30 · function

```
void FDesignerExtension::Initialize(IUMGDesigner * InDesigner,UWidgetBlueprint * InBlueprint)
```

AST · строки 30–34

```
32 Записывает в Designer значение InDesigner
33 Записывает в Blueprint значение InBlueprint
```

<a id="sym-1109822"></a>

## FDesignerExtension::Uninitialize

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 36 · function

```
void FDesignerExtension::Uninitialize()
```

AST · строки 36–41

```
38 Записывает в Designer значение nullptr
39 Вызывает Blueprint.Reset()
40 Вызывает ensure(ScopedTransaction == nullptr)
```

<a id="sym-1109823"></a>

## FDesignerExtension::GetExtensionId

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 43 · function

```
FName FDesignerExtension::GetExtensionId() const
```

AST · строки 43–46

```
45 Возвращает ExtensionId
```

<a id="sym-1109824"></a>

## FDesignerExtension::BeginTransaction

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 48 · function

```
void FDesignerExtension::BeginTransaction(const FText & SessionName)
```

AST · строки 48–63

```
50 Если ( ensure(ScopedTransaction == nullptr) )
52   Записывает в ScopedTransaction значение new FScopedTransaction(SessionName)
55 Перебор — for ( FWidgetReference& Selection : SelectionCache )
57   Если ( Selection.IsValid() )
59     Вызывает Selection.GetPreview()->Modify()
60     Вызывает Selection.GetTemplate()->Modify()
```

<a id="sym-1109825"></a>

## FDesignerExtension::EndTransaction

Source/Editor/UMGEditor/Private/Extensions/DesignerExtension.cpp, строка 65 · function

```
void FDesignerExtension::EndTransaction()
```

AST · строки 65–72

```
67 Если ( ensure(ScopedTransaction != nullptr) )
69   Операция — delete ScopedTransaction
70   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-1109826"></a>

## FGridSlotExtension::FGridSlotExtension

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 26 · function

```
FGridSlotExtension::FGridSlotExtension()
```

AST · строки 26–29

```
28 Записывает в ExtensionId значение FName(TEXT("GridSlot"))
```

<a id="sym-1109827"></a>

## FGridSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 31 · function

```
bool FGridSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

AST · строки 31–42

```
33 Перебор — for ( const FWidgetReference& Widget : Selection )
35   Если ( !Widget.GetTemplate()->Slot || !Widget.GetTemplate()->Slot->IsA(UGridSlot::StaticClass()) )
37     Возвращает false
41 Возвращает Selection.Num() == 1
```

<a id="sym-1109828"></a>

## FGridSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 44 · function

```
void FGridSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 44–77

```
46 Записывает в SelectionCache значение Selection
48 Объявляет — TSharedRef<SButton> UpArrow = SNew(SButton) .Text(LOCTEXT("UpArrow", "\u2191")) .ContentPadding(FMargin(6, 2)) .OnClicked(this, &FGridSlotExtension::HandleShiftRow, -1);
53 Объявляет — TSharedRef<SButton> DownArrow = SNew(SButton) .Text(LOCTEXT("DownArrow", "\u2193")) .ContentPadding(FMargin(6, 2)) .OnClicked(this, &FGridSlotExtension::HandleShiftRow, 1);
58 Объявляет — TSharedRef<SButton> LeftArrow = SNew(SButton) .Text(LOCTEXT("LeftArrow", "\u2190")) .ContentPadding(FMargin(2, 6)) .OnClicked(this, &FGridSlotExtension::HandleShiftColumn, -1);
63 Объявляет — TSharedRef<SButton> RightArrow = SNew(SButton) .Text(LOCTEXT("RightArrow", "\u2192")) .ContentPadding(FMargin(2, 6)) .OnClicked(this, &FGridSlotExtension::HandleShiftColumn, 1);
68 Вызывает UpArrow->SlatePrepass()
69 Вызывает DownArrow->SlatePrepass()
70 Вызывает LeftArrow->SlatePrepass()
71 Вызывает RightArrow->SlatePrepass()
73 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(LeftArrow, EExtensionLayoutLocation::CenterLeft, FVector2D(-LeftArrow->GetDesiredSize().X, LeftArrow->GetDesiredSize().Y * -0.5f))))
74 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(RightArrow, EExtensionLayoutLocation::CenterRight, FVector2D(0, RightArrow->GetDesiredSize().Y * -0.5f))))
75 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(UpArrow, EExtensionLayoutLocation::TopCenter, FVector2D(UpArrow->GetDesiredSize().X * -0.5f, -UpArrow->GetDesiredSize().Y))))
76 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(DownArrow, EExtensionLayoutLocation::BottomCenter, FVector2D(DownArrow->GetDesiredSize().X * -0.5f, 0))))
```

<a id="sym-1109829"></a>

## FGridSlotExtension::HandleShiftRow

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 79 · function

```
FReply FGridSlotExtension::HandleShiftRow(int32 ShiftAmount)
```

AST · строки 79–97

```
81 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
83 Перебор — for ( FWidgetReference& Selection : SelectionCache )
85   Вызывает ShiftRow(Selection.GetPreview(), ShiftAmount)
86   Вызывает ShiftRow(Selection.GetTemplate(), ShiftAmount)
89 Вызывает EndTransaction()
91 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
93   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BlueprintPtr)
96 Возвращает FReply::Handled()
```

<a id="sym-1109830"></a>

## FGridSlotExtension::HandleShiftColumn

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 99 · function

```
FReply FGridSlotExtension::HandleShiftColumn(int32 ShiftAmount)
```

AST · строки 99–117

```
101 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
103 Перебор — for ( FWidgetReference& Selection : SelectionCache )
105   Вызывает ShiftColumn(Selection.GetPreview(), ShiftAmount)
106   Вызывает ShiftColumn(Selection.GetTemplate(), ShiftAmount)
109 Вызывает EndTransaction()
111 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
113   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BlueprintPtr)
116 Возвращает FReply::Handled()
```

<a id="sym-1109831"></a>

## FGridSlotExtension::ShiftRow

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 119 · function

```
void FGridSlotExtension::ShiftRow(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 119–123

```
121 Объявляет — UGridSlot* Slot = Cast<UGridSlot>(Widget->Slot);
122 Вызывает Slot->SetRow(FMath::Max(Slot->GetRow() + ShiftAmount, 0))
```

<a id="sym-1109832"></a>

## FGridSlotExtension::ShiftColumn

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.cpp, строка 125 · function

```
void FGridSlotExtension::ShiftColumn(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 125–129

```
127 Объявляет — UGridSlot* Slot = Cast<UGridSlot>(Widget->Slot);
128 Вызывает Slot->SetColumn(FMath::Max(Slot->GetColumn() + ShiftAmount, 0))
```

<a id="sym-1109833"></a>

## FGridSlotExtension::FGridSlotExtension

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 17 · prototype

```
FGridSlotExtension::FGridSlotExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109826)

<a id="sym-1109834"></a>

## FGridSlotExtension::~FGridSlotExtension

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 19 · prototype

```
FGridSlotExtension::~FGridSlotExtension()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109835"></a>

## FGridSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 21 · prototype

```
bool FGridSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109827)

<a id="sym-1109836"></a>

## FGridSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 23 · prototype

```
void FGridSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109828)

<a id="sym-1109837"></a>

## FGridSlotExtension::HandleShiftRow

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 27 · prototype

```
FReply FGridSlotExtension::HandleShiftRow(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109829)

<a id="sym-1109838"></a>

## FGridSlotExtension::HandleShiftColumn

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 28 · prototype

```
FReply FGridSlotExtension::HandleShiftColumn(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109830)

<a id="sym-1109839"></a>

## FGridSlotExtension::ShiftRow

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 30 · prototype

```
void FGridSlotExtension::ShiftRow(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109831)

<a id="sym-1109840"></a>

## FGridSlotExtension::ShiftColumn

Source/Editor/UMGEditor/Private/Extensions/GridSlotExtension.h, строка 31 · prototype

```
void FGridSlotExtension::ShiftColumn(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109832)

<a id="sym-1109841"></a>

## FHorizontalSlotExtension::FHorizontalSlotExtension

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.cpp, строка 14 · function

```
FHorizontalSlotExtension::FHorizontalSlotExtension()
```

AST · строки 14–17

```
16 Записывает в ExtensionId значение FName(TEXT("HorizontalSlot"))
```

<a id="sym-1109842"></a>

## FHorizontalSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.cpp, строка 19 · function

```
bool FHorizontalSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

AST · строки 19–30

```
21 Перебор — for ( const FWidgetReference& Widget : Selection )
23   Если ( !Widget.GetTemplate()->Slot || !Widget.GetTemplate()->Slot->IsA(UHorizontalBoxSlot::StaticClass()) )
25     Возвращает false
29 Возвращает Selection.Num() == 1
```

<a id="sym-1109843"></a>

## FHorizontalSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.cpp, строка 32 · function

```
void FHorizontalSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 32–53

```
34 Записывает в SelectionCache значение Selection
36 Объявляет — TSharedRef<SButton> LeftArrow = SNew(SButton) .Text(LOCTEXT("LeftArrow", "\u2190")) .ContentPadding(FMargin(2, 6)) .IsEnabled(this, &FHorizontalSlotExtension::CanShift, -1) .OnClicked(this, &FHorizontalSlotExtension::HandleShift, -1);
42 Объявляет — TSharedRef<SButton> RightArrow = SNew(SButton) .Text(LOCTEXT("RightArrow", "\u2192")) .ContentPadding(FMargin(2, 6)) .IsEnabled(this, &FHorizontalSlotExtension::CanShift, 1) .OnClicked(this, &FHorizontalSlotExtension::HandleShift, 1);
48 Вызывает LeftArrow->SlatePrepass()
49 Вызывает RightArrow->SlatePrepass()
51 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(LeftArrow, EExtensionLayoutLocation::CenterLeft, FVector2D(-LeftArrow->GetDesiredSize().X, LeftArrow->GetDesiredSize().Y * -0.5f))))
52 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(RightArrow, EExtensionLayoutLocation::CenterRight, FVector2D(0, RightArrow->GetDesiredSize().Y * -0.5f))))
```

<a id="sym-1109844"></a>

## FHorizontalSlotExtension::CanShift

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.cpp, строка 55 · function

```
bool FHorizontalSlotExtension::CanShift(int32 ShiftAmount) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–59

```
58 Возвращает true
```

<a id="sym-1109845"></a>

## FHorizontalSlotExtension::HandleShift

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.cpp, строка 61 · function

```
FReply FHorizontalSlotExtension::HandleShift(int32 ShiftAmount)
```

AST · строки 61–81

```
63 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
65 Перебор — for ( FWidgetReference& Selection : SelectionCache )
67   Вызывает ShiftHorizontal(Selection.GetPreview(), ShiftAmount)
68   Вызывает ShiftHorizontal(Selection.GetTemplate(), ShiftAmount)
71 Вызывает EndTransaction()
75 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
77   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintPtr)
80 Возвращает FReply::Handled()
```

<a id="sym-1109846"></a>

## FHorizontalSlotExtension::ShiftHorizontal

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.cpp, строка 83 · function

```
void FHorizontalSlotExtension::ShiftHorizontal(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 83–90

```
85 Объявляет — UHorizontalBox* Parent = CastChecked<UHorizontalBox>(Widget->GetParent());
87 Вызывает Parent->Modify()
88 Объявляет — int32 CurrentIndex = Parent->GetChildIndex(Widget);
89 Вызывает Parent->ShiftChild(CurrentIndex + ShiftAmount, Widget)
```

<a id="sym-1109847"></a>

## FHorizontalSlotExtension::FHorizontalSlotExtension

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 13 · prototype

```
FHorizontalSlotExtension::FHorizontalSlotExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109841)

<a id="sym-1109848"></a>

## FHorizontalSlotExtension::~FHorizontalSlotExtension

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 15 · prototype

```
FHorizontalSlotExtension::~FHorizontalSlotExtension()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109849"></a>

## FHorizontalSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 17 · prototype

```
bool FHorizontalSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109842)

<a id="sym-1109850"></a>

## FHorizontalSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 19 · prototype

```
void FHorizontalSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109843)

<a id="sym-1109851"></a>

## FHorizontalSlotExtension::CanShift

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 23 · prototype

```
bool FHorizontalSlotExtension::CanShift(int32 ShiftAmount) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109844)

<a id="sym-1109852"></a>

## FHorizontalSlotExtension::HandleShift

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 25 · prototype

```
FReply FHorizontalSlotExtension::HandleShift(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109845)

<a id="sym-1109853"></a>

## FHorizontalSlotExtension::ShiftHorizontal

Source/Editor/UMGEditor/Private/Extensions/HorizontalSlotExtension.h, строка 27 · prototype

```
void FHorizontalSlotExtension::ShiftHorizontal(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109846)

<a id="sym-1109854"></a>

## FStackBoxSlotExtension::FStackBoxSlotExtension

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.cpp, строка 14 · function

```
FStackBoxSlotExtension::FStackBoxSlotExtension()
```

AST · строки 14–17

```
16 Записывает в ExtensionId значение FName(TEXT("StackBoxSlot"))
```

<a id="sym-1109855"></a>

## FStackBoxSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.cpp, строка 19 · function

```
bool FStackBoxSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

AST · строки 19–30

```
21 Перебор — for ( const FWidgetReference& Widget : Selection )
23   Если ( !Widget.GetTemplate()->Slot || !Widget.GetTemplate()->Slot->IsA(UStackBoxSlot::StaticClass()) )
25     Возвращает false
29 Возвращает Selection.Num() == 1
```

<a id="sym-1109856"></a>

## FStackBoxSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.cpp, строка 32 · function

```
void FStackBoxSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 32–94

```
34 Объявляет — bool bShowWidgets = false;
35 Объявляет — TOptional<EOrientation> StackBoxType;
36 Перебор — for (const FWidgetReference& Widget : Selection)
38   Вызывает check(Widget.GetTemplate())
39   Вызывает check(Widget.GetTemplate()->Slot)
40   Объявляет — UStackBox* StackBox = CastChecked<UStackBox>(Widget.GetTemplate()->Slot->Parent);
41   Если (!StackBoxType.IsSet())
43     Записывает в StackBoxType значение StackBox->GetOrientation()
44     Записывает в bShowWidgets значение true
46   Иначе
46     Если (StackBoxType.GetValue() != StackBox->GetOrientation())
48       Записывает в bShowWidgets значение false
49       Выходит из ближайшего цикла или switch — break;
53 Записывает в SelectionCache значение Selection
55 Если (StackBoxType.IsSet())
57   Объявляет — TSharedPtr<SButton> ArrowA;
58   Объявляет — TSharedPtr<SButton> ArrowB;
59   Если (StackBoxType == EOrientation::Orient_Vertical)
61     Записывает в ArrowA значение SNew(SButton) .Text(LOCTEXT("UpArrow", "\u2191")) .ContentPadding(FMargin(6.f, 2.f)) .IsEnabled(bShowWidgets) .OnClicked(this, &FStackBoxSlotExtension::HandleShiftDirection, -1)
67     Записывает в ArrowB значение SNew(SButton) .Text(LOCTEXT("DownArrow", "\u2193")) .ContentPadding(FMargin(6.f, 2.f)) .IsEnabled(bShowWidgets) .OnClicked(this, &FStackBoxSlotExtension::HandleShiftDirection, 1)
73   Иначе
75     Записывает в ArrowA значение SNew(SButton) .Text(LOCTEXT("LeftArrow", "\u2190")) .ContentPadding(FMargin(2.f, 6.f)) .IsEnabled(bShowWidgets) .OnClicked(this, &FStackBoxSlotExtension::HandleShiftDirection, -1)
81     Записывает в ArrowB значение SNew(SButton) .Text(LOCTEXT("RightArrow", "\u2192")) .ContentPadding(FMargin(2.f, 6.f)) .IsEnabled(bShowWidgets) .OnClicked(this, &FStackBoxSlotExtension::HandleShiftDirection, 1)
88   Вызывает ArrowA->SlatePrepass()
89   Вызывает ArrowB->SlatePrepass()
91   Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(ArrowA.ToSharedRef(), EExtensionLayoutLocation::TopCenter, FVector2D(ArrowA->GetDesiredSize().X * -0.5f, -ArrowA->GetDesiredSize().Y))))
92   Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(ArrowB.ToSharedRef(), EExtensionLayoutLocation::BottomCenter, FVector2D(ArrowB->GetDesiredSize().X * -0.5f, 0))))
```

<a id="sym-1109857"></a>

## FStackBoxSlotExtension::HandleShiftDirection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.cpp, строка 96 · function

```
FReply FStackBoxSlotExtension::HandleShiftDirection(int32 ShiftAmount)
```

AST · строки 96–114

```
98 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
100 Перебор — for ( FWidgetReference& Selection : SelectionCache )
102   Вызывает ShiftDirection(Selection.GetPreview(), ShiftAmount)
103   Вызывает ShiftDirection(Selection.GetTemplate(), ShiftAmount)
106 Вызывает EndTransaction()
108 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
110   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintPtr)
113 Возвращает FReply::Handled()
```

<a id="sym-1109858"></a>

## FStackBoxSlotExtension::ShiftDirection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.cpp, строка 116 · function

```
void FStackBoxSlotExtension::ShiftDirection(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 116–123

```
118 Объявляет — UStackBox* Parent = CastChecked<UStackBox>(Widget->GetParent());
120 Вызывает Parent->Modify()
121 Объявляет — int32 CurrentIndex = Parent->GetChildIndex(Widget);
122 Вызывает Parent->ShiftChild(CurrentIndex + ShiftAmount, Widget)
```

<a id="sym-1109859"></a>

## FStackBoxSlotExtension::FStackBoxSlotExtension

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.h, строка 13 · prototype

```
FStackBoxSlotExtension::FStackBoxSlotExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109854)

<a id="sym-1109860"></a>

## FStackBoxSlotExtension::~FStackBoxSlotExtension

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.h, строка 15 · prototype

```
FStackBoxSlotExtension::~FStackBoxSlotExtension()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109861"></a>

## FStackBoxSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.h, строка 17 · prototype

```
bool FStackBoxSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109855)

<a id="sym-1109862"></a>

## FStackBoxSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.h, строка 18 · prototype

```
void FStackBoxSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109856)

<a id="sym-1109863"></a>

## FStackBoxSlotExtension::HandleShiftDirection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.h, строка 21 · prototype

```
FReply FStackBoxSlotExtension::HandleShiftDirection(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109857)

<a id="sym-1109864"></a>

## FStackBoxSlotExtension::ShiftDirection

Source/Editor/UMGEditor/Private/Extensions/StackBoxSlotExtension.h, строка 22 · prototype

```
void FStackBoxSlotExtension::ShiftDirection(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109858)

<a id="sym-1109865"></a>

## FUIComponentContainerDesignerExtensionFactory::CreateDesignerExtension

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.cpp, строка 13 · function

```
TSharedRef<FDesignerExtension> FUIComponentContainerDesignerExtensionFactory::CreateDesignerExtension() const
```

AST · строки 13–16

```
15 Возвращает StaticCastSharedRef<FUIComponentContainerDesignerExtension>(MakeShared<FUIComponentContainerDesignerExtension>())
```

<a id="sym-1109866"></a>

## FUIComponentContainerDesignerExtension::PreviewContentCreated

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.cpp, строка 19 · function

```
void FUIComponentContainerDesignerExtension::PreviewContentCreated(UUserWidget * PreviewWidget)
```

AST · строки 19–32

```
21 Объявляет — const UWidgetBlueprint* WidgetBlueprint = Blueprint.Get();
22 Если (WidgetBlueprint == nullptr || PreviewWidget == nullptr)
24   Завершает вызов без значения
28 Если (UUIComponentWidgetBlueprintExtension* Extension = UUIComponentWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
30   Вызывает Extension->GetOrCreateExtension(PreviewWidget)
```

<a id="sym-1109867"></a>

## FUIComponentContainerDesignerExtension::PreviewContentChanged

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.cpp, строка 34 · function

```
void FUIComponentContainerDesignerExtension::PreviewContentChanged(TSharedRef<SWidget> NewContent)
```

AST · строки 34–50

```
36 Объявляет — const UWidgetBlueprint* WidgetBlueprint = Blueprint.Get();
37 Если (NewContent == SNullWidget::NullWidget || WidgetBlueprint == nullptr)
39   Завершает вызов без значения
42 Если (UUIComponentWidgetBlueprintExtension* Extension = UUIComponentWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint))
44   Объявляет — const SObjectWidget* ObjectWidget = StaticCastSharedPtr<SObjectWidget>(NewContent.ToSharedPtr()).Get();
45   Если (UUserWidget* PreviewWidget = ObjectWidget ? ObjectWidget->GetWidgetObject() : nullptr)
47     Вызывает Extension->VerifyContainer(PreviewWidget)
```

<a id="sym-1109868"></a>

## FUIComponentContainerDesignerExtensionFactory::FUIComponentContainerDesignerExtensionFactory

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.h, строка 11 · prototype

```
FUIComponentContainerDesignerExtensionFactory::FUIComponentContainerDesignerExtensionFactory()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109869"></a>

## FUIComponentContainerDesignerExtensionFactory::~FUIComponentContainerDesignerExtensionFactory

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.h, строка 12 · prototype

```
FUIComponentContainerDesignerExtensionFactory::~FUIComponentContainerDesignerExtensionFactory()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109870"></a>

## FUIComponentContainerDesignerExtensionFactory::CreateDesignerExtension

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.h, строка 14 · prototype

```
TSharedRef<FDesignerExtension> FUIComponentContainerDesignerExtensionFactory::CreateDesignerExtension() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109865)

<a id="sym-1109871"></a>

## FUIComponentContainerDesignerExtension::PreviewContentCreated

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.h, строка 20 · prototype

```
void FUIComponentContainerDesignerExtension::PreviewContentCreated(UUserWidget * PreviewWidget)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109866)

<a id="sym-1109872"></a>

## FUIComponentContainerDesignerExtension::PreviewContentChanged

Source/Editor/UMGEditor/Private/Extensions/UIComponentContainerDesignerExtension.h, строка 21 · prototype

```
void FUIComponentContainerDesignerExtension::PreviewContentChanged(TSharedRef<SWidget> NewContent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109867)

<a id="sym-1109873"></a>

## UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction::FScopedNavigationUIComponentTransaction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 31 · function

```
UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction::FScopedNavigationUIComponentTransaction(TWeakPtr<FWidgetBlueprintEditor> InEditor,UNavigationUIComponent * InNavigationUIComponent,const FText & InTransactionText)
```

AST · строки 31–41

```
32 Инициализирует — : Editor(InEditor.Pin()) , NavigationUIComponent(InNavigationUIComponent) , Transaction(InTransactionText) , bModifiedProperty(false)
37 Если (NavigationUIComponent)
39   Вызывает NavigationUIComponent->Modify()
```

<a id="sym-1109874"></a>

## UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction::~FScopedNavigationUIComponentTransaction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 43 · function

```
UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction::~FScopedNavigationUIComponentTransaction()
```

AST · строки 43–49

```
45 Если (!bModifiedProperty)
47   Вызывает Transaction.Cancel()
```

<a id="sym-1109875"></a>

## UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction::MarkPropertyModified

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 51 · function

```
void UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction::MarkPropertyModified(const FName & PropertyName)
```

AST · строки 51–65

```
53 Если (NavigationUIComponent == nullptr)
55   Завершает вызов без значения
58 Если (FProperty* ChangedProp = FindFProperty<FProperty>(UNavigationUIComponent::StaticClass(), PropertyName))
60   Объявляет — FPropertyChangedEvent PropChangedEvent(ChangedProp, EPropertyChangeType::ValueSet, MakeConstArrayView({Cast<UObject>(NavigationUIComponent)}));
61   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Editor->GetWidgetBlueprintObj(), PropChangedEvent)
63   Записывает в bModifiedProperty значение true
```

<a id="sym-1109876"></a>

## FNavigationUIComponentCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 69 · function

```
void FNavigationUIComponentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1109877"></a>

## FNavigationUIComponentCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 73 · function

```
void FNavigationUIComponentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 73–77

```
75 Вызывает CustomizeNavigationTransitionFunction(ChildBuilder, true)
76 Вызывает CustomizeNavigationTransitionFunction(ChildBuilder, false)
```

<a id="sym-1109878"></a>

## FNavigationUIComponentCustomization::GetNavigationComponent

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 79 · function

```
UNavigationUIComponent * FNavigationUIComponentCustomization::GetNavigationComponent() const
```

AST · строки 79–107

```
81 Объявляет — TSharedPtr<FWidgetBlueprintEditor> EditorPinned = Editor.Pin();
82 Если (!EditorPinned.IsValid())
84   Возвращает nullptr
87 Объявляет — UWidgetBlueprint* WidgetBlueprint = EditorPinned->GetWidgetBlueprintObj();
88 Если (WidgetBlueprint == nullptr)
90   Возвращает nullptr
93 Объявляет — UUIComponentWidgetBlueprintExtension* Extension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBlueprint);
94 Если (Extension == nullptr)
96   Возвращает nullptr
99 Если (UUIComponent* Component = Extension->GetComponent(UNavigationUIComponent::StaticClass(), WidgetName))
101   Если (Component->IsA<UNavigationUIComponent>())
103     Возвращает Cast<UNavigationUIComponent>(Component)
106 Возвращает nullptr
```

<a id="sym-1109879"></a>

## FNavigationUIComponentCustomization::CustomizeNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 109 · function

```
void FNavigationUIComponentCustomization::CustomizeNavigationTransitionFunction(class IDetailChildrenBuilder & ChildBuilder,bool bIsEnteredFunction)
```

AST · строки 109–137

```
111 Объявляет — static UFunction* OnNavigationTransitionSignature = FindObject<UFunction>(FindPackage(nullptr, TEXT("/Script/UMG")), TEXT("OnNavigationTransition__DelegateSignature"));
113 Объявляет — const FText Name = bIsEnteredFunction ? LOCTEXT("OnNavigationEntered", "On Navigation Entered") : LOCTEXT("OnNavigationExited", "On Navigation Exited");
115 Операция — ChildBuilder.AddCustomRow(Name) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Name) ] .ValueContent() .MaxDesiredWidth(300) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SFunctionSelector, Editor.Pin().ToSharedRef(), OnNavigationTransitionSignature) .CurrentFunction(this, &FNavigationUIComponentCustomization::GetNavigationTransitionFunction, bIsEnteredFunction) .OnSelectedFunction(this, &FNavigationUIComponentCustomization::HandleSelectedNavigationTransitionFunction, bIsEnteredFunction) .OnResetFunction(this, &FNavigationUIComponentCustomization::HandleResetNavigationTransitionFunction, bIsEnteredFunction) ] ]
```

<a id="sym-1109880"></a>

## FNavigationUIComponentCustomization::GetNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 139 · function

```
TOptional<FName> FNavigationUIComponentCustomization::GetNavigationTransitionFunction(bool bIsEnteredFunction) const
```

AST · строки 139–153

```
141 Если ( const UNavigationUIComponent* NavigationUIComponent = GetNavigationComponent())
143   Если (bIsEnteredFunction)
145     Возвращает NavigationUIComponent->OnNavigationEntered
147   Иначе
149     Возвращает NavigationUIComponent->OnNavigationExited
152 Возвращает TOptional<FName>()
```

<a id="sym-1109881"></a>

## FNavigationUIComponentCustomization::HandleSelectedNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 155 · function

```
void FNavigationUIComponentCustomization::HandleSelectedNavigationTransitionFunction(FName SelectedFunction,bool bIsEnteredFunction)
```

AST · строки 155–181

```
157 Объявляет — UNavigationUIComponent* NavigationUIComponent = GetNavigationComponent();
158 Если (NavigationUIComponent == nullptr)
160   Завершает вызов без значения
163 Объявляет — UE::NavigationUIComponent::Private::FScopedNavigationUIComponentTransaction NavigationUIComponentTransaction(Editor, NavigationUIComponent, LOCTEXT("SetNavigationTransition", "Set  Navigation Transition"));
165 Если (bIsEnteredFunction)
167   Если (NavigationUIComponent->OnNavigationEntered != SelectedFunction)
169     Записывает в NavigationUIComponent->OnNavigationEntered значение SelectedFunction
170     Вызывает NavigationUIComponentTransaction.MarkPropertyModified(GET_MEMBER_NAME_CHECKED(UNavigationUIComponent, OnNavigationEntered))
173 Иначе
175   Если (NavigationUIComponent->OnNavigationExited != SelectedFunction)
177     Записывает в NavigationUIComponent->OnNavigationExited значение SelectedFunction
178     Вызывает NavigationUIComponentTransaction.MarkPropertyModified(GET_MEMBER_NAME_CHECKED(UNavigationUIComponent, OnNavigationExited))
```

<a id="sym-1109882"></a>

## FNavigationUIComponentCustomization::HandleResetNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.cpp, строка 183 · function

```
void FNavigationUIComponentCustomization::HandleResetNavigationTransitionFunction(bool bIsEnteredFunction)
```

Передаёт управление HandleSelectedNavigationTransitionFunction с аргументами NAME_None, bIsEnteredFunction. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает HandleSelectedNavigationTransitionFunction(NAME_None, bIsEnteredFunction)
```

<a id="sym-1109883"></a>

## FNavigationUIComponentCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 18 · function

```
TSharedRef<class IPropertyTypeCustomization> FNavigationUIComponentCustomization::MakeInstance(TWeakPtr<FWidgetBlueprintEditor> InEditor,FName InWidgetName)
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FNavigationUIComponentCustomization(InEditor, InWidgetName))
```

<a id="sym-1109884"></a>

## FNavigationUIComponentCustomization::FNavigationUIComponentCustomization

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 23 · function

```
FNavigationUIComponentCustomization::FNavigationUIComponentCustomization(TWeakPtr<FWidgetBlueprintEditor> InEditor,FName InWidgetName)
```

AST · строки 23–26

```
24 Инициализирует — : Editor(InEditor) , WidgetName(InWidgetName)
26 Пустое тело функции.
```

<a id="sym-1109885"></a>

## FNavigationUIComponentCustomization::CustomizeHeader

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 28 · prototype

```
void FNavigationUIComponentCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109876)

<a id="sym-1109886"></a>

## FNavigationUIComponentCustomization::CustomizeChildren

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 29 · prototype

```
void FNavigationUIComponentCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109877)

<a id="sym-1109887"></a>

## FNavigationUIComponentCustomization::GetNavigationComponent

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 33 · prototype

```
UNavigationUIComponent * FNavigationUIComponentCustomization::GetNavigationComponent() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109878)

<a id="sym-1109888"></a>

## FNavigationUIComponentCustomization::CustomizeNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 35 · prototype

```
void FNavigationUIComponentCustomization::CustomizeNavigationTransitionFunction(class IDetailChildrenBuilder & ChildBuilder,bool bIsEnteredFunction)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109879)

<a id="sym-1109889"></a>

## FNavigationUIComponentCustomization::GetNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 37 · prototype

```
TOptional<FName> FNavigationUIComponentCustomization::GetNavigationTransitionFunction(bool bIsEnteredFunction) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109880)

<a id="sym-1109890"></a>

## FNavigationUIComponentCustomization::HandleSelectedNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 38 · prototype

```
void FNavigationUIComponentCustomization::HandleSelectedNavigationTransitionFunction(FName SelectedFunction,bool bIsEnteredFunction)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109881)

<a id="sym-1109891"></a>

## FNavigationUIComponentCustomization::HandleResetNavigationTransitionFunction

Source/Editor/UMGEditor/Private/Extensions/UIComponents/NavigationUIComponentCustomization.h, строка 39 · prototype

```
void FNavigationUIComponentCustomization::HandleResetNavigationTransitionFunction(bool bIsEnteredFunction)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109882)

<a id="sym-1109892"></a>

## FUniformGridSlotExtension::FUniformGridSlotExtension

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 26 · function

```
FUniformGridSlotExtension::FUniformGridSlotExtension()
```

AST · строки 26–29

```
28 Записывает в ExtensionId значение FName(TEXT("UniformGridSlot"))
```

<a id="sym-1109893"></a>

## FUniformGridSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 31 · function

```
bool FUniformGridSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

AST · строки 31–42

```
33 Перебор — for ( const FWidgetReference& Widget : Selection )
35   Если ( !Widget.GetTemplate()->Slot || !Widget.GetTemplate()->Slot->IsA(UUniformGridSlot::StaticClass()) )
37     Возвращает false
41 Возвращает Selection.Num() == 1
```

<a id="sym-1109894"></a>

## FUniformGridSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 44 · function

```
void FUniformGridSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 44–77

```
46 Записывает в SelectionCache значение Selection
48 Объявляет — TSharedRef<SButton> UpArrow = SNew(SButton) .Text(LOCTEXT("UpArrow", "\u2191")) .ContentPadding(FMargin(6, 2)) .OnClicked(this, &FUniformGridSlotExtension::HandleShiftRow, -1);
53 Объявляет — TSharedRef<SButton> DownArrow = SNew(SButton) .Text(LOCTEXT("DownArrow", "\u2193")) .ContentPadding(FMargin(6, 2)) .OnClicked(this, &FUniformGridSlotExtension::HandleShiftRow, 1);
58 Объявляет — TSharedRef<SButton> LeftArrow = SNew(SButton) .Text(LOCTEXT("LeftArrow", "\u2190")) .ContentPadding(FMargin(2, 6)) .OnClicked(this, &FUniformGridSlotExtension::HandleShiftColumn, -1);
63 Объявляет — TSharedRef<SButton> RightArrow = SNew(SButton) .Text(LOCTEXT("RightArrow", "\u2192")) .ContentPadding(FMargin(2, 6)) .OnClicked(this, &FUniformGridSlotExtension::HandleShiftColumn, 1);
68 Вызывает UpArrow->SlatePrepass()
69 Вызывает DownArrow->SlatePrepass()
70 Вызывает LeftArrow->SlatePrepass()
71 Вызывает RightArrow->SlatePrepass()
73 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(LeftArrow, EExtensionLayoutLocation::CenterLeft, FVector2D(-LeftArrow->GetDesiredSize().X, LeftArrow->GetDesiredSize().Y * -0.5f))))
74 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(RightArrow, EExtensionLayoutLocation::CenterRight, FVector2D(0, RightArrow->GetDesiredSize().Y * -0.5f))))
75 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(UpArrow, EExtensionLayoutLocation::TopCenter, FVector2D(UpArrow->GetDesiredSize().X * -0.5f, -UpArrow->GetDesiredSize().Y))))
76 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(DownArrow, EExtensionLayoutLocation::BottomCenter, FVector2D(DownArrow->GetDesiredSize().X * -0.5f, 0))))
```

<a id="sym-1109895"></a>

## FUniformGridSlotExtension::HandleShiftRow

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 79 · function

```
FReply FUniformGridSlotExtension::HandleShiftRow(int32 ShiftAmount)
```

AST · строки 79–97

```
81 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
83 Перебор — for ( FWidgetReference& Selection : SelectionCache )
85   Вызывает ShiftRow(Selection.GetPreview(), ShiftAmount)
86   Вызывает ShiftRow(Selection.GetTemplate(), ShiftAmount)
89 Вызывает EndTransaction()
91 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
93   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BlueprintPtr)
96 Возвращает FReply::Handled()
```

<a id="sym-1109896"></a>

## FUniformGridSlotExtension::HandleShiftColumn

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 99 · function

```
FReply FUniformGridSlotExtension::HandleShiftColumn(int32 ShiftAmount)
```

AST · строки 99–117

```
101 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
103 Перебор — for ( FWidgetReference& Selection : SelectionCache )
105   Вызывает ShiftColumn(Selection.GetPreview(), ShiftAmount)
106   Вызывает ShiftColumn(Selection.GetTemplate(), ShiftAmount)
109 Вызывает EndTransaction()
111 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
113   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BlueprintPtr)
116 Возвращает FReply::Handled()
```

<a id="sym-1109897"></a>

## FUniformGridSlotExtension::ShiftRow

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 119 · function

```
void FUniformGridSlotExtension::ShiftRow(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 119–123

```
121 Объявляет — UUniformGridSlot* Slot = Cast<UUniformGridSlot>(Widget->Slot);
122 Вызывает Slot->SetRow(FMath::Max(Slot->GetRow() + ShiftAmount, 0))
```

<a id="sym-1109898"></a>

## FUniformGridSlotExtension::ShiftColumn

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.cpp, строка 125 · function

```
void FUniformGridSlotExtension::ShiftColumn(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 125–129

```
127 Объявляет — UUniformGridSlot* Slot = Cast<UUniformGridSlot>(Widget->Slot);
128 Вызывает Slot->SetColumn(FMath::Max(Slot->GetColumn() + ShiftAmount, 0))
```

<a id="sym-1109899"></a>

## FUniformGridSlotExtension::FUniformGridSlotExtension

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 17 · prototype

```
FUniformGridSlotExtension::FUniformGridSlotExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109892)

<a id="sym-1109900"></a>

## FUniformGridSlotExtension::~FUniformGridSlotExtension

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 19 · prototype

```
FUniformGridSlotExtension::~FUniformGridSlotExtension()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109901"></a>

## FUniformGridSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 21 · prototype

```
bool FUniformGridSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109893)

<a id="sym-1109902"></a>

## FUniformGridSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 23 · prototype

```
void FUniformGridSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109894)

<a id="sym-1109903"></a>

## FUniformGridSlotExtension::HandleShiftRow

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 27 · prototype

```
FReply FUniformGridSlotExtension::HandleShiftRow(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109895)

<a id="sym-1109904"></a>

## FUniformGridSlotExtension::HandleShiftColumn

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 28 · prototype

```
FReply FUniformGridSlotExtension::HandleShiftColumn(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109896)

<a id="sym-1109905"></a>

## FUniformGridSlotExtension::ShiftRow

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 30 · prototype

```
void FUniformGridSlotExtension::ShiftRow(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109897)

<a id="sym-1109906"></a>

## FUniformGridSlotExtension::ShiftColumn

Source/Editor/UMGEditor/Private/Extensions/UniformGridSlotExtension.h, строка 31 · prototype

```
void FUniformGridSlotExtension::ShiftColumn(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109898)

<a id="sym-1109907"></a>

## FVerticalSlotExtension::FVerticalSlotExtension

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.cpp, строка 14 · function

```
FVerticalSlotExtension::FVerticalSlotExtension()
```

AST · строки 14–17

```
16 Записывает в ExtensionId значение FName(TEXT("VerticalSlot"))
```

<a id="sym-1109908"></a>

## FVerticalSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.cpp, строка 19 · function

```
bool FVerticalSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

AST · строки 19–30

```
21 Перебор — for ( const FWidgetReference& Widget : Selection )
23   Если ( !Widget.GetTemplate()->Slot || !Widget.GetTemplate()->Slot->IsA(UVerticalBoxSlot::StaticClass()) )
25     Возвращает false
29 Возвращает Selection.Num() == 1
```

<a id="sym-1109909"></a>

## FVerticalSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.cpp, строка 32 · function

```
void FVerticalSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

AST · строки 32–53

```
34 Записывает в SelectionCache значение Selection
36 Объявляет — TSharedRef<SButton> UpArrow = SNew(SButton) .Text(LOCTEXT("UpArrow", "\u2191")) .ContentPadding(FMargin(6, 2)) .IsEnabled(this, &FVerticalSlotExtension::CanShift, -1) .OnClicked(this, &FVerticalSlotExtension::HandleShiftVertical, -1);
42 Объявляет — TSharedRef<SButton> DownArrow = SNew(SButton) .Text(LOCTEXT("DownArrow", "\u2193")) .ContentPadding(FMargin(6, 2)) .IsEnabled(this, &FVerticalSlotExtension::CanShift, 1) .OnClicked(this, &FVerticalSlotExtension::HandleShiftVertical, 1);
48 Вызывает UpArrow->SlatePrepass()
49 Вызывает DownArrow->SlatePrepass()
51 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(UpArrow, EExtensionLayoutLocation::TopCenter, FVector2D(UpArrow->GetDesiredSize().X * -0.5f, -UpArrow->GetDesiredSize().Y))))
52 Вызывает SurfaceElements.Add(MakeShareable(new FDesignerSurfaceElement(DownArrow, EExtensionLayoutLocation::BottomCenter, FVector2D(DownArrow->GetDesiredSize().X * -0.5f, 0))))
```

<a id="sym-1109910"></a>

## FVerticalSlotExtension::CanShift

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.cpp, строка 55 · function

```
bool FVerticalSlotExtension::CanShift(int32 ShiftAmount) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–59

```
58 Возвращает true
```

<a id="sym-1109911"></a>

## FVerticalSlotExtension::HandleShiftVertical

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.cpp, строка 61 · function

```
FReply FVerticalSlotExtension::HandleShiftVertical(int32 ShiftAmount)
```

AST · строки 61–81

```
63 Вызывает BeginTransaction(LOCTEXT("MoveWidget", "Move Widget"))
65 Перебор — for ( FWidgetReference& Selection : SelectionCache )
67   Вызывает ShiftVertical(Selection.GetPreview(), ShiftAmount)
68   Вызывает ShiftVertical(Selection.GetTemplate(), ShiftAmount)
71 Вызывает EndTransaction()
75 Если (UWidgetBlueprint* BlueprintPtr = Blueprint.Get())
77   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintPtr)
80 Возвращает FReply::Handled()
```

<a id="sym-1109912"></a>

## FVerticalSlotExtension::ShiftVertical

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.cpp, строка 83 · function

```
void FVerticalSlotExtension::ShiftVertical(UWidget * Widget,int32 ShiftAmount)
```

AST · строки 83–90

```
85 Объявляет — UVerticalBox* Parent = CastChecked<UVerticalBox>(Widget->GetParent());
87 Вызывает Parent->Modify()
88 Объявляет — int32 CurrentIndex = Parent->GetChildIndex(Widget);
89 Вызывает Parent->ShiftChild(CurrentIndex + ShiftAmount, Widget)
```

<a id="sym-1109913"></a>

## FVerticalSlotExtension::FVerticalSlotExtension

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 13 · prototype

```
FVerticalSlotExtension::FVerticalSlotExtension()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109907)

<a id="sym-1109914"></a>

## FVerticalSlotExtension::~FVerticalSlotExtension

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 15 · prototype

```
FVerticalSlotExtension::~FVerticalSlotExtension()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1109915"></a>

## FVerticalSlotExtension::CanExtendSelection

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 17 · prototype

```
bool FVerticalSlotExtension::CanExtendSelection(const TArray<FWidgetReference> & Selection) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109908)

<a id="sym-1109916"></a>

## FVerticalSlotExtension::ExtendSelection

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 19 · prototype

```
void FVerticalSlotExtension::ExtendSelection(const TArray<FWidgetReference> & Selection,TArray<TSharedRef<FDesignerSurfaceElement>> & SurfaceElements)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109909)

<a id="sym-1109917"></a>

## FVerticalSlotExtension::CanShift

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 23 · prototype

```
bool FVerticalSlotExtension::CanShift(int32 ShiftAmount) const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109910)

<a id="sym-1109918"></a>

## FVerticalSlotExtension::HandleShiftVertical

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 25 · prototype

```
FReply FVerticalSlotExtension::HandleShiftVertical(int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109911)

<a id="sym-1109919"></a>

## FVerticalSlotExtension::ShiftVertical

Source/Editor/UMGEditor/Private/Extensions/VerticalSlotExtension.h, строка 27 · prototype

```
void FVerticalSlotExtension::ShiftVertical(UWidget * Widget,int32 ShiftAmount)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109912)

<a id="sym-1109920"></a>

## UE::FieldNotification::FCustomizationHelper::CustomizeVariableDetails

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 26 · function

```
void UE::FieldNotification::FCustomizationHelper::CustomizeVariableDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 26–62

```
28 Вызывает PropertiesBeingCustomized.Reset()
30 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
31 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectsBeingCustomized)
32 Если (ObjectsBeingCustomized.Num() > 0)
34   Перебор — for (TWeakObjectPtr<UObject>& Obj : ObjectsBeingCustomized)
36     Объявляет — UPropertyWrapper* PropertyWrapper = Cast<UPropertyWrapper>(Obj.Get());
37     Объявляет — FProperty* PropertyBeingCustomized = PropertyWrapper ? PropertyWrapper->GetProperty() : nullptr;
38     Если (PropertyBeingCustomized && !PropertyBeingCustomized->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
40       Вызывает PropertiesBeingCustomized.Emplace(PropertyBeingCustomized)
42       Объявляет — const FText ToolTip = LOCTEXT("FieldNotifyToolTip", "Generate a field entry for the Field Notification system.");
43       Операция — DetailLayout.EditCategory("Variable") .AddCustomRow(LOCTEXT("FieldNotify", "Field Notify")) .NameContent() [ SNew(STextBlock) .Font(DetailLayout.GetDetailFont()) .Text(LOCTEXT("FieldNotify", "Field Notify")) .ToolTipText(ToolTip) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Raw(this, &FCustomizationHelper::IsPropertyFieldNotifyChecked) .OnCheckStateChanged_Raw(this, &FCustomizationHelper::HandlePropertyFieldNotifyCheckStateChanged) .ToolTipText(ToolTip) ]
```

<a id="sym-1109921"></a>

## UE::FieldNotification::FCustomizationHelper::CustomizeFunctionDetails

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 65 · function

```
void UE::FieldNotification::FCustomizationHelper::CustomizeFunctionDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 65–99

```
67 Вызывает FunctionsBeingCustomized.Reset()
69 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
70 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectsBeingCustomized)
71 Если (ObjectsBeingCustomized.Num() > 0)
73   Перебор — for (TWeakObjectPtr<UObject>& Obj : ObjectsBeingCustomized)
75     Если (UK2Node_FunctionEntry* Function = FindFunctionEntry(Obj.Get()))
77       Вызывает FunctionsBeingCustomized.Emplace(Function)
79       Объявляет — const FText ToolTip = LOCTEXT("FieldNotifyToolTip", "Generate a field entry for the Field Notification system.");
80       Операция — DetailLayout.EditCategory("Graph") .AddCustomRow(LOCTEXT("FieldNotify", "Field Notify")) .NameContent() [ SNew(STextBlock) .Font(DetailLayout.GetDetailFont()) .Text(LOCTEXT("FieldNotify", "Field Notify")) .ToolTipText(ToolTip) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Raw(this, &FCustomizationHelper::IsFunctionFieldNotifyChecked) .OnCheckStateChanged_Raw(this, &FCustomizationHelper::HandleFunctionFieldNotifyCheckStateChanged) .ToolTipText(ToolTip) ]
```

<a id="sym-1109922"></a>

## UE::FieldNotification::FCustomizationHelper::IsPropertyFieldNotifyChecked

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 102 · function

```
ECheckBoxState UE::FieldNotification::FCustomizationHelper::IsPropertyFieldNotifyChecked() const
```

AST · строки 102–122

```
104 Объявляет — TOptional<ECheckBoxState> ResultState;
105 Перебор — for (const TWeakFieldPtr<FProperty>& WeakProperty : PropertiesBeingCustomized)
107   Если (const FProperty* Property = WeakProperty.Get())
109     Объявляет — ECheckBoxState State = Property->HasMetaData(MetaData_FieldNotify) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
110     Если (ResultState.IsSet() && ResultState.GetValue() != State)
112       Возвращает ECheckBoxState::Undetermined
114     Записывает в ResultState значение State
116   Иначе
118     Возвращает ECheckBoxState::Undetermined
121 Возвращает ResultState.IsSet() ? ResultState.GetValue() : ECheckBoxState::Undetermined
```

<a id="sym-1109923"></a>

## UE::FieldNotification::FCustomizationHelper::HandlePropertyFieldNotifyCheckStateChanged

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 125 · function

```
void UE::FieldNotification::FCustomizationHelper::HandlePropertyFieldNotifyCheckStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 125–152

```
127 Если (UWidgetBlueprint* WidgetBlueprintPtr = Blueprint.Get())
129   Перебор — for (TWeakFieldPtr<FProperty>& WeakProperty : PropertiesBeingCustomized)
131     Если (FProperty* Property = WeakProperty.Get())
133       Перебор — for (FBPVariableDescription& VariableDescription : WidgetBlueprintPtr->NewVariables)
135         Если (VariableDescription.VarName == Property->GetFName())
137           Если (CheckBoxState == ECheckBoxState::Checked)
139             Вызывает Property->SetMetaData(MetaData_FieldNotify, TEXT(""))
140             Вызывает VariableDescription.SetMetaData(MetaData_FieldNotify, FString())
142           Иначе
144             Вызывает Property->RemoveMetaData(MetaData_FieldNotify)
145             Вызывает VariableDescription.RemoveMetaData(MetaData_FieldNotify)
```

<a id="sym-1109924"></a>

## UE::FieldNotification::FCustomizationHelper::IsFunctionFieldNotifyChecked

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 155 · function

```
ECheckBoxState UE::FieldNotification::FCustomizationHelper::IsFunctionFieldNotifyChecked() const
```

AST · строки 155–175

```
157 Объявляет — TOptional<ECheckBoxState> ResultState;
158 Перебор — for (const TWeakObjectPtr<UK2Node_FunctionEntry>& WeakFunction : FunctionsBeingCustomized)
160   Если (const UK2Node_FunctionEntry* Function = WeakFunction.Get())
162     Объявляет — ECheckBoxState State = Function->MetaData.HasMetaData(MetaData_FieldNotify) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
163     Если (ResultState.IsSet() && ResultState.GetValue() != State)
165       Возвращает ECheckBoxState::Undetermined
167     Записывает в ResultState значение State
169   Иначе
171     Возвращает ECheckBoxState::Undetermined
174 Возвращает ResultState.IsSet() ? ResultState.GetValue() : ECheckBoxState::Undetermined
```

<a id="sym-1109925"></a>

## UE::FieldNotification::FCustomizationHelper::HandleFunctionFieldNotifyCheckStateChanged

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 178 · function

```
void UE::FieldNotification::FCustomizationHelper::HandleFunctionFieldNotifyCheckStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 178–197

```
180 Если (UWidgetBlueprint* WidgetBlueprintPtr = Blueprint.Get())
182   Перебор — for (TWeakObjectPtr<UK2Node_FunctionEntry>& WeakFunction : FunctionsBeingCustomized)
184     Если (UK2Node_FunctionEntry* Function = WeakFunction.Get())
186       Если (CheckBoxState == ECheckBoxState::Checked)
188         Вызывает Function->MetaData.SetMetaData(MetaData_FieldNotify, FString())
190       Иначе
192         Вызывает Function->MetaData.RemoveMetaData(MetaData_FieldNotify)
```

<a id="sym-1109926"></a>

## UE::FieldNotification::FCustomizationHelper::FindFunctionEntry

Source/Editor/UMGEditor/Private/FieldNotification/CustomizationHelper.cpp, строка 200 · function

```
UK2Node_FunctionEntry * UE::FieldNotification::FCustomizationHelper::FindFunctionEntry(UObject * Object) const
```

AST · строки 200–217

```
202 Если (UK2Node_FunctionEntry* Function = Cast<UK2Node_FunctionEntry>(Object))
204   Возвращает Function
206 Если (UEdGraph* Graph = Cast<UEdGraph>(Object))
208   Перебор — for (UEdGraphNode* GraphNode : Graph->Nodes)
210     Если (UK2Node_FunctionEntry* Function = Cast<UK2Node_FunctionEntry>(GraphNode))
212       Возвращает Function
216 Возвращает nullptr
```

<a id="sym-1109927"></a>

## FGraphFunctionDetailsCustomization::FGraphFunctionDetailsCustomization

Source/Editor/UMGEditor/Private/Graph/GraphFunctionDetailsCustomization.cpp, строка 13 · function

```
FGraphFunctionDetailsCustomization::FGraphFunctionDetailsCustomization(UWidgetBlueprint * InBlueprint)
```

AST · строки 13–15

```
14 Инициализирует — : Helper(MakePimpl<UE::FieldNotification::FCustomizationHelper>(InBlueprint))
15 Пустое тело функции.
```

<a id="sym-1109928"></a>

## FGraphFunctionDetailsCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Graph/GraphFunctionDetailsCustomization.cpp, строка 17 · function

```
TSharedPtr<IDetailCustomization> FGraphFunctionDetailsCustomization::MakeInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 17–44

```
19 Объявляет — const TArray<UObject*>* Objects = (InBlueprintEditor.IsValid() ? InBlueprintEditor->GetObjectsCurrentlyBeingEdited() : nullptr);
20 Если (Objects)
22   Объявляет — TOptional<UWidgetBlueprint*> FinalBlueprint;
23   Перебор — for (UObject* Object : *Objects)
25     Объявляет — UWidgetBlueprint* Blueprint = Cast<UWidgetBlueprint>(Object);
26     Если (Blueprint == nullptr)
28       Возвращает nullptr
30     Если (FinalBlueprint.IsSet() && FinalBlueprint.GetValue() != Blueprint)
32       Возвращает nullptr
34     Записывает в FinalBlueprint значение Blueprint
37   Если (FinalBlueprint.IsSet())
39     Возвращает MakeShareable(new FGraphFunctionDetailsCustomization(FinalBlueprint.GetValue()))
43 Возвращает nullptr
```

<a id="sym-1109929"></a>

## FGraphFunctionDetailsCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Graph/GraphFunctionDetailsCustomization.cpp, строка 46 · function

```
void FGraphFunctionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Передаёт управление Helper->CustomizeFunctionDetails с аргументами DetailLayout. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Helper->CustomizeFunctionDetails(DetailLayout)
```

<a id="sym-1109930"></a>

## FGraphFunctionDetailsCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Graph/GraphFunctionDetailsCustomization.h, строка 21 · prototype

```
TSharedPtr<IDetailCustomization> FGraphFunctionDetailsCustomization::MakeInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109928)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1109931"></a>

## FGraphFunctionDetailsCustomization::FGraphFunctionDetailsCustomization

Source/Editor/UMGEditor/Private/Graph/GraphFunctionDetailsCustomization.h, строка 23 · prototype

```
FGraphFunctionDetailsCustomization::FGraphFunctionDetailsCustomization(UWidgetBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109927)

<a id="sym-1109932"></a>

## FGraphFunctionDetailsCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Graph/GraphFunctionDetailsCustomization.h, строка 26 · prototype

```
void FGraphFunctionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109929)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-1109933"></a>

## FGraphVariableDetailsCustomization::FGraphVariableDetailsCustomization

Source/Editor/UMGEditor/Private/Graph/GraphVariableDetailsCustomization.cpp, строка 13 · function

```
FGraphVariableDetailsCustomization::FGraphVariableDetailsCustomization(UWidgetBlueprint * InBlueprint)
```

AST · строки 13–15

```
14 Инициализирует — : Helper(MakePimpl<UE::FieldNotification::FCustomizationHelper>(InBlueprint))
15 Пустое тело функции.
```

<a id="sym-1109934"></a>

## FGraphVariableDetailsCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Graph/GraphVariableDetailsCustomization.cpp, строка 17 · function

```
TSharedPtr<IDetailCustomization> FGraphVariableDetailsCustomization::MakeInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 17–44

```
19 Объявляет — const TArray<UObject*>* Objects = (InBlueprintEditor.IsValid() ? InBlueprintEditor->GetObjectsCurrentlyBeingEdited() : nullptr);
20 Если (Objects)
22   Объявляет — TOptional<UWidgetBlueprint*> FinalBlueprint;
23   Перебор — for (UObject* Object : *Objects)
25     Объявляет — UWidgetBlueprint* Blueprint = Cast<UWidgetBlueprint>(Object);
26     Если (Blueprint == nullptr)
28       Возвращает nullptr
30     Если (FinalBlueprint.IsSet() && FinalBlueprint.GetValue() != Blueprint)
32       Возвращает nullptr
34     Записывает в FinalBlueprint значение Blueprint
37   Если (FinalBlueprint.IsSet())
39     Возвращает MakeShareable(new FGraphVariableDetailsCustomization(FinalBlueprint.GetValue()))
43 Возвращает nullptr
```

<a id="sym-1109935"></a>

## FGraphVariableDetailsCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Graph/GraphVariableDetailsCustomization.cpp, строка 46 · function

```
void FGraphVariableDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Передаёт управление Helper->CustomizeVariableDetails с аргументами DetailLayout. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Helper->CustomizeVariableDetails(DetailLayout)
```

<a id="sym-1109936"></a>

## FGraphVariableDetailsCustomization::MakeInstance

Source/Editor/UMGEditor/Private/Graph/GraphVariableDetailsCustomization.h, строка 21 · prototype

```
TSharedPtr<IDetailCustomization> FGraphVariableDetailsCustomization::MakeInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109934)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1109937"></a>

## FGraphVariableDetailsCustomization::FGraphVariableDetailsCustomization

Source/Editor/UMGEditor/Private/Graph/GraphVariableDetailsCustomization.h, строка 23 · prototype

```
FGraphVariableDetailsCustomization::FGraphVariableDetailsCustomization(UWidgetBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109933)

<a id="sym-1109938"></a>

## FGraphVariableDetailsCustomization::CustomizeDetails

Source/Editor/UMGEditor/Private/Graph/GraphVariableDetailsCustomization.h, строка 26 · prototype

```
void FGraphVariableDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109935)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-1109939"></a>

## FUMGGraphPanelPinFactory::CreatePin

Source/Editor/UMGEditor/Private/Graph/UMGGraphPanelPinFactory.h, строка 16 · function

```
TSharedPtr<class SGraphPin> FUMGGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 16–30

```
18 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
20   Если (UScriptStruct* PinStructType = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
22     Если (PinStructType == FFieldNotificationId::StaticStruct())
24       Возвращает SNew(UE::FieldNotification::SFieldNotificationGraphPin, InPin)
29 Возвращает nullptr
```

<a id="sym-1109940"></a>

## FHierarchyWidgetDragDropOp::New

Source/Editor/UMGEditor/Private/Hierarchy/HierarchyWidgetDragDropOp.cpp, строка 11 · function

```
TSharedRef<FHierarchyWidgetDragDropOp> FHierarchyWidgetDragDropOp::New(UWidgetBlueprint * Blueprint,const TArray<FWidgetReference> & InWidgets)
```

AST · строки 11–38

```
13 Вызывает check(InWidgets.Num() > 0)
15 Объявляет — TSharedRef<FHierarchyWidgetDragDropOp> Operation = MakeShareable(new FHierarchyWidgetDragDropOp());
18 Если (InWidgets.Num() == 1)
20   Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText = InWidgets[0].GetTemplate()->GetLabelText()
22 Иначе
24   Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText = LOCTEXT("Designer_DragMultipleWidgets", "Multiple Widgets")
27 Перебор — for (const auto& Widget : InWidgets)
29   Вызывает Operation->WidgetReferences.Add(Widget)
32 Вызывает Operation->Construct()
34 Вызывает Blueprint->WidgetTree->SetFlags(RF_Transactional)
35 Вызывает Blueprint->WidgetTree->Modify()
37 Возвращает Operation
```

<a id="sym-1109941"></a>

## FHierarchyWidgetDragDropOp::GetWidgetReferences

Source/Editor/UMGEditor/Private/Hierarchy/HierarchyWidgetDragDropOp.cpp, строка 40 · function

```
const TArrayView<const FWidgetReference> FHierarchyWidgetDragDropOp::GetWidgetReferences() const
```

Возвращает результат MakeArrayView с аргументами WidgetReferences. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeArrayView(WidgetReferences)
```

<a id="sym-1109942"></a>

## FHierarchyWidgetDragDropOp::HasOriginatedFrom

Source/Editor/UMGEditor/Private/Hierarchy/HierarchyWidgetDragDropOp.cpp, строка 45 · function

```
bool FHierarchyWidgetDragDropOp::HasOriginatedFrom(const TSharedPtr<FWidgetBlueprintEditor> & BlueprintEditor) const
```

AST · строки 45–55

```
47 Перебор — for (const FWidgetReference& Widget : WidgetReferences)
49   Если (Widget.GetWidgetEditor() != BlueprintEditor)
51     Возвращает false
54 Возвращает true
```

<a id="sym-1109943"></a>

## SHierarchyView::Construct

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 23 · function

```
void SHierarchyView::Construct(const FArguments & InArgs,TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor,USimpleConstructionScript * InSCS)
```

AST · строки 23–83

```
25 Записывает в BlueprintEditor значение InBlueprintEditor
26 Записывает в bRebuildTreeRequested значение false
27 Записывает в bIsUpdatingSelection значение false
30 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &SHierarchyView::OnObjectsReplaced)
33 Записывает в SearchBoxWidgetFilter значение MakeShareable(new WidgetTextFilter(WidgetTextFilter::FItemToStringArray::CreateSP(this, &SHierarchyView::GetWidgetFilterStrings)))
35 Объявляет — UWidgetBlueprint* Blueprint = GetBlueprint();
36 Вызывает Blueprint->OnChanged().AddRaw(this, &SHierarchyView::OnBlueprintChanged)
37 Вызывает Blueprint->OnCompiled().AddRaw(this, &SHierarchyView::OnBlueprintChanged)
39 Записывает в FilterHandler значение MakeShareable(new TreeFilterHandler< TSharedPtr<FHierarchyModel> >())
40 Вызывает FilterHandler->SetFilter(SearchBoxWidgetFilter.Get())
41 Вызывает FilterHandler->SetRootItems(&RootWidgets, &TreeRootWidgets)
42 Вызывает FilterHandler->SetGetChildrenDelegate(TreeFilterHandler< TSharedPtr<FHierarchyModel> >::FOnGetChildren::CreateRaw(this, &SHierarchyView::WidgetHierarchy_OnGetChildren))
44 Записывает в CommandList значение MakeShareable(new FUICommandList)
46 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SHierarchyView::BeginRename), FCanExecuteAction::CreateSP(this, &SHierarchyView::CanRename) )
52 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(LOCTEXT("SearchWidgets", "Search Widgets")) .OnTextChanged(this, &SHierarchyView::OnSearchChanged) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TreeViewArea, SBorder) .Padding(0) .BorderImage( FAppStyle::GetBrush( "NoBrush" ) ) ] ] ]
78 Вызывает RebuildTreeView()
80 Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanged.AddRaw(this, &SHierarchyView::OnEditorSelectionChanged)
82 Записывает в bRefreshRequested значение true
```

<a id="sym-1109944"></a>

## SHierarchyView::~SHierarchyView

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 85 · function

```
SHierarchyView::~SHierarchyView()
```

AST · строки 85–100

```
87 Объявляет — UWidgetBlueprint* Blueprint = GetBlueprint();
88 Если ( Blueprint )
90   Вызывает Blueprint->OnChanged().RemoveAll(this)
91   Вызывает Blueprint->OnCompiled().RemoveAll(this)
94 Если ( BlueprintEditor.IsValid() )
96   Вызывает BlueprintEditor.Pin()->OnSelectedWidgetsChanged.RemoveAll(this)
99 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1109945"></a>

## SHierarchyView::Tick

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 102 · function

```
void SHierarchyView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 102–120

```
104 Если ( bRebuildTreeRequested || bRefreshRequested )
106   Если ( bRebuildTreeRequested )
108     Вызывает RebuildTreeView()
111   Вызывает RefreshTree()
113   Вызывает UpdateItemsExpansionFromModel()
115   Вызывает OnEditorSelectionChanged()
117   Записывает в bRefreshRequested значение false
118   Записывает в bRebuildTreeRequested значение false
```

<a id="sym-1109946"></a>

## SHierarchyView::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 122 · function

```
void SHierarchyView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 122–127

```
124 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
126 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
```

<a id="sym-1109947"></a>

## SHierarchyView::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 129 · function

```
void SHierarchyView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 129–134

```
131 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
133 Вызывает BlueprintEditor.Pin()->ClearHoveredWidget()
```

<a id="sym-1109948"></a>

## SHierarchyView::WidgetHierarchy_OnMouseClick

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 136 · function

```
void SHierarchyView::WidgetHierarchy_OnMouseClick(TSharedPtr<FHierarchyModel> InItem)
```

AST · строки 136–139

```
138 Записывает в BlueprintEditor.Pin()->PasteDropLocation значение FVector2D(0, 0)
```

<a id="sym-1109949"></a>

## SHierarchyView::OnKeyDown

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 141 · function

```
FReply SHierarchyView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 141–155

```
144 Если ( BlueprintEditor.Pin()->DesignerCommandList->ProcessCommandBindings(InKeyEvent) )
146   Возвращает FReply::Handled()
149 Если ( CommandList->ProcessCommandBindings(InKeyEvent) )
151   Возвращает FReply::Handled()
154 Возвращает FReply::Unhandled()
```

<a id="sym-1109950"></a>

## SHierarchyView::BeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 157 · function

```
void SHierarchyView::BeginRename()
```

AST · строки 157–161

```
159 Объявляет — TArray< TSharedPtr<FHierarchyModel> > SelectedItems = WidgetTreeView->GetSelectedItems();
160 Вызывает SelectedItems[0]->RequestBeginRename()
```

<a id="sym-1109951"></a>

## SHierarchyView::CanRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 163 · function

```
bool SHierarchyView::CanRename() const
```

AST · строки 163–167

```
165 Объявляет — TArray< TSharedPtr<FHierarchyModel> > SelectedItems = WidgetTreeView->GetSelectedItems();
166 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->CanRename()
```

<a id="sym-1109952"></a>

## SHierarchyView::GetWidgetFilterStrings

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 169 · function

```
void SHierarchyView::GetWidgetFilterStrings(TSharedPtr<FHierarchyModel> Item,TArray<FString> & OutStrings)
```

Передаёт управление Item->GetFilterStrings с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Item->GetFilterStrings(OutStrings)
```

<a id="sym-1109953"></a>

## SHierarchyView::OnSearchChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 174 · function

```
void SHierarchyView::OnSearchChanged(const FText & InFilterText)
```

AST · строки 174–192

```
176 Записывает в bRefreshRequested значение true
177 Объявляет — const bool bFilteringEnabled = !InFilterText.IsEmpty();
178 Если (bFilteringEnabled != FilterHandler->GetIsEnabled())
180   Вызывает FilterHandler->SetIsEnabled(bFilteringEnabled)
181   Если (bFilteringEnabled)
183     Вызывает SaveItemsExpansion()
185   Иначе
187     Вызывает RestoreItemsExpansion()
190 Вызывает SearchBoxWidgetFilter->SetRawFilterText(InFilterText)
191 Вызывает SearchBoxPtr->SetError(SearchBoxWidgetFilter->GetFilterErrorText())
```

<a id="sym-1109954"></a>

## SHierarchyView::GetSearchText

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 194 · function

```
FText SHierarchyView::GetSearchText() const
```

Возвращает результат SearchBoxWidgetFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает SearchBoxWidgetFilter->GetRawFilterText()
```

<a id="sym-1109955"></a>

## SHierarchyView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 199 · function

```
void SHierarchyView::OnEditorSelectionChanged()
```

AST · строки 199–212

```
201 Если ( !bIsUpdatingSelection )
203   Вызывает WidgetTreeView->ClearSelection()
205   Если ( RootWidgets.Num() > 0 )
207     Вызывает RootWidgets[0]->RefreshSelection()
210   Вызывает RestoreSelectedItems()
```

<a id="sym-1109956"></a>

## SHierarchyView::GetBlueprint

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 214 · function

```
UWidgetBlueprint * SHierarchyView::GetBlueprint() const
```

AST · строки 214–223

```
216 Если ( BlueprintEditor.IsValid() )
218   Объявляет — UBlueprint* BP = BlueprintEditor.Pin()->GetBlueprintObj();
219   Возвращает CastChecked<UWidgetBlueprint>(BP)
222 Возвращает nullptr
```

<a id="sym-1109957"></a>

## SHierarchyView::OnBlueprintChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 225 · function

```
void SHierarchyView::OnBlueprintChanged(UBlueprint * InBlueprint)
```

AST · строки 225–231

```
227 Если ( InBlueprint )
229   Записывает в bRefreshRequested значение true
```

<a id="sym-1109958"></a>

## SHierarchyView::WidgetHierarchy_OnContextMenuOpening

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 233 · function

```
TSharedPtr<SWidget> SHierarchyView::WidgetHierarchy_OnContextMenuOpening()
```

AST · строки 233–256

```
235 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
237 Вызывает FWidgetBlueprintEditorUtils::CreateWidgetContextMenu(MenuBuilder, BlueprintEditor.Pin().ToSharedRef(), FVector2D(0, 0))
239 Вызывает MenuBuilder.BeginSection("Expansion", LOCTEXT("Expansion", "Expansion"))
241 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "CollapseAll_Label", "Collapse All" ), LOCTEXT( "CollapseAll_Tooltip", "Collapses this item and all children" ), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SHierarchyView::SetItemExpansionRecursive_SelectedItems, false)) )
248 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "ExpandAll_Label", "Expand All" ), LOCTEXT( "ExpandAll_Tooltip", "Expands this item and all children" ), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SHierarchyView::SetItemExpansionRecursive_SelectedItems, true)) )
255 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1109959"></a>

## SHierarchyView::WidgetHierarchy_OnGetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 258 · function

```
void SHierarchyView::WidgetHierarchy_OnGetChildren(TSharedPtr<FHierarchyModel> InParent,TArray<TSharedPtr<FHierarchyModel>> & OutChildren)
```

Передаёт управление InParent->GatherChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает InParent->GatherChildren(OutChildren)
```

<a id="sym-1109960"></a>

## SHierarchyView::WidgetHierarchy_OnGenerateRow

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 263 · function

```
TSharedRef<ITableRow> SHierarchyView::WidgetHierarchy_OnGenerateRow(TSharedPtr<FHierarchyModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 263–267

```
265 Возвращает SNew(SHierarchyViewItem, OwnerTable, InItem) .HighlightText(this, &SHierarchyView::GetSearchText)
```

<a id="sym-1109961"></a>

## SHierarchyView::WidgetHierarchy_OnSelectionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 269 · function

```
void SHierarchyView::WidgetHierarchy_OnSelectionChanged(TSharedPtr<FHierarchyModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 269–294

```
271 Если ( SelectInfo != ESelectInfo::Direct )
273   Записывает в bIsUpdatingSelection значение true
275   Объявляет — TArray< TSharedPtr<FHierarchyModel> > SelectedItems = WidgetTreeView->GetSelectedItems();
277   Объявляет — TSet<FWidgetReference> Clear;
278   Вызывает BlueprintEditor.Pin()->SelectWidgets(Clear, false)
280   Перебор — for ( TSharedPtr<FHierarchyModel>& Item : SelectedItems )
282     Вызывает Item->OnSelection()
285   Если ( RootWidgets.Num() > 0 )
287     Вызывает RootWidgets[0]->RefreshSelection()
290   Записывает в BlueprintEditor.Pin()->PasteDropLocation значение FVector2D(0, 0)
292   Записывает в bIsUpdatingSelection значение false
```

<a id="sym-1109962"></a>

## SHierarchyView::WidgetHierarchy_OnExpansionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 296 · function

```
void SHierarchyView::WidgetHierarchy_OnExpansionChanged(TSharedPtr<FHierarchyModel> Item,bool bExpanded)
```

Передаёт управление Item->SetExpanded с аргументами bExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает Item->SetExpanded(bExpanded)
```

<a id="sym-1109963"></a>

## SHierarchyView::HandleDeleteSelected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 301 · function

```
FReply SHierarchyView::HandleDeleteSelected()
```

AST · строки 301–308

```
303 Объявляет — TSet<FWidgetReference> SelectedWidgets = BlueprintEditor.Pin()->GetSelectedWidgets();
305 Вызывает FWidgetBlueprintEditorUtils::DeleteWidgets(GetBlueprint(), FWidgetBlueprintEditorUtils::ResolveWidgetTemplates(SelectedWidgets), FWidgetBlueprintEditorUtils::EDeleteWidgetWarningType::WarnAndAskUser)
307 Возвращает FReply::Handled()
```

<a id="sym-1109964"></a>

## SHierarchyView::RefreshTree

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 310 · function

```
void SHierarchyView::RefreshTree()
```

AST · строки 310–316

```
312 Вызывает RootWidgets.Empty()
313 Вызывает RootWidgets.Add( MakeShareable(new FHierarchyRoot(BlueprintEditor.Pin())) )
315 Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-1109965"></a>

## SHierarchyView::RebuildTreeView

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 318 · function

```
void SHierarchyView::RebuildTreeView()
```

AST · строки 318–348

```
320 Объявляет — float OldScrollOffset = 0.0f;
322 Если (WidgetTreeView.IsValid())
324   Записывает в OldScrollOffset значение WidgetTreeView->GetScrollOffset()
327 Вызывает SAssignNew(WidgetTreeView, STreeView< TSharedPtr<FHierarchyModel> >) .SelectionMode(ESelectionMode::Multi) .OnGetChildren(FilterHandler.ToSharedRef(), &TreeFilterHandler< TSharedPtr<FHierarchyModel> >::OnGetFilteredChildren) .OnGenerateRow(this, &SHierarchyView::WidgetHierarchy_OnGenerateRow) .OnSelectionChanged(this, &SHierarchyView::WidgetHierarchy_OnSelectionChanged) .OnExpansionChanged(this, &SHierarchyView::WidgetHierarchy_OnExpansionChanged) .OnContextMenuOpening(this, &SHierarchyView::WidgetHierarchy_OnContextMenuOpening) .OnSetExpansionRecursive(this, &SHierarchyView::SetItemExpansionRecursive) .TreeItemsSource(&TreeRootWidgets) .OnMouseButtonClick(this, &SHierarchyView::WidgetHierarchy_OnMouseClick)
338 Вызывает FilterHandler->SetTreeView(WidgetTreeView.Get())
340 Вызывает TreeViewArea->SetContent( SNew(SScrollBorder, WidgetTreeView.ToSharedRef()) [ WidgetTreeView.ToSharedRef() ])
347 Вызывает WidgetTreeView->SetScrollOffset(OldScrollOffset)
```

<a id="sym-1109966"></a>

## SHierarchyView::OnObjectsReplaced

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 350 · function

```
void SHierarchyView::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 350–363

```
352 Если ( !bRebuildTreeRequested )
354   Перебор — for ( const auto& Entry : ReplacementMap )
356     Если ( Entry.Key->IsA<UVisual>() )
358       Записывает в bRefreshRequested значение true
359       Записывает в bRebuildTreeRequested значение true
```

<a id="sym-1109967"></a>

## SHierarchyView::UpdateItemsExpansionFromModel

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 365 · function

```
void SHierarchyView::UpdateItemsExpansionFromModel()
```

AST · строки 365–371

```
367 Перебор — for (TSharedPtr<FHierarchyModel>& Model : RootWidgets)
369   Вызывает RecursiveExpand(Model, EExpandBehavior::FromModel)
```

<a id="sym-1109968"></a>

## SHierarchyView::RestoreItemsExpansion

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 373 · function

```
void SHierarchyView::RestoreItemsExpansion()
```

AST · строки 373–379

```
375 Перебор — for (TSharedPtr<FHierarchyModel>& Model : RootWidgets)
377   Вызывает RecursiveExpand(Model, EExpandBehavior::RestoreFromPrevious)
```

<a id="sym-1109969"></a>

## SHierarchyView::SaveItemsExpansion

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 381 · function

```
void SHierarchyView::SaveItemsExpansion()
```

AST · строки 381–398

```
383 Вызывает ExpandedItemNames.Empty()
385 Если (WidgetTreeView.IsValid())
387   Объявляет — TSet< TSharedPtr<FHierarchyModel> > ExpandedItems;
388   Вызывает WidgetTreeView->GetExpandedItems(ExpandedItems)
390   Перебор — for (TSharedPtr<FHierarchyModel> Item : ExpandedItems)
392     Если (Item.IsValid())
394       Вызывает ExpandedItemNames.Add(Item->GetUniqueName())
```

<a id="sym-1109970"></a>

## SHierarchyView::RecursiveExpand

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 400 · function

```
void SHierarchyView::RecursiveExpand(TSharedPtr<FHierarchyModel> & Model,EExpandBehavior ExpandBehavior)
```

AST · строки 400–441

```
402 Объявляет — bool bShouldExpandItem = true;
404 Выбор ветви — switch (ExpandBehavior)
406   Ветка EExpandBehavior::NeverExpand
408     Записывает в bShouldExpandItem значение false
410     Выходит из ближайшего цикла или switch — break;
412   Ветка EExpandBehavior::RestoreFromPrevious
414     Записывает в bShouldExpandItem значение ExpandedItemNames.Contains(Model->GetUniqueName())
416     Выходит из ближайшего цикла или switch — break;
418   Ветка EExpandBehavior::AlwaysExpand
420     Записывает в bShouldExpandItem значение true
422     Выходит из ближайшего цикла или switch — break;
424   Ветка EExpandBehavior::FromModel
425   Ветка default
427     Записывает в bShouldExpandItem значение Model->IsExpanded()
429     Выходит из ближайшего цикла или switch — break;
432 Вызывает WidgetTreeView->SetItemExpansion(Model, bShouldExpandItem)
434 Объявляет — TArray< TSharedPtr<FHierarchyModel> > Children;
435 Вызывает Model->GatherChildren(Children)
437 Перебор — for (TSharedPtr<FHierarchyModel>& ChildModel : Children)
439   Вызывает RecursiveExpand(ChildModel, ExpandBehavior)
```

<a id="sym-1109971"></a>

## SHierarchyView::RestoreSelectedItems

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 443 · function

```
void SHierarchyView::RestoreSelectedItems()
```

AST · строки 443–455

```
447 Вызывает WidgetTreeView->SetSelectionMode(ESelectionMode::Single)
449 Перебор — for ( TSharedPtr<FHierarchyModel>& Model : RootWidgets )
451   Вызывает RecursiveSelection(Model)
454 Вызывает WidgetTreeView->SetSelectionMode(ESelectionMode::Multi)
```

<a id="sym-1109972"></a>

## SHierarchyView::RecursiveSelection

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 457 · function

```
void SHierarchyView::RecursiveSelection(TSharedPtr<FHierarchyModel> & Model)
```

AST · строки 457–478

```
459 Если ( Model->ContainsSelection() )
462   Вызывает WidgetTreeView->SetItemExpansion(Model, true)
464   Объявляет — TArray< TSharedPtr<FHierarchyModel> > Children;
465   Вызывает Model->GatherChildren(Children)
467   Перебор — for ( TSharedPtr<FHierarchyModel>& ChildModel : Children )
469     Вызывает RecursiveSelection(ChildModel)
473 Если ( Model->IsSelected() )
475   Вызывает WidgetTreeView->SetItemSelection(Model, true, ESelectInfo::Direct)
476   Вызывает WidgetTreeView->RequestScrollIntoView(Model)
```

<a id="sym-1109973"></a>

## SHierarchyView::SetItemExpansionRecursive

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 480 · function

```
void SHierarchyView::SetItemExpansionRecursive(TSharedPtr<FHierarchyModel> Model,bool bInExpansionState)
```

AST · строки 480–486

```
482 Если (Model.IsValid())
484   Вызывает RecursiveExpand(Model, bInExpansionState ? EExpandBehavior::AlwaysExpand : EExpandBehavior::NeverExpand)
```

<a id="sym-1109974"></a>

## SHierarchyView::SetItemExpansionRecursive_SelectedItems

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.cpp, строка 488 · function

```
void SHierarchyView::SetItemExpansionRecursive_SelectedItems(const bool bInExpansionState)
```

AST · строки 488–494

```
490 Перебор — for (const TSharedPtr<FHierarchyModel>& Item : WidgetTreeView->GetSelectedItems())
492   Вызывает SetItemExpansionRecursive(Item, bInExpansionState)
```

<a id="sym-1109975"></a>

## SHierarchyView::SLATE_BEGIN_ARGS

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 31 · function

```
SHierarchyView::SLATE_BEGIN_ARGS(SHierarchyView)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1109976"></a>

## SHierarchyView::SLATE_END_ARGS

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 32 · prototype

```
SHierarchyView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1109977"></a>

## SHierarchyView::~SHierarchyView

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 36 · prototype

```
SHierarchyView::~SHierarchyView()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109944)

<a id="sym-1109978"></a>

## SHierarchyView::Tick

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 39 · prototype

```
void SHierarchyView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109945)

Комментарий исходника

```
Begin SWidget
```

<a id="sym-1109979"></a>

## SHierarchyView::OnMouseEnter

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 40 · prototype

```
void SHierarchyView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109946)

<a id="sym-1109980"></a>

## SHierarchyView::OnMouseLeave

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 41 · prototype

```
void SHierarchyView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109947)

<a id="sym-1109981"></a>

## SHierarchyView::OnKeyDown

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 42 · prototype

```
FReply SHierarchyView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109949)

<a id="sym-1109982"></a>

## SHierarchyView::BuildWrapWithMenu

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 46 · prototype

```
void SHierarchyView::BuildWrapWithMenu(FMenuBuilder & Menu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1109983"></a>

## SHierarchyView::WidgetHierarchy_OnContextMenuOpening

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 47 · prototype

```
TSharedPtr<SWidget> SHierarchyView::WidgetHierarchy_OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109958)

<a id="sym-1109984"></a>

## SHierarchyView::WidgetHierarchy_OnGetChildren

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 48 · prototype

```
void SHierarchyView::WidgetHierarchy_OnGetChildren(TSharedPtr<FHierarchyModel> InParent,TArray<TSharedPtr<FHierarchyModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109959)

<a id="sym-1109985"></a>

## SHierarchyView::WidgetHierarchy_OnGenerateRow

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 49 · prototype

```
TSharedRef<ITableRow> SHierarchyView::WidgetHierarchy_OnGenerateRow(TSharedPtr<FHierarchyModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109960)

<a id="sym-1109986"></a>

## SHierarchyView::WidgetHierarchy_OnSelectionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 50 · prototype

```
void SHierarchyView::WidgetHierarchy_OnSelectionChanged(TSharedPtr<FHierarchyModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109961)

<a id="sym-1109987"></a>

## SHierarchyView::WidgetHierarchy_OnExpansionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 51 · prototype

```
void SHierarchyView::WidgetHierarchy_OnExpansionChanged(TSharedPtr<FHierarchyModel> Item,bool bExpanded)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109962)

<a id="sym-1109988"></a>

## SHierarchyView::WidgetHierarchy_OnMouseClick

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 52 · prototype

```
void SHierarchyView::WidgetHierarchy_OnMouseClick(TSharedPtr<FHierarchyModel> InItem)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109948)

<a id="sym-1109989"></a>

## SHierarchyView::BeginRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 55 · prototype

```
void SHierarchyView::BeginRename()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109950)

<a id="sym-1109990"></a>

## SHierarchyView::CanRename

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 56 · prototype

```
bool SHierarchyView::CanRename() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109951)

<a id="sym-1109991"></a>

## SHierarchyView::GetBlueprint

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 59 · prototype

```
UWidgetBlueprint * SHierarchyView::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1110.md#sym-1109956)

Комментарий исходника

```
@returns the current blueprint being edited
```

<a id="sym-1109992"></a>

## SHierarchyView::OnBlueprintChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 62 · prototype

```
void SHierarchyView::OnBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109957)

Комментарий исходника

```
Called when the blueprint is structurally changed.
```

<a id="sym-1109993"></a>

## SHierarchyView::OnEditorSelectionChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 65 · prototype

```
void SHierarchyView::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109955)

Комментарий исходника

```
Called when the selected widget has changed.  The treeview then needs to match the new selection.
```

<a id="sym-1109994"></a>

## SHierarchyView::ShowDetailsForObjects

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 68 · prototype

```
void SHierarchyView::ShowDetailsForObjects(TArray<UWidget * > Widgets)
```

Комментарий исходника

```
Notifies the details panel that new widgets have been selected.
```

<a id="sym-1109995"></a>

## SHierarchyView::RefreshTree

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 71 · prototype

```
void SHierarchyView::RefreshTree()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109964)

Комментарий исходника

```
Rebuilds the tree structure based on the current filter options
```

<a id="sym-1109996"></a>

## SHierarchyView::RebuildTreeView

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 74 · prototype

```
void SHierarchyView::RebuildTreeView()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109965)

Комментарий исходника

```
Completely regenerates the treeview
```

<a id="sym-1109997"></a>

## SHierarchyView::HandleDeleteSelected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 77 · prototype

```
FReply SHierarchyView::HandleDeleteSelected()
```

[Разбор связанной реализации](symbols-1110.md#sym-1109963)

Комментарий исходника

```
Handles the menu clicking to delete the selected widgets.
```

<a id="sym-1109998"></a>

## SHierarchyView::DeleteSelected

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 80 · prototype

```
void SHierarchyView::DeleteSelected()
```

Комментарий исходника

```
Deletes the selected widgets from the hierarchy
```

<a id="sym-1109999"></a>

## SHierarchyView::WrapSelectedWidgets

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 83 · prototype

```
void SHierarchyView::WrapSelectedWidgets(UClass * WidgetClass)
```

Комментарий исходника

```
Wraps the selected widget using a user selected panel
```

<a id="sym-1110000"></a>

## SHierarchyView::OnSearchChanged

Source/Editor/UMGEditor/Private/Hierarchy/SHierarchyView.h, строка 86 · prototype

```
void SHierarchyView::OnSearchChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1110.md#sym-1109953)

Комментарий исходника

```
Called when the filter text is changed.
```

