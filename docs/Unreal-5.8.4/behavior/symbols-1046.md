# Записи 1045001–1046000

[По модулям](README.md) · [Предыдущий том](symbols-1045.md) · [Следующий том](symbols-1047.md)

<a id="sym-1045001"></a>

## SBlueprintModeSeparator::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 75 · function

```
SBlueprintModeSeparator::SLATE_BEGIN_ARGS(SBlueprintModeSeparator)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1045002"></a>

## SBlueprintModeSeparator::SLATE_END_ARGS

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 76 · function

```
SBlueprintModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 76–85

```
80 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-1045003"></a>

## SBlueprintModeSeparator::ComputeDesiredSize

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 88 · function

```
FVector2D SBlueprintModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 88–93

```
90 Объявляет — const float Height = 20.0f;
91 Объявляет — const float Thickness = 16.0f;
92 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-1045004"></a>

## FKismet2Menu::FillFileMenuBlueprintSection

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 100 · function

```
void FKismet2Menu::FillFileMenuBlueprintSection(UToolMenu * InMenu)
```

AST · строки 100–129

```
102 Объявляет — FToolMenuInsert InsertPosition("FileLoadAndSave", EToolMenuInsertType::After);
105 Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileBlueprint", LOCTEXT("BlueprintHeading", "Blueprint"));
106 Записывает в Section.InsertPosition значение InsertPosition
107 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().CompileBlueprint )
108 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().RefreshAllNodes )
109 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().ReparentBlueprint )
110 Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().BeginBlueprintMerge)
113 Вызывает InMenu->AddDynamicSection("FileDeveloper", FNewToolMenuDelegate::CreateLambda([InsertPosition](UToolMenu* InMenu) { // Only show the developer menu on machines with the solution (assuming they can build it) ISourceCodeAccessModule* SourceCodeAccessModule = FModuleManager::GetModulePtr<ISourceCodeAccessModule>("SourceCodeAccess"); if (SourceCodeAccessModule != nullptr && SourceCodeAccessModule->GetAccessor().CanAccessSourceCode()) { FToolMenuSection& Section = InMenu->AddSection("FileDeveloper"); Section.InsertPosition = InsertPosition; Section.AddSubMenu( "DeveloperMenu", LOCTEXT("DeveloperMenu", "Developer"), LOCTEXT("DeveloperMenu_ToolTip", "Open the developer menu"), FNewToolMenuDelegate::CreateStatic( &FKismet2Menu::FillDeveloperMenu ), false); } }))
```

<a id="sym-1045005"></a>

## FKismet2Menu::FillFileMenuBlueprintSection::__anon4e9609f40102

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 114 · function

```
FKismet2Menu::FillFileMenuBlueprintSection::__anon4e9609f40102(UToolMenu* InMenu)
```

Лямбда AST · строки 114–128

```
113 Захват лямбды — [InsertPosition]
116 Объявляет — ISourceCodeAccessModule* SourceCodeAccessModule = FModuleManager::GetModulePtr<ISourceCodeAccessModule>("SourceCodeAccess");
117 Если (SourceCodeAccessModule != nullptr && SourceCodeAccessModule->GetAccessor().CanAccessSourceCode())
119   Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileDeveloper");
120   Записывает в Section.InsertPosition значение InsertPosition
121   Вызывает Section.AddSubMenu( "DeveloperMenu", LOCTEXT("DeveloperMenu", "Developer"), LOCTEXT("DeveloperMenu_ToolTip", "Open the developer menu"), FNewToolMenuDelegate::CreateStatic( &FKismet2Menu::FillDeveloperMenu ), false)
```

<a id="sym-1045006"></a>

## FKismet2Menu::FillDeveloperMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 131 · function

```
void FKismet2Menu::FillDeveloperMenu(UToolMenu * InMenu)
```

AST · строки 131–160

```
134 Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileDeveloperCompilerSettings", LOCTEXT("CompileOptionsHeading", "Compiler Settings"));
135 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().SaveIntermediateBuildProducts )
138 Если (FFindInBlueprintSearchManager::Get().ShouldEnableDeveloperMenuTools())
140   Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileDeveloperSearchTools", LOCTEXT("SearchToolsHeading", "Search Tools"));
141   Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().GenerateSearchIndex)
142   Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().DumpCachedIndexData)
145 Ветка препроцессора — #if 0
148   Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileDeveloperFindReferences");
149   Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().FindReferencesFromClass)
150   Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().FindReferencesFromBlueprint)
151   Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().FindReferencesFromBlueprint)
157 Объявляет — FToolMenuSection& Section = InMenu->AddSection("SchemaDeveloperSettings", LOCTEXT("SchemaDevUtilsHeading", "Schema Utilities"));
158 Вызывает Section.AddMenuEntry(FBlueprintEditorCommands::Get().ShowActionMenuItemSignatures)
```

<a id="sym-1045007"></a>

## FKismet2Menu::FillEditMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 162 · function

```
void FKismet2Menu::FillEditMenu(UToolMenu * InMenu)
```

AST · строки 162–171

```
165 Объявляет — FToolMenuSection& Section = InMenu->AddSection("EditSearch", LOCTEXT("EditMenu_SearchHeading", "Search"));
166 Записывает в Section.InsertPosition значение FToolMenuInsert("EditHistory", EToolMenuInsertType::After)
167 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().FindInBlueprint )
168 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().FindInBlueprints )
169 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().DeleteUnusedVariables )
```

<a id="sym-1045008"></a>

## FKismet2Menu::FillViewMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 173 · function

```
void FKismet2Menu::FillViewMenu(UToolMenu * InMenu)
```

AST · строки 173–187

```
176 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ViewPinVisibility", LOCTEXT("ViewMenu_PinVisibilityHeading", "Pin Visibility"));
177 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().ShowAllPins)
178 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().HideNoConnectionNoDefaultPins)
179 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().HideNoConnectionPins)
183 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ViewZoom", LOCTEXT("ViewMenu_ZoomHeading", "Zoom") );
184 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().ZoomToWindow )
185 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().ZoomToSelection )
```

<a id="sym-1045009"></a>

## FKismet2Menu::FillDebugMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 189 · function

```
void FKismet2Menu::FillDebugMenu(UToolMenu * InMenu)
```

AST · строки 189–212

```
192 Объявляет — FToolMenuSection& Section = InMenu->AddSection("BlueprintDebugger", LOCTEXT("BlueprintDebugger_Heading", "Blueprint Debugger"));
193 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().OpenBlueprintDebugger, /* InLabelOverride = */ LOCTEXT("BpDebuggerTitle", "Blueprint Debugger"), /* InTooltipOverride = */ LOCTEXT("BpDebuggerTooltip","Open the Blueprint Debugger."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDebugger.TabIcon") )
202 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DebugBreakpoints", LOCTEXT("DebugMenu_BreakpointHeading", "Breakpoints"));
203 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().DisableAllBreakpoints )
204 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().EnableAllBreakpoints )
205 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().ClearAllBreakpoints )
209 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DebugWatches", LOCTEXT("DebugMenu_WatchHeading", "Watches"));
210 Вызывает Section.AddMenuEntry( FBlueprintEditorCommands::Get().ClearAllWatches )
```

<a id="sym-1045010"></a>

## FKismet2Menu::SetupBlueprintEditorMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 214 · function

```
void FKismet2Menu::SetupBlueprintEditorMenu(const FName MainMenuName)
```

AST · строки 214–260

```
216 Объявляет — const FName ParentMenuName("MainFrame.MainMenu");
219 Объявляет — const FName FileMenuName = *(MainMenuName.ToString() + TEXT(".File"));
220 Если (!UToolMenus::Get()->IsMenuRegistered(FileMenuName))
222   Вызывает FKismet2Menu::FillFileMenuBlueprintSection(UToolMenus::Get()->RegisterMenu(FileMenuName, *(ParentMenuName.ToString() + TEXT(".File"))))
227 Объявляет — const FName EditMenuName = *(MainMenuName.ToString() + TEXT(".Edit"));
228 Если (!UToolMenus::Get()->IsMenuRegistered(EditMenuName))
230   Вызывает FKismet2Menu::FillEditMenu(UToolMenus::Get()->RegisterMenu(EditMenuName, *(ParentMenuName.ToString() + TEXT(".Edit"))))
236 Объявляет — FToolMenuSection& Section = UToolMenus::Get()->ExtendMenu(MainMenuName)->FindOrAddSection(NAME_None);
239 Если (!Section.FindEntry("View"))
241   Записывает в Section.AddSubMenu( "View", LOCTEXT("ViewMenu", "View"), LOCTEXT("ViewMenu_ToolTip", "Open the View menu"), FNewToolMenuDelegate::CreateStatic(&FKismet2Menu::FillViewMenu) ).InsertPosition значение FToolMenuInsert("Edit", EToolMenuInsertType::After)
250 Если (!Section.FindEntry("Debug"))
252   Записывает в Section.AddSubMenu( "Debug", LOCTEXT("DebugMenu", "Debug"), LOCTEXT("DebugMenu_ToolTip", "Open the debug menu"), FNewToolMenuDelegate::CreateStatic(&FKismet2Menu::FillDebugMenu) ).InsertPosition значение FToolMenuInsert("Edit", EToolMenuInsertType::After)
```

<a id="sym-1045011"></a>

## FFullBlueprintEditorCommands::RegisterCommands

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 266 · function

```
void FFullBlueprintEditorCommands::RegisterCommands()
```

AST · строки 266–282

```
268 Вызывает UI_COMMAND(Compile, "Compile", "Compile the blueprint", EUserInterfaceActionType::Button, FInputChord())
270 Вызывает UI_COMMAND(SaveOnCompile_Never, "Never", "Sets the save-on-compile option to 'Never', meaning that your Blueprints will not be saved when they are compiled", EUserInterfaceActionType::RadioButton, FInputChord())
271 Вызывает UI_COMMAND(SaveOnCompile_SuccessOnly, "On Success Only", "Sets the save-on-compile option to 'Success Only', meaning that your Blueprints will be saved whenever they are successfully compiled", EUserInterfaceActionType::RadioButton, FInputChord())
272 Вызывает UI_COMMAND(SaveOnCompile_Always, "Always", "Sets the save-on-compile option to 'Always', meaning that your Blueprints will be saved whenever they are compiled (even if there were errors)", EUserInterfaceActionType::RadioButton, FInputChord())
274 Вызывает UI_COMMAND(SwitchToScriptingMode, "Graph", "Switches to Graph Editing Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
275 Вызывает UI_COMMAND(SwitchToBlueprintDefaultsMode, "Defaults", "Switches to Class Defaults Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
276 Вызывает UI_COMMAND(SwitchToComponentsMode, "Components", "Switches to Components Mode", EUserInterfaceActionType::ToggleButton, FInputChord())
278 Вызывает UI_COMMAND(EditGlobalOptions, "Class Settings", "Edit Class Settings", EUserInterfaceActionType::ToggleButton, FInputChord())
279 Вызывает UI_COMMAND(EditClassDefaults, "Class Defaults", "Edit the initial values of your class.", EUserInterfaceActionType::ToggleButton, FInputChord())
281 Вызывает UI_COMMAND(JumpToErrorNode, "Jump to Error Node", "When enabled, then the Blueprint will snap focus to nodes producing an error during compilation", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1045012"></a>

## BlueprintEditorToolbarImpl::GenerateCompileOptionsMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 289 · prototype

```
void BlueprintEditorToolbarImpl::GenerateCompileOptionsMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045015)

<a id="sym-1045013"></a>

## BlueprintEditorToolbarImpl::MakeSaveOnCompileSubMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 290 · prototype

```
void BlueprintEditorToolbarImpl::MakeSaveOnCompileSubMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045016)

<a id="sym-1045014"></a>

## BlueprintEditorToolbarImpl::MakeCompileDeveloperSubMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 291 · prototype

```
void BlueprintEditorToolbarImpl::MakeCompileDeveloperSubMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045017)

<a id="sym-1045015"></a>

## BlueprintEditorToolbarImpl::GenerateCompileOptionsMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 294 · function

```
void BlueprintEditorToolbarImpl::GenerateCompileOptionsMenu(UToolMenu * InMenu)
```

AST · строки 294–314

```
296 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
297 Объявляет — const FFullBlueprintEditorCommands& Commands = FFullBlueprintEditorCommands::Get();
300 Вызывает Section.AddSubMenu( "SaveOnCompile", LOCTEXT("SaveOnCompileSubMenu", "Save on Compile"), LOCTEXT("SaveOnCompileSubMenu_ToolTip", "Determines how the Blueprint is saved whenever you compile it."), FNewToolMenuDelegate::CreateStatic(&BlueprintEditorToolbarImpl::MakeSaveOnCompileSubMenu))
306 Вызывает Section.AddMenuEntry(Commands.JumpToErrorNode)
```

<a id="sym-1045016"></a>

## BlueprintEditorToolbarImpl::MakeSaveOnCompileSubMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 316 · function

```
void BlueprintEditorToolbarImpl::MakeSaveOnCompileSubMenu(UToolMenu * InMenu)
```

AST · строки 316–323

```
318 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
319 Объявляет — const FFullBlueprintEditorCommands& Commands = FFullBlueprintEditorCommands::Get();
320 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_Never)
321 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_SuccessOnly)
322 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_Always)
```

<a id="sym-1045017"></a>

## BlueprintEditorToolbarImpl::MakeCompileDeveloperSubMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 325 · function

```
void BlueprintEditorToolbarImpl::MakeCompileDeveloperSubMenu(UToolMenu * InMenu)
```

AST · строки 325–331

```
327 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
328 Объявляет — const FBlueprintEditorCommands& EditorCommands = FBlueprintEditorCommands::Get();
329 Вызывает Section.AddMenuEntry(EditorCommands.SaveIntermediateBuildProducts)
330 Вызывает Section.AddMenuEntry(EditorCommands.ShowActionMenuItemSignatures)
```

<a id="sym-1045018"></a>

## FBlueprintEditorToolbar::AddBlueprintGlobalOptionsToolbar

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 337 · function

```
void FBlueprintEditorToolbar::AddBlueprintGlobalOptionsToolbar(UToolMenu * InMenu,bool bRegisterViewport)
```

AST · строки 337–357

```
339 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Settings");
340 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
342 Вызывает Section.AddDynamicEntry("BlueprintGlobalOptions", FNewToolMenuSectionDelegate::CreateLambda([bRegisterViewport](FToolMenuSection& InSection) { const UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context && Context->GetBlueprintObj()) { const FFullBlueprintEditorCommands& Commands = FFullBlueprintEditorCommands::Get(); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.EditGlobalOptions)); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.EditClassDefaults)); if (bRegisterViewport) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FBlueprintEditorCommands::Get().EnableSimulation)); } } }))
```

<a id="sym-1045019"></a>

## FBlueprintEditorToolbar::AddBlueprintGlobalOptionsToolbar::__anon4e9609f40202

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 343 · function

```
FBlueprintEditorToolbar::AddBlueprintGlobalOptionsToolbar::__anon4e9609f40202(FToolMenuSection& InSection)
```

Лямбда AST · строки 343–356

```
342 Захват лямбды — [bRegisterViewport]
344 Объявляет — const UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
345 Если (Context && Context->GetBlueprintObj())
347   Объявляет — const FFullBlueprintEditorCommands& Commands = FFullBlueprintEditorCommands::Get();
348   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.EditGlobalOptions))
349   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.EditClassDefaults))
351   Если (bRegisterViewport)
353     Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FBlueprintEditorCommands::Get().EnableSimulation))
```

<a id="sym-1045020"></a>

## FBlueprintEditorToolbar::AddCompileToolbar

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 359 · function

```
void FBlueprintEditorToolbar::AddCompileToolbar(UToolMenu * InMenu)
```

AST · строки 359–418

```
361 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Compile");
362 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::Before)
364 Вызывает Section.AddDynamicEntry("CompileCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj()) { TSharedPtr<class FBlueprintEditorToolbar> BlueprintEditorToolbar = Context->BlueprintEditor.Pin()->GetToolbarBuilder(); if (BlueprintEditorToolbar.IsValid()) { const FFullBlueprintEditorCommands& Commands = FFullBlueprintEditorCommands::Get(); FToolMenuEntry& CompileButton = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Compile, TAttribute<FText>(), TAttribute<FText>(BlueprintEditorToolbar.ToSharedRef(), &FBlueprintEditorToolbar::GetStatusTooltip), TAttribute<FSlateIcon>(BlueprintEditorToolbar.ToSharedRef(), &FBlueprintEditorToolbar::GetStatusImage), "CompileBlueprint")); CompileButton.StyleNameOverride = "CalloutToolbar"; FToolMenuEntry& CompileOptions = InSection.AddEntry(FToolMenuEntry::InitComboButton( "CompileComboButton", FUIAction(), FNewToolMenuDelegate::CreateStatic(&BlueprintEditorToolbarImpl::GenerateCompileOptionsMenu), LOCTEXT("BlupeintCompileOptions_ToolbarTooltip", "Options to customize how Blueprints compile") )); CompileOptions.StyleNameOverride = "CalloutToolbar"; CompileOptions.ToolBarData.bSimpleComboBox = true; } } }))
395 Объявляет — FToolMenuSection& DiffSection = InMenu->AddSection("SourceControl");
396 Записывает в DiffSection.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
398 Вызывает DiffSection.AddDynamicEntry("SourceControlCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj()) { TSharedPtr<class FBlueprintEditorToolbar> BlueprintEditorToolbar = Context->BlueprintEditor.Pin()->GetToolbarBuilder(); if (BlueprintEditorToolbar.IsValid()) { FToolMenuEntry& DiffEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "Diff", FUIAction(), FOnGetContent::CreateStatic(&FBlueprintEditorToolbar::MakeDiffMenu, Context), LOCTEXT("Diff", "Diff"), LOCTEXT("BlueprintEditorDiffToolTip", "Diff against previous revisions"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "BlueprintDiff.ToolbarIcon") )); DiffEntry.StyleNameOverride = "CalloutToolbar"; } } }))
```

<a id="sym-1045021"></a>

## FBlueprintEditorToolbar::AddCompileToolbar::__anon4e9609f40302

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 365 · function

```
FBlueprintEditorToolbar::AddCompileToolbar::__anon4e9609f40302(FToolMenuSection& InSection)
```

Лямбда AST · строки 365–392

```
364 Захват лямбды — []
366 Объявляет — const UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
367 Если (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj())
369   Объявляет — TSharedPtr<class FBlueprintEditorToolbar> BlueprintEditorToolbar = Context->BlueprintEditor.Pin()->GetToolbarBuilder();
370   Если (BlueprintEditorToolbar.IsValid())
372     Объявляет — const FFullBlueprintEditorCommands& Commands = FFullBlueprintEditorCommands::Get();
374     Объявляет — FToolMenuEntry& CompileButton = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Compile, TAttribute<FText>(), TAttribute<FText>(BlueprintEditorToolbar.ToSharedRef(), &FBlueprintEditorToolbar::GetStatusTooltip), TAttribute<FSlateIcon>(BlueprintEditorToolbar.ToSharedRef(), &FBlueprintEditorToolbar::GetStatusImage), "CompileBlueprint"));
380     Записывает в CompileButton.StyleNameOverride значение "CalloutToolbar"
382     Объявляет — FToolMenuEntry& CompileOptions = InSection.AddEntry(FToolMenuEntry::InitComboButton( "CompileComboButton", FUIAction(), FNewToolMenuDelegate::CreateStatic(&BlueprintEditorToolbarImpl::GenerateCompileOptionsMenu), LOCTEXT("BlupeintCompileOptions_ToolbarTooltip", "Options to customize how Blueprints compile") ));
388     Записывает в CompileOptions.StyleNameOverride значение "CalloutToolbar"
389     Записывает в CompileOptions.ToolBarData.bSimpleComboBox значение true
```

<a id="sym-1045022"></a>

## FBlueprintEditorToolbar::AddCompileToolbar::__anon4e9609f40402

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 399 · function

```
FBlueprintEditorToolbar::AddCompileToolbar::__anon4e9609f40402(FToolMenuSection& InSection)
```

Лямбда AST · строки 399–417

```
398 Захват лямбды — []
400 Объявляет — const UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
401 Если (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj())
403   Объявляет — TSharedPtr<class FBlueprintEditorToolbar> BlueprintEditorToolbar = Context->BlueprintEditor.Pin()->GetToolbarBuilder();
404   Если (BlueprintEditorToolbar.IsValid())
406     Объявляет — FToolMenuEntry& DiffEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "Diff", FUIAction(), FOnGetContent::CreateStatic(&FBlueprintEditorToolbar::MakeDiffMenu, Context), LOCTEXT("Diff", "Diff"), LOCTEXT("BlueprintEditorDiffToolTip", "Diff against previous revisions"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "BlueprintDiff.ToolbarIcon") ));
414     Записывает в DiffEntry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-1045023"></a>

## FBlueprintEditorToolbar::AddNewToolbar

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 420 · function

```
void FBlueprintEditorToolbar::AddNewToolbar(UToolMenu * InMenu)
```

AST · строки 420–439

```
422 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Add");
423 Записывает в Section.InsertPosition значение FToolMenuInsert("MyBlueprint", EToolMenuInsertType::After)
425 Вызывает Section.AddDynamicEntry("AddCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj()) { const FBlueprintEditorCommands& Commands = FBlueprintEditorCommands::Get(); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewVariable, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewVariable")))); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewFunction, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewFunction")))); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewMacroDeclaration, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewMacro")))); // Add New Animation Graph isn't supported right now. InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewEventGraph, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewEventGraph")))); InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewDelegate, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewDelegate")))); } }))
```

<a id="sym-1045024"></a>

## FBlueprintEditorToolbar::AddNewToolbar::__anon4e9609f40502

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 426 · function

```
FBlueprintEditorToolbar::AddNewToolbar::__anon4e9609f40502(FToolMenuSection& InSection)
```

Лямбда AST · строки 426–438

```
425 Захват лямбды — []
427 Объявляет — UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
428 Если (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj())
430   Объявляет — const FBlueprintEditorCommands& Commands = FBlueprintEditorCommands::Get();
431   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewVariable, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewVariable"))))
432   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewFunction, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewFunction"))))
433   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewMacroDeclaration, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewMacro"))))
435   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewEventGraph, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewEventGraph"))))
436   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AddNewDelegate, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), FName(TEXT("BPEAddNewDelegate"))))
```

<a id="sym-1045025"></a>

## FBlueprintEditorToolbar::AddScriptingToolbar

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 441 · function

```
void FBlueprintEditorToolbar::AddScriptingToolbar(UToolMenu * InMenu)
```

AST · строки 441–471

```
443 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Script");
444 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
446 Вызывает Section.AddDynamicEntry("ScriptCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj()) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FBlueprintEditorCommands::Get().FindInBlueprint)); InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FBlueprintEditorCommands::Get().ToggleHideUnrelatedNodes, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.ToggleHideUnrelatedNodes") )); InSection.AddEntry(FToolMenuEntry::InitComboButton( "HideUnrelatedNodesOptions", FUIAction(), FOnGetContent::CreateSP(Context->BlueprintEditor.Pin().Get(), &FBlueprintEditor::MakeHideUnrelatedNodesOptionsMenu), LOCTEXT("HideUnrelatedNodesOptions", "Hide Unrelated Nodes Options"), LOCTEXT("HideUnrelatedNodesOptionsMenu", "Hide Unrelated Nodes options menu"), TAttribute<FSlateIcon>(), true )); } }))
```

<a id="sym-1045026"></a>

## FBlueprintEditorToolbar::AddScriptingToolbar::__anon4e9609f40602

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 447 · function

```
FBlueprintEditorToolbar::AddScriptingToolbar::__anon4e9609f40602(FToolMenuSection& InSection)
```

Лямбда AST · строки 447–470

```
446 Захват лямбды — []
448 Объявляет — UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
449 Если (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj())
451   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FBlueprintEditorCommands::Get().FindInBlueprint))
453   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FBlueprintEditorCommands::Get().ToggleHideUnrelatedNodes, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.ToggleHideUnrelatedNodes") ))
460   Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton( "HideUnrelatedNodesOptions", FUIAction(), FOnGetContent::CreateSP(Context->BlueprintEditor.Pin().Get(), &FBlueprintEditor::MakeHideUnrelatedNodesOptionsMenu), LOCTEXT("HideUnrelatedNodesOptions", "Hide Unrelated Nodes Options"), LOCTEXT("HideUnrelatedNodesOptionsMenu", "Hide Unrelated Nodes options menu"), TAttribute<FSlateIcon>(), true ))
```

<a id="sym-1045027"></a>

## FBlueprintEditorToolbar::AddDebuggingToolbar

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 473 · function

```
void FBlueprintEditorToolbar::AddDebuggingToolbar(UToolMenu * InMenu)
```

AST · строки 473–492

```
475 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Debugging");
476 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
478 Вызывает Section.AddDynamicEntry("DebuggingCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>(); if (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj()) { FPlayWorldCommands::BuildToolbar(InSection); if (Context->GetBlueprintObj()->BlueprintType != BPTYPE_MacroLibrary) { // Selected debug actor button InSection.AddEntry(FToolMenuEntry::InitWidget("SelectedDebugObjectWidget", SNew(SBlueprintEditorSelectedDebugObjectWidget, Context->BlueprintEditor.Pin()), FText::GetEmpty())); } } }))
```

<a id="sym-1045028"></a>

## FBlueprintEditorToolbar::AddDebuggingToolbar::__anon4e9609f40702

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 479 · function

```
FBlueprintEditorToolbar::AddDebuggingToolbar::__anon4e9609f40702(FToolMenuSection& InSection)
```

Лямбда AST · строки 479–491

```
478 Захват лямбды — []
480 Объявляет — UBlueprintEditorToolMenuContext* Context = InSection.FindContext<UBlueprintEditorToolMenuContext>();
481 Если (Context && Context->BlueprintEditor.IsValid() && Context->GetBlueprintObj())
483   Вызывает FPlayWorldCommands::BuildToolbar(InSection)
485   Если (Context->GetBlueprintObj()->BlueprintType != BPTYPE_MacroLibrary)
488     Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget("SelectedDebugObjectWidget", SNew(SBlueprintEditorSelectedDebugObjectWidget, Context->BlueprintEditor.Pin()), FText::GetEmpty()))
```

<a id="sym-1045029"></a>

## FBlueprintEditorToolbar::GetStatusImage

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 494 · function

```
FSlateIcon FBlueprintEditorToolbar::GetStatusImage() const
```

AST · строки 494–525

```
496 Объявляет — UBlueprint* BlueprintObj = BlueprintEditor.Pin()->GetBlueprintObj();
497 Объявляет — EBlueprintStatus Status = BlueprintObj->Status;
500 Если (BlueprintObj->BlueprintType == BPTYPE_MacroLibrary)
502   Записывает в Status значение BS_UpToDate
506 Объявляет — static const FName CompileStatusBackground("Blueprint.CompileStatus.Background");
507 Объявляет — static const FName CompileStatusUnknown("Blueprint.CompileStatus.Overlay.Unknown");
508 Объявляет — static const FName CompileStatusError("Blueprint.CompileStatus.Overlay.Error");
509 Объявляет — static const FName CompileStatusGood("Blueprint.CompileStatus.Overlay.Good");
510 Объявляет — static const FName CompileStatusWarning("Blueprint.CompileStatus.Overlay.Warning");
512 Выбор ветви — switch (Status)
514   Ветка default
515   Ветка BS_Unknown
516   Ветка BS_Dirty
517     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
518   Ветка BS_Error
519     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError)
520   Ветка BS_UpToDate
521     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood)
522   Ветка BS_UpToDateWithWarnings
523     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning)
```

<a id="sym-1045030"></a>

## FBlueprintEditorToolbar::GetStatusTooltip

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 527 · function

```
FText FBlueprintEditorToolbar::GetStatusTooltip() const
```

AST · строки 527–552

```
529 Объявляет — UBlueprint* BlueprintObj = BlueprintEditor.Pin()->GetBlueprintObj();
530 Объявляет — EBlueprintStatus Status = BlueprintObj->Status;
533 Если (BlueprintObj->BlueprintType == BPTYPE_MacroLibrary)
535   Записывает в Status значение BS_UpToDate
538 Выбор ветви — switch (Status)
540   Ветка default
541   Ветка BS_Unknown
542     Возвращает LOCTEXT("Recompile_Status", "Unknown status; should recompile")
543   Ветка BS_Dirty
544     Возвращает LOCTEXT("Dirty_Status", "Dirty; needs to be recompiled")
545   Ветка BS_Error
546     Возвращает LOCTEXT("CompileError_Status", "There was an error during compilation, see the log for details")
547   Ветка BS_UpToDate
548     Возвращает LOCTEXT("GoodToGo_Status", "Good to go")
549   Ветка BS_UpToDateWithWarnings
550     Возвращает LOCTEXT("GoodToGoWarning_Status", "There was a warning during compilation, see the log for details")
```

<a id="sym-1045031"></a>

## OnDiffRevisionPicked

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 556 · function

```
void OnDiffRevisionPicked(FRevisionInfo const & RevisionInfo,TWeakObjectPtr<UBlueprint> BlueprintObj)
```

AST · строки 556–625

```
558 Если (BlueprintObj.IsValid())
560   Объявляет — bool const bIsLevelScriptBlueprint = FBlueprintEditorUtils::IsLevelScriptBlueprint(BlueprintObj.Get());
561   Объявляет — FString const Filename = SourceControlHelpers::PackageFilename(bIsLevelScriptBlueprint ? BlueprintObj.Get()->GetOuter()->GetPathName() : BlueprintObj.Get()->GetPathName());
563   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
566   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Filename, EStateCacheUsage::Use);
567   Если (SourceControlState.IsValid())
569     Цикл — for (int32 HistoryIndex = 0; HistoryIndex < SourceControlState->GetHistorySize(); HistoryIndex++)
571       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
572       Вызывает check(Revision.IsValid())
573       Если (Revision->GetRevision() == RevisionInfo.Revision)
576         Если (UPackage* PreviousTempPkg = DiffUtils::LoadPackageForDiff(Revision))
578           Объявляет — UObject* PreviousAsset = nullptr;
581           Если (bIsLevelScriptBlueprint)
583             Объявляет — TArray<UObject*> ObjectsInOuter;
584             Вызывает GetObjectsWithOuter(PreviousTempPkg, ObjectsInOuter)
587             Цикл — for (int32 Index = 0; Index < ObjectsInOuter.Num(); Index++)
589               Объявляет — UObject* Obj = ObjectsInOuter[Index];
590               Если (ULevelScriptBlueprint* ObjAsBlueprint = Cast<ULevelScriptBlueprint>(Obj))
592                 Записывает в PreviousAsset значение ObjAsBlueprint
593                 Выходит из ближайшего цикла или switch — break;
596             Если (!PreviousAsset)
598               Вызывает UE_LOGF(LogSourceControl, Warning, "Revision %ls of %ls doesn't have a LevelScriptBlueprint", *Revision->GetRevision(), *Revision->GetFilename())
602           Иначе
604             Объявляет — FString PreviousAssetName = FPaths::GetBaseFilename(Filename, true);
605             Записывает в PreviousAsset значение FindObject<UObject>(PreviousTempPkg, *PreviousAssetName)
608           Если (PreviousAsset != nullptr)
610             Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
611             Объявляет — FRevisionInfo OldRevision = { Revision->GetRevision(), Revision->GetCheckInIdentifier(), Revision->GetDate() };
612             Объявляет — FRevisionInfo CurrentRevision = { TEXT(""), Revision->GetCheckInIdentifier(), Revision->GetDate() };
613             Вызывает AssetToolsModule.Get().DiffAssets(PreviousAsset, BlueprintObj.Get(), OldRevision, CurrentRevision)
616         Иначе
618           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("SourceControl.HistoryWindow", "UnableToLoadAssets", "Unable to load assets to diff. Content may no longer be supported?"))
620         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1045032"></a>

## FBlueprintEditorToolbar::MakeDiffMenu

Source/Editor/Kismet/Private/SBlueprintEditorToolbar.cpp, строка 627 · function

```
TSharedRef<SWidget> FBlueprintEditorToolbar::MakeDiffMenu(const UBlueprintEditorToolMenuContext * InContext)
```

AST · строки 627–653

```
629 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
631   Объявляет — UBlueprint* BlueprintObj = InContext ? InContext->GetBlueprintObj() : nullptr;
632   Если (BlueprintObj)
634     Объявляет — TWeakObjectPtr<UBlueprint> BlueprintPtr = BlueprintObj;
636     Возвращает SNew(SBlueprintRevisionMenu, BlueprintObj) .OnRevisionSelected_Static(&OnDiffRevisionPicked, BlueprintPtr)
639   Иначе
642     Объявляет — FMenuBuilder MenuBuilder(true, NULL);
643     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NoRevisionsForMultipleBlueprints", "Multiple blueprints selected"), FText(), FSlateIcon(), FUIAction())
645     Возвращает MenuBuilder.MakeWidget()
649 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
650 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SourceControlDisabled", "Revision control is disabled"), FText(), FSlateIcon(), FUIAction())
652 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1045033"></a>

## SBlueprintFavoritesPaletteUtils::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 63 · prototype

```
SBlueprintFavoritesPaletteUtils::DECLARE_DELEGATE_OneParam(FPaletteActionGetter,TArray<TSharedPtr<FEdGraphSchemaAction>> &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FPaletteActionGetter,TArray<TSharedPtr<FEdGraphSchemaAction>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1045034"></a>

## SBlueprintFavoritesPaletteUtils::RemoveSelectedFavorites

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 71 · function

```
void SBlueprintFavoritesPaletteUtils::RemoveSelectedFavorites(FPaletteActionGetter ActionGetter)
```

AST · строки 71–81

```
73 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
74 Если (ActionGetter.IsBound() && (EditorPerProjectUserSettings->BlueprintFavorites != NULL))
76   Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
77   Вызывает ActionGetter.Execute(SelectedActions)
79   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->RemoveFavorites(SelectedActions)
```

<a id="sym-1045035"></a>

## SBlueprintFavoritesPaletteUtils::ClearPaletteFavorites

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 87 · function

```
void SBlueprintFavoritesPaletteUtils::ClearPaletteFavorites()
```

AST · строки 87–94

```
89 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
90 Если (EditorPerProjectUserSettings->BlueprintFavorites != NULL)
92   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->ClearAllFavorites()
```

<a id="sym-1045036"></a>

## SBlueprintFavoritesPaletteUtils::CanLoadFavoritesProfile

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 103 · function

```
bool SBlueprintFavoritesPaletteUtils::CanLoadFavoritesProfile(FString const & ProfileName)
```

AST · строки 103–114

```
105 Объявляет — bool bIsLoaded = false;
107 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
108 Если (EditorPerProjectUserSettings->BlueprintFavorites != NULL)
110   Записывает в bIsLoaded значение (EditorPerProjectUserSettings->BlueprintFavorites->GetCurrentProfile() == ProfileName)
113 Возвращает !bIsLoaded
```

<a id="sym-1045037"></a>

## SBlueprintFavoritesPaletteUtils::LoadFavoritesProfile

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 122 · function

```
void SBlueprintFavoritesPaletteUtils::LoadFavoritesProfile(FString ProfileName)
```

AST · строки 122–129

```
124 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
125 Если (EditorPerProjectUserSettings->BlueprintFavorites != NULL)
127   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->LoadProfile(ProfileName)
```

<a id="sym-1045038"></a>

## SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 137 · function

```
void SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 137–264

```
139 Объявляет — TArray<FString> AvailableProfiles;
141 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
142 Если (EditorPerProjectUserSettings->BlueprintFavorites != NULL)
144   Объявляет — static FString const ProfilesConfigKey("Profiles");
145   Вызывает GConfig->GetArray(*SBlueprintFavoritesPaletteUtils::ConfigSection, *ProfilesConfigKey, AvailableProfiles, GEditorIni)
148 Операция — struct LocalUtils { static bool CanExecute() { return true; } static bool CannotExecute() { return false; } static void NavigateToURL(FString URL) { FPlatformProcess::LaunchURL(*URL, NULL, NULL); } }
155 Если (AvailableProfiles.Num() > 0)
157   Перебор — for (FString const& Profile : AvailableProfiles)
159     Объявляет — FString ProfileName;
160     Вызывает FParse::Value(*Profile, TEXT("Name="), ProfileName)
161     Объявляет — FString FriendlyProfileName;
162     Вызывает FParse::Value(*Profile, TEXT("FriendlyName="), FriendlyProfileName)
163     Объявляет — FString ProfileToolTip;
164     Вызывает FParse::Value(*Profile, TEXT("ToolTip="), ProfileToolTip)
165     Объявляет — FString ProfileURL;
166     Вызывает FParse::Value(*Profile, TEXT("URL="), ProfileURL)
167     Объявляет — FString ProfileURLName;
168     Вызывает FParse::Value(*Profile, TEXT("URLText="), ProfileURLName)
171     Объявляет — FText ToolTipText = FText::FromString(ProfileToolTip);
172     Если (ProfileURLName.IsEmpty())
174       Записывает в ProfileURLName значение ProfileURL
176     Если (FriendlyProfileName.IsEmpty())
178       Записывает в FriendlyProfileName значение ProfileName
181     Объявляет — FUIAction ProfileAction;
182     Если (SBlueprintFavoritesPaletteUtils::CanLoadFavoritesProfile(ProfileName))
184       Если (ToolTipText.IsEmpty())
186         Записывает в ToolTipText значение FText::Format(LOCTEXT("ProfileAvailableFmt", "Loads {0} node favorites"), FText::FromString(FriendlyProfileName))
189       Записывает в ProfileAction значение FUIAction( FExecuteAction::CreateStatic(&SBlueprintFavoritesPaletteUtils::LoadFavoritesProfile, ProfileName), FCanExecuteAction::CreateStatic(&LocalUtils::CanExecute) )
194     Иначе
196       Если (ToolTipText.IsEmpty())
198         Записывает в ToolTipText значение LOCTEXT("ProfileLoaded", "Current profile")
201       Записывает в ProfileAction значение FUIAction( FExecuteAction(), FCanExecuteAction::CreateStatic(&LocalUtils::CannotExecute) )
208     Объявляет — TSharedRef<STextBlock> MenuTextEntry = SNew(STextBlock) .TextStyle(MenuBuilder.GetStyleSet(), FAppStyle::Join("Menu", ".Label")) // @TODO how do we best localize this .Text(FText::FromString(FriendlyProfileName));
213     Объявляет — FSlateFontInfo ToolTipFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
215     Объявляет — TSharedPtr<SVerticalBox> ToolTipBox;
217     Объявляет — TSharedRef<SToolTip> ToolTipWidget = SNew(SToolTip) [ SAssignNew(ToolTipBox, SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .WrapTextAt(400) .Font(ToolTipFont) .Text(ToolTipText) ] ];
230     Если (!ProfileURL.IsEmpty())
232       Операция — ToolTipBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHyperlink) // @TODO how to best localize this? .Text(FText::FromString(ProfileURLName)) .OnNavigate_Static(&LocalUtils::NavigateToURL, ProfileURL) ]
244     Объявляет — TSharedRef<SWidget> MenuEntryWidget = SNew(SHorizontalBox) .ToolTip(ToolTipWidget) // so the tool tip shows up for the whole entry: .Visibility(EVisibility::Visible) +SHorizontalBox::Slot() // match the padding with normal sub-menu entries .Padding(FMargin(18.f, 0.f, 6.f, 0.f)) .FillWidth(1.0f) [ MenuTextEntry ];
256     Вызывает MenuBuilder.AddMenuEntry(ProfileAction, MenuEntryWidget)
259 Иначе
261   Объявляет — FUIAction NullProfileAction(FExecuteAction(), FCanExecuteAction::CreateStatic(&LocalUtils::CannotExecute));
262   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NoProfiles", "No profiles available"), FText::GetEmpty(), FSlateIcon(), NullProfileAction)
```

<a id="sym-1045039"></a>

## SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu::LocalUtils::CanExecute

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 150 · function

```
bool SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu::LocalUtils::CanExecute()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-1045040"></a>

## SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu::LocalUtils::CannotExecute

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 151 · function

```
bool SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu::LocalUtils::CannotExecute()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1045041"></a>

## SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu::LocalUtils::NavigateToURL

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 152 · function

```
void SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu::LocalUtils::NavigateToURL(FString URL)
```

Передаёт управление FPlatformProcess::LaunchURL с аргументами *URL, NULL, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает FPlatformProcess::LaunchURL(*URL, NULL, NULL)
```

<a id="sym-1045042"></a>

## FBlueprintFavoritesPaletteCommands::FBlueprintFavoritesPaletteCommands

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 281 · function

```
FBlueprintFavoritesPaletteCommands::FBlueprintFavoritesPaletteCommands()
```

AST · строки 281–287

```
281 Инициализирует — : TCommands<FBlueprintFavoritesPaletteCommands> ( "BlueprintFavoritesPalette" , LOCTEXT("FavoritesPaletteContext", "Favorites Palette") , NAME_None , FAppStyle::GetAppStyleSetName() )
286 Пустое тело функции.
```

<a id="sym-1045043"></a>

## FBlueprintFavoritesPaletteCommands::RegisterCommands

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 294 · function

```
void FBlueprintFavoritesPaletteCommands::RegisterCommands()
```

AST · строки 294–299

```
296 Вызывает UI_COMMAND(RemoveSingleFavorite, "Remove from Favorites", "Removes this item from your favorites list.", EUserInterfaceActionType::Button, FInputChord())
297 Вызывает UI_COMMAND(RemoveSubFavorites, "Remove Category from Favorites", "Removes all the nodes in this category from your favorites.", EUserInterfaceActionType::Button, FInputChord())
298 Вызывает UI_COMMAND(ClearFavorites, "Clear All Favorites", "Clears out all of your favorited nodes.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1045044"></a>

## SBlueprintFavoritesPalette::~SBlueprintFavoritesPalette

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 307 · function

```
SBlueprintFavoritesPalette::~SBlueprintFavoritesPalette()
```

AST · строки 307–314

```
309 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
310 Если (EditorPerProjectUserSettings->BlueprintFavorites != NULL)
312   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->OnFavoritesUpdated.RemoveAll(this)
```

<a id="sym-1045045"></a>

## SBlueprintFavoritesPalette::Construct

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 317 · function

```
void SBlueprintFavoritesPalette::Construct(FArguments const & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 317–336

```
319 Объявляет — SBlueprintSubPalette::FArguments SuperArgs;
320 Записывает в SuperArgs._Title значение LOCTEXT("PaletteTitle", "Favorites")
321 Записывает в SuperArgs._Icon значение FAppStyle::GetBrush("Icons.Star")
322 Записывает в SuperArgs._ToolTipText значение LOCTEXT("PaletteToolTip", "A listing of your favorite and most used nodes.")
324 Объявляет — static FString const ShowFreqUsedConfigKey("bShowFrequentlyUsed");
326 Записывает в bShowFrequentlyUsed значение false
327 Вызывает GConfig->GetBool(*SBlueprintFavoritesPaletteUtils::ConfigSection, *ShowFreqUsedConfigKey, bShowFrequentlyUsed, GEditorIni)
329 Вызывает SBlueprintSubPalette::Construct(SuperArgs, InBlueprintEditor)
331 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
332 Если (EditorPerProjectUserSettings->BlueprintFavorites != NULL)
334   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->OnFavoritesUpdated.AddSP(this, &SBlueprintFavoritesPalette::RefreshActionsList, true)
```

<a id="sym-1045046"></a>

## SBlueprintFavoritesPalette::CollectAllActions

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 343 · function

```
void SBlueprintFavoritesPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 343–353

```
345 Объявляет — FBlueprintActionContext FilterContext;
346 Вызывает FilterContext.Blueprints.Add(GetBlueprint())
347 Записывает в FilterContext.EditorPtr значение BlueprintEditorPtr
349 Объявляет — FBlueprintActionMenuBuilder FavoritesBuilder;
350 Вызывает FBlueprintActionMenuUtils::MakeFavoritesMenu(FilterContext, FavoritesBuilder)
352 Вызывает OutAllActions.Append(FavoritesBuilder)
```

<a id="sym-1045047"></a>

## SBlueprintFavoritesPalette::BindCommands

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 356 · function

```
void SBlueprintFavoritesPalette::BindCommands(TSharedPtr<FUICommandList> CommandListIn) const
```

AST · строки 356–379

```
358 Вызывает SBlueprintSubPalette::BindCommands(CommandListIn)
360 Вызывает FBlueprintFavoritesPaletteCommands::Register()
361 Объявляет — FBlueprintFavoritesPaletteCommands const& PaletteCommands = FBlueprintFavoritesPaletteCommands::Get();
363 Объявляет — SBlueprintFavoritesPaletteUtils::FPaletteActionGetter ActionGetter = SBlueprintFavoritesPaletteUtils::FPaletteActionGetter::CreateRaw(GraphActionMenu.Get(), &SGraphActionMenu::GetSelectedActions);
364 Вызывает CommandListIn->MapAction( PaletteCommands.RemoveSingleFavorite, FExecuteAction::CreateStatic(&SBlueprintFavoritesPaletteUtils::RemoveSelectedFavorites, ActionGetter) )
369 Объявляет — SBlueprintFavoritesPaletteUtils::FPaletteActionGetter CategoryGetter = SBlueprintFavoritesPaletteUtils::FPaletteActionGetter::CreateRaw(GraphActionMenu.Get(), &SGraphActionMenu::GetSelectedCategorySubActions);
370 Вызывает CommandListIn->MapAction( PaletteCommands.RemoveSubFavorites, FExecuteAction::CreateStatic(&SBlueprintFavoritesPaletteUtils::RemoveSelectedFavorites, CategoryGetter) )
375 Вызывает CommandListIn->MapAction( PaletteCommands.ClearFavorites, FExecuteAction::CreateStatic(&SBlueprintFavoritesPaletteUtils::ClearPaletteFavorites) )
```

<a id="sym-1045048"></a>

## SBlueprintFavoritesPalette::GenerateContextMenuEntries

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.cpp, строка 382 · function

```
void SBlueprintFavoritesPalette::GenerateContextMenuEntries(FMenuBuilder & MenuBuilder) const
```

AST · строки 382–418

```
384 Объявляет — FBlueprintFavoritesPaletteCommands const& PaletteCommands = FBlueprintFavoritesPaletteCommands::Get();
386 Вызывает MenuBuilder.BeginSection("FavoritedItem")
388 Объявляет — TSharedPtr<FEdGraphSchemaAction> SelectedAction = GetSelectedAction();
390 Если (SelectedAction.IsValid())
392   Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.RemoveSingleFavorite)
396 Объявляет — FString CategoryName = GraphActionMenu->GetSelectedCategoryName();
398 Если (!CategoryName.IsEmpty() && (CategoryName != SBlueprintFavoritesPaletteUtils::FavoritesCategoryName))
400   Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.RemoveSubFavorites)
404 Вызывает MenuBuilder.EndSection()
405 Вызывает MenuBuilder.BeginSection("FavoritesList")
407 Вызывает SBlueprintSubPalette::GenerateContextMenuEntries(MenuBuilder)
409 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("LoadProfile", "Load Profile"), LOCTEXT("LoadProfileTooltip", "Replace your current favorites with ones from a pre-defined profile."), FNewMenuDelegate::CreateStatic(&SBlueprintFavoritesPaletteUtils::BuildProfilesSubMenu) )
415 Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.ClearFavorites)
417 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1045049"></a>

## SBlueprintFavoritesPalette::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.h, строка 21 · function

```
SBlueprintFavoritesPalette::SLATE_BEGIN_ARGS(SBlueprintFavoritesPalette)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1045050"></a>

## SBlueprintFavoritesPalette::~SBlueprintFavoritesPalette

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.h, строка 25 · prototype

```
SLATE_END_ARGS () SBlueprintFavoritesPalette::~SBlueprintFavoritesPalette()
```

Комментарий исходника

```
Unsubscribes this from events before it is destroyed
```

<a id="sym-1045051"></a>

## SBlueprintFavoritesPalette::Construct

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.h, строка 35 · prototype

```
void SBlueprintFavoritesPalette::Construct(const FArguments & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

Комментарий исходника

```
Creates a sub-palette widget for the blueprint palette UI (this 
contains a subset of the library palette, specifically the user's 
favorites and most used nodes)

@param  InArgs				A set of slate arguments, defined above.
@param  InBlueprintEditor	A pointer to the blueprint editor that this palette belongs to.
```

<a id="sym-1045052"></a>

## SBlueprintFavoritesPalette::CollectAllActions

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.h, строка 39 · prototype

```
void SBlueprintFavoritesPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045046)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-1045053"></a>

## SBlueprintFavoritesPalette::BindCommands

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.h, строка 43 · prototype

```
void SBlueprintFavoritesPalette::BindCommands(TSharedPtr<FUICommandList> CommandListIn) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045047)

Комментарий исходника

```
SBlueprintSubPalette Interface
```

<a id="sym-1045054"></a>

## SBlueprintFavoritesPalette::GenerateContextMenuEntries

Source/Editor/Kismet/Private/SBlueprintFavoritesPalette.h, строка 44 · prototype

```
void SBlueprintFavoritesPalette::GenerateContextMenuEntries(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045048)

<a id="sym-1045055"></a>

## SBlueprintLibraryPaletteUtils::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 64 · prototype

```
SBlueprintLibraryPaletteUtils::DECLARE_DELEGATE_OneParam(FPaletteActionGetter,TArray<TSharedPtr<FEdGraphSchemaAction>> &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FPaletteActionGetter,TArray<TSharedPtr<FEdGraphSchemaAction>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1045056"></a>

## SBlueprintLibraryPaletteUtils::AddSelectedToFavorites

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 72 · function

```
void SBlueprintLibraryPaletteUtils::AddSelectedToFavorites(FPaletteActionGetter ActionGetter)
```

AST · строки 72–82

```
74 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
75 Если (ActionGetter.IsBound() && (EditorPerProjectUserSettings->BlueprintFavorites != NULL))
77   Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
78   Вызывает ActionGetter.Execute(SelectedActions)
80   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->AddFavorites(SelectedActions)
```

<a id="sym-1045057"></a>

## SBlueprintLibraryPaletteUtils::RemoveSelectedFavorites

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 90 · function

```
void SBlueprintLibraryPaletteUtils::RemoveSelectedFavorites(FPaletteActionGetter ActionGetter)
```

AST · строки 90–100

```
92 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
93 Если (ActionGetter.IsBound() && (EditorPerProjectUserSettings->BlueprintFavorites != NULL))
95   Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
96   Вызывает ActionGetter.Execute(SelectedActions)
98   Вызывает EditorPerProjectUserSettings->BlueprintFavorites->RemoveFavorites(SelectedActions)
```

<a id="sym-1045058"></a>

## SBlueprintLibraryPaletteUtils::IsAnyActionFavoritable

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 110 · function

```
bool SBlueprintLibraryPaletteUtils::IsAnyActionFavoritable(FPaletteActionGetter ActionGetter)
```

AST · строки 110–131

```
112 Объявляет — bool bCanAnyBeFavorited = false;
114 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
115 Если (ActionGetter.IsBound() && (EditorPerProjectUserSettings->BlueprintFavorites != NULL))
117   Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
118   Вызывает ActionGetter.Execute(SelectedActions)
120   Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : SelectedActions)
122     Если (EditorPerProjectUserSettings->BlueprintFavorites->CanBeFavorited(Action) && !EditorPerProjectUserSettings->BlueprintFavorites->IsFavorited(Action))
124       Записывает в bCanAnyBeFavorited значение true
125       Выходит из ближайшего цикла или switch — break;
130 Возвращает bCanAnyBeFavorited
```

<a id="sym-1045059"></a>

## SBlueprintLibraryPaletteUtils::IsAnyActionRemovable

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 140 · function

```
bool SBlueprintLibraryPaletteUtils::IsAnyActionRemovable(FPaletteActionGetter ActionGetter)
```

AST · строки 140–161

```
142 Объявляет — bool bCanAnyBeRemoved = false;
144 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
145 Если (ActionGetter.IsBound() && (EditorPerProjectUserSettings->BlueprintFavorites != NULL))
147   Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
148   Вызывает ActionGetter.Execute(SelectedActions)
150   Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : SelectedActions)
152     Если (EditorPerProjectUserSettings->BlueprintFavorites->IsFavorited(Action))
154       Записывает в bCanAnyBeRemoved значение true
155       Выходит из ближайшего цикла или switch — break;
160 Возвращает bCanAnyBeRemoved
```

<a id="sym-1045060"></a>

## FBlueprintLibraryPaletteCommands::FBlueprintLibraryPaletteCommands

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 176 · function

```
FBlueprintLibraryPaletteCommands::FBlueprintLibraryPaletteCommands()
```

AST · строки 176–182

```
176 Инициализирует — : TCommands<FBlueprintLibraryPaletteCommands> ( "BlueprintLibraryPalette" , LOCTEXT("LibraryPaletteContext", "Library Palette") , NAME_None , FAppStyle::GetAppStyleSetName() )
181 Пустое тело функции.
```

<a id="sym-1045061"></a>

## FBlueprintLibraryPaletteCommands::RegisterCommands

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 190 · function

```
void FBlueprintLibraryPaletteCommands::RegisterCommands()
```

AST · строки 190–196

```
192 Вызывает UI_COMMAND(AddSingleFavorite, "Add to Favorites", "Adds this item to your favorites list.", EUserInterfaceActionType::Button, FInputChord())
193 Вызывает UI_COMMAND(AddSubFavorites, "Add Category to Favorites", "Adds all the nodes in this category to your favorites.", EUserInterfaceActionType::Button, FInputChord())
194 Вызывает UI_COMMAND(RemoveSingleFavorite, "Remove from Favorites", "Removes this item from your favorites list.", EUserInterfaceActionType::Button, FInputChord())
195 Вызывает UI_COMMAND(RemoveSubFavorites, "Remove Category from Favorites", "Removes all the nodes in this category from your favorites.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1045062"></a>

## FPaletteClassFilter::IsClassAllowed

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 206 · function

```
bool FPaletteClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 206–210

```
208 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
209 Возвращает K2Schema->ClassHasBlueprintAccessibleMembers(InClass)
```

<a id="sym-1045063"></a>

## FPaletteClassFilter::IsUnloadedClassAllowed

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 212 · function

```
bool FPaletteClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–216

```
215 Возвращает false
```

<a id="sym-1045064"></a>

## SBlueprintLibraryPalette::Construct

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 224 · function

```
void SBlueprintLibraryPalette::Construct(FArguments const & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 224–235

```
226 Объявляет — SBlueprintSubPalette::FArguments SuperArgs;
227 Записывает в SuperArgs._Title значение LOCTEXT("PaletteTitle", "Find a Node")
228 Записывает в SuperArgs._Icon значение FAppStyle::GetBrush("Icons.Search")
229 Записывает в SuperArgs._ToolTipText значение LOCTEXT("PaletteToolTip", "An all encompassing list of every node that is available for this blueprint.")
230 Записывает в SuperArgs._ShowFavoriteToggles значение true
232 Записывает в bUseLegacyLayout значение InArgs._UseLegacyLayout.Get()
234 Вызывает SBlueprintSubPalette::Construct(SuperArgs, InBlueprintEditor)
```

<a id="sym-1045065"></a>

## SBlueprintLibraryPalette::CollectAllActions

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 242 · function

```
void SBlueprintLibraryPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 242–263

```
244 Объявляет — FString RootCategory = SBlueprintLibraryPaletteUtils::LibraryCategoryName;
245 Если (bUseLegacyLayout)
247   Записывает в RootCategory значение TEXT("")
250 Объявляет — FBlueprintActionContext FilterContext;
251 Вызывает FilterContext.Blueprints.Add(GetBlueprint())
252 Записывает в FilterContext.EditorPtr значение BlueprintEditorPtr
254 Объявляет — UClass* ClassFilter = nullptr;
255 Если (FilterClass.IsValid())
257   Записывает в ClassFilter значение FilterClass.Get()
260 Объявляет — FBlueprintActionMenuBuilder PaletteBuilder;
261 Вызывает FBlueprintActionMenuUtils::MakePaletteMenu(FilterContext, ClassFilter, PaletteBuilder)
262 Вызывает OutAllActions.Append(PaletteBuilder)
```

<a id="sym-1045066"></a>

## SBlueprintLibraryPalette::ConstructHeadingWidget

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 266 · function

```
TSharedRef<SVerticalBox> SBlueprintLibraryPalette::ConstructHeadingWidget(FSlateBrush const * const Icon,FText const & TitleText,FText const & InToolTip)
```

AST · строки 266–307

```
268 Объявляет — TSharedRef<SVerticalBox> SuperHeading = SBlueprintSubPalette::ConstructHeadingWidget(Icon, TitleText, InToolTip);
270 Объявляет — TSharedPtr<SToolTip> ClassPickerToolTip;
271 Вызывает SAssignNew(ClassPickerToolTip, SToolTip).Text(LOCTEXT("ClassFilter", "Filter the available nodes by class."))
273 Если (bUseLegacyLayout)
275   Записывает в SuperHeading значение SNew(SVerticalBox).ToolTipText(InToolTip)
278 Операция — SuperHeading->AddSlot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 2.f) [ SNew(SHorizontalBox) .ToolTip(ClassPickerToolTip) // so we still get tooltip text for the empty parts of the SHorizontalBox .Visibility(EVisibility::Visible) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("Class", "Class: ")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(FilterComboButton, SComboButton) .OnGetMenuContent(this, &SBlueprintLibraryPalette::ConstructClassFilterDropdownContent) .ButtonContent() [ SNew(STextBlock).Text(this, &SBlueprintLibraryPalette::GetFilterClassName) ] ] ]
306 Возвращает SuperHeading
```

<a id="sym-1045067"></a>

## SBlueprintLibraryPalette::BindCommands

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 310 · function

```
void SBlueprintLibraryPalette::BindCommands(TSharedPtr<FUICommandList> CommandListIn) const
```

AST · строки 310–356

```
312 Вызывает SBlueprintSubPalette::BindCommands(CommandListIn)
314 Вызывает FBlueprintLibraryPaletteCommands::Register()
315 Объявляет — FBlueprintLibraryPaletteCommands const& PaletteCommands = FBlueprintLibraryPaletteCommands::Get();
317 Операция — struct FActionVisibilityUtils { static bool CanNotRemoveAny(SBlueprintLibraryPaletteUtils::FPaletteActionGetter ActionGetter) { return !SBlueprintLibraryPaletteUtils::IsAnyActionRemovable(ActionGetter); } }
325 Объявляет — SBlueprintLibraryPaletteUtils::FPaletteActionGetter ActionGetter = SBlueprintLibraryPaletteUtils::FPaletteActionGetter::CreateRaw(GraphActionMenu.Get(), &SGraphActionMenu::GetSelectedActions);
326 Вызывает CommandListIn->MapAction( PaletteCommands.AddSingleFavorite, FExecuteAction::CreateStatic(&SBlueprintLibraryPaletteUtils::AddSelectedToFavorites, ActionGetter), FCanExecuteAction::CreateStatic(&SBlueprintLibraryPaletteUtils::IsAnyActionFavoritable, ActionGetter), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FActionVisibilityUtils::CanNotRemoveAny, ActionGetter) )
334 Объявляет — SBlueprintLibraryPaletteUtils::FPaletteActionGetter CategoryGetter = SBlueprintLibraryPaletteUtils::FPaletteActionGetter::CreateRaw(GraphActionMenu.Get(), &SGraphActionMenu::GetSelectedCategorySubActions);
335 Вызывает CommandListIn->MapAction( PaletteCommands.AddSubFavorites, FExecuteAction::CreateStatic(&SBlueprintLibraryPaletteUtils::AddSelectedToFavorites, CategoryGetter), FCanExecuteAction::CreateStatic(&SBlueprintLibraryPaletteUtils::IsAnyActionFavoritable, CategoryGetter), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&SBlueprintLibraryPaletteUtils::IsAnyActionFavoritable, CategoryGetter) )
343 Вызывает CommandListIn->MapAction( PaletteCommands.RemoveSingleFavorite, FExecuteAction::CreateStatic(&SBlueprintLibraryPaletteUtils::RemoveSelectedFavorites, ActionGetter), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&SBlueprintLibraryPaletteUtils::IsAnyActionRemovable, ActionGetter) )
350 Вызывает CommandListIn->MapAction( PaletteCommands.RemoveSubFavorites, FExecuteAction::CreateStatic(&SBlueprintLibraryPaletteUtils::RemoveSelectedFavorites, CategoryGetter), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&SBlueprintLibraryPaletteUtils::IsAnyActionRemovable, CategoryGetter) )
```

<a id="sym-1045068"></a>

## SBlueprintLibraryPalette::BindCommands::FActionVisibilityUtils::CanNotRemoveAny

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 319 · function

```
bool SBlueprintLibraryPalette::BindCommands::FActionVisibilityUtils::CanNotRemoveAny(SBlueprintLibraryPaletteUtils::FPaletteActionGetter ActionGetter)
```

AST · строки 319–322

```
321 Возвращает !SBlueprintLibraryPaletteUtils::IsAnyActionRemovable(ActionGetter)
```

<a id="sym-1045069"></a>

## SBlueprintLibraryPalette::GenerateContextMenuEntries

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 359 · function

```
void SBlueprintLibraryPalette::GenerateContextMenuEntries(FMenuBuilder & MenuBuilder) const
```

AST · строки 359–391

```
361 Если (!bUseLegacyLayout)
363   Объявляет — FBlueprintLibraryPaletteCommands const& PaletteCommands = FBlueprintLibraryPaletteCommands::Get();
365   Вызывает MenuBuilder.BeginSection("Favorites")
367   Объявляет — TSharedPtr<FEdGraphSchemaAction> SelectedAction = GetSelectedAction();
369   Если (SelectedAction.IsValid())
371     Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.AddSingleFavorite)
372     Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.RemoveSingleFavorite)
376   Объявляет — FString CategoryName = GraphActionMenu->GetSelectedCategoryName();
378   Если (!CategoryName.IsEmpty() && (CategoryName != SBlueprintLibraryPaletteUtils::LibraryCategoryName))
380     Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.AddSubFavorites)
381     Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.RemoveSubFavorites)
385   Вызывает MenuBuilder.EndSection()
387   Вызывает MenuBuilder.BeginSection("ListActions")
388   Вызывает SBlueprintSubPalette::GenerateContextMenuEntries(MenuBuilder)
389   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1045070"></a>

## SBlueprintLibraryPalette::ConstructClassFilterDropdownContent

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 394 · function

```
TSharedRef<SWidget> SBlueprintLibraryPalette::ConstructClassFilterDropdownContent()
```

AST · строки 394–436

```
396 Объявляет — FClassViewerInitializationOptions Options;
397 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
398 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
399 Вызывает Options.ClassFilters.Add(MakeShareable(new FPaletteClassFilter))
401 Объявляет — TSharedRef<SWidget> ClassPickerWidget = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SBlueprintLibraryPalette::OnClassPicked));
403 Объявляет — TSharedPtr<SToolTip> ClearFilterToolTip;
404 Вызывает SAssignNew(ClearFilterToolTip, SToolTip).Text(LOCTEXT("ClearFilter", "Clears the class filter so you can see all available nodes for placement."))
406 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ // achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(350.0f) [ SNew(SVerticalBox) // 'All' button +SVerticalBox::Slot() .Padding(2.f, 0.f, 2.f, 2.f) [ SNew(SButton) .OnClicked(this, &SBlueprintLibraryPalette::ClearClassFilter) .ToolTip(ClearFilterToolTip) [ SNew(STextBlock).Text(LOCTEXT("All", "All")) ] ] // Class picker +SVerticalBox::Slot() .MaxHeight(400.0f) .AutoHeight() [ ClassPickerWidget ] ] ]
```

<a id="sym-1045071"></a>

## SBlueprintLibraryPalette::GetFilterClassName

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 439 · function

```
FText SBlueprintLibraryPalette::GetFilterClassName() const
```

AST · строки 439–449

```
441 Объявляет — FText FilterDisplayString = LOCTEXT("All", "All");
442 Если (FilterClass != NULL)
444   Объявляет — UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(FilterClass.Get());
445   Записывает в FilterDisplayString значение FText::FromString((Blueprint != NULL) ? Blueprint->GetName() : FilterClass->GetName())
448 Возвращает FilterDisplayString
```

<a id="sym-1045072"></a>

## SBlueprintLibraryPalette::ClearClassFilter

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 452 · function

```
FReply SBlueprintLibraryPalette::ClearClassFilter()
```

AST · строки 452–461

```
454 Вызывает FilterComboButton->SetIsOpen(false)
455 Если (FilterClass.IsValid())
457   Записывает в FilterClass значение NULL
458   Вызывает RefreshActionsList(true)
460 Возвращает FReply::Handled()
```

<a id="sym-1045073"></a>

## SBlueprintLibraryPalette::OnClassPicked

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.cpp, строка 464 · function

```
void SBlueprintLibraryPalette::OnClassPicked(UClass * PickedClass)
```

AST · строки 464–469

```
466 Записывает в FilterClass значение PickedClass
467 Вызывает FilterComboButton->SetIsOpen(false)
468 Вызывает RefreshActionsList(true)
```

<a id="sym-1045074"></a>

## SBlueprintLibraryPalette::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 31 · function

```
SBlueprintLibraryPalette::SLATE_BEGIN_ARGS(SBlueprintLibraryPalette)
```

AST · строки 31–32

```
32 Инициализирует — : _UseLegacyLayout(false)
32 Пустое тело функции.
```

<a id="sym-1045075"></a>

## SBlueprintLibraryPalette::SLATE_ATTRIBUTE

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 34 · prototype

```
SBlueprintLibraryPalette::SLATE_ATTRIBUTE(bool,UseLegacyLayout)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1045076"></a>

## SBlueprintLibraryPalette::CollectAllActions

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 49 · prototype

```
void SBlueprintLibraryPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045065)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-1045077"></a>

## SBlueprintLibraryPalette::ConstructHeadingWidget

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 53 · prototype

```
TSharedRef<SVerticalBox> SBlueprintLibraryPalette::ConstructHeadingWidget(FSlateBrush const * const Icon,FText const & TitleText,FText const & ToolTip)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045066)

Комментарий исходника

```
SBlueprintSubPalette Interface
```

<a id="sym-1045078"></a>

## SBlueprintLibraryPalette::BindCommands

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 54 · prototype

```
void SBlueprintLibraryPalette::BindCommands(TSharedPtr<FUICommandList> CommandListIn) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045067)

<a id="sym-1045079"></a>

## SBlueprintLibraryPalette::GenerateContextMenuEntries

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 55 · prototype

```
void SBlueprintLibraryPalette::GenerateContextMenuEntries(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045069)

<a id="sym-1045080"></a>

## SBlueprintLibraryPalette::ConstructClassFilterDropdownContent

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 64 · prototype

```
TSharedRef<SWidget> SBlueprintLibraryPalette::ConstructClassFilterDropdownContent()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045070)

Комментарий исходника

```
Constructs a slate widget for the class drop-down menu, which is used to
select a filter class.

@return A pointer to the newly created menu widget.
```

<a id="sym-1045081"></a>

## SBlueprintLibraryPalette::GetFilterClassName

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 72 · prototype

```
FText SBlueprintLibraryPalette::GetFilterClassName() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045071)

Комментарий исходника

```
Retrieves the name of the currently selected class filter (or "All" if
no class filter has been selected).

@return A string representing the selected class filter.
```

<a id="sym-1045082"></a>

## SBlueprintLibraryPalette::ClearClassFilter

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 80 · prototype

```
FReply SBlueprintLibraryPalette::ClearClassFilter()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045072)

Комментарий исходника

```
Clears the current class filter (if one is set), and refreshes the 
displayed action list.

@return FReply::Handled()
```

<a id="sym-1045083"></a>

## SBlueprintLibraryPalette::OnClassPicked

Source/Editor/Kismet/Private/SBlueprintLibraryPalette.h, строка 87 · prototype

```
void SBlueprintLibraryPalette::OnClassPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045073)

Комментарий исходника

```
Resets the current class filter and refreshes the displayed action list.

@param  PickedClass	The new class to filter the library by.
```

<a id="sym-1045084"></a>

## SBlueprintNamespaceEntry::Construct

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 42 · function

```
void SBlueprintNamespaceEntry::Construct(const FArguments & InArgs)
```

AST · строки 42–76

```
44 Записывает в CurrentNamespace значение InArgs._CurrentNamespace
45 Записывает в OnNamespaceSelected значение InArgs._OnNamespaceSelected
46 Записывает в OnGetNamespacesToExclude значение InArgs._OnGetNamespacesToExclude
47 Записывает в ExcludedNamespaceTooltipText значение InArgs._ExcludedNamespaceTooltipText
49 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(TextBox, SSuggestionTextBox) .Font(InArgs._Font) .ForegroundColor(FSlateColor::UseForeground()) .Visibility(InArgs._AllowTextEntry ? EVisibility::Visible : EVisibility::Collapsed) .Text(this, &SBlueprintNamespaceEntry::GetCurrentNamespaceText) .OnTextChanged(this, &SBlueprintNamespaceEntry::OnTextChanged) .OnTextCommitted(this, &SBlueprintNamespaceEntry::OnTextCommitted) .OnShowingSuggestions(this, &SBlueprintNamespaceEntry::OnShowingSuggestions) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ComboButton, SComboButton) .CollapseMenuOnParentFocus(true) .OnGetMenuContent(this, &SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent) .ButtonContent() [ InArgs._ButtonContent.Widget ] ] ]
```

<a id="sym-1045085"></a>

## SBlueprintNamespaceEntry::SetCurrentNamespace

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 78 · function

```
void SBlueprintNamespaceEntry::SetCurrentNamespace(const FString & InNamespace)
```

AST · строки 78–85

```
81 Если (TextBox.IsValid())
83   Вызывает TextBox->SetText(FText::FromString(InNamespace))
```

<a id="sym-1045086"></a>

## SBlueprintNamespaceEntry::OnTextChanged

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 87 · function

```
void SBlueprintNamespaceEntry::OnTextChanged(const FText & InText)
```

AST · строки 87–119

```
90 Объявляет — bool bIsValidString = true;
93 Объявляет — FString NewString = InText.ToString();
94 Перебор — for (const TCHAR& NewChar : NewString)
96   Если (!FChar::IsAlnum(NewChar) && NewChar != TEXT('_') && NewChar != TEXT('.'))
98     Записывает в bIsValidString значение false
99     Выходит из ближайшего цикла или switch — break;
103 Объявляет — FString ErrorText;
104 Если (bIsValidString)
107   Записывает в CurrentNamespace значение MoveTemp(NewString)
109 Иначе
111   Записывает в ErrorText значение LOCTEXT("InvalidNamespaceIdentifierStringError", "Invalid namespace identifier string.").ToString()
115 Если (TextBox.IsValid())
117   Вызывает TextBox->SetError(ErrorText)
```

<a id="sym-1045087"></a>

## SBlueprintNamespaceEntry::OnTextCommitted

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 121 · function

```
void SBlueprintNamespaceEntry::OnTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 121–154

```
124 Объявляет — FString CaseCorrectedPath;
125 Объявляет — TArray<FString> PathSegments;
126 Вызывает CurrentNamespace.ParseIntoArray(PathSegments, FBlueprintNamespacePathTree::PathSeparator)
127 Перебор — for (FString& PathSegment : PathSegments)
129   Объявляет — TArray<FName> ActualNames;
130   Вызывает FBlueprintNamespaceRegistry::Get().GetNamesUnderPath(CaseCorrectedPath, ActualNames)
131   Перебор — for (const FName& ActualName : ActualNames)
133     Объявляет — FString ActualNameAsString = ActualName.ToString();
134     Если (PathSegment.Equals(ActualNameAsString, ESearchCase::IgnoreCase))
136       Записывает в PathSegment значение MoveTemp(ActualNameAsString)
137       Выходит из ближайшего цикла или switch — break;
141   Если (!CaseCorrectedPath.IsEmpty())
143     Обновляет CaseCorrectedPath операцией += с FBlueprintNamespacePathTree::PathSeparator
146   Обновляет CaseCorrectedPath операцией += с PathSegment
150 Записывает в CurrentNamespace значение MoveTemp(CaseCorrectedPath)
153 Вызывает SelectNamespace(CurrentNamespace)
```

<a id="sym-1045088"></a>

## SBlueprintNamespaceEntry::OnShowingSuggestions

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 156 · function

```
void SBlueprintNamespaceEntry::OnShowingSuggestions(const FString & InputText,TArray<FString> & OutSuggestions)
```

AST · строки 156–206

```
158 Объявляет — int32 PathEnd;
159 Объявляет — FString CurrentPath;
160 Объявляет — FString CurrentName;
161 Если (InputText.FindLastChar(FBlueprintNamespacePathTree::PathSeparator[0], PathEnd))
163   Записывает в CurrentPath значение InputText.LeftChop(InputText.Len() - PathEnd)
164   Записывает в CurrentName значение InputText.RightChop(PathEnd + 1)
166 Иначе
168   Записывает в CurrentName значение InputText
172 Объявляет — TArray<FName> SuggestedNames;
173 Вызывает FBlueprintNamespaceRegistry::Get().GetNamesUnderPath(CurrentPath, SuggestedNames)
176 Вызывает Algo::Sort(SuggestedNames, FNameLexicalLess())
179 Объявляет — TSet<FString> ExcludedPaths;
180 Вызывает OnGetNamespacesToExclude.ExecuteIfBound(ExcludedPaths)
183 Объявляет — TStringBuilder<128> PathBuilder;
184 Перебор — for (FName SuggestedName : SuggestedNames)
186   Объявляет — FString SuggestedNameAsString = SuggestedName.ToString();
187   Если (CurrentName.IsEmpty() || SuggestedNameAsString.StartsWith(CurrentName))
189     Если (CurrentPath.Len() > 0)
191       Обновляет PathBuilder операцией += с CurrentPath
192       Обновляет PathBuilder операцией += с FBlueprintNamespacePathTree::PathSeparator
195     Обновляет PathBuilder операцией += с SuggestedNameAsString
197     Объявляет — FString SuggestedNamespace = PathBuilder.ToString();
198     Если (!ExcludedPaths.Contains(SuggestedNamespace))
200       Вызывает OutSuggestions.Add(MoveTemp(SuggestedNamespace))
203     Вызывает PathBuilder.Reset()
```

<a id="sym-1045089"></a>

## SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 208 · function

```
TSharedRef<SWidget> SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent()
```

AST · строки 208–281

```
211 Вызывает AllRegisteredPaths.Reset()
212 Вызывает FBlueprintNamespaceRegistry::Get().GetAllRegisteredPaths(AllRegisteredPaths)
215 Вызывает ExcludedTreeViewPaths.Reset()
216 Вызывает OnGetNamespacesToExclude.ExecuteIfBound(ExcludedTreeViewPaths)
217 Если (!ExcludedTreeViewPaths.IsEmpty())
219   Вызывает AllRegisteredPaths.RemoveAllSwap([&ExcludedTreeViewPaths = this->ExcludedTreeViewPaths](const FString& Path) { return ExcludedTreeViewPaths.Contains(Path); })
226 Вызывает AllRegisteredPaths.Sort()
229 Вызывает SearchBox.Reset()
232 Вызывает PopulateNamespaceTree()
235 Вызывает SAssignNew(TreeView, STreeView<TSharedPtr<FPathTreeNodeItem>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootNodes) .OnGenerateRow(this, &SBlueprintNamespaceEntry::OnGenerateRowForNamespaceTreeItem) .OnGetChildren(this, &SBlueprintNamespaceEntry::OnGetChildrenForNamespaceTreeItem) .OnSelectionChanged(this, &SBlueprintNamespaceEntry::OnNamespaceTreeSelectionChanged) .OnIsSelectableOrNavigable(this, &SBlueprintNamespaceEntry::OnIsNamespaceTreeItemSelectable)
244 Вызывает ExpandAllTreeViewItems()
247 Если (!CurrentNamespace.IsEmpty() && TextBox.IsValid() && TextBox->GetVisibility().IsVisible())
250   Если (const TSharedPtr<FPathTreeNodeItem>* CurrentItemPtr = FindTreeViewNode(CurrentNamespace))
252     Вызывает TreeView->SetSelection(*CurrentItemPtr)
256 Возвращает SNew(SBorder) .Padding(NamespaceListBorderPadding) [ SNew(SBox) .MinDesiredWidth(NamespaceListMinDesiredWidth) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SBlueprintNamespaceEntry::OnNamespaceTreeFilterTextChanged) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ TreeView.ToSharedRef() ] ] ]
```

<a id="sym-1045090"></a>

## SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent::__anond8f592790102

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 220 · function

```
SBlueprintNamespaceEntry::OnGetNamespaceTreeMenuContent::__anond8f592790102(const FString& Path)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [&ExcludedTreeViewPaths = this->ExcludedTreeViewPaths]
221 Возвращает ExcludedTreeViewPaths.Contains(Path)
```

<a id="sym-1045091"></a>

## SBlueprintNamespaceEntry::OnGenerateRowForNamespaceTreeItem

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 283 · function

```
TSharedRef<ITableRow> SBlueprintNamespaceEntry::OnGenerateRowForNamespaceTreeItem(TSharedPtr<FPathTreeNodeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 283–317

```
285 Вызывает check(Item.IsValid())
288 Объявляет — bool bIsEnabled = true;
289 Объявляет — FText ItemText;
290 Если (Item->NodePath.IsEmpty() && RootNodes.Num() == 1 && RootNodes[0] == Item)
292   Записывает в bIsEnabled значение false
293   Записывает в ItemText значение LOCTEXT("BlueprintNamespaceList_NoItems", "No Matching Items")
295 Иначе
297   Записывает в ItemText значение FText::FromString(*Item->NodePath)
300 Объявляет — FText ToolTipText = FText::GetEmpty();
301 Если (!Item->bIsSelectable && ExcludedNamespaceTooltipText.IsSet())
303   Записывает в ToolTipText значение ExcludedNamespaceTooltipText.Get()
307 Возвращает SNew(STableRow<TSharedPtr<FPathTreeNodeItem>>, OwnerTable) .IsEnabled(bIsEnabled) .ShowSelection(Item->bIsSelectable) [ SNew(STextBlock) .Text(ItemText) .ToolTipText(ToolTipText) .IsEnabled(Item->bIsSelectable) .HighlightText(bIsEnabled && SearchBox.IsValid() ? SearchBox->GetText() : FText::GetEmpty()) ]
```

<a id="sym-1045092"></a>

## SBlueprintNamespaceEntry::OnGetChildrenForNamespaceTreeItem

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 319 · function

```
void SBlueprintNamespaceEntry::OnGetChildrenForNamespaceTreeItem(TSharedPtr<FPathTreeNodeItem> Item,TArray<TSharedPtr<FPathTreeNodeItem>> & OutChildren)
```

AST · строки 319–323

```
321 Вызывает check(Item.IsValid())
322 Вызывает OutChildren.Append(Item->ChildNodes)
```

<a id="sym-1045093"></a>

## SBlueprintNamespaceEntry::OnNamespaceTreeFilterTextChanged

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 325 · function

```
void SBlueprintNamespaceEntry::OnNamespaceTreeFilterTextChanged(const FText & InText)
```

AST · строки 325–337

```
328 Вызывает PopulateNamespaceTree()
331 Если (TreeView.IsValid())
333   Вызывает ExpandAllTreeViewItems()
335   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1045094"></a>

## SBlueprintNamespaceEntry::OnNamespaceTreeSelectionChanged

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 339 · function

```
void SBlueprintNamespaceEntry::OnNamespaceTreeSelectionChanged(TSharedPtr<FPathTreeNodeItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 339–376

```
342 Если (SelectInfo == ESelectInfo::OnNavigation || SelectInfo == ESelectInfo::Direct)
344   Завершает вызов без значения
347 Если (Item.IsValid())
350   Если (!Item->bIsSelectable)
352     Завершает вызов без значения
355   Вызывает SelectNamespace(*Item->NodePath)
359 Если (SearchBox.IsValid())
361   Вызывает SearchBox->SetText(FText::GetEmpty())
365 Если (ComboButton.IsValid())
367   Вызывает ComboButton->SetIsOpen(false)
371 Если (TextBox.IsValid() && TextBox->GetVisibility() == EVisibility::Visible)
373   Вызывает FSlateApplication::Get().SetKeyboardFocus(TextBox)
374   Вызывает FSlateApplication::Get().SetUserFocus(0, TextBox)
```

<a id="sym-1045095"></a>

## SBlueprintNamespaceEntry::OnIsNamespaceTreeItemSelectable

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 378 · function

```
bool SBlueprintNamespaceEntry::OnIsNamespaceTreeItemSelectable(TSharedPtr<FPathTreeNodeItem> Item) const
```

AST · строки 378–381

```
380 Возвращает Item.IsValid() && Item->bIsSelectable
```

<a id="sym-1045096"></a>

## SBlueprintNamespaceEntry::GetCurrentNamespaceText

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 383 · function

```
FText SBlueprintNamespaceEntry::GetCurrentNamespaceText() const
```

Возвращает результат FText::FromString с аргументами CurrentNamespace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает FText::FromString(CurrentNamespace)
```

<a id="sym-1045097"></a>

## SBlueprintNamespaceEntry::PopulateNamespaceTree

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 388 · function

```
void SBlueprintNamespaceEntry::PopulateNamespaceTree()
```

AST · строки 388–447

```
391 Вызывает RootNodes.Reset()
394 Объявляет — FTextFilterExpressionEvaluator SearchFilter(ETextFilterExpressionEvaluatorMode::BasicString);
395 Вызывает SearchFilter.SetFilterText(SearchBox.IsValid() ? SearchBox->GetText() : FText::GetEmpty())
398 Перебор — for (const FString& Path : AllRegisteredPaths)
401   Если (SearchFilter.TestTextFilter(FBasicStringFilterExpressionContext(Path)))
403     Объявляет — FString CurrentNodePath;
404     Объявляет — TArray<TSharedPtr<FPathTreeNodeItem>>* NodeList = &RootNodes;
406     Объявляет — TArray<FString> PathSegments;
407     Вызывает Path.ParseIntoArray(PathSegments, FBlueprintNamespacePathTree::PathSeparator)
408     Перебор — for (const FString& PathSegment : PathSegments)
410       Обновляет CurrentNodePath операцией += с PathSegment
412       Объявляет — TSharedPtr<FPathTreeNodeItem>* NodePtr = NodeList->FindByPredicate([&CurrentNodePath](const TSharedPtr<FPathTreeNodeItem>& Value) { return CurrentNodePath.Equals(Value->NodePath, ESearchCase::IgnoreCase); });
418       Если (!NodePtr)
420         Записывает в NodePtr значение &NodeList->Add_GetRef(MakeShared<FPathTreeNodeItem>())
423         Записывает в (*NodePtr)->NodePath значение CurrentNodePath
432         Записывает в (*NodePtr)->bIsSelectable значение !ExcludedTreeViewPaths.Contains(CurrentNodePath)
435       Записывает в NodeList значение &(*NodePtr)->ChildNodes
437       Обновляет CurrentNodePath операцией += с FBlueprintNamespacePathTree::PathSeparator
443 Если (RootNodes.Num() == 0)
445   Вызывает RootNodes.Add(MakeShared<FPathTreeNodeItem>())
```

<a id="sym-1045098"></a>

## SBlueprintNamespaceEntry::PopulateNamespaceTree::__anond8f592790202

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 413 · function

```
SBlueprintNamespaceEntry::PopulateNamespaceTree::__anond8f592790202(const TSharedPtr<FPathTreeNodeItem>& Value)
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [&CurrentNodePath]
414 Возвращает CurrentNodePath.Equals(Value->NodePath, ESearchCase::IgnoreCase)
```

<a id="sym-1045099"></a>

## SBlueprintNamespaceEntry::SelectNamespace

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 449 · function

```
void SBlueprintNamespaceEntry::SelectNamespace(const FString & InNamespace)
```

AST · строки 449–459

```
451 Если (TextBox.IsValid())
454   Вызывает TextBox->SetText(FText::FromString(InNamespace))
458 Вызывает OnNamespaceSelected.ExecuteIfBound(InNamespace)
```

<a id="sym-1045100"></a>

## SBlueprintNamespaceEntry::ExpandAllTreeViewItems

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 461 · function

```
void SBlueprintNamespaceEntry::ExpandAllTreeViewItems(const TArray<TSharedPtr<FPathTreeNodeItem>> * NodeListPtr)
```

AST · строки 461–480

```
463 Если (!TreeView.IsValid())
465   Завершает вызов без значения
468 Если (NodeListPtr == nullptr)
470   Записывает в NodeListPtr значение &RootNodes
473 Перебор — for (const TSharedPtr<FPathTreeNodeItem>& NodeItem : *NodeListPtr)
475   Вызывает check(NodeItem.IsValid())
476   Вызывает TreeView->SetItemExpansion(NodeItem, true)
478   Вызывает ExpandAllTreeViewItems(&NodeItem->ChildNodes)
```

<a id="sym-1045101"></a>

## SBlueprintNamespaceEntry::FindTreeViewNode

Source/Editor/Kismet/Private/SBlueprintNamespaceEntry.cpp, строка 482 · function

```
const TSharedPtr<SBlueprintNamespaceEntry::FPathTreeNodeItem> * SBlueprintNamespaceEntry::FindTreeViewNode(const FString & NodePath,const TArray<TSharedPtr<FPathTreeNodeItem>> * NodeListPtr) const
```

AST · строки 482–510

```
484 Объявляет — const TSharedPtr<SBlueprintNamespaceEntry::FPathTreeNodeItem>* Result = nullptr;
486 Если (NodeListPtr == nullptr)
488   Записывает в NodeListPtr значение &RootNodes
491 Перебор — for (const TSharedPtr<FPathTreeNodeItem>& NodeItem : *NodeListPtr)
493   Вызывает check(NodeItem.IsValid())
494   Если (NodeItem->NodePath.Equals(NodePath, ESearchCase::IgnoreCase))
496     Записывает в Result значение &NodeItem
498   Иначе
500     Записывает в Result значение FindTreeViewNode(NodePath, &NodeItem->ChildNodes)
503   Если (Result)
505     Выходит из ближайшего цикла или switch — break;
509 Возвращает Result
```

<a id="sym-1045102"></a>

## GetVarType

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 147 · function

```
FString GetVarType(UStruct * VarScope,FName VarName,bool bUseObjToolTip,bool bDetailed=false)
```

AST · строки 147–177

```
149 Объявляет — FString VarDesc;
151 Если (VarScope)
153   Если (FProperty* Property = FindFProperty<FProperty>(VarScope, VarName))
156     Объявляет — FObjectProperty* ObjProp = CastField<FObjectProperty>(Property);
157     Если (bUseObjToolTip && ObjProp && ObjProp->PropertyClass)
159       Записывает в VarDesc значение ObjProp->PropertyClass->GetToolTipText(GetDefault<UBlueprintEditorSettings>()->bShowShortTooltips).ToString()
163     Если (VarDesc.Len() == 0)
165       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
167       Объявляет — FEdGraphPinType PinType;
168       Если (K2Schema->ConvertPropertyToPinType(Property, PinType))
170         Записывает в VarDesc значение UEdGraphSchema_K2::TypeToText(PinType).ToString()
176 Возвращает VarDesc
```

<a id="sym-1045103"></a>

## GetVarTooltip

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 188 · function

```
FString GetVarTooltip(UBlueprint * InBlueprint,UClass * VarClass,FName VarName)
```

AST · строки 188–211

```
190 Объявляет — FString ResultTooltip;
191 Если (VarClass)
194   Если (FProperty* Property = FindFProperty<FProperty>(VarClass, VarName))
197     Объявляет — UClass* SourceClass = Property->GetOwnerClass();
198     Если ( SourceClass && SourceClass->ClassGeneratedBy == nullptr )
200       Записывает в ResultTooltip значение Property->GetToolTipText().ToString()
202     Иначе
204       Объявляет — const UBlueprint* SourceBlueprint = SourceClass ? Cast<UBlueprint>(SourceClass->ClassGeneratedBy) : nullptr;
205       Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(SourceBlueprint ? SourceBlueprint : InBlueprint, VarName, nullptr, TEXT("tooltip"), ResultTooltip)
210 Возвращает ResultTooltip
```

<a id="sym-1045104"></a>

## GetSubGraphIcon

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 224 · function

```
void GetSubGraphIcon(FEdGraphSchemaAction_K2Graph const * const ActionIn,UBlueprint const * BlueprintIn,FSlateBrush const * & IconOut,FSlateColor & ColorOut,FText & ToolTipOut)
```

AST · строки 224–381

```
226 Вызывает check(BlueprintIn)
228 Выбор ветви — switch (ActionIn->GraphType)
230   Ветка EEdGraphSchemaAction_K2Graph::Graph
232     Если (ActionIn->EdGraph)
234       Записывает в IconOut значение FBlueprintEditor::GetGlyphForGraph(ActionIn->EdGraph)
236     Иначе
238       Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_16x"))
241     Записывает в ToolTipOut значение LOCTEXT("EventGraph_ToolTip", "Event Graph")
243     Выходит из ближайшего цикла или switch — break;
244   Ветка EEdGraphSchemaAction_K2Graph::Subgraph
246     Если (Cast<UAnimationStateMachineGraph>(ActionIn->EdGraph))
248       Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.StateMachine_16x") )
249       Записывает в ToolTipOut значение LOCTEXT("AnimationStateMachineGraph_ToolTip", "Animation State Machine")
251     Иначе
251       Если (Cast<UAnimationStateGraph>(ActionIn->EdGraph))
253         Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.State_16x") )
254         Записывает в ToolTipOut значение LOCTEXT("AnimationState_ToolTip", "Animation State")
256       Иначе
256         Если (Cast<UAnimationTransitionGraph>(ActionIn->EdGraph))
258           Объявляет — UAnimStateConduitNode* EdGraphOuter = Cast<UAnimStateConduitNode>(ActionIn->EdGraph->GetOuter());
259           Если (EdGraphOuter)
261             Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.Conduit_16x"))
262             Записывает в ToolTipOut значение LOCTEXT("ConduitGraph_ToolTip", "Conduit")
264           Иначе
266             Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.Rule_16x"))
267             Записывает в ToolTipOut значение LOCTEXT("AnimationTransitionGraph_ToolTip", "Animation Transition Rule")
270         Иначе
270           Если (Cast<UBlendSpaceGraph>(ActionIn->EdGraph))
272             Записывает в IconOut значение FAppStyle::GetBrush(TEXT("BlendSpace.Graph") )
273             Записывает в ToolTipOut значение LOCTEXT("BlendSpace_ToolTip", "BlendSpace")
275           Иначе
275             Если (Cast<UAnimationBlendSpaceSampleGraph>(ActionIn->EdGraph))
277               Записывает в IconOut значение FAppStyle::GetBrush(TEXT("BlendSpace.SampleGraph") )
278               Записывает в ToolTipOut значение LOCTEXT("BlendSpaceSample_ToolTip", "BlendSpace Sample")
280             Иначе
280               Если (Cast<UAnimationCustomTransitionGraph>(ActionIn->EdGraph))
282                 Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.SubGraph_16x"))
283                 Записывает в ToolTipOut значение LOCTEXT("CustomBlendGraph_ToolTip", "Custom Blend")
285               Иначе
287                 Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.SubGraph_16x") )
288                 Записывает в ToolTipOut значение LOCTEXT("EventSubgraph_ToolTip", "Event Subgraph")
291     Выходит из ближайшего цикла или switch — break;
292   Ветка EEdGraphSchemaAction_K2Graph::Macro
294     Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.Macro_16x"))
295     Если ( ActionIn->EdGraph == nullptr )
297       Записывает в ToolTipOut значение LOCTEXT("PotentialOverride_Tooltip", "Potential Override")
299     Иначе
302       Операция — ;
303       Если (UFunction* OverrideFunc = FindUField<UFunction>(BlueprintIn->ParentClass, ActionIn->FuncName))
305         Записывает в ToolTipOut значение LOCTEXT("Override_Tooltip", "Override")
307       Иначе
309         Записывает в ToolTipOut значение LOCTEXT("Macro_Tooltip", "Macro")
313     Выходит из ближайшего цикла или switch — break;
314   Ветка EEdGraphSchemaAction_K2Graph::Interface
316     Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.InterfaceFunction_16x"))
318     Объявляет — FFormatNamedArguments Args;
319     Вызывает Args.Add(TEXT("InterfaceName"), FText::FromName(ActionIn->FuncName))
320     Записывает в ToolTipOut значение FText::Format(LOCTEXT("FunctionFromInterface_Tooltip", "Function (from Interface '{InterfaceName}')"), Args)
321     Если (UFunction* OverrideFunc = FindUField<UFunction>(BlueprintIn->SkeletonGeneratedClass, ActionIn->FuncName))
323       Если (UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(OverrideFunc))
325         Записывает в ToolTipOut значение FText::Format(LOCTEXT("EventFromInterface_Tooltip", "Event (from Interface '{InterfaceName}')"), Args)
326         Записывает в ColorOut значение FLinearColor::Yellow
329     Если (const UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(BlueprintIn))
331       Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(AnimBlueprint->GetAnimBlueprintGeneratedClass());
332       Если (const FAnimBlueprintFunction* Function = IAnimClassInterface::FindAnimBlueprintFunction(AnimClassInterface, ActionIn->FuncName))
334         Если (Function->bImplemented)
336           Записывает в ToolTipOut значение FText::Format(LOCTEXT("FunctionFromInterfaceImplemented_Tooltip", "Function (from Interface '{InterfaceName}') with implementation"), Args)
337           Записывает в ColorOut значение FLinearColor(0.0f, 1.0f, 1.0f)
342     Выходит из ближайшего цикла или switch — break;
343   Ветка EEdGraphSchemaAction_K2Graph::Function
345     Если (ActionIn->EdGraph == nullptr)
347       Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.PotentialOverrideFunction_16x"))
348       Записывает в ToolTipOut значение LOCTEXT("PotentialOverride_Tooltip", "Potential Override")
350     Иначе
352       Если (ActionIn->EdGraph->IsA(UAnimationGraph::StaticClass()))
354         Записывает в IconOut значение FAppStyle::GetBrush(TEXT("GraphEditor.Animation_16x"))
356       Иначе
356         Если (UFunction* OverrideFunc = FindUField<UFunction>(BlueprintIn->ParentClass, ActionIn->FuncName))
358           Объявляет — const bool bIsPureFunction = OverrideFunc && OverrideFunc->HasAnyFunctionFlags(FUNC_BlueprintPure);
359           Записывает в IconOut значение FAppStyle::GetBrush(bIsPureFunction ? TEXT("GraphEditor.OverridePureFunction_16x") : TEXT("GraphEditor.OverrideFunction_16x"))
360           Записывает в ToolTipOut значение LOCTEXT("Override_Tooltip", "Override")
362         Иначе
364           Объявляет — UFunction* Function = FindUField<UFunction>(BlueprintIn->SkeletonGeneratedClass, ActionIn->FuncName);
365           Объявляет — const bool bIsPureFunction = Function && Function->HasAnyFunctionFlags(FUNC_BlueprintPure);
367           Записывает в IconOut значение FAppStyle::GetBrush(bIsPureFunction ? TEXT("GraphEditor.PureFunction_16x") : TEXT("GraphEditor.Function_16x"))
368           Если (ActionIn->EdGraph->IsA(UAnimationGraph::StaticClass()))
370             Записывает в ToolTipOut значение LOCTEXT("AnimationGraph_Tooltip", "Animation Graph")
372           Иначе
374             Записывает в ToolTipOut значение LOCTEXT("Function_Tooltip", "Function")
379     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1045105"></a>

## GetPaletteItemIcon

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 394 · function

```
void GetPaletteItemIcon(TSharedPtr<FEdGraphSchemaAction> ActionIn,UBlueprint const * BlueprintIn,FSlateBrush const * & BrushOut,FSlateColor & ColorOut,FText & ToolTipOut,FString & DocLinkOut,FString & DocExcerptOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

AST · строки 394–500

```
397 Записывает в ToolTipOut значение ActionIn->GetTooltipDescription().IsEmpty() ? ActionIn->GetMenuDescription() : ActionIn->GetTooltipDescription()
399 Если (ActionIn->GetTypeId() == FBlueprintActionMenuItem::StaticGetTypeId())
401   Объявляет — FBlueprintActionMenuItem* NodeSpawnerAction = (FBlueprintActionMenuItem*)ActionIn.Get();
402   Записывает в BrushOut значение NodeSpawnerAction->GetMenuIcon(ColorOut)
404   Объявляет — TSubclassOf<UEdGraphNode> VarNodeClass = NodeSpawnerAction->GetRawAction()->NodeClass;
406   Если (*VarNodeClass && VarNodeClass->IsChildOf(UK2Node_Variable::StaticClass()))
408     Объявляет — const UK2Node_Variable* TemplateNode = Cast<UK2Node_Variable>(NodeSpawnerAction->GetRawAction()->GetTemplateNode());
409     Объявляет — FProperty* Property = TemplateNode->GetPropertyForVariable();
410     Записывает в BrushOut значение FBlueprintEditor::GetVarIconAndColorFromProperty(Property, ColorOut, SecondaryBrushOut, SecondaryColorOut)
413 Иначе
413   Если (ActionIn->GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
415     Объявляет — FBlueprintDragDropMenuItem* DragDropAction = (FBlueprintDragDropMenuItem*)ActionIn.Get();
416     Записывает в BrushOut значение DragDropAction->GetMenuIcon(ColorOut)
419   Иначе
419     Если (UK2Node const* const NodeTemplate = FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(ActionIn))
422       Объявляет — FText NodeToolTipText = NodeTemplate->GetTooltipText();
423       Если (!NodeToolTipText.IsEmpty())
425         Записывает в ToolTipOut значение NodeToolTipText
429       Объявляет — FLinearColor IconLinearColor = FLinearColor::White;
430       Записывает в BrushOut значение NodeTemplate->GetIconAndTint(IconLinearColor).GetOptionalIcon()
431       Записывает в ColorOut значение IconLinearColor
434     Иначе
434       Если (ActionIn->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
436         Объявляет — FEdGraphSchemaAction_K2Graph const* GraphAction = (FEdGraphSchemaAction_K2Graph const*)ActionIn.Get();
437         Вызывает GetSubGraphIcon(GraphAction, BlueprintIn, BrushOut, ColorOut, ToolTipOut)
439       Иначе
439         Если (ActionIn->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
441           Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)ActionIn.Get();
443           Записывает в BrushOut значение FAppStyle::GetBrush(TEXT("GraphEditor.Delegate_16x"))
444           Объявляет — FFormatNamedArguments Args;
445           Вызывает Args.Add(TEXT("EventDispatcherName"), FText::FromName(DelegateAction->GetDelegateName()))
446           Записывает в ToolTipOut значение FText::Format(LOCTEXT("Delegate_Tooltip", "Event Dispatcher '{EventDispatcherName}'"), Args)
448         Иначе
448           Если (ActionIn->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
450             Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)ActionIn.Get();
452             Объявляет — UClass* VarClass = VarAction->GetVariableClass();
453             Записывает в BrushOut значение FBlueprintEditor::GetVarIconAndColor(VarClass, VarAction->GetVariableName(), ColorOut, SecondaryBrushOut, SecondaryColorOut)
454             Записывает в ToolTipOut значение FText::FromString(GetVarType(VarClass, VarAction->GetVariableName(), true, true))
456             Записывает в DocLinkOut значение TEXT("Shared/Editor/Blueprint/VariableTypes")
457             Записывает в DocExcerptOut значение GetVarType(VarClass, VarAction->GetVariableName(), false, false)
459           Иначе
459             Если (ActionIn->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
461               Объявляет — FEdGraphSchemaAction_K2LocalVar* LocalVarAction = (FEdGraphSchemaAction_K2LocalVar*)ActionIn.Get();
463               Объявляет — UStruct* VarScope = CastChecked<UStruct>(LocalVarAction->GetVariableScope());
464               Записывает в BrushOut значение FBlueprintEditor::GetVarIconAndColor(VarScope, LocalVarAction->GetVariableName(), ColorOut, SecondaryBrushOut, SecondaryColorOut)
465               Записывает в ToolTipOut значение FText::FromString(GetVarType(VarScope, LocalVarAction->GetVariableName(), true))
467               Записывает в DocLinkOut значение TEXT("Shared/Editor/Blueprint/VariableTypes")
468               Записывает в DocExcerptOut значение GetVarType(VarScope, LocalVarAction->GetVariableName(), false)
470             Иначе
470               Если (ActionIn->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
472                 Объявляет — FEdGraphSchemaAction_BlueprintVariableBase* BPVarAction = (FEdGraphSchemaAction_BlueprintVariableBase*)(ActionIn.Get());
473                 Объявляет — const FEdGraphPinType PinType = BPVarAction->GetPinType();
475                 Записывает в BrushOut значение FBlueprintEditor::GetVarIconAndColorFromPinType(PinType, ColorOut, SecondaryBrushOut, SecondaryColorOut)
476                 Записывает в ToolTipOut значение FText::FromString(UEdGraphSchema_K2::TypeToText(PinType).ToString())
478                 Записывает в DocLinkOut значение TEXT("Shared/Editor/Blueprint/VariableTypes")
479                 Записывает в DocExcerptOut значение UEdGraphSchema_K2::TypeToText(PinType).ToString()
481               Иначе
481                 Если (ActionIn->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
483                   Записывает в BrushOut значение FAppStyle::GetBrush(TEXT("GraphEditor.EnumGlyph"))
484                   Записывает в ToolTipOut значение LOCTEXT("Enum_Tooltip", "Enum Asset")
486                 Иначе
486                   Если (ActionIn->GetTypeId() == FEdGraphSchemaAction_K2Struct::StaticGetTypeId())
488                     Записывает в BrushOut значение FAppStyle::GetBrush(TEXT("GraphEditor.StructGlyph"))
489                     Записывает в ToolTipOut значение LOCTEXT("Struct_Tooltip", "Struct Asset")
491                   Иначе
493                     Записывает в BrushOut значение ActionIn->GetPaletteIcon()
494                     Объявляет — const FText ActionToolTip = ActionIn->GetPaletteToolTip();
495                     Если (!ActionToolTip.IsEmpty())
497                       Записывает в ToolTipOut значение ActionToolTip
```

<a id="sym-1045106"></a>

## ConstructToolTipWithActionPath

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 510 · function

```
TSharedRef<IToolTip> ConstructToolTipWithActionPath(TSharedPtr<FEdGraphSchemaAction> ActionIn,TSharedPtr<IToolTip> OldToolTip)
```

AST · строки 510–550

```
512 Объявляет — TSharedRef<IToolTip> NewToolTip = OldToolTip.ToSharedRef();
513 Если (!ActionIn)
515   Возвращает NewToolTip
518 Объявляет — FFavoritedBlueprintPaletteItem ActionItem(*ActionIn);
519 Если (ActionItem.IsValid())
521   Объявляет — static FTextBlockStyle PathStyle = FTextBlockStyle() .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .SetColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f));
525   Записывает в NewToolTip значение SNew(SToolTip) // Emulate text-only tool-tip styling that SToolTip uses when no custom content is supplied. We want node tool-tips to // be styled just like text-only tool-tips .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) .TextMargin(FMargin(11.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ OldToolTip->GetContentWidget() ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "Documentation.SDocumentationTooltip") .Text(FText::FromString(ActionItem.ToString())) //.TextStyle(&PathStyle) ] ]
549 Возвращает NewToolTip
```

<a id="sym-1045107"></a>

## FBlueprintPaletteItemRenameUtils::VerifyNewAssetName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 560 · function

```
bool FBlueprintPaletteItemRenameUtils::VerifyNewAssetName(UObject * Object,const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 560–598

```
562 Если (!Object)
564   Возвращает false
567 Если (Object->GetName() == InNewText.ToString())
569   Возвращает true
572 Объявляет — TArray<FAssetData> AssetData;
573 Объявляет — FAssetRegistryModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
574 Вызывает AssetToolsModule.Get().GetAssetsByPath(FName(*FPaths::GetPath(Object->GetOutermost()->GetPathName())), AssetData)
576 Если (!FFileHelper::IsFilenameValidForSaving(InNewText.ToString(), OutErrorMessage) || !FName(*InNewText.ToString()).IsValidObjectName( OutErrorMessage ))
578   Возвращает false
580 Иначе
580   Если ( InNewText.ToString().Len() >= NAME_SIZE )
582     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFailed_NameTooLong", "Names must have fewer than {0} characters!"), NAME_SIZE)
584   Иначе
587     Перебор — for ( const FAssetData& AssetInfo : AssetData)
589       Если (AssetInfo.AssetName.ToString() == InNewText.ToString())
591         Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_AlreadyInUse", "Asset name already in use!")
592         Возвращает false
597 Возвращает true
```

<a id="sym-1045108"></a>

## FBlueprintPaletteItemRenameUtils::CommitNewAssetName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 600 · function

```
void FBlueprintPaletteItemRenameUtils::CommitNewAssetName(UObject * Object,FBlueprintEditor * BlueprintEditor,const FText & NewText)
```

AST · строки 600–620

```
602 Если (Object && BlueprintEditor)
604   Если (Object->GetName() != NewText.ToString())
606     Объявляет — TArray<FAssetRenameData> AssetsAndNames;
607     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(Object->GetOutermost()->GetName());
608     Операция — new(AssetsAndNames) FAssetRenameData(Object, PackagePath, NewText.ToString())
610     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
611     Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames)
614   Объявляет — TSharedPtr<SMyBlueprint> MyBlueprint = BlueprintEditor->GetMyBlueprintWidget();
615   Если (MyBlueprint.IsValid())
617     Вызывает MyBlueprint->SelectItemByName(FName(*Object->GetPathName()))
```

<a id="sym-1045109"></a>

## FBlueprintPaletteItemRenameUtils::VerifyNewEnumName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 632 · function

```
bool FBlueprintPaletteItemRenameUtils::VerifyNewEnumName(const FText & InNewText,FText & OutErrorMessage,TWeakPtr<FEdGraphSchemaAction> ActionPtr)
```

AST · строки 632–640

```
635 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
637 Объявляет — FEdGraphSchemaAction_K2Enum* EnumAction = (FEdGraphSchemaAction_K2Enum*)ActionPtr.Pin().Get();
639 Возвращает VerifyNewAssetName(EnumAction ? EnumAction->Enum : nullptr, InNewText, OutErrorMessage)
```

<a id="sym-1045110"></a>

## FBlueprintPaletteItemRenameUtils::CommitNewEnumName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 651 · function

```
void FBlueprintPaletteItemRenameUtils::CommitNewEnumName(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FEdGraphSchemaAction> ActionPtr,TWeakPtr<FBlueprintEditor> BlueprintEditorPtr)
```

AST · строки 651–671

```
654 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
656 Объявляет — FEdGraphSchemaAction_K2Enum* EnumAction = (FEdGraphSchemaAction_K2Enum*)ActionPtr.Pin().Get();
658 Если (EnumAction->Enum->GetName() != NewText.ToString())
660   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
661   Объявляет — TArray<FAssetRenameData> AssetsAndNames;
662   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(EnumAction->Enum->GetOutermost()->GetName());
663   Операция — new(AssetsAndNames) FAssetRenameData(EnumAction->Enum, PackagePath, NewText.ToString())
665   Вызывает BlueprintEditorPtr.Pin()->GetMyBlueprintWidget()->SelectItemByName(FName("ConstructionScript"))
667   Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames)
670 Вызывает BlueprintEditorPtr.Pin()->GetMyBlueprintWidget()->SelectItemByName(FName(*EnumAction->Enum->GetPathName()))
```

<a id="sym-1045111"></a>

## FBlueprintPaletteItemRenameUtils::VerifyNewStructName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 682 · function

```
bool FBlueprintPaletteItemRenameUtils::VerifyNewStructName(const FText & InNewText,FText & OutErrorMessage,TWeakPtr<FEdGraphSchemaAction> ActionPtr)
```

AST · строки 682–690

```
685 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Struct::StaticGetTypeId())
687 Объявляет — FEdGraphSchemaAction_K2Struct* Action = (FEdGraphSchemaAction_K2Struct*)ActionPtr.Pin().Get();
689 Возвращает VerifyNewAssetName(Action ? Action->Struct : nullptr, InNewText, OutErrorMessage)
```

<a id="sym-1045112"></a>

## FBlueprintPaletteItemRenameUtils::VerifyNewEventName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 701 · function

```
bool FBlueprintPaletteItemRenameUtils::VerifyNewEventName(const FText & InNewText,FText & OutErrorMessage,TWeakPtr<FEdGraphSchemaAction> ActionPtr)
```

AST · строки 701–716

```
703 Объявляет — bool bIsNameValid = false;
704 Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_NodeRename", "Cannot rename associated node!")
706 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
707 Объявляет — FEdGraphSchemaAction_K2Event* EventAction = (FEdGraphSchemaAction_K2Event*)ActionPtr.Pin().Get();
709 Объявляет — UK2Node* AssociatedNode = EventAction->NodeTemplate;
710 Если (AssociatedNode && AssociatedNode->GetCanRenameNode())
712   Объявляет — TSharedPtr<INameValidatorInterface> NodeNameValidator = FNameValidatorFactory::MakeValidator(AssociatedNode);
713   Записывает в bIsNameValid значение (NodeNameValidator->IsValid(InNewText.ToString(), true) == EValidatorResult::Ok)
715 Возвращает bIsNameValid
```

<a id="sym-1045113"></a>

## FBlueprintPaletteItemRenameUtils::CommitNewStructName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 727 · function

```
void FBlueprintPaletteItemRenameUtils::CommitNewStructName(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FEdGraphSchemaAction> ActionPtr,TWeakPtr<FBlueprintEditor> BlueprintEditorPtr)
```

AST · строки 727–735

```
730 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Struct::StaticGetTypeId())
732 Объявляет — FEdGraphSchemaAction_K2Struct* Action = (FEdGraphSchemaAction_K2Struct*)ActionPtr.Pin().Get();
734 Вызывает CommitNewAssetName(Action ? Action->Struct : nullptr, BlueprintEditorPtr.Pin().Get(), NewText)
```

<a id="sym-1045114"></a>

## FBlueprintPaletteItemRenameUtils::CommitNewEventName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 745 · function

```
void FBlueprintPaletteItemRenameUtils::CommitNewEventName(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FEdGraphSchemaAction> ActionPtr)
```

AST · строки 745–754

```
747 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
749 Объявляет — FEdGraphSchemaAction_K2Event* EventAction = (FEdGraphSchemaAction_K2Event*)ActionPtr.Pin().Get();
750 Если (EventAction->NodeTemplate)
752   Вызывает EventAction->NodeTemplate->OnRenameNode(NewText.ToString())
```

<a id="sym-1045115"></a>

## FBlueprintPaletteItemRenameUtils::VerifyNewTargetNodeName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 765 · function

```
bool FBlueprintPaletteItemRenameUtils::VerifyNewTargetNodeName(const FText & InNewText,FText & OutErrorMessage,TWeakPtr<FEdGraphSchemaAction> ActionPtr)
```

AST · строки 765–781

```
768 Объявляет — bool bIsNameValid = false;
769 Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_NodeRename", "Cannot rename associated node!")
771 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId())
772 Объявляет — FEdGraphSchemaAction_K2TargetNode* TargetNodeAction = (FEdGraphSchemaAction_K2TargetNode*)ActionPtr.Pin().Get();
774 Объявляет — UK2Node* AssociatedNode = TargetNodeAction->NodeTemplate;
775 Если (AssociatedNode && AssociatedNode->GetCanRenameNode())
777   Объявляет — TSharedPtr<INameValidatorInterface> NodeNameValidator = FNameValidatorFactory::MakeValidator(AssociatedNode);
778   Записывает в bIsNameValid значение (NodeNameValidator->IsValid(InNewText.ToString(), true) == EValidatorResult::Ok)
780 Возвращает bIsNameValid
```

<a id="sym-1045116"></a>

## FBlueprintPaletteItemRenameUtils::CommitNewTargetNodeName

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 791 · function

```
void FBlueprintPaletteItemRenameUtils::CommitNewTargetNodeName(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FEdGraphSchemaAction> ActionPtr)
```

AST · строки 791–800

```
793 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId())
795 Объявляет — FEdGraphSchemaAction_K2TargetNode* TargetNodeAction = (FEdGraphSchemaAction_K2TargetNode*)ActionPtr.Pin().Get();
796 Если (TargetNodeAction->NodeTemplate)
798   Вызывает TargetNodeAction->NodeTemplate->OnRenameNode(NewText.ToString())
```

<a id="sym-1045117"></a>

## SPinTypeSelectorHelper::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 811 · function

```
SPinTypeSelectorHelper::SLATE_BEGIN_ARGS(SPinTypeSelectorHelper)
```

AST · строки 811–811

```
811 Пустое тело функции.
```

<a id="sym-1045118"></a>

## SPinTypeSelectorHelper::SLATE_ATTRIBUTE

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 812 · function

```
SPinTypeSelectorHelper::SLATE_ATTRIBUTE(bool,ReadOnly)
```

Границы Ctags · строки 812–828

```
818 Записывает в BlueprintObj значение InBlueprint
819 Записывает в BlueprintEditorPtr значение InBlueprintEditor
820 Записывает в ActionPtr значение InAction
821 Записывает в VariableProperty значение nullptr
822 Если (ActionPtr.IsValid())
824   Записывает в VariableProperty значение ActionPtr.Pin()->GetProperty()
827 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1045119"></a>

## SPinTypeSelectorHelper::ConstructInternal

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 832 · function

```
void SPinTypeSelectorHelper::ConstructInternal(const FArguments & InArgs)
```

AST · строки 832–873

```
834 Записывает в OnTypeChanged значение InArgs._OnTypeChanged
836 Объявляет — TArray<TSharedPtr<IPinTypeSelectorFilter>> CustomPinTypeFilters;
837 Если (BlueprintEditorPtr.IsValid())
839   Вызывает BlueprintEditorPtr.Pin()->GetPinTypeSelectorFilters(CustomPinTypeFilters)
842 Объявляет — const UEdGraphSchema* Schema = GetDefault<UEdGraphSchema_K2>();
843 Если (BlueprintEditorPtr.IsValid())
845   Если (BlueprintEditorPtr.Pin()->GetFocusedGraph())
847     Записывает в Schema значение BlueprintEditorPtr.Pin()->GetFocusedGraph()->GetSchema()
849   Иначе
851     Записывает в Schema значение BlueprintEditorPtr.Pin()->GetDefaultSchema().GetDefaultObject()
855 Объявляет — const bool bIsDelegate = ActionPtr.IsValid() && ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId();
858 Если (!bIsDelegate)
860   Операция — this->ChildSlot [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(GetDefault<UEdGraphSchema_K2>(), &UEdGraphSchema_K2::GetVariableTypeTree)) .ReadOnly(InArgs._ReadOnly) .Schema(Schema) .SchemaAction(ActionPtr) .TargetPinType(this, &SPinTypeSelectorHelper::OnGetVarType) .OnPinTypeChanged(this, &SPinTypeSelectorHelper::OnVarTypeChanged) .TypeTreeFilter(ETypeTreeFilter::None) .SelectorType(BlueprintEditorPtr.IsValid() ? SPinTypeSelector::ESelectorType::Partial : SPinTypeSelector::ESelectorType::None) .CustomFilters(CustomPinTypeFilters) ]
```

<a id="sym-1045120"></a>

## SPinTypeSelectorHelper::OnGetVarType

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 875 · function

```
FEdGraphPinType SPinTypeSelectorHelper::OnGetVarType() const
```

AST · строки 875–889

```
877 Если (FProperty* VarProp = const_cast<FProperty*>(VariableProperty.Get()))
879   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
880   Объявляет — FEdGraphPinType Type;
881   Вызывает K2Schema->ConvertPropertyToPinType(VarProp, Type)
882   Возвращает Type
884 Иначе
884   Если (ActionPtr.IsValid())
886     Возвращает ActionPtr.Pin()->GetPinType()
888 Возвращает FEdGraphPinType()
```

<a id="sym-1045121"></a>

## SPinTypeSelectorHelper::OnVarTypeChanged

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 891 · function

```
void SPinTypeSelectorHelper::OnVarTypeChanged(const FEdGraphPinType & InNewPinType)
```

AST · строки 891–944

```
893 Если (FBlueprintEditorUtils::IsPinTypeValid(InNewPinType))
895   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
897   Если (FProperty* VarProp = VariableProperty.Get())
899     Объявляет — FName VarName = VarProp->GetFName();
901     Если (VarName != NAME_None)
903       Если (BlueprintEditor.IsValid())
906         Записывает в BlueprintEditor->GetMyBlueprintWidget()->GetLastPinTypeUsed() значение InNewPinType
909       Если (UFunction* LocalVariableScope = VarProp->GetOwner<UFunction>())
911         Вызывает FBlueprintEditorUtils::ChangeLocalVariableType(BlueprintObj, LocalVariableScope, VarName, InNewPinType)
913       Иначе
915         Вызывает FBlueprintEditorUtils::ChangeMemberVariableType(BlueprintObj, VarName, InNewPinType)
919   Иначе
919     Если (ActionPtr.IsValid())
921       Если (BlueprintEditor.IsValid())
924         Записывает в BlueprintEditor->GetMyBlueprintWidget()->GetLastPinTypeUsed() значение InNewPinType
927       Вызывает ActionPtr.Pin()->ChangeVariableType(InNewPinType)
931   Объявляет — const UObject* PinSubCategoryObject = InNewPinType.PinSubCategoryObject.Get();
932   Если (PinSubCategoryObject && BlueprintEditor.IsValid())
934     Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
935     Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(PinSubCategoryObject, Params.NamespacesToImport)
936     Вызывает BlueprintEditor->ImportNamespaceEx(Params)
940 Если (OnTypeChanged.IsBound())
942   Вызывает OnTypeChanged.Execute(InNewPinType)
```

<a id="sym-1045122"></a>

## SPaletteItemVisibilityToggle::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 970 · function

```
SPaletteItemVisibilityToggle::SLATE_BEGIN_ARGS(SPaletteItemVisibilityToggle)
```

AST · строки 970–970

```
970 Пустое тело функции.
```

<a id="sym-1045123"></a>

## SPaletteItemVisibilityToggle::SLATE_END_ARGS

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 971 · function

```
SPaletteItemVisibilityToggle::SLATE_END_ARGS()
```

Границы Ctags · строки 971–1020

```
983 Записывает в ActionPtr значение ActionPtrIn
984 Записывает в BlueprintEditorPtr значение InBlueprintEditor
985 Записывает в BlueprintObj значение InBlueprint
986 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtrIn.Pin();
988 Объявляет — bool bShouldHaveAVisibilityToggle = false;
989 Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
991   Объявляет — FProperty* VariableProp = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(PaletteAction)->GetProperty();
992   Объявляет — FObjectProperty* VariableObjProp = CastField<FObjectProperty>(VariableProp);
994   Объявляет — UStruct* VarSourceScope = (VariableProp ? CastChecked<UStruct>(VariableProp->GetOwner<UObject>()) : nullptr);
995   Объявляет — const bool bIsBlueprintVariable = (VarSourceScope == BlueprintObj->SkeletonGeneratedClass);
996   Объявляет — const bool bIsComponentVar = (VariableObjProp && VariableObjProp->PropertyClass && VariableObjProp->PropertyClass->IsChildOf(UActorComponent::StaticClass()));
997   Записывает в bShouldHaveAVisibilityToggle значение bIsBlueprintVariable && (!bIsComponentVar || FBlueprintEditorUtils::IsVariableCreatedByBlueprint(BlueprintObj, VariableObjProp))
1000 Операция — this->ChildSlot [ SNew(SBorder) .Padding(0.0f) .BorderImage(FStyleDefaults::GetNoBrush()) .Visibility(bShouldHaveAVisibilityToggle ? EVisibility::Visible : EVisibility::Collapsed) //.ForegroundColor(this, &SPaletteItemVisibilityToggle::GetVisibilityToggleColor) [ SNew(SCheckBox) .ToolTipText(this, &SPaletteItemVisibilityToggle::GetVisibilityToggleToolTip) .OnCheckStateChanged(this, &SPaletteItemVisibilityToggle::OnVisibilityToggleFlipped) .IsChecked(this, &SPaletteItemVisibilityToggle::GetVisibilityToggleState) .Style(FAppStyle::Get(), "TransparentCheckBox") [ SNew(SImage) .Image(this, &SPaletteItemVisibilityToggle::GetVisibilityIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1045124"></a>

## SPaletteItemVisibilityToggle::GetVisibilityToggleState

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1029 · function

```
ECheckBoxState SPaletteItemVisibilityToggle::GetVisibilityToggleState() const
```

AST · строки 1029–1042

```
1031 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtr.Pin();
1032 Если ( PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId() )
1034   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Var> VarAction = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(PaletteAction);
1035   Если (FProperty* VariableProperty = VarAction->GetProperty())
1037     Возвращает VariableProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
1041 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1045125"></a>

## SPaletteItemVisibilityToggle::OnVisibilityToggleFlipped

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1051 · function

```
void SPaletteItemVisibilityToggle::OnVisibilityToggleFlipped(ECheckBoxState InNewState)
```

AST · строки 1051–1068

```
1053 Если ( !BlueprintEditorPtr.IsValid() )
1055   Завершает вызов без значения
1058 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtr.Pin();
1059 Если ( PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId() )
1061   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Var> VarAction = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(PaletteAction);
1064   Объявляет — const bool bVariableIsExposed = ( InNewState == ECheckBoxState::Checked );
1066   Вызывает FBlueprintEditorUtils::SetBlueprintOnlyEditableFlag(BlueprintObj, VarAction->GetVariableName(), !bVariableIsExposed)
```

<a id="sym-1045126"></a>

## SPaletteItemVisibilityToggle::GetVisibilityIcon

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1076 · function

```
const FSlateBrush * SPaletteItemVisibilityToggle::GetVisibilityIcon() const
```

AST · строки 1076–1081

```
1078 Возвращает GetVisibilityToggleState() == ECheckBoxState::Checked ? FAppStyle::GetBrush( "Kismet.VariableList.ExposeForInstance" ) : FAppStyle::GetBrush( "Kismet.VariableList.HideForInstance" )
```

<a id="sym-1045127"></a>

## SPaletteItemVisibilityToggle::GetVisibilityToggleColor

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1090 · function

```
FSlateColor SPaletteItemVisibilityToggle::GetVisibilityToggleColor() const
```

AST · строки 1090–1114

```
1092 Если ( GetVisibilityToggleState() != ECheckBoxState::Checked )
1094   Возвращает FSlateColor::UseForeground()
1096 Иначе
1098   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Var> VarAction = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(ActionPtr.Pin());
1100   Объявляет — FString Result;
1101   Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(BlueprintObj, VarAction->GetVariableName(), nullptr, TEXT("tooltip"), Result)
1103   Если ( !Result.IsEmpty() )
1105     Объявляет — static const FName TooltipExistsColor("Colors.AccentGreen");
1106     Возвращает FAppStyle::Get().GetSlateColor(TooltipExistsColor)
1108   Иначе
1110     Объявляет — static const FName TooltipDoesntExistColor("Colors.AccentYellow");
1111     Возвращает FAppStyle::Get().GetSlateColor(TooltipDoesntExistColor)
```

<a id="sym-1045128"></a>

## SPaletteItemVisibilityToggle::GetVisibilityToggleToolTip

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1123 · function

```
FText SPaletteItemVisibilityToggle::GetVisibilityToggleToolTip() const
```

AST · строки 1123–1135

```
1125 Объявляет — FText ToolTipText = FText::GetEmpty();
1126 Если ( GetVisibilityToggleState() != ECheckBoxState::Checked )
1128   Записывает в ToolTipText значение LOCTEXT("VariablePrivacy_not_public_Tooltip", "Variable is not public and will not be editable on an instance of this Blueprint.")
1130 Иначе
1132   Записывает в ToolTipText значение LOCTEXT("VariablePrivacy_is_public_Tooltip", "Variable is public and is editable on each instance of this Blueprint.")
1134 Возвращает ToolTipText
```

<a id="sym-1045129"></a>

## SBlueprintPaletteItem::Construct

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1154 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBlueprintPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 1154–1157

```
1156 Вызывает Construct(InArgs, InCreateData, InBlueprintEditor.Pin()->GetBlueprintObj(), InBlueprintEditor)
```

<a id="sym-1045130"></a>

## SBlueprintPaletteItem::Construct

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1159 · function

```
void SBlueprintPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,UBlueprint * InBlueprint)
```

AST · строки 1159–1162

```
1161 Вызывает Construct( InArgs, InCreateData, InBlueprint, TWeakPtr<FBlueprintEditor>() )
```

<a id="sym-1045131"></a>

## SBlueprintPaletteItem::Construct

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1164 · function

```
void SBlueprintPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,UBlueprint * InBlueprint,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 1164–1518

```
1166 Вызывает check(InCreateData->Action.IsValid())
1167 Вызывает check(InBlueprint)
1169 Записывает в Blueprint значение InBlueprint
1171 Записывает в bShowClassInTooltip значение InArgs._ShowClassInTooltip
1173 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
1174 Записывает в ActionPtr значение InCreateData->Action
1175 Записывает в BlueprintEditorPtr значение InBlueprintEditor
1177 Объявляет — const bool bIsFullyReadOnly = !InBlueprintEditor.IsValid() || InCreateData->bIsReadOnly;
1179 Объявляет — TWeakPtr<FEdGraphSchemaAction> WeakGraphAction = GraphAction;
1180 Объявляет — auto IsReadOnlyLambda = [WeakGraphAction, InBlueprintEditor, bIsFullyReadOnly]() { if(WeakGraphAction.IsValid() && InBlueprintEditor.IsValid()) { return bIsFullyReadOnly || FBlueprintEditorUtils::IsPaletteActionReadOnly(WeakGraphAction.Pin(), InBlueprintEditor.Pin()); } return bIsFullyReadOnly; };
1192 Объявляет — auto IsEditingEnabledLambda = [InBlueprintEditor]() { if(InBlueprintEditor.IsValid()) { return InBlueprintEditor.Pin()->InEditingMode(); } return true; };
1202 Объявляет — TAttribute<bool> bIsReadOnly = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsReadOnlyLambda));
1203 Объявляет — TAttribute<bool> bIsEditingEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(IsEditingEnabledLambda));
1206 Объявляет — FSlateBrush const* IconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
1207 Объявляет — FSlateBrush const* SecondaryBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
1208 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
1209 Объявляет — FSlateColor SecondaryIconColor = FSlateColor::UseForeground();
1210 Объявляет — FText IconToolTip = GraphAction->GetTooltipDescription();
1211 Объявляет — FString IconDocLink, IconDocExcerpt;
1212 Вызывает GetPaletteItemIcon(GraphAction, Blueprint, IconBrush, IconColor, IconToolTip, IconDocLink, IconDocExcerpt, SecondaryBrush, SecondaryIconColor)
1213 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget(IconToolTip, IconBrush, IconColor, IconDocLink, IconDocExcerpt, SecondaryBrush, SecondaryIconColor);
1214 Вызывает IconWidget->SetEnabled(bIsEditingEnabled)
1216 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1219 Операция — enum class EAccessSpecifier : uint8 { None = 0, Private = 1, Protected = 2, Public = 3 }
1228 Объявляет — const bool bShouldCheckForAccessSpec = Settings->bShowAccessSpecifier;
1230 Объявляет — EAccessSpecifier ActionAccessSpecifier = EAccessSpecifier::None;
1233 Объявляет — FTutorialMetaData TagMeta("PaletteItem");
1234 Если ( ActionPtr.IsValid() )
1236   Записывает в TagMeta.Tag значение *FString::Printf(TEXT("PaletteItem,%s,%d"), *GraphAction->GetMenuDescription().ToString(), GraphAction->GetSectionID())
1237   Записывает в TagMeta.FriendlyName значение GraphAction->GetMenuDescription().ToString()
1240 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, bIsReadOnly );
1243 Объявляет — auto GenerateVariableSettings = [&](TSharedPtr<FEdGraphSchemaAction_BlueprintVariableBase> Action) { FProperty* VariableProp = nullptr; if (Action.IsValid()) { VariableProp = Action->GetProperty(); } if (VariableProp) { if (bShouldCheckForAccessSpec) { if (VariableProp->GetBoolMetaData(FBlueprintMetadata::MD_Private)) { ActionAccessSpecifier = EAccessSpecifier::Private; } else if (VariableProp->GetBoolMetaData(FBlueprintMetadata::MD_Protected)) { ActionAccessSpecifier = EAccessSpecifier::Protected; } else { ActionAccessSpecifier = EAccessSpecifier::Public; } } if (FBlueprintEditorUtils::IsVariableCreatedByBlueprint(Blueprint, VariableProp) || VariableProp->GetOwner<UFunction>()) { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); IconWidget = SNew(SPinTypeSelectorHelper, Action, Blueprint, BlueprintEditorPtr) .IsEnabled(bIsEditingEnabled) .ReadOnly_Lambda([this]() {return !IsHovered(); }); } } };
1279 Если (GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
1281   Вызывает GenerateVariableSettings(StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(GraphAction))
1283 Иначе
1283   Если (GraphAction->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
1285     Вызывает GenerateVariableSettings(StaticCastSharedPtr<FEdGraphSchemaAction_K2LocalVar>(GraphAction))
1287   Иначе
1287     Если (GraphAction->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
1289       Записывает в ActionAccessSpecifier значение EAccessSpecifier::Private
1290       Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1291       Записывает в IconWidget значение SNew(SPinTypeSelectorHelper, StaticCastSharedPtr<FEdGraphSchemaAction_BlueprintVariableBase>(GraphAction), Blueprint, BlueprintEditorPtr) .IsEnabled(bIsEditingEnabled) .ReadOnly_Lambda([this]() {return !IsHovered(); }) .OnTypeChanged_Lambda([this](const FEdGraphPinType& NewPinType) { BlueprintEditorPtr.Pin()->GetMyBlueprintWidget()->Refresh(); })
1298     Иначе
1298       Если (bShouldCheckForAccessSpec && GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
1300         Объявляет — UFunction* FunctionToCheck = nullptr;
1302         Если (FEdGraphSchemaAction_K2Graph* FuncGraphAction = (FEdGraphSchemaAction_K2Graph*)(GraphAction.Get()))
1304           Записывает в FunctionToCheck значение FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, FuncGraphAction->FuncName)
1307           Если (!FunctionToCheck)
1309             Вызывает FBlueprintEditorUtils::GetOverrideFunctionClass(Blueprint, FuncGraphAction->FuncName, &FunctionToCheck)
1314         Если (FunctionToCheck)
1316           Если (FunctionToCheck->HasAnyFunctionFlags(FUNC_Protected))
1318             Записывает в ActionAccessSpecifier значение EAccessSpecifier::Protected
1320           Иначе
1320             Если (FunctionToCheck->HasAnyFunctionFlags(FUNC_Private))
1322               Записывает в ActionAccessSpecifier значение EAccessSpecifier::Private
1324             Иначе
1326               Записывает в ActionAccessSpecifier значение EAccessSpecifier::Public
1331 Объявляет — FText AccessModifierText = FText::GetEmpty();
1333 Выбор ветви — switch (ActionAccessSpecifier)
1335   Ветка EAccessSpecifier::Public
1337     Записывает в AccessModifierText значение LOCTEXT("AccessModifierPublic", "public")
1339     Выходит из ближайшего цикла или switch — break;
1340   Ветка EAccessSpecifier::Protected
1342     Записывает в AccessModifierText значение LOCTEXT("AccessModifierProtected", "protected")
1344     Выходит из ближайшего цикла или switch — break;
1345   Ветка EAccessSpecifier::Private
1347     Записывает в AccessModifierText значение LOCTEXT("AccessModifierPrivate", "private")
1349     Выходит из ближайшего цикла или switch — break;
1353 Объявляет — const bool AccessSpecifierEnabled = (ActionAccessSpecifier != EAccessSpecifier::None) && bShouldCheckForAccessSpec;
1356 Объявляет — TSharedRef<SHorizontalBox> ActionBox = SNew(SHorizontalBox) .AddMetaData<FTutorialMetaData>(TagMeta);
1360 Объявляет — auto CreateAccessSpecifierLambda = [&ActionBox, &AccessSpecifierEnabled, &AccessModifierText, &ActionAccessSpecifier]() { ActionBox.Get().AddSlot() .MaxWidth(50.f) .FillWidth(AccessSpecifierEnabled ? 0.4f : 0.0f) .Padding(FMargin(/* horizontal */ AccessSpecifierEnabled ? 6.0f : 0.0f, /* vertical */ 0.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) // Will only display text if we have a modifier level .IsEnabled(AccessSpecifierEnabled) .Text(AccessModifierText) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) // Bold if public .TextStyle(FAppStyle::Get(), ActionAccessSpecifier == EAccessSpecifier::Public ? "BlueprintEditor.AccessModifier.Public" : "BlueprintEditor.AccessModifier.Default") ]; };
1380 Если (GraphAction->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
1384   Если (ActionAccessSpecifier != EAccessSpecifier::None && GraphAction->GetTypeId() != FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
1386     Вызывает CreateAccessSpecifierLambda()
1389   Операция — ActionBox.Get().AddSlot() .FillWidth(0.6f) .VAlign(VAlign_Center) .Padding(3.0f, 0.0f) [ NameSlotWidget ]
1397   Операция — ActionBox.Get().AddSlot() .FillWidth(0.4f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ IconWidget ]
1405   Если (InBlueprint && FBlueprintEditorUtils::ImplementsInterface(InBlueprint, true, UNotifyFieldValueChanged::StaticClass()) && GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
1407     Операция — ActionBox.Get().AddSlot() .AutoWidth() .Padding(FMargin(6.0f, 0.0f, 3.0f, 0.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SPaletteItemVarFieldNotifyToggle, ActionPtr, InBlueprintEditor, InBlueprint) .IsEnabled(bIsEditingEnabled) ]
1418   Операция — ActionBox.Get().AddSlot() .AutoWidth() .Padding(FMargin(6.0f, 0.0f, 3.0f, 0.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SPaletteItemVisibilityToggle, ActionPtr, InBlueprintEditor, InBlueprint) .IsEnabled(bIsEditingEnabled) ]
1429   Если (TSharedPtr<FEdGraphSchemaAction> Action = ActionPtr.Pin())
1431     Если (GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
1433       Если (const FProperty* Property = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(GraphAction)->GetProperty())
1435         Объявляет — bool bIsOptional = false;
1436         Если (FWidgetBlueprintEditorUtils::IsBindWidgetProperty(Property, bIsOptional))
1438           Операция — ActionBox.Get().AddSlot() .AutoWidth() .Padding(FMargin(6.0f, 0.0f, 3.0f, 0.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("MainFrame.AddCodeToProject")) .IsEnabled(!bIsOptional) // make grey to differentiate between optional and required .ToolTipText(bIsOptional ? LOCTEXT("CppBindWidgetOptionalTooltip", "Widget marked with BindWidgetOptional in native.") : LOCTEXT("CppBindWidgetTooltip", "Widget marked with BindWidget in native.")) ]
1456 Иначе
1458   Операция — ActionBox.Get().AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SPaletteItemVisibilityToggle, ActionPtr, InBlueprintEditor, InBlueprint) .IsEnabled(bIsEditingEnabled) ]
1469   Операция — ActionBox.Get().AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ IconWidget ]
1477   Если (ActionAccessSpecifier != EAccessSpecifier::None)
1479     Вызывает CreateAccessSpecifierLambda()
1482   Операция — ActionBox.Get().AddSlot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(/* horizontal */ 3.0f, /* vertical */ 3.0f) [ NameSlotWidget ]
1490   Если (TSharedPtr<FEdGraphSchemaAction> Action = ActionPtr.Pin())
1492     Если (GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
1494       Если (TSharedPtr<FEdGraphSchemaAction_K2Graph> ActionK2Graph = StaticCastSharedPtr<FEdGraphSchemaAction_K2Graph>(Action))
1496         Если (InBlueprint && FBlueprintEditorUtils::ImplementsInterface(InBlueprint, true, UNotifyFieldValueChanged::StaticClass()) && ActionK2Graph->GraphType == EEdGraphSchemaAction_K2Graph::Function)
1498           Операция — ActionBox.Get().AddSlot() .AutoWidth() .Padding(FMargin(6.0f, 0.0f, 3.0f, 0.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SPaletteItemFunctionFieldNotifyToggle, ActionPtr, InBlueprintEditor, InBlueprint) .IsEnabled(bIsEditingEnabled) ]
1514 Операция — ChildSlot [ ActionBox ]
```

<a id="sym-1045132"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90102

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1181 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90102()
```

Лямбда AST · строки 1181–1188

```
1180 Захват лямбды — [WeakGraphAction, InBlueprintEditor, bIsFullyReadOnly]
1182 Если (WeakGraphAction.IsValid() && InBlueprintEditor.IsValid())
1184   Возвращает bIsFullyReadOnly || FBlueprintEditorUtils::IsPaletteActionReadOnly(WeakGraphAction.Pin(), InBlueprintEditor.Pin())
1187 Возвращает bIsFullyReadOnly
```

<a id="sym-1045133"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90202

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1193 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90202()
```

Лямбда AST · строки 1193–1200

```
1192 Захват лямбды — [InBlueprintEditor]
1194 Если (InBlueprintEditor.IsValid())
1196   Возвращает InBlueprintEditor.Pin()->InEditingMode()
1199 Возвращает true
```

<a id="sym-1045134"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90302

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1244 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90302(TSharedPtr<FEdGraphSchemaAction_BlueprintVariableBase> Action)
```

Лямбда AST · строки 1244–1276

```
1243 Захват лямбды — [&]
1245 Объявляет — FProperty* VariableProp = nullptr;
1246 Если (Action.IsValid())
1248   Записывает в VariableProp значение Action->GetProperty()
1250 Если (VariableProp)
1252   Если (bShouldCheckForAccessSpec)
1254     Если (VariableProp->GetBoolMetaData(FBlueprintMetadata::MD_Private))
1256       Записывает в ActionAccessSpecifier значение EAccessSpecifier::Private
1258     Иначе
1258       Если (VariableProp->GetBoolMetaData(FBlueprintMetadata::MD_Protected))
1260         Записывает в ActionAccessSpecifier значение EAccessSpecifier::Protected
1262       Иначе
1264         Записывает в ActionAccessSpecifier значение EAccessSpecifier::Public
1268   Если (FBlueprintEditorUtils::IsVariableCreatedByBlueprint(Blueprint, VariableProp) || VariableProp->GetOwner<UFunction>())
1270     Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1271     Записывает в IconWidget значение SNew(SPinTypeSelectorHelper, Action, Blueprint, BlueprintEditorPtr) .IsEnabled(bIsEditingEnabled) .ReadOnly_Lambda([this]() {return !IsHovered(); })
```

<a id="sym-1045135"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90302::__anonc53dbcc90402

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1273 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90302::__anonc53dbcc90402()
```

Лямбда AST · строки 1273–1273

```
1273 Захват лямбды — [this]
1273 Возвращает !IsHovered()
```

<a id="sym-1045136"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90502

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1293 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90502()
```

Лямбда AST · строки 1293–1293

```
1293 Захват лямбды — [this]
1293 Возвращает !IsHovered()
```

<a id="sym-1045137"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90602

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1294 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90602(const FEdGraphPinType& NewPinType)
```

Лямбда AST · строки 1294–1294

```
1294 Захват лямбды — [this]
1294 Вызывает BlueprintEditorPtr.Pin()->GetMyBlueprintWidget()->Refresh()
```

<a id="sym-1045138"></a>

## SBlueprintPaletteItem::Construct::__anonc53dbcc90702

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1360 · function

```
SBlueprintPaletteItem::Construct::__anonc53dbcc90702()
```

Лямбда AST · строки 1360–1377

```
1360 Захват лямбды — [&ActionBox, &AccessSpecifierEnabled, &AccessModifierText, &ActionAccessSpecifier]
1362 Операция — ActionBox.Get().AddSlot() .MaxWidth(50.f) .FillWidth(AccessSpecifierEnabled ? 0.4f : 0.0f) .Padding(FMargin(/* horizontal */ AccessSpecifierEnabled ? 6.0f : 0.0f, /* vertical */ 0.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) // Will only display text if we have a modifier level .IsEnabled(AccessSpecifierEnabled) .Text(AccessModifierText) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) // Bold if public .TextStyle(FAppStyle::Get(), ActionAccessSpecifier == EAccessSpecifier::Public ? "BlueprintEditor.AccessModifier.Public" : "BlueprintEditor.AccessModifier.Default") ]
```

<a id="sym-1045139"></a>

## SBlueprintPaletteItem::OnDragEnter

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1522 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBlueprintPaletteItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1522–1528

```
1524 Если (BlueprintEditorPtr.IsValid())
1526   Вызывает SGraphPaletteItem::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1045140"></a>

## SBlueprintPaletteItem::CreateTextSlotWidget

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1535 · function

```
TSharedRef<SWidget> SBlueprintPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnlyIn)
```

AST · строки 1535–1614

```
1537 Объявляет — FName const ActionTypeId = InCreateData->Action->GetTypeId();
1539 Объявляет — FOnVerifyTextChanged OnVerifyTextChanged;
1540 Объявляет — FOnTextCommitted OnTextCommitted;
1543 Если (ActionTypeId == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
1545   Вызывает OnVerifyTextChanged.BindStatic(&FBlueprintPaletteItemRenameUtils::VerifyNewEnumName, ActionPtr)
1546   Вызывает OnTextCommitted.BindStatic(&FBlueprintPaletteItemRenameUtils::CommitNewEnumName, ActionPtr, BlueprintEditorPtr)
1548 Иначе
1548   Если (ActionTypeId == FEdGraphSchemaAction_K2Struct::StaticGetTypeId())
1550     Вызывает OnVerifyTextChanged.BindStatic(&FBlueprintPaletteItemRenameUtils::VerifyNewStructName, ActionPtr )
1551     Вызывает OnTextCommitted.BindStatic(&FBlueprintPaletteItemRenameUtils::CommitNewStructName, ActionPtr, BlueprintEditorPtr)
1553   Иначе
1553     Если (ActionTypeId == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
1555       Вызывает OnVerifyTextChanged.BindStatic(&FBlueprintPaletteItemRenameUtils::VerifyNewEventName, ActionPtr)
1556       Вызывает OnTextCommitted.BindStatic(&FBlueprintPaletteItemRenameUtils::CommitNewEventName, ActionPtr)
1558     Иначе
1558       Если (ActionTypeId == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId())
1560         Вызывает OnVerifyTextChanged.BindStatic(&FBlueprintPaletteItemRenameUtils::VerifyNewTargetNodeName, ActionPtr)
1561         Вызывает OnTextCommitted.BindStatic(&FBlueprintPaletteItemRenameUtils::CommitNewTargetNodeName, ActionPtr)
1563       Иначе
1566         Вызывает OnVerifyTextChanged.BindSP(this, &SBlueprintPaletteItem::OnNameTextVerifyChanged)
1567         Вызывает OnTextCommitted.BindSP(this, &SBlueprintPaletteItem::OnNameTextCommitted)
1571 Если ( InCreateData->bHandleMouseButtonDown )
1573   Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
1576 Объявляет — TSharedPtr<SToolTip> ToolTipWidget = ConstructToolTipWidget();
1578 Объявляет — TSharedPtr<SOverlay> DisplayWidget;
1579 Объявляет — TSharedPtr<SInlineEditableTextBlock> EditableTextElement;
1580 Объявляет — const FInlineEditableTextBlockStyle* Style = ActionTypeId == FEdGraphSchemaAction_Dummy::StaticGetTypeId() ? &FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockHintStyle") : SInlineEditableTextBlock::FArguments()._Style;
1583 Операция — SAssignNew(DisplayWidget, SOverlay) +SOverlay::Slot() [ SAssignNew(EditableTextElement, SInlineEditableTextBlock) .Style(Style) .Text(this, &SBlueprintPaletteItem::GetDisplayText) .HighlightText(InCreateData->HighlightText) .ToolTip(ToolTipWidget) .OnVerifyTextChanged(OnVerifyTextChanged) .OnTextCommitted(OnTextCommitted) .IsSelected(InCreateData->IsRowSelectedDelegate) .IsReadOnly(bIsReadOnlyIn) ]
1596 Записывает в InlineRenameWidget значение EditableTextElement.ToSharedRef()
1598 Вызывает InCreateData->OnRenameRequest->BindSP(InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
1600 Если (GetDefault<UBlueprintEditorSettings>()->bShowActionMenuItemSignatures && ActionPtr.IsValid())
1602   Вызывает check(InlineRenameWidget.IsValid())
1603   Объявляет — TSharedPtr<IToolTip> ExistingToolTip = InlineRenameWidget->GetToolTip();
1605   Операция — DisplayWidget->AddSlot(0) [ SNew(SHorizontalBox) .Visibility(EVisibility::Visible) .ToolTip(ConstructToolTipWithActionPath(ActionPtr.Pin(), ExistingToolTip)) ]
1613 Возвращает DisplayWidget.ToSharedRef()
```

<a id="sym-1045141"></a>

## SBlueprintPaletteItem::GetDisplayText

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1617 · function

```
FText SBlueprintPaletteItem::GetDisplayText() const
```

AST · строки 1617–1642

```
1619 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1620 Если (MenuDescriptionCache.IsOutOfDate(K2Schema))
1622   Объявляет — TSharedPtr< FEdGraphSchemaAction > GraphAction = ActionPtr.Pin();
1623   Если (GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
1625     Объявляет — FEdGraphSchemaAction_K2Enum* EnumAction = (FEdGraphSchemaAction_K2Enum*)GraphAction.Get();
1626     Объявляет — FText DisplayText = FText::FromString(EnumAction->Enum->GetName());
1627     Вызывает MenuDescriptionCache.SetCachedText(DisplayText, K2Schema)
1629   Иначе
1629     Если (GraphAction->GetTypeId() == FEdGraphSchemaAction_K2Struct::StaticGetTypeId())
1631       Объявляет — FEdGraphSchemaAction_K2Struct* StructAction = (FEdGraphSchemaAction_K2Struct*)GraphAction.Get();
1632       Объявляет — FText DisplayText = StructAction->Struct ? FText::FromString(StructAction->Struct->GetName()) : FText::FromString(TEXT("None"));
1633       Вызывает MenuDescriptionCache.SetCachedText(DisplayText, K2Schema)
1635     Иначе
1637       Вызывает MenuDescriptionCache.SetCachedText(ActionPtr.Pin()->GetMenuDescription(), K2Schema)
1641 Возвращает MenuDescriptionCache
```

<a id="sym-1045142"></a>

## SBlueprintPaletteItem::OnNameTextVerifyChanged

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1645 · function

```
bool SBlueprintPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 1645–1759

```
1647 Объявляет — FString TextAsString = InNewText.ToString();
1649 Объявляет — FName OriginalName;
1651 Объявляет — UStruct* ValidationScope = nullptr;
1653 Объявляет — const UEdGraphSchema* Schema = nullptr;
1656 Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
1658   Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)ActionPtr.Pin().Get();
1659   Записывает в OriginalName значение (VarAction->GetVariableName())
1661   Объявляет — UClass* VarClass = VarAction->GetVariableClass();
1662   Если (VarClass)
1664     Объявляет — UBlueprint* BlueprintObj = UBlueprint::GetBlueprintFromClass(VarClass);
1665     Объявляет — TArray<UEdGraph*> Graphs;
1666     Вызывает BlueprintObj->GetAllGraphs(Graphs)
1667     Если (Graphs.Num() > 0)
1669       Записывает в Schema значение Graphs[0]->GetSchema()
1673 Иначе
1673   Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
1675     Объявляет — FEdGraphSchemaAction_K2LocalVar* LocalVarAction = (FEdGraphSchemaAction_K2LocalVar*)ActionPtr.Pin().Get();
1676     Записывает в OriginalName значение (LocalVarAction->GetVariableName())
1678     Записывает в ValidationScope значение CastChecked<UStruct>(LocalVarAction->GetVariableScope())
1680     Объявляет — UClass* VarClass = LocalVarAction->GetVariableClass();
1681     Если (VarClass)
1683       Объявляет — UBlueprint* BlueprintObj = UBlueprint::GetBlueprintFromClass(VarClass);
1684       Объявляет — TArray<UEdGraph*> Graphs;
1685       Вызывает BlueprintObj->GetAllGraphs(Graphs)
1686       Если (Graphs.Num() > 0)
1688         Записывает в Schema значение Graphs[0]->GetSchema()
1692   Иначе
1694     Объявляет — UEdGraph* Graph = nullptr;
1696     Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
1698       Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)ActionPtr.Pin().Get();
1699       Записывает в Graph значение GraphAction->EdGraph
1701     Иначе
1701       Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
1703         Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)ActionPtr.Pin().Get();
1704         Записывает в Graph значение DelegateAction->EdGraph
1707     Если (Graph)
1709       Записывает в OriginalName значение Graph->GetFName()
1710       Записывает в Schema значение Graph->GetSchema()
1714 Объявляет — UBlueprint* BlueprintObj = BlueprintEditorPtr.Pin()->GetBlueprintObj();
1715 Вызывает check(BlueprintObj)
1717 Если (BlueprintObj->SimpleConstructionScript)
1719   Перебор — for (USCS_Node* Node : BlueprintObj->SimpleConstructionScript->GetAllNodes())
1721     Если (Node && Node->GetVariableName() == OriginalName && !FComponentEditorUtils::IsValidVariableNameString(Node->ComponentTemplate, InNewText.ToString()))
1723       Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_NotValid", "This name is reserved for engine use.")
1724       Возвращает false
1729 Если (OriginalName.IsNone() && ActionPtr.Pin()->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
1731   Объявляет — FEdGraphSchemaAction_BlueprintVariableBase* BPVar = (FEdGraphSchemaAction_BlueprintVariableBase*)ActionPtr.Pin().Get();
1732   Возвращает BPVar->IsValidName(FName(TextAsString), OutErrorMessage)
1734 Иначе
1736   Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = nullptr;
1737   Если (Schema)
1739     Записывает в NameValidator значение Schema->GetNameValidator(BlueprintObj, OriginalName, ValidationScope, ActionPtr.Pin()->GetTypeId())
1742   Если (NameValidator.IsValid())
1744     Объявляет — EValidatorResult ValidatorResult = NameValidator->IsValid(TextAsString);
1745     Выбор ветви — switch (ValidatorResult)
1747       Ветка EValidatorResult::Ok
1748       Ветка EValidatorResult::ExistingName
1750         Выходит из ближайшего цикла или switch — break;
1751       Ветка default
1752         Записывает в OutErrorMessage значение INameValidatorInterface::GetErrorText(TextAsString, ValidatorResult)
1753         Выходит из ближайшего цикла или switch — break;
1758 Возвращает OutErrorMessage.IsEmpty()
```

<a id="sym-1045143"></a>

## SBlueprintPaletteItem::OnNameTextCommitted

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1762 · function

```
void SBlueprintPaletteItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 1762–1942

```
1764 Объявляет — const FString NewNameString = NewText.ToString();
1765 Объявляет — const FName NewName = *NewNameString;
1767 Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
1769   Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)ActionPtr.Pin().Get();
1771   Объявляет — UEdGraph* Graph = GraphAction->EdGraph;
1772   Если (Graph && (Graph->bAllowDeletion || Graph->bAllowRenaming))
1774     Если (GraphAction->EdGraph)
1776       Если (const UEdGraphSchema* GraphSchema = GraphAction->EdGraph->GetSchema())
1778         Объявляет — FGraphDisplayInfo DisplayInfo;
1779         Вызывает GraphSchema->GetGraphDisplayInformation(*GraphAction->EdGraph, DisplayInfo)
1782         Если (NewText.EqualTo(DisplayInfo.PlainName))
1784           Завершает вызов без значения
1787         Если (GraphSchema->TryRenameGraph(Graph, *NewText.ToString()))
1789           Завершает вызов без значения
1794     Объявляет — FBPVariableDescription* RepNotifyVar = FBlueprintEditorUtils::GetVariableFromOnRepFunction(Blueprint, GraphAction->FuncName);
1795     Если (RepNotifyVar)
1797       Объявляет — FSuppressableWarningDialog::FSetupInfo Info(LOCTEXT("RenameRepNotifyMessage", "This function is linked to a RepNotify variable. Renaming it will still allow the variable to be replicated, but this function will not be called. Do you wish to proceed?"), LOCTEXT("RenameRepNotifyTitle", "Rename RepNotify Function?"), TEXT("RenameRepNotifyWarning"));
1799       Записывает в Info.ConfirmText значение LOCTEXT("Confirm", "Confirm")
1800       Записывает в Info.CancelText значение LOCTEXT("Cancel", "Cancel")
1802       Если (FSuppressableWarningDialog(Info).ShowModal() == FSuppressableWarningDialog::Cancel)
1804         Завершает вызов без значения
1809     Объявляет — UEdGraph* ExistingGraph = FindObject<UEdGraph>(Graph->GetOuter(), *NewNameString );
1810     Если (ExistingGraph == nullptr || ExistingGraph == Graph)
1812       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "Rename Function", "Rename Function" ) );
1814       Если (RepNotifyVar)
1816         Если (const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(Graph->GetSchema()))
1818           Вызывает Graph->Modify()
1821           Объявляет — int32 ExtraFunctionFlags = (FUNC_BlueprintCallable | FUNC_BlueprintEvent | FUNC_Public);
1822           Если (BPTYPE_FunctionLibrary == Blueprint->BlueprintType)
1824             Обновляет ExtraFunctionFlags операцией |= с FUNC_Static
1826           Если (BPTYPE_Const == Blueprint->BlueprintType)
1828             Обновляет ExtraFunctionFlags операцией |= с FUNC_Const
1830           Вызывает K2Schema->MarkFunctionEntryAsEditable(Graph, true)
1831           Вызывает K2Schema->AddExtraFunctionFlags(Graph, ExtraFunctionFlags)
1833           Вызывает Blueprint->Modify()
1834           Записывает в RepNotifyVar->RepNotifyFunc значение NAME_None
1838       Вызывает FBlueprintEditorUtils::RenameGraph(Graph, NewNameString )
1842 Иначе
1842   Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
1844     Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)ActionPtr.Pin().Get();
1846     Объявляет — UEdGraph* Graph = DelegateAction->EdGraph;
1847     Если (Graph && (Graph->bAllowDeletion || Graph->bAllowRenaming))
1849       Если (const UEdGraphSchema* GraphSchema = Graph->GetSchema())
1851         Объявляет — FGraphDisplayInfo DisplayInfo;
1852         Вызывает GraphSchema->GetGraphDisplayInformation(*Graph, DisplayInfo)
1855         Если (NewText.EqualTo(DisplayInfo.PlainName))
1857           Завершает вызов без значения
1862       Объявляет — UEdGraph* ExistingGraph = FindObject<UEdGraph>(Graph->GetOuter(), *NewNameString );
1863       Если (ExistingGraph == nullptr || ExistingGraph == Graph)
1865         Объявляет — const FScopedTransaction Transaction( LOCTEXT( "Rename Delegate", "Rename Event Dispatcher" ) );
1866         Объявляет — const FName OldName = Graph->GetFName();
1868         Объявляет — UBlueprint* BlueprintObj = BlueprintEditorPtr.Pin()->GetBlueprintObj();
1869         Вызывает FBlueprintEditorUtils::RenameMemberVariable(BlueprintObj, OldName, NewName)
1873   Иначе
1873     Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
1875       Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)ActionPtr.Pin().Get();
1878       Если (NewName.IsEqual(VarAction->GetVariableName(), ENameCase::CaseSensitive))
1880         Завершает вызов без значения
1883       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameVariable", "Rename Variable" ) );
1885       Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->Modify()
1888       Объявляет — bool bIsTimeline = false;
1889       Если (FProperty* VariableProperty = VarAction->GetProperty())
1892         Объявляет — FObjectProperty* ObjProperty = CastField<FObjectProperty>(VariableProperty);
1893         Если (ObjProperty && ObjProperty->PropertyClass == UTimelineComponent::StaticClass())
1895           Записывает в bIsTimeline значение true
1900       Если (bIsTimeline)
1902         Вызывает FBlueprintEditorUtils::RenameTimeline(BlueprintEditorPtr.Pin()->GetBlueprintObj(), VarAction->GetVariableName(), NewName)
1904       Иначе
1906         Вызывает FBlueprintEditorUtils::RenameMemberVariable(BlueprintEditorPtr.Pin()->GetBlueprintObj(), VarAction->GetVariableName(), NewName)
1909     Иначе
1909       Если (ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
1911         Объявляет — FEdGraphSchemaAction_K2LocalVar* LocalVarAction = (FEdGraphSchemaAction_K2LocalVar*)ActionPtr.Pin().Get();
1914         Если (NewName.IsEqual(LocalVarAction->GetVariableName(), ENameCase::CaseSensitive))
1916           Завершает вызов без значения
1919         Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameVariable", "Rename Variable" ) );
1921         Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->Modify()
1923         Вызывает FBlueprintEditorUtils::RenameLocalVariable(BlueprintEditorPtr.Pin()->GetBlueprintObj(), CastChecked<UStruct>(LocalVarAction->GetVariableScope()), LocalVarAction->GetVariableName(), NewName)
1925       Иначе
1925         Если (ActionPtr.Pin()->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
1927           Объявляет — FEdGraphSchemaAction_BlueprintVariableBase* BPVarAction = (FEdGraphSchemaAction_BlueprintVariableBase*)ActionPtr.Pin().Get();
1930           Если (NewName.IsEqual(BPVarAction->GetVariableName(), ENameCase::CaseSensitive))
1932             Завершает вызов без значения
1935           Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameVariable", "Rename Variable" ) );
1936           Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->Modify()
1938           Вызывает BPVarAction->RenameVariable(NewName)
1939           Вызывает BlueprintEditorPtr.Pin()->GetMyBlueprintWidget()->Refresh()
1941 Вызывает BlueprintEditorPtr.Pin()->GetMyBlueprintWidget()->SelectItemByName(NewName, ESelectInfo::OnMouseClick)
```

<a id="sym-1045144"></a>

## SBlueprintPaletteItem::GetToolTipText

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 1945 · function

```
FText SBlueprintPaletteItem::GetToolTipText() const
```

AST · строки 1945–2083

```
1947 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtr.Pin();
1949 Объявляет — FText ToolTipText;
1950 Объявляет — FText ClassDisplayName;
1952 Если (PaletteAction.IsValid())
1955   Записывает в ToolTipText значение PaletteAction->GetTooltipDescription().IsEmpty() ? PaletteAction->GetMenuDescription() : PaletteAction->GetTooltipDescription()
1957   Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2AddComponent::StaticGetTypeId())
1959     Объявляет — FEdGraphSchemaAction_K2AddComponent* AddCompAction = (FEdGraphSchemaAction_K2AddComponent*)PaletteAction.Get();
1961     Объявляет — UClass* ComponentClass = *(AddCompAction->ComponentClass);
1962     Если (ComponentClass)
1964       Записывает в ToolTipText значение ComponentClass->GetToolTipText()
1967   Иначе
1967     Если (UK2Node const* const NodeTemplate = FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(*PaletteAction))
1970       Объявляет — FText NodeToolTipText = NodeTemplate->GetTooltipText();
1971       Если (!NodeToolTipText.IsEmpty())
1973         Записывает в ToolTipText значение NodeToolTipText
1976       Если (UK2Node_CallFunction const* CallFuncNode = Cast<UK2Node_CallFunction const>(NodeTemplate))
1978         Если (UClass* ParentClass = CallFuncNode->FunctionReference.GetMemberParentClass(CallFuncNode->GetBlueprintClassFromNode()))
1980           Объявляет — UBlueprint* BlueprintObj = UBlueprint::GetBlueprintFromClass(ParentClass);
1981           Если (BlueprintObj == nullptr)
1983             Записывает в ClassDisplayName значение ParentClass->GetDisplayNameText()
1985           Иначе
1985             Если (!BlueprintObj->HasAnyFlags(RF_Transient))
1987               Записывает в ClassDisplayName значение FText::FromName(BlueprintObj->GetFName())
1992     Иначе
1992       Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
1994         Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)PaletteAction.Get();
1995         Если (GraphAction->EdGraph)
1997           Если (const UEdGraphSchema* GraphSchema = GraphAction->EdGraph->GetSchema())
1999             Объявляет — FGraphDisplayInfo DisplayInfo;
2000             Вызывает GraphSchema->GetGraphDisplayInformation(*(GraphAction->EdGraph), DisplayInfo)
2001             Записывает в ToolTipText значение DisplayInfo.Tooltip
2005       Иначе
2005         Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
2007           Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)PaletteAction.Get();
2008           Объявляет — UClass* VarClass = VarAction->GetVariableClass();
2009           Если (bShowClassInTooltip && VarClass)
2011             Объявляет — UBlueprint* BlueprintObj = UBlueprint::GetBlueprintFromClass(VarClass);
2012             Записывает в ClassDisplayName значение (BlueprintObj ? FText::FromName(BlueprintObj->GetFName()) : VarClass->GetDisplayNameText())
2014           Иначе
2017             Объявляет — const FProperty* Property = FindFProperty<FProperty>(VarClass, VarAction->GetVariableName());
2018             Если (Property && Property->IsNative())
2020               Записывает в ToolTipText значение Property->GetDisplayNameText()
2022             Иначе
2024               Объявляет — FString Result = GetVarTooltip(Blueprint, VarClass, VarAction->GetVariableName());
2026               Записывает в ToolTipText значение FText::FromString( !Result.IsEmpty() ? Result : GetVarType(VarClass, VarAction->GetVariableName(), true, true) )
2030         Иначе
2030           Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
2032             Объявляет — FEdGraphSchemaAction_K2LocalVar* LocalVarAction = (FEdGraphSchemaAction_K2LocalVar*)PaletteAction.Get();
2034             Объявляет — UStruct* LocalVarScope = Cast<UStruct>(LocalVarAction->GetVariableScope());
2035             Если (LocalVarScope)
2037               Объявляет — UClass* VarClass = CastChecked<UClass>(LocalVarAction->GetVariableScope()->GetOuter());
2038               Если (bShowClassInTooltip && (VarClass != nullptr))
2040                 Объявляет — UBlueprint* BlueprintObj = UBlueprint::GetBlueprintFromClass(VarClass);
2041                 Записывает в ClassDisplayName значение (BlueprintObj ? FText::FromName(BlueprintObj->GetFName()) : VarClass->GetDisplayNameText())
2043               Иначе
2045                 Объявляет — FString Result;
2046                 Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(Blueprint, LocalVarAction->GetVariableName(), LocalVarScope, TEXT("tooltip"), Result)
2048                 Записывает в ToolTipText значение FText::FromString( !Result.IsEmpty() ? Result : GetVarType(LocalVarScope, LocalVarAction->GetVariableName(), true, true) )
2052           Иначе
2052             Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
2054               Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)PaletteAction.Get();
2056               Объявляет — FString Result = GetVarTooltip(Blueprint, DelegateAction->GetDelegateClass(), DelegateAction->GetDelegateName());
2057               Записывает в ToolTipText значение !Result.IsEmpty() ? FText::FromString(Result) : FText::FromName(DelegateAction->GetDelegateName())
2059             Иначе
2059               Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
2061                 Объявляет — FEdGraphSchemaAction_K2Enum* EnumAction = (FEdGraphSchemaAction_K2Enum*)PaletteAction.Get();
2062                 Если (EnumAction->Enum)
2064                   Записывает в ToolTipText значение FText::FromName(EnumAction->Enum->GetFName())
2067               Иначе
2067                 Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId())
2069                   Объявляет — FEdGraphSchemaAction_K2TargetNode* TargetNodeAction = (FEdGraphSchemaAction_K2TargetNode*)PaletteAction.Get();
2070                   Если (TargetNodeAction->NodeTemplate)
2072                     Записывает в ToolTipText значение TargetNodeAction->NodeTemplate->GetTooltipText()
2077 Если (bShowClassInTooltip && !ClassDisplayName.IsEmpty())
2079   Записывает в ToolTipText значение FText::Format(LOCTEXT("BlueprintItemClassTooltip", "{0}\nClass: {1}"), ToolTipText, ClassDisplayName)
2082 Возвращает ToolTipText
```

<a id="sym-1045145"></a>

## SBlueprintPaletteItem::ConstructToolTipWidget

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 2085 · function

```
TSharedPtr<SToolTip> SBlueprintPaletteItem::ConstructToolTipWidget() const
```

AST · строки 2085–2267

```
2087 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtr.Pin();
2088 Объявляет — UEdGraphNode const* const NodeTemplate = FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(PaletteAction);
2090 Объявляет — FBlueprintActionMenuItem::FDocExcerptRef DocExcerptRef;
2092 Если (PaletteAction.IsValid())
2094   Если (NodeTemplate != nullptr)
2097     Записывает в DocExcerptRef.DocLink значение NodeTemplate->GetDocumentationLink()
2098     Записывает в DocExcerptRef.DocExcerptName значение NodeTemplate->GetDocumentationExcerptName()
2106     Если ( !DocExcerptRef.IsValid() && (PaletteAction->GetTypeId() == FBlueprintActionMenuItem::StaticGetTypeId()) )
2108       Объявляет — FBlueprintActionMenuItem* NodeSpawnerAction = (FBlueprintActionMenuItem*)PaletteAction.Get();
2109       Записывает в DocExcerptRef значение NodeSpawnerAction->GetDocumentationExcerpt()
2112   Иначе
2112     Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
2114       Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)PaletteAction.Get();
2115       Если (GraphAction->EdGraph)
2117         Объявляет — FGraphDisplayInfo DisplayInfo;
2118         Если (const UEdGraphSchema* GraphSchema = GraphAction->EdGraph->GetSchema())
2120           Вызывает GraphSchema->GetGraphDisplayInformation(*(GraphAction->EdGraph), DisplayInfo)
2123         Записывает в DocExcerptRef.DocLink значение DisplayInfo.DocLink
2124         Записывает в DocExcerptRef.DocExcerptName значение DisplayInfo.DocExcerptName
2127     Иначе
2127       Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
2129         Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)PaletteAction.Get();
2130         Объявляет — UClass* VarClass = VarAction->GetVariableClass();
2131         Если (!bShowClassInTooltip || VarClass == nullptr)
2134           Записывает в DocExcerptRef.DocLink значение TEXT("Shared/Editors/BlueprintEditor/GraphTypes")
2135           Записывает в DocExcerptRef.DocExcerptName значение TEXT("Variable")
2138       Иначе
2138         Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
2140           Записывает в DocExcerptRef.DocLink значение TEXT("Shared/Editors/BlueprintEditor/GraphTypes")
2141           Записывает в DocExcerptRef.DocExcerptName значение TEXT("Event")
2143         Иначе
2143           Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2AddComment::StaticGetTypeId() || PaletteAction->GetTypeId() == FEdGraphSchemaAction_NewStateComment::StaticGetTypeId())
2147             Объявляет — const UEdGraphNode_Comment* DefaultComment = GetDefault<UEdGraphNode_Comment>();
2148             Записывает в DocExcerptRef.DocLink значение DefaultComment->GetDocumentationLink()
2149             Записывает в DocExcerptRef.DocExcerptName значение DefaultComment->GetDocumentationExcerptName()
2151           Иначе
2151             Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
2154               Записывает в DocExcerptRef.DocLink значение TEXT("Shared/Editors/BlueprintEditor/GraphTypes")
2155               Записывает в DocExcerptRef.DocExcerptName значение TEXT("LocalVariable")
2160 Объявляет — TAttribute<FText> TextAttribute;
2161 Вызывает TextAttribute.Bind(this, &SBlueprintPaletteItem::GetToolTipText)
2163 Объявляет — TSharedRef< SToolTip > TooltipWidget = IDocumentation::Get()->CreateToolTip(TextAttribute, nullptr, DocExcerptRef.DocLink, DocExcerptRef.DocExcerptName);
2166 Если ( (NodeTemplate != nullptr) && (FInternationalization::Get().GetCurrentCulture()->GetTwoLetterISOLanguageName() != TEXT("en")) )
2168   Объявляет — FText NativeNodeName = FText::FromString(NodeTemplate->GetNodeTitle(ENodeTitleType::ListView).BuildSourceString());
2169   Объявляет — const FTextBlockStyle& SubduedTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("Documentation.SDocumentationTooltipSubdued");
2171   Объявляет — TSharedPtr<SToolTip> InternationalTooltip;
2172   Объявляет — TSharedPtr<SVerticalBox> TooltipBody;
2174   Операция — SAssignNew(InternationalTooltip, SToolTip) // Emulate text-only tool-tip styling that SToolTip uses // when no custom content is supplied. We want node tool- // tips to be styled just like text-only tool-tips .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) .TextMargin(FMargin(11.0f)) [ SAssignNew(TooltipBody, SVerticalBox) ]
2184   Если (!DocExcerptRef.IsValid())
2186     Объявляет — auto GetNativeNamePromptVisibility = []()->EVisibility { FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys(); return KeyState.IsAltDown() ? EVisibility::Collapsed : EVisibility::Visible; };
2192     Операция — TooltipBody->AddSlot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Documentation.SDocumentationTooltip") .Text(NativeNodeName) .Visibility_Lambda([GetNativeNamePromptVisibility]()->EVisibility { return (GetNativeNamePromptVisibility() == EVisibility::Visible) ? EVisibility::Collapsed : EVisibility::Visible; }) ]
2203     Операция — TooltipBody->AddSlot() [ SNew(SHorizontalBox) .Visibility_Lambda(GetNativeNamePromptVisibility) +SHorizontalBox::Slot() [ TooltipWidget->GetContentWidget() ] ]
2213     Операция — TooltipBody->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(STextBlock) .Text( LOCTEXT("NativeNodeName", "hold (Alt) for native node name") ) .TextStyle(&SubduedTextStyle) .Visibility_Lambda(GetNativeNamePromptVisibility) ]
2225   Иначе
2227     Объявляет — auto GetNativeNodeNameVisibility = []()->EVisibility { FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys(); return KeyState.IsAltDown() && KeyState.IsControlDown() ? EVisibility::Visible : EVisibility::Collapsed; };
2234     Операция — TooltipBody->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0.f, 0.f, 0.f, 8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .TextStyle(&SubduedTextStyle) .Text(LOCTEXT("NativeNodeNameLabel", "Native Node Name: ")) .Visibility_Lambda(GetNativeNodeNameVisibility) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .TextStyle(&SubduedTextStyle) .Text(NativeNodeName) .Visibility_Lambda(GetNativeNodeNameVisibility) ] ]
2258     Операция — TooltipBody->AddSlot() [ TooltipWidget->GetContentWidget() ]
2264   Возвращает InternationalTooltip
2266 Возвращает TooltipWidget
```

<a id="sym-1045146"></a>

## SBlueprintPaletteItem::ConstructToolTipWidget::__anonc53dbcc90802

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 2187 · function

```
EVisibility SBlueprintPaletteItem::ConstructToolTipWidget::__anonc53dbcc90802()
```

Лямбда AST · строки 2187–2190

```
2186 Захват лямбды — []
2188 Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
2189 Возвращает KeyState.IsAltDown() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1045147"></a>

## SBlueprintPaletteItem::ConstructToolTipWidget::__anonc53dbcc90902

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 2198 · function

```
EVisibility SBlueprintPaletteItem::ConstructToolTipWidget::__anonc53dbcc90902()
```

Лямбда AST · строки 2198–2200

```
2197 Захват лямбды — [GetNativeNamePromptVisibility]
2199 Возвращает (GetNativeNamePromptVisibility() == EVisibility::Visible) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1045148"></a>

## SBlueprintPaletteItem::ConstructToolTipWidget::__anonc53dbcc90a02

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 2228 · function

```
EVisibility SBlueprintPaletteItem::ConstructToolTipWidget::__anonc53dbcc90a02()
```

Лямбда AST · строки 2228–2231

```
2227 Захват лямбды — []
2229 Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
2230 Возвращает KeyState.IsAltDown() && KeyState.IsControlDown() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045149"></a>

## SBlueprintPalette::Construct

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 2274 · function

```
void SBlueprintPalette::Construct(const FArguments & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 2274–2331

```
2276 Объявляет — const float NumProgressFrames = 2.0f;
2277 Объявляет — const float SecondsToWaitBeforeShowingProgressDialog = 0.25f;
2279 Объявляет — FScopedSlowTask SlowTask(NumProgressFrames, LOCTEXT("ConstructingPaletteTabContent", "Initializing Palette..."));
2280 Вызывает SlowTask.MakeDialogDelayed(SecondsToWaitBeforeShowingProgressDialog)
2282 Объявляет — float FavoritesHeightRatio = 0.33f;
2283 Вызывает GConfig->GetFloat(*BlueprintPalette::ConfigSection, *BlueprintPalette::FavoritesHeightConfigKey, FavoritesHeightRatio, GEditorPerProjectIni)
2284 Объявляет — float LibraryHeightRatio = 1.f - FavoritesHeightRatio;
2285 Вызывает GConfig->GetFloat(*BlueprintPalette::ConfigSection, *BlueprintPalette::LibraryHeightConfigKey, LibraryHeightRatio, GEditorPerProjectIni)
2287 Объявляет — bool bUseLegacyLayout = false;
2288 Вызывает GConfig->GetBool(*BlueprintPalette::ConfigSection, TEXT("bUseLegacyLayout"), bUseLegacyLayout, GEditorIni)
2290 Вызывает SlowTask.EnterProgressFrame()
2291 Объявляет — TSharedRef<SWidget> FavoritesContent = SNew(SBlueprintFavoritesPalette, InBlueprintEditor);
2293 Вызывает SlowTask.EnterProgressFrame()
2294 Объявляет — TSharedRef<SWidget> LibraryContent = SNew(SBlueprintLibraryPalette, InBlueprintEditor) .UseLegacyLayout(bUseLegacyLayout);
2297 Если (bUseLegacyLayout)
2299   Записывает в LibraryWrapper значение LibraryContent
2301   Операция — this->ChildSlot [ LibraryContent ]
2306 Иначе
2308   Вызывает LibraryContent->AddMetadata<FTagMetaData>(MakeShared<FTagMetaData>(TEXT("BlueprintPaletteLibrary")))
2309   Вызывает FavoritesContent->AddMetadata<FTagMetaData>(MakeShared<FTagMetaData>(TEXT("BlueprintPaletteFavorites")))
2311   Операция — this->ChildSlot [ SAssignNew(PaletteSplitter, SSplitter) .Orientation(Orient_Vertical) .OnSplitterFinishedResizing(this, &SBlueprintPalette::OnSplitterResized) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FullBlueprintPalette"))) + SSplitter::Slot() .Value(FavoritesHeightRatio) [ FavoritesContent ] + SSplitter::Slot() .Value(LibraryHeightRatio) [ LibraryContent ] ]
```

<a id="sym-1045150"></a>

## SBlueprintPalette::OnSplitterResized

Source/Editor/Kismet/Private/SBlueprintPalette.cpp, строка 2334 · function

```
void SBlueprintPalette::OnSplitterResized() const
```

AST · строки 2334–2351

```
2336 Объявляет — FChildren const* const SplitterChildren = PaletteSplitter->GetChildren();
2337 Цикл — for (int32 SlotIndex = 0; SlotIndex < SplitterChildren->Num(); ++SlotIndex)
2339   Объявляет — SSplitter::FSlot const& SplitterSlot = PaletteSplitter->SlotAt(SlotIndex);
2341   Если (SplitterSlot.GetWidget() == FavoritesWrapper)
2343     Вызывает GConfig->SetFloat(*BlueprintPalette::ConfigSection, *BlueprintPalette::FavoritesHeightConfigKey, SplitterSlot.GetSizeValue(), GEditorPerProjectIni)
2345   Иначе
2345     Если (SplitterSlot.GetWidget() == LibraryWrapper)
2347       Вызывает GConfig->SetFloat(*BlueprintPalette::ConfigSection, *BlueprintPalette::LibraryHeightConfigKey, SplitterSlot.GetSizeValue(), GEditorPerProjectIni)
```

<a id="sym-1045151"></a>

## SBlueprintPaletteItem::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 32 · function

```
SBlueprintPaletteItem::SLATE_BEGIN_ARGS(SBlueprintPaletteItem)
```

AST · строки 32–34

```
33 Инициализирует — : _ShowClassInTooltip(false)
34 Пустое тело функции.
```

<a id="sym-1045152"></a>

## SBlueprintPaletteItem::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 36 · prototype

```
SBlueprintPaletteItem::SLATE_ARGUMENT(bool,ShowClassInTooltip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1045153"></a>

## SBlueprintPaletteItem::Construct

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 47 · prototype

```
void SBlueprintPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045130)

<a id="sym-1045154"></a>

## SBlueprintPaletteItem::Construct

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 50 · prototype

```
void SBlueprintPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,UBlueprint * InBlueprint,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045131)

<a id="sym-1045155"></a>

## SBlueprintPaletteItem::OnDragEnter

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 53 · prototype

```
void SBlueprintPaletteItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1045156"></a>

## SBlueprintPaletteItem::CreateTextSlotWidget

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 57 · prototype

```
TSharedRef<SWidget> SBlueprintPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045140)

Комментарий исходника

```
SGraphPaletteItem Interface
```

<a id="sym-1045157"></a>

## SBlueprintPaletteItem::GetDisplayText

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 58 · prototype

```
FText SBlueprintPaletteItem::GetDisplayText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045141)

<a id="sym-1045158"></a>

## SBlueprintPaletteItem::OnNameTextVerifyChanged

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 59 · prototype

```
bool SBlueprintPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045142)

<a id="sym-1045159"></a>

## SBlueprintPaletteItem::OnNameTextCommitted

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 60 · prototype

```
void SBlueprintPaletteItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045143)

<a id="sym-1045160"></a>

## SBlueprintPaletteItem::ConstructToolTipWidget

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 69 · prototype

```
TSharedPtr<SToolTip> SBlueprintPaletteItem::ConstructToolTipWidget() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045145)

Комментарий исходника

```
Creates a tooltip widget based off the specified action (attempts to 
mirror the tool-tip that would be found on the node once it's placed).

@return A new slate widget to be used as the tool tip for this item's text element.
```

<a id="sym-1045161"></a>

## SBlueprintPaletteItem::GetToolTipText

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 72 · prototype

```
FText SBlueprintPaletteItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045144)

Комментарий исходника

```
Returns the up-to-date tooltip for the item
```

<a id="sym-1045162"></a>

## SBlueprintPalette::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 94 · function

```
SBlueprintPalette::SLATE_BEGIN_ARGS(SBlueprintPalette)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1045163"></a>

## SBlueprintPalette::SLATE_END_ARGS

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 95 · prototype

```
SBlueprintPalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1045164"></a>

## SBlueprintPalette::OnSplitterResized

Source/Editor/Kismet/Private/SBlueprintPalette.h, строка 111 · prototype

```
void SBlueprintPalette::OnSplitterResized() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045150)

Комментарий исходника

```
Saves off the user's new sub-palette configuration (so as to not annoy 
them by reseting it every time they open the blueprint editor).
```

<a id="sym-1045165"></a>

## SBlueprintRevisionMenu::~SBlueprintRevisionMenu

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 46 · function

```
SBlueprintRevisionMenu::~SBlueprintRevisionMenu()
```

AST · строки 46–57

```
49 Если (SourceControlQueryState == ESourceControlQueryState::QueryInProgress)
51   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
52   Если (SourceControlQueryOp.IsValid() && SourceControlProvider.CanCancelOperation(SourceControlQueryOp.ToSharedRef()))
54     Вызывает SourceControlProvider.CancelOperation(SourceControlQueryOp.ToSharedRef())
```

<a id="sym-1045166"></a>

## SBlueprintRevisionMenu::Construct

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 60 · function

```
void SBlueprintRevisionMenu::Construct(const FArguments & InArgs,UBlueprint const * Blueprint)
```

AST · строки 60–124

```
62 Записывает в bIncludeLocalRevision значение InArgs._bIncludeLocalRevision
63 Записывает в OnRevisionSelected значение InArgs._OnRevisionSelected
65 Записывает в SourceControlQueryState значение ESourceControlQueryState::NotQueried
67 Операция — ChildSlot [ SAssignNew(MenuBox, SVerticalBox) +SVerticalBox::Slot() [ SNew(SBorder) .Visibility(this, &SBlueprintRevisionMenu::GetInProgressVisibility) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SThrobber) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DiffMenuOperationInProgress", "Updating history...")) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(this, &SBlueprintRevisionMenu::GetCancelButtonVisibility) .OnClicked(this, &SBlueprintRevisionMenu::OnCancelButtonClicked) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .Text(LOCTEXT("DiffMenuCancelButton", "Cancel")) ] ] ] ] ]
112 Если (Blueprint != nullptr)
114   Объявляет — bool const bIsLevelScriptBlueprint = FBlueprintEditorUtils::IsLevelScriptBlueprint(Blueprint);
115   Записывает в Filename значение SourceControlHelpers::PackageFilename(bIsLevelScriptBlueprint ? Blueprint->GetOuter()->GetPathName() : Blueprint->GetPathName())
118   Записывает в SourceControlQueryOp значение ISourceControlOperation::Create<FUpdateStatus>()
119   Вызывает SourceControlQueryOp->SetUpdateHistory(true)
120   Вызывает ISourceControlModule::Get().GetProvider().Execute(SourceControlQueryOp.ToSharedRef(), Filename, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SBlueprintRevisionMenu::OnSourceControlQueryComplete))
122   Записывает в SourceControlQueryState значение ESourceControlQueryState::QueryInProgress
```

<a id="sym-1045167"></a>

## SBlueprintRevisionMenu::GetInProgressVisibility

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 127 · function

```
EVisibility SBlueprintRevisionMenu::GetInProgressVisibility() const
```

AST · строки 127–130

```
129 Возвращает (SourceControlQueryState == ESourceControlQueryState::QueryInProgress) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045168"></a>

## SBlueprintRevisionMenu::GetCancelButtonVisibility

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 133 · function

```
EVisibility SBlueprintRevisionMenu::GetCancelButtonVisibility() const
```

AST · строки 133–137

```
135 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
136 Возвращает SourceControlQueryOp.IsValid() && SourceControlProvider.CanCancelOperation(SourceControlQueryOp.ToSharedRef()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045169"></a>

## SBlueprintRevisionMenu::OnCancelButtonClicked

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 140 · function

```
FReply SBlueprintRevisionMenu::OnCancelButtonClicked() const
```

AST · строки 140–149

```
142 Если (SourceControlQueryOp.IsValid())
144   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
145   Вызывает SourceControlProvider.CancelOperation(SourceControlQueryOp.ToSharedRef())
148 Возвращает FReply::Handled()
```

<a id="sym-1045170"></a>

## SBlueprintRevisionMenu::OnSourceControlQueryComplete

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 152 · function

```
void SBlueprintRevisionMenu::OnSourceControlQueryComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 152–261

```
154 Вызывает check(SourceControlQueryOp == InOperation)
158 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection =*/true, /*InCommandList =*/NULL);
160 Вызывает MenuBuilder.BeginSection("AddDiffRevision", LOCTEXT("Revisions", "Revisions"))
161 Если (bIncludeLocalRevision)
163   Объявляет — FText const ToolTipText = LOCTEXT("LocalRevisionToolTip", "The current copy you have saved to disk (locally)");
165   Объявляет — FOnRevisionSelected OnRevisionSelectedDelegate = OnRevisionSelected;
166   Объявляет — auto OnMenuItemSelected = [OnRevisionSelectedDelegate]() { OnRevisionSelectedDelegate.ExecuteIfBound(FRevisionInfo::InvalidRevision()); };
171   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LocalRevision", "Local"), ToolTipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnMenuItemSelected)))
175 Если (InResult == ECommandResult::Succeeded)
178   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
179   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Filename, EStateCacheUsage::Use);
181   Если (SourceControlState.IsValid() && SourceControlState->GetHistorySize() > 0)
184     Объявляет — int32 LatestRevision = 0;
185     Цикл — for (int32 HistoryIndex = 0; HistoryIndex < SourceControlState->GetHistorySize(); HistoryIndex++)
187       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
188       Если (Revision.IsValid() && Revision->GetRevisionNumber() > LatestRevision)
190         Записывает в LatestRevision значение Revision->GetRevisionNumber()
194     Цикл — for (int32 HistoryIndex = 0; HistoryIndex < SourceControlState->GetHistorySize(); HistoryIndex++)
196       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
197       Если (Revision.IsValid())
199         Объявляет — FInternationalization& I18N = FInternationalization::Get();
201         Объявляет — FText Label = FText::Format(LOCTEXT("RevisionNumber", "Revision {0}"), FText::AsNumber(Revision->GetRevisionNumber(), NULL, I18N.GetInvariantCulture()));
203         Объявляет — FFormatNamedArguments Args;
204         Вызывает Args.Add(TEXT("CheckInNumber"), FText::AsNumber(Revision->GetCheckInIdentifier(), NULL, I18N.GetInvariantCulture()))
205         Вызывает Args.Add(TEXT("Revision"), FText::FromString(Revision->GetRevision()))
206         Вызывает Args.Add(TEXT("UserName"), FText::FromString(Revision->GetUserName()))
207         Вызывает Args.Add(TEXT("DateTime"), FText::AsDate(Revision->GetDate()))
208         Вызывает Args.Add(TEXT("ChanglistDescription"), FText::FromString(Revision->GetDescription()))
209         Объявляет — FText ToolTipText;
210         Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
212           Записывает в ToolTipText значение FText::Format(LOCTEXT("ChangelistToolTip", "CL #{CheckInNumber} {UserName} \n{DateTime} \n{ChanglistDescription}"), Args)
214         Иначе
216           Записывает в ToolTipText значение FText::Format(LOCTEXT("RevisionToolTip", "{Revision} {UserName} \n{DateTime} \n{ChanglistDescription}"), Args)
219         Если (LatestRevision == Revision->GetRevisionNumber())
221           Записывает в Label значение LOCTEXT("Depo", "Depot")
224         Объявляет — FRevisionInfo RevisionInfo = { Revision->GetRevision(), Revision->GetCheckInIdentifier(), Revision->GetDate() };
229         Объявляет — FOnRevisionSelected OnRevisionSelectedDelegate = OnRevisionSelected;
230         Объявляет — auto OnMenuItemSelected = [RevisionInfo, OnRevisionSelectedDelegate]() { OnRevisionSelectedDelegate.ExecuteIfBound(RevisionInfo); };
234         Вызывает MenuBuilder.AddMenuEntry( TAttribute<FText>(Label), ToolTipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnMenuItemSelected)) )
239   Иначе
239     Если (!bIncludeLocalRevision)
242       Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NoRevisonHistory", "No revisions found"), FText(), FSlateIcon(), FUIAction())
246 Иначе
246   Если (!bIncludeLocalRevision)
249     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NoRevisonHistory", "No revisions found"), FText(), FSlateIcon(), FUIAction())
253 Вызывает MenuBuilder.EndSection()
254 Операция — MenuBox->AddSlot() [ MenuBuilder.MakeWidget(nullptr, 500) ]
259 Вызывает SourceControlQueryOp.Reset()
260 Записывает в SourceControlQueryState значение ESourceControlQueryState::Queried
```

<a id="sym-1045171"></a>

## SBlueprintRevisionMenu::OnSourceControlQueryComplete::__anone87a375e0102

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 167 · function

```
SBlueprintRevisionMenu::OnSourceControlQueryComplete::__anone87a375e0102()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [OnRevisionSelectedDelegate]
168 Вызывает OnRevisionSelectedDelegate.ExecuteIfBound(FRevisionInfo::InvalidRevision())
```

<a id="sym-1045172"></a>

## SBlueprintRevisionMenu::OnSourceControlQueryComplete::__anone87a375e0202

Source/Editor/Kismet/Private/SBlueprintRevisionMenu.cpp, строка 231 · function

```
SBlueprintRevisionMenu::OnSourceControlQueryComplete::__anone87a375e0202()
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [RevisionInfo, OnRevisionSelectedDelegate]
232 Вызывает OnRevisionSelectedDelegate.ExecuteIfBound(RevisionInfo)
```

<a id="sym-1045173"></a>

## OnNodePlacement

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 82 · function

```
void OnNodePlacement(TWeakPtr<FBlueprintEditor> BlueprintEditorPtr)
```

AST · строки 82–88

```
84 Если ( BlueprintEditorPtr.IsValid() )
86   Вызывает BlueprintEditorPtr.Pin()->UpdateNodeCreationStats( ENodeCreateAction::PaletteDragPlacement )
```

<a id="sym-1045174"></a>

## CanPaletteItemBePlaced

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 99 · function

```
bool CanPaletteItemBePlaced(TSharedPtr<FEdGraphSchemaAction> DropActionIn,UEdGraph * HoveredGraphIn,FText & ImpededReasonOut)
```

AST · строки 99–205

```
101 Объявляет — bool bCanBePlaced = true;
102 Если (!DropActionIn.IsValid())
104   Записывает в bCanBePlaced значение false
105   Записывает в ImpededReasonOut значение LOCTEXT("InvalidDropAction", "Invalid action for placement")
107 Иначе
107   Если (HoveredGraphIn == NULL)
109     Записывает в bCanBePlaced значение false
110     Записывает в ImpededReasonOut значение LOCTEXT("DropOnlyInGraph", "Nodes can only be placed inside the blueprint graph")
112   Иначе
112     Если (UK2Node const* NodeToBePlaced = FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(DropActionIn))
114       Объявляет — UEdGraphSchema const* const GraphSchema = HoveredGraphIn->GetSchema();
115       Вызывает check(GraphSchema != nullptr)
117       Объявляет — bool bIsFunctionGraph = (GraphSchema->GetGraphType(HoveredGraphIn) == EGraphType::GT_Function);
119       Если (UK2Node_CallFunction const* CallFuncNode = Cast<UK2Node_CallFunction const>(NodeToBePlaced))
121         Объявляет — FName const FuncName = CallFuncNode->FunctionReference.GetMemberName();
122         Вызывает check(FuncName != NAME_None)
123         Объявляет — UClass const* const FuncOwner = CallFuncNode->FunctionReference.GetMemberParentClass(CallFuncNode->GetBlueprintClassFromNode());
124         Вызывает check(FuncOwner != nullptr)
126         Объявляет — UFunction* const Function = FindUField<UFunction>(FuncOwner, FuncName);
127         Объявляет — UEdGraphSchema_K2 const* const K2Schema = Cast<UEdGraphSchema_K2 const>(GraphSchema);
129         Если (Function == nullptr)
131           Записывает в bCanBePlaced значение false
132           Записывает в ImpededReasonOut значение LOCTEXT("InvalidFuncAction", "Invalid function for placement")
134         Иначе
134           Если (K2Schema == nullptr)
136             Записывает в bCanBePlaced значение false
137             Записывает в ImpededReasonOut значение LOCTEXT("CannotCreateInThisSchema", "Cannot call functions in this type of graph")
139           Иначе
144             Если (NodeToBePlaced->GetClass() == UK2Node_CallFunction::StaticClass())
146               Объявляет — uint32 AllowedFunctionTypes = UEdGraphSchema_K2::EFunctionType::FT_Pure | UEdGraphSchema_K2::EFunctionType::FT_Const | UEdGraphSchema_K2::EFunctionType::FT_Protected;
147               Если (K2Schema->DoesGraphSupportImpureFunctions(HoveredGraphIn))
149                 Обновляет AllowedFunctionTypes операцией |= с UEdGraphSchema_K2::EFunctionType::FT_Imperative
152               Объявляет — const UClass* GeneratedClass = FBlueprintEditorUtils::FindBlueprintForGraphChecked(HoveredGraphIn)->GeneratedClass;
153               Записывает в bCanBePlaced значение K2Schema->CanFunctionBeUsedInGraph(GeneratedClass, Function, HoveredGraphIn, AllowedFunctionTypes, false, &ImpededReasonOut)
157       Иначе
157         Если (UK2Node_Event const* EventNode = Cast<UK2Node_Event const>(NodeToBePlaced))
160           Если (bIsFunctionGraph)
162             Записывает в bCanBePlaced значение false
163             Записывает в ImpededReasonOut значение LOCTEXT("NoSecondEntryPoint", "Function graphs can only have one entry point")
165           Иначе
165             Если (GraphSchema->GetGraphType(HoveredGraphIn) != EGraphType::GT_Ubergraph)
167               Записывает в bCanBePlaced значение false
168               Записывает в ImpededReasonOut значение LOCTEXT("NoEventsOnlyInUberGraphs", "Events can only be placed in event graphs")
171         Иначе
171           Если (Cast<UK2Node_SpawnActor const>(NodeToBePlaced) || Cast<UK2Node_SpawnActorFromClass const>(NodeToBePlaced))
173             Объявляет — UEdGraphSchema_K2 const* const K2Schema = Cast<UEdGraphSchema_K2 const>(GraphSchema);
174             Если (K2Schema && K2Schema->IsConstructionScript(HoveredGraphIn))
176               Записывает в bCanBePlaced значение false
177               Записывает в ImpededReasonOut значение LOCTEXT("NoSpawnActorInConstruction", "Cannot spawn actors from a construction script")
181       Объявляет — bool bWillFocusOnExistingNode = (DropActionIn->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId());
182       Если (!bWillFocusOnExistingNode && DropActionIn->GetTypeId() == FEdGraphSchemaAction_K2AddEvent::StaticGetTypeId())
184         Объявляет — FEdGraphSchemaAction_K2AddEvent* AddEventAction = (FEdGraphSchemaAction_K2AddEvent*)DropActionIn.Get();
185         Записывает в bWillFocusOnExistingNode значение AddEventAction->EventHasAlreadyBeenPlaced(FBlueprintEditorUtils::FindBlueprintForGraph(HoveredGraphIn))
189       Если (bWillFocusOnExistingNode)
191         Записывает в bCanBePlaced значение true
192         Записывает в ImpededReasonOut значение FText::GetEmpty()
197       Иначе
197         Если (bCanBePlaced && (!NodeToBePlaced->CanPasteHere(HoveredGraphIn) || !NodeToBePlaced->IsCompatibleWithGraph(HoveredGraphIn)) && !bWillFocusOnExistingNode)
199           Записывает в bCanBePlaced значение false
200           Записывает в ImpededReasonOut значение LOCTEXT("CannotPaste", "Cannot place this node in this type of graph")
204 Возвращает bCanBePlaced
```

<a id="sym-1045175"></a>

## FBlueprintPaletteCommands::FBlueprintPaletteCommands

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 214 · function

```
FBlueprintPaletteCommands::FBlueprintPaletteCommands()
```

AST · строки 214–220

```
214 Инициализирует — : TCommands<FBlueprintPaletteCommands> ( "BlueprintPalette" , LOCTEXT("PaletteContext", "Palette") , NAME_None , FAppStyle::GetAppStyleSetName() )
219 Пустое тело функции.
```

<a id="sym-1045176"></a>

## FBlueprintPaletteCommands::RegisterCommands

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 227 · function

```
void FBlueprintPaletteCommands::RegisterCommands()
```

AST · строки 227–230

```
229 Вызывает UI_COMMAND(RefreshPalette, "Refresh List", "Refreshes the list of nodes.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1045177"></a>

## SBlueprintSubPalette::~SBlueprintSubPalette

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 238 · function

```
SBlueprintSubPalette::~SBlueprintSubPalette()
```

AST · строки 238–243

```
240 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
241 Вызывает ActionDatabase.OnEntryRemoved().RemoveAll(this)
242 Вызывает ActionDatabase.OnEntryUpdated().RemoveAll(this)
```

<a id="sym-1045178"></a>

## SBlueprintSubPalette::Construct

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 246 · function

```
void SBlueprintSubPalette::Construct(FArguments const & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 246–307

```
248 Записывает в bIsActiveTimerRegistered значение false
249 Записывает в BlueprintEditorPtr значение InBlueprintEditor
251 Операция — struct LocalUtils { static TSharedRef<SExpanderArrow> CreateCustomExpander(const FCustomExpanderData& ActionMenuData, bool bShowFavoriteToggle) { TSharedPtr<SExpanderArrow> CustomExpander; if (bShowFavoriteToggle) { SAssignNew(CustomExpander, SBlueprintActionMenuExpander, ActionMenuData); } else { SAssignNew(CustomExpander, SExpanderArrow, ActionMenuData.TableRow); } return CustomExpander.ToSharedRef(); } }
268 Операция — ChildSlot [ SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( 0.f, 2.f, 0.f, 0.f ) [ ConstructHeadingWidget(InArgs._Icon.Get(), InArgs._Title.Get(), InArgs._ToolTipText.Get()) ] +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnCreateWidgetForAction(this, &SBlueprintSubPalette::OnCreateWidgetForAction) .OnActionDragged(this, &SBlueprintSubPalette::OnActionDragged) .OnCollectAllActions(this, &SBlueprintSubPalette::CollectAllActions) .OnContextMenuOpening(this, &SBlueprintSubPalette::ConstructContextMenuWidget) .OnCreateCustomRowExpander_Static(&LocalUtils::CreateCustomExpander, InArgs._ShowFavoriteToggles.Get()) ] ] ] ]
300 Записывает в CommandList значение MakeShareable(new FUICommandList)
302 Вызывает BindCommands(CommandList)
304 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
305 Вызывает ActionDatabase.OnEntryRemoved().AddSP(this, &SBlueprintSubPalette::OnDatabaseActionsRemoved)
306 Вызывает ActionDatabase.OnEntryUpdated().AddSP(this, &SBlueprintSubPalette::OnDatabaseActionsUpdated)
```

<a id="sym-1045179"></a>

## SBlueprintSubPalette::Construct::LocalUtils::CreateCustomExpander

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 253 · function

```
TSharedRef<SExpanderArrow> SBlueprintSubPalette::Construct::LocalUtils::CreateCustomExpander(const FCustomExpanderData & ActionMenuData,bool bShowFavoriteToggle)
```

AST · строки 253–265

```
255 Объявляет — TSharedPtr<SExpanderArrow> CustomExpander;
256 Если (bShowFavoriteToggle)
258   Вызывает SAssignNew(CustomExpander, SBlueprintActionMenuExpander, ActionMenuData)
260 Иначе
262   Вызывает SAssignNew(CustomExpander, SExpanderArrow, ActionMenuData.TableRow)
264 Возвращает CustomExpander.ToSharedRef()
```

<a id="sym-1045180"></a>

## SBlueprintSubPalette::GetBlueprint

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 310 · function

```
UBlueprint * SBlueprintSubPalette::GetBlueprint() const
```

AST · строки 310–318

```
312 Объявляет — UBlueprint* BlueprintBeingEdited = NULL;
313 Если (BlueprintEditorPtr.IsValid())
315   Записывает в BlueprintBeingEdited значение BlueprintEditorPtr.Pin()->GetBlueprintObj()
317 Возвращает BlueprintBeingEdited
```

<a id="sym-1045181"></a>

## SBlueprintSubPalette::GetSelectedAction

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 321 · function

```
TSharedPtr<FEdGraphSchemaAction> SBlueprintSubPalette::GetSelectedAction() const
```

AST · строки 321–327

```
323 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
324 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
326 Возвращает TSharedPtr<FEdGraphSchemaAction>( (SelectedActions.Num() > 0) ? SelectedActions[0] : NULL )
```

<a id="sym-1045182"></a>

## SBlueprintSubPalette::RefreshActionsList

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 334 · function

```
void SBlueprintSubPalette::RefreshActionsList(bool bPreserveExpansion)
```

AST · строки 334–341

```
337 Если ( !GIsPlayInEditorWorld )
339   Вызывает SGraphPalette::RefreshActionsList(bPreserveExpansion)
```

<a id="sym-1045183"></a>

## SBlueprintSubPalette::OnCreateWidgetForAction

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 344 · function

```
TSharedRef<SWidget> SBlueprintSubPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 344–347

```
346 Возвращает SNew(SBlueprintPaletteItem, InCreateData, BlueprintEditorPtr.Pin())
```

<a id="sym-1045184"></a>

## SBlueprintSubPalette::OnActionDragged

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 350 · function

```
FReply SBlueprintSubPalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 350–400

```
352 Если ( InActions.Num() > 0 && InActions[0].IsValid() )
354   Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction = InActions[0];
355   Объявляет — auto AnalyticsDelegate = FNodeCreationAnalytic::CreateStatic(&OnNodePlacement, BlueprintEditorPtr);
357   Объявляет — auto CanNodeBePlacedDelegate = FKismetDragDropAction::FCanBeDroppedDelegate::CreateStatic(&CanPaletteItemBePlaced);
359   Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2NewNode::StaticGetTypeId())
361     Возвращает FReply::Handled().BeginDragDrop(FKismetDragDropAction::New(InAction, AnalyticsDelegate, CanNodeBePlacedDelegate))
363   Иначе
363     Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
365       Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)InAction.Get();
366       Если (UClass* VarClass = VarAction->GetVariableClass())
368         Возвращает FReply::Handled().BeginDragDrop(FKismetVariableDragDropAction::New(InAction, VarAction->GetVariableName(), VarClass, AnalyticsDelegate))
371     Иначе
371       Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
373         Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)InAction.Get();
374         Если (UClass* VarClass = DelegateAction->GetDelegateClass())
376           Возвращает FReply::Handled().BeginDragDrop(FKismetDelegateDragDropAction::New(InAction, DelegateAction->GetDelegateName(), VarClass, AnalyticsDelegate))
379       Иначе
379         Если (InAction->GetTypeId() == FBlueprintDragDropMenuItem::StaticGetTypeId())
381           Объявляет — FBlueprintDragDropMenuItem* BlueprintAction = (FBlueprintDragDropMenuItem*)InAction.Get();
383           Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = BlueprintAction->OnDragged(AnalyticsDelegate);
384           Если (DragDropOp.IsValid())
386             Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
388           Иначе
390             Возвращает FReply::Handled().BeginDragDrop(FKismetDragDropAction::New(InAction, AnalyticsDelegate, CanNodeBePlacedDelegate))
393         Иначе
395           Возвращает FReply::Handled().BeginDragDrop(FKismetDragDropAction::New(InAction, AnalyticsDelegate, CanNodeBePlacedDelegate))
399 Возвращает FReply::Unhandled()
```

<a id="sym-1045185"></a>

## SBlueprintSubPalette::BindCommands

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 403 · function

```
void SBlueprintSubPalette::BindCommands(TSharedPtr<FUICommandList> CommandListIn) const
```

AST · строки 403–412

```
405 Вызывает FBlueprintPaletteCommands::Register()
406 Объявляет — FBlueprintPaletteCommands const& PaletteCommands = FBlueprintPaletteCommands::Get();
408 Вызывает CommandListIn->MapAction( PaletteCommands.RefreshPalette, FExecuteAction::CreateSP(const_cast<SBlueprintSubPalette*>(this), &SBlueprintSubPalette::RefreshActionsList, /*bPreserveExpansion =*/true) )
```

<a id="sym-1045186"></a>

## SBlueprintSubPalette::ConstructContextMenuWidget

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 415 · function

```
TSharedPtr<SWidget> SBlueprintSubPalette::ConstructContextMenuWidget() const
```

AST · строки 415–420

```
417 Объявляет — FMenuBuilder MenuBuilder(/* bInShouldCloseWindowAfterMenuSelection =*/true, CommandList);
418 Вызывает GenerateContextMenuEntries(MenuBuilder)
419 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1045187"></a>

## SBlueprintSubPalette::GenerateContextMenuEntries

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 423 · function

```
void SBlueprintSubPalette::GenerateContextMenuEntries(FMenuBuilder & MenuBuilder) const
```

AST · строки 423–427

```
425 Объявляет — FBlueprintPaletteCommands const& PaletteCommands = FBlueprintPaletteCommands::Get();
426 Вызывает MenuBuilder.AddMenuEntry(PaletteCommands.RefreshPalette)
```

<a id="sym-1045188"></a>

## SBlueprintSubPalette::RequestRefreshActionsList

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 430 · function

```
void SBlueprintSubPalette::RequestRefreshActionsList()
```

Выполняет присваивание bIsActiveTimerRegistered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в bIsActiveTimerRegistered значение true
```

<a id="sym-1045189"></a>

## SBlueprintSubPalette::OnDatabaseActionsUpdated

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 436 · function

```
void SBlueprintSubPalette::OnDatabaseActionsUpdated(UObject *)
```

Передаёт управление RequestRefreshActionsList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает RequestRefreshActionsList()
```

<a id="sym-1045190"></a>

## SBlueprintSubPalette::OnDatabaseActionsRemoved

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 442 · function

```
void SBlueprintSubPalette::OnDatabaseActionsRemoved(UObject * ActionsKey)
```

AST · строки 442–458

```
444 Объявляет — ULevelScriptBlueprint* RemovedLevelScript = Cast<ULevelScriptBlueprint>(ActionsKey);
445 Объявляет — bool const bAssumeDestroyingWorld = (RemovedLevelScript != nullptr);
447 Если (bAssumeDestroyingWorld)
452   Вызывает ForceRefreshActionList()
454 Иначе
456   Вызывает RequestRefreshActionsList()
```

<a id="sym-1045191"></a>

## SBlueprintSubPalette::Tick

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 460 · function

```
void SBlueprintSubPalette::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 460–473

```
462 Вызывает SGraphPalette::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
464 Если (bIsActiveTimerRegistered)
466   Объявляет — static FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
467   Если (!AssetRegistryModule.Get().IsLoadingAssets() && !AssetRegistryModule.Get().IsGathering() && !IsAsyncLoading())
469     Записывает в bIsActiveTimerRegistered значение false
470     Вызывает RefreshActionsList(true)
```

<a id="sym-1045192"></a>

## SBlueprintSubPalette::ForceRefreshActionList

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 480 · function

```
void SBlueprintSubPalette::ForceRefreshActionList()
```

Передаёт управление RefreshActionsList с аргументами /*bPreserveExpansion =*/true. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает RefreshActionsList(/*bPreserveExpansion =*/true)
```

<a id="sym-1045193"></a>

## SBlueprintSubPalette::ConstructHeadingWidget

Source/Editor/Kismet/Private/SBlueprintSubPalette.cpp, строка 486 · function

```
TSharedRef<SVerticalBox> SBlueprintSubPalette::ConstructHeadingWidget(FSlateBrush const * const Icon,FText const & TitleText,FText const & ToolTipText)
```

AST · строки 486–532

```
488 Объявляет — TSharedPtr<SToolTip> ToolTipWidget;
489 Вызывает SAssignNew(ToolTipWidget, SToolTip).Text(ToolTipText)
491 Объявляет — static FTextBlockStyle TitleStyle = FTextBlockStyle() .SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .SetColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f));
495 Возвращает SNew(SVerticalBox) .ToolTip(ToolTipWidget) // so we still get tooltip text for an empty SHorizontalBox .Visibility(EVisibility::Visible) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ SNew(SImage).Image(Icon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ SNew(STextBlock) .Text(TitleText) .TextStyle(&TitleStyle) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f, 0.f, 5.f) [ SNew(SBorder) // use the border's padding to actually create the horizontal line .Padding(1.f) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Separator"))) ]
```

<a id="sym-1045194"></a>

## SBlueprintSubPalette::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 35 · function

```
SBlueprintSubPalette::SLATE_BEGIN_ARGS(SBlueprintSubPalette)
```

AST · строки 35–39

```
36 Инициализирует — : _Title() , _Icon(FCoreStyle::Get().GetDefaultBrush()) , _ShowFavoriteToggles(false)
39 Пустое тело функции.
```

<a id="sym-1045195"></a>

## SBlueprintSubPalette::SLATE_ATTRIBUTE

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 41 · prototype

```
SBlueprintSubPalette::SLATE_ATTRIBUTE(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1045196"></a>

## SBlueprintSubPalette::Construct

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 56 · prototype

```
void SBlueprintSubPalette::Construct(const FArguments & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

Комментарий исходника

```
Creates a sub-palette widget for the blueprint palette UI (this serves as 
a base class for more specialized sub-palettes).

@param  InArgs				A set of slate arguments, defined above.
@param  InBlueprintEditor	A pointer to the blueprint editor that this palette belongs to.
```

<a id="sym-1045197"></a>

## SBlueprintSubPalette::GetBlueprint

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 64 · prototype

```
UBlueprint * SBlueprintSubPalette::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045180)

Комментарий исходника

```
Retrieves, from the owning blueprint-editor, the blueprint currently  
being worked on.

@return The blueprint currently being edited by this palette's blueprint-editor.
```

<a id="sym-1045198"></a>

## SBlueprintSubPalette::GetSelectedAction

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 71 · prototype

```
TSharedPtr<FEdGraphSchemaAction> SBlueprintSubPalette::GetSelectedAction() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045181)

Комментарий исходника

```
Retrieves the palette menu item currently selected by the user.

@return A pointer to the palette's currently selected action (NULL if a category is selected, or nothing at all)
```

<a id="sym-1045199"></a>

## SBlueprintSubPalette::RefreshActionsList

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 75 · prototype

```
void SBlueprintSubPalette::RefreshActionsList(bool bPreserveExpansion)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045182)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-1045200"></a>

## SBlueprintSubPalette::OnCreateWidgetForAction

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 76 · prototype

```
TSharedRef<SWidget> SBlueprintSubPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045183)

<a id="sym-1045201"></a>

## SBlueprintSubPalette::OnActionDragged

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 77 · prototype

```
FReply SBlueprintSubPalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045184)

<a id="sym-1045202"></a>

## SBlueprintSubPalette::BindCommands

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 86 · prototype

```
void SBlueprintSubPalette::BindCommands(TSharedPtr<FUICommandList> CommandListIn) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045185)

Комментарий исходника

```
A place to bind all context menu actions for this sub-palette. Sub-classes
can override this to bind their own specialized commands.

@param  CommandListIn	The command list to map your actions with.
```

<a id="sym-1045203"></a>

## SBlueprintSubPalette::ConstructHeadingWidget

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 97 · prototype

```
TSharedRef<SVerticalBox> SBlueprintSubPalette::ConstructHeadingWidget(FSlateBrush const * const Icon,FText const & TitleText,FText const & ToolTip)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045193)

Комментарий исходника

```
Constructs the slate header for the sub-palette. Inherited classes can 
override this to tack on their own headers.

@param  Icon			The icon, identifying this specific sub-palette.
@param  TitleText	A title identifying this sub-palette.
@param  ToolTip		A tooltip you want displayed when the user hovers over the heading.
@return A reference to the newly created vertical slate box containing the header.
```

<a id="sym-1045204"></a>

## SBlueprintSubPalette::GenerateContextMenuEntries

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 106 · prototype

```
void SBlueprintSubPalette::GenerateContextMenuEntries(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045187)

Комментарий исходника

```
An overridable method, that fills out the provided menu-builder with 
actions for this sub-palette's right-click context menu (sub-classes can
provide their own).

@param  MenuBuilder	The menu builder you want the sub-palette's actions added to.
```

<a id="sym-1045205"></a>

## SBlueprintSubPalette::RequestRefreshActionsList

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 109 · prototype

```
void SBlueprintSubPalette::RequestRefreshActionsList()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045188)

Комментарий исходника

```
Delegate to call to request a refresh
```

<a id="sym-1045206"></a>

## SBlueprintSubPalette::OnDatabaseActionsUpdated

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 111 · prototype

```
void SBlueprintSubPalette::OnDatabaseActionsUpdated(UObject * ActionsKey)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045189)

Комментарий исходника

```
Delegate handlers for when the blueprint database is updated (so we can release references and refresh the list)
```

<a id="sym-1045207"></a>

## SBlueprintSubPalette::OnDatabaseActionsRemoved

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 112 · prototype

```
void SBlueprintSubPalette::OnDatabaseActionsRemoved(UObject * ActionsKey)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045190)

<a id="sym-1045208"></a>

## SBlueprintSubPalette::Tick

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 114 · prototype

```
void SBlueprintSubPalette::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045191)

<a id="sym-1045209"></a>

## SBlueprintSubPalette::ForceRefreshActionList

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 121 · prototype

```
void SBlueprintSubPalette::ForceRefreshActionList()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045192)

Комментарий исходника

```
Immediately calls RefreshActionsList(), doesn't not defer until Tick() like RequestRefreshActionsList() does.
```

<a id="sym-1045210"></a>

## SBlueprintSubPalette::ConstructContextMenuWidget

Source/Editor/Kismet/Private/SBlueprintSubPalette.h, строка 130 · prototype

```
TSharedPtr<SWidget> SBlueprintSubPalette::ConstructContextMenuWidget() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045186)

Комментарий исходника

```
Constructs a slate widget for the right-click context menu in this 
palette. While this isn't virtual, sub-classes can override GenerateContextMenuEntries()
to provide their own specialized entries.

@return A pointer to the newly created menu widget.
```

<a id="sym-1045211"></a>

## FSCSDiff::FSCSDiff

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 36 · function

```
FSCSDiff::FSCSDiff(const UBlueprint * InBlueprint)
```

AST · строки 36–67

```
39 Записывает в Blueprint значение const_cast<UBlueprint*>(InBlueprint)
41 Если (!FBlueprintEditorUtils::SupportsConstructionScript(InBlueprint) || InBlueprint->SimpleConstructionScript == NULL)
43   Записывает в ContainerWidget значение SNew(SBox)
44   Завершает вызов без значения
47 Записывает в Inspector значение SNew(SKismetInspector) .HideNameArea(true) .ViewIdentifier(FName("BlueprintInspector")) .IsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([] { return false; }))
52 Записывает в ContainerWidget значение SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() [ SAssignNew(SubobjectEditor, SSubobjectBlueprintEditor) .ObjectContext(InBlueprint->GeneratedClass->GetDefaultObject<AActor>()) .AllowEditing(false) .HideComponentClassCombo(true) .OnSelectionUpdated(SSubobjectEditor::FOnSelectionUpdated::CreateRaw(this, &FSCSDiff::OnSCSEditorUpdateSelectionFromNodes)) .OnHighlightPropertyInDetailsView(SSubobjectBlueprintEditor::FOnHighlightPropertyInDetailsView::CreateRaw(this, &FSCSDiff::OnSCSEditorHighlightPropertyInDetailsView)) ] + SSplitter::Slot() [ Inspector.ToSharedRef() ]
```

<a id="sym-1045212"></a>

## FSCSDiff::FSCSDiff::__anonea6ad0340102

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 50 · function

```
FSCSDiff::FSCSDiff::__anonea6ad0340102
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает false
```

<a id="sym-1045213"></a>

## FSCSDiff::HighlightProperty

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 69 · function

```
void FSCSDiff::HighlightProperty(FName VarName,FPropertySoftPath Property)
```

AST · строки 69–76

```
71 Если (SubobjectEditor.IsValid())
73   Вызывает check(VarName != FName())
74   Вызывает SubobjectEditor->HighlightTreeNode(VarName, FPropertyPath())
```

<a id="sym-1045214"></a>

## FSCSDiff::TreeWidget

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 78 · function

```
TSharedRef<SWidget> FSCSDiff::TreeWidget()
```

Возвращает результат ContainerWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает ContainerWidget.ToSharedRef()
```

<a id="sym-1045215"></a>

## GetDisplayedHierarchyRecursive

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 83 · function

```
void GetDisplayedHierarchyRecursive(UBlueprint * Blueprint,TArray<int32> & TreeAddress,const FSubobjectDataHandle & Node,TArray<FSCSResolvedIdentifier> & OutResult)
```

AST · строки 83–102

```
85 Объявляет — FSubobjectData* NodeData = Node.GetData();
86 Если (!NodeData)
88   Завершает вызов без значения
91 Объявляет — FSCSIdentifier Identifier = { NodeData->GetVariableName(), TreeAddress };
92 Объявляет — FSCSResolvedIdentifier ResolvedIdentifier = { Identifier, NodeData->GetObjectForBlueprint<UActorComponent>(Blueprint) };
93 Вызывает OutResult.Push(ResolvedIdentifier)
95 Объявляет — const TArray<FSubobjectDataHandle>& Children = NodeData->GetChildrenHandles();
96 Цикл — for (int32 Iter = 0; Iter != Children.Num(); ++Iter)
98   Вызывает TreeAddress.Push(Iter)
99   Вызывает GetDisplayedHierarchyRecursive(Blueprint, TreeAddress, Children[Iter], OutResult)
100   Вызывает TreeAddress.Pop()
```

<a id="sym-1045216"></a>

## FSCSDiff::GetDisplayedHierarchy

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 104 · function

```
TArray<FSCSResolvedIdentifier> FSCSDiff::GetDisplayedHierarchy() const
```

AST · строки 104–120

```
106 Объявляет — TArray< FSCSResolvedIdentifier > Ret;
108 Если (SubobjectEditor.IsValid() && SubobjectEditor->GetRootNodes().Num() > 0)
110   Объявляет — const TArray<FSubobjectEditorTreeNodePtrType>& RootNodes = SubobjectEditor->GetRootNodes();
111   Цикл — for (int32 Iter = 0; Iter != RootNodes.Num(); ++Iter)
113     Объявляет — TArray< int32 > TreeAddress;
114     Вызывает TreeAddress.Push(Iter)
115     Вызывает GetDisplayedHierarchyRecursive(Blueprint, TreeAddress, RootNodes[Iter]->GetDataHandle(), Ret)
119 Возвращает Ret
```

<a id="sym-1045217"></a>

## FSCSDiff::OnSCSEditorUpdateSelectionFromNodes

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 122 · function

```
void FSCSDiff::OnSCSEditorUpdateSelectionFromNodes(const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

AST · строки 122–142

```
124 Объявляет — FText InspectorTitle = FText::GetEmpty();
125 Объявляет — TArray<UObject*> InspectorObjects;
126 Вызывает InspectorObjects.Empty(SelectedNodes.Num())
127 Цикл — for (auto NodeIt = SelectedNodes.CreateConstIterator(); NodeIt; ++NodeIt)
129   Объявляет — auto NodePtr = *NodeIt;
130   Если (NodePtr.IsValid() && NodePtr->GetDataSource()->CanEdit())
132     Записывает в InspectorTitle значение FText::FromString(NodePtr->GetDisplayString())
133     Вызывает InspectorObjects.Add(const_cast<UObject*>(NodePtr->GetDataSource()->GetObjectForBlueprint(Blueprint)))
137 Если ( Inspector.IsValid() )
139   Объявляет — SKismetInspector::FShowDetailsOptions Options(InspectorTitle, true);
140   Вызывает Inspector->ShowDetailsForObjects(InspectorObjects, Options)
```

<a id="sym-1045218"></a>

## FSCSDiff::OnSCSEditorHighlightPropertyInDetailsView

Source/Editor/Kismet/Private/SCSDiff.cpp, строка 144 · function

```
void FSCSDiff::OnSCSEditorHighlightPropertyInDetailsView(const FPropertyPath & InPropertyPath)
```

AST · строки 144–150

```
146 Если ( Inspector.IsValid() )
148   Вызывает Inspector->GetPropertyView()->HighlightProperty(InPropertyPath)
```

<a id="sym-1045219"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 85 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSCSEditorViewport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1045220"></a>

## __anond12e37610111::DrawAngles

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 92 · function

```
void __anond12e37610111::DrawAngles(FCanvas * Canvas,int32 XPos,int32 YPos,EAxisList::Type ManipAxis,UE::Widget::EWidgetMode MoveMode,const FRotator & Rotation,const FVector & Translation)
```

AST · строки 92–134

```
94 Объявляет — FString OutputString(TEXT(""));
95 Если (MoveMode == UE::Widget::WM_Rotate && Rotation.IsZero() == false)
98   Объявляет — const FVector EulerAngles = Rotation.Euler();
99   Если (ManipAxis == EAxisList::X)
101     Обновляет OutputString операцией += с FString::Printf(TEXT("Roll: %0.2f"), EulerAngles.X)
103   Иначе
103     Если (ManipAxis == EAxisList::Y)
105       Обновляет OutputString операцией += с FString::Printf(TEXT("Pitch: %0.2f"), EulerAngles.Y)
107     Иначе
107       Если (ManipAxis == EAxisList::Z)
109         Обновляет OutputString операцией += с FString::Printf(TEXT("Yaw: %0.2f"), EulerAngles.Z)
112 Иначе
112   Если (MoveMode == UE::Widget::WM_Translate && Translation.IsZero() == false)
115     Если (ManipAxis == EAxisList::X)
117       Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.X)
119     Иначе
119       Если (ManipAxis == EAxisList::Y)
121         Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.Y)
123       Иначе
123         Если (ManipAxis == EAxisList::Z)
125           Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.Z)
129 Если (OutputString.Len() > 0)
131   Объявляет — FCanvasTextItem TextItem( FVector2D(XPos, YPos), FText::FromString( OutputString ), GEngine->GetSmallFont(), FLinearColor::White );
132   Вызывает Canvas->DrawItem( TextItem )
```

<a id="sym-1045221"></a>

## __anond12e37610111::IsMovableParentNodeSelected

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 137 · function

```
bool __anond12e37610111::IsMovableParentNodeSelected(const FSubobjectEditorTreeNodePtrType & NodePtr,const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

AST · строки 137–160

```
139 Если (NodePtr.IsValid())
142   Объявляет — FSubobjectEditorTreeNodePtrType ParentNodePtr = NodePtr->GetParent();
143   Объявляет — const FSubobjectData* ParentData = ParentNodePtr.IsValid() ? ParentNodePtr->GetDataSource() : nullptr;
144   Если (ParentData && !ParentData->IsRootComponent())
146     Если (SelectedNodes.Contains(ParentNodePtr))
149       Возвращает true
151     Иначе
154       Возвращает IsMovableParentNodeSelected(ParentNodePtr, SelectedNodes)
159 Возвращает false
```

<a id="sym-1045222"></a>

## FSCSEditorViewportClient::FSCSEditorViewportClient

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 166 · function

```
FSCSEditorViewportClient::FSCSEditorViewportClient(TWeakPtr<FBlueprintEditor> & InBlueprintEditorPtr,FPreviewScene * InPreviewScene,const TSharedRef<SSCSEditorViewport> & InSCSEditorViewport,FEditorModeTools * InModeTools)
```

AST · строки 166–211

```
167 Инициализирует — : FEditorViewportClient(InModeTools, InPreviewScene, StaticCastSharedRef<SEditorViewport>(InSCSEditorViewport)) , BlueprintEditorPtr(InBlueprintEditorPtr) , PreviewActorBounds(ForceInitToZero) , bIsManipulating(false) , ScopedTransaction(NULL) , bIsSimulateEnabled(false)
174 Записывает в WidgetMode значение UE::Widget::WM_Translate
175 Записывает в WidgetCoordSystem значение COORD_Local
176 Вызывает EngineShowFlags.DisableAdvancedFeatures()
178 Вызывает check(Widget)
179 Вызывает Widget->SetSnapEnabled(true)
182 Вызывает EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
185 Записывает в DrawHelper.bDrawGrid значение GetDefault<UEditorPerProjectUserSettings>()->bSCSEditorShowGrid
188 Записывает в EditorFloorComp значение NewObject<UStaticMeshComponent>(GetTransientPackage(), TEXT("EditorFloorComp"))
190 Объявляет — UStaticMesh* FloorMesh = LoadObject<UStaticMesh>(NULL, TEXT("/Engine/EditorMeshes/PhAT_FloorBox.PhAT_FloorBox"), NULL, LOAD_None, NULL);
191 Если (ensure(FloorMesh))
193   Вызывает EditorFloorComp->SetStaticMesh(FloorMesh)
196 Объявляет — UMaterial* Material = LoadObject<UMaterial>(NULL, TEXT("/Engine/EditorMaterials/PersonaFloorMat.PersonaFloorMat"), NULL, LOAD_None, NULL);
197 Если (ensure(Material))
199   Вызывает EditorFloorComp->SetMaterial(0, Material)
202 Вызывает EditorFloorComp->SetRelativeScale3D(FVector(3.f, 3.f, 1.f))
203 Вызывает EditorFloorComp->SetVisibility(GetDefault<UEditorPerProjectUserSettings>()->bSCSEditorShowFloor)
204 Вызывает EditorFloorComp->SetCollisionEnabled(GetDefault<UEditorPerProjectUserSettings>()->bSCSEditorShowFloor? ECollisionEnabled::QueryAndPhysics : ECollisionEnabled::NoCollision)
205 Вызывает PreviewScene->AddComponent(EditorFloorComp, FTransform::Identity)
208 Вызывает PreviewScene->GetWorld()->SetBegunPlay(false)
210 Вызывает PreviewScene->SetSkyCubemap(GUnrealEd->GetThumbnailManager()->AmbientCubemap)
```

<a id="sym-1045223"></a>

## FSCSEditorViewportClient::~FSCSEditorViewportClient

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 213 · function

```
FSCSEditorViewportClient::~FSCSEditorViewportClient()
```

Передаёт управление EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–217

```
216 Вызывает EndTransaction()
```

<a id="sym-1045224"></a>

## FSCSEditorViewportClient::Tick

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 219 · function

```
void FSCSEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 219–263

```
221 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
224 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = BlueprintEditorPtr.Pin()->GetSubobjectEditor();
225 Объявляет — AActor* PreviewActor = GetPreviewActor();
226 Если (PreviewActor != nullptr)
228   Перебор — for (UActorComponent* Component : PreviewActor->GetComponents())
230     Если (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component))
232       Если (!PrimComponent->SelectionOverrideDelegate.IsBound())
234         Вызывает SubobjectEditor->SetSelectionOverride(PrimComponent)
239 Иначе
241   Вызывает InvalidatePreview(false)
245 Если (!GIntraFrameDebuggingGameThread)
248   Если (PreviewActor != BlueprintEditorPtr.Pin()->GetBlueprintObj()->SimpleConstructionScript->GetComponentEditorActorInstance())
250     Вызывает BlueprintEditorPtr.Pin()->GetBlueprintObj()->SimpleConstructionScript->SetComponentEditorActorInstance(PreviewActor)
254   Если (bIsSimulateEnabled && GEditor->PlayWorld == NULL && !GEditor->bIsSimulatingInEditor)
256     Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_All : LEVELTICK_TimeOnly, DeltaSeconds)
258   Иначе
260     Вызывает PreviewScene->GetWorld()->Tick(IsRealtime() ? LEVELTICK_ViewportsOnly : LEVELTICK_TimeOnly, DeltaSeconds)
```

<a id="sym-1045225"></a>

## FSCSEditorViewportClient::Draw

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 265 · function

```
void FSCSEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 265–292

```
267 Вызывает FEditorViewportClient::Draw(View, PDI)
269 Объявляет — bool bHitTesting = PDI->IsHitTesting();
270 Объявляет — AActor* PreviewActor = GetPreviewActor();
271 Если (PreviewActor)
273   Если (GUnrealEd != nullptr)
275     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
276     Перебор — for(FSubobjectEditorTreeNodePtrType SelectedNode : SelectedNodes)
278       Объявляет — const FSubobjectData* Data = SelectedNode->GetDataSource();
279       Объявляет — const UActorComponent* Comp = Data ? Data->FindComponentInstanceInActor(PreviewActor) : nullptr;
280       Если (Comp != nullptr && Comp->IsRegistered())
283         Объявляет — TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(Comp->GetClass());
284         Если (Visualizer.IsValid())
286           Вызывает Visualizer->DrawVisualization(Comp, View, PDI)
```

<a id="sym-1045226"></a>

## FSCSEditorViewportClient::DrawCanvas

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 294 · function

```
void FSCSEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 294–357

```
296 Объявляет — AActor* PreviewActor = GetPreviewActor();
297 Если (PreviewActor)
299   Если (GUnrealEd != nullptr)
301     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
302     Перебор — for(FSubobjectEditorTreeNodePtrType SelectedNode : SelectedNodes)
304       Объявляет — const FSubobjectData* Data = SelectedNode->GetDataSource();
305       Объявляет — const UActorComponent* Comp = Data ? Data->FindComponentInstanceInActor(PreviewActor) : nullptr;
307       Если (Comp != nullptr && Comp->IsRegistered())
310         Объявляет — TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(Comp->GetClass());
311         Если (Visualizer.IsValid())
313           Вызывает Visualizer->DrawVisualizationHUD(Comp, &InViewport, &View, &Canvas)
319   Объявляет — TGuardValue<bool> AutoRestore(GAllowActorScriptExecutionInEditor, true);
321   Объявляет — const int32 HalfX = Viewport->GetSizeXY().X / 2;
322   Объявляет — const int32 HalfY = Viewport->GetSizeXY().Y / 2;
324   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
326   Если (bIsManipulating && SelectedNodes.Num() > 0)
328     Объявляет — const FSubobjectData* Data = SelectedNodes[0]->GetDataSource();
329     Объявляет — const USceneComponent* SceneComp = Data ? Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)) : nullptr;
330     Если (SceneComp)
332       Объявляет — const FVector WidgetLocation = GetWidgetLocation();
333       Объявляет — const FPlane Proj = View.Project(WidgetLocation);
334       Если (Proj.W > 0.0f)
336         Объявляет — const int32 XPos = static_cast<int32>(HalfX + (HalfX * Proj.X));
337         Объявляет — const int32 YPos = static_cast<int32>(HalfY + (HalfY * Proj.Y * -1.0));
338         Вызывает DrawAngles(&Canvas, XPos, YPos, GetCurrentWidgetAxis(), GetWidgetMode(), GetWidgetCoordSystem().Rotator(), WidgetLocation)
345 Объявляет — const TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
346 Если (BlueprintEditor.IsValid())
348   Если (FEditorViewportSelectabilityBridge* SelectabilityBridge = BlueprintEditor->GetViewportSelectabilityBridge())
350     Если (SelectabilityBridge->IsViewportSelectionLimited())
352       Объявляет — const FText SelectionLimitedText = SelectabilityBridge->GetViewportSelectionLimitedText();
353       Вызывает FEditorViewportSelectability::DrawEnabledTextNotice(&Canvas, SelectionLimitedText)
```

<a id="sym-1045227"></a>

## FSCSEditorViewportClient::InputKey

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 359 · function

```
bool FSCSEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 359–369

```
361 Объявляет — bool bHandled = GUnrealEd->ComponentVisManager.HandleInputKey(this, EventArgs.Viewport, EventArgs.Key, EventArgs.Event);
363 Если (!bHandled)
365   Записывает в bHandled значение FEditorViewportClient::InputKey(EventArgs)
368 Возвращает bHandled
```

<a id="sym-1045228"></a>

## FSCSEditorViewportClient::MouseMove

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 371 · function

```
void FSCSEditorViewportClient::MouseMove(FViewport * InViewport,int32 InX,int32 InY)
```

AST · строки 371–377

```
373 Объявляет — HHitProxy* const HitResult = InViewport ? InViewport->GetHitProxy(InX, InY) : nullptr;
374 Вызывает UpdateHoverFromHitProxy(HitResult)
376 Возвращает FEditorViewportClient::MouseMove(InViewport, InX, InY)
```

<a id="sym-1045229"></a>

## FSCSEditorViewportClient::GetCursor

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 379 · function

```
EMouseCursor::Type FSCSEditorViewportClient::GetCursor(FViewport * InViewport,int32 InX,int32 InY)
```

AST · строки 379–387

```
381 Если (MouseCursor.IsSet())
383   Возвращает MouseCursor.GetValue()
386 Возвращает FEditorViewportClient::GetCursor(InViewport, InX, InY)
```

<a id="sym-1045230"></a>

## FSCSEditorViewportClient::ProcessClick

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 389 · function

```
void FSCSEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 389–508

```
391 Объявляет — const FViewportClick Click(&View, this, Key, Event, HitX, HitY);
393 Если (!HitProxy)
395   Если (const TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin())
397     Если (const TSharedPtr<SSubobjectEditor> SubobjectEditor = BlueprintEditor->GetSubobjectEditor())
400       Вызывает SubobjectEditor->ClearSelection()
403   Завершает вызов без значения
406 Если (HitProxy->IsA(HInstancedStaticMeshInstance::StaticGetType()))
408   Объявляет — HInstancedStaticMeshInstance* InstancedStaticMeshInstanceProxy = ((HInstancedStaticMeshInstance*)HitProxy);
410   Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditorPtr.Pin()->CustomizeSubobjectEditor(InstancedStaticMeshInstanceProxy->Component);
411   Если (Customization.IsValid() && Customization->HandleViewportClick(AsShared(), View, HitProxy, Key, Event, HitX, HitY))
413     Вызывает Invalidate()
416   Завершает вызов без значения
419 Если (HitProxy->IsA(HWidgetAxis::StaticGetType()))
421   Объявляет — const bool bOldModeWidgets1 = EngineShowFlags.ModeWidgets;
422   Объявляет — const bool bOldModeWidgets2 = View.Family->EngineShowFlags.ModeWidgets;
424   Вызывает EngineShowFlags.SetModeWidgets(false)
425   Объявляет — FSceneViewFamily* SceneViewFamily = const_cast<FSceneViewFamily*>(View.Family);
426   Вызывает SceneViewFamily->EngineShowFlags.SetModeWidgets(false)
427   Объявляет — bool bWasWidgetDragging = Widget->IsDragging();
428   Вызывает Widget->SetDragging(false)
432   Вызывает Viewport->InvalidateHitProxy()
435   Объявляет — HHitProxy* HitProxyWithoutAxisWidgets = Viewport->GetHitProxy(HitX, HitY);
436   Если (HitProxyWithoutAxisWidgets != NULL && !HitProxyWithoutAxisWidgets->IsA(HWidgetAxis::StaticGetType()))
439     Вызывает ProcessClick(View, HitProxyWithoutAxisWidgets, Key, Event, HitX, HitY)
443   Вызывает EngineShowFlags.SetModeWidgets(bOldModeWidgets1)
444   Вызывает SceneViewFamily->EngineShowFlags.SetModeWidgets(bOldModeWidgets2)
446   Вызывает Widget->SetDragging(bWasWidgetDragging)
450   Вызывает Viewport->InvalidateHitProxy()
451   Завершает вызов без значения
454 Если (GUnrealEd->ComponentVisManager.HandleClick(this, HitProxy, Click))
457   Завершает вызов без значения
460 Если (HitProxy->IsA(HActor::StaticGetType()))
462   Объявляет — HActor* ActorProxy = (HActor*)HitProxy;
463   Объявляет — AActor* PreviewActor = GetPreviewActor();
464   Если (ActorProxy && ActorProxy->Actor && ActorProxy->PrimComponent)
466     Объявляет — const USceneComponent* SelectedCompInstance = nullptr;
468     Если (ActorProxy->Actor == PreviewActor)
470       Объявляет — const UPrimitiveComponent* TestComponent = ActorProxy->PrimComponent;
471       Если (ActorProxy->Actor->GetComponents().Contains(TestComponent) && IsObjectSelectableInViewport(const_cast<UPrimitiveComponent*>(TestComponent)))
474         Записывает в SelectedCompInstance значение TestComponent
477     Иначе
477       Если (ActorProxy->Actor->IsChildActor())
479         Объявляет — AActor* TestActor = ActorProxy->Actor;
480         Цикл с условием — while (TestActor->GetParentActor()->IsChildActor())
482           Записывает в TestActor значение TestActor->GetParentActor()
485         Если (TestActor->GetParentActor() == PreviewActor)
487           Записывает в SelectedCompInstance значение TestActor->GetParentComponent()
491     Если (SelectedCompInstance)
493       Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditorPtr.Pin()->CustomizeSubobjectEditor(SelectedCompInstance);
494       Если (!(Customization.IsValid() && Customization->HandleViewportClick(AsShared(), View, HitProxy, Key, Event, HitX, HitY)))
496         Объявляет — const bool bIsCtrlKeyDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
497         Если (BlueprintEditorPtr.IsValid())
500           Вызывает BlueprintEditorPtr.Pin()->FindAndSelectSubobjectEditorTreeNode(SelectedCompInstance, bIsCtrlKeyDown)
506   Вызывает Invalidate()
```

<a id="sym-1045231"></a>

## FSCSEditorViewportClient::InputWidgetDelta

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 520 · function

```
bool FSCSEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

AST · строки 520–755

```
522 Объявляет — bool bHandled = false;
523 Если (bIsManipulating && CurrentAxis != EAxisList::None)
525   Записывает в bHandled значение true
526   Объявляет — AActor* PreviewActor = GetPreviewActor();
527   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
528   Если (PreviewActor && BlueprintEditor.IsValid())
530     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
531     Если (SelectedNodes.Num() > 0)
533       Объявляет — FVector ModifiedScale = Scale;
536       Если (!Scale.IsNearlyZero())
538         Вызывает FSnappingUtils::AdjustPercentageBasedScale(ModifiedScale)
540       Иначе
542         Записывает в ModifiedScale значение FVector::ZeroVector
547       Объявляет — bool bNeedsRerunConstructionScripts = false;
549       Объявляет — TArray<FTemplateComponentMoved> TemplateComponentsMoved;
550       Объявляет — TArray<UActorComponent*> ActorComponentsMoved;
551       Вызывает TemplateComponentsMoved.Reserve(SelectedNodes.Num())
553       Цикл — for (int32 SelectedNodeIndex = 0; SelectedNodeIndex < SelectedNodes.Num(); SelectedNodeIndex++)
555         Объявляет — const FSubobjectEditorTreeNodePtrType& SelectedNodePtr = SelectedNodes[SelectedNodeIndex];
556         Объявляет — const FSubobjectData* Data = SelectedNodePtr->GetDataSource();
558         Объявляет — const bool bCanEdit = GUnrealEd->ComponentVisManager.IsActive() || (Data && !Data->IsRootComponent() && !IsMovableParentNodeSelected(SelectedNodePtr, SelectedNodes));
561         Если (bCanEdit)
563           Если (GUnrealEd->ComponentVisManager.HandleInputDelta(this, InViewport, Drag, Rot, Scale))
565             Вызывает GUnrealEd->RedrawLevelEditingViewports()
566             Вызывает Invalidate()
567             Возвращает true
571           Объявляет — USceneComponent* SceneComp = const_cast<USceneComponent*>(Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)));
572           Объявляет — USceneComponent* SelectedTemplate = const_cast<USceneComponent*>(Cast<USceneComponent>(Data->GetObjectForBlueprint(BlueprintEditor->GetBlueprintObj())));
573           Если (SceneComp && SelectedTemplate)
576             Объявляет — FVector OldRelativeLocation = SelectedTemplate->GetRelativeLocation();
577             Объявляет — FRotator OldRelativeRotation = SelectedTemplate->GetRelativeRotation();
578             Объявляет — FVector OldRelativeScale3D = SelectedTemplate->GetRelativeScale3D();
581             Вызывает FComponentEditorUtils::AdjustComponentDelta(SceneComp, Drag, Rot)
583             Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditor->CustomizeSubobjectEditor(SceneComp);
584             Если (Customization.IsValid() && Customization->HandleViewportDrag(SceneComp, SelectedTemplate, Drag, Rot, ModifiedScale, GetWidgetLocation()))
588             Иначе
592               Вызывает GEditor->ApplyDeltaToComponent( SelectedTemplate, true, &Drag, &Rot, &ModifiedScale, SelectedTemplate->GetRelativeLocation())
601             Объявляет — UBlueprint* PreviewBlueprint = UBlueprint::GetBlueprintFromClass(PreviewActor->GetClass());
602             Если (PreviewBlueprint != nullptr)
605               Если (PreviewBlueprint && PreviewBlueprint->bRunConstructionScriptOnDrag)
607                 Записывает в bNeedsRerunConstructionScripts значение true
610               Объявляет — FTemplateComponentMoved& ComponentMoved = TemplateComponentsMoved[TemplateComponentsMoved.AddUninitialized()];
611               Записывает в ComponentMoved.SelectedNodeIndex значение SelectedNodeIndex
612               Записывает в ComponentMoved.SceneComp значение SceneComp
613               Записывает в ComponentMoved.SelectedTemplate значение SelectedTemplate
614               Записывает в ComponentMoved.OldRelativeLocation значение OldRelativeLocation
615               Записывает в ComponentMoved.OldRelativeRotation значение OldRelativeRotation
616               Записывает в ComponentMoved.OldRelativeScale3D значение OldRelativeScale3D
619               Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SceneComp);
620               Если (StaticMeshComponent)
622                 Вызывает ActorComponentsMoved.Add(StaticMeshComponent)
632       Объявляет — FStaticMeshComponentBulkReregisterContext ReregisterContext(GetScene(), ActorComponentsMoved);
635       Объявляет — UBlueprintGeneratedClass* PreviewBlueprint = Cast<UBlueprintGeneratedClass>(PreviewActor->GetClass());
636       Объявляет — USimpleConstructionScript* SCS = nullptr;
637       Если (PreviewBlueprint && PreviewBlueprint->SimpleConstructionScript)
639         Записывает в SCS значение PreviewBlueprint->SimpleConstructionScript
643         Вызывает ReregisterContext.AddSimpleConstructionScript(SCS)
646         Вызывает SCS->CreateNameToSCSNodeMap()
649       Если (bNeedsRerunConstructionScripts)
651         Вызывает PreviewActor->RerunConstructionScripts()
655         Перебор — for (FTemplateComponentMoved& Moved : TemplateComponentsMoved)
657           Объявляет — const FSubobjectEditorTreeNodePtrType& SelectedNodePtr = SelectedNodes[Moved.SelectedNodeIndex];
658           Объявляет — const FSubobjectData* Data = SelectedNodePtr->GetDataSource();
660           Записывает в Moved.SceneComp значение const_cast<USceneComponent*>(Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)))
665       Объявляет — TArray<UObject*> ArchetypeSearchObjects;
666       Вызывает ArchetypeSearchObjects.Reserve(TemplateComponentsMoved.Num())
668       Перебор — for (FTemplateComponentMoved& Moved : TemplateComponentsMoved)
670         Вызывает Moved.SceneComp->PostEditComponentMove(true)
673         Объявляет — UPhysicsConstraintComponent* ConstraintComp = Cast<UPhysicsConstraintComponent>(Moved.SceneComp);
674         Объявляет — UPhysicsConstraintComponent* TemplateComp = Cast<UPhysicsConstraintComponent>(Moved.SelectedTemplate);
675         Если (ConstraintComp && TemplateComp)
677           Вызывает TemplateComp->ConstraintInstance.CopyConstraintGeometryFrom(&ConstraintComp->ConstraintInstance)
681         Если (Moved.SelectedTemplate->HasAnyFlags(RF_ArchetypeObject))
684           Вызывает ArchetypeSearchObjects.Add(Moved.SelectedTemplate)
686         Иначе
686           Если (UObject* Outer = Moved.SelectedTemplate->GetOuter())
689             Вызывает ArchetypeSearchObjects.Add(Outer)
691           Иначе
694             Вызывает ArchetypeSearchObjects.Add(nullptr)
699       Объявляет — TArray<TArray<UObject*>> ArchetypeInstancesList;
700       Вызывает ObjectTools::BatchGetArchetypeInstances(ArchetypeSearchObjects, ArchetypeInstancesList)
703       Цикл — for (int32 ObjectIndex = 0; ObjectIndex < TemplateComponentsMoved.Num(); ObjectIndex++)
706         Объявляет — TArray<UObject*>& ArchetypeInstances = ArchetypeInstancesList[ObjectIndex];
707         Если (ArchetypeInstances.Num())
709           Объявляет — FTemplateComponentMoved& Moved = TemplateComponentsMoved[ObjectIndex];
710           Если (Moved.SelectedTemplate->HasAnyFlags(RF_ArchetypeObject))
713             Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
715               Объявляет — USceneComponent* SceneComp = Cast<USceneComponent>(ArchetypeInstances[InstanceIndex]);
716               Если (SceneComp != nullptr)
718                 Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeLocation_DirectMutable(), Moved.OldRelativeLocation, Moved.SelectedTemplate->GetRelativeLocation())
719                 Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeRotation_DirectMutable(), Moved.OldRelativeRotation, Moved.SelectedTemplate->GetRelativeRotation())
720                 Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeScale3D_DirectMutable(), Moved.OldRelativeScale3D, Moved.SelectedTemplate->GetRelativeScale3D())
724           Иначе
727             Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
729               Объявляет — USceneComponent* SceneComp = static_cast<USceneComponent*>(FindObjectWithOuter(ArchetypeInstances[InstanceIndex], Moved.SelectedTemplate->GetClass(), Moved.SelectedTemplate->GetFName()));
730               Если (SceneComp)
732                 Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeLocation_DirectMutable(), Moved.OldRelativeLocation, Moved.SelectedTemplate->GetRelativeLocation())
733                 Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeRotation_DirectMutable(), Moved.OldRelativeRotation, Moved.SelectedTemplate->GetRelativeRotation())
734                 Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComp, SceneComp->GetRelativeScale3D_DirectMutable(), Moved.OldRelativeScale3D, Moved.SelectedTemplate->GetRelativeScale3D())
741       Если (SCS)
743         Вызывает SCS->RemoveNameToSCSNodeMap()
747       Вызывает GUnrealEd->RedrawLevelEditingViewports()
751   Вызывает Invalidate()
754 Возвращает bHandled
```

<a id="sym-1045232"></a>

## FSCSEditorViewportClient::TrackingStarted

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 757 · function

```
void FSCSEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 757–763

```
759 Если ( !bIsManipulating && bIsDraggingWidget )
761   Вызывает HandleBeginTransform()
```

<a id="sym-1045233"></a>

## FSCSEditorViewportClient::TrackingStopped

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 765 · function

```
void FSCSEditorViewportClient::TrackingStopped()
```

AST · строки 765–771

```
767 Если ( bIsManipulating )
769   Вызывает HandleEndTransform()
```

<a id="sym-1045234"></a>

## FSCSEditorViewportClient::BeginTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 773 · function

```
bool FSCSEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

Возвращает результат HandleBeginTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает HandleBeginTransform()
```

<a id="sym-1045235"></a>

## FSCSEditorViewportClient::EndTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 778 · function

```
bool FSCSEditorViewportClient::EndTransform(const FGizmoState & InState)
```

Возвращает результат HandleEndTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает HandleEndTransform()
```

<a id="sym-1045236"></a>

## FSCSEditorViewportClient::HandleBeginTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 783 · function

```
bool FSCSEditorViewportClient::HandleBeginTransform()
```

AST · строки 783–797

```
785 Если (!bIsManipulating)
788   Вызывает GEditor->DisableDeltaModification(true)
791   Вызывает BeginTransaction( NSLOCTEXT("UnrealEd", "ModifyComponents", "Modify Component(s)") )
792   Записывает в bIsManipulating значение true
793   Возвращает true
796 Возвращает false
```

<a id="sym-1045237"></a>

## FSCSEditorViewportClient::HandleEndTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 799 · function

```
bool FSCSEditorViewportClient::HandleEndTransform()
```

AST · строки 799–825

```
801 Если (bIsManipulating)
804   Объявляет — AActor* PreviewActor = GetPreviewActor();
805   Если (PreviewActor != nullptr)
807     Объявляет — UBlueprint* PreviewBlueprint = UBlueprint::GetBlueprintFromClass(PreviewActor->GetClass());
808     Если (PreviewBlueprint != nullptr && !PreviewBlueprint->bRunConstructionScriptOnDrag)
810       Вызывает PreviewActor->RerunConstructionScripts()
815   Записывает в bIsManipulating значение false
816   Вызывает EndTransaction()
819   Вызывает GEditor->DisableDeltaModification(false)
821   Возвращает true
824 Возвращает false
```

<a id="sym-1045238"></a>

## FSCSEditorViewportClient::GetWidgetMode

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 827 · function

```
UE::Widget::EWidgetMode FSCSEditorViewportClient::GetWidgetMode() const
```

AST · строки 827–882

```
830 Объявляет — UE::Widget::EWidgetMode ReturnWidgetMode = UE::Widget::WM_None;
832 Объявляет — AActor* PreviewActor = GetPreviewActor();
833 Если (!bIsSimulateEnabled && PreviewActor)
835   Объявляет — const TSharedPtr<FBlueprintEditor> BluePrintEditor = BlueprintEditorPtr.Pin();
836   Если (BluePrintEditor.IsValid())
838     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
840     Если (BluePrintEditor->GetSubobjectEditor()->GetSceneRootNode().IsValid())
842       Объявляет — TArray<FSubobjectEditorTreeNodePtrType> RootNodes = BluePrintEditor->GetSubobjectEditor()->GetRootNodes();
844       Если (GUnrealEd->ComponentVisManager.IsActive() && GUnrealEd->ComponentVisManager.IsVisualizingArchetype())
848         Записывает в ReturnWidgetMode значение WidgetMode
850       Иначе
854         Перебор — for(FSubobjectEditorTreeNodePtrType CurrentNodePtr : SelectedNodes)
856           Если (CurrentNodePtr.IsValid())
858             Объявляет — FSubobjectData* Data = CurrentNodePtr->GetDataSource();
859             Если (Data && Data->CanEdit())
861               Объявляет — const bool bIsNotRootComponent = !RootNodes.Contains(CurrentNodePtr) && !Data->IsRootComponent();
862               Объявляет — const bool bIsISM = Data->GetObject<UInstancedStaticMeshComponent>() && CastChecked<UInstancedStaticMeshComponent>(Data->FindComponentInstanceInActor(GetPreviewActor()))->SelectedInstances.Contains(true);
865               Объявляет — const bool bHasInstanceInActor = Data->FindComponentInstanceInActor(PreviewActor) != nullptr;
867               Если ((bIsNotRootComponent || bIsISM) && bHasInstanceInActor)
870                 Записывает в ReturnWidgetMode значение WidgetMode
871                 Выходит из ближайшего цикла или switch — break;
881 Возвращает ReturnWidgetMode
```

<a id="sym-1045239"></a>

## FSCSEditorViewportClient::SetWidgetMode

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 885 · function

```
void FSCSEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

Выполняет присваивание WidgetMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 885–888

```
887 Записывает в WidgetMode значение NewMode
```

<a id="sym-1045240"></a>

## FSCSEditorViewportClient::SetWidgetCoordSystemSpace

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 890 · function

```
void FSCSEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

Выполняет присваивание WidgetCoordSystem из NewCoordSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 890–893

```
892 Записывает в WidgetCoordSystem значение NewCoordSystem
```

<a id="sym-1045241"></a>

## FSCSEditorViewportClient::GetWidgetLocation

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 895 · function

```
FVector FSCSEditorViewportClient::GetWidgetLocation() const
```

AST · строки 895–933

```
897 Объявляет — FVector ComponentVisWidgetLocation;
898 Если (GUnrealEd->ComponentVisManager.IsVisualizingArchetype() && GUnrealEd->ComponentVisManager.GetWidgetLocation(this, ComponentVisWidgetLocation))
901   Возвращает ComponentVisWidgetLocation
904 Объявляет — FVector Location = FVector::ZeroVector;
906 Объявляет — AActor* PreviewActor = GetPreviewActor();
907 Если (PreviewActor)
909   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
910   Если (SelectedNodes.Num() > 0)
913     Объявляет — const FSubobjectData* Data = SelectedNodes[0]->GetDataSource();
915     Объявляет — const USceneComponent* SceneComp = Data ? Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)) : nullptr;
916     Если (SceneComp)
918       Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditorPtr.Pin()->CustomizeSubobjectEditor(SceneComp);
919       Объявляет — FVector CustomLocation;
920       Если (Customization.IsValid() && Customization->HandleGetWidgetLocation(const_cast<USceneComponent*>(SceneComp), CustomLocation))
922         Записывает в Location значение CustomLocation
924       Иначе
926         Записывает в Location значение SceneComp->GetComponentLocation()
932 Возвращает Location
```

<a id="sym-1045242"></a>

## FSCSEditorViewportClient::GetWidgetCoordSystem

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 935 · function

```
FMatrix FSCSEditorViewportClient::GetWidgetCoordSystem() const
```

AST · строки 935–980

```
937 Объявляет — FMatrix ComponentVisWidgetCoordSystem;
938 Если (GUnrealEd->ComponentVisManager.IsVisualizingArchetype() && GUnrealEd->ComponentVisManager.GetCustomInputCoordinateSystem(this, ComponentVisWidgetCoordSystem))
941   Возвращает ComponentVisWidgetCoordSystem
944 Объявляет — FMatrix Matrix = FMatrix::Identity;
945 Если ( GetWidgetCoordSystemSpace() == COORD_Local )
947   Объявляет — AActor* PreviewActor = GetPreviewActor();
948   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
949   Если (PreviewActor && BlueprintEditor.IsValid())
951     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
952     Если (SelectedNodes.Num() > 0)
954       Объявляет — const FSubobjectEditorTreeNodePtrType SelectedNode = SelectedNodes.Last();
955       Объявляет — const FSubobjectData* Data = SelectedNode->GetDataSource();
956       Объявляет — const USceneComponent* SceneComp = Data ? Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)) : nullptr;
957       Если (SceneComp)
959         Объявляет — TSharedPtr<ISCSEditorCustomization> Customization = BlueprintEditor->CustomizeSubobjectEditor(SceneComp);
960         Объявляет — FMatrix CustomTransform;
961         Если (Customization.IsValid() && Customization->HandleGetWidgetTransform(SceneComp, CustomTransform))
963           Записывает в Matrix значение CustomTransform
965         Иначе
967           Записывает в Matrix значение FQuatRotationMatrix( SceneComp->GetComponentQuat() )
974 Если (!Matrix.Equals(FMatrix::Identity))
976   Вызывает Matrix.RemoveScaling()
979 Возвращает Matrix
```

<a id="sym-1045243"></a>

## FSCSEditorViewportClient::GetCameraSpeedSettings

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 982 · function

```
const FEditorViewportCameraSpeedSettings & FSCSEditorViewportClient::GetCameraSpeedSettings() const
```

Границы Ctags · строки 982–985

```
984 Возвращает GetDefault<UEditorPerProjectUserSettings>()->SCSViewportCameraSpeedSettings
```

<a id="sym-1045244"></a>

## FSCSEditorViewportClient::SetCameraSpeedSettings

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 987 · function

```
void FSCSEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & NewCameraSpeedSettings)
```

AST · строки 987–990

```
989 Записывает в GetMutableDefault<UEditorPerProjectUserSettings>()->SCSViewportCameraSpeedSettings значение NewCameraSpeedSettings
```

<a id="sym-1045245"></a>

## FSCSEditorViewportClient::InvalidatePreview

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 992 · function

```
void FSCSEditorViewportClient::InvalidatePreview(bool bResetCamera)
```

AST · строки 992–1015

```
995 Если (!BlueprintEditorPtr.IsValid())
997   Завершает вызов без значения
1000 Объявляет — UBlueprint* Blueprint = BlueprintEditorPtr.Pin()->GetBlueprintObj();
1001 Вызывает check(Blueprint)
1003 Объявляет — const bool bIsPreviewActorValid = GetPreviewActor() != nullptr;
1006 Вызывает BlueprintEditorPtr.Pin()->UpdatePreviewActor(Blueprint, !bIsPreviewActorValid)
1008 Вызывает Invalidate()
1009 Вызывает RefreshPreviewBounds()
1011 Если ( bResetCamera )
1013   Вызывает ResetCamera()
```

<a id="sym-1045246"></a>

## FSCSEditorViewportClient::ResetCamera

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1017 · function

```
void FSCSEditorViewportClient::ResetCamera()
```

AST · строки 1017–1051

```
1019 Объявляет — UBlueprint* Blueprint = BlueprintEditorPtr.Pin()->GetBlueprintObj();
1022 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(Blueprint->ThumbnailInfo);
1023 Если (ThumbnailInfo == nullptr)
1025   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
1029 Объявляет — double OrbitZoom = ThumbnailInfo->OrbitZoom;
1030 Если (PreviewActorBounds.SphereRadius + OrbitZoom < 0.0)
1032   Записывает в OrbitZoom значение -PreviewActorBounds.SphereRadius
1035 Вызывает ToggleOrbitCamera(true)
1037 Объявляет — double TargetDistance = PreviewActorBounds.SphereRadius;
1038 Если (TargetDistance <= 0.0f)
1040   Записывает в TargetDistance значение AutoViewportOrbitCameraTranslate
1043 Объявляет — FRotator ThumbnailAngle(ThumbnailInfo->OrbitPitch, ThumbnailInfo->OrbitYaw, 0.0f);
1045 Вызывает SetViewLocationForOrbiting(PreviewActorBounds.Origin)
1046 Вызывает SetViewLocation( GetViewLocation() + FVector(0.0f, TargetDistance * 1.5f + OrbitZoom - AutoViewportOrbitCameraTranslate, 0.0f) )
1047 Вызывает SetViewRotation( ThumbnailAngle )
1050 Вызывает Invalidate()
```

<a id="sym-1045247"></a>

## FSCSEditorViewportClient::ToggleRealtimePreview

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1053 · function

```
void FSCSEditorViewportClient::ToggleRealtimePreview()
```

AST · строки 1053–1058

```
1055 Вызывает SetRealtime(!IsRealtime())
1057 Вызывает Invalidate()
```

<a id="sym-1045248"></a>

## FSCSEditorViewportClient::GetPreviewActor

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1060 · function

```
AActor * FSCSEditorViewportClient::GetPreviewActor() const
```

AST · строки 1060–1063

```
1062 Возвращает BlueprintEditorPtr.Pin()->GetPreviewActor()
```

<a id="sym-1045249"></a>

## FSCSEditorViewportClient::FocusViewportToSelection

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1065 · function

```
void FSCSEditorViewportClient::FocusViewportToSelection()
```

AST · строки 1065–1086

```
1067 Объявляет — AActor* PreviewActor = GetPreviewActor();
1068 Если (PreviewActor)
1070   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = BlueprintEditorPtr.Pin()->GetSelectedSubobjectEditorTreeNodes();
1071   Если (SelectedNodes.Num() > 0)
1073     Объявляет — const FSubobjectData* Data = SelectedNodes[0]->GetDataSource();
1075     Объявляет — const USceneComponent* SceneComp = Data ? Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor)) : nullptr;
1076     Если (SceneComp)
1078       Вызывает FocusViewportOnBox(SceneComp->Bounds.GetBox())
1081   Иначе
1083     Вызывает FocusViewportOnBox(PreviewActor->GetComponentsBoundingBox(true))
```

<a id="sym-1045250"></a>

## FSCSEditorViewportClient::GetIsSimulateEnabled

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1088 · function

```
bool FSCSEditorViewportClient::GetIsSimulateEnabled()
```

AST · строки 1088–1091

```
1090 Возвращает bIsSimulateEnabled
```

<a id="sym-1045251"></a>

## FSCSEditorViewportClient::ToggleIsSimulateEnabled

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1093 · function

```
void FSCSEditorViewportClient::ToggleIsSimulateEnabled()
```

AST · строки 1093–1115

```
1096 Вызывает BlueprintEditorPtr.Pin()->DestroyPreview()
1098 Записывает в bIsSimulateEnabled значение !bIsSimulateEnabled
1099 Вызывает PreviewScene->GetWorld()->SetBegunPlay(bIsSimulateEnabled)
1100 Записывает в PreviewScene->GetWorld()->bShouldSimulatePhysics значение bIsSimulateEnabled
1102 Объявляет — TSharedPtr<SWidget> SubobjectEditor = BlueprintEditorPtr.Pin()->GetSubobjectEditor();
1103 Объявляет — TSharedRef<SWidget> Inspector = BlueprintEditorPtr.Pin()->GetInspector();
1106 Вызывает BlueprintEditorPtr.Pin()->UpdatePreviewActor(BlueprintEditorPtr.Pin()->GetBlueprintObj(), true)
1108 Вызывает SubobjectEditor->SetEnabled(!bIsSimulateEnabled)
1109 Вызывает Inspector->SetEnabled(!bIsSimulateEnabled)
1111 Если (!IsRealtime())
1113   Вызывает ToggleRealtimePreview()
```

<a id="sym-1045252"></a>

## FSCSEditorViewportClient::GetShowFloor

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1117 · function

```
bool FSCSEditorViewportClient::GetShowFloor()
```

AST · строки 1117–1120

```
1119 Возвращает GetDefault<UEditorPerProjectUserSettings>()->bSCSEditorShowFloor
```

<a id="sym-1045253"></a>

## FSCSEditorViewportClient::ToggleShowFloor

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1122 · function

```
void FSCSEditorViewportClient::ToggleShowFloor()
```

AST · строки 1122–1136

```
1124 Объявляет — UEditorPerProjectUserSettings* Settings = GetMutableDefault<UEditorPerProjectUserSettings>();
1126 Объявляет — bool bShowFloor = Settings->bSCSEditorShowFloor;
1127 Записывает в bShowFloor значение !bShowFloor
1129 Вызывает EditorFloorComp->SetVisibility(bShowFloor)
1130 Вызывает EditorFloorComp->SetCollisionEnabled(bShowFloor? ECollisionEnabled::QueryAndPhysics : ECollisionEnabled::NoCollision)
1132 Записывает в Settings->bSCSEditorShowFloor значение bShowFloor
1133 Вызывает Settings->PostEditChange()
1135 Вызывает Invalidate()
```

<a id="sym-1045254"></a>

## FSCSEditorViewportClient::GetShowGrid

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1138 · function

```
bool FSCSEditorViewportClient::GetShowGrid()
```

AST · строки 1138–1141

```
1140 Возвращает GetDefault<UEditorPerProjectUserSettings>()->bSCSEditorShowGrid
```

<a id="sym-1045255"></a>

## FSCSEditorViewportClient::ToggleShowGrid

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1143 · function

```
void FSCSEditorViewportClient::ToggleShowGrid()
```

AST · строки 1143–1156

```
1145 Объявляет — UEditorPerProjectUserSettings* Settings = GetMutableDefault<UEditorPerProjectUserSettings>();
1147 Объявляет — bool bShowGrid = Settings->bSCSEditorShowGrid;
1148 Записывает в bShowGrid значение !bShowGrid
1150 Записывает в DrawHelper.bDrawGrid значение bShowGrid
1152 Записывает в Settings->bSCSEditorShowGrid значение bShowGrid
1153 Вызывает Settings->PostEditChange()
1155 Вызывает Invalidate()
```

<a id="sym-1045256"></a>

## FSCSEditorViewportClient::BeginTransaction

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1158 · function

```
void FSCSEditorViewportClient::BeginTransaction(const FText & Description)
```

AST · строки 1158–1174

```
1162 Если (!ScopedTransaction)
1165   Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
1167     Объявляет — TArray<FSubobjectDataHandle> SelectedNodes = BlueprintEditorPtr.Pin()->GetSubobjectEditor()->GetSelectedHandles();
1168     Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1169     Записывает в ScopedTransaction значение System->BeginTransaction(SelectedNodes, Description, BlueprintEditor.IsValid() ? BlueprintEditor->GetBlueprintObj() : nullptr)
```

<a id="sym-1045257"></a>

## FSCSEditorViewportClient::EndTransaction

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1176 · function

```
void FSCSEditorViewportClient::EndTransaction()
```

AST · строки 1176–1185

```
1180 Если (ScopedTransaction)
1182   Операция — delete ScopedTransaction
1183   Записывает в ScopedTransaction значение nullptr
```

<a id="sym-1045258"></a>

## FSCSEditorViewportClient::RefreshPreviewBounds

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1187 · function

```
void FSCSEditorViewportClient::RefreshPreviewBounds()
```

AST · строки 1187–1208

```
1189 Объявляет — AActor* PreviewActor = GetPreviewActor();
1191 Если (PreviewActor)
1194   Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
1195   Перебор — for (UActorComponent* Component : PreviewActor->GetComponents())
1198     Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
1200       Если (PrimComp->IsRegistered() && (!PrimComp->bHiddenInGame || PrimComp->IsCollisionEnabled()) && PrimComp->Bounds.SphereRadius < HALF_WORLD_MAX)
1202         Обновляет BoundsBuilder операцией += с PrimComp->Bounds
1206   Записывает в PreviewActorBounds значение BoundsBuilder
```

<a id="sym-1045259"></a>

## FSCSEditorViewportClient::IsViewportSelectionLimited

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1210 · function

```
bool FSCSEditorViewportClient::IsViewportSelectionLimited() const
```

AST · строки 1210–1220

```
1212 Если (const TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin())
1214   Если (FEditorViewportSelectabilityBridge* SelectabilityBridge = BlueprintEditor->GetViewportSelectabilityBridge())
1216     Возвращает SelectabilityBridge->IsViewportSelectionLimited()
1219 Возвращает false
```

<a id="sym-1045260"></a>

## FSCSEditorViewportClient::IsObjectSelectableInViewport

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1222 · function

```
bool FSCSEditorViewportClient::IsObjectSelectableInViewport(UObject * const InObject) const
```

AST · строки 1222–1232

```
1224 Если (const TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin())
1226   Если (FEditorViewportSelectabilityBridge* SelectabilityBridge = BlueprintEditor->GetViewportSelectabilityBridge())
1228     Возвращает SelectabilityBridge->IsObjectSelectableInViewport(InObject)
1231 Возвращает true
```

<a id="sym-1045261"></a>

## FSCSEditorViewportClient::UpdateHoverFromHitProxy

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1234 · function

```
void FSCSEditorViewportClient::UpdateHoverFromHitProxy(HHitProxy * const InHitProxy)
```

AST · строки 1234–1290

```
1236 Объявляет — const bool bIsViewportSelectionLimited = IsViewportSelectionLimited();
1238 Объявляет — UPrimitiveComponent* PrimitiveComponent = nullptr;
1239 Объявляет — bool bIsGizmoHit = false;
1240 Объявляет — bool bIsActorHit = false;
1242 Если (InHitProxy)
1244   Если (InHitProxy->IsA(HWidgetAxis::StaticGetType()))
1246     Если (bIsViewportSelectionLimited)
1248       Записывает в bIsGizmoHit значение true
1251   Иначе
1251     Если (InHitProxy->IsA(HActor::StaticGetType()))
1253       Объявляет — const HActor* const ActorHitProxy = static_cast<HActor*>(InHitProxy);
1254       Если (ActorHitProxy && IsValid(ActorHitProxy->Actor))
1256         Если (bIsViewportSelectionLimited)
1258           Записывает в bIsActorHit значение true
1260         Записывает в PrimitiveComponent значение const_cast<UPrimitiveComponent*>(ActorHitProxy->PrimComponent.Get())
1265 Вызывает FEditorViewportSelectability::UpdateHoveredPrimitive(bIsViewportSelectionLimited , PrimitiveComponent , HoveredPrimitiveComponents , [this](UObject* const InObject) -> bool { return IsObjectSelectableInViewport(InObject); })
1274 Если (bIsGizmoHit)
1276   Записывает в MouseCursor значение EMouseCursor::CardinalCross
1278 Иначе
1278   Если (bIsActorHit)
1280     Записывает в MouseCursor значение HoveredPrimitiveComponents.IsEmpty() ? EMouseCursor::SlashedCircle : EMouseCursor::Crosshairs
1282   Иначе
1282     Если (bIsViewportSelectionLimited)
1284       Записывает в MouseCursor значение EMouseCursor::SlashedCircle
1286     Иначе
1288       Вызывает MouseCursor.Reset()
```

<a id="sym-1045262"></a>

## FSCSEditorViewportClient::UpdateHoverFromHitProxy::__anond12e37610202

Source/Editor/Kismet/Private/SCSEditorViewportClient.cpp, строка 1269 · function

```
bool FSCSEditorViewportClient::UpdateHoverFromHitProxy::__anond12e37610202(UObject* const InObject)
```

Лямбда AST · строки 1269–1271

```
1268 Захват лямбды — [this]
1270 Возвращает IsObjectSelectableInViewport(InObject)
```

<a id="sym-1045263"></a>

## FSCSEditorViewportClient::FSCSEditorViewportClient

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 44 · prototype

```
FSCSEditorViewportClient::FSCSEditorViewportClient(TWeakPtr<class FBlueprintEditor> & InBlueprintEditorPtr,FPreviewScene * InPreviewScene,const TSharedRef<SSCSEditorViewport> & InSCSEditorViewport,FEditorModeTools * InModeTools=nullptr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045222)

Комментарий исходника

```
Constructor.

@param InBlueprintEditorPtr A weak reference to the Blueprint Editor context.
@param InPreviewScene The preview scene to use.
@param InModeTools Optional pre-configured mode tools (if nullptr, a new one will be created).
```

<a id="sym-1045264"></a>

## FSCSEditorViewportClient::~FSCSEditorViewportClient

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 49 · prototype

```
FSCSEditorViewportClient::~FSCSEditorViewportClient()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045223)

Комментарий исходника

```
Destructor.
```

<a id="sym-1045265"></a>

## FSCSEditorViewportClient::Tick

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 52 · prototype

```
void FSCSEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045224)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1045266"></a>

## FSCSEditorViewportClient::Draw

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 53 · prototype

```
void FSCSEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045225)

<a id="sym-1045267"></a>

## FSCSEditorViewportClient::DrawCanvas

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 54 · prototype

```
void FSCSEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045226)

<a id="sym-1045268"></a>

## FSCSEditorViewportClient::InputKey

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 55 · prototype

```
bool FSCSEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045227)

<a id="sym-1045269"></a>

## FSCSEditorViewportClient::MouseMove

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 56 · prototype

```
void FSCSEditorViewportClient::MouseMove(FViewport * InViewport,int32 InX,int32 InY)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045228)

<a id="sym-1045270"></a>

## FSCSEditorViewportClient::GetCursor

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 57 · prototype

```
EMouseCursor::Type FSCSEditorViewportClient::GetCursor(FViewport * InViewport,int32 InX,int32 InY)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045229)

<a id="sym-1045271"></a>

## FSCSEditorViewportClient::ProcessClick

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 58 · prototype

```
void FSCSEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045230)

<a id="sym-1045272"></a>

## FSCSEditorViewportClient::InputWidgetDelta

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 59 · prototype

```
bool FSCSEditorViewportClient::InputWidgetDelta(FViewport * Viewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045231)

<a id="sym-1045273"></a>

## FSCSEditorViewportClient::TrackingStarted

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 60 · prototype

```
void FSCSEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045232)

<a id="sym-1045274"></a>

## FSCSEditorViewportClient::TrackingStopped

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 61 · prototype

```
void FSCSEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045233)

<a id="sym-1045275"></a>

## FSCSEditorViewportClient::BeginTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 62 · prototype

```
bool FSCSEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045234)

<a id="sym-1045276"></a>

## FSCSEditorViewportClient::EndTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 63 · prototype

```
bool FSCSEditorViewportClient::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045235)

<a id="sym-1045277"></a>

## FSCSEditorViewportClient::GetWidgetMode

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 64 · prototype

```
UE::Widget::EWidgetMode FSCSEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045238)

<a id="sym-1045278"></a>

## FSCSEditorViewportClient::SetWidgetMode

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 65 · prototype

```
void FSCSEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045239)

<a id="sym-1045279"></a>

## FSCSEditorViewportClient::SetWidgetCoordSystemSpace

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 66 · prototype

```
void FSCSEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045240)

<a id="sym-1045280"></a>

## FSCSEditorViewportClient::GetWidgetLocation

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 67 · prototype

```
FVector FSCSEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045241)

<a id="sym-1045281"></a>

## FSCSEditorViewportClient::GetWidgetCoordSystem

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 68 · prototype

```
FMatrix FSCSEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045242)

<a id="sym-1045282"></a>

## FSCSEditorViewportClient::GetWidgetCoordSystemSpace

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 69 · function

```
ECoordSystem FSCSEditorViewportClient::GetWidgetCoordSystemSpace() const
```

AST · строки 69–69

```
69 Возвращает WidgetCoordSystem
```

<a id="sym-1045283"></a>

## FSCSEditorViewportClient::GetCameraSpeedSettings

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 70 · prototype

```
const FEditorViewportCameraSpeedSettings & FSCSEditorViewportClient::GetCameraSpeedSettings() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045243)

<a id="sym-1045284"></a>

## FSCSEditorViewportClient::SetCameraSpeedSettings

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 71 · prototype

```
void FSCSEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & NewCameraSpeedSettings)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045244)

<a id="sym-1045285"></a>

## FSCSEditorViewportClient::InvalidatePreview

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 79 · prototype

```
void FSCSEditorViewportClient::InvalidatePreview(bool bResetCamera=true)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045245)

Комментарий исходника

```
Recreates the preview scene and invalidates the owning viewport.

@param bResetCamera Whether or not to reset the camera after recreating the preview scene.
```

<a id="sym-1045286"></a>

## FSCSEditorViewportClient::ResetCamera

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 84 · prototype

```
void FSCSEditorViewportClient::ResetCamera()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045246)

Комментарий исходника

```
Resets the camera position
```

<a id="sym-1045287"></a>

## FSCSEditorViewportClient::GetRealtimePreview

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 91 · function

```
bool FSCSEditorViewportClient::GetRealtimePreview() const
```

Возвращает результат IsRealtime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает IsRealtime()
```

<a id="sym-1045288"></a>

## FSCSEditorViewportClient::ToggleRealtimePreview

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 99 · prototype

```
void FSCSEditorViewportClient::ToggleRealtimePreview()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045247)

Комментарий исходника

```
Toggles realtime preview on/off.
```

<a id="sym-1045289"></a>

## FSCSEditorViewportClient::FocusViewportToSelection

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 104 · prototype

```
void FSCSEditorViewportClient::FocusViewportToSelection()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045249)

Комментарий исходника

```
Focuses the viewport on the selected components
```

<a id="sym-1045290"></a>

## FSCSEditorViewportClient::GetIsSimulateEnabled

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 109 · prototype

```
bool FSCSEditorViewportClient::GetIsSimulateEnabled()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045250)

Комментарий исходника

```
Returns true if simulate is enabled in the viewport
```

<a id="sym-1045291"></a>

## FSCSEditorViewportClient::ToggleIsSimulateEnabled

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 114 · prototype

```
void FSCSEditorViewportClient::ToggleIsSimulateEnabled()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045251)

Комментарий исходника

```
Will toggle the simulation mode of the viewport
```

<a id="sym-1045292"></a>

## FSCSEditorViewportClient::GetShowFloor

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 119 · prototype

```
bool FSCSEditorViewportClient::GetShowFloor()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045252)

Комментарий исходника

```
Returns true if the floor is currently visible in the viewport
```

<a id="sym-1045293"></a>

## FSCSEditorViewportClient::ToggleShowFloor

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 124 · prototype

```
void FSCSEditorViewportClient::ToggleShowFloor()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045253)

Комментарий исходника

```
Will toggle the floor's visibility in the viewport
```

<a id="sym-1045294"></a>

## FSCSEditorViewportClient::GetShowGrid

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 129 · prototype

```
bool FSCSEditorViewportClient::GetShowGrid()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045254)

Комментарий исходника

```
Returns true if the grid is currently visible in the viewport
```

<a id="sym-1045295"></a>

## FSCSEditorViewportClient::ToggleShowGrid

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 134 · prototype

```
void FSCSEditorViewportClient::ToggleShowGrid()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045255)

Комментарий исходника

```
Will toggle the grid's visibility in the viewport
```

<a id="sym-1045296"></a>

## FSCSEditorViewportClient::GetPreviewActor

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 139 · prototype

```
AActor * FSCSEditorViewportClient::GetPreviewActor() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045248)

Комментарий исходника

```
Gets the current preview actor instance.
```

<a id="sym-1045297"></a>

## FSCSEditorViewportClient::IsViewportSelectionLimited

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 141 · prototype

```
bool FSCSEditorViewportClient::IsViewportSelectionLimited() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045259)

<a id="sym-1045298"></a>

## FSCSEditorViewportClient::IsObjectSelectableInViewport

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 144 · prototype

```
bool FSCSEditorViewportClient::IsObjectSelectableInViewport(UObject * const InObject) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045260)

Комментарий исходника

```
@return True if the specified object is selectable in the viewport and not made unselectable by the Sequencer selection limiting.
```

<a id="sym-1045299"></a>

## FSCSEditorViewportClient::BeginTransaction

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 150 · prototype

```
void FSCSEditorViewportClient::BeginTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045256)

Комментарий исходника

```
Initiates a transaction.
```

<a id="sym-1045300"></a>

## FSCSEditorViewportClient::EndTransaction

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 155 · prototype

```
void FSCSEditorViewportClient::EndTransaction()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045257)

Комментарий исходника

```
Ends the current transaction, if one exists.
```

<a id="sym-1045301"></a>

## FSCSEditorViewportClient::RefreshPreviewBounds

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 160 · prototype

```
void FSCSEditorViewportClient::RefreshPreviewBounds()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045258)

Комментарий исходника

```
Updates preview bounds and floor positioning
```

<a id="sym-1045302"></a>

## FSCSEditorViewportClient::UpdateHoverFromHitProxy

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 162 · prototype

```
void FSCSEditorViewportClient::UpdateHoverFromHitProxy(HHitProxy * const InHitProxy)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045261)

<a id="sym-1045303"></a>

## FSCSEditorViewportClient::HandleBeginTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 187 · prototype

```
bool FSCSEditorViewportClient::HandleBeginTransform()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045236)

<a id="sym-1045304"></a>

## FSCSEditorViewportClient::HandleEndTransform

Source/Editor/Kismet/Private/SCSEditorViewportClient.h, строка 188 · prototype

```
bool FSCSEditorViewportClient::HandleEndTransform()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045237)

<a id="sym-1045305"></a>

## SDetailsDiff::Construct

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 34 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDetailsDiff::Construct(const FArguments & InArgs)
```

AST · строки 34–180

```
36 Вызывает check(InArgs._OldAsset || InArgs._NewAsset)
37 Записывает в PanelOld.Object значение InArgs._OldAsset
38 Записывает в PanelNew.Object значение InArgs._NewAsset
39 Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
40 Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
44 Записывает в PanelOld.bShowAssetName значение InArgs._ShowAssetNames
45 Записывает в PanelNew.bShowAssetName значение InArgs._ShowAssetNames
47 Записывает в OnCustomizeDetailsWidget значение InArgs._OnCustomizeDetailsWidget
48 Записывает в OnGenerateCustomDiffEntries значение InArgs._OnGenerateCustomDiffEntries
49 Записывает в OnGenerateCustomDiffEntryWidget значение InArgs._OnGenerateCustomDiffEntryWidget
50 Записывает в OnOrganizeDiffEntries значение InArgs._OnOrganizeDiffEntries
51 Записывает в ShouldHighlightRow значение InArgs._ShouldHighlightRow
52 Записывает в RowHighlightColor значение InArgs._RowHighlightColor
54 Если (InArgs._ParentWindow.IsValid())
56   Записывает в WeakParentWindow значение InArgs._ParentWindow
58   Записывает в AssetEditorCloseDelegate значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().AddSP(this, &SDetailsDiff::OnCloseAssetEditor)
60 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SDetailsDiff::OnObjectReplaced)
62 Объявляет — FToolBarBuilder NavToolBarBuilder(TSharedPtr< const FUICommandList >(), FMultiBoxCustomization::None);
63 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SDetailsDiff::PrevDiff), FCanExecuteAction::CreateSP( this, &SDetailsDiff::HasPrevDiff) ) , NAME_None , LOCTEXT("PrevDiffLabel", "Prev") , LOCTEXT("PrevDiffTooltip", "Go to previous difference") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff") )
73 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SDetailsDiff::NextDiff), FCanExecuteAction::CreateSP(this, &SDetailsDiff::HasNextDiff) ) , NAME_None , LOCTEXT("NextDiffLabel", "Next") , LOCTEXT("NextDiffTooltip", "Go to next difference") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff") )
84 Записывает в DifferencesTreeView значение DiffTreeView::CreateTreeView(&PrimaryDifferencesList)
86 Вызывает GenerateDifferencesList()
88 Объявляет — const auto TextBlock = [](FText Text) -> TSharedRef<SWidget> { return SNew(SBox) .Padding(FMargin(4.0f,10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]; };
102 Записывает в TopRevisionInfoWidget значение SNew(SSplitter) .Visibility(EVisibility::HitTestInvisible) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) ] + SSplitter::Slot() .Value(.8f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(PanelOld.Object, PanelOld.RevisionInfo, FText())) ] + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(PanelNew.Object, PanelNew.RevisionInfo, FText())) ] ]
127 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush( "Docking.Tab", ".ContentAreaBrush" )) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Top) [ TopRevisionInfoWidget.ToSharedRef() ] + SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ NavToolBarBuilder.MakeWidget() ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] ] + SVerticalBox::Slot() [ SNew(SSplitter) + SSplitter::Slot() .Value(.2f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ DifferencesTreeView.ToSharedRef() ] ] + SSplitter::Slot() .Value(.8f) [ SAssignNew(ModeContents, SBox) ] ] ] ] ]
179 Вызывает SetCurrentMode(DetailsMode)
```

<a id="sym-1045306"></a>

## SDetailsDiff::Construct::__anon16080ec40102

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 89 · function

```
TSharedRef<SWidget> SDetailsDiff::Construct::__anon16080ec40102(FText Text)
```

Лямбда AST · строки 89–100

```
88 Захват лямбды — []
90 Возвращает SNew(SBox) .Padding(FMargin(4.0f,10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]
```

<a id="sym-1045307"></a>

## SDetailsDiff::~SDetailsDiff

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 183 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SDetailsDiff::~SDetailsDiff()
```

AST · строки 183–189

```
185 Если (AssetEditorCloseDelegate.IsValid())
187   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseDelegate)
```

<a id="sym-1045308"></a>

## SDetailsDiff::Tick

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 191 · function

```
void SDetailsDiff::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 191–194

```
193 Вызывает ModePanels[CurrentMode].DiffControl->Tick()
```

<a id="sym-1045309"></a>

## SDetailsDiff::OnCloseAssetEditor

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 196 · function

```
void SDetailsDiff::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

AST · строки 196–213

```
198 Если (PanelOld.Object == Asset || PanelNew.Object == Asset || CloseReason == EAssetEditorCloseReason::CloseAllAssetEditors)
201   Вызывает SetVisibility(EVisibility::Collapsed)
203   Если (AssetEditorCloseDelegate.IsValid())
205     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseDelegate)
208   Если (WeakParentWindow.IsValid())
210     Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1045310"></a>

## SDetailsDiff::OnObjectReplaced

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 215 · function

```
void SDetailsDiff::OnObjectReplaced(const FCoreUObjectDelegates::FReplacementObjectMap & Replacements)
```

AST · строки 215–247

```
217 Объявляет — bool bNeedsRegenerate = false;
219 Объявляет — auto Refresh = [](const UObject* Obj, const UObject* From, const UObject* To) { bool bNeedsRegenerate = false; if (Obj == From) { Obj = To; bNeedsRegenerate = true; } if (Obj == From->GetClass()->ClassGeneratedBy) { bNeedsRegenerate = true; } return bNeedsRegenerate; };
235 Перебор — for (const auto &[From, To] : Replacements)
237   Обновляет bNeedsRegenerate операцией |= с Refresh(OutputObject, From, To)
238   Обновляет bNeedsRegenerate операцией |= с Refresh(PanelNew.Object, From, To)
239   Обновляет bNeedsRegenerate операцией |= с Refresh(PanelOld.Object, From, To)
242 Если (bNeedsRegenerate)
244   Вызывает GenerateDifferencesList()
245   Вызывает RefreshCurrentModePanel()
```

<a id="sym-1045311"></a>

## SDetailsDiff::OnObjectReplaced::__anon16080ec40202

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 220 · function

```
SDetailsDiff::OnObjectReplaced::__anon16080ec40202(const UObject* Obj, const UObject* From, const UObject* To)
```

Лямбда AST · строки 220–232

```
219 Захват лямбды — []
221 Объявляет — bool bNeedsRegenerate = false;
222 Если (Obj == From)
224   Записывает в Obj значение To
225   Записывает в bNeedsRegenerate значение true
227 Если (Obj == From->GetClass()->ClassGeneratedBy)
229   Записывает в bNeedsRegenerate значение true
231 Возвращает bNeedsRegenerate
```

<a id="sym-1045312"></a>

## SDetailsDiff::DefaultEmptyPanel

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 249 · function

```
TSharedRef<SWidget> SDetailsDiff::DefaultEmptyPanel()
```

AST · строки 249–259

```
251 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BlueprintDifGraphsToolTip", "Select Graph to Diff")) ]
```

<a id="sym-1045313"></a>

## SDetailsDiff::CreateDiffWindow

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 261 · function

```
TSharedRef<SDetailsDiff> SDetailsDiff::CreateDiffWindow(FText WindowTitle,const UObject * OldObject,const UObject * NewObject,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

AST · строки 261–302

```
265 Объявляет — const bool bIsSingleAsset = !NewObject || !OldObject || (NewObject->GetName() == OldObject->GetName());
267 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1000.f, 800.f));
271 Объявляет — TSharedRef<SDetailsDiff> DetailsDiff = SNew(SDetailsDiff) .OldAsset(OldObject) .NewAsset(NewObject) .OldRevision(OldRevision) .NewRevision(NewRevision) .ShowAssetNames(!bIsSingleAsset) .ParentWindow(Window);
279 Вызывает Window->SetContent(DetailsDiff)
282 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveTopLevelWindow();
283 Если (ActiveModal.IsValid())
285   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
287 Иначе
289   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
292 Объявляет — TWeakPtr<SDetailsDiff> SelfWeak = DetailsDiff.ToWeakPtr();
293 Вызывает Window->SetOnWindowClosed(::FOnWindowClosed::CreateLambda([SelfWeak](const TSharedRef<SWindow>&) { if (const TSharedPtr<SDetailsDiff> Self = SelfWeak.Pin()) { Self->OnWindowClosedEvent.Broadcast(Self.ToSharedRef()); } }))
301 Возвращает DetailsDiff
```

<a id="sym-1045314"></a>

## SDetailsDiff::CreateDiffWindow::__anon16080ec40302

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 294 · function

```
SDetailsDiff::CreateDiffWindow::__anon16080ec40302(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 294–299

```
293 Захват лямбды — [SelfWeak]
295 Если (const TSharedPtr<SDetailsDiff> Self = SelfWeak.Pin())
297   Вызывает Self->OnWindowClosedEvent.Broadcast(Self.ToSharedRef())
```

<a id="sym-1045315"></a>

## SDetailsDiff::CreateDiffWindow

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 304 · function

```
TSharedRef<SDetailsDiff> SDetailsDiff::CreateDiffWindow(const UObject * OldObject,const UObject * NewObject,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * ObjectClass)
```

AST · строки 304–323

```
307 Вызывает check(OldObject || NewObject)
311 Объявляет — const bool bIsSingleAsset = !OldObject || !NewObject || (NewObject->GetName() == OldObject->GetName());
313 Объявляет — FText WindowTitle = FText::Format(LOCTEXT("NamelessBlueprintDiff", "{0} Diff"), ObjectClass->GetDisplayNameText());
315 Если (bIsSingleAsset)
318   Объявляет — const FString BPName = NewObject? NewObject->GetName() : OldObject->GetName();
319   Записывает в WindowTitle значение FText::Format(LOCTEXT("NamedBlueprintDiff", "{0} - {1} Diff"), FText::FromString(BPName), ObjectClass->GetDisplayNameText())
322 Возвращает CreateDiffWindow(WindowTitle, OldObject, NewObject, OldRevision, NewRevision)
```

<a id="sym-1045316"></a>

## SDetailsDiff::SetOutputObject

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 325 · function

```
void SDetailsDiff::SetOutputObject(UObject * InOutputObject)
```

AST · строки 325–329

```
327 Записывает в OutputObject значение InOutputObject
328 Вызывает OnOutputObjectSetEvent.Broadcast()
```

<a id="sym-1045317"></a>

## SDetailsDiff::GetOutputObject

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 331 · function

```
UObject * SDetailsDiff::GetOutputObject() const
```

AST · строки 331–334

```
333 Возвращает OutputObject
```

<a id="sym-1045318"></a>

## SDetailsDiff::IsOutputEnabled

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 336 · function

```
bool SDetailsDiff::IsOutputEnabled() const
```

Результат определяет оператор != для левого операнда OutputObject и правого операнда nullptr.

AST · строки 336–339

```
338 Возвращает OutputObject != nullptr
```

<a id="sym-1045319"></a>

## SDetailsDiff::ReportMergeConflicts

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 341 · function

```
void SDetailsDiff::ReportMergeConflicts(const TMap<FString,TMap<FPropertySoftPath,ETreeDiffResult>> & Conflicts)
```

Выполняет присваивание MergeConflicts из Conflicts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в MergeConflicts значение Conflicts
```

<a id="sym-1045320"></a>

## SDetailsDiff::NextDiff

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 346 · function

```
void SDetailsDiff::NextDiff()
```

AST · строки 346–349

```
348 Вызывает DiffTreeView::HighlightNextDifference(DifferencesTreeView.ToSharedRef(), RealDifferences, PrimaryDifferencesList)
```

<a id="sym-1045321"></a>

## SDetailsDiff::PrevDiff

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 351 · function

```
void SDetailsDiff::PrevDiff()
```

AST · строки 351–354

```
353 Вызывает DiffTreeView::HighlightPrevDifference(DifferencesTreeView.ToSharedRef(), RealDifferences, PrimaryDifferencesList)
```

<a id="sym-1045322"></a>

## SDetailsDiff::HasNextDiff

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 356 · function

```
bool SDetailsDiff::HasNextDiff() const
```

AST · строки 356–359

```
358 Возвращает DiffTreeView::HasNextDifference(DifferencesTreeView.ToSharedRef(), RealDifferences)
```

<a id="sym-1045323"></a>

## SDetailsDiff::HasPrevDiff

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 361 · function

```
bool SDetailsDiff::HasPrevDiff() const
```

AST · строки 361–364

```
363 Возвращает DiffTreeView::HasPrevDifference(DifferencesTreeView.ToSharedRef(), RealDifferences)
```

<a id="sym-1045324"></a>

## SDetailsDiff::OnDiffListSelectionChanged

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 366 · function

```
void SDetailsDiff::OnDiffListSelectionChanged(TSharedPtr<FDiffResultItem> TheDiff)
```

AST · строки 366–370

```
368 Вызывает check( !TheDiff->Result.OwningObjectPath.IsEmpty() )
```

<a id="sym-1045325"></a>

## SDetailsDiff::GenerateDifferencesList

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 372 · function

```
void SDetailsDiff::GenerateDifferencesList()
```

AST · строки 372–397

```
374 Вызывает PrimaryDifferencesList.Empty()
375 Вызывает RealDifferences.Empty()
376 Вызывает ModePanels.Empty()
377 Вызывает OnOutputObjectSetEvent.Clear()
382 Объявляет — const auto GetBlueprintCDO = [](const UObject* Object)->const UObject* { return CastChecked<UBlueprint>(Object)->GeneratedClass->GetDefaultObject(); };
387 Объявляет — TFunction<const UObject*(const UObject*)> Redirector;
388 Если ((!PanelOld.Object || PanelOld.Object->IsA<UBlueprint>()) && (!PanelNew.Object || PanelNew.Object->IsA<UBlueprint>()))
391   Записывает в Redirector значение GetBlueprintCDO
394 Вызывает ModePanels.Add(DetailsMode, GenerateDetailsPanel(Redirector))
396 Вызывает DifferencesTreeView->RebuildList()
```

<a id="sym-1045326"></a>

## SDetailsDiff::GenerateDifferencesList::__anon16080ec40402

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 383 · function

```
const UObject * SDetailsDiff::GenerateDifferencesList::__anon16080ec40402(const UObject* Object)
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — []
384 Возвращает CastChecked<UBlueprint>(Object)->GeneratedClass->GetDefaultObject()
```

<a id="sym-1045327"></a>

## SDetailsDiff::GenerateDetailsPanel

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 400 · function

```
SDetailsDiff::FDiffControl SDetailsDiff::GenerateDetailsPanel(const TFunction<const UObject * (const UObject *)> & Redirector)
```

AST · строки 400–508

```
402 Объявляет — const UObject* OldObject = Redirector ? Redirector(PanelOld.Object) : PanelOld.Object;
403 Объявляет — const UObject* NewObject = Redirector ? Redirector(PanelNew.Object) : PanelNew.Object;
405 Объявляет — const TSharedPtr<FDetailsDiffControl> NewDiffControl = MakeShared<FDetailsDiffControl>(OldObject, NewObject, FOnDiffEntryFocused::CreateRaw(this, &SDetailsDiff::SetCurrentMode, DetailsMode), true);
406 Вызывает NewDiffControl->EnableComments(DifferencesTreeView.ToWeakPtr())
407 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
408 Записывает в NewDiffControl->GenerateCustomEntriesCallback значение OnGenerateCustomDiffEntries
409 Записывает в NewDiffControl->GenerateCustomEntryWidgetCallback значение OnGenerateCustomDiffEntryWidget
410 Записывает в NewDiffControl->OrganizeEntriesCallback значение OnOrganizeDiffEntries
411 Если (OnCustomizeDetailsWidget.IsBound())
413   Вызывает OnCustomizeDetailsWidget.Execute(NewDiffControl->GetDetailsWidget(OldObject))
414   Вызывает OnCustomizeDetailsWidget.Execute(NewDiffControl->GetDetailsWidget(NewObject))
417 Объявляет — const TSharedRef<SDetailsSplitter> Splitter = SNew(SDetailsSplitter) .ShouldHighlightRow(ShouldHighlightRow) .RowHighlightColor(RowHighlightColor);
421 Если (OldObject)
423   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(NewDiffControl->GetDetailsWidget(OldObject)) .DifferencesWithRightPanel(NewDiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, Cast<UObject>(OldObject)) )
430 Если (NewObject)
432   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(NewDiffControl->GetDetailsWidget(NewObject)) .DifferencesWithRightPanel(NewDiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, Cast<UObject>(NewObject)) )
441 Объявляет — const TWeakPtr<SDetailsSplitter> WeakSplitter = Splitter;
442 Объявляет — const TWeakPtr<FDetailsDiffControl> WeakDiffControl = NewDiffControl;
443 Вызывает OnOutputObjectSetEvent.AddLambda([WeakSplitter, WeakDiffControl, this, Redirector]() { const UObject* OutputDetailObject = Redirector ? Redirector(OutputObject) : OutputObject; const TSharedPtr<SDetailsSplitter> Splitter = WeakSplitter.Pin(); const TSharedPtr<FDetailsDiffControl> DiffControl = WeakDiffControl.Pin(); if (Splitter && DiffControl) { // if output object is already in panel, don't insert a new one TSharedPtr<IDetailsView> DetailsView = DiffControl->TryGetDetailsWidget(OutputDetailObject); if (DetailsView) { // update readonly status in splitter so that property merge buttons appear const int32 Index = DiffControl->IndexOfObject(OutputDetailObject); Splitter->GetPanel(Index).IsReadonly = false; } else { DetailsView = DiffControl->InsertObject(OutputDetailObject, false, 1); // insert the output object as a central panel Splitter->AddSlot( SDetailsSplitter::Slot() .DetailsView(DetailsView) .Value(0.5f) .IsReadonly(false) .DifferencesWithRightPanel(DiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, (const UObject*)OutputDetailObject), 1 // insert between left and right panel (index 1) ); } // allow user to edit the output panel DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([]{return true; })); // highlight merge conflicts TMap<FString, TMap<FPropertySoftPath, FLinearColor>> Highlights; for (auto& [ObjectPath, Properties] : MergeConflicts) { for (auto& [propertyPath, Diff] : Properties) { switch(Diff) { case ETreeDiffResult::MissingFromTree1: // fall through case ETreeDiffResult::MissingFromTree2: // fall through case ETreeDiffResult::DifferentValues: // color is intentionally using values greater than 1 so that it stays very saturated Highlights.FindOrAdd(ObjectPath).Add(propertyPath, FLinearColor(1.5f, 0.3f, 0.3f)); break; default:; // ignore identical and invalid } } } Splitter->HighlightFromMergeResults(MergeConflicts); } })
499 Если (OutputObject)
501   Вызывает OnOutputObjectSetEvent.Broadcast()
504 Объявляет — SDetailsDiff::FDiffControl Ret;
505 Записывает в Ret.DiffControl значение NewDiffControl
506 Записывает в Ret.Widget значение Splitter
507 Возвращает Ret
```

<a id="sym-1045328"></a>

## SDetailsDiff::GenerateDetailsPanel::__anon16080ec40502

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 444 · function

```
SDetailsDiff::GenerateDetailsPanel::__anon16080ec40502()
```

Лямбда AST · строки 444–498

```
443 Захват лямбды — [WeakSplitter, WeakDiffControl, this, Redirector]
445 Объявляет — const UObject* OutputDetailObject = Redirector ? Redirector(OutputObject) : OutputObject;
447 Объявляет — const TSharedPtr<SDetailsSplitter> Splitter = WeakSplitter.Pin();
448 Объявляет — const TSharedPtr<FDetailsDiffControl> DiffControl = WeakDiffControl.Pin();
449 Если (Splitter && DiffControl)
452   Объявляет — TSharedPtr<IDetailsView> DetailsView = DiffControl->TryGetDetailsWidget(OutputDetailObject);
453   Если (DetailsView)
456     Объявляет — const int32 Index = DiffControl->IndexOfObject(OutputDetailObject);
457     Записывает в Splitter->GetPanel(Index).IsReadonly значение false
459   Иначе
461     Записывает в DetailsView значение DiffControl->InsertObject(OutputDetailObject, false, 1)
463     Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .DetailsView(DetailsView) .Value(0.5f) .IsReadonly(false) .DifferencesWithRightPanel(DiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, (const UObject*)OutputDetailObject), 1 // insert between left and right panel (index 1) )
474   Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([]{return true; }))
477   Объявляет — TMap<FString, TMap<FPropertySoftPath, FLinearColor>> Highlights;
478   Перебор — for (auto& [ObjectPath, Properties] : MergeConflicts)
480     Перебор — for (auto& [propertyPath, Diff] : Properties)
482       Выбор ветви — switch(Diff)
484         Ветка ETreeDiffResult::MissingFromTree1
485         Ветка ETreeDiffResult::MissingFromTree2
486         Ветка ETreeDiffResult::DifferentValues
488           Вызывает Highlights.FindOrAdd(ObjectPath).Add(propertyPath, FLinearColor(1.5f, 0.3f, 0.3f))
489           Выходит из ближайшего цикла или switch — break;
491         Ветка default
491           Операция — ;
496   Вызывает Splitter->HighlightFromMergeResults(MergeConflicts)
```

<a id="sym-1045329"></a>

## SDetailsDiff::GenerateDetailsPanel::__anon16080ec40502::__anon16080ec40602

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 474 · function

```
SDetailsDiff::GenerateDetailsPanel::__anon16080ec40502::__anon16080ec40602
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — []
474 Возвращает true
```

<a id="sym-1045330"></a>

## SDetailsDiff::GenerateRevisionInfoWidgetForPanel

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 510 · function

```
TSharedRef<SBox> SDetailsDiff::GenerateRevisionInfoWidgetForPanel(TSharedPtr<SWidget> & OutGeneratedWidget,const FText & InRevisionText) const
```

AST · строки 510–523

```
512 Возвращает SAssignNew(OutGeneratedWidget,SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(InRevisionText) .ShadowColorAndOpacity(FColor::Black) .ShadowOffset(FVector2D(1.4,1.4)) ]
```

<a id="sym-1045331"></a>

## SDetailsDiff::SetCurrentMode

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 525 · function

```
void SDetailsDiff::SetCurrentMode(FName NewMode)
```

AST · строки 525–546

```
527 Если (CurrentMode == NewMode)
529   Завершает вызов без значения
532 Записывает в CurrentMode значение NewMode
534 Объявляет — FDiffControl* FoundControl = ModePanels.Find(NewMode);
536 Если (FoundControl)
538   Вызывает ModeContents->SetContent(FoundControl->Widget.ToSharedRef())
540 Иначе
542   Вызывает ensureMsgf(false, TEXT("Diff panel does not support mode %s"), *NewMode.ToString() )
545 Вызывает OnModeChanged(NewMode)
```

<a id="sym-1045332"></a>

## SDetailsDiff::RefreshCurrentModePanel

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 548 · function

```
void SDetailsDiff::RefreshCurrentModePanel()
```

AST · строки 548–563

```
551 Объявляет — FDiffControl* FoundControl = ModePanels.Find(CurrentMode);
553 Если (FoundControl)
555   Вызывает ModeContents->SetContent(FoundControl->Widget.ToSharedRef())
557 Иначе
559   Вызывает ensureMsgf(false, TEXT("Diff panel does not support mode %s"), *CurrentMode.ToString() )
562 Вызывает OnModeChanged(CurrentMode)
```

<a id="sym-1045333"></a>

## SDetailsDiff::UpdateTopSectionVisibility

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 565 · function

```
void SDetailsDiff::UpdateTopSectionVisibility(const FName & InNewViewMode) const
```

AST · строки 565–575

```
567 Объявляет — SSplitter* TopRevisionInfoWidgetPtr = TopRevisionInfoWidget.Get();
569 Если (!TopRevisionInfoWidgetPtr)
571   Завершает вызов без значения
574 Вызывает TopRevisionInfoWidgetPtr->SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-1045334"></a>

## SDetailsDiff::OnModeChanged

Source/Editor/Kismet/Private/SDetailsDiff.cpp, строка 577 · function

```
void SDetailsDiff::OnModeChanged(const FName & InNewViewMode) const
```

Передаёт управление UpdateTopSectionVisibility с аргументами InNewViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 577–580

```
579 Вызывает UpdateTopSectionVisibility(InNewViewMode)
```

<a id="sym-1045335"></a>

## UE::FieldNotification::SFieldNotificationCheckList::Construct

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 26 · function

```
void UE::FieldNotification::SFieldNotificationCheckList::Construct(const FArguments & InArgs)
```

AST · строки 26–56

```
28 Записывает в BlueprintPtr значение InArgs._BlueprintPtr
29 Записывает в FieldName значение InArgs._FieldName
31 Вызывает SAssignNew(ComboListView, SComboListType) .ListItemsSource(&FieldNotificationIdsSource) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SFieldNotificationCheckList::GenerateMenuItemRow)
36 Объявляет — TSharedPtr<SWidget> ButtonContent = SNew(SImage) .Image(FAppStyle::Get().GetBrush("Kismet.VariableList.FieldNotify")) .Visibility(this, &SFieldNotificationCheckList::GetFieldNotifyIconVisibility);
40 Операция — ChildSlot [ SNew(SComboButton) .ToolTipText(LOCTEXT("FieldNotifyListTooltip", "Select which field in this blueprint class will be notified when the current property changes.")) .ContentPadding(FMargin(2.0f, 2.0f)) .OnMenuOpenChanged(this, &SFieldNotificationCheckList::OnMenuOpenChanged) .IsFocusable(true) .MenuContent() [ ComboListView.ToSharedRef() ] .ButtonContent() [ ButtonContent.ToSharedRef() ] ]
```

<a id="sym-1045336"></a>

## UE::FieldNotification::SFieldNotificationCheckList::GenerateMenuItemRow

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 58 · function

```
TSharedRef<ITableRow> UE::FieldNotification::SFieldNotificationCheckList::GenerateMenuItemRow(TSharedPtr<FFieldNotificationId> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 58–80

```
61 Объявляет — TSharedPtr<SWidget> RowCheckBox = SNew(SCheckBox) .IsChecked(this, &SFieldNotificationCheckList::OnVariableCheckboxState, InItem->GetFieldName()) .OnCheckStateChanged(this, &SFieldNotificationCheckList::OnVariableCheckBoxChanged, InItem->GetFieldName()) .IsEnabled(this, &SFieldNotificationCheckList::IsCheckBoxEnabled, InItem->GetFieldName()) .Content() [ SNew(STextBlock) .Text(FText::FromName(InItem->GetFieldName())) ];
72 Возвращает SNew(SComboRow<TSharedPtr<FFieldNotificationId>>, OwnerTable) [ SNew(SBox) .Padding(10.0f, 5.0f) [ RowCheckBox.ToSharedRef() ] ]
```

<a id="sym-1045337"></a>

## UE::FieldNotification::SFieldNotificationCheckList::IsCheckBoxEnabled

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 82 · function

```
bool UE::FieldNotification::SFieldNotificationCheckList::IsCheckBoxEnabled(FName OtherName) const
```

Результат определяет оператор != для левого операнда OtherName и правого операнда FieldName.

AST · строки 82–85

```
84 Возвращает OtherName != FieldName
```

<a id="sym-1045338"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckboxState

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 87 · function

```
ECheckBoxState UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckboxState(FName OtherName) const
```

AST · строки 87–110

```
89 Если (OtherName == FieldName)
91   Возвращает ECheckBoxState::Checked
93 Объявляет — UBlueprint* BlueprintObj = BlueprintPtr.Get();
94 Если (BlueprintObj && !OtherName.IsNone())
96   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, FieldName);
97   Если (VarIndex != INDEX_NONE)
100     Объявляет — const FBPVariableDescription& VariableDescription = BlueprintObj->NewVariables[VarIndex];
101     Объявляет — FString FieldNotifyValues = VariableDescription.HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? VariableDescription.GetMetaData(FBlueprintMetadata::MD_FieldNotify) : FString();
102     Объявляет — TArray<FString> ListOfFieldNotifies;
103     Объявляет — const TCHAR* Delimiter = TEXT("|");
105     Вызывает FieldNotifyValues.ParseIntoArray(ListOfFieldNotifies, Delimiter)
106     Возвращает ListOfFieldNotifies.Contains(OtherName.ToString()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
109 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1045339"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckBoxChanged

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 112 · function

```
void UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckBoxChanged(ECheckBoxState InNewState,FName OtherName)
```

AST · строки 112–182

```
114 Объявляет — UBlueprint* BlueprintObj = BlueprintPtr.Get();
115 Если (BlueprintObj && !OtherName.IsNone())
117   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, FieldName);
118   Если (VarIndex != INDEX_NONE)
120     Объявляет — const FBPVariableDescription& VariableDescription = BlueprintObj->NewVariables[VarIndex];
121     Объявляет — FString FieldNotifyValues = VariableDescription.HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? VariableDescription.GetMetaData(FBlueprintMetadata::MD_FieldNotify) : FString();
122     Если (InNewState == ECheckBoxState::Checked)
124       Объявляет — const TCHAR* Delimiter = TEXT("|");
125       Записывает в FieldNotifyValues значение FieldNotifyValues.Len() > 0 ? FieldNotifyValues + Delimiter + OtherName.ToString() : OtherName.ToString()
126       Вызывает BlueprintObj->NewVariables[VarIndex].SetMetaData(FBlueprintMetadata::MD_FieldNotify, FieldNotifyValues)
128     Иначе
130       Объявляет — TArray<FString> ListOfFieldNotifies;
131       Объявляет — const TCHAR* Delimiter = TEXT("|");
132       Вызывает FieldNotifyValues.ParseIntoArray(ListOfFieldNotifies, Delimiter)
133       Вызывает ListOfFieldNotifies.Remove(OtherName.ToString())
134       Если (ListOfFieldNotifies.Num() > 0)
136         Вызывает BlueprintObj->NewVariables[VarIndex].SetMetaData(FBlueprintMetadata::MD_FieldNotify, FString::Join(ListOfFieldNotifies, Delimiter))
138       Иначе
140         Вызывает BlueprintObj->NewVariables[VarIndex].SetMetaData(FBlueprintMetadata::MD_FieldNotify, TEXT(""))
146     Объявляет — TArray<FAssetIdentifier> Referencers;
147     Объявляет — const FAssetIdentifier Source(BlueprintObj->GetPackage()->GetFName(), NAME_None);
148     Вызывает IAssetRegistry::Get()->GetReferencers(Source, Referencers)
150     Объявляет — TArray<UBlueprint*> OtherBlueprints;
151     Перебор — for (const FAssetIdentifier& AssetIdentifier : Referencers)
153       Объявляет — TArray<FAssetData> Assets;
154       Вызывает IAssetRegistry::Get()->GetAssetsByPackageName(AssetIdentifier.PackageName, Assets)
156       Перебор — for (const FAssetData& AssetData : Assets)
158         Если (AssetData.GetClass()->IsChildOf(UBlueprint::StaticClass()))
160           Вызывает OtherBlueprints.Add(Cast<UBlueprint>(AssetData.GetAsset()))
166     Перебор — for (UBlueprint* OtherBlueprint : OtherBlueprints)
168       Объявляет — TArray<UK2Node_VariableSet*> SetNodes;
169       Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(OtherBlueprint, SetNodes)
171       Перебор — for (const UK2Node_VariableSet* SetNode : SetNodes)
173         Если (SetNode->HasFieldNotificationBroadcast() && SetNode->VariableReference.GetMemberName() == FieldName)
175           Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(OtherBlueprint)
176           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1045340"></a>

## UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyFunctionEntryNodesInBlueprint

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 184 · function

```
TArray<UK2Node_FunctionEntry * > UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyFunctionEntryNodesInBlueprint()
```

AST · строки 184–204

```
186 Объявляет — UBlueprint* BlueprintObj = BlueprintPtr.Get();
187 Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntryNodes = TArray<UK2Node_FunctionEntry*>();
188 Если (BlueprintObj)
190   Цикл — for (int32 i = 0; i < BlueprintObj->FunctionGraphs.Num(); ++i)
192     Объявляет — TObjectPtr<UEdGraph>& FunctionGraph = BlueprintObj->FunctionGraphs[i];
193     Перебор — for (UEdGraphNode* Node : FunctionGraph->Nodes)
195       Если (UK2Node_FunctionEntry* NodeFunctionEntry = Cast<UK2Node_FunctionEntry>(Node))
197         Вызывает FunctionEntryNodes.Add(NodeFunctionEntry)
198         Выходит из ближайшего цикла или switch — break;
203 Возвращает FunctionEntryNodes
```

<a id="sym-1045341"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 206 · function

```
void UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged(bool bOpen)
```

AST · строки 206–317

```
208 Вызывает FieldNotificationIdsSource.Reset()
209 Объявляет — UBlueprint* BlueprintObj = BlueprintPtr.Get();
211 Если (BlueprintObj)
213   Если (UClass* Class = BlueprintObj->GeneratedClass)
217     Объявляет — TScriptInterface<INotifyFieldValueChanged> ScriptObject = Class->GetDefaultObject();
218     Если (ScriptObject.GetInterface() && ScriptObject.GetObject())
220       Объявляет — SFieldNotificationCheckList* Self = this;
221       Объявляет — const UE::FieldNotification::IClassDescriptor& Descriptor = ScriptObject->GetFieldNotificationDescriptor();
222       Вызывает Descriptor.ForEachField(Class, [Self, Class](const FFieldId& Id) ->bool { Self->FieldNotificationIdsSource.Add(MakeShared<FFieldNotificationId>(Id.GetName())); return true; })
231     Цикл — for (int32 i = 0; i < BlueprintObj->NewVariables.Num(); ++i)
233       Объявляет — FBPVariableDescription& Variable = BlueprintObj->NewVariables[i];
234       Объявляет — bool bIsValidFieldNotify = Variable.HasMetaData(FBlueprintMetadata::MD_FieldNotify);
236       Объявляет — int32 FoundValueIndex = FieldNotificationIdsSource.IndexOfByPredicate([Variable](const TSharedPtr<FFieldNotificationId>& Other) { return Other->GetFieldName() == Variable.VarName; });
242       Если (FoundValueIndex == INDEX_NONE && bIsValidFieldNotify)
244         Вызывает FieldNotificationIdsSource.Add(MakeShared<FFieldNotificationId>(FName(Variable.VarName)))
247       Иначе
247         Если (FoundValueIndex != INDEX_NONE && !bIsValidFieldNotify)
249           Вызывает FieldNotificationIdsSource.RemoveAtSwap(FoundValueIndex)
254     Объявляет — TArray<UK2Node_FunctionEntry*> NewFunctions = GetFieldNotifyFunctionEntryNodesInBlueprint();
255     Цикл — for (int32 i = 0; i < NewFunctions.Num(); ++i)
257       Объявляет — UK2Node_FunctionEntry* EntryNode = NewFunctions[i];
258       Объявляет — bool bIsValidFieldNotify = EntryNode->MetaData.HasMetaData(FBlueprintMetadata::MD_FieldNotify);
260       Объявляет — int32 FoundValueIndex = FieldNotificationIdsSource.IndexOfByPredicate([EntryNode](const TSharedPtr<FFieldNotificationId>& Other) { return Other->GetFieldName() == EntryNode->FunctionReference.GetMemberName(); });
264       Если (FoundValueIndex == INDEX_NONE && bIsValidFieldNotify)
266         Вызывает FieldNotificationIdsSource.Add(MakeShared<FFieldNotificationId>(EntryNode->FunctionReference.GetMemberName()))
268       Иначе
268         Если (FoundValueIndex != INDEX_NONE && !bIsValidFieldNotify)
270           Вызывает FieldNotificationIdsSource.RemoveAtSwap(FoundValueIndex)
276     Объявляет — TArray<FFieldNotificationId> LastFieldNotifyList = CastChecked<UBlueprintGeneratedClass>(Class)->FieldNotifies;
278     Цикл — for (int32 i = 0; i < LastFieldNotifyList.Num(); ++i)
280       Объявляет — FFieldNotificationId Id = LastFieldNotifyList[i];
281       Объявляет — int32 FoundIndexInBlueprint = BlueprintObj->NewVariables.IndexOfByPredicate([Id](const FBPVariableDescription& Other) { return Other.VarName == Id.GetFieldName(); });
285       Если (FoundIndexInBlueprint == INDEX_NONE)
287         Записывает в FoundIndexInBlueprint значение BlueprintObj->FunctionGraphs.IndexOfByPredicate([Id](const TObjectPtr<UEdGraph>& Other) { return Other->GetFName() == Id.GetFieldName(); })
292         Если (FoundIndexInBlueprint == INDEX_NONE)
294           Объявляет — int32 FoundValueIndex = FieldNotificationIdsSource.IndexOfByPredicate([Id](const TSharedPtr<FFieldNotificationId>& Other) { return Other->GetFieldName() == Id.GetFieldName(); });
299           Если (FoundValueIndex != INDEX_NONE)
301             Вызывает FieldNotificationIdsSource.RemoveAtSwap(FoundValueIndex)
308     Если (FieldNotificationIdsSource.Num())
310       Вызывает FieldNotificationIdsSource.Sort([](const TSharedPtr<FFieldNotificationId>& A, const TSharedPtr<FFieldNotificationId>& B) { return A->GetFieldName().LexicalLess(B->GetFieldName()); })
```

<a id="sym-1045342"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0102

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 223 · function

```
bool UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0102(const FFieldId& Id)
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [Self, Class]
224 Вызывает Self->FieldNotificationIdsSource.Add(MakeShared<FFieldNotificationId>(Id.GetName()))
225 Возвращает true
```

<a id="sym-1045343"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0202

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 237 · function

```
UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0202(const TSharedPtr<FFieldNotificationId>& Other)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [Variable]
238 Возвращает Other->GetFieldName() == Variable.VarName
```

<a id="sym-1045344"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0302

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 261 · function

```
UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0302(const TSharedPtr<FFieldNotificationId>& Other)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [EntryNode]
262 Возвращает Other->GetFieldName() == EntryNode->FunctionReference.GetMemberName()
```

<a id="sym-1045345"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0402

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 282 · function

```
UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0402(const FBPVariableDescription& Other)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [Id]
283 Возвращает Other.VarName == Id.GetFieldName()
```

<a id="sym-1045346"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0502

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 288 · function

```
UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0502(const TObjectPtr<UEdGraph>& Other)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [Id]
289 Возвращает Other->GetFName() == Id.GetFieldName()
```

<a id="sym-1045347"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0602

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 295 · function

```
UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0602(const TSharedPtr<FFieldNotificationId>& Other)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [Id]
296 Возвращает Other->GetFieldName() == Id.GetFieldName()
```

<a id="sym-1045348"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0702

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 311 · function

```
UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged::__anon668b66ca0702(const TSharedPtr<FFieldNotificationId>& A, const TSharedPtr<FFieldNotificationId>& B)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — []
312 Возвращает A->GetFieldName().LexicalLess(B->GetFieldName())
```

<a id="sym-1045349"></a>

## UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyIconVisibility

Source/Editor/Kismet/Private/SFieldNotificationCheckList.cpp, строка 319 · function

```
EVisibility UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyIconVisibility() const
```

AST · строки 319–333

```
321 Объявляет — UBlueprint* BlueprintObj = BlueprintPtr.Get();
322 Если (BlueprintObj)
324   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, FieldName);
325   Если (VarIndex != INDEX_NONE)
327     Объявляет — const FBPVariableDescription& VariableDescription = BlueprintObj->NewVariables[VarIndex];
328     Объявляет — FString FieldNotifyValues = VariableDescription.HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? VariableDescription.GetMetaData(FBlueprintMetadata::MD_FieldNotify) : FString();
329     Возвращает FieldNotifyValues.Len() > 0 ? EVisibility::Visible : EVisibility::Collapsed
332 Возвращает EVisibility::Collapsed
```

<a id="sym-1045350"></a>

## UE::FieldNotification::SFieldNotificationCheckList::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 30 · function

```
UE::FieldNotification::SFieldNotificationCheckList::SLATE_BEGIN_ARGS(SFieldNotificationCheckList)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1045351"></a>

## UE::FieldNotification::SFieldNotificationCheckList::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 32 · prototype

```
UE::FieldNotification::SFieldNotificationCheckList::SLATE_ARGUMENT(TWeakObjectPtr<UBlueprint>,BlueprintPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1045352"></a>

## UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyIconVisibility

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 41 · prototype

```
EVisibility UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyIconVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045349)

<a id="sym-1045353"></a>

## UE::FieldNotification::SFieldNotificationCheckList::GenerateMenuItemRow

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 43 · prototype

```
TSharedRef<ITableRow> UE::FieldNotification::SFieldNotificationCheckList::GenerateMenuItemRow(TSharedPtr<FFieldNotificationId> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045336)

<a id="sym-1045354"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 44 · prototype

```
void UE::FieldNotification::SFieldNotificationCheckList::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045341)

<a id="sym-1045355"></a>

## UE::FieldNotification::SFieldNotificationCheckList::IsCheckBoxEnabled

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 46 · prototype

```
bool UE::FieldNotification::SFieldNotificationCheckList::IsCheckBoxEnabled(FName OtherName) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045337)

<a id="sym-1045356"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckboxState

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 47 · prototype

```
ECheckBoxState UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckboxState(FName OtherName) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045338)

<a id="sym-1045357"></a>

## UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckBoxChanged

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 48 · prototype

```
void UE::FieldNotification::SFieldNotificationCheckList::OnVariableCheckBoxChanged(ECheckBoxState InNewState,FName OtherName)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045339)

<a id="sym-1045358"></a>

## UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyFunctionEntryNodesInBlueprint

Source/Editor/Kismet/Private/SFieldNotificationCheckList.h, строка 51 · prototype

```
TArray<UK2Node_FunctionEntry * > UE::FieldNotification::SFieldNotificationCheckList::GetFieldNotifyFunctionEntryNodesInBlueprint()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045340)

Комментарий исходника

```
Iterates through all graphs in the blueprint to find function graphs that are field notify and adds their entry node to OutArray.
```

<a id="sym-1045359"></a>

## SFilterableObjectList::OnFilterTextChanged

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 30 · function

```
void SFilterableObjectList::OnFilterTextChanged(const FText & InFilterText)
```

Передаёт управление ReapplyFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ReapplyFilter()
```

<a id="sym-1045360"></a>

## SFilterableObjectList::OnRefreshButtonClicked

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 35 · function

```
FReply SFilterableObjectList::OnRefreshButtonClicked()
```

AST · строки 35–40

```
37 Вызывает RebuildObjectList()
38 Вызывает ReapplyFilter()
39 Возвращает FReply::Handled()
```

<a id="sym-1045361"></a>

## SFilterableObjectList::GetFilterStatusVisibility

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 42 · function

```
EVisibility SFilterableObjectList::GetFilterStatusVisibility() const
```

AST · строки 42–45

```
44 Возвращает IsFilterActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045362"></a>

## SFilterableObjectList::GetFilterStatusText

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 47 · function

```
FText SFilterableObjectList::GetFilterStatusText() const
```

AST · строки 47–50

```
49 Возвращает FText::Format(LOCTEXT("FilterStatus_ShowingXOfYFmt", "Showing {0} of {1}"), FText::AsNumber(FilteredObjectList.Num()), FText::AsNumber(LoadedObjectList.Num()))
```

<a id="sym-1045363"></a>

## SFilterableObjectList::GetSearchableText

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 52 · function

```
FString SFilterableObjectList::GetSearchableText(UObject * Object)
```

Возвращает результат Object->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Object->GetName()
```

<a id="sym-1045364"></a>

## SFilterableObjectList::IsFilterActive

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 57 · function

```
bool SFilterableObjectList::IsFilterActive() const
```

AST · строки 57–60

```
59 Возвращает FilteredObjectList.Num() != LoadedObjectList.Num()
```

<a id="sym-1045365"></a>

## SFilterableObjectList::ReapplyFilter

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 62 · function

```
void SFilterableObjectList::ReapplyFilter()
```

AST · строки 62–70

```
64 Вызывает RefilterObjectList()
66 Если (ObjectListWidget.IsValid())
68   Вызывает ObjectListWidget->RequestListRefresh()
```

<a id="sym-1045366"></a>

## SFilterableObjectList::Construct

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 72 · function

```
void SFilterableObjectList::Construct(const FArguments & InArgs)
```

Передаёт управление InternalConstruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает InternalConstruct()
```

<a id="sym-1045367"></a>

## SFilterableObjectList::InternalConstruct

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 77 · function

```
void SFilterableObjectList::InternalConstruct()
```

AST · строки 77–139

```
79 Вызывает RebuildObjectList()
80 Вызывает RefilterObjectList()
82 Операция — this->ChildSlot [ SNew(SVerticalBox) // The filter line +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Filter text box +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(FilterTextBoxWidget, SSearchBox) .ToolTipText( LOCTEXT("SearchBox_ToolTip", "Type words to search for") ) .OnTextChanged( this, &SFilterableObjectList::OnFilterTextChanged ) ] // Refresh button (rescans for newly loaded objects; then reruns the filter on the new list) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText( LOCTEXT("Refresh_ToolTip", "Search for new entries") ) .OnClicked( this, &SFilterableObjectList::OnRefreshButtonClicked ) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("AnimEditor.RefreshButton")) ) ] ] ] // The filter status line; shows how many items made it past the filter +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Visibility( this, &SFilterableObjectList::GetFilterStatusVisibility ) .Text( this, &SFilterableObjectList::GetFilterStatusText ) ] // The (possibly filtered) list of items +SVerticalBox::Slot() .FillHeight(1) .Padding(2.0f) [ SNew(SBorder) [ SAssignNew(ObjectListWidget, SListView<UObject*>) .ListItemsSource(&FilteredObjectList) .OnGenerateRow(this, &SFilterableObjectList::OnGenerateTableRow ) ] ] ]
```

<a id="sym-1045368"></a>

## SFilterableObjectList::GenerateRowForObject

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 141 · function

```
SFilterableObjectList::FListRow SFilterableObjectList::GenerateRowForObject(UObject * InData)
```

AST · строки 141–148

```
143 Возвращает FListRow( SNew(STextBlock).Text(FText::FromString(InData->GetName())), FOnDragDetected() )
```

<a id="sym-1045369"></a>

## SFilterableObjectList::OnGenerateTableRow

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 150 · function

```
TSharedRef<ITableRow> SFilterableObjectList::OnGenerateTableRow(UObject * InData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 150–159

```
152 Объявляет — FListRow GenerateRow = GenerateRowForObject(InData);
153 Возвращает SNew( STableRow< UObject* >, OwnerTable ) . OnDragDetected( GenerateRow.OnDragDetected_Handler ) [ GenerateRow.Widget ]
```

<a id="sym-1045370"></a>

## SFilterableObjectList::RebuildObjectList

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 161 · function

```
void SFilterableObjectList::RebuildObjectList()
```

Передаёт управление LoadedObjectList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает LoadedObjectList.Empty()
```

<a id="sym-1045371"></a>

## SFilterableObjectList::RefilterObjectList

Source/Editor/Kismet/Private/SFilterableObjectList.cpp, строка 166 · function

```
void SFilterableObjectList::RefilterObjectList()
```

AST · строки 166–204

```
169 Объявляет — TArray<FString> FilterTerms;
170 Если (FilterTextBoxWidget.IsValid())
172   Вызывает FilterTextBoxWidget->GetText().ToString().ParseIntoArray(FilterTerms, TEXT(" "), true)
175 Если (FilterTerms.Num())
177   Вызывает FilteredObjectList.Empty()
180   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < LoadedObjectList.Num(); ++ObjectIndex)
182     Объявляет — UObject* TestObject = LoadedObjectList[ObjectIndex];
184     Объявляет — FString SearchText = GetSearchableText(TestObject);
186     Объявляет — bool bMatchesAllTerms = true;
187     Цикл — for (int32 FilterIndex = 0; (FilterIndex < FilterTerms.Num()) && bMatchesAllTerms; ++FilterIndex)
189       Объявляет — const bool bMatchesTerm = SearchText.Contains(FilterTerms[FilterIndex]);
190       Записывает в bMatchesAllTerms значение bMatchesAllTerms && bMatchesTerm
193     Если (bMatchesAllTerms)
195       Вызывает FilteredObjectList.Add(TestObject)
199 Иначе
202   Записывает в FilteredObjectList значение LoadedObjectList
```

<a id="sym-1045372"></a>

## FFixupSelfContextItem::CreateWidget

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 53 · function

```
TSharedRef<SWidget> FFixupSelfContextItem::CreateWidget(TArray<TSharedPtr<FString>> & InFixupOptions)
```

AST · строки 53–67

```
55 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromName(FuncName)) ] +SHorizontalBox::Slot() [ SAssignNew(ComboBox, STextComboBox) .OptionsSource(&InFixupOptions) .InitiallySelectedItem(InFixupOptions[0]) ]
```

<a id="sym-1045373"></a>

## SFixupSelfContextDialog::Construct

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 69 · function

```
void SFixupSelfContextDialog::Construct(const FArguments & InArgs,const TArray<UK2Node_CallFunction * > & InNodesToFixup,UBlueprint * InFromBP,const FBlueprintEditor * InBlueprintEditorPtr,bool bInOtherPastedNodes)
```

AST · строки 69–169

```
71 Записывает в NodesToFixup значение InNodesToFixup
72 Записывает в BlueprintEditor значение InBlueprintEditorPtr
73 Записывает в bOtherNodes значение bInOtherPastedNodes
74 Записывает в FromBP значение InFromBP
76 Вызывает Options.Add(MakeShared<FString>(LOCTEXT("DoNothing", "Do Nothing").ToString()))
77 Вызывает Options.Add(MakeShared<FString>(LOCTEXT("CreateMatchingFunction", "Create Matching Function in Blueprint").ToString()))
78 Вызывает Options.Add(MakeShared<FString>(LOCTEXT("RemoveNodes", "Remove Node(s)").ToString()))
80 Перебор — for (UK2Node_CallFunction* Node : NodesToFixup)
82   Объявляет — bool bIsNew = true;
83   Перебор — for (FListViewItem Func : FunctionsToFixup)
85     Если (Func->FuncName == Node->GetFunctionName())
87       Записывает в bIsNew значение false
88       Вызывает Func->Nodes.Add(Node)
92   Если (bIsNew)
94     Вызывает FunctionsToFixup.Add(MakeShared<FFixupSelfContextItem>(Node->GetFunctionName()))
95     Вызывает FunctionsToFixup.Last()->Nodes.Add(Node)
99 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("FixupDescription", "Some function references could not be resolved in the new context. How would you like to fix them?")) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) [ SNew(SBox) .MinDesiredHeight(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SListView<FListViewItem>) .ListItemsSource(&FunctionsToFixup) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SFixupSelfContextDialog::OnGenerateRow) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 3.0f) [ SNew(STextBlock) .Text(LOCTEXT("NoNodesWarning", "WARNING: Nothing will be pasted!")) .ColorAndOpacity(FSlateColor(FLinearColor::Yellow)) .Visibility(this, &SFixupSelfContextDialog::GetNoneWarningVisibility) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(5.0f, 3.0f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SFixupSelfContextDialog::CloseWindow, false) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(5.0f, 3.0f) [ SNew(SButton) .Text(LOCTEXT("Confirm", "Confirm")) .OnClicked(this, &SFixupSelfContextDialog::CloseWindow, true) ] ] ] ]
```

<a id="sym-1045374"></a>

## SFixupSelfContextDialog::CreateModal

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 171 · function

```
bool SFixupSelfContextDialog::CreateModal(const TArray<UK2Node_CallFunction * > & NodesToFixup,UBlueprint * InFromBP,const FBlueprintEditor * BlueprintEditor,bool bOtherPastedNodes)
```

AST · строки 171–197

```
173 Объявляет — TSharedPtr<SWindow> Window;
174 Объявляет — TSharedPtr<SFixupSelfContextDialog> Widget;
176 Записывает в Window значение SNew(SWindow) .Title(LOCTEXT("FixupReferencesTitle", "Fix Self Context Function References")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.f, 300.f)) .SupportsMaximize(true) .SupportsMinimize(false) .HasCloseButton(false) [ SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(Widget, SFixupSelfContextDialog, NodesToFixup, InFromBP, BlueprintEditor, bOtherPastedNodes) ] ]
192 Записывает в Widget->MyWindow значение Window
194 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
196 Возвращает Widget->bOutConfirmed
```

<a id="sym-1045375"></a>

## SFixupSelfContextDialog::OnGenerateRow

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 199 · function

```
TSharedRef<ITableRow> SFixupSelfContextDialog::OnGenerateRow(FListViewItem Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 199–205

```
201 Возвращает SNew(STableRow<FListViewItem>, OwnerTable) [ Item->CreateWidget(Options) ]
```

<a id="sym-1045376"></a>

## SFixupSelfContextDialog::GetNoneWarningVisibility

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 207 · function

```
EVisibility SFixupSelfContextDialog::GetNoneWarningVisibility() const
```

AST · строки 207–229

```
209 Если (bOtherNodes)
211   Возвращает EVisibility::Hidden
214 Перебор — for (FListViewItem Item : FunctionsToFixup)
216   Если (Item->ComboBox.IsValid())
218     Объявляет — int32 Strategy;
219     Вызывает Options.Find(Item->ComboBox->GetSelectedItem(), Strategy)
221     Если (FFixupSelfContextItem::EFixupStrategy(Strategy) != FFixupSelfContextItem::EFixupStrategy::RemoveNode)
223       Возвращает EVisibility::Hidden
228 Возвращает EVisibility::Visible
```

<a id="sym-1045377"></a>

## SFixupSelfContextDialog::CloseWindow

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 231 · function

```
FReply SFixupSelfContextDialog::CloseWindow(bool bConfirmed)
```

AST · строки 231–275

```
233 Если (bConfirmed)
235   Перебор — for (FListViewItem ItemPtr : FunctionsToFixup)
237     Если (!ItemPtr.IsValid() || !ItemPtr->ComboBox.IsValid())
239       Переходит к следующей итерации — continue;
242     Объявляет — int32 Strategy;
243     Вызывает Options.Find(ItemPtr->ComboBox->GetSelectedItem(), Strategy)
245     Выбор ветви — switch (FFixupSelfContextItem::EFixupStrategy(Strategy))
247       Ветка FFixupSelfContextItem::EFixupStrategy::CreateNewFunction
248         Вызывает CreateMissingFunctions(ItemPtr)
249         Выходит из ближайшего цикла или switch — break;
250       Ветка FFixupSelfContextItem::EFixupStrategy::RemoveNode
251         Перебор — for (UK2Node_CallFunction* Node : ItemPtr->Nodes)
253           Объявляет — UEdGraph* Graph = Node ? Node->GetGraph() : nullptr;
254           Если (Graph)
256             Вызывает Graph->RemoveNode(Node)
259         Выходит из ближайшего цикла или switch — break;
260       Ветка FFixupSelfContextItem::EFixupStrategy::DoNothing
261       Ветка default
262         Выходит из ближайшего цикла или switch — break;
267 Записывает в bOutConfirmed значение bConfirmed
269 Если (MyWindow.IsValid())
271   Вызывает MyWindow->RequestDestroyWindow()
274 Возвращает FReply::Handled()
```

<a id="sym-1045378"></a>

## SFixupSelfContextDialog::CreateMissingFunctions

Source/Editor/Kismet/Private/SFixupSelfContextDlg.cpp, строка 277 · function

```
void SFixupSelfContextDialog::CreateMissingFunctions(FListViewItem FuncToFix)
```

AST · строки 277–330

```
279 Если (!BlueprintEditor || !FuncToFix.IsValid())
281   Завершает вызов без значения
285 Объявляет — UFunction* OriginalEventFunc = nullptr;
286 Если (FromBP && FromBP->SkeletonGeneratedClass)
288   Объявляет — TArray<UK2Node_Event*> AllEvents;
289   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(FromBP, AllEvents)
291   Перебор — for (UK2Node_Event* EventNode : AllEvents)
293     Если (EventNode->GetFunctionName() == FuncToFix->FuncName)
297       Записывает в OriginalEventFunc значение FromBP->SkeletonGeneratedClass->FindFunctionByName(FuncToFix->FuncName)
298       Выходит из ближайшего цикла или switch — break;
303 Если (OriginalEventFunc)
306   Объявляет — UBlueprint* BP = BlueprintEditor->GetBlueprintObj();
307   Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BP);
309   Объявляет — UK2Node_CustomEvent* NewNode = UK2Node_CustomEvent::CreateFromFunction( EventGraph->GetGoodPlaceForNewNode(), EventGraph, FuncToFix->FuncName.ToString(), OriginalEventFunc );
316   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
318 Иначе
321   Вызывает check(FuncToFix->Nodes.Num() > 0)
322   Вызывает FBlueprintEditorUtils::CreateMatchingFunction(FuncToFix->Nodes[0], BlueprintEditor->GetDefaultSchema())
326 Перебор — for (UK2Node_CallFunction* Node : FuncToFix->Nodes)
328   Вызывает Node->ReconstructNode()
```

<a id="sym-1045379"></a>

## SGraphTitleBar::~SGraphTitleBar

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 43 · function

```
SGraphTitleBar::~SGraphTitleBar()
```

AST · строки 43–50

```
46 Если (Kismet2Ptr.IsValid())
48   Вызывает Kismet2Ptr.Pin()->OnRefresh().RemoveAll(this)
```

<a id="sym-1045380"></a>

## SGraphTitleBar::GetTypeGlyph

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 52 · function

```
const FSlateBrush * SGraphTitleBar::GetTypeGlyph() const
```

AST · строки 52–56

```
54 Вызывает check(EdGraphObj != nullptr)
55 Возвращает FBlueprintEditor::GetGlyphForGraph(EdGraphObj, true)
```

<a id="sym-1045381"></a>

## SGraphTitleBar::GetTitleForOneCrumb

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 58 · function

```
FText SGraphTitleBar::GetTitleForOneCrumb(const UEdGraph * Graph)
```

AST · строки 58–69

```
60 Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
62 Объявляет — FGraphDisplayInfo DisplayInfo;
63 Вызывает Schema->GetGraphDisplayInformation(*Graph, /*out*/ DisplayInfo)
65 Объявляет — FFormatNamedArguments Args;
66 Вызывает Args.Add(TEXT("BreadcrumbDisplayName"), DisplayInfo.DisplayName)
67 Вызывает Args.Add(TEXT("BreadcrumbNotes"), FText::FromString(DisplayInfo.GetNotesAsString()))
68 Возвращает FText::Format(LOCTEXT("BreadcrumbTitle", "{BreadcrumbDisplayName} {BreadcrumbNotes}"), Args)
```

<a id="sym-1045382"></a>

## SGraphTitleBar::GetTitleExtra

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 71 · function

```
FText SGraphTitleBar::GetTitleExtra() const
```

AST · строки 71–88

```
73 Вызывает check(EdGraphObj != nullptr)
75 Объявляет — FText ExtraText = Kismet2Ptr.Pin()->GetGraphDecorationString(EdGraphObj);
77 Объявляет — const bool bEditable = (Kismet2Ptr.Pin()->IsEditable(EdGraphObj));
79 Если (!bEditable)
81   Объявляет — FFormatNamedArguments Args;
82   Вызывает Args.Add(TEXT("BaseText"), ExtraText)
84   Записывает в ExtraText значение FText::Format(LOCTEXT("ReadOnlyWarningText", "{BaseText} (READ-ONLY)"), Args)
87 Возвращает ExtraText
```

<a id="sym-1045383"></a>

## SGraphTitleBar::IsGraphBlueprintNameVisible

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 90 · function

```
EVisibility SGraphTitleBar::IsGraphBlueprintNameVisible() const
```

Выбирает возвращаемое выражение по условию bShowBlueprintTitle. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 90–93

```
92 Возвращает bShowBlueprintTitle ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045384"></a>

## SGraphTitleBar::OnBreadcrumbClicked

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 95 · function

```
void SGraphTitleBar::OnBreadcrumbClicked(UEdGraph * const & Item)
```

Передаёт управление OnDifferentGraphCrumbClicked.ExecuteIfBound с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает OnDifferentGraphCrumbClicked.ExecuteIfBound(Item)
```

<a id="sym-1045385"></a>

## SGraphTitleBar::Construct

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 100 · function

```
void SGraphTitleBar::Construct(const FArguments & InArgs)
```

AST · строки 100–238

```
102 Записывает в EdGraphObj значение InArgs._EdGraphObj
103 Записывает в OnDifferentGraphCrumbClicked значение InArgs._OnDifferentGraphCrumbClicked
105 Вызывает check(EdGraphObj)
106 Записывает в Kismet2Ptr значение InArgs._Kismet2
107 Вызывает check(Kismet2Ptr.IsValid())
110 Объявляет — FMargin BreadcrumbTrailPadding = FMargin(4.f, 2.f);
111 Объявляет — const FSlateBrush* BreadcrumbButtonImage = FAppStyle::GetBrush("BreadcrumbTrail.Delimiter");
113 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("Graph.TitleBackground") ) ) .HAlign(HAlign_Fill) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EventGraphTitleBar"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SGraphTitleBarAddNewBookmark) .EditorPtr(Kismet2Ptr) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() [ InArgs._HistoryNavigationWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Title text/icon +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 10.0f,5.0f ) .VAlign(VAlign_Center) [ SNew(SImage) .Image( this, &SGraphTitleBar::GetTypeGlyph ) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(BreadcrumbTrailScrollBox, SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) +SScrollBox::Slot() .Padding(0.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // show fake 'root' breadcrumb for the title +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(BreadcrumbTrailPadding) [ SNew(STextBlock) .Text(this, &SGraphTitleBar::GetBlueprintTitle ) .TextStyle( FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText") ) .Visibility( this, &SGraphTitleBar::IsGraphBlueprintNameVisible ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image( BreadcrumbButtonImage ) .Visibility( this, &SGraphTitleBar::IsGraphBlueprintNameVisible ) ] // New style breadcrumb +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<UEdGraph*>) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .TextStyle(FAppStyle::Get(), "GraphBreadcrumbButtonText") .ButtonContentPadding( BreadcrumbTrailPadding ) .DelimiterImage( BreadcrumbButtonImage ) .PersistentBreadcrumbs( true ) .OnCrumbClicked( this, &SGraphTitleBar::OnBreadcrumbClicked ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 14) ) .ColorAndOpacity( FLinearColor(1,1,1,0.5) ) .Text( this, &SGraphTitleBar::GetTitleExtra ) ] ] ] ] ] ] ]
223 Вызывает RebuildBreadcrumbTrail()
224 Вызывает BreadcrumbTrailScrollBox->ScrollToEnd()
226 Объявляет — UBlueprint* BlueprintObj = FBlueprintEditorUtils::FindBlueprintForGraph(this->EdGraphObj);
227 Если (BlueprintObj)
229   Записывает в bShowBlueprintTitle значение true
230   Записывает в BlueprintTitle значение FText::FromString(BlueprintObj->GetFriendlyName())
233   Если ( Kismet2Ptr.IsValid() )
235     Вызывает Kismet2Ptr.Pin()->OnRefresh().AddRaw(this, &SGraphTitleBar::Refresh)
```

<a id="sym-1045386"></a>

## SGraphTitleBar::RebuildBreadcrumbTrail

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 240 · function

```
void SGraphTitleBar::RebuildBreadcrumbTrail()
```

AST · строки 240–265

```
243 Объявляет — TArray<UEdGraph*> Stack;
244 Цикл — for (UEdGraph* OuterChain = EdGraphObj; OuterChain != nullptr; OuterChain = GetOuterGraph(OuterChain))
246   Вызывает Stack.Push(OuterChain)
249 Вызывает BreadcrumbTrail->ClearCrumbs(false)
252 Объявляет — UEdGraph* LastObj = nullptr;
253 Если ( Stack.Num() > 0 )
255   Записывает в LastObj значение Stack[Stack.Num() -1]
258 Цикл с условием — while (Stack.Num() > 0)
260   Объявляет — UEdGraph* Graph = Stack.Pop();
262   Объявляет — auto Foo = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&SGraphTitleBar::GetTitleForOneCrumb, (const UEdGraph*)Graph));
263   Вызывает BreadcrumbTrail->PushCrumb(Foo, Graph)
```

<a id="sym-1045387"></a>

## SGraphTitleBar::GetOuterGraph

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 267 · function

```
UEdGraph * SGraphTitleBar::GetOuterGraph(UObject * Obj)
```

AST · строки 267–285

```
269 Если ( Obj )
271   Объявляет — UObject* OuterObj = Obj->GetOuter();
272   Если ( OuterObj )
274     Если ( OuterObj->IsA( UEdGraph::StaticClass()) )
276       Возвращает Cast<UEdGraph>(OuterObj)
278     Иначе
280       Возвращает GetOuterGraph( OuterObj )
284 Возвращает nullptr
```

<a id="sym-1045388"></a>

## SGraphTitleBar::GetBlueprintTitle

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 287 · function

```
FText SGraphTitleBar::GetBlueprintTitle() const
```

AST · строки 287–290

```
289 Возвращает BlueprintTitle
```

<a id="sym-1045389"></a>

## SGraphTitleBar::Refresh

Source/Editor/Kismet/Private/SGraphTitleBar.cpp, строка 292 · function

```
void SGraphTitleBar::Refresh()
```

AST · строки 292–303

```
295 Если (EdGraphObj)
297   Если (UBlueprint* BlueprintObj = FBlueprintEditorUtils::FindBlueprintForGraph(this->EdGraphObj))
299     Записывает в BlueprintTitle значение FText::FromString(BlueprintObj->GetFriendlyName())
300     Вызывает RebuildBreadcrumbTrail()
```

<a id="sym-1045390"></a>

## SGraphTitleBar::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 28 · function

```
SGraphTitleBar::SLATE_BEGIN_ARGS(SGraphTitleBar)
```

AST · строки 28–31

```
29 Инициализирует — : _EdGraphObj(nullptr) , _Kismet2()
31 Пустое тело функции.
```

<a id="sym-1045391"></a>

## SGraphTitleBar::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 33 · prototype

```
SGraphTitleBar::SLATE_ARGUMENT(UEdGraph *,EdGraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1045392"></a>

## SGraphTitleBar::Construct

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 42 · prototype

```
void SGraphTitleBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045385)

<a id="sym-1045393"></a>

## SGraphTitleBar::Refresh

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 45 · prototype

```
void SGraphTitleBar::Refresh()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045389)

Комментарий исходника

```
Refresh the toolbar
```

<a id="sym-1045394"></a>

## SGraphTitleBar::GetTypeGlyph

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 73 · prototype

```
const FSlateBrush * SGraphTitleBar::GetTypeGlyph() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045380)

Комментарий исходника

```
Get the icon to use
```

<a id="sym-1045395"></a>

## SGraphTitleBar::GetTitleExtra

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 76 · prototype

```
FText SGraphTitleBar::GetTitleExtra() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045382)

Комментарий исходника

```
Get the extra title text
```

<a id="sym-1045396"></a>

## SGraphTitleBar::IsGraphBlueprintNameVisible

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 79 · prototype

```
EVisibility SGraphTitleBar::IsGraphBlueprintNameVisible() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045383)

Комментарий исходника

```
Helper methods
```

<a id="sym-1045397"></a>

## SGraphTitleBar::OnBreadcrumbClicked

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 81 · prototype

```
void SGraphTitleBar::OnBreadcrumbClicked(UEdGraph * const & Item)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045384)

<a id="sym-1045398"></a>

## SGraphTitleBar::RebuildBreadcrumbTrail

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 83 · prototype

```
void SGraphTitleBar::RebuildBreadcrumbTrail()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045386)

<a id="sym-1045399"></a>

## SGraphTitleBar::GetTitleForOneCrumb

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 85 · prototype

```
FText SGraphTitleBar::GetTitleForOneCrumb(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045381)

<a id="sym-1045400"></a>

## SGraphTitleBar::GetOuterGraph

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 88 · prototype

```
UEdGraph * SGraphTitleBar::GetOuterGraph(UObject * Obj)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045387)

Комментарий исходника

```
Function to fetch outer class which is of type UEGraph.
```

<a id="sym-1045401"></a>

## SGraphTitleBar::GetBlueprintTitle

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 91 · prototype

```
FText SGraphTitleBar::GetBlueprintTitle() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045388)

Комментарий исходника

```
Helper method used to show blueprint title in breadcrumbs
```

<a id="sym-1045402"></a>

## SGraphTitleBar::CreateBookmarkSelectionWidget

Source/Editor/Kismet/Private/SGraphTitleBar.h, строка 94 · prototype

```
TSharedRef<SWidget> SGraphTitleBar::CreateBookmarkSelectionWidget()
```

Комментарий исходника

```
Helper method used to create the bookmark selector widget
```

<a id="sym-1045403"></a>

## SGraphTitleBarAddNewBookmark::Construct

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 38 · function

```
void SGraphTitleBarAddNewBookmark::Construct(const FArguments & InArgs)
```

AST · строки 38–160

```
40 Записывает в EditorContextPtr значение InArgs._EditorPtr
42 Объявляет — SComboButton::FArguments Args;
43 Вызывает Args.ButtonContent() [ SNew(SImage) .Image(this, &SGraphTitleBarAddNewBookmark::GetAddButtonIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] .MenuContent() [ SNew(SBox) .MinDesiredWidth(300.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(8) .FillHeight(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(this, &SGraphTitleBarAddNewBookmark::GetPopupTitleText) .Font(FAppStyle::GetFontStyle("StandardDialog.LargeFont")) ] + SVerticalBox::Slot() .Padding(8, 4, 8, 8) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("BookmarkNameFieldLabel", "Name:")) ] + SHorizontalBox::Slot() .Padding(1) .FillWidth(1.f) [ SAssignNew(NameEntryWidget, SEditableTextBox) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SGraphTitleBarAddNewBookmark::OnNameTextCommitted) .OnTextChanged(this, &SGraphTitleBarAddNewBookmark::OnNameTextCommitted, ETextCommit::Default) .Text_Lambda([this]() -> FText { return CurrentNameText; }) ] ] + SVerticalBox::Slot() .Padding(8, 4, 4, 8) .AutoHeight() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RemoveButtonLabel", "Remove")) .Visibility_Lambda([this]() -> EVisibility { return CurrentViewBookmarkId.IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked(this, &SGraphTitleBarAddNewBookmark::OnRemoveButtonClicked) ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda([this]() -> FReply { SetIsOpen(false); return FReply::Handled(); }) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SPrimaryButton) .Text(this, &SGraphTitleBarAddNewBookmark::GetAddButtonLabel) .OnClicked(this, &SGraphTitleBarAddNewBookmark::OnAddButtonClicked) .IsEnabled(this, &SGraphTitleBarAddNewBookmark::IsAddButtonEnabled) ] ] ] ] ] .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("AddBookmarkButtonToolTip", "Bookmark Current Location")) .OnComboBoxOpened(this, &SGraphTitleBarAddNewBookmark::OnComboBoxOpened)
142 Вызывает SetMenuContentWidgetToFocus(NameEntryWidget)
144 Вызывает SetVisibility(MakeAttributeLambda([this]() { TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin(); if (EditorContext.IsValid()) { UEdGraph* FocusedGraph = EditorContext->GetFocusedGraph(); if (FocusedGraph != nullptr || CurrentViewBookmarkId.IsValid()) { return EVisibility::Visible; } } return EVisibility::Hidden; }))
159 Вызывает SComboButton::Construct(Args)
```

<a id="sym-1045404"></a>

## SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70102

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 86 · function

```
FText SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70102()
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Возвращает CurrentNameText
```

<a id="sym-1045405"></a>

## SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70202

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 103 · function

```
EVisibility SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70202()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Возвращает CurrentViewBookmarkId.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045406"></a>

## SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70302

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 122 · function

```
FReply SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70302()
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [this]
123 Вызывает SetIsOpen(false)
124 Возвращает FReply::Handled()
```

<a id="sym-1045407"></a>

## SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70402

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 145 · function

```
SGraphTitleBarAddNewBookmark::Construct::__anon7aefacb70402()
```

Лямбда AST · строки 145–157

```
144 Захват лямбды — [this]
146 Объявляет — TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin();
147 Если (EditorContext.IsValid())
149   Объявляет — UEdGraph* FocusedGraph = EditorContext->GetFocusedGraph();
150   Если (FocusedGraph != nullptr || CurrentViewBookmarkId.IsValid())
152     Возвращает EVisibility::Visible
156 Возвращает EVisibility::Hidden
```

<a id="sym-1045408"></a>

## SGraphTitleBarAddNewBookmark::GetPopupTitleText

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 162 · function

```
FText SGraphTitleBarAddNewBookmark::GetPopupTitleText() const
```

AST · строки 162–170

```
164 Если (CurrentViewBookmarkId.IsValid())
166   Возвращает LOCTEXT("EditBookmarkPopupTitle", "Edit Bookmark")
169 Возвращает LOCTEXT("NewBookmarkPopupTitle", "New Bookmark")
```

<a id="sym-1045409"></a>

## SGraphTitleBarAddNewBookmark::GetDefaultNameText

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 172 · function

```
FText SGraphTitleBarAddNewBookmark::GetDefaultNameText() const
```

AST · строки 172–230

```
174 Объявляет — FText ResultText = LOCTEXT("DefaultBookmarkLabel", "New Bookmark");
175 Объявляет — TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin();
176 Если (EditorContext.IsValid())
178   Объявляет — UBlueprint* Blueprint = EditorContext->GetBlueprintObj();
179   Вызывает check(Blueprint)
181   Если (CurrentViewBookmarkId.IsValid())
183     Объявляет — const FGuid& TargetNodeId = CurrentViewBookmarkId;
184     Объявляет — auto FindCurrentBookmarkNodeLambda = [TargetNodeId](const TArray<FBPEditorBookmarkNode>& InBookmarkNodesToSearch) { return InBookmarkNodesToSearch.FindByPredicate([TargetNodeId](const FBPEditorBookmarkNode& InNode) { return InNode.NodeGuid == TargetNodeId; }); };
190     Объявляет — const FBPEditorBookmarkNode* BookmarkNode = FindCurrentBookmarkNodeLambda(Blueprint->BookmarkNodes);
191     Если (BookmarkNode == nullptr)
194       Записывает в BookmarkNode значение FindCurrentBookmarkNodeLambda(GetDefault<UBlueprintEditorSettings>()->BookmarkNodes)
197     Если (ensure(BookmarkNode != nullptr))
199       Записывает в ResultText значение BookmarkNode->DisplayName
202   Иначе
204     Объявляет — int32 i = 1;
205     Объявляет — bool bNeedsCheck;
207     Тело цикла — do
209       Записывает в bNeedsCheck значение false
211       Перебор — for (const FBPEditorBookmarkNode& BookmarkNode : Blueprint->BookmarkNodes)
213         Если (ResultText.EqualTo(BookmarkNode.DisplayName))
215           Объявляет — const FEditedDocumentInfo* BookmarkInfo = Blueprint->Bookmarks.Find(BookmarkNode.NodeGuid);
216           Если (BookmarkInfo && BookmarkInfo->EditedObjectPath.ResolveObject() == EditorContext->GetFocusedGraph())
218             Записывает в ResultText значение FText::Format(LOCTEXT("DefaultBookmarkLabelWithIndex", "New Bookmark {0}"), ++i)
220             Записывает в bNeedsCheck значение true
221             Выходит из ближайшего цикла или switch — break;
207     Условие продолжения — (bNeedsCheck)
229 Возвращает ResultText
```

<a id="sym-1045410"></a>

## SGraphTitleBarAddNewBookmark::GetDefaultNameText::__anon7aefacb70502

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 185 · function

```
SGraphTitleBarAddNewBookmark::GetDefaultNameText::__anon7aefacb70502(const TArray<FBPEditorBookmarkNode>& InBookmarkNodesToSearch)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [TargetNodeId]
186 Возвращает InBookmarkNodesToSearch.FindByPredicate([TargetNodeId](const FBPEditorBookmarkNode& InNode) { return InNode.NodeGuid == TargetNodeId; })
```

<a id="sym-1045411"></a>

## SGraphTitleBarAddNewBookmark::GetDefaultNameText::__anon7aefacb70502::__anon7aefacb70602

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 186 · function

```
SGraphTitleBarAddNewBookmark::GetDefaultNameText::__anon7aefacb70502::__anon7aefacb70602(const FBPEditorBookmarkNode& InNode)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [TargetNodeId]
186 Возвращает InNode.NodeGuid == TargetNodeId
```

<a id="sym-1045412"></a>

## SGraphTitleBarAddNewBookmark::GetAddButtonIcon

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 232 · function

```
const FSlateBrush * SGraphTitleBarAddNewBookmark::GetAddButtonIcon() const
```

AST · строки 232–245

```
234 Объявляет — TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin();
235 Если (EditorContext.IsValid())
237   Объявляет — FGuid CurrentBookmarkId;
238   Вызывает EditorContext->GetViewBookmark(CurrentBookmarkId)
239   Если (CurrentBookmarkId.IsValid())
241     Возвращает FAppStyle::Get().GetBrush("GraphEditor.Bookmark")
244 Возвращает FAppStyle::Get().GetBrush("GraphEditor.Bookmark.Outline")
```

<a id="sym-1045413"></a>

## SGraphTitleBarAddNewBookmark::GetAddButtonLabel

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 247 · function

```
FText SGraphTitleBarAddNewBookmark::GetAddButtonLabel() const
```

AST · строки 247–255

```
249 Если (CurrentViewBookmarkId.IsValid())
251   Возвращает LOCTEXT("RenameButtonLabel", "Rename")
254 Возвращает LOCTEXT("AddButtonLabel", "Add")
```

<a id="sym-1045414"></a>

## SGraphTitleBarAddNewBookmark::OnComboBoxOpened

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 257 · function

```
void SGraphTitleBarAddNewBookmark::OnComboBoxOpened()
```

AST · строки 257–279

```
259 Вызывает CurrentViewBookmarkId.Invalidate()
261 Объявляет — TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin();
262 Если (EditorContext.IsValid())
264   Вызывает EditorContext->GetViewBookmark(CurrentViewBookmarkId)
267 Записывает в CurrentNameText значение GetDefaultNameText()
268 Если (CurrentViewBookmarkId.IsValid())
270   Записывает в OriginalNameText значение CurrentNameText
272 Иначе
274   Записывает в OriginalNameText значение FText::GetEmpty()
277 Вызывает check(NameEntryWidget.IsValid())
278 Вызывает NameEntryWidget->SetText(CurrentNameText)
```

<a id="sym-1045415"></a>

## SGraphTitleBarAddNewBookmark::OnAddButtonClicked

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 281 · function

```
FReply SGraphTitleBarAddNewBookmark::OnAddButtonClicked()
```

AST · строки 281–307

```
283 Объявляет — TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin();
284 Если (EditorContext.IsValid())
286   Если (CurrentViewBookmarkId.IsValid())
288     Вызывает EditorContext->RenameBookmark(CurrentViewBookmarkId, CurrentNameText)
290   Иначе
290     Если (UEdGraph* FocusedGraph = EditorContext->GetFocusedGraph())
292       Объявляет — FEditedDocumentInfo NewBookmarkInfo;
293       Записывает в NewBookmarkInfo.EditedObjectPath значение FocusedGraph
294       Объявляет — FVector2D Location;
295       Вызывает EditorContext->GetViewLocation(Location, NewBookmarkInfo.SavedZoomAmount)
296       Записывает в NewBookmarkInfo.SavedViewOffset значение Location
297       Если (FBPEditorBookmarkNode* NewNode = EditorContext->AddBookmark(CurrentNameText, NewBookmarkInfo))
299         Вызывает EditorContext->SetViewLocation(NewBookmarkInfo.SavedViewOffset, NewBookmarkInfo.SavedZoomAmount, NewNode->NodeGuid)
304 Вызывает SetIsOpen(false)
306 Возвращает FReply::Handled()
```

<a id="sym-1045416"></a>

## SGraphTitleBarAddNewBookmark::IsAddButtonEnabled

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 309 · function

```
bool SGraphTitleBarAddNewBookmark::IsAddButtonEnabled() const
```

AST · строки 309–312

```
311 Возвращает !CurrentNameText.IsEmpty() && CurrentNameText.CompareTo(OriginalNameText) != 0
```

<a id="sym-1045417"></a>

## SGraphTitleBarAddNewBookmark::OnRemoveButtonClicked

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 314 · function

```
FReply SGraphTitleBarAddNewBookmark::OnRemoveButtonClicked()
```

AST · строки 314–325

```
316 Объявляет — TSharedPtr<FBlueprintEditor> EditorContext = EditorContextPtr.Pin();
317 Если (EditorContext.IsValid() && CurrentViewBookmarkId.IsValid())
319   Вызывает EditorContext->RemoveBookmark(CurrentViewBookmarkId)
322 Вызывает SetIsOpen(false)
324 Возвращает FReply::Handled()
```

<a id="sym-1045418"></a>

## SGraphTitleBarAddNewBookmark::OnNameTextCommitted

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.cpp, строка 327 · function

```
void SGraphTitleBarAddNewBookmark::OnNameTextCommitted(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 327–335

```
329 Записывает в CurrentNameText значение InText
331 Если (CommitType == ETextCommit::OnEnter)
333   Вызывает OnAddButtonClicked()
```

<a id="sym-1045419"></a>

## SGraphTitleBarAddNewBookmark::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 16 · function

```
SGraphTitleBarAddNewBookmark::SLATE_BEGIN_ARGS(SGraphTitleBarAddNewBookmark)
```

AST · строки 16–18

```
17 Инициализирует — : _EditorPtr()
18 Пустое тело функции.
```

<a id="sym-1045420"></a>

## SGraphTitleBarAddNewBookmark::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 20 · prototype

```
SGraphTitleBarAddNewBookmark::SLATE_ARGUMENT(TWeakPtr<class FBlueprintEditor>,EditorPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1045421"></a>

## SGraphTitleBarAddNewBookmark::GetPopupTitleText

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 26 · prototype

```
FText SGraphTitleBarAddNewBookmark::GetPopupTitleText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045408)

<a id="sym-1045422"></a>

## SGraphTitleBarAddNewBookmark::GetDefaultNameText

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 27 · prototype

```
FText SGraphTitleBarAddNewBookmark::GetDefaultNameText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045409)

<a id="sym-1045423"></a>

## SGraphTitleBarAddNewBookmark::GetAddButtonIcon

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 28 · prototype

```
const FSlateBrush * SGraphTitleBarAddNewBookmark::GetAddButtonIcon() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045412)

<a id="sym-1045424"></a>

## SGraphTitleBarAddNewBookmark::GetAddButtonLabel

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 29 · prototype

```
FText SGraphTitleBarAddNewBookmark::GetAddButtonLabel() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045413)

<a id="sym-1045425"></a>

## SGraphTitleBarAddNewBookmark::OnComboBoxOpened

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 31 · prototype

```
void SGraphTitleBarAddNewBookmark::OnComboBoxOpened()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045414)

<a id="sym-1045426"></a>

## SGraphTitleBarAddNewBookmark::OnAddButtonClicked

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 32 · prototype

```
FReply SGraphTitleBarAddNewBookmark::OnAddButtonClicked()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045415)

<a id="sym-1045427"></a>

## SGraphTitleBarAddNewBookmark::IsAddButtonEnabled

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 33 · prototype

```
bool SGraphTitleBarAddNewBookmark::IsAddButtonEnabled() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045416)

<a id="sym-1045428"></a>

## SGraphTitleBarAddNewBookmark::OnRemoveButtonClicked

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 34 · prototype

```
FReply SGraphTitleBarAddNewBookmark::OnRemoveButtonClicked()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045417)

<a id="sym-1045429"></a>

## SGraphTitleBarAddNewBookmark::OnNameTextCommitted

Source/Editor/Kismet/Private/SGraphTitleBarAddNewBookmark.h, строка 35 · prototype

```
void SGraphTitleBarAddNewBookmark::OnNameTextCommitted(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045418)

<a id="sym-1045430"></a>

## SKismetInspectorUneditableComponentWarning::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 94 · function

```
SKismetInspectorUneditableComponentWarning::SLATE_BEGIN_ARGS(SKismetInspectorUneditableComponentWarning)
```

AST · строки 94–97

```
95 Инициализирует — : _WarningText() , _OnHyperlinkClicked()
97 Пустое тело функции.
```

<a id="sym-1045431"></a>

## SKismetInspectorUneditableComponentWarning::SLATE_ATTRIBUTE

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 100 · function

```
SKismetInspectorUneditableComponentWarning::SLATE_ATTRIBUTE(FText,WarningText)
```

Границы Ctags · строки 100–139

```
110 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Justification(ETextJustify::Left) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(InArgs._WarningText) .AutoWrapText(true) + SRichTextBlock::HyperlinkDecorator(TEXT("HyperlinkDecorator"), InArgs._OnHyperlinkClicked) ] ] ]
```

<a id="sym-1045432"></a>

## SKismetInspector::Tick

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 155 · function

```
void SKismetInspector::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 155–175

```
157 Если (bRefreshOnTick)
160   Если (StructToDisplay.IsValid())
162     Вызывает UpdateFromSingleStruct(StructToDisplay)
163     Вызывает StructToDisplay.Reset()
165   Иначе
167     Объявляет — FKismetSelectionInfo SelectionInfo;
168     Вызывает RefreshPropertyObjects.Remove(nullptr)
169     Вызывает UpdateFromObjects(RefreshPropertyObjects, SelectionInfo, RefreshOptions)
170     Вызывает RefreshPropertyObjects.Empty()
173   Записывает в bRefreshOnTick значение false
```

<a id="sym-1045433"></a>

## SKismetInspector::MakeContextualEditingWidget

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 177 · function

```
TSharedRef<SWidget> SKismetInspector::MakeContextualEditingWidget(struct FKismetSelectionInfo & SelectionInfo,const FShowDetailsOptions & Options)
```

AST · строки 177–258

```
179 Объявляет — TSharedRef< SVerticalBox > ContextualEditingWidget = SNew( SVerticalBox );
181 Если (bShowTitleArea)
183   Если (SelectedObjects.Num() == 0)
186     Операция — ContextualEditingWidget->AddSlot() .AutoHeight() .HAlign( HAlign_Center ) .Padding( 2.0f, 14.0f, 2.0f, 2.0f ) [ SNew( STextBlock ) .Text( LOCTEXT("NoNodesSelected", "Select a node to edit details.") ) ]
195   Иначе
198     Операция — ContextualEditingWidget->AddSlot() .AutoHeight() .Padding( 2.0f, 0.0f, 2.0f, 0.0f ) [ SNew(STextBlock) .Text(this, &SKismetInspector::GetContextualEditingWidgetTitle) ]
209 Вызывает PropertyView->HideFilterArea(Options.bHideFilterArea)
210 Вызывает PropertyView->SetObjects(SelectionInfo.ObjectsForPropertyEditing, Options.bForceRefresh)
212 Если (SelectionInfo.ObjectsForPropertyEditing.Num())
214   Операция — ContextualEditingWidget->AddSlot() .FillHeight( 0.9f ) .VAlign( VAlign_Top ) [ SNew( SBox ) .Visibility(this, &SKismetInspector::GetPropertyViewVisibility) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 0,0,0,1) ) [ SNew(SKismetInspectorUneditableComponentWarning) .Visibility(this, &SKismetInspector::GetInheritedBlueprintComponentWarningVisibility) .WarningText(NSLOCTEXT("SKismetInspector", "BlueprintUneditableInheritedComponentWarning", "Components flagged as not editable when inherited must be edited in the <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">Parent Blueprint</>")) .OnHyperlinkClicked(this, &SKismetInspector::OnInheritedBlueprintComponentWarningHyperlinkClicked) ] +SVerticalBox::Slot() [ PropertyView.ToSharedRef() ] ] ]
238   Операция — ContextualEditingWidget->AddSlot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("TogglePublicView", "Toggle Public View")) .IsChecked(this, &SKismetInspector::GetPublicViewCheckboxState) .OnCheckStateChanged(this, &SKismetInspector::SetPublicViewCheckboxState) [ SNew(STextBlock) .Text(LOCTEXT("PublicViewCheckboxLabel", "Public View")) ] .Visibility_Lambda([bShowPublicView = this->bShowPublicView]() { return bShowPublicView.Get() ? EVisibility::Visible : EVisibility::Hidden; }) ]
257 Возвращает ContextualEditingWidget
```

<a id="sym-1045434"></a>

## SKismetInspector::MakeContextualEditingWidget::__anonb01e42690102

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 251 · function

```
SKismetInspector::MakeContextualEditingWidget::__anonb01e42690102()
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [bShowPublicView = this->bShowPublicView]
252 Возвращает bShowPublicView.Get() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1045435"></a>

## SKismetInspector::SetOwnerTab

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 260 · function

```
void SKismetInspector::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

Выполняет присваивание OwnerTab из Tab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–263

```
262 Записывает в OwnerTab значение Tab
```

<a id="sym-1045436"></a>

## SKismetInspector::GetOwnerTab

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 265 · function

```
TSharedPtr<SDockTab> SKismetInspector::GetOwnerTab() const
```

Возвращает результат OwnerTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает OwnerTab.Pin()
```

<a id="sym-1045437"></a>

## SKismetInspector::IsSelected

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 270 · function

```
bool SKismetInspector::IsSelected(UObject * Object) const
```

AST · строки 270–281

```
272 Перебор — for ( const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects )
274   Если ( SelectedObject.Get() == Object )
276     Возвращает true
280 Возвращает false
```

<a id="sym-1045438"></a>

## SKismetInspector::GetSelectedObjects

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 283 · function

```
const TArray<TWeakObjectPtr<UObject>> & SKismetInspector::GetSelectedObjects() const
```

Границы Ctags · строки 283–286

```
285 Возвращает SelectedObjects
```

<a id="sym-1045439"></a>

## SKismetInspector::AddReferencedObjects

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 288 · function

```
void SKismetInspector::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами RefreshPropertyObjects. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает Collector.AddReferencedObjects(RefreshPropertyObjects)
```

<a id="sym-1045440"></a>

## SKismetInspector::GetReferencerName

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 293 · function

```
FString SKismetInspector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SKismetInspector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает TEXT("SKismetInspector")
```

<a id="sym-1045441"></a>

## SKismetInspector::GetContextualEditingWidgetTitle

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 298 · function

```
FText SKismetInspector::GetContextualEditingWidgetTitle() const
```

AST · строки 298–378

```
300 Объявляет — FText Title = PropertyViewTitle;
301 Если (Title.IsEmpty())
303   Если (SelectedObjects.Num() == 1 && SelectedObjects[0].IsValid())
305     Объявляет — UObject* Object = SelectedObjects[0].Get();
307     Если (UEdGraphNode* Node = Cast<UEdGraphNode>(Object))
309       Записывает в Title значение Node->GetNodeTitle(ENodeTitleType::ListView)
311     Иначе
311       Если (USCS_Node* SCSNode = Cast<USCS_Node>(Object))
313         Если (SCSNode->ComponentTemplate != nullptr)
315           Объявляет — const FName VariableName = SCSNode->GetVariableName();
316           Если (VariableName != NAME_None)
318             Записывает в Title значение FText::Format(LOCTEXT("TemplateForFmt", "Template for {0}"), FText::FromName(VariableName))
320           Иначе
322             Записывает в Title значение FText::Format(LOCTEXT("Name_TemplateFmt", "{0} Template"), FText::FromString(SCSNode->ComponentTemplate->GetClass()->GetName()))
326       Иначе
326         Если (UK2Node_AddComponent* ComponentNode = Cast<UK2Node_AddComponent>(Object))
329           Если (UActorComponent* Template = ComponentNode->GetTemplateFromNode())
331             Записывает в Title значение FText::Format(LOCTEXT("Name_TemplateFmt", "{0} Template"), FText::FromString(Template->GetClass()->GetName()))
335     Если (Title.IsEmpty())
337       Записывает в Title значение FText::FromString(UKismetSystemLibrary::GetDisplayName(Object))
340   Иначе
340     Если (SelectedObjects.Num() > 1)
342       Объявляет — UClass* BaseClass = nullptr;
344       Цикл — for (auto ObjectWkPtrIt = SelectedObjects.CreateConstIterator(); ObjectWkPtrIt; ++ObjectWkPtrIt)
346         Объявляет — TWeakObjectPtr<UObject> ObjectWkPtr = *ObjectWkPtrIt;
347         Если (ObjectWkPtr.IsValid())
349           Объявляет — UObject* Object = ObjectWkPtr.Get();
350           Объявляет — UClass* ObjClass = Object->GetClass();
352           Если (UEdGraphNode* Node = Cast<UEdGraphNode>(Object))
355             Записывает в ObjClass значение UEdGraphNode::StaticClass()
359           Если (BaseClass == nullptr)
361             Записывает в BaseClass значение ObjClass
362             Вызывает checkSlow(ObjClass)
364           Цикл с условием — while (!ObjClass->IsChildOf(BaseClass))
366             Записывает в BaseClass значение BaseClass->GetSuperClass()
371       Если (BaseClass)
373         Записывает в Title значение FText::Format(LOCTEXT("MultipleObjectsSelectedFmt", "{0} {1} selected"), FText::AsNumber(SelectedObjects.Num()), FText::FromString(BaseClass->GetName() + TEXT("s")))
377 Возвращает Title
```

<a id="sym-1045442"></a>

## SKismetInspector::Construct

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 380 · function

```
void SKismetInspector::Construct(const FArguments & InArgs)
```

AST · строки 380–505

```
382 Записывает в bShowInspectorPropertyView значение true
383 Записывает в PublicViewState значение ECheckBoxState::Unchecked
384 Записывает в bComponenetDetailsCustomizationEnabled значение false
385 Записывает в bRefreshOnTick значение false
387 Записывает в BlueprintEditorPtr значение InArgs._Kismet2
388 Записывает в bShowPublicView значение InArgs._ShowPublicViewControl
389 Записывает в bShowTitleArea значение InArgs._ShowTitleArea
390 Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = BlueprintEditorPtr.Pin();
393 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
395 Объявляет — FNotifyHook* NotifyHook = nullptr;
396 Если (InArgs._SetNotifyHook)
398   Записывает в NotifyHook значение Kismet2.Get()
401 Объявляет — FDetailsViewArgs DetailsViewArgs;
402 Записывает в DetailsViewArgs.NameAreaSettings значение InArgs._HideNameArea ? FDetailsViewArgs::HideNameArea : FDetailsViewArgs::ObjectsUseNameArea
403 Записывает в DetailsViewArgs.bHideSelectionTip значение true
404 Записывает в DetailsViewArgs.NotifyHook значение NotifyHook
405 Записывает в DetailsViewArgs.ViewIdentifier значение InArgs._ViewIdentifier
406 Записывает в DetailsViewArgs.ExternalScrollbar значение InArgs._ExternalScrollbar
407 Записывает в DetailsViewArgs.ScrollbarAlignment значение InArgs._ScrollbarAlignment
408 Записывает в DetailsViewArgs.bShowSectionSelector значение InArgs._ShowSectionSelector
409 Если (Kismet2.IsValid())
411   Объявляет — TSharedPtr<IClassViewerFilter> ImportedClassFilter = Kismet2->GetImportedClassViewerFilter();
412   Если (ImportedClassFilter.IsValid())
414     Вызывает DetailsViewArgs.ClassViewerFilters.Add(ImportedClassFilter.ToSharedRef())
418 Записывает в PropertyView значение EditModule.CreateDetailView( DetailsViewArgs )
421 Вызывает PropertyView->SetIsPropertyVisibleDelegate( FIsPropertyVisible::CreateSP(this, &SKismetInspector::IsPropertyVisible) )
422 Вызывает PropertyView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SKismetInspector::IsPropertyEditingEnabled))
424 Записывает в IsPropertyEditingEnabledDelegate значение InArgs._IsPropertyEditingEnabledDelegate
425 Записывает в UserOnFinishedChangingProperties значение InArgs._OnFinishedChangingProperties
427 Объявляет — TWeakPtr<SMyBlueprint> MyBlueprint = Kismet2.IsValid() ? Kismet2->GetMyBlueprintWidget() : InArgs._MyBlueprintWidget;
429 Если ( MyBlueprint.IsValid() )
431   Объявляет — FOnGetDetailCustomizationInstance LayoutDelegateDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintDelegateActionDetails::MakeInstance, MyBlueprint);
432   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UMulticastDelegatePropertyWrapper::StaticClass(), LayoutDelegateDetails)
435   Объявляет — FOnGetDetailCustomizationInstance LayoutGraphDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintGraphActionDetails::MakeInstance, MyBlueprint, InArgs._ShowLocalVariables);
436   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UEdGraph::StaticClass(), LayoutGraphDetails)
437   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UK2Node_EditablePinBase::StaticClass(), LayoutGraphDetails)
438   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UK2Node_CallFunction::StaticClass(), LayoutGraphDetails)
440   Объявляет — FOnGetDetailCustomizationInstance LayoutVariableDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintVarActionDetails::MakeInstance, MyBlueprint);
441   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UPropertyWrapper::StaticClass(), LayoutVariableDetails)
442   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UK2Node_VariableGet::StaticClass(), LayoutVariableDetails)
443   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UK2Node_VariableSet::StaticClass(), LayoutVariableDetails)
445   Вызывает PropertyView->RegisterInstancedCustomPropertyTypeLayout(FMemberReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlueprintMemberReferenceDetails::MakeInstance, MyBlueprint))
448 Если (Kismet2.IsValid() && Kismet2->IsEditingSingleBlueprint())
450   Объявляет — FOnGetDetailCustomizationInstance LayoutOptionDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintGlobalOptionsDetails::MakeInstance, BlueprintEditorPtr);
451   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UBlueprint::StaticClass(), LayoutOptionDetails)
453   Объявляет — FOnGetDetailCustomizationInstance LayoutFormatTextDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FFormatTextDetails::MakeInstance);
454   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UK2Node_FormatText::StaticClass(), LayoutFormatTextDetails)
456   Объявляет — FOnGetDetailCustomizationInstance LayoutBitmaskLiteralDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBitmaskLiteralDetails::MakeInstance);
457   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UK2Node_BitmaskLiteral::StaticClass(), LayoutBitmaskLiteralDetails)
459   Объявляет — FOnGetDetailCustomizationInstance LayoutDocumentationDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintDocumentationDetails::MakeInstance, BlueprintEditorPtr);
460   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UEdGraphNode_Documentation::StaticClass(), LayoutDocumentationDetails)
462   Объявляет — FOnGetDetailCustomizationInstance GraphNodeDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintGraphNodeDetails::MakeInstance, BlueprintEditorPtr);
463   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UEdGraphNode::StaticClass(), GraphNodeDetails)
465   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UChildActorComponent::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FChildActorComponentDetails::MakeInstance, BlueprintEditorPtr))
470 Операция — ChildSlot [ SNew(SVerticalBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("BlueprintInspector"))) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew( ContextualEditingBorderWidget, SBorder ) .Padding(0.0f) .BorderImage( FAppStyle::GetBrush("NoBorder") ) ] ]
484 Объявляет — TArray<UObject*> InitialSelectedObjects;
485 Объявляет — FKismetSelectionInfo SelectionInfo;
486 Вызывает UpdateFromObjects(InitialSelectedObjects, SelectionInfo, SKismetInspector::FShowDetailsOptions(FText::GetEmpty(), true))
489 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
490 Записывает в StructureViewArgs.bShowObjects значение true
491 Записывает в StructureViewArgs.bShowAssets значение true
492 Записывает в StructureViewArgs.bShowClasses значение true
493 Записывает в StructureViewArgs.bShowInterfaces значение true
495 Объявляет — FDetailsViewArgs ViewArgs;
496 Записывает в ViewArgs.bAllowSearch значение false
497 Записывает в ViewArgs.bHideSelectionTip значение false
498 Записывает в ViewArgs.bShowObjectLabel значение false
499 Записывает в ViewArgs.NotifyHook значение NotifyHook
501 Записывает в StructureDetailsView значение EditModule.CreateStructureDetailView(ViewArgs, StructureViewArgs, StructToDisplay, LOCTEXT("Struct", "Struct View"))
502 Вызывает StructureDetailsView->GetDetailsView()->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SKismetInspector::IsStructViewPropertyReadOnly))
503 Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().Clear()
504 Вызывает StructureDetailsView->GetOnFinishedChangingPropertiesDelegate().Add(UserOnFinishedChangingProperties)
```

<a id="sym-1045443"></a>

## SKismetInspector::EnableComponentDetailsCustomization

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 507 · function

```
void SKismetInspector::EnableComponentDetailsCustomization(bool bEnable)
```

AST · строки 507–538

```
511 Операция — class FActorDetailsOverrideCustomization : public IDetailCustomization { public: /** IDetailCustomization interface */ virtual void CustomizeDetails(IDetailLayoutBuilder& DetailLayout) override {} static TSharedRef<class IDetailCustomization> MakeInstance() { return MakeShareable(new FActorDetailsOverrideCustomization()); } }
523 Записывает в bComponenetDetailsCustomizationEnabled значение bEnable
525 Если (bEnable)
527   Объявляет — FOnGetDetailCustomizationInstance ActorOverrideDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FActorDetailsOverrideCustomization::MakeInstance);
528   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(AActor::StaticClass(), ActorOverrideDetails)
530   Объявляет — FOnGetDetailCustomizationInstance LayoutComponentDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlueprintComponentDetails::MakeInstance, BlueprintEditorPtr);
531   Вызывает PropertyView->RegisterInstancedCustomPropertyLayout(UActorComponent::StaticClass(), LayoutComponentDetails)
533 Иначе
535   Вызывает PropertyView->UnregisterInstancedCustomPropertyLayout(AActor::StaticClass())
536   Вызывает PropertyView->UnregisterInstancedCustomPropertyLayout(UActorComponent::StaticClass())
```

<a id="sym-1045444"></a>

## SKismetInspector::EnableComponentDetailsCustomization::FActorDetailsOverrideCustomization::CustomizeDetails

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 515 · function

```
void SKismetInspector::EnableComponentDetailsCustomization::FActorDetailsOverrideCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 515–515

```
515 Пустое тело функции.
```

<a id="sym-1045445"></a>

## SKismetInspector::EnableComponentDetailsCustomization::FActorDetailsOverrideCustomization::MakeInstance

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 517 · function

```
TSharedRef<class IDetailCustomization> SKismetInspector::EnableComponentDetailsCustomization::FActorDetailsOverrideCustomization::MakeInstance()
```

AST · строки 517–520

```
519 Возвращает MakeShareable(new FActorDetailsOverrideCustomization())
```

<a id="sym-1045446"></a>

## SKismetInspector::ShowDetailsForSingleObject

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 541 · function

```
void SKismetInspector::ShowDetailsForSingleObject(UObject * Object,const FShowDetailsOptions & Options)
```

AST · строки 541–556

```
543 Объявляет — TArray<UObject*> PropertyObjects;
545 Если (Object != nullptr)
547   Вызывает PropertyObjects.Add(Object)
550 Если (PropertyView)
552   Вызывает PropertyView->SetObjectFilter(nullptr)
555 Вызывает ShowDetailsForObjects(PropertyObjects, Options)
```

<a id="sym-1045447"></a>

## SKismetInspector::ShowDetailsForObjects

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 558 · function

```
void SKismetInspector::ShowDetailsForObjects(const TArray<UObject * > & PropertyObjects,const FShowDetailsOptions & Options)
```

AST · строки 558–564

```
561 Записывает в RefreshPropertyObjects значение PropertyObjects
562 Записывает в RefreshOptions значение Options
563 Записывает в bRefreshOnTick значение true
```

<a id="sym-1045448"></a>

## SKismetInspector::ShowSingleStruct

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 567 · function

```
void SKismetInspector::ShowSingleStruct(TSharedPtr<FStructOnScope> InStructToDisplay)
```

AST · строки 567–588

```
569 Объявляет — static bool bIsReentrant = false;
570 Если (!bIsReentrant)
572   Записывает в bIsReentrant значение true
575   Если (FSlateApplication::Get().HasFocusedDescendants(AsShared()))
577     Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
579   Записывает в bIsReentrant значение false
582 Записывает в StructToDisplay значение InStructToDisplay
586 Вызывает StructureDetailsView->SetStructureData(InStructToDisplay)
587 Записывает в bRefreshOnTick значение true
```

<a id="sym-1045449"></a>

## SKismetInspector::AddPropertiesRecursive

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 590 · function

```
void SKismetInspector::AddPropertiesRecursive(FProperty * Property)
```

AST · строки 590–613

```
592 Если (Property != nullptr)
595   Вызывает SelectedObjectProperties.Add(Property)
598   Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
599   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
600   Если ( StructProperty != nullptr && StructProperty->Struct != nullptr)
602     Цикл — for (TFieldIterator<FProperty> StructPropIt(StructProperty->Struct); StructPropIt; ++StructPropIt)
604       Объявляет — FProperty* InsideStructProperty = *StructPropIt;
605       Вызывает AddPropertiesRecursive(InsideStructProperty)
608   Иначе
608     Если ( ArrayProperty && ArrayProperty->Inner->IsA<FStructProperty>() )
610       Вызывает AddPropertiesRecursive(ArrayProperty->Inner)
```

<a id="sym-1045450"></a>

## SKismetInspector::UpdateFromSingleStruct

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 615 · function

```
void SKismetInspector::UpdateFromSingleStruct(const TSharedPtr<FStructOnScope> & InStructToDisplay)
```

AST · строки 615–624

```
617 Если (StructureDetailsView.IsValid())
619   Вызывает SelectedObjects.Empty()
622   Вызывает ContextualEditingBorderWidget->SetContent(StructureDetailsView->GetWidget().ToSharedRef())
```

<a id="sym-1045451"></a>

## SKismetInspector::UpdateFromObjects

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 626 · function

```
void SKismetInspector::UpdateFromObjects(const TArray<UObject * > & PropertyObjects,struct FKismetSelectionInfo & SelectionInfo,const FShowDetailsOptions & Options)
```

AST · строки 626–812

```
631 Объявляет — bool bEnableComponentCustomization = false;
633 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
634 Если (BlueprintEditor.IsValid())
636   Если (BlueprintEditor->CanAccessComponentsMode())
638     Перебор — for (UObject* PropertyObject : PropertyObjects)
640       Если (PropertyObject && !PropertyObject->IsValidLowLevel())
642         Вызывает ensureMsgf(false, TEXT("Object in KismetInspector is invalid, see TTP 281915"))
643         Переходит к следующей итерации — continue;
646       Если (PropertyObject->IsA<UActorComponent>())
648         Записывает в bEnableComponentCustomization значение true
649         Выходит из ближайшего цикла или switch — break;
655 Вызывает EnableComponentDetailsCustomization(bEnableComponentCustomization)
657 Если (!Options.bForceRefresh)
660   Объявляет — bool bEquivalentSets = (PropertyObjects.Num() == SelectedObjects.Num());
661   Если (bEquivalentSets)
664     Цикл — for (int32 i = 0; i < PropertyObjects.Num(); i++)
666       Если (PropertyObjects[i] != SelectedObjects[i].Get())
668         Если (PropertyObjects[i] && !PropertyObjects[i]->IsValidLowLevel())
670           Вызывает ensureMsgf(false, TEXT("Object in KismetInspector is invalid, see TTP 281915"))
671           Переходит к следующей итерации — continue;
674         Записывает в bEquivalentSets значение false
675         Выходит из ближайшего цикла или switch — break;
680   Если (bEquivalentSets)
682     Завершает вызов без значения
686 Вызывает PropertyView->OnFinishedChangingProperties().Clear()
687 Вызывает PropertyView->OnFinishedChangingProperties().Add(UserOnFinishedChangingProperties)
688 Вызывает PropertyView->OnFinishedChangingProperties().AddSP(this, &SKismetInspector::OnFinishedChangingProperties)
691 Вызывает SelectedObjects.Empty()
693 Цикл — for (auto ObjectIt = PropertyObjects.CreateConstIterator(); ObjectIt; ++ObjectIt)
695   Если (UObject* Object = *ObjectIt)
697     Если (!Object->IsValidLowLevel())
699       Вызывает ensureMsgf(false, TEXT("Object in KismetInspector is invalid, see TTP 281915"))
700       Переходит к следующей итерации — continue;
703     Вызывает SelectedObjects.Add(Object)
705     Если (USCS_Node* SCSNode = Cast<USCS_Node>(Object))
708       Объявляет — UActorComponent* NodeComponent = SCSNode->ComponentTemplate;
709       Если (NodeComponent != nullptr)
711         Вызывает SelectionInfo.ObjectsForPropertyEditing.Add(NodeComponent)
712         Вызывает SelectionInfo.EditableComponentTemplates.Add(NodeComponent)
715     Иначе
715       Если (UK2Node* K2Node = Cast<UK2Node>(Object))
718         Если (UK2Node_AddComponent* ComponentNode = Cast<UK2Node_AddComponent>(K2Node))
720           Если (UActorComponent* Template = ComponentNode->GetTemplateFromNode())
722             Вызывает SelectionInfo.ObjectsForPropertyEditing.Add(Template)
723             Вызывает SelectionInfo.EditableComponentTemplates.Add(Template)
728         Если (K2Node->ShouldShowNodeProperties())
730           Вызывает SelectionInfo.ObjectsForPropertyEditing.Add(Object)
733       Иначе
733         Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Object))
735           Объявляет — AActor* Owner = ActorComponent->GetOwner();
736           Если (Owner != nullptr && Owner->HasAnyFlags(RF_ClassDefaultObject))
738             Вызывает SelectionInfo.ObjectsForPropertyEditing.AddUnique(ActorComponent)
739             Вызывает SelectionInfo.EditableComponentTemplates.Add(ActorComponent)
741           Иначе
744             Вызывает SelectionInfo.ObjectsForPropertyEditing.AddUnique(ActorComponent)
747         Иначе
750           Вызывает SelectionInfo.ObjectsForPropertyEditing.AddUnique(Object)
756 Вызывает SelectedObjectProperties.Empty()
759 Если (SelectionInfo.EditableComponentTemplates.Num())
761   Цикл — for (auto CompIt = SelectionInfo.EditableComponentTemplates.CreateIterator(); CompIt; ++CompIt)
763     Объявляет — UActorComponent* EditableComponentTemplate = *CompIt;
764     Вызывает check(EditableComponentTemplate != nullptr)
767     Цикл — for (TFieldIterator<FProperty> PropIt(EditableComponentTemplate->GetClass()); PropIt; ++PropIt)
769       Объявляет — FProperty* Property = *PropIt;
770       Вызывает check(Property != nullptr)
772       Вызывает AddPropertiesRecursive(Property)
776     Цикл — for (auto ObjIt = SelectionInfo.ObjectsForPropertyEditing.CreateIterator(); ObjIt; ++ObjIt)
778       Объявляет — UObject* Object = *ObjIt;
779       Вызывает check(Object != nullptr)
781       Если (Object != EditableComponentTemplate)
783         Если (FObjectProperty* ObjectProperty = FindFProperty<FObjectProperty>(Object->GetClass(), EditableComponentTemplate->GetFName()))
785           Вызывает SelectedObjectProperties.Add(ObjectProperty)
787         Иначе
789           Объявляет — FProperty* ReferencingProperty = FComponentEditorUtils::GetPropertyForEditableNativeComponent(EditableComponentTemplate);
790           Если (ReferencingProperty == nullptr)
792             Если (UActorComponent* Archetype = Cast<UActorComponent>(EditableComponentTemplate->GetArchetype()))
794               Записывает в ReferencingProperty значение FComponentEditorUtils::GetPropertyForEditableNativeComponent(Archetype)
797           Если (ReferencingProperty)
799             Вызывает SelectedObjectProperties.Add(ReferencingProperty)
807 Записывает в PropertyViewTitle значение Options.ForcedTitle
808 Записывает в bShowComponents значение Options.bShowComponents
811 Вызывает ContextualEditingBorderWidget->SetContent( MakeContextualEditingWidget(SelectionInfo, Options) )
```

<a id="sym-1045452"></a>

## SKismetInspector::IsStructViewPropertyReadOnly

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 814 · function

```
bool SKismetInspector::IsStructViewPropertyReadOnly(const struct FPropertyAndParent & PropertyAndParent) const
```

AST · строки 814–823

```
816 Объявляет — const FProperty& Property = PropertyAndParent.Property;
817 Если (Property.HasAnyPropertyFlags(CPF_EditConst))
819   Возвращает true
822 Возвращает false
```

<a id="sym-1045453"></a>

## SKismetInspector::IsAnyParentOrContainerSelected

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 825 · function

```
bool SKismetInspector::IsAnyParentOrContainerSelected(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 825–843

```
827 Перебор — for (const FProperty* CurrentProperty : PropertyAndParent.ParentProperties)
829   Если (SelectedObjectProperties.Find(const_cast<FProperty*>(CurrentProperty)))
831     Возвращает true
835   Объявляет — const FProperty* CurrentOuter = CurrentProperty->GetOwner<FProperty>();
836   Если (CurrentOuter != nullptr && SelectedObjectProperties.Find(const_cast<FProperty*>(CurrentOuter)))
838     Возвращает true
842 Возвращает false
```

<a id="sym-1045454"></a>

## SKismetInspector::IsPropertyVisible

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 845 · function

```
bool SKismetInspector::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 845–960

```
847 Объявляет — const FProperty& Property = PropertyAndParent.Property;
850 Если ((ECheckBoxState::Checked == PublicViewState) && Property.HasAnyPropertyFlags(CPF_DisableEditOnInstance))
852   Возвращает false
856 Объявляет — bool bIsEditingTemplate = true;
857 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
859   Объявляет — UObject* Object = SelectedObject.Get();
860   Если (!Object || !Object->IsTemplate())
862     Записывает в bIsEditingTemplate значение false
863     Выходит из ближайшего цикла или switch — break;
867 Если (bIsEditingTemplate)
871   Объявляет — bool bVariableAddedInCurrentBlueprint = false;
872   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
873   Объявляет — const UBlueprint* Blueprint = BlueprintEditor.IsValid() ? BlueprintEditor->GetBlueprintObj() : nullptr;
875   Объявляет — auto WasAddedInThisBlueprint = [Blueprint](const FProperty* Property) { if (const UClass* OwningClass = Property->GetOwnerClass()) { return Blueprint && OwningClass->ClassGeneratedBy.Get() == Blueprint; } return false; };
884   Обновляет bVariableAddedInCurrentBlueprint операцией |= с WasAddedInThisBlueprint(&Property)
886   Перебор — for (const FProperty* Parent : PropertyAndParent.ParentProperties)
888     Обновляет bVariableAddedInCurrentBlueprint операцией |= с WasAddedInThisBlueprint(Parent)
892   Если (!bVariableAddedInCurrentBlueprint)
894     Если (Property.HasAnyPropertyFlags(CPF_DisableEditOnTemplate) || Property.GetBoolMetaData(FBlueprintMetadata::MD_Private))
896       Возвращает false
899     Перебор — for (const FProperty* Parent : PropertyAndParent.ParentProperties)
901       Если (Property.HasAnyPropertyFlags(CPF_DisableEditOnTemplate) || Parent->GetBoolMetaData(FBlueprintMetadata::MD_Private))
903         Возвращает false
910 Объявляет — const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(&Property);
911 Объявляет — const FSetProperty* SetProperty = CastField<const FSetProperty>(&Property);
912 Объявляет — const FMapProperty* MapProperty = CastField<const FMapProperty>(&Property);
914 Объявляет — const FProperty* TestProperty = ArrayProperty ? ArrayProperty->Inner : &Property;
915 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(TestProperty);
916 Объявляет — bool bIsActorProperty = (ObjectProperty != nullptr && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(AActor::StaticClass()));
918 Если (bIsEditingTemplate && Property.HasAnyPropertyFlags(CPF_DisableEditOnTemplate) && bIsActorProperty)
922   Возвращает false
925 Объявляет — bool bIsComponent = (ObjectProperty != nullptr && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(UActorComponent::StaticClass()));
926 Если (!bShowComponents && bIsComponent)
929   Возвращает false
933 Если (SelectedObjectProperties.Find(const_cast<FProperty*>(&Property)))
936   Возвращает true
938 Иначе
938   Если (PropertyAndParent.ParentProperties.Num() > 0 && SelectedObjectProperties.Num() > 0)
940     Если (IsAnyParentOrContainerSelected(PropertyAndParent))
942       Возвращает true
945   Иначе
945     Если (ArrayProperty || MapProperty || SetProperty)
948       Перебор — for (const TWeakFieldPtr<FProperty>& CurProp : SelectedObjectProperties)
950         Если ((ArrayProperty && (ArrayProperty->PropertyFlags & CPF_Edit) && CurProp->GetFName() == ArrayProperty->GetFName()) || (MapProperty && (MapProperty->PropertyFlags & CPF_Edit) && CurProp->GetFName() == MapProperty->GetFName()) || (SetProperty && (SetProperty->PropertyFlags & CPF_Edit) && CurProp->GetFName() == SetProperty->GetFName()))
954           Возвращает true
959 Возвращает SelectedObjectProperties.Num() == 0
```

<a id="sym-1045455"></a>

## SKismetInspector::IsPropertyVisible::__anonb01e42690202

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 876 · function

```
SKismetInspector::IsPropertyVisible::__anonb01e42690202(const FProperty* Property)
```

Лямбда AST · строки 876–882

```
875 Захват лямбды — [Blueprint]
877 Если (const UClass* OwningClass = Property->GetOwnerClass())
879   Возвращает Blueprint && OwningClass->ClassGeneratedBy.Get() == Blueprint
881 Возвращает false
```

<a id="sym-1045456"></a>

## SKismetInspector::SetPropertyWindowContents

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 962 · function

```
void SKismetInspector::SetPropertyWindowContents(TArray<UObject * > Objects)
```

AST · строки 962–969

```
964 Если (FSlateApplication::IsInitialized())
966   Вызывает check(PropertyView.IsValid())
967   Вызывает PropertyView->SetObjects(Objects)
```

<a id="sym-1045457"></a>

## SKismetInspector::GetPropertyViewVisibility

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 971 · function

```
EVisibility SKismetInspector::GetPropertyViewVisibility() const
```

Выбирает возвращаемое выражение по условию bShowInspectorPropertyView. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 971–974

```
973 Возвращает bShowInspectorPropertyView? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045458"></a>

## SKismetInspector::IsPropertyEditingEnabled

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 976 · function

```
bool SKismetInspector::IsPropertyEditingEnabled() const
```

AST · строки 976–1025

```
978 Объявляет — bool bIsEditable = true;
980 Если (BlueprintEditorPtr.IsValid())
982   Если (GetDefault<UEditorExperimentalSettings>()->bAllowPotentiallyUnsafePropertyEditing == false)
984     Записывает в bIsEditable значение BlueprintEditorPtr.Pin()->InEditingMode()
986   Иначе
989     Если (GEditor->GetPIEWorldContext() == nullptr)
991       Записывает в bIsEditable значение BlueprintEditorPtr.Pin()->InEditingMode()
996 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
998   Если (UActorComponent* Component = Cast<UActorComponent>(SelectedObject.Get()))
1000     Если (!CastChecked<UActorComponent>(Component->GetArchetype())->IsEditableWhenInherited())
1002       Записывает в bIsEditable значение false
1003       Выходит из ближайшего цикла или switch — break;
1006   Иначе
1006     Если (UEdGraphNode* EdGraphNode = Cast<UEdGraphNode>(SelectedObject.Get()))
1008       Если (UEdGraph* OuterGraph = EdGraphNode->GetGraph())
1010         Если (BlueprintEditorPtr.IsValid() && !BlueprintEditorPtr.Pin()->IsEditable(OuterGraph))
1013           Объявляет — const bool bIsInterfaceGraphTerminatorNode = FBlueprintEditorUtils::IsInterfaceGraph(OuterGraph) && EdGraphNode->IsA<UK2Node_FunctionTerminator>();
1014           Если (!bIsInterfaceGraphTerminatorNode)
1016             Записывает в bIsEditable значение false
1017             Выходит из ближайшего цикла или switch — break;
1024 Возвращает bIsEditable && (!IsPropertyEditingEnabledDelegate.IsBound() || IsPropertyEditingEnabledDelegate.Execute())
```

<a id="sym-1045459"></a>

## SKismetInspector::GetInheritedBlueprintComponentWarningVisibility

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 1027 · function

```
EVisibility SKismetInspector::GetInheritedBlueprintComponentWarningVisibility() const
```

AST · строки 1027–1043

```
1029 Объявляет — bool bIsUneditableBlueprintComponent = false;
1032 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
1034   Объявляет — UActorComponent* Component = Cast<UActorComponent>(SelectedObject.Get());
1035   Записывает в bIsUneditableBlueprintComponent значение Component ? !CastChecked<UActorComponent>(Component->GetArchetype())->IsEditableWhenInherited() : false
1036   Если (bIsUneditableBlueprintComponent)
1038     Выходит из ближайшего цикла или switch — break;
1042 Возвращает bIsUneditableBlueprintComponent ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045460"></a>

## SKismetInspector::OnInheritedBlueprintComponentWarningHyperlinkClicked

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 1045 · function

```
void SKismetInspector::OnInheritedBlueprintComponentWarningHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 1045–1056

```
1047 Если (BlueprintEditorPtr.IsValid())
1049   Объявляет — UBlueprint* Blueprint = BlueprintEditorPtr.Pin()->GetBlueprintObj();
1050   Если (Blueprint && Blueprint->ParentClass->HasAllClassFlags(CLASS_CompiledFromBlueprint))
1053     Вызывает GEditor->EditObject(CastChecked<UBlueprint>(Blueprint->ParentClass->ClassGeneratedBy))
```

<a id="sym-1045461"></a>

## SKismetInspector::GetPublicViewCheckboxState

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 1059 · function

```
ECheckBoxState SKismetInspector::GetPublicViewCheckboxState() const
```

AST · строки 1059–1062

```
1061 Возвращает PublicViewState
```

<a id="sym-1045462"></a>

## SKismetInspector::SetPublicViewCheckboxState

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 1064 · function

```
void SKismetInspector::SetPublicViewCheckboxState(ECheckBoxState InIsChecked)
```

AST · строки 1064–1086

```
1066 Записывает в PublicViewState значение InIsChecked
1069 Объявляет — TArray<UObject*> Objs;
1070 Цикл — for(auto It(SelectedObjects.CreateIterator());It;++It)
1072   Вызывает Objs.Add(It->Get())
1074 Вызывает SelectedObjects.Empty()
1076 Если (Objs.Num() > 1)
1078   Вызывает ShowDetailsForObjects(Objs)
1080 Иначе
1080   Если (Objs.Num() == 1)
1082     Вызывает ShowDetailsForSingleObject(Objs[0], FShowDetailsOptions(PropertyViewTitle))
1085 Вызывает BlueprintEditorPtr.Pin()->StartEditingDefaults()
```

<a id="sym-1045463"></a>

## SKismetInspector::OnFinishedChangingProperties

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 1088 · function

```
void SKismetInspector::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление ImportNamespacesForPropertyValue с аргументами InPropertyChangedEvent.MemberProperty. Сам вызов записан как отдельная инструкция.

AST · строки 1088–1091

```
1090 Вызывает ImportNamespacesForPropertyValue(InPropertyChangedEvent.MemberProperty)
```

<a id="sym-1045464"></a>

## SKismetInspector::ImportNamespacesForPropertyValue

Source/Editor/Kismet/Private/SKismetInspector.cpp, строка 1093 · function

```
void SKismetInspector::ImportNamespacesForPropertyValue(const FProperty * InProperty) const
```

AST · строки 1093–1137

```
1095 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceImportingFeatures)
1097   Завершает вызов без значения
1100 Если (!InProperty || SelectedObjects.Num() == 0)
1102   Завершает вызов без значения
1105 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1106 Если (BlueprintEditor.IsValid())
1109   Объявляет — TSet<FString> AssociatedNamespaces;
1110   Перебор — for (const TWeakObjectPtr<UObject>& SelectedObjectPtr : SelectedObjects)
1112     Если (const UObject* SelectedObject = SelectedObjectPtr.Get())
1114       Объявляет — const UStruct* SelectedType = SelectedObject->GetClass();
1120       Если (!InProperty->IsIn(SelectedType))
1122         Переходит к следующей итерации — continue;
1125       Вызывает FBlueprintNamespaceUtilities::GetPropertyValueNamespaces(InProperty, SelectedObject, AssociatedNamespaces)
1130   Если (AssociatedNamespaces.Num() > 0)
1132     Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
1133     Записывает в Params.NamespacesToImport значение MoveTemp(AssociatedNamespaces)
1134     Вызывает BlueprintEditor->ImportNamespaceEx(Params)
```

<a id="sym-1045465"></a>

## FMyBlueprintCommands::RegisterCommands

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 136 · function

```
void FMyBlueprintCommands::RegisterCommands()
```

AST · строки 136–152

```
138 Вызывает UI_COMMAND( OpenGraph, "Open Graph", "Opens up this function, macro, or event graph's graph panel up.", EUserInterfaceActionType::Button, FInputChord() )
139 Вызывает UI_COMMAND( OpenGraphInNewTab, "Open in New Tab", "Opens up this function, macro, or event graph's graph panel up in a new tab. Hold down Ctrl and double click for shortcut.", EUserInterfaceActionType::Button, FInputChord() )
140 Вызывает UI_COMMAND( OpenExternalGraph, "Open External Graph", "Opens up this external graph's graph panel in its own asset editor", EUserInterfaceActionType::Button, FInputChord() )
141 Вызывает UI_COMMAND( FocusNode, "Focus", "Focuses on the associated node", EUserInterfaceActionType::Button, FInputChord() )
142 Вызывает UI_COMMAND( FocusNodeInNewTab, "Focus in New Tab", "Focuses on the associated node in a new tab", EUserInterfaceActionType::Button, FInputChord() )
143 Вызывает UI_COMMAND( ImplementFunction, "Implement event", "Implements this overridable function as a new event.", EUserInterfaceActionType::Button, FInputChord() )
144 Вызывает UI_COMMAND( DeleteEntry, "Delete", "Deletes this function or variable from this blueprint.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete), FInputChord(EKeys::BackSpace))
145 Вызывает UI_COMMAND( PasteVariable, "Paste Variable", "Pastes the variable to this blueprint.", EUserInterfaceActionType::Button, FInputChord())
146 Вызывает UI_COMMAND( PasteLocalVariable, "Paste Local Variable", "Pastes the variable to this scope.", EUserInterfaceActionType::Button, FInputChord())
147 Вызывает UI_COMMAND( PasteFunction, "Paste Function", "Pastes the function to this blueprint.", EUserInterfaceActionType::Button, FInputChord())
148 Вызывает UI_COMMAND( PasteMacro, "Paste Macro", "Pastes the macro to this blueprint.", EUserInterfaceActionType::Button, FInputChord())
149 Вызывает UI_COMMAND( GotoNativeVarDefinition, "Goto Code Definition", "Goto the native code definition of this variable", EUserInterfaceActionType::Button, FInputChord() )
150 Вызывает UI_COMMAND( MoveVariableToParent, "Move to Parent Class", "Moves the variable to its parent class", EUserInterfaceActionType::Button, FInputChord() )
151 Вызывает UI_COMMAND( MoveFunctionToParent, "Move to Parent Class", "Moves the function to its parent class", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-1045466"></a>

## FMyBlueprintCategoryDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 159 · function

```
FMyBlueprintCategoryDragDropAction::DRAG_DROP_OPERATOR_TYPE(FMyBlueprintCategoryDragDropAction,FGraphEditorDragDropAction)
```

Границы Ctags · строки 159–197

```
163 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("NoBrush"));
164 Объявляет — FText Message = DraggedCategory;
166 Объявляет — FFormatNamedArguments Args;
167 Вызывает Args.Add(TEXT("DraggedCategory"), DraggedCategory)
169 Если (!HoveredCategoryName.IsEmpty())
171   Если (HoveredCategoryName.EqualTo(DraggedCategory))
173     Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
176     Записывает в Message значение FText::Format( LOCTEXT("MoveCatOverSelf", "Cannot insert category '{DraggedCategory}' before itself."), Args )
178   Иначе
180     Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
181     Вызывает Args.Add(TEXT("HoveredCategory"), HoveredCategoryName)
182     Записывает в Message значение FText::Format( LOCTEXT("MoveCatOK", "Move category '{DraggedCategory}' before '{HoveredCategory}'"), Args )
185 Иначе
185   Если (HoveredAction.IsValid())
187     Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
188     Записывает в Message значение LOCTEXT("MoveCatOverAction", "Can only insert before another category.")
190   Иначе
192     Записывает в StatusSymbol значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
193     Записывает в Message значение FText::Format(LOCTEXT("MoveCatAction", "Moving category '{DraggedCategory}'"), Args)
196 Вызывает SetSimpleFeedbackMessage(StatusSymbol, FLinearColor::White, Message)
```

<a id="sym-1045467"></a>

## FMyBlueprintCategoryDragDropAction::DroppedOnCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 199 · function

```
FReply FMyBlueprintCategoryDragDropAction::DroppedOnCategory(FText OnCategory)
```

AST · строки 199–210

```
202 Объявляет — TSharedPtr<SMyBlueprint> MyBlueprint = MyBlueprintPtr.Pin();
203 Если (MyBlueprint.IsValid())
206   Вызывает MyBlueprint->MoveCategoryBeforeCategory( DraggedCategory, OnCategory )
209 Возвращает FReply::Handled()
```

<a id="sym-1045468"></a>

## FMyBlueprintCategoryDragDropAction::New

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 212 · function

```
TSharedRef<FMyBlueprintCategoryDragDropAction> FMyBlueprintCategoryDragDropAction::New(const FText & InCategory,TSharedPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 212–219

```
214 Объявляет — TSharedRef<FMyBlueprintCategoryDragDropAction> Operation = MakeShareable(new FMyBlueprintCategoryDragDropAction);
215 Записывает в Operation->DraggedCategory значение InCategory
216 Записывает в Operation->MyBlueprintPtr значение InMyBlueprint
217 Вызывает Operation->Construct()
218 Возвращает Operation
```

<a id="sym-1045469"></a>

## FGraphActionSort::FGraphActionSort

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 234 · function

```
FGraphActionSort::FGraphActionSort(TArray<FName> & BlueprintCategorySorting)
```

AST · строки 234–239

```
235 Инициализирует — : bCategoriesModified(false) , CategorySortIndices(BlueprintCategorySorting)
238 Вызывает CategoryUsage.Init(0, CategorySortIndices.Num())
```

<a id="sym-1045470"></a>

## FGraphActionSort::AddAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 241 · function

```
void FGraphActionSort::AddAction(const FString & Category,TSharedPtr<FEdGraphSchemaAction> Action)
```

AST · строки 241–251

```
244 Объявляет — int32 RootCategoryDelim = Category.Find(TEXT("|"));
245 Объявляет — FName RootCategory = RootCategoryDelim == INDEX_NONE ? *Category : *Category.Left(RootCategoryDelim);
247 Объявляет — const int32 SortIndex = GetSortIndex(RootCategory) + Action->GetSectionID();
249 Вызывает SortedActions.Add(SortIndex, Action)
250 Вызывает SortedActionsByCategoryRoot.Add(RootCategory, Action)
```

<a id="sym-1045471"></a>

## FGraphActionSort::AddAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 253 · function

```
void FGraphActionSort::AddAction(TSharedPtr<FEdGraphSchemaAction> Action)
```

AST · строки 253–257

```
255 Объявляет — const FString UserCategoryName = FEditorCategoryUtils::GetCategoryDisplayString(Action->GetCategory().ToString());
256 Вызывает AddAction(UserCategoryName, Action)
```

<a id="sym-1045472"></a>

## FGraphActionSort::GetAllActions

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 259 · function

```
void FGraphActionSort::GetAllActions(FGraphActionListBuilderBase & OutActions)
```

AST · строки 259–267

```
261 Вызывает SortedActions.KeySort(TLess<int32>())
263 Перебор — for (const TPair<int32, TSharedPtr<FEdGraphSchemaAction>>& Iter : SortedActions)
265   Вызывает OutActions.AddAction(Iter.Value)
```

<a id="sym-1045473"></a>

## FGraphActionSort::CleanupCategories

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 269 · function

```
void FGraphActionSort::CleanupCategories()
```

AST · строки 269–283

```
272 Если (bCategoriesModified)
274   Цикл — for (int32 CategoryIdx = CategoryUsage.Num() - 1; CategoryIdx >= 0; CategoryIdx--)
276     Если (CategoryUsage[CategoryIdx] == 0)
278       Вызывает CategorySortIndices.RemoveAt(CategoryIdx)
281   Записывает в bCategoriesModified значение false
```

<a id="sym-1045474"></a>

## FGraphActionSort::HasCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 285 · function

```
bool FGraphActionSort::HasCategory(const FString & Category,const NodeSectionID::Type SectionID) const
```

AST · строки 285–301

```
287 Объявляет — const int32 RootCategoryDelim = Category.Find(TEXT("|"));
288 Объявляет — const FName RootCategory = RootCategoryDelim == INDEX_NONE ? *Category : *Category.Left(RootCategoryDelim);
289 Цикл — for (TMultiMap<FName, TSharedPtr<FEdGraphSchemaAction>>::TConstKeyIterator It = SortedActionsByCategoryRoot.CreateConstKeyIterator(RootCategory); It; ++It)
291   Если (It.Value()->GetSectionID() == SectionID)
294     Если (RootCategoryDelim == INDEX_NONE || It.Value()->GetCategory().ToString().StartsWith(Category))
296       Возвращает true
300 Возвращает false
```

<a id="sym-1045475"></a>

## FGraphActionSort::GetSortIndex

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 304 · function

```
const int32 FGraphActionSort::GetSortIndex(FName Category)
```

AST · строки 304–319

```
306 Объявляет — int32 SortIndex = CategorySortIndices.Find(Category);
308 Если (SortIndex == INDEX_NONE)
310   Записывает в bCategoriesModified значение true
311   Записывает в SortIndex значение CategorySortIndices.Add(Category)
312   Вызывает CategoryUsage.Add(0)
314 Операция — CategoryUsage[SortIndex]++
316 Обновляет SortIndex операцией *= с 1000
318 Возвращает SortIndex + SortedActions.Num()
```

<a id="sym-1045476"></a>

## SMyBlueprint::Construct

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 335 · function

```
void SMyBlueprint::Construct(const FArguments & InArgs,TWeakPtr<FBlueprintEditor> InBlueprintEditor,const UBlueprint * InBlueprint)
```

AST · строки 335–690

```
337 Записывает в bNeedsRefresh значение false
338 Записывает в bShowReplicatedVariablesOnly значение false
340 Записывает в BlueprintEditorPtr значение InBlueprintEditor
341 Записывает в EdGraph значение nullptr
343 Объявляет — TSharedPtr<SWidget> ToolbarBuilderWidget = TSharedPtr<SWidget>();
345 Если ( InBlueprintEditor.IsValid() )
347   Записывает в Blueprint значение BlueprintEditorPtr.Pin()->GetBlueprintObj()
349   Записывает в CommandList значение MakeShareable(new FUICommandList)
351   Вызывает CommandList->Append(InBlueprintEditor.Pin()->GetToolkitCommands())
353   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().OpenGraph, FExecuteAction::CreateSP(this, &SMyBlueprint::OnOpenGraph), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanOpenGraph) )
358   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().OpenGraphInNewTab, FExecuteAction::CreateSP(this, &SMyBlueprint::OnOpenGraphInNewTab), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanOpenGraph) )
363   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().OpenExternalGraph, FExecuteAction::CreateSP(this, &SMyBlueprint::OnOpenExternalGraph), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanOpenExternalGraph) )
368   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().FocusNode, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFocusNode), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFocusOnNode) )
373   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().FocusNodeInNewTab, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFocusNodeInNewTab), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFocusOnNode) )
378   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().ImplementFunction, FExecuteAction::CreateSP(this, &SMyBlueprint::OnImplementFunction), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanImplementFunction) )
383   Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferences, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFindReference, /*bSearchAllBlueprints=*/false, EGetFindReferenceSearchStringFlags::Legacy), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFindReference) )
389   Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByNameLocal, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFindReference, /*bSearchAllBlueprints=*/false, EGetFindReferenceSearchStringFlags::None), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFindReference) )
396   Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByNameGlobal, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFindReference, /*bSearchAllBlueprints=*/true, EGetFindReferenceSearchStringFlags::None), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFindReference) )
402   Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByClassMemberLocal, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFindReference, /*bSearchAllBlueprints=*/false, EGetFindReferenceSearchStringFlags::UseSearchSyntax), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFindReference) )
408   Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByClassMemberGlobal, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFindReference, /*bSearchAllBlueprints=*/true, EGetFindReferenceSearchStringFlags::UseSearchSyntax), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFindReference) )
414   Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindAndReplaceReferences, FExecuteAction::CreateSP(this, &SMyBlueprint::OnFindAndReplaceReference), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanFindAndReplaceReference) )
420   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().DeleteEntry, FExecuteAction::CreateSP(this, &SMyBlueprint::OnDeleteEntry), FCanExecuteAction::CreateSP(this, &SMyBlueprint::CanDeleteEntry) )
424   Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SMyBlueprint::OnDuplicateAction), FCanExecuteAction::CreateSP(this, &SMyBlueprint::CanDuplicateAction), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::IsDuplicateActionVisible) )
430   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().MoveVariableToParent, FExecuteAction::CreateSP(this, &SMyBlueprint::OnMoveToParent), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanMoveVariableToParent) )
436   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().MoveFunctionToParent, FExecuteAction::CreateSP(this, &SMyBlueprint::OnMoveToParent), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanMoveFunctionToParent) )
442   Вызывает CommandList->MapAction( FMyBlueprintCommands::Get().GotoNativeVarDefinition, FExecuteAction::CreateSP(this, &SMyBlueprint::GotoNativeCodeVarDefinition), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::IsNativeVariable) )
447   Записывает в ToolbarBuilderWidget значение SNullWidget::NullWidget
449   Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SMyBlueprint::OnRequestRenameOnActionNode), FCanExecuteAction::CreateSP(this, &SMyBlueprint::CanRequestRenameOnActionNode))
453   Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SMyBlueprint::OnCopy), FCanExecuteAction::CreateSP(this, &SMyBlueprint::CanCopy))
457   Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SMyBlueprint::OnCut), FCanExecuteAction::CreateSP(this, &SMyBlueprint::CanCut))
461   Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SMyBlueprint::OnPasteGeneric), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanPasteGeneric))
466   Вызывает CommandList->MapAction(FMyBlueprintCommands::Get().PasteVariable, FExecuteAction::CreateSP(this, &SMyBlueprint::OnPasteVariable), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanPasteVariable))
471   Вызывает CommandList->MapAction(FMyBlueprintCommands::Get().PasteLocalVariable, FExecuteAction::CreateSP(this, &SMyBlueprint::OnPasteLocalVariable), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanPasteLocalVariable))
476   Вызывает CommandList->MapAction(FMyBlueprintCommands::Get().PasteFunction, FExecuteAction::CreateSP(this, &SMyBlueprint::OnPasteFunction), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanPasteFunction))
481   Вызывает CommandList->MapAction(FMyBlueprintCommands::Get().PasteMacro, FExecuteAction::CreateSP(this, &SMyBlueprint::OnPasteMacro), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SMyBlueprint::CanPasteMacro))
486 Иначе
489   Записывает в Blueprint значение const_cast<UBlueprint*>(InBlueprint)
490   Вызывает check(Blueprint)
491   Записывает в ToolbarBuilderWidget значение SNew(SBox)
494 Объявляет — TSharedPtr<SWidget> AddNewMenu = SNew(SPositiveActionButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MyBlueprintAddNewCombo"))) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewLabel", "Add")) .ToolTipText(LOCTEXT("AddNewToolTip", "Add a new Variable, Graph, Function, Macro, or Event Dispatcher.")) .IsEnabled(this, &SMyBlueprint::IsEditingMode) .OnGetMenuContent(this, &SMyBlueprint::CreateAddNewMenuWidget);
502 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
504 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowInheritedVariables", "Show Inherited Variables"), LOCTEXT("ShowInheritedVariablesTooltip", "Should inherited variables from parent classes and blueprints be shown in the tree?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SMyBlueprint::OnToggleShowInheritedVariables ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMyBlueprint::IsShowingInheritedVariables ) ), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("MyBlueprint_ShowInheritedVariables") )
518 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowEmptySections", "Show Empty Sections"), LOCTEXT("ShowEmptySectionsTooltip", "Should we show empty sections? eg. Graphs, Functions...etc."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SMyBlueprint::OnToggleShowEmptySections ), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMyBlueprint::IsShowingEmptySections) ), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("MyBlueprint_ShowEmptySections") )
532 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowReplicatedVariablesOnly", "Show Replicated Variables Only"), LOCTEXT("ShowReplicatedVariablesOnlyTooltip", "Should we only show variables that are replicated?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMyBlueprint::OnToggleShowReplicatedVariablesOnly), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMyBlueprint::IsShowingReplicatedVariablesOnly) ), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("MyBlueprint_ShowReplicatedVariablesOnly") )
546 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("AlwaysShowInterfacesInOverrides", "Show interfaces in the function override menu"), LOCTEXT("AlwaysShowInterfacesInOverridesTooltip", "Should we always display interface functions/events in the override menu?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMyBlueprint::OnToggleAlwaysShowInterfacesInOverrides), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMyBlueprint::GetAlwaysShowInterfacesInOverrides) ), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("MyBlueprint_AlwaysShowInterfacesInOverrides") )
560 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("AlwaysShowAccessSpecifier", "Show access specifier in the My Blueprint View"), LOCTEXT("AlwaysShowAccessSpecifierTooltip", "Should we always display the access specifier of functions in the function menu?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMyBlueprint::OnToggleShowAccessSpecifier), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMyBlueprint::GetShowAccessSpecifier) ), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("MyBlueprint_AlwaysShowAccessSpecifier") )
574 Вызывает SAssignNew(FilterBox, SSearchBox) .OnTextChanged( this, &SMyBlueprint::OnFilterTextChanged )
578 Вызывает SAssignNew(GraphActionMenu, SGraphActionMenu, false) .OnGetFilterText(this, &SMyBlueprint::GetFilterText) .OnCreateWidgetForAction(this, &SMyBlueprint::OnCreateWidgetForAction) .OnCollectAllActions(this, &SMyBlueprint::CollectAllActions) .OnCollectStaticSections(this, &SMyBlueprint::CollectStaticSections) .OnActionDragged(this, &SMyBlueprint::OnActionDragged) .OnCategoryDragged(this, &SMyBlueprint::OnCategoryDragged) .OnActionSelected(this, &SMyBlueprint::OnGlobalActionSelected) .OnActionDoubleClicked(this, &SMyBlueprint::OnActionDoubleClicked) .OnContextMenuOpening(this, &SMyBlueprint::OnContextMenuOpening) .OnCategoryTextCommitted(this, &SMyBlueprint::OnCategoryNameCommitted) .OnCanRenameSelectedAction(this, &SMyBlueprint::CanRequestRenameOnActionNode) .OnGetSectionTitle(this, &SMyBlueprint::OnGetSectionTitle) .OnGetSectionWidget(this, &SMyBlueprint::OnGetSectionWidget) .OnActionMatchesName(this, &SMyBlueprint::HandleActionMatchesName) .DefaultRowExpanderBaseIndentLevel(1) .AlphaSortItems(false) .UseSectionStyling(true)
599 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MyBlueprintPanel"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ToolbarBuilderWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ AddNewMenu.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ FilterBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SComboButton) .ContentPadding(0.0f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .HasDownArrow(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] .MenuContent() [ ViewOptions.MakeWidget() ] ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ GraphActionMenu.ToSharedRef() ] ]
670 Вызывает ResetLastPinType()
672 Если ( !BlueprintEditorPtr.IsValid() )
674   Вызывает Refresh()
677 Объявляет — TMap<int32, bool> ExpandedSections;
678 Вызывает ExpandedSections.Add(NodeSectionID::VARIABLE, true)
679 Вызывает ExpandedSections.Add(NodeSectionID::FUNCTION, true)
680 Вызывает ExpandedSections.Add(NodeSectionID::MACRO, true)
681 Вызывает ExpandedSections.Add(NodeSectionID::DELEGATE, true)
682 Вызывает ExpandedSections.Add(NodeSectionID::GRAPH, true)
683 Вызывает ExpandedSections.Add(NodeSectionID::ANIMGRAPH, true)
684 Вызывает ExpandedSections.Add(NodeSectionID::ANIMLAYER, true)
685 Вызывает ExpandedSections.Add(NodeSectionID::LOCAL_VARIABLE, true)
687 Вызывает GraphActionMenu->SetSectionExpansion(ExpandedSections)
689 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SMyBlueprint::OnObjectPropertyChanged)
```

<a id="sym-1045477"></a>

## SMyBlueprint::~SMyBlueprint

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 692 · function

```
SMyBlueprint::~SMyBlueprint()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1045478"></a>

## SMyBlueprint::Tick

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 697 · function

```
void SMyBlueprint::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 697–705

```
699 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
701 Если (bNeedsRefresh)
703   Вызывает Refresh()
```

<a id="sym-1045479"></a>

## SMyBlueprint::OnKeyDown

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 707 · function

```
FReply SMyBlueprint::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 707–714

```
709 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
711   Возвращает FReply::Handled()
713 Возвращает FReply::Unhandled()
```

<a id="sym-1045480"></a>

## SMyBlueprint::OnCategoryNameCommitted

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 716 · function

```
void SMyBlueprint::OnCategoryNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit,TWeakPtr<FGraphActionNode> InAction)
```

AST · строки 716–812

```
719 Объявляет — FText CategoryName = FText::TrimPrecedingAndTrailing(InNewText);
721 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
722 Вызывает GraphActionMenu->GetCategorySubActions(InAction, Actions)
724 Если (Actions.Num())
726   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameCategory", "Rename Category" ) );
728   Вызывает GetBlueprintObj()->Modify()
730   Цикл — for (int32 i = 0; i < Actions.Num(); ++i)
732     Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
734       Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)Actions[i].Get();
736       Если (FProperty* TargetProperty = VarAction->GetProperty())
738         Объявляет — UClass* OuterClass = VarAction->GetProperty()->GetOwnerChecked<UClass>();
739         Объявляет — const bool bIsNativeVar = (OuterClass->ClassGeneratedBy == NULL);
742         Если (!bIsNativeVar && OuterClass == GetBlueprintObj()->SkeletonGeneratedClass)
744           Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), VarAction->GetVariableName(), NULL, CategoryName, true)
748     Иначе
748       Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
750         Объявляет — FEdGraphSchemaAction_K2LocalVar* LocalVarAction = (FEdGraphSchemaAction_K2LocalVar*)Actions[i].Get();
752         Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), LocalVarAction->GetVariableName(), CastChecked<UStruct>(LocalVarAction->GetVariableScope()), CategoryName, true)
754       Иначе
754         Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
756           Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)Actions[i].Get();
757           Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), DelegateAction->GetDelegateProperty()->GetFName(), NULL, CategoryName, true)
759         Иначе
759           Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
762             Если (Actions[i]->GetSectionID() == NodeSectionID::FUNCTION || Actions[i]->GetSectionID() == NodeSectionID::MACRO || Actions[i]->GetSectionID() == NodeSectionID::ANIMLAYER)
764               Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)Actions[i].Get();
767               Если (GraphAction && !FBlueprintEditorUtils::IsPaletteActionReadOnly(Actions[i], BlueprintEditorPtr.Pin()) && FBlueprintEditorUtils::FindBlueprintForGraph(GraphAction->EdGraph) == GetBlueprintObj())
769                 Объявляет — FReply ReplyBySchema = FReply::Unhandled();
770                 Если (GraphAction->EdGraph)
772                   Если (UEdGraphSchema* Schema = (UEdGraphSchema*)GraphAction->EdGraph->GetSchema())
774                     Объявляет — TArray<FString> CategoryParts;
775                     Объявляет — TWeakPtr< FGraphActionNode > CurrentActionNode = InAction;
776                     Цикл с условием — while (CurrentActionNode.IsValid())
778                       Объявляет — FString CurrentDisplayName = CurrentActionNode.Pin()->GetDisplayName().ToString();
779                       Если (!CurrentDisplayName.IsEmpty())
781                         Вызывает CategoryParts.Insert(CurrentDisplayName, 0)
783                       Записывает в CurrentActionNode значение CurrentActionNode.Pin()->GetParentNode()
786                     Объявляет — FString OldCategoryPath = FString::Join(CategoryParts, TEXT("|"));
787                     Записывает в CategoryParts.Last() значение CategoryName.ToString()
788                     Объявляет — FString NewCategoryPath = FString::Join(CategoryParts, TEXT("|"));
790                     Объявляет — FString CurrentCategoryPath = GraphAction->GetCategory().ToString();
791                     Если (CurrentCategoryPath == OldCategoryPath || CurrentCategoryPath.StartsWith(OldCategoryPath + TEXT("|"), ESearchCase::CaseSensitive))
793                       Записывает в NewCategoryPath значение NewCategoryPath + CurrentCategoryPath.RightChop(OldCategoryPath.Len())
796                     Записывает в ReplyBySchema значение Schema->TrySetGraphCategory(GraphAction->EdGraph, FText::FromString(NewCategoryPath))
800                 Если (!ReplyBySchema.IsEventHandled())
802                   Вызывает GraphAction->MovePersistentItemToCategory(CategoryName)
808   Вызывает Refresh()
809   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
810   Вызывает SelectItemByName(FName(*CategoryName.ToString()), ESelectInfo::OnMouseClick, InAction.Pin()->SectionID, true)
```

<a id="sym-1045481"></a>

## SMyBlueprint::OnGetSectionTitle

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 814 · function

```
FText SMyBlueprint::OnGetSectionTitle(int32 InSectionID)
```

AST · строки 814–880

```
816 Объявляет — FText SeparatorTitle;
818 Выбор ветви — switch( InSectionID )
820   Ветка NodeSectionID::VARIABLE
821     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Variables", "Variables")
822     Выходит из ближайшего цикла или switch — break;
823   Ветка NodeSectionID::COMPONENT
824     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Components", "Components")
825     Выходит из ближайшего цикла или switch — break;
826   Ветка NodeSectionID::FUNCTION
827     Если ( OverridableFunctionActions.Num() > 0 )
829       Записывает в SeparatorTitle значение FText::Format(NSLOCTEXT("GraphActionNode", "FunctionsOverridableFormat", "Functions <TinyText.Subdued>({0} Overridable)</>"), FText::AsNumber(OverridableFunctionActions.Num()))
831     Иначе
833       Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Functions", "Functions")
836     Выходит из ближайшего цикла или switch — break;
837   Ветка NodeSectionID::FUNCTION_OVERRIDABLE
838     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "OverridableFunctions", "Overridable Functions")
839     Выходит из ближайшего цикла или switch — break;
840   Ветка NodeSectionID::MACRO
841     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Macros", "Macros")
842     Выходит из ближайшего цикла или switch — break;
843   Ветка NodeSectionID::INTERFACE
844     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Interfaces", "Interfaces")
845     Выходит из ближайшего цикла или switch — break;
846   Ветка NodeSectionID::DELEGATE
847     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "EventDispatchers", "Event Dispatchers")
848     Выходит из ближайшего цикла или switch — break;
849   Ветка NodeSectionID::GRAPH
850     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Graphs", "Graphs")
851     Выходит из ближайшего цикла или switch — break;
852   Ветка NodeSectionID::ANIMGRAPH
853     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "AnimationGraphs", "Animation Graphs")
854     Выходит из ближайшего цикла или switch — break;
855   Ветка NodeSectionID::ANIMLAYER
856     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "AnimationLayers", "Animation Layers")
857     Выходит из ближайшего цикла или switch — break;
858   Ветка NodeSectionID::USER_ENUM
859     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Userenums", "User Enums")
860     Выходит из ближайшего цикла или switch — break;
861   Ветка NodeSectionID::LOCAL_VARIABLE
862     Если ( GetFocusedGraph() )
864       Записывает в SeparatorTitle значение FText::Format(NSLOCTEXT("GraphActionNode", "LocalVariables_Focused", "Local Variables <TinyText.Subdued>({0})</>"), FText::FromName(GetFocusedGraph()->GetFName()))
866     Иначе
868       Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "LocalVariables", "Local Variables")
870     Выходит из ближайшего цикла или switch — break;
871   Ветка NodeSectionID::USER_STRUCT
872     Записывает в SeparatorTitle значение NSLOCTEXT("GraphActionNode", "Userstructs", "User Structs")
873     Выходит из ближайшего цикла или switch — break;
874   Ветка default
875   Ветка NodeSectionID::NONE
876     Записывает в SeparatorTitle значение FText::GetEmpty()
877     Выходит из ближайшего цикла или switch — break;
879 Возвращает SeparatorTitle
```

<a id="sym-1045482"></a>

## SMyBlueprint::OnGetSectionWidget

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 882 · function

```
TSharedRef<SWidget> SMyBlueprint::OnGetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

AST · строки 882–955

```
884 Объявляет — TWeakPtr<SWidget> WeakRowWidget = RowWidget;
886 Объявляет — FText AddNewText;
887 Объявляет — FName MetaDataTag;
889 Выбор ветви — switch ( InSectionID )
891   Ветка NodeSectionID::VARIABLE
892     Записывает в AddNewText значение LOCTEXT("AddNewVariable", "Variable")
893     Записывает в MetaDataTag значение TEXT("AddNewVariable")
894     Выходит из ближайшего цикла или switch — break;
895   Ветка NodeSectionID::FUNCTION
896     Записывает в AddNewText значение LOCTEXT("AddNewFunction", "Function")
897     Записывает в MetaDataTag значение TEXT("AddNewFunction")
899     Если ( OverridableFunctionActions.Num() > 0 )
901       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(FunctionSectionButton, SComboButton) .IsEnabled(this, &SMyBlueprint::IsEditingMode) .Visibility(EVisibility::SelfHitTestInvisible) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .OnGetMenuContent(this, &SMyBlueprint::OnGetFunctionListMenu) .ContentPadding(0.0f) .HasDownArrow(true) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("Override", "Override")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2,0,0,0) [ CreateAddToSectionButton(InSectionID, WeakRowWidget, AddNewText, MetaDataTag) ]
929     Выходит из ближайшего цикла или switch — break;
930   Ветка NodeSectionID::MACRO
931     Записывает в AddNewText значение LOCTEXT("AddNewMacro", "Macro")
932     Записывает в MetaDataTag значение TEXT("AddNewMacro")
933     Выходит из ближайшего цикла или switch — break;
934   Ветка NodeSectionID::DELEGATE
935     Записывает в AddNewText значение LOCTEXT("AddNewDelegate", "Event Dispatcher")
936     Записывает в MetaDataTag значение TEXT("AddNewDelegate")
937     Выходит из ближайшего цикла или switch — break;
938   Ветка NodeSectionID::GRAPH
939     Записывает в AddNewText значение LOCTEXT("AddNewGraph", "New Graph")
940     Записывает в MetaDataTag значение TEXT("AddNewGraph")
941     Выходит из ближайшего цикла или switch — break;
942   Ветка NodeSectionID::ANIMLAYER
943     Записывает в AddNewText значение LOCTEXT("AddNewAnimLayer", "New Animation Layer")
944     Записывает в MetaDataTag значение TEXT("AddNewAnimLayer")
945     Выходит из ближайшего цикла или switch — break;
946   Ветка NodeSectionID::LOCAL_VARIABLE
947     Записывает в AddNewText значение LOCTEXT("AddNewLocalVariable", "Local Variable")
948     Записывает в MetaDataTag значение TEXT("AddNewLocalVariable")
949     Выходит из ближайшего цикла или switch — break;
950   Ветка default
951     Возвращает SNullWidget::NullWidget
954 Возвращает CreateAddToSectionButton(InSectionID, WeakRowWidget, AddNewText, MetaDataTag)
```

<a id="sym-1045483"></a>

## SMyBlueprint::CreateAddToSectionButton

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 957 · function

```
TSharedRef<SWidget> SMyBlueprint::CreateAddToSectionButton(int32 InSectionID,TWeakPtr<SWidget> WeakRowWidget,FText AddNewText,FName MetaDataTag)
```

AST · строки 957–972

```
959 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SMyBlueprint::OnAddButtonClickedOnSection, InSectionID) .IsEnabled(this, &SMyBlueprint::CanAddNewElementToSection, InSectionID) .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(MetaDataTag)) .ToolTipText(AddNewText) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-1045484"></a>

## SMyBlueprint::OnAddButtonClickedOnSection

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 974 · function

```
FReply SMyBlueprint::OnAddButtonClickedOnSection(int32 InSectionID)
```

AST · строки 974–1004

```
976 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
978 Выбор ветви — switch ( InSectionID )
980   Ветка NodeSectionID::VARIABLE
981     Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddNewVariable.ToSharedRef())
982     Выходит из ближайшего цикла или switch — break;
983   Ветка NodeSectionID::FUNCTION
984     Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddNewFunction.ToSharedRef())
985     Выходит из ближайшего цикла или switch — break;
986   Ветка NodeSectionID::MACRO
987     Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddNewMacroDeclaration.ToSharedRef())
988     Выходит из ближайшего цикла или switch — break;
989   Ветка NodeSectionID::DELEGATE
990     Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddNewDelegate.ToSharedRef())
991     Выходит из ближайшего цикла или switch — break;
992   Ветка NodeSectionID::GRAPH
993     Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddNewEventGraph.ToSharedRef())
994     Выходит из ближайшего цикла или switch — break;
995   Ветка NodeSectionID::ANIMLAYER
996     Вызывает CommandList->ExecuteAction(FBlueprintEditorCommands::Get().AddNewAnimationLayer.ToSharedRef())
997     Выходит из ближайшего цикла или switch — break;
998   Ветка NodeSectionID::LOCAL_VARIABLE
999     Вызывает OnAddNewLocalVariable()
1000     Выходит из ближайшего цикла или switch — break;
1003 Возвращает FReply::Handled()
```

<a id="sym-1045485"></a>

## SMyBlueprint::CanAddNewElementToSection

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1006 · function

```
bool SMyBlueprint::CanAddNewElementToSection(int32 InSectionID) const
```

AST · строки 1006–1037

```
1008 Если (!IsEditingMode())
1010   Возвращает false
1013 Если (UBlueprint* CurrentBlueprint = GetBlueprintObj())
1015   Выбор ветви — switch (InSectionID)
1017     Ветка NodeSectionID::VARIABLE
1018       Возвращает CurrentBlueprint->SupportsGlobalVariables()
1019     Ветка NodeSectionID::FUNCTION
1020       Возвращает CurrentBlueprint->SupportsFunctions()
1021     Ветка NodeSectionID::MACRO
1022       Возвращает CurrentBlueprint->SupportsMacros()
1023     Ветка NodeSectionID::DELEGATE
1024       Возвращает CurrentBlueprint->SupportsDelegates()
1025     Ветка NodeSectionID::GRAPH
1026       Возвращает CurrentBlueprint->SupportsEventGraphs()
1027     Ветка NodeSectionID::ANIMLAYER
1028       Возвращает CurrentBlueprint->SupportsAnimLayers()
1029     Ветка NodeSectionID::LOCAL_VARIABLE
1030       Возвращает CurrentBlueprint->SupportsLocalVariables()
1031     Ветка default
1032       Выходит из ближайшего цикла или switch — break;
1036 Возвращает false
```

<a id="sym-1045486"></a>

## SMyBlueprint::HandleActionMatchesName

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1039 · function

```
bool SMyBlueprint::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

AST · строки 1039–1046

```
1041 Если (BlueprintEditorPtr.IsValid())
1043   Возвращает BlueprintEditorPtr.Pin()->OnActionMatchesName(InAction, InName)
1045 Возвращает false
```

<a id="sym-1045487"></a>

## SMyBlueprint::OnGetFunctionListMenu

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1048 · function

```
TSharedRef<SWidget> SMyBlueprint::OnGetFunctionListMenu()
```

AST · строки 1048–1064

```
1050 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1051 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
1053 Вызывает BuildOverridableFunctionsMenu(MenuBuilder)
1055 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
1058 Если (FunctionSectionButton.IsValid())
1060   Вызывает FunctionSectionButton->SetMenuContentWidgetToFocus(MenuWidget)
1063 Возвращает MenuWidget
```

<a id="sym-1045488"></a>

## SMyBlueprint::BuildOverridableFunctionsMenu

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1066 · function

```
void SMyBlueprint::BuildOverridableFunctionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1066–1128

```
1069 Вызывает OverridableFunctionActions.Sort([](const TSharedPtr<FEdGraphSchemaAction_K2Graph> &LHS, const TSharedPtr<FEdGraphSchemaAction_K2Graph> &RHS) { return LHS->GetMenuDescription().CompareToCaseIgnored(RHS->GetMenuDescription()) < 0; })
1074 Вызывает MenuBuilder.BeginSection("OverrideFunction", LOCTEXT("OverrideFunction", "Override Function"))
1076 Перебор — for (TSharedPtr<FEdGraphSchemaAction_K2Graph>& OverrideAction : OverridableFunctionActions)
1079   Если (OverrideAction->FuncName != NAME_None)
1081     Если (const UFunction* OverrideActionFunction = FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, OverrideAction->FuncName))
1083       Если (OverrideActionFunction->HasAnyFunctionFlags(FUNC_Private))
1085         Переходит к следующей итерации — continue;
1090   Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(GetBlueprintObj(), OverrideAction->FuncName);
1093   Объявляет — TSharedRef<SHorizontalBox> FunctionBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f, 20.0f, 0.0f)) [ SNew(STextBlock) .Text(OverrideAction->GetMenuDescription()) .ToolTipText(OverrideAction->GetTooltipDescription()) ] // Where the function came from function came from + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(1.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(OverrideFuncClass ? OverrideFuncClass->GetDisplayNameText() : FText::GetEmpty()) .ToolTipText(OverrideAction->GetTooltipDescription()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ];
1116   Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &SMyBlueprint::ImplementFunction, OverrideAction), FCanExecuteAction::CreateSP(this, &SMyBlueprint::IsEditingMode)), FunctionBox, NAME_None, OverrideAction->GetTooltipDescription(), EUserInterfaceActionType::Button )
1127 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1045489"></a>

## SMyBlueprint::BuildOverridableFunctionsMenu::__anon5c88a3c00102

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1070 · function

```
SMyBlueprint::BuildOverridableFunctionsMenu::__anon5c88a3c00102(const TSharedPtr<FEdGraphSchemaAction_K2Graph> &LHS, const TSharedPtr<FEdGraphSchemaAction_K2Graph> &RHS)
```

Лямбда AST · строки 1070–1072

```
1069 Захват лямбды — []
1071 Возвращает LHS->GetMenuDescription().CompareToCaseIgnored(RHS->GetMenuDescription()) < 0
```

<a id="sym-1045490"></a>

## SMyBlueprint::CanRequestRenameOnActionNode

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1130 · function

```
bool SMyBlueprint::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

AST · строки 1130–1159

```
1132 Объявляет — bool bIsReadOnly = true;
1135 Если (InSelectedNode.Pin()->IsCategoryNode())
1137   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
1138   Вызывает GraphActionMenu->GetCategorySubActions(InSelectedNode, Actions)
1140   Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : Actions)
1142     Если (Action->GetPersistentItemDefiningObject().IsPotentiallyEditable())
1144       Записывает в bIsReadOnly значение false
1145       Выходит из ближайшего цикла или switch — break;
1149 Иначе
1149   Если (InSelectedNode.Pin()->IsActionNode())
1151     Записывает в bIsReadOnly значение FBlueprintEditorUtils::IsPaletteActionReadOnly(InSelectedNode.Pin()->Action, BlueprintEditorPtr.Pin())
1152     Если (!bIsReadOnly)
1154       Записывает в bIsReadOnly значение !InSelectedNode.Pin()->Action->CanBeRenamed()
1158 Возвращает IsEditingMode() && !bIsReadOnly
```

<a id="sym-1045491"></a>

## SMyBlueprint::Refresh

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1161 · function

```
void SMyBlueprint::Refresh()
```

AST · строки 1161–1169

```
1163 Записывает в bNeedsRefresh значение false
1166 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(GetBlueprintObj())
1168 Вызывает GraphActionMenu->RefreshAllActions(/*bPreserveExpansion=*/ true)
```

<a id="sym-1045492"></a>

## SMyBlueprint::OnCreateWidgetForAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1171 · function

```
TSharedRef<SWidget> SMyBlueprint::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 1171–1174

```
1173 Возвращает BlueprintEditorPtr.IsValid() ? SNew(SBlueprintPaletteItem, InCreateData, BlueprintEditorPtr.Pin()) : SNew(SBlueprintPaletteItem, InCreateData, GetBlueprintObj())
```

<a id="sym-1045493"></a>

## SMyBlueprint::GetChildGraphs

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1176 · function

```
void SMyBlueprint::GetChildGraphs(UEdGraph * InEdGraph,int32 const SectionId,FGraphActionSort & SortList,const FText & ParentCategory) const
```

AST · строки 1176–1227

```
1178 Вызывает check(InEdGraph)
1181 Объявляет — FGraphDisplayInfo EdGraphDisplayInfo;
1182 Если (const UEdGraphSchema* Schema = InEdGraph->GetSchema())
1184   Вызывает Schema->GetGraphDisplayInformation(*InEdGraph, EdGraphDisplayInfo)
1186 Объявляет — const FText EdGraphDisplayName = EdGraphDisplayInfo.DisplayName;
1189 Перебор — for (UEdGraph* Graph : InEdGraph->SubGraphs)
1191   Если (Graph == nullptr)
1193     Вызывает ensureMsgf(Graph != nullptr, TEXT("A subgraph of %s was null"), *GetPathNameSafe(InEdGraph))
1194     Переходит к следующей итерации — continue;
1197   Объявляет — FGraphDisplayInfo ChildGraphDisplayInfo;
1198   Если (const UEdGraphSchema* ChildSchema = Graph->GetSchema())
1200     Вызывает ChildSchema->GetGraphDisplayInformation(*Graph, ChildGraphDisplayInfo)
1203   Объявляет — FText DisplayText = ChildGraphDisplayInfo.DisplayName;
1205   Объявляет — FText Category;
1206   Если (!ParentCategory.IsEmpty())
1208     Записывает в Category значение FText::Format(FText::FromString(TEXT("{0}|{1}")), ParentCategory, EdGraphDisplayName)
1210   Иначе
1212     Записывает в Category значение EdGraphDisplayName
1215   Объявляет — const FName DisplayName = FName(*DisplayText.ToString());
1216   Объявляет — FText ChildTooltip = DisplayText;
1217   Объявляет — FText ChildDesc = MoveTemp(DisplayText);
1219   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewChildAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Subgraph, Category, MoveTemp(ChildDesc), MoveTemp(ChildTooltip), 1, SectionId));
1220   Записывает в NewChildAction->FuncName значение DisplayName
1221   Записывает в NewChildAction->EdGraph значение Graph
1222   Вызывает SortList.AddAction(NewChildAction)
1224   Вызывает GetChildGraphs(Graph, SectionId, SortList, Category)
1225   Вызывает GetChildEvents(Graph, SectionId, SortList, Category)
```

<a id="sym-1045494"></a>

## SMyBlueprint::GetChildEvents

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1229 · function

```
void SMyBlueprint::GetChildEvents(UEdGraph const * InEdGraph,int32 const SectionId,FGraphActionSort & SortList,const FText & ParentCategory,bool bInAddChildGraphs) const
```

AST · строки 1229–1301

```
1231 Если (!ensure(InEdGraph != NULL))
1233   Завершает вызов без значения
1237 Если (UEdGraphSchema const* Schema = InEdGraph->GetSchema())
1239   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> ActionsFromSchema;
1240   Если (Schema->TryToGetChildEvents(InEdGraph, SectionId, ActionsFromSchema, ParentCategory))
1242     Перебор — for(TSharedPtr<FEdGraphSchemaAction> ActionFromSchema : ActionsFromSchema)
1244       Вызывает SortList.AddAction(ActionFromSchema)
1246     Завершает вызов без значения
1251 Объявляет — FGraphDisplayInfo EdGraphDisplayInfo;
1252 Если (UEdGraphSchema const* Schema = InEdGraph->GetSchema())
1254   Вызывает Schema->GetGraphDisplayInformation(*InEdGraph, EdGraphDisplayInfo)
1256 Объявляет — FText EdGraphDisplayName = EdGraphDisplayInfo.DisplayName;
1257 Объявляет — FText ActionCategory;
1258 Если (!ParentCategory.IsEmpty())
1260   Записывает в ActionCategory значение FText::Format(FText::FromString(TEXT("{0}|{1}")), ParentCategory, EdGraphDisplayName)
1262 Иначе
1264   Записывает в ActionCategory значение MoveTemp(EdGraphDisplayName)
1267 Перебор — for (UEdGraphNode* GraphNode : InEdGraph->Nodes)
1269   Если (GraphNode)
1271     Объявляет — TSharedPtr<FEdGraphSchemaAction> EventNodeAction;
1272     Если (GraphNode->GetClass()->ImplementsInterface(UK2Node_EventNodeInterface::StaticClass()))
1274       Записывает в EventNodeAction значение CastChecked<IK2Node_EventNodeInterface>(GraphNode)->GetEventNodeAction(ActionCategory)
1275       Записывает в EventNodeAction->SectionID значение SectionId
1276       Вызывает SortList.AddAction(EventNodeAction)
1279     Если (bInAddChildGraphs && GraphNode->GetClass()->ImplementsInterface(UK2Node_ExternalGraphInterface::StaticClass()))
1281       Объявляет — TArray<UEdGraph*> ExternalGraphs = CastChecked<IK2Node_ExternalGraphInterface>(GraphNode)->GetExternalGraphs();
1282       Перебор — for(UEdGraph* ExternalGraph : ExternalGraphs)
1284         Объявляет — FText ExternalGraphCategory;
1285         Если (EventNodeAction.IsValid())
1287           Записывает в ExternalGraphCategory значение FText::Format(FText::FromString(TEXT("{0}|{1}")), ActionCategory, EventNodeAction->GetMenuDescription())
1289         Иначе
1291           Записывает в ExternalGraphCategory значение ActionCategory
1295         Объявляет — const bool bAddChildGraphs = false;
1296         Вызывает AddEventForFunctionGraph(ExternalGraph, SectionId, SortList, ExternalGraphCategory, bAddChildGraphs)
```

<a id="sym-1045495"></a>

## SMyBlueprint::GetLocalVariables

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1303 · function

```
void SMyBlueprint::GetLocalVariables(FGraphActionSort & SortList) const
```

AST · строки 1303–1365

```
1306 Объявляет — UEdGraph* TopLevelGraph = FBlueprintEditorUtils::GetTopLevelGraph(GetFocusedGraph());
1307 Если ( TopLevelGraph )
1309   Объявляет — TArray<FBPVariableDescription> LocalVariables;
1310   Объявляет — bool bSchemaImplementsGetLocalVariables = false;
1313   Объявляет — FGraphDisplayInfo EdGraphDisplayInfo;
1314   Если (UEdGraphSchema const* Schema = TopLevelGraph->GetSchema())
1316     Вызывает Schema->GetGraphDisplayInformation(*TopLevelGraph, EdGraphDisplayInfo)
1319     Записывает в bSchemaImplementsGetLocalVariables значение Schema->GetLocalVariables(GetFocusedGraph(), LocalVariables)
1320     Перебор — for (const FBPVariableDescription& Variable : LocalVariables)
1322       Объявляет — FText Category = Variable.Category;
1323       Если (Variable.Category.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory))
1325         Записывает в Category значение FText::GetEmpty()
1328       Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = Schema->MakeActionFromVariableDescription(GetFocusedGraph(), Variable);
1329       Если (Action.IsValid())
1331         Вызывает SortList.AddAction(Action)
1337   Если (!bSchemaImplementsGetLocalVariables)
1339     Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntryNodes;
1340     Вызывает TopLevelGraph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntryNodes)
1343     Объявляет — FText ActionCategory;
1344     Перебор — for (UK2Node_FunctionEntry* const FunctionEntry : FunctionEntryNodes)
1346       Перебор — for (const FBPVariableDescription& Variable : FunctionEntry->LocalVariables)
1348         Объявляет — FText Category = Variable.Category;
1349         Если (Variable.Category.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory))
1351           Записывает в Category значение FText::GetEmpty()
1354         Объявляет — UFunction* Func = FindUField<UFunction>(GetBlueprintObj()->SkeletonGeneratedClass, TopLevelGraph->GetFName());
1355         Если (Func)
1357           Объявляет — TSharedPtr<FEdGraphSchemaAction_K2LocalVar> NewVarAction = MakeShareable(new FEdGraphSchemaAction_K2LocalVar(Category, FText::FromName(Variable.VarName), FText::GetEmpty(), 0, NodeSectionID::LOCAL_VARIABLE));
1358           Вызывает NewVarAction->SetVariableInfo(Variable.VarName, Func, Variable.VarType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
1359           Вызывает SortList.AddAction(NewVarAction)
```

<a id="sym-1045496"></a>

## SMyBlueprint::GetLocalActionsListVisibility

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1367 · function

```
EVisibility SMyBlueprint::GetLocalActionsListVisibility() const
```

AST · строки 1367–1379

```
1369 Если ( !BlueprintEditorPtr.IsValid())
1371   Возвращает EVisibility::Visible
1374 Если ( BlueprintEditorPtr.IsValid() && BlueprintEditorPtr.Pin()->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewLocalVariable))
1376   Возвращает EVisibility::Visible
1378 Возвращает EVisibility::Collapsed
```

<a id="sym-1045497"></a>

## SMyBlueprint::AddEventForFunctionGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1381 · function

```
void SMyBlueprint::AddEventForFunctionGraph(UEdGraph * InEdGraph,int32 const SectionId,FGraphActionSort & SortList,const FText & ParentCategory,bool bAddChildGraphs) const
```

AST · строки 1381–1430

```
1383 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
1384 Вызывает check(BlueprintObj)
1386 Объявляет — FGraphDisplayInfo DisplayInfo;
1387 Вызывает InEdGraph->GetSchema()->GetGraphDisplayInformation(*InEdGraph, DisplayInfo)
1389 Объявляет — FText FunctionCategory = InEdGraph->GetSchema()->GetGraphCategory(InEdGraph);
1390 Если (FunctionCategory.IsEmpty() && BlueprintObj->SkeletonGeneratedClass != nullptr)
1392   Объявляет — UFunction* Function = BlueprintObj->SkeletonGeneratedClass->FindFunctionByName(InEdGraph->GetFName());
1393   Если (Function != nullptr)
1395     Записывает в FunctionCategory значение FObjectEditorUtils::GetCategoryText(Function)
1400 Если (FunctionCategory.EqualTo(FText::FromString(BlueprintObj->GetName())) || FunctionCategory.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory))
1402   Записывает в FunctionCategory значение FText::GetEmpty()
1405 Объявляет — FText ActionCategory;
1406 Если (!ParentCategory.IsEmpty())
1408   Записывает в ActionCategory значение FText::Format(FText::FromString(TEXT("{0}|{1}")), ParentCategory, FunctionCategory)
1410 Иначе
1412   Записывает в ActionCategory значение MoveTemp(FunctionCategory)
1416 Объявляет — const bool bIsConstructionScript = InEdGraph->GetFName() == UEdGraphSchema_K2::FN_UserConstructionScript;
1418 Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewFuncAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Function, ActionCategory, DisplayInfo.DisplayName, DisplayInfo.Tooltip, bIsConstructionScript ? 2 : 1, SectionId));
1419 Записывает в NewFuncAction->FuncName значение InEdGraph->GetFName()
1420 Записывает в NewFuncAction->EdGraph значение InEdGraph
1422 Объявляет — const FString UserCategoryName = FEditorCategoryUtils::GetCategoryDisplayString(ActionCategory.ToString());
1423 Вызывает SortList.AddAction(UserCategoryName, NewFuncAction)
1425 Если (bAddChildGraphs)
1427   Вызывает GetChildGraphs(InEdGraph, NewFuncAction->GetSectionID(), SortList, ActionCategory)
1429 Вызывает GetChildEvents(InEdGraph, NewFuncAction->GetSectionID(), SortList, ActionCategory, bAddChildGraphs)
```

<a id="sym-1045498"></a>

## SMyBlueprint::CollectAllActions

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1432 · function

```
void SMyBlueprint::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 1432–1829

```
1434 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1436 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
1437 Вызывает check(BlueprintObj)
1439 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1441 Объявляет — EFieldIteratorFlags::SuperClassFlags FieldIteratorSuperFlag = EFieldIteratorFlags::IncludeSuper;
1442 Если ( ShowUserVarsOnly() )
1444   Записывает в FieldIteratorSuperFlag значение EFieldIteratorFlags::ExcludeSuper
1447 Объявляет — bool bShowReplicatedOnly = IsShowingReplicatedVariablesOnly();
1450 Объявляет — FGraphActionSort SortList( BlueprintObj->CategorySorting );
1452 Вызывает ImplementedFunctionCache.Empty()
1455 Объявляет — TArray<FName> OverridableFunctionNames;
1458 Цикл — for (TFieldIterator<FProperty> PropertyIt(BlueprintObj->SkeletonGeneratedClass, FieldIteratorSuperFlag); PropertyIt; ++PropertyIt)
1460   Объявляет — FProperty* Property = *PropertyIt;
1461   Объявляет — FName PropName = Property->GetFName();
1464   Если (bShowReplicatedOnly && (!Property->HasAnyPropertyFlags(CPF_Net | CPF_RepNotify) || Property->HasAnyPropertyFlags(CPF_RepSkip)))
1466     Переходит к следующей итерации — continue;
1470   Объявляет — const bool bMulticastDelegateProp = Property->IsA(FMulticastDelegateProperty::StaticClass());
1471   Объявляет — const bool bDelegateProp = (Property->IsA(FDelegateProperty::StaticClass()) || bMulticastDelegateProp);
1472   Объявляет — const bool bShouldShowAsVar = (!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintVisible)) && !bDelegateProp;
1473   Объявляет — const bool bShouldShowAsDelegate = !Property->HasAnyPropertyFlags(CPF_Parm) && bMulticastDelegateProp && Property->HasAnyPropertyFlags(CPF_BlueprintAssignable | CPF_BlueprintCallable);
1475   Объявляет — FObjectPropertyBase* Obj = CastField<FObjectPropertyBase>(Property);
1476   Если (!bShouldShowAsVar && !bShouldShowAsDelegate)
1478     Переходит к следующей итерации — continue;
1481   Объявляет — const FText PropertyTooltip = Property->GetToolTipText();
1482   Объявляет — const FName PropertyName = Property->GetFName();
1483   Объявляет — const FText PropertyDesc = Property->IsNative() ? Property->GetDisplayNameText() : FText::FromName(PropertyName);
1485   Объявляет — FText CategoryName = FObjectEditorUtils::GetCategoryText(Property);
1486   Объявляет — FText PropertyCategory = FObjectEditorUtils::GetCategoryText(Property);
1487   Объявляет — const FString UserCategoryName = FEditorCategoryUtils::GetCategoryDisplayString( PropertyCategory.ToString() );
1489   Если (CategoryName.EqualTo(FText::FromString(BlueprintObj->GetName())) || CategoryName.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory))
1491     Записывает в CategoryName значение FText::GetEmpty()
1492     Записывает в PropertyCategory значение FText::GetEmpty()
1495   Если (bShouldShowAsVar)
1497     Объявляет — const bool bComponentProperty = Obj && Obj->PropertyClass ? Obj->PropertyClass->IsChildOf<UActorComponent>() : false;
1500     Если ( bComponentProperty && CategoryName.IsEmpty() )
1502       Записывает в PropertyCategory значение LOCTEXT("Components", "Components")
1505     Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Var> NewVarAction = MakeShareable(new FEdGraphSchemaAction_K2Var(PropertyCategory, PropertyDesc, PropertyTooltip, 0, NodeSectionID::VARIABLE));
1506     Объявляет — const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(Property);
1507     Объявляет — const FProperty* TestProperty = ArrayProperty ? ArrayProperty->Inner : Property;
1508     Вызывает NewVarAction->SetVariableInfo(PropertyName, BlueprintObj->SkeletonGeneratedClass, CastField<FBoolProperty>(TestProperty) != nullptr)
1509     Вызывает SortList.AddAction( UserCategoryName, NewVarAction )
1511   Иначе
1511     Если (bShouldShowAsDelegate && BlueprintEditor.IsValid() && BlueprintEditor->AreDelegatesAllowed())
1513       Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Delegate> NewDelegateAction;
1515       Если (Property->HasAllPropertyFlags(CPF_Edit) || !PropertyCategory.IsEmpty())
1517         Записывает в NewDelegateAction значение MakeShareable(new FEdGraphSchemaAction_K2Delegate(PropertyCategory, PropertyDesc, PropertyTooltip, 0, NodeSectionID::DELEGATE))
1518         Вызывает NewDelegateAction->SetVariableInfo(PropertyName, BlueprintObj->SkeletonGeneratedClass, false)
1519         Вызывает SortList.AddAction( UserCategoryName, NewDelegateAction )
1522       Объявляет — UClass* OwnerClass = Property->GetOwnerChecked<UClass>();
1523       Объявляет — UEdGraph* Graph = FBlueprintEditorUtils::GetDelegateSignatureGraphByName(BlueprintObj, PropertyName);
1524       Если (Graph && OwnerClass && (BlueprintObj == OwnerClass->ClassGeneratedBy))
1526         Если (NewDelegateAction.IsValid())
1528           Записывает в NewDelegateAction->EdGraph значение Graph
1530         Вызывает ImplementedFunctionCache.Add(PropertyName)
1536 Перебор — for (UEdGraph* const Graph : BlueprintObj->EventGraphs)
1538   Если (Graph && !Graph->IsUnreachable())
1540     Объявляет — FName GraphName = Graph->GetFName();
1541     Вызывает ImplementedFunctionCache.Add(GraphName)
1542     Вызывает OverridableFunctionNames.Add(GraphName)
1547 Перебор — for (UEdGraph* Graph : BlueprintObj->FunctionGraphs)
1549   Вызывает check(Graph)
1551   Объявляет — int32 SectionID = NodeSectionID::FUNCTION;
1553   Если (Graph->IsA<UAnimationGraph>())
1555     Объявляет — const bool bIsDefaultAnimGraph = Graph->GetFName() == UEdGraphSchema_K2::GN_AnimGraph;
1556     Если (bIsDefaultAnimGraph)
1558       Записывает в SectionID значение NodeSectionID::ANIMGRAPH
1560     Иначе
1562       Записывает в SectionID значение NodeSectionID::ANIMLAYER
1566   Вызывает AddEventForFunctionGraph(Graph, SectionID, SortList, FText::GetEmpty(), true)
1568   Вызывает ImplementedFunctionCache.Add(Graph->GetFName())
1571 Если (BlueprintEditor.IsValid() && BlueprintEditor->AreMacrosAllowed())
1574   Цикл — for (int32 i = 0; i < BlueprintObj->MacroGraphs.Num(); i++)
1576     Объявляет — UEdGraph* Graph = BlueprintObj->MacroGraphs[i];
1577     Вызывает check(Graph)
1579     Объявляет — const FName MacroName = Graph->GetFName();
1581     Объявляет — FGraphDisplayInfo DisplayInfo;
1582     Вызывает Graph->GetSchema()->GetGraphDisplayInformation(*Graph, DisplayInfo)
1584     Объявляет — FText MacroCategory = GetGraphCategory(Graph);
1586     Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewMacroAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Macro, MacroCategory, DisplayInfo.PlainName, DisplayInfo.Tooltip, 1, NodeSectionID::MACRO));
1587     Записывает в NewMacroAction->FuncName значение MacroName
1588     Записывает в NewMacroAction->EdGraph значение Graph
1590     Объявляет — const FString UserCategoryName = FEditorCategoryUtils::GetCategoryDisplayString(MacroCategory.ToString());
1591     Вызывает SortList.AddAction(UserCategoryName, NewMacroAction)
1593     Вызывает GetChildGraphs(Graph, NewMacroAction->GetSectionID(), SortList, MacroCategory)
1594     Вызывает GetChildEvents(Graph, NewMacroAction->GetSectionID(), SortList, MacroCategory)
1596     Вызывает ImplementedFunctionCache.Add(MacroName)
1600 Вызывает OverridableFunctionActions.Reset()
1603 Объявляет — UClass* ParentClass = BlueprintObj->SkeletonGeneratedClass ? BlueprintObj->SkeletonGeneratedClass->GetSuperClass() : *BlueprintObj->ParentClass;
1604 Цикл — for ( TFieldIterator<UFunction> FunctionIt(ParentClass, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt )
1606   Объявляет — const UFunction* Function = *FunctionIt;
1607   Объявляет — const FName FunctionName = Function->GetFName();
1609   Объявляет — UClass *OuterClass = CastChecked<UClass>(Function->GetOuter());
1612   Если (UBlueprintGeneratedClass *GeneratedOuterClass = Cast<UBlueprintGeneratedClass>(OuterClass))
1614     Записывает в OuterClass значение GeneratedOuterClass->GetAuthoritativeClass()
1617   Если ( UEdGraphSchema_K2::CanKismetOverrideFunction(Function) && !OverridableFunctionNames.Contains(FunctionName) && !ImplementedFunctionCache.Contains(FunctionName) && !FObjectEditorUtils::IsFunctionHiddenFromClass(Function, ParentClass) && !FBlueprintEditorUtils::FindOverrideForFunction(BlueprintObj, OuterClass, Function->GetFName()) && Blueprint->AllowFunctionOverride(Function) )
1625     Объявляет — FText FunctionTooltip = FText::FromString(ObjectTools::GetDefaultTooltipForFunction(Function));
1626     Объявляет — FText FunctionDesc = K2Schema->GetFriendlySignatureName(Function);
1627     Если ( FunctionDesc.IsEmpty() )
1629       Записывает в FunctionDesc значение FText::FromString(Function->GetName())
1632     Если (Function->HasMetaData(FBlueprintMetadata::MD_DeprecatedFunction))
1634       Записывает в FunctionDesc значение FBlueprintEditorUtils::GetDeprecatedMemberMenuItemName(FunctionDesc)
1637     Объявляет — FText FunctionCategory = FObjectEditorUtils::GetCategoryText(Function);
1639     Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewFuncAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Function, FunctionCategory, FunctionDesc, FunctionTooltip, 1, NodeSectionID::FUNCTION_OVERRIDABLE));
1640     Записывает в NewFuncAction->FuncName значение FunctionName
1642     Вызывает OverridableFunctionActions.Add(NewFuncAction)
1643     Вызывает OverridableFunctionNames.Add(FunctionName)
1647 Объявляет — auto IsInAnimBPLambda = [&BlueprintObj](const FName FunctionName, FText& FunctionCategory) -> bool { if (BlueprintObj->SkeletonGeneratedClass != nullptr) { if (UFunction * Function = BlueprintObj->SkeletonGeneratedClass->FindFunctionByName(FunctionName)) { FunctionCategory = FObjectEditorUtils::GetCategoryText(Function); if (IAnimClassInterface * AnimClassInterface = IAnimClassInterface::GetFromClass(BlueprintObj->SkeletonGeneratedClass)) { if (IAnimClassInterface::IsAnimBlueprintFunction(AnimClassInterface, Function)) { return true; } } } } return false; };
1668 Цикл — for (int32 i=0; i < BlueprintObj->ImplementedInterfaces.Num(); i++)
1670   Объявляет — FBPInterfaceDescription& InterfaceDesc = BlueprintObj->ImplementedInterfaces[i];
1671   Объявляет — UClass* InterfaceClass = InterfaceDesc.Interface.Get();
1672   Если (InterfaceClass)
1674     Цикл — for (TFieldIterator<UFunction> FunctionIt(InterfaceClass, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
1676       Объявляет — const UFunction* Function = *FunctionIt;
1677       Объявляет — const FName FunctionName = Function->GetFName();
1679       Если (FunctionName != UEdGraphSchema_K2::FN_ExecuteUbergraphBase)
1681         Объявляет — FText FunctionTooltip = Function->GetToolTipText();
1682         Объявляет — FText FunctionDesc = K2Schema->GetFriendlySignatureName(Function);
1684         Объявляет — FText FunctionCategory;
1685         Объявляет — bool bIsAnimFunction = IsInAnimBPLambda(FunctionName, FunctionCategory);
1687         Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewFuncAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Interface, FunctionCategory, FunctionDesc, FunctionTooltip, 1, bIsAnimFunction ? NodeSectionID::ANIMLAYER : NodeSectionID::INTERFACE));
1689         Записывает в NewFuncAction->FuncName значение FunctionName
1690         Вызывает OutAllActions.AddAction(NewFuncAction)
1693         Перебор — for (UEdGraph* const Graph : InterfaceDesc.Graphs)
1695           Если (Graph && Graph->GetFName() == FunctionName)
1697             Записывает в NewFuncAction->EdGraph значение Graph
1698             Выходит из ближайшего цикла или switch — break;
1703         Если (GetAlwaysShowInterfacesInOverrides())
1705           Вызывает OverridableFunctionActions.Add(NewFuncAction)
1706           Вызывает OverridableFunctionNames.Add(FunctionName)
1709         Если (bIsAnimFunction && NewFuncAction->EdGraph)
1711           Вызывает GetChildGraphs(NewFuncAction->EdGraph, NewFuncAction->GetSectionID(), SortList, FunctionCategory)
1712           Вызывает GetChildEvents(NewFuncAction->EdGraph, NewFuncAction->GetSectionID(), SortList, FunctionCategory)
1720 Цикл — for (UClass* TempClass = BlueprintObj->ParentClass; TempClass; TempClass = TempClass->GetSuperClass())
1722   Цикл — for (int32 Idx = 0; Idx < TempClass->Interfaces.Num(); ++Idx)
1724     Объявляет — FImplementedInterface const& I = TempClass->Interfaces[Idx];
1727     Цикл — for (TFieldIterator<UFunction> FunctionIt(I.Class, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
1729       Объявляет — const UFunction* Function = *FunctionIt;
1730       Объявляет — const FName FunctionName = Function->GetFName();
1732       Если (UEdGraphSchema_K2::CanKismetOverrideFunction(Function) && !ImplementedFunctionCache.Contains(FunctionName))
1734         Объявляет — FText FunctionTooltip = Function->GetToolTipText();
1735         Объявляет — FText FunctionDesc = K2Schema->GetFriendlySignatureName(Function);
1737         Объявляет — FText FunctionCategory = FObjectEditorUtils::GetCategoryText(Function);
1738         Объявляет — bool bIsAnimFunction = IsInAnimBPLambda(FunctionName, FunctionCategory);
1740         Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewFuncAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Interface, FunctionCategory, FunctionDesc, FunctionTooltip, 1, bIsAnimFunction ? NodeSectionID::ANIMLAYER : NodeSectionID::INTERFACE));
1741         Записывает в NewFuncAction->FuncName значение FunctionName
1743         Если (!OverridableFunctionNames.Contains(FunctionName))
1745           Вызывает OverridableFunctionActions.Add(NewFuncAction)
1746           Вызывает OverridableFunctionNames.Add(FunctionName)
1749         Вызывает OutAllActions.AddAction(NewFuncAction)
1756 Если (BlueprintEditor.IsValid() && BlueprintEditor->AreEventGraphsAllowed())
1759   Цикл — for (int32 i = 0; i < BlueprintObj->UbergraphPages.Num(); i++)
1761     Объявляет — UEdGraph* Graph = BlueprintObj->UbergraphPages[i];
1762     Вызывает check(Graph)
1764     Объявляет — FGraphDisplayInfo DisplayInfo;
1765     Вызывает Graph->GetSchema()->GetGraphDisplayInformation(*Graph, DisplayInfo)
1767     Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NeUbergraphAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Graph, FText::GetEmpty(), DisplayInfo.PlainName, DisplayInfo.Tooltip, 2, NodeSectionID::GRAPH));
1768     Записывает в NeUbergraphAction->FuncName значение Graph->GetFName()
1769     Записывает в NeUbergraphAction->EdGraph значение Graph
1770     Вызывает OutAllActions.AddAction(NeUbergraphAction)
1772     Вызывает GetChildGraphs(Graph, NeUbergraphAction->GetSectionID(), SortList)
1773     Вызывает GetChildEvents(Graph, NeUbergraphAction->GetSectionID(), SortList)
1778 Цикл — for (int32 i = 0; i < BlueprintObj->IntermediateGeneratedGraphs.Num(); i++)
1780   Объявляет — UEdGraph* Graph = BlueprintObj->IntermediateGeneratedGraphs[i];
1781   Вызывает check(Graph)
1783   Объявляет — const FName IntermediateName(*(FString(TEXT("$INTERMEDIATE$_")) + Graph->GetName()));
1784   Объявляет — FString IntermediateTooltip = IntermediateName.ToString();
1785   Объявляет — FString IntermediateDesc = IntermediateName.ToString();
1786   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Graph> NewIntermediateAction = MakeShareable(new FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Graph, FText::GetEmpty(), FText::FromString(IntermediateDesc), FText::FromString(IntermediateTooltip), 1));
1787   Записывает в NewIntermediateAction->FuncName значение IntermediateName
1788   Записывает в NewIntermediateAction->EdGraph значение Graph
1789   Вызывает OutAllActions.AddAction(NewIntermediateAction)
1791   Вызывает GetChildGraphs(Graph, NewIntermediateAction->GetSectionID(), SortList)
1792   Вызывает GetChildEvents(Graph, NewIntermediateAction->GetSectionID(), SortList)
1795 Если (GetLocalActionsListVisibility().IsVisible())
1797   Вызывает GetLocalVariables(SortList)
1801 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
1802 Перебор — for (const UE::BlueprintEditor::FAdditionalCategory& Category : BlueprintEditorModule.GetAdditionalBlueprintCategories(BlueprintObj))
1804   Если (Category.Placeholders.IsEmpty())
1806     Переходит к следующей итерации — continue;
1809   Перебор — for (const UE::BlueprintEditor::FAdditionalCategory::FPlaceholder& Placeholder : Category.Placeholders)
1811     Объявляет — const FString CategoryDisplayName = FEditorCategoryUtils::GetCategoryDisplayString(Category.Category.ToString());
1812     Если (!SortList.HasCategory(CategoryDisplayName, Placeholder.SectionID))
1814       Объявляет — TSharedPtr<FEdGraphSchemaAction_Dummy> Action = MakeShareable(new FEdGraphSchemaAction_Dummy( Category.Category, Placeholder.MenuDescription, Placeholder.Tooltip, 0, FText::GetEmpty(), static_cast<int32>(Placeholder.SectionID)));
1821       Вызывает SortList.AddAction(CategoryDisplayName, Action)
1827 Вызывает SortList.CleanupCategories()
1828 Вызывает SortList.GetAllActions(OutAllActions)
```

<a id="sym-1045499"></a>

## SMyBlueprint::CollectAllActions::__anon5c88a3c00202

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1648 · function

```
bool SMyBlueprint::CollectAllActions::__anon5c88a3c00202(const FName FunctionName, FText& FunctionCategory)
```

Лямбда AST · строки 1648–1665

```
1647 Захват лямбды — [&BlueprintObj]
1649 Если (BlueprintObj->SkeletonGeneratedClass != nullptr)
1651   Если (UFunction * Function = BlueprintObj->SkeletonGeneratedClass->FindFunctionByName(FunctionName))
1653     Записывает в FunctionCategory значение FObjectEditorUtils::GetCategoryText(Function)
1655     Если (IAnimClassInterface * AnimClassInterface = IAnimClassInterface::GetFromClass(BlueprintObj->SkeletonGeneratedClass))
1657       Если (IAnimClassInterface::IsAnimBlueprintFunction(AnimClassInterface, Function))
1659         Возвращает true
1664 Возвращает false
```

<a id="sym-1045500"></a>

## SMyBlueprint::CollectStaticSections

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1831 · function

```
void SMyBlueprint::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

AST · строки 1831–1868

```
1833 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
1834 Объявляет — const bool bIsEditor = BlueprintEditor.IsValid();
1836 Если ( IsShowingEmptySections() )
1838   Если (!bIsEditor || (BlueprintEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewEventGraph) && BlueprintEditor->IsSectionVisible(NodeSectionID::GRAPH)))
1840     Вызывает StaticSectionIDs.Add(NodeSectionID::GRAPH)
1842   Если (!bIsEditor || (BlueprintEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewAnimationLayer) && BlueprintEditor->IsSectionVisible(NodeSectionID::ANIMLAYER)))
1844     Вызывает StaticSectionIDs.Add(NodeSectionID::ANIMLAYER)
1846   Если (!bIsEditor || (BlueprintEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewMacroGraph) && BlueprintEditor->IsSectionVisible(NodeSectionID::MACRO)))
1848     Вызывает StaticSectionIDs.Add(NodeSectionID::MACRO)
1850   Если (!bIsEditor || (BlueprintEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewFunctionGraph) && BlueprintEditor->IsSectionVisible(NodeSectionID::FUNCTION)))
1852     Вызывает StaticSectionIDs.Add(NodeSectionID::FUNCTION)
1854   Если (!bIsEditor || (BlueprintEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewVariable) && BlueprintEditor->IsSectionVisible(NodeSectionID::VARIABLE)))
1856     Вызывает StaticSectionIDs.Add(NodeSectionID::VARIABLE)
1858   Если (!bIsEditor || (BlueprintEditor->FBlueprintEditor::AddNewDelegateIsVisible() && BlueprintEditor->IsSectionVisible(NodeSectionID::DELEGATE)))
1860     Вызывает StaticSectionIDs.Add(NodeSectionID::DELEGATE)
1864 Если ( GetLocalActionsListVisibility().IsVisible() && (!bIsEditor || BlueprintEditor->IsSectionVisible(NodeSectionID::LOCAL_VARIABLE)))
1866   Вызывает StaticSectionIDs.Add(NodeSectionID::LOCAL_VARIABLE)
```

<a id="sym-1045501"></a>

## SMyBlueprint::IsShowingInheritedVariables

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1870 · function

```
bool SMyBlueprint::IsShowingInheritedVariables() const
```

AST · строки 1870–1873

```
1872 Возвращает GetMutableDefault<UBlueprintEditorSettings>()->bShowInheritedVariables
```

<a id="sym-1045502"></a>

## SMyBlueprint::OnToggleShowInheritedVariables

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1875 · function

```
void SMyBlueprint::OnToggleShowInheritedVariables()
```

AST · строки 1875–1883

```
1877 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1878 Записывает в Settings->bShowInheritedVariables значение !Settings->bShowInheritedVariables
1879 Вызывает Settings->PostEditChange()
1880 Вызывает Settings->SaveConfig()
1882 Вызывает Refresh()
```

<a id="sym-1045503"></a>

## SMyBlueprint::OnToggleShowEmptySections

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1885 · function

```
void SMyBlueprint::OnToggleShowEmptySections()
```

AST · строки 1885–1893

```
1887 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1888 Записывает в Settings->bShowEmptySections значение !Settings->bShowEmptySections
1889 Вызывает Settings->PostEditChange()
1890 Вызывает Settings->SaveConfig()
1892 Вызывает Refresh()
```

<a id="sym-1045504"></a>

## SMyBlueprint::IsShowingEmptySections

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1895 · function

```
bool SMyBlueprint::IsShowingEmptySections() const
```

AST · строки 1895–1898

```
1897 Возвращает GetMutableDefault<UBlueprintEditorSettings>()->bShowEmptySections
```

<a id="sym-1045505"></a>

## SMyBlueprint::OnToggleShowReplicatedVariablesOnly

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1900 · function

```
void SMyBlueprint::OnToggleShowReplicatedVariablesOnly()
```

AST · строки 1900–1904

```
1902 Записывает в bShowReplicatedVariablesOnly значение !bShowReplicatedVariablesOnly
1903 Вызывает Refresh()
```

<a id="sym-1045506"></a>

## SMyBlueprint::OnToggleAlwaysShowInterfacesInOverrides

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1906 · function

```
void SMyBlueprint::OnToggleAlwaysShowInterfacesInOverrides()
```

AST · строки 1906–1913

```
1908 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1909 Записывает в Settings->bAlwaysShowInterfacesInOverrides значение !Settings->bAlwaysShowInterfacesInOverrides
1910 Вызывает Settings->PostEditChange()
1911 Вызывает Settings->SaveConfig()
1912 Вызывает Refresh()
```

<a id="sym-1045507"></a>

## SMyBlueprint::GetAlwaysShowInterfacesInOverrides

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1915 · function

```
bool SMyBlueprint::GetAlwaysShowInterfacesInOverrides() const
```

AST · строки 1915–1918

```
1917 Возвращает GetMutableDefault<UBlueprintEditorSettings>()->bAlwaysShowInterfacesInOverrides
```

<a id="sym-1045508"></a>

## SMyBlueprint::OnToggleShowParentClassInOverrides

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1920 · function

```
void SMyBlueprint::OnToggleShowParentClassInOverrides()
```

AST · строки 1920–1927

```
1922 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1923 Записывает в Settings->bShowParentClassInOverrides значение !Settings->bShowParentClassInOverrides
1924 Вызывает Settings->PostEditChange()
1925 Вызывает Settings->SaveConfig()
1926 Вызывает Refresh()
```

<a id="sym-1045509"></a>

## SMyBlueprint::GetShowParentClassInOverrides

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1929 · function

```
bool SMyBlueprint::GetShowParentClassInOverrides() const
```

AST · строки 1929–1932

```
1931 Возвращает GetMutableDefault<UBlueprintEditorSettings>()->bShowParentClassInOverrides
```

<a id="sym-1045510"></a>

## SMyBlueprint::OnToggleShowAccessSpecifier

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1934 · function

```
void SMyBlueprint::OnToggleShowAccessSpecifier()
```

AST · строки 1934–1941

```
1936 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1937 Записывает в Settings->bShowAccessSpecifier значение !Settings->bShowAccessSpecifier
1938 Вызывает Settings->PostEditChange()
1939 Вызывает Settings->SaveConfig()
1940 Вызывает Refresh()
```

<a id="sym-1045511"></a>

## SMyBlueprint::GetShowAccessSpecifier

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1943 · function

```
bool SMyBlueprint::GetShowAccessSpecifier() const
```

AST · строки 1943–1946

```
1945 Возвращает GetMutableDefault<UBlueprintEditorSettings>()->bShowAccessSpecifier
```

<a id="sym-1045512"></a>

## SMyBlueprint::IsShowingReplicatedVariablesOnly

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1948 · function

```
bool SMyBlueprint::IsShowingReplicatedVariablesOnly() const
```

AST · строки 1948–1951

```
1950 Возвращает bShowReplicatedVariablesOnly
```

<a id="sym-1045513"></a>

## SMyBlueprint::OnActionDragged

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1953 · function

```
FReply SMyBlueprint::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 1953–2122

```
1955 Если (!BlueprintEditorPtr.IsValid())
1957   Возвращает FReply::Unhandled()
1960 Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction( InActions.Num() > 0 ? InActions[0] : nullptr );
1961 Если (InAction.IsValid())
1963   Объявляет — auto AnalyticsDelegate = FNodeCreationAnalytic::CreateSP( this, &SMyBlueprint::UpdateNodeCreation );
1965   Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
1967     Объявляет — FEdGraphSchemaAction_K2Graph* FuncAction = (FEdGraphSchemaAction_K2Graph*)InAction.Get();
1969     Если (FuncAction->EdGraph)
1971       Если (FuncAction->EdGraph->GetSchema()->CanGraphBeDropped(InAction))
1973         Возвращает FuncAction->EdGraph->GetSchema()->BeginGraphDragAction(InAction, FPointerEvent())
1977     Если (FuncAction->GraphType == EEdGraphSchemaAction_K2Graph::Function ||FuncAction->GraphType == EEdGraphSchemaAction_K2Graph::Interface)
1980       Объявляет — auto CanDragDropAction = [](TSharedPtr<FEdGraphSchemaAction> /*DropAction*/, UEdGraph* HoveredGraphIn, FText& ImpededReasonOut, int32 FunctionFlags)->bool //bool bIsBlueprintCallableFunction, bool bIsPureFunction)->bool { if ((FunctionFlags & (FUNC_BlueprintCallable | FUNC_BlueprintPure)) == 0) { ImpededReasonOut = LOCTEXT("NonBlueprintCallable", "This function was not marked as Blueprint Callable and cannot be placed in a graph!"); return false; } if (const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(HoveredGraphIn->GetSchema())) { if ((FunctionFlags & (FUNC_BlueprintPure)) == 0) { if (K2Schema->DoesGraphSupportImpureFunctions(HoveredGraphIn) == false) { ImpededReasonOut = LOCTEXT("GraphNoSupportImpureF", "The target graph does not support Impure Functions."); return false; } } } else { // TODO : Check if this else has to block everything or just explicit schemas if (const UAnimationStateMachineSchema* AnimationStateMachineSchema = Cast<UAnimationStateMachineSchema>(HoveredGraphIn->GetSchema())) { ImpededReasonOut = LOCTEXT("GraphNoSupportFunctions", "The target graph does not support Functions."); return false; } } return true; };
2012       Объявляет — int32 FunctionFlags = 0;
2014       Если (FuncAction->EdGraph)
2016         Перебор — for (UEdGraphNode* GraphNode : FuncAction->EdGraph->Nodes)
2018           Если (UK2Node_FunctionEntry* Node = Cast<UK2Node_FunctionEntry>(GraphNode))
2020             Обновляет FunctionFlags операцией |= с Node->GetFunctionFlags()
2025       Возвращает FReply::Handled().BeginDragDrop(FKismetFunctionDragDropAction::New( InAction, FuncAction->FuncName, GetBlueprintObj()->SkeletonGeneratedClass, FMemberReference(), AnalyticsDelegate, FKismetDragDropAction::FCanBeDroppedDelegate::CreateLambda(CanDragDropAction, FunctionFlags)))
2033     Иначе
2033       Если (FuncAction->GraphType == EEdGraphSchemaAction_K2Graph::Macro)
2035         Если ((FuncAction->EdGraph != NULL) && GetBlueprintObj()->BlueprintType != BPTYPE_MacroLibrary)
2037           Возвращает FReply::Handled().BeginDragDrop(FKismetMacroDragDropAction::New(InAction, FuncAction->FuncName, GetBlueprintObj(), FuncAction->EdGraph, AnalyticsDelegate))
2041   Иначе
2041     Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
2043       Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)InAction.Get();
2044       Вызывает check(DelegateAction->GetDelegateName() != NAME_None)
2045       Если (UClass* VarClass = DelegateAction->GetDelegateClass())
2047         Объявляет — const bool bIsAltDown = MouseEvent.IsAltDown();
2048         Объявляет — const bool bIsCtrlDown = MouseEvent.IsLeftControlDown() || MouseEvent.IsRightControlDown();
2050         Объявляет — TSharedRef<FKismetVariableDragDropAction> DragOperation = FKismetDelegateDragDropAction::New(InAction, DelegateAction->GetDelegateName(), VarClass, AnalyticsDelegate);
2051         Вызывает DragOperation->SetAltDrag(bIsAltDown)
2052         Вызывает DragOperation->SetCtrlDrag(bIsCtrlDown)
2053         Возвращает FReply::Handled().BeginDragDrop(DragOperation)
2056     Иначе
2056       Если ( InAction->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
2058         Объявляет — FEdGraphSchemaAction_K2LocalVar* VarAction = (FEdGraphSchemaAction_K2LocalVar*)InAction.Get();
2059         Если (UStruct* VariableScope = Cast<UStruct>(VarAction->GetVariableScope()))
2061           Объявляет — TSharedRef<FKismetVariableDragDropAction> DragOperation = FKismetVariableDragDropAction::New(InAction, VarAction->GetVariableName(), VariableScope, AnalyticsDelegate);
2062           Вызывает DragOperation->SetAltDrag(MouseEvent.IsAltDown())
2063           Вызывает DragOperation->SetCtrlDrag(MouseEvent.IsLeftControlDown() || MouseEvent.IsRightControlDown())
2064           Возвращает FReply::Handled().BeginDragDrop(DragOperation)
2067       Иначе
2067         Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
2069           Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)InAction.Get();
2070           Если (UClass* VarClass = VarAction->GetVariableClass())
2072             Объявляет — TSharedRef<FKismetVariableDragDropAction> DragOperation = FKismetVariableDragDropAction::New(InAction, VarAction->GetVariableName(), VarClass, AnalyticsDelegate);
2073             Вызывает DragOperation->SetAltDrag(MouseEvent.IsAltDown())
2074             Вызывает DragOperation->SetCtrlDrag(MouseEvent.IsLeftControlDown() || MouseEvent.IsRightControlDown())
2075             Возвращает FReply::Handled().BeginDragDrop(DragOperation)
2078         Иначе
2078           Если ( InAction->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
2080             Объявляет — FEdGraphSchemaAction_BlueprintVariableBase* VarAction = (FEdGraphSchemaAction_BlueprintVariableBase*)InAction.Get();
2082             Если (GetFocusedGraph()->GetSchema()->CanGraphBeDropped(InAction))
2084               Возвращает GetFocusedGraph()->GetSchema()->BeginGraphDragAction(InAction, MouseEvent)
2087           Иначе
2087             Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
2090               Объявляет — FEdGraphSchemaAction_K2Event* FuncAction = (FEdGraphSchemaAction_K2Event*)InAction.Get();
2091               Если (UK2Node_Event* Event = Cast<UK2Node_Event>(FuncAction->NodeTemplate))
2093                 Объявляет — UFunction* const Function = FFunctionFromNodeHelper::FunctionFromNode(Event);
2096                 Объявляет — auto CanDragDropAction = [](TSharedPtr<FEdGraphSchemaAction> /*DropAction*/, UEdGraph* /*HoveredGraphIn*/, FText& ImpededReasonOut, UFunction* Func)->bool { // If this function is not BP callable then don't let it be dropped if (Func && !(Func->FunctionFlags & (FUNC_BlueprintCallable | FUNC_BlueprintPure))) { ImpededReasonOut = LOCTEXT("NonBlueprintCallableEvent", "This event was not marked as Blueprint Callable and cannot be placed in a graph!"); return false; } return true; };
2108                 Объявляет — TSharedRef< FKismetFunctionDragDropAction> DragOperation = FKismetFunctionDragDropAction::New( InAction, (Function ? Function->GetFName() : Event->GetFName()), GetBlueprintObj()->SkeletonGeneratedClass, FMemberReference(), AnalyticsDelegate, FKismetDragDropAction::FCanBeDroppedDelegate::CreateLambda(CanDragDropAction, Function) );
2116                 Возвращает FReply::Handled().BeginDragDrop(DragOperation)
2121 Возвращает FReply::Unhandled()
```

<a id="sym-1045514"></a>

## SMyBlueprint::OnActionDragged::__anon5c88a3c00302

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 1981 · function

```
bool SMyBlueprint::OnActionDragged::__anon5c88a3c00302(TSharedPtr<FEdGraphSchemaAction> , UEdGraph* HoveredGraphIn, FText& ImpededReasonOut, int32 FunctionFlags)
```

Лямбда AST · строки 1981–2010

```
1980 Захват лямбды — []
1982 Если ((FunctionFlags & (FUNC_BlueprintCallable | FUNC_BlueprintPure)) == 0)
1984   Записывает в ImpededReasonOut значение LOCTEXT("NonBlueprintCallable", "This function was not marked as Blueprint Callable and cannot be placed in a graph!")
1985   Возвращает false
1988 Если (const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(HoveredGraphIn->GetSchema()))
1990   Если ((FunctionFlags & (FUNC_BlueprintPure)) == 0)
1992     Если (K2Schema->DoesGraphSupportImpureFunctions(HoveredGraphIn) == false)
1994       Записывает в ImpededReasonOut значение LOCTEXT("GraphNoSupportImpureF", "The target graph does not support Impure Functions.")
1995       Возвращает false
1999 Иначе
2002   Если (const UAnimationStateMachineSchema* AnimationStateMachineSchema = Cast<UAnimationStateMachineSchema>(HoveredGraphIn->GetSchema()))
2004     Записывает в ImpededReasonOut значение LOCTEXT("GraphNoSupportFunctions", "The target graph does not support Functions.")
2005     Возвращает false
2009 Возвращает true
```

<a id="sym-1045515"></a>

## SMyBlueprint::OnActionDragged::__anon5c88a3c00402

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2097 · function

```
bool SMyBlueprint::OnActionDragged::__anon5c88a3c00402(TSharedPtr<FEdGraphSchemaAction> , UEdGraph* , FText& ImpededReasonOut, UFunction* Func)
```

Лямбда AST · строки 2097–2106

```
2096 Захват лямбды — []
2099 Если (Func && !(Func->FunctionFlags & (FUNC_BlueprintCallable | FUNC_BlueprintPure)))
2101   Записывает в ImpededReasonOut значение LOCTEXT("NonBlueprintCallableEvent", "This event was not marked as Blueprint Callable and cannot be placed in a graph!")
2102   Возвращает false
2105 Возвращает true
```

<a id="sym-1045516"></a>

## SMyBlueprint::OnCategoryDragged

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2124 · function

```
FReply SMyBlueprint::OnCategoryDragged(const FText & InCategory,const FPointerEvent & MouseEvent)
```

AST · строки 2124–2128

```
2126 Объявляет — TSharedRef<FMyBlueprintCategoryDragDropAction> DragOperation = FMyBlueprintCategoryDragDropAction::New(InCategory, SharedThis(this));
2127 Возвращает FReply::Handled().BeginDragDrop(DragOperation)
```

<a id="sym-1045517"></a>

## SMyBlueprint::OnGlobalActionSelected

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2130 · function

```
void SMyBlueprint::OnGlobalActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

AST · строки 2130–2136

```
2132 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || InSelectionType == ESelectInfo::OnNavigation || InActions.Num() == 0)
2134   Вызывает OnActionSelected(InActions)
```

<a id="sym-1045518"></a>

## SMyBlueprint::OnActionSelected

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2138 · function

```
void SMyBlueprint::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 2138–2154

```
2140 Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction(InActions.Num() > 0 ? InActions[0] : NULL);
2141 Объявляет — UBlueprint* CurrentBlueprint = Blueprint;
2142 Объявляет — TSharedPtr<SKismetInspector> CurrentInspector = Inspector.Pin();
2144 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
2146 Если (BlueprintEditor.IsValid())
2148   Вызывает BlueprintEditor->SetUISelectionState(FBlueprintEditor::SelectionState_MyBlueprint)
2150   Записывает в CurrentBlueprint значение BlueprintEditor->GetBlueprintObj()
2151   Записывает в CurrentInspector значение BlueprintEditor->GetInspector()
2153 Вызывает OnActionSelectedHelper(InAction, BlueprintEditorPtr, Blueprint, CurrentInspector.ToSharedRef())
```

<a id="sym-1045519"></a>

## SMyBlueprint::OnActionSelectedHelper

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2156 · function

```
void SMyBlueprint::OnActionSelectedHelper(TSharedPtr<FEdGraphSchemaAction> InAction,TWeakPtr<FBlueprintEditor> InBlueprintEditor,UBlueprint * CurrentBlueprint,TSharedRef<SKismetInspector> CurrentInspector)
```

AST с фрагментами · строки 2156–2252

```
2158 Если (InAction.IsValid())
2160   Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
2162     Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)InAction.Get();
2164     Если (GraphAction->EdGraph)
2166       Объявляет — FGraphDisplayInfo DisplayInfo;
2167       Объявляет — const UEdGraphSchema* Schema = GraphAction->EdGraph->GetSchema();
2168       Вызывает check(Schema != nullptr)
2169       Вызывает Schema->GetGraphDisplayInformation(*GraphAction->EdGraph, DisplayInfo)
2170       Вызывает CurrentInspector->ShowDetailsForSingleObject(GraphAction->EdGraph, SKismetInspector::FShowDetailsOptions(DisplayInfo.PlainName))
2173   Иначе
2173     Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
2175       Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)InAction.Get();
2176       Если (FMulticastDelegateProperty* Property = DelegateAction->GetDelegateProperty())
2178         Вызывает CurrentInspector->ShowDetailsForSingleObject(Property->GetUPropertyWrapper(), SKismetInspector::FShowDetailsOptions(FText::FromString(Property->GetName())))
2181     Иначе
2181       Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
2183         Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)InAction.Get();
2185         Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::FromName(VarAction->GetVariableName()));
2186         Записывает в Options.bForceRefresh значение true
2188         Объявляет — FProperty* Prop = VarAction->GetProperty();
2189         Объявляет — UPropertyWrapper* PropWrap = (Prop ? Prop->GetUPropertyWrapper() : nullptr);
2190         Вызывает CurrentInspector->ShowDetailsForSingleObject(PropWrap, Options)
2192       Иначе
2192         Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
2194           Объявляет — FEdGraphSchemaAction_K2LocalVar* VarAction = (FEdGraphSchemaAction_K2LocalVar*)InAction.Get();
2196           Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::FromName(VarAction->GetVariableName()));
2198           Объявляет — FProperty* Prop = VarAction->GetProperty();
2199           Объявляет — UPropertyWrapper* PropWrap = (Prop ? Prop->GetUPropertyWrapper() : nullptr);
2200           Вызывает CurrentInspector->ShowDetailsForSingleObject(PropWrap, Options)
2202         Иначе
2202           Если (InAction->IsAVariable())
2204             Объявляет — FEdGraphSchemaAction_BlueprintVariableBase* VarAction = (FEdGraphSchemaAction_BlueprintVariableBase*)InAction.Get();
2205             Если (UEdGraph* Graph = GetFocusedGraph())
2207               Если (BlueprintEditorPtr.IsValid())
2209                 Вызывает BlueprintEditorPtr.Pin()->SelectLocalVariable(Graph, VarAction->GetVariableName())
2213           Иначе
2213             Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Enum::StaticGetTypeId())
2215               Объявляет — FEdGraphSchemaAction_K2Enum* EnumAction = (FEdGraphSchemaAction_K2Enum*)InAction.Get();
2217               Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::FromName(EnumAction->GetPathName()));
2218               Записывает в Options.bForceRefresh значение true
2220               Вызывает CurrentInspector->ShowDetailsForSingleObject(EnumAction->Enum, Options)
2222             Иначе
2222               Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Struct::StaticGetTypeId())
2224                 Объявляет — FEdGraphSchemaAction_K2Struct* StructAction = (FEdGraphSchemaAction_K2Struct*)InAction.Get();
2226                 Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::FromName(StructAction->GetPathName()));
2227                 Записывает в Options.bForceRefresh значение true
2229                 Вызывает CurrentInspector->ShowDetailsForSingleObject(StructAction->Struct, Options)
2231               Иначе
2231                 Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId() || InAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId() || InAction->GetTypeId() == FEdGraphSchemaAction_K2InputAction::StaticGetTypeId())
2235                   Объявляет — FEdGraphSchemaAction_K2TargetNode* TargetNodeAction = (FEdGraphSchemaAction_K2TargetNode*)InAction.Get();
2237                   Объявляет — UK2Node* NodeTemplate = TargetNodeAction->NodeTemplate.Get();
2238                   Вызывает check(NodeTemplate != nullptr)
2240                   Объявляет — SKismetInspector::FShowDetailsOptions Options(NodeTemplate->GetNodeTitle(ENodeTitleType::EditableTitle));
2241                   Вызывает CurrentInspector->ShowDetailsForSingleObject(NodeTemplate, Options)
2243                 Иначе
2245                   Вызывает CurrentInspector->ShowDetailsForObjects(TArray<UObject*>())
2248 Иначе
2250   Вызывает CurrentInspector->ShowDetailsForObjects(TArray<UObject*>())
```

<a id="sym-1045520"></a>

## SMyBlueprint::OnActionDoubleClicked

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2254 · function

```
void SMyBlueprint::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 2254–2263

```
2256 Если ( !BlueprintEditorPtr.IsValid() )
2258   Завершает вызов без значения
2261 Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction(InActions.Num() > 0 ? InActions[0] : NULL);
2262 Вызывает ExecuteAction(InAction)
```

<a id="sym-1045521"></a>

## SMyBlueprint::ExecuteAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2265 · function

```
void SMyBlueprint::ExecuteAction(TSharedPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 2265–2348

```
2268 Объявляет — const bool bIsShiftPressed = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
2269 Объявляет — FDocumentTracker::EOpenDocumentCause OpenMode = bIsShiftPressed ? FDocumentTracker::ForceOpenNewDocument : FDocumentTracker::OpenNewDocument;
2271 Объявляет — UBlueprint* BlueprintObj = BlueprintEditorPtr.Pin()->GetBlueprintObj();
2272 Если (InAction.IsValid())
2274   Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
2276     Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = (FEdGraphSchemaAction_K2Graph*)InAction.Get();
2278     Если (GraphAction->EdGraph)
2280       Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(GraphAction->EdGraph)
2282     Иначе
2282       Если (IsAnInterfaceEvent(GraphAction))
2285         Объявляет — UFunction* OverrideFunc = nullptr;
2286         Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(BlueprintObj, GraphAction->FuncName, &OverrideFunc);
2287         Если (OverrideFunc)
2289           Объявляет — FName EventName = OverrideFunc->GetFName();
2291           Если (UK2Node_Event* ExistingNode = FBlueprintEditorUtils::FindOverrideForFunction(BlueprintObj, OverrideFuncClass, EventName))
2293             Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingNode)
2295           Иначе
2298             Вызывает ImplementFunction(GraphAction)
2303   Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
2305     Объявляет — FEdGraphSchemaAction_K2Delegate* DelegateAction = (FEdGraphSchemaAction_K2Delegate*)InAction.Get();
2307     Если (DelegateAction->EdGraph)
2309       Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(DelegateAction->EdGraph)
2312   Иначе
2312     Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
2314       Объявляет — FEdGraphSchemaAction_K2Var* VarAction = (FEdGraphSchemaAction_K2Var*)InAction.Get();
2317       Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(VarAction->GetProperty());
2318       Если (ObjectProperty && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(UTimelineComponent::StaticClass()))
2322         Цикл — for (int32 i=0; i<BlueprintObj->Timelines.Num(); i++)
2325           Если (BlueprintObj->Timelines[i]->GetVariableName() == VarAction->GetVariableName())
2327             Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(BlueprintObj->Timelines[i])
2332     Иначе
2332       Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
2334         Объявляет — FEdGraphSchemaAction_K2Event* EventNodeAction = (FEdGraphSchemaAction_K2Event*)InAction.Get();
2335         Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(EventNodeAction->NodeTemplate)
2337       Иначе
2337         Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId() || InAction->GetTypeId() == FEdGraphSchemaAction_K2InputAction::StaticGetTypeId())
2340           Объявляет — FEdGraphSchemaAction_K2TargetNode* TargetNodeAction = (FEdGraphSchemaAction_K2TargetNode*)InAction.Get();
2341           Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(TargetNodeAction->NodeTemplate)
2343         Иначе
2345           Вызывает InAction->OnDoubleClick(Blueprint)
```

<a id="sym-1045522"></a>

## SelectionAsType

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2350 · function

```
SchemaActionType * SelectionAsType(const TSharedPtr<SGraphActionMenu> & GraphActionMenu)
```

AST · строки 2350–2367

```
2352 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
2353 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
2355 Объявляет — SchemaActionType* Selection = NULL;
2357 Объявляет — TSharedPtr<FEdGraphSchemaAction> SelectedAction( SelectedActions.Num() > 0 ? SelectedActions[0] : NULL );
2358 Если ( SelectedAction.IsValid() && SelectedAction->GetTypeId() == SchemaActionType::StaticGetTypeId() )
2363   Записывает в Selection значение (SchemaActionType*)SelectedActions[0].Get()
2366 Возвращает Selection
```

<a id="sym-1045523"></a>

## SMyBlueprint::SelectionAsEnum

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2369 · function

```
FEdGraphSchemaAction_K2Enum * SMyBlueprint::SelectionAsEnum() const
```

AST · строки 2369–2372

```
2371 Возвращает SelectionAsType<FEdGraphSchemaAction_K2Enum>( GraphActionMenu )
```

<a id="sym-1045524"></a>

## SMyBlueprint::SelectionAsStruct

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2375 · function

```
FEdGraphSchemaAction_K2Struct * SMyBlueprint::SelectionAsStruct() const
```

AST · строки 2375–2378

```
2377 Возвращает SelectionAsType<FEdGraphSchemaAction_K2Struct>( GraphActionMenu )
```

<a id="sym-1045525"></a>

## SMyBlueprint::SelectionAsGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2380 · function

```
FEdGraphSchemaAction_K2Graph * SMyBlueprint::SelectionAsGraph() const
```

AST · строки 2380–2383

```
2382 Возвращает SelectionAsType<FEdGraphSchemaAction_K2Graph>( GraphActionMenu )
```

<a id="sym-1045526"></a>

## SMyBlueprint::SelectionAsVar

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2385 · function

```
FEdGraphSchemaAction_K2Var * SMyBlueprint::SelectionAsVar() const
```

AST · строки 2385–2388

```
2387 Возвращает SelectionAsType<FEdGraphSchemaAction_K2Var>( GraphActionMenu )
```

<a id="sym-1045527"></a>

## SMyBlueprint::SelectionAsLocalVar

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2390 · function

```
FEdGraphSchemaAction_K2LocalVar * SMyBlueprint::SelectionAsLocalVar() const
```

AST · строки 2390–2393

```
2392 Возвращает SelectionAsType<FEdGraphSchemaAction_K2LocalVar>(GraphActionMenu)
```

<a id="sym-1045528"></a>

## SMyBlueprint::SelectionAsBlueprintVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2395 · function

```
FEdGraphSchemaAction_BlueprintVariableBase * SMyBlueprint::SelectionAsBlueprintVariable() const
```

AST · строки 2395–2409

```
2397 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
2398 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
2400 Объявляет — FEdGraphSchemaAction_BlueprintVariableBase* Selection = nullptr;
2402 Объявляет — TSharedPtr<FEdGraphSchemaAction> SelectedAction( SelectedActions.Num() > 0 ? SelectedActions[0] : nullptr );
2403 Если ( SelectedAction.IsValid() && SelectedAction->IsA(FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()))
2405   Записывает в Selection значение (FEdGraphSchemaAction_BlueprintVariableBase*)SelectedAction.Get()
2408 Возвращает Selection
```

<a id="sym-1045529"></a>

## SMyBlueprint::SelectionAsDelegate

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2411 · function

```
FEdGraphSchemaAction_K2Delegate * SMyBlueprint::SelectionAsDelegate() const
```

AST · строки 2411–2414

```
2413 Возвращает SelectionAsType<FEdGraphSchemaAction_K2Delegate>( GraphActionMenu )
```

<a id="sym-1045530"></a>

## SMyBlueprint::SelectionAsEvent

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2416 · function

```
FEdGraphSchemaAction_K2Event * SMyBlueprint::SelectionAsEvent() const
```

AST · строки 2416–2419

```
2418 Возвращает SelectionAsType<FEdGraphSchemaAction_K2Event>( GraphActionMenu )
```

<a id="sym-1045531"></a>

## SMyBlueprint::SelectionAsInputAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2421 · function

```
FEdGraphSchemaAction_K2InputAction * SMyBlueprint::SelectionAsInputAction() const
```

AST · строки 2421–2424

```
2423 Возвращает SelectionAsType<FEdGraphSchemaAction_K2InputAction>(GraphActionMenu)
```

<a id="sym-1045532"></a>

## SMyBlueprint::SelectionIsCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2426 · function

```
bool SMyBlueprint::SelectionIsCategory() const
```

AST · строки 2426–2429

```
2428 Возвращает !SelectionHasContextMenu()
```

<a id="sym-1045533"></a>

## SMyBlueprint::SelectionHasContextMenu

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2431 · function

```
bool SMyBlueprint::SelectionHasContextMenu() const
```

AST · строки 2431–2436

```
2433 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
2434 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
2435 Возвращает SelectedActions.Num() > 0
```

<a id="sym-1045534"></a>

## SMyBlueprint::GetGraphCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2438 · function

```
FText SMyBlueprint::GetGraphCategory(UEdGraph * InGraph) const
```

AST · строки 2438–2460

```
2440 Объявляет — FText ReturnCategory;
2443 Объявляет — UK2Node_EditablePinBase* EntryNode = FBlueprintEditorUtils::GetEntryNode(InGraph);
2444 Если (UK2Node_FunctionEntry* FunctionEntryNode = Cast<UK2Node_FunctionEntry>(EntryNode))
2446   Записывает в ReturnCategory значение FunctionEntryNode->MetaData.Category
2448 Иначе
2448   Если (UK2Node_Tunnel* TypedEntryNode = ExactCast<UK2Node_Tunnel>(EntryNode))
2450     Записывает в ReturnCategory значение TypedEntryNode->MetaData.Category
2454 Если (ReturnCategory.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory))
2456   Записывает в ReturnCategory значение FText::GetEmpty()
2459 Возвращает ReturnCategory
```

<a id="sym-1045535"></a>

## SMyBlueprint::GetSelectedItemsForContextMenu

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2462 · function

```
void SMyBlueprint::GetSelectedItemsForContextMenu(TArray<FComponentEventConstructionData> & OutSelectedItems) const
```

AST · строки 2462–2480

```
2464 Объявляет — FEdGraphSchemaAction_K2Var* Var = SelectionAsVar();
2465 Если ( Var != NULL )
2467   Объявляет — FObjectProperty* ComponentProperty = CastField<FObjectProperty>(Var->GetProperty());
2469   Если ( ComponentProperty != NULL && ComponentProperty->PropertyClass != NULL && ComponentProperty->PropertyClass->IsChildOf( UActorComponent::StaticClass() ) )
2473     Объявляет — FComponentEventConstructionData NewItem;
2474     Записывает в NewItem.VariableName значение Var->GetVariableName()
2475     Записывает в NewItem.Component значение Cast<UActorComponent>(ComponentProperty->PropertyClass->GetDefaultObject())
2477     Вызывает OutSelectedItems.Add( NewItem )
```

<a id="sym-1045536"></a>

## SMyBlueprint::OnContextMenuOpening

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2482 · function

```
TSharedPtr<SWidget> SMyBlueprint::OnContextMenuOpening()
```

AST · строки 2482–2633

```
2484 Если ( !BlueprintEditorPtr.IsValid() )
2486   Возвращает TSharedPtr<SWidget>()
2489 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
2490 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, CommandList);
2493 Если (SelectionHasContextMenu())
2495   Объявляет — FEdGraphSchemaAction_K2Var* Var = SelectionAsVar();
2496   Объявляет — FEdGraphSchemaAction_K2Graph* Graph = SelectionAsGraph();
2497   Объявляет — FEdGraphSchemaAction_K2Event* Event = SelectionAsEvent();
2498   Объявляет — const bool bExpandFindReferences = Graph || Event || Var;
2500   Вызывает MenuBuilder.BeginSection("BasicOperations")
2502   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().OpenGraph)
2503   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().OpenGraphInNewTab)
2504   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().OpenExternalGraph)
2505   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().FocusNode)
2506   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().FocusNodeInNewTab)
2507   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("Rename", "Rename"), LOCTEXT("Rename_Tooltip", "Renames this function or variable from blueprint.") )
2508   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().ImplementFunction)
2512   Если (!bExpandFindReferences)
2515     Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindReferences)
2517   Иначе
2520     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FindReferences_Label", "Find References"), LOCTEXT("FindReferences_Tooltip", "Options for finding references to class members"), FNewMenuDelegate::CreateStatic(&FGraphEditorCommands::BuildFindReferencesMenu), false, FSlateIcon() )
2529   Вызывает MenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().FindAndReplaceReferences)
2530   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().GotoNativeVarDefinition)
2531   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
2532   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
2533   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
2534   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().MoveVariableToParent)
2535   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().MoveFunctionToParent)
2536   Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().DeleteEntry)
2538   Вызывает MenuBuilder.EndSection()
2540   Если ( Var && BlueprintEditorPtr.IsValid() && FBlueprintEditorUtils::DoesSupportEventGraphs(GetBlueprintObj()) )
2542     Объявляет — FObjectProperty* ComponentProperty = CastField<FObjectProperty>(Var->GetProperty());
2544     Если ( ComponentProperty && ComponentProperty->PropertyClass && ComponentProperty->PropertyClass->IsChildOf( UActorComponent::StaticClass() ) )
2547       Если ( FBlueprintEditorUtils::CanClassGenerateEvents( ComponentProperty->PropertyClass ))
2549         Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor(BlueprintEditorPtr.Pin());
2553         Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddEventSubMenu", "Add Event"), LOCTEXT("AddEventSubMenu_ToolTip", "Add Event"), FNewMenuDelegate::CreateStatic( &SSubobjectBlueprintEditor::BuildMenuEventsSection, BlueprintEditor->GetBlueprintObj(), ComponentProperty->PropertyClass.Get(), FCanExecuteAction::CreateRaw(this, &SMyBlueprint::IsEditingMode), FGetSelectedObjectsDelegate::CreateSP(this, &SMyBlueprint::GetSelectedItemsForContextMenu)))
2563   Иначе
2563     Если ( Graph && Graph->EdGraph )
2567       Объявляет — UK2Node_FunctionEntry* EntryNode = nullptr;
2568       Если (Graph->EdGraph != nullptr)
2570         Перебор — for( UEdGraphNode* Node : Graph->EdGraph->Nodes)
2572           Если (UK2Node_FunctionEntry* TypedNode = Cast<UK2Node_FunctionEntry>(Node))
2574             Записывает в EntryNode значение TypedNode
2575             Выходит из ближайшего цикла или switch — break;
2580       Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor(BlueprintEditorPtr.Pin());
2581       Если ( EntryNode && BlueprintEditor.IsValid() && FBlueprintEditorUtils::IsFunctionConvertableToEvent(BlueprintEditor->GetBlueprintObj(), EntryNode->FindSignatureFunction()) )
2584         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MyBlueprint_Conversion_Func", "Convert function to event"), FText(), FSlateIcon(), FExecuteAction::CreateLambda([BlueprintEditor, EntryNode]() { // ConvertFunctionIfValid handles any bad state, so no need for additional messaging BlueprintEditor->ConvertFunctionIfValid(EntryNode); }) )
2594       Если (const UEdGraphSchema* Schema = Graph->EdGraph->GetSchema())
2596         Если (Schema->AllowsFunctionVariants())
2598           Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MyBlueprint_Add_Func_Variant", "Add Variant"), FText(), FSlateIcon(), FExecuteAction::CreateLambda([BlueprintEditor, Graph]() { BlueprintEditor->AddNewFunctionVariant(Graph->EdGraph); }) )
2609     Иначе
2609       Если ( Event )
2611         Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor(BlueprintEditorPtr.Pin());
2612         Объявляет — UK2Node_Event* EventNode = Cast<UK2Node_Event>(Event->NodeTemplate);
2614         Если ( BlueprintEditor.IsValid() && EventNode )
2616           Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MyBlueprint_Conversion_Event", "Convert event to function"), FText(), FSlateIcon(), FExecuteAction::CreateLambda([BlueprintEditor, EventNode]() { // The ConvertEventIfValid function handles all bad states, so there's no need for further validation BlueprintEditor->ConvertEventIfValid(EventNode); }) )
2627 Иначе
2629   Вызывает BuildAddNewMenu(MenuBuilder)
2632 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1045537"></a>

## SMyBlueprint::OnContextMenuOpening::__anon5c88a3c00502

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2587 · function

```
SMyBlueprint::OnContextMenuOpening::__anon5c88a3c00502()
```

Лямбда AST · строки 2587–2590

```
2586 Захват лямбды — [BlueprintEditor, EntryNode]
2589 Вызывает BlueprintEditor->ConvertFunctionIfValid(EntryNode)
```

<a id="sym-1045538"></a>

## SMyBlueprint::OnContextMenuOpening::__anon5c88a3c00602

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2601 · function

```
SMyBlueprint::OnContextMenuOpening::__anon5c88a3c00602()
```

Лямбда AST · строки 2601–2603

```
2600 Захват лямбды — [BlueprintEditor, Graph]
2602 Вызывает BlueprintEditor->AddNewFunctionVariant(Graph->EdGraph)
```

<a id="sym-1045539"></a>

## SMyBlueprint::OnContextMenuOpening::__anon5c88a3c00702

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2619 · function

```
SMyBlueprint::OnContextMenuOpening::__anon5c88a3c00702()
```

Лямбда AST · строки 2619–2622

```
2618 Захват лямбды — [BlueprintEditor, EventNode]
2621 Вызывает BlueprintEditor->ConvertEventIfValid(EventNode)
```

<a id="sym-1045540"></a>

## SMyBlueprint::CreateAddNewMenuWidget

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2635 · function

```
TSharedRef<SWidget> SMyBlueprint::CreateAddNewMenuWidget()
```

AST · строки 2635–2643

```
2637 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
2638 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
2640 Вызывает BuildAddNewMenu(MenuBuilder)
2642 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1045541"></a>

## SMyBlueprint::BuildAddNewMenu

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2645 · function

```
void SMyBlueprint::BuildAddNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2645–2697

```
2647 Вызывает MenuBuilder.BeginSection("AddNewItem", LOCTEXT("AddOperations", "Add New"))
2649 Если (UBlueprint* CurrentBlueprint = GetBlueprintObj())
2651   Если (CurrentBlueprint->SupportsGlobalVariables())
2653     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewVariable)
2654     Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().PasteVariable)
2656   Если (CurrentBlueprint->SupportsLocalVariables())
2658     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewLocalVariable)
2659     Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().PasteLocalVariable)
2661   Если (CurrentBlueprint->SupportsFunctions())
2663     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewFunction)
2664     Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().PasteFunction)
2667     Если (OverridableFunctionActions.Num() > 0 && BlueprintEditorPtr.Pin()->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewFunctionGraph))
2669       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("OverrideFunction", "Override Function"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SMyBlueprint::BuildOverridableFunctionsMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintEditor.AddNewFunction.Small"))
2678   Если (CurrentBlueprint->SupportsMacros())
2680     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewMacroDeclaration)
2681     Вызывает MenuBuilder.AddMenuEntry(FMyBlueprintCommands::Get().PasteMacro)
2683   Если (CurrentBlueprint->SupportsEventGraphs())
2685     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewEventGraph)
2687   Если (CurrentBlueprint->SupportsDelegates())
2689     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewDelegate)
2691   Если (CurrentBlueprint->SupportsAnimLayers())
2693     Вызывает MenuBuilder.AddMenuEntry(FBlueprintEditorCommands::Get().AddNewAnimationLayer)
2696 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1045542"></a>

## SMyBlueprint::CanOpenGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2699 · function

```
bool SMyBlueprint::CanOpenGraph() const
```

AST · строки 2699–2706

```
2701 Объявляет — const FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph();
2702 Объявляет — const bool bGraph = GraphAction && GraphAction->EdGraph;
2703 Объявляет — const FEdGraphSchemaAction_K2Delegate* DelegateAction = SelectionAsDelegate();
2704 Объявляет — const bool bDelegate = DelegateAction && DelegateAction->EdGraph;
2705 Возвращает (bGraph || bDelegate) && BlueprintEditorPtr.IsValid()
```

<a id="sym-1045543"></a>

## SMyBlueprint::CanOpenExternalGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2708 · function

```
bool SMyBlueprint::CanOpenExternalGraph() const
```

AST · строки 2708–2713

```
2710 Объявляет — const FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph();
2711 Объявляет — const bool bGraph = GraphAction && GraphAction->EdGraph;
2712 Возвращает CanOpenGraph() && bGraph && !BlueprintEditorPtr.Pin()->IsGraphInCurrentBlueprint(GraphAction->EdGraph)
```

<a id="sym-1045544"></a>

## SMyBlueprint::OpenGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2715 · function

```
void SMyBlueprint::OpenGraph(FDocumentTracker::EOpenDocumentCause InCause,bool bOpenExternalGraphInNewEditor)
```

AST · строки 2715–2759

```
2717 Объявляет — UEdGraph* GraphToOpen = nullptr;
2719 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
2721   Записывает в GraphToOpen значение GraphAction->EdGraph
2723   Если (!GraphToOpen)
2725     Записывает в GraphToOpen значение FBlueprintEditorUtils::FindEventGraph(GetBlueprintObj())
2728 Иначе
2728   Если (FEdGraphSchemaAction_K2Delegate* DelegateAction = SelectionAsDelegate())
2730     Записывает в GraphToOpen значение DelegateAction->EdGraph
2732   Иначе
2732     Если (FEdGraphSchemaAction_K2Event* EventAction = SelectionAsEvent())
2734       Записывает в GraphToOpen значение EventAction->NodeTemplate->GetGraph()
2736     Иначе
2736       Если (FEdGraphSchemaAction_K2InputAction* InputAction = SelectionAsInputAction())
2738         Записывает в GraphToOpen значение InputAction->NodeTemplate->GetGraph()
2741 Если (GraphToOpen)
2743   Если (bOpenExternalGraphInNewEditor && !BlueprintEditorPtr.Pin()->IsGraphInCurrentBlueprint(GraphToOpen))
2745     Если (UBlueprint* OtherBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(GraphToOpen))
2747       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(OtherBlueprint)
2748       Если (IBlueprintEditor* OtherBlueprintEditor = static_cast<IBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(OtherBlueprint, true)))
2750         Вызывает OtherBlueprintEditor->JumpToHyperlink(GraphToOpen, false)
2754   Иначе
2756     Вызывает BlueprintEditorPtr.Pin()->OpenDocument(GraphToOpen, InCause)
```

<a id="sym-1045545"></a>

## SMyBlueprint::OnOpenGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2762 · function

```
void SMyBlueprint::OnOpenGraph()
```

Передаёт управление OpenGraph с аргументами FDocumentTracker::OpenNewDocument. Сам вызов записан как отдельная инструкция.

AST · строки 2762–2765

```
2764 Вызывает OpenGraph(FDocumentTracker::OpenNewDocument)
```

<a id="sym-1045546"></a>

## SMyBlueprint::OnOpenGraphInNewTab

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2767 · function

```
void SMyBlueprint::OnOpenGraphInNewTab()
```

Передаёт управление OpenGraph с аргументами FDocumentTracker::ForceOpenNewDocument. Сам вызов записан как отдельная инструкция.

AST · строки 2767–2770

```
2769 Вызывает OpenGraph(FDocumentTracker::ForceOpenNewDocument)
```

<a id="sym-1045547"></a>

## SMyBlueprint::OnOpenExternalGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2772 · function

```
void SMyBlueprint::OnOpenExternalGraph()
```

Передаёт управление OpenGraph с аргументами FDocumentTracker::OpenNewDocument, true. Сам вызов записан как отдельная инструкция.

AST · строки 2772–2775

```
2774 Вызывает OpenGraph(FDocumentTracker::OpenNewDocument, true)
```

<a id="sym-1045548"></a>

## SMyBlueprint::CanFocusOnNode

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2777 · function

```
bool SMyBlueprint::CanFocusOnNode() const
```

AST · строки 2777–2799

```
2779 Объявляет — FEdGraphSchemaAction_K2Event const* const EventAction = SelectionAsEvent();
2780 Объявляет — FEdGraphSchemaAction_K2InputAction const* const InputAction = SelectionAsInputAction();
2781 Объявляет — UK2Node_Event* ExistingNode = nullptr;
2783 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
2786   Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
2787   Объявляет — UFunction* OverrideFunc = nullptr;
2788   Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(BlueprintObj, GraphAction->FuncName, &OverrideFunc);
2790   Если (OverrideFunc)
2793     Объявляет — FName EventName = OverrideFunc->GetFName();
2794     Записывает в ExistingNode значение FBlueprintEditorUtils::FindOverrideForFunction(BlueprintObj, OverrideFuncClass, EventName)
2798 Возвращает (EventAction && EventAction->NodeTemplate) || (InputAction && InputAction->NodeTemplate) || ExistingNode
```

<a id="sym-1045549"></a>

## SMyBlueprint::OnFocusNode

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2801 · function

```
void SMyBlueprint::OnFocusNode()
```

AST · строки 2801–2827

```
2803 Объявляет — FEdGraphSchemaAction_K2Event* EventAction = SelectionAsEvent();
2804 Объявляет — FEdGraphSchemaAction_K2InputAction* InputAction = SelectionAsInputAction();
2805 Если (EventAction || InputAction)
2807   Объявляет — UK2Node* Node = EventAction ? EventAction->NodeTemplate : InputAction->NodeTemplate;
2808   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Node)
2810 Иначе
2810   Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
2813     Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
2814     Объявляет — UFunction* OverrideFunc = nullptr;
2815     Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(BlueprintObj, GraphAction->FuncName, &OverrideFunc);
2817     Если (OverrideFunc)
2820       Объявляет — FName EventName = OverrideFunc->GetFName();
2821       Если (UK2Node_Event* ExistingNode = FBlueprintEditorUtils::FindOverrideForFunction(BlueprintObj, OverrideFuncClass, EventName))
2823         Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingNode)
```

<a id="sym-1045550"></a>

## SMyBlueprint::OnFocusNodeInNewTab

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2829 · function

```
void SMyBlueprint::OnFocusNodeInNewTab()
```

AST · строки 2829–2833

```
2831 Вызывает OpenGraph(FDocumentTracker::ForceOpenNewDocument)
2832 Вызывает OnFocusNode()
```

<a id="sym-1045551"></a>

## SMyBlueprint::CanImplementFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2835 · function

```
bool SMyBlueprint::CanImplementFunction() const
```

AST · строки 2835–2839

```
2837 Объявляет — FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph();
2838 Возвращает GraphAction && GraphAction->EdGraph == nullptr && !CanFocusOnNode()
```

<a id="sym-1045552"></a>

## SMyBlueprint::OnImplementFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2841 · function

```
void SMyBlueprint::OnImplementFunction()
```

AST · строки 2841–2847

```
2843 Если ( FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph() )
2845   Вызывает ImplementFunction(GraphAction)
```

<a id="sym-1045553"></a>

## SMyBlueprint::ImplementFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2849 · function

```
void SMyBlueprint::ImplementFunction(TSharedPtr<FEdGraphSchemaAction_K2Graph> GraphAction)
```

AST · строки 2849–2852

```
2851 Вызывает ImplementFunction(GraphAction.Get())
```

<a id="sym-1045554"></a>

## SMyBlueprint::ImplementFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2854 · function

```
void SMyBlueprint::ImplementFunction(FEdGraphSchemaAction_K2Graph * GraphAction)
```

AST · строки 2854–2929

```
2856 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
2857 Вызывает check(BlueprintObj && BlueprintObj->SkeletonGeneratedClass)
2858 Если (BlueprintObj->BlueprintType == BPTYPE_MacroLibrary)
2862   Объявляет — FNotificationInfo Info( LOCTEXT("NoFunctionsInMacro", "Blueprint Macro Libraries cannot implement functions"));
2864   Записывает в Info.bUseLargeFont значение false
2865   Записывает в Info.ExpireDuration значение 5.0f
2866   Записывает в Info.bFireAndForget значение true
2867   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2868   Завершает вызов без значения
2873 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(BlueprintObj)
2875 Объявляет — UFunction* OverrideFunc = nullptr;
2876 Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(BlueprintObj, GraphAction->FuncName, &OverrideFunc);
2877 Вызывает check(OverrideFunc)
2880 Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(BlueprintObj);
2881 Если (UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(OverrideFunc) && !IsImplementationDesiredAsFunction(OverrideFunc) && EventGraph)
2884   Объявляет — FName EventName = OverrideFunc->GetFName();
2885   Объявляет — UK2Node_Event* ExistingNode = FBlueprintEditorUtils::FindOverrideForFunction(BlueprintObj, OverrideFuncClass, EventName);
2887   Если (ExistingNode)
2889     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingNode)
2891   Иначе
2893     Объявляет — UK2Node_Event* NewEventNode = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_Event>( EventGraph, EventGraph->GetGoodPlaceForNewNode(), EK2NewNodeFlags::SelectNewNode, [EventName, OverrideFuncClass](UK2Node_Event* NewInstance) { NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass); NewInstance->bOverrideFunction = true; } );
2903     Если (NewEventNode)
2905       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewEventNode)
2909 Иначе
2913   Объявляет — UEdGraph* const ExistingGraph = FindObject<UEdGraph>(BlueprintObj, *GraphAction->FuncName.ToString());
2914   Если (ExistingGraph)
2916     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingGraph)
2918   Иначе
2920     Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateOverrideFunctionGraph", "Create Override Function Graph"));
2921     Вызывает BlueprintObj->Modify()
2923     Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(BlueprintObj, GraphAction->FuncName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
2924     Вызывает FBlueprintEditorUtils::AddFunctionGraph(BlueprintObj, NewGraph, /*bIsUserCreated=*/ false, OverrideFuncClass)
2925     Вызывает NewGraph->Modify()
2926     Вызывает BlueprintEditorPtr.Pin()->OpenDocument(NewGraph, FDocumentTracker::OpenNewDocument)
```

<a id="sym-1045555"></a>

## SMyBlueprint::ImplementFunction::__anon5c88a3c00802

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2898 · function

```
SMyBlueprint::ImplementFunction::__anon5c88a3c00802(UK2Node_Event* NewInstance)
```

Лямбда AST · строки 2898–2901

```
2897 Захват лямбды — [EventName, OverrideFuncClass]
2899 Вызывает NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass)
2900 Записывает в NewInstance->bOverrideFunction значение true
```

<a id="sym-1045556"></a>

## SMyBlueprint::IsImplementationDesiredAsFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2931 · function

```
bool SMyBlueprint::IsImplementationDesiredAsFunction(const UFunction * OverrideFunc) const
```

AST · строки 2931–2950

```
2934 Если (OverrideFunc)
2936   Объявляет — FName OverrideName = *OverrideFunc->GetName();
2937   Объявляет — TSet<FName> GraphNames;
2938   Вызывает FBlueprintEditorUtils::GetAllGraphNames(GetBlueprintObj(), GraphNames)
2939   Перебор — for (const FName & Name : GraphNames)
2941     Если (Name == OverrideName)
2943       Возвращает true
2949 Возвращает false
```

<a id="sym-1045557"></a>

## SMyBlueprint::OnFindReference

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 2952 · function

```
void SMyBlueprint::OnFindReference(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

AST · строки 2952–3076

```
2954 Объявляет — FString SearchTerm;
2955 Перебор — for(const UEdGraph* UberGraph : GetBlueprintObj()->UbergraphPages)
2957   Если (const UEdGraphSchema* Schema = UberGraph->GetSchema())
2959     Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
2960     Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
2961     Если (SelectedActions.Num() == 1)
2963       Если (const FEdGraphSchemaAction* GraphAction = SelectedActions[0].Get())
2965         Записывает в SearchTerm значение Schema->GetFindReferenceSearchTerm(GraphAction)
2966         Если (!SearchTerm.IsEmpty())
2968           Вызывает BlueprintEditorPtr.Pin()->SummonSearchUI(true, SearchTerm)
2969           Завершает вызов без значения
2976 Объявляет — bool bUseQuotes = true;
2978 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
2980   Объявляет — bool bSearchTermGenerated = false;
2981   Если (EnumHasAnyFlags(Flags, EGetFindReferenceSearchStringFlags::UseSearchSyntax))
2984     Если (const UFunction* Function = GraphAction->GetFunction())
2986       Если (FindInBlueprintsHelpers::ConstructSearchTermFromFunction(Function, SearchTerm))
2988         Записывает в bSearchTermGenerated значение true
2989         Записывает в bUseQuotes значение false
2996   Если (!bSearchTermGenerated)
2998     Записывает в SearchTerm значение GraphAction->FuncName.ToString()
3001 Иначе
3001   Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3003     Объявляет — bool bSearchTermGenerated = false;
3004     Если (EnumHasAnyFlags(Flags, EGetFindReferenceSearchStringFlags::UseSearchSyntax))
3007       Если (const FProperty* Property = VarAction->GetProperty())
3009         Объявляет — FMemberReference MemberReference;
3010         Вызывает MemberReference.SetFromField<FProperty>(Property, true, Property->GetOwnerClass())
3011         Записывает в SearchTerm значение MemberReference.GetReferenceSearchString(Property->GetOwnerClass())
3012         Записывает в bSearchTermGenerated значение true
3013         Записывает в bUseQuotes значение false
3018     Если (!bSearchTermGenerated)
3020       Записывает в SearchTerm значение VarAction->GetVariableName().ToString()
3023   Иначе
3023     Если (FEdGraphSchemaAction_K2LocalVar* LocalVarAction = SelectionAsLocalVar())
3025       Записывает в SearchTerm значение FString::Printf(TEXT("Nodes(VariableReference(MemberName=+\"%s\" && MemberScope=+\"%s\"))"), *LocalVarAction->GetVariableName().ToString(), *LocalVarAction->GetVariableScope()->GetName())
3026       Записывает в bUseQuotes значение false
3028     Иначе
3028       Если (FEdGraphSchemaAction_K2Delegate* DelegateAction = SelectionAsDelegate())
3030         Записывает в SearchTerm значение DelegateAction->GetDelegateName().ToString()
3032       Иначе
3032         Если (FEdGraphSchemaAction_K2Enum* EnumAction = SelectionAsEnum())
3034           Записывает в SearchTerm значение EnumAction->Enum->GetName()
3036         Иначе
3036           Если (FEdGraphSchemaAction_K2Struct* StructAction = SelectionAsStruct())
3038             Записывает в SearchTerm значение StructAction->Struct->GetName()
3040           Иначе
3040             Если (FEdGraphSchemaAction_K2Event* EventAction = SelectionAsEvent())
3042               Объявляет — bool bSearchTermGenerated = false;
3043               Если (EnumHasAnyFlags(Flags, EGetFindReferenceSearchStringFlags::UseSearchSyntax))
3045                 Если (const UK2Node_Event* EventNode = Cast<UK2Node_Event>(EventAction->NodeTemplate))
3047                   Записывает в SearchTerm значение EventNode->GetFindReferenceSearchString(Flags)
3048                   Записывает в bSearchTermGenerated значение true
3049                   Записывает в bUseQuotes значение false
3053               Если (!bSearchTermGenerated)
3055                 Записывает в SearchTerm значение EventAction->NodeTemplate->GetFindReferenceSearchString(EGetFindReferenceSearchStringFlags::None)
3056                 Записывает в bUseQuotes значение false
3059             Иначе
3059               Если (FEdGraphSchemaAction_K2InputAction* InputAction = SelectionAsInputAction())
3061                 Записывает в SearchTerm значение InputAction->NodeTemplate ? InputAction->NodeTemplate->GetNodeTitle(ENodeTitleType::FullTitle).ToString() : InputAction->GetMenuDescription().ToString()
3066 Если (!SearchTerm.IsEmpty())
3068   Если (bUseQuotes)
3070     Записывает в SearchTerm значение FString::Printf(TEXT("\"%s\""), *SearchTerm)
3073   Объявляет — const bool bSetFindWithinBlueprint = !bSearchAllBlueprints;
3074   Вызывает BlueprintEditorPtr.Pin()->SummonSearchUI(bSetFindWithinBlueprint, SearchTerm)
```

<a id="sym-1045558"></a>

## SMyBlueprint::CanFindReference

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3078 · function

```
bool SMyBlueprint::CanFindReference() const
```

AST · строки 3078–3087

```
3081 Если (SelectionIsCategory())
3083   Возвращает false
3086 Возвращает true
```

<a id="sym-1045559"></a>

## SMyBlueprint::OnFindAndReplaceReference

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3089 · function

```
void SMyBlueprint::OnFindAndReplaceReference()
```

AST · строки 3089–3103

```
3091 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
3092 Если (PinnedEditor.IsValid())
3094   Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3096     Вызывает PinnedEditor->SummonFindAndReplaceUI()
3097     Если (PinnedEditor->GetReplaceReferencesWidget().IsValid())
3099       Вызывает PinnedEditor->GetReplaceReferencesWidget()->SetSourceVariable(VarAction->GetProperty())
```

<a id="sym-1045560"></a>

## SMyBlueprint::CanFindAndReplaceReference

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3105 · function

```
bool SMyBlueprint::CanFindAndReplaceReference() const
```

AST · строки 3105–3108

```
3107 Возвращает SelectionAsVar() != nullptr
```

<a id="sym-1045561"></a>

## SMyBlueprint::OnDeleteGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3110 · function

```
void SMyBlueprint::OnDeleteGraph(UEdGraph * InGraph,EEdGraphSchemaAction_K2Graph::Type InGraphType)
```

AST · строки 3110–3159

```
3112 Если (InGraph && InGraph->bAllowDeletion)
3114   Если (const UEdGraphSchema* Schema = InGraph->GetSchema())
3116     Если (Schema->TryDeleteGraph(InGraph))
3118       Завершает вызов без значения
3122   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveGraph", "Remove Graph") );
3123   Вызывает GetBlueprintObj()->Modify()
3125   Вызывает InGraph->Modify()
3127   Если (InGraphType == EEdGraphSchemaAction_K2Graph::Subgraph)
3130     Объявляет — TArray<UK2Node_Composite*> AllCompositeNodes;
3131     Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_Composite>(GetBlueprintObj(), AllCompositeNodes)
3133     Объявляет — const bool bDontRecompile = true;
3134     Перебор — for (UK2Node_Composite* CompNode : AllCompositeNodes)
3136       Если (CompNode->BoundGraph == InGraph)
3138         Вызывает FBlueprintEditorUtils::RemoveNode(GetBlueprintObj(), CompNode, bDontRecompile)
3143   Вызывает FBlueprintEditorUtils::RemoveGraph(GetBlueprintObj(), InGraph, EGraphRemoveFlags::Recompile)
3144   Вызывает BlueprintEditorPtr.Pin()->CloseDocumentTab(InGraph)
3146   Цикл — for (TObjectIterator<UK2Node_CreateDelegate> It(RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); It; ++It)
3148     Если (It->GetGraph() != InGraph)
3150       Если (IsValid(*It) && IsValid(It->GetGraph()))
3152         Вызывает It->HandleAnyChange()
3157   Записывает в InGraph значение NULL
```

<a id="sym-1045562"></a>

## SMyBlueprint::GetFocusedGraph

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3161 · function

```
UEdGraph * SMyBlueprint::GetFocusedGraph() const
```

AST · строки 3161–3170

```
3163 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtrPinned = BlueprintEditorPtr.Pin();
3164 Если ( BlueprintEditorPtrPinned.IsValid() )
3166   Возвращает BlueprintEditorPtrPinned->GetFocusedGraph()
3169 Возвращает EdGraph
```

<a id="sym-1045563"></a>

## SMyBlueprint::OnObjectPropertyChanged

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3172 · function

```
void SMyBlueprint::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 3172–3178

```
3174 Если (InObject == Blueprint && (InPropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet && InPropertyChangedEvent.ChangeType != EPropertyChangeType::ArrayClear))
3176   Записывает в bNeedsRefresh значение true
```

<a id="sym-1045564"></a>

## SMyBlueprint::IsEditingMode

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3180 · function

```
bool SMyBlueprint::IsEditingMode() const
```

AST · строки 3180–3184

```
3182 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorSPtr = BlueprintEditorPtr.Pin();
3183 Возвращает BlueprintEditorSPtr.IsValid() && BlueprintEditorSPtr->InEditingMode()
```

<a id="sym-1045565"></a>

## SMyBlueprint::IsAnInterfaceEvent

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3186 · function

```
bool SMyBlueprint::IsAnInterfaceEvent(FEdGraphSchemaAction_K2Graph * InAction)
```

AST · строки 3186–3189

```
3188 Возвращает InAction->GraphType == EEdGraphSchemaAction_K2Graph::Interface && !InAction->EdGraph
```

<a id="sym-1045566"></a>

## SMyBlueprint::OnDeleteDelegate

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3191 · function

```
void SMyBlueprint::OnDeleteDelegate(FEdGraphSchemaAction_K2Delegate * InDelegateAction)
```

AST · строки 3191–3214

```
3193 Объявляет — UEdGraph* GraphToActOn = InDelegateAction->EdGraph;
3194 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
3195 Если (GraphToActOn && BlueprintObj)
3197   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveDelegate", "Remove Event Dispatcher") );
3198   Вызывает BlueprintObj->Modify()
3200   Вызывает BlueprintEditorPtr.Pin()->CloseDocumentTab(GraphToActOn)
3201   Вызывает GraphToActOn->Modify()
3203   Вызывает FBlueprintEditorUtils::RemoveMemberVariable(BlueprintObj, GraphToActOn->GetFName())
3204   Вызывает FBlueprintEditorUtils::RemoveGraph(BlueprintObj, GraphToActOn, EGraphRemoveFlags::Recompile)
3206   Цикл — for (TObjectIterator<UK2Node_CreateDelegate> It(RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); It; ++It)
3208     Если (IsValid(*It) && IsValid(It->GetGraph()))
3210       Вызывает It->HandleAnyChange()
```

<a id="sym-1045567"></a>

## UE::Blueprint::Private::DisplayInUseWarningAndEarlyExit

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3220 · function

```
bool UE::Blueprint::Private::DisplayInUseWarningAndEarlyExit(const FName & DisplayTypeName,const FName & DisplayValueName)
```

AST · строки 3220–3237

```
3222 Объявляет — const FText DeleteConfirmationPrompt = FText::Format(LOCTEXT("DeleteConfirmationPrompt", "{0} {1} is in use! Do you really want to delete it?") , { FText::FromName(DisplayTypeName), FText::FromName(DisplayValueName) } );
3225 Объявляет — const FText DeleteConfirmationTitle = FText::Format(LOCTEXT("DeleteConfirmationTitle", "Delete {0}") , { FText::FromName(DisplayTypeName) } );
3228 Объявляет — const FString DeleteConfirmationIniSetting = FString::Format(TEXT("DeleteConfirmation{0}_Warning"), { DisplayTypeName.ToString() });
3231 Объявляет — FSuppressableWarningDialog::FSetupInfo Info(DeleteConfirmationPrompt, DeleteConfirmationTitle, DeleteConfirmationIniSetting);
3232 Записывает в Info.ConfirmText значение LOCTEXT("DeleteConfirmation_Yes", "Yes")
3233 Записывает в Info.CancelText значение LOCTEXT("DeleteConfirmation_No", "No")
3235 Объявляет — FSuppressableWarningDialog DeleteFunctionInUse(Info);
3236 Возвращает DeleteFunctionInUse.ShowModal() == FSuppressableWarningDialog::Cancel
```

<a id="sym-1045568"></a>

## SMyBlueprint::OnDeleteEntry

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3240 · function

```
void SMyBlueprint::OnDeleteEntry()
```

AST · строки 3240–3404

```
3242 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3245   Если (GraphAction->GraphType == EEdGraphSchemaAction_K2Graph::Function)
3247     Если (FBlueprintEditorUtils::IsFunctionUsed(GetBlueprintObj(), GraphAction->FuncName))
3249       Если (UE::Blueprint::Private::DisplayInUseWarningAndEarlyExit("Function", GraphAction->FuncName))
3251         Завершает вызов без значения
3256   Вызывает OnDeleteGraph(GraphAction->EdGraph, GraphAction->GraphType)
3258 Иначе
3258   Если (FEdGraphSchemaAction_K2Delegate* DelegateAction = SelectionAsDelegate())
3260     Вызывает OnDeleteDelegate(DelegateAction)
3262   Иначе
3262     Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3264       Если (FBlueprintEditorUtils::IsVariableUsed(GetBlueprintObj(), VarAction->GetVariableName()))
3266         Если (UE::Blueprint::Private::DisplayInUseWarningAndEarlyExit("Variable", VarAction->GetVariableName()))
3268           Завершает вызов без значения
3272       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RemoveVariable", "Remove Variable" ) );
3274       Вызывает GetBlueprintObj()->Modify()
3275       Вызывает FBlueprintEditorUtils::RemoveMemberVariable(GetBlueprintObj(), VarAction->GetVariableName())
3277     Иначе
3277       Если (FEdGraphSchemaAction_K2LocalVar* LocalVarAction = SelectionAsLocalVar())
3279         Если (FBlueprintEditorUtils::IsVariableUsed(GetBlueprintObj(), LocalVarAction->GetVariableName(), FBlueprintEditorUtils::FindScopeGraph(GetBlueprintObj(), CastChecked<UStruct>(LocalVarAction->GetVariableScope()))))
3281           Если (UE::Blueprint::Private::DisplayInUseWarningAndEarlyExit("Local Variable", LocalVarAction->GetVariableName()))
3283             Завершает вызов без значения
3287         Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RemoveLocalVariable", "Remove Local Variable" ) );
3289         Вызывает GetBlueprintObj()->Modify()
3291         Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::GetTopLevelGraph(GetFocusedGraph());
3292         Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntryNodes;
3293         Вызывает FunctionGraph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntryNodes)
3294         Вызывает check(FunctionEntryNodes.Num() == 1)
3295         Вызывает FunctionEntryNodes[0]->Modify()
3297         Вызывает FBlueprintEditorUtils::RemoveLocalVariable(GetBlueprintObj(), CastChecked<UStruct>(LocalVarAction->GetVariableScope()), LocalVarAction->GetVariableName())
3299       Иначе
3299         Если (FEdGraphSchemaAction_BlueprintVariableBase* BPVarAction = SelectionAsBlueprintVariable())
3301           Если (BPVarAction->IsVariableUsed())
3303             Если (UE::Blueprint::Private::DisplayInUseWarningAndEarlyExit("Variable", BPVarAction->GetVariableName()))
3305               Завершает вызов без значения
3309           Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RemoveLocalVariable", "Remove Local Variable" ) );
3311           Вызывает GetBlueprintObj()->Modify()
3312           Вызывает BPVarAction->DeleteVariable()
3314         Иначе
3314           Если (FEdGraphSchemaAction_K2Event* EventAction = SelectionAsEvent())
3316             Объявляет — const FScopedTransaction Transaction(LOCTEXT( "RemoveEventNode", "Remove EventNode"));
3318             Вызывает GetBlueprintObj()->Modify()
3319             Вызывает FBlueprintEditorUtils::RemoveNode(GetBlueprintObj(), EventAction->NodeTemplate)
3321           Иначе
3321             Если (SelectionIsCategory())
3323               Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
3324               Вызывает GraphActionMenu->GetSelectedCategorySubActions(Actions)
3325               Если (Actions.Num())
3327                 Объявляет — FText TransactionTitle;
3329                 Выбор ветви — switch((NodeSectionID::Type)Actions[0]->GetSectionID())
3331                   Ветка NodeSectionID::VARIABLE
3332                   Ветка NodeSectionID::LOCAL_VARIABLE
3334                     Записывает в TransactionTitle значение LOCTEXT( "BulkRemoveVariables", "Bulk Remove Variables" )
3335                     Выходит из ближайшего цикла или switch — break;
3337                   Ветка NodeSectionID::DELEGATE
3339                     Записывает в TransactionTitle значение LOCTEXT( "BulkRemoveDelegates", "Bulk Remove Delegates" )
3340                     Выходит из ближайшего цикла или switch — break;
3342                   Ветка NodeSectionID::FUNCTION
3344                     Записывает в TransactionTitle значение LOCTEXT( "BulkRemoveFunctions", "Bulk Remove Functions" )
3345                     Выходит из ближайшего цикла или switch — break;
3347                   Ветка NodeSectionID::MACRO
3349                     Записывает в TransactionTitle значение LOCTEXT( "BulkRemoveMacros", "Bulk Remove Macros" )
3350                     Выходит из ближайшего цикла или switch — break;
3352                   Ветка default
3354                     Записывает в TransactionTitle значение LOCTEXT( "BulkRemove", "Bulk Remove Items" )
3358                 Объявляет — FScopedTransaction Transaction( TransactionTitle);
3360                 Объявляет — bool bModified = false;
3362                 Вызывает GetBlueprintObj()->Modify()
3363                 Цикл — for (int32 i = 0; i < Actions.Num(); ++i)
3365                   Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId())
3367                     Объявляет — FEdGraphSchemaAction_K2Var* Var = (FEdGraphSchemaAction_K2Var*)Actions[i].Get();
3369                     Вызывает FBlueprintEditorUtils::RemoveMemberVariable(GetBlueprintObj(), Var->GetVariableName())
3370                     Записывает в bModified значение true
3372                   Иначе
3372                     Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId())
3374                       Объявляет — FEdGraphSchemaAction_K2LocalVar* K2LocalVarAction = (FEdGraphSchemaAction_K2LocalVar*)Actions[i].Get();
3376                       Вызывает FBlueprintEditorUtils::RemoveLocalVariable(GetBlueprintObj(), CastChecked<UStruct>(K2LocalVarAction->GetVariableScope()), K2LocalVarAction->GetVariableName())
3377                       Записывает в bModified значение true
3379                     Иначе
3379                       Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
3381                         Объявляет — FEdGraphSchemaAction_K2Graph* K2GraphAction = (FEdGraphSchemaAction_K2Graph*)Actions[i].Get();
3382                         Если (K2GraphAction->EdGraph->bAllowDeletion)
3384                           Вызывает OnDeleteGraph(K2GraphAction->EdGraph, K2GraphAction->GraphType)
3385                           Записывает в bModified значение true
3388                       Иначе
3388                         Если (Actions[i]->GetTypeId() == FEdGraphSchemaAction_K2Delegate::StaticGetTypeId())
3390                           Вызывает OnDeleteDelegate((FEdGraphSchemaAction_K2Delegate*)Actions[i].Get())
3391                           Записывает в bModified значение true
3395                 Если (!bModified)
3397                   Вызывает Transaction.Cancel()
3402 Вызывает Refresh()
3403 Вызывает BlueprintEditorPtr.Pin()->GetInspector()->ShowDetailsForObjects(TArray<UObject*>())
```

<a id="sym-1045569"></a>

## FDeleteEntryHelper::CanDeleteVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3408 · function

```
bool FDeleteEntryHelper::CanDeleteVariable(const UBlueprint * Blueprint,FName VarName)
```

AST · строки 3408–3419

```
3410 Вызывает check(NULL != Blueprint)
3412 Объявляет — const FProperty* VariableProperty = FindFProperty<FProperty>(Blueprint->SkeletonGeneratedClass, VarName);
3413 Объявляет — const UClass* VarSourceClass = VariableProperty->GetOwnerChecked<const UClass>();
3414 Объявляет — const bool bIsBlueprintVariable = (VarSourceClass == Blueprint->SkeletonGeneratedClass);
3415 Объявляет — const int32 VarInfoIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, VariableProperty->GetFName());
3416 Объявляет — const bool bHasVarInfo = (VarInfoIndex != INDEX_NONE);
3418 Возвращает bIsBlueprintVariable && bHasVarInfo
```

<a id="sym-1045570"></a>

## SMyBlueprint::CanDeleteEntry

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3422 · function

```
bool SMyBlueprint::CanDeleteEntry() const
```

AST · строки 3422–3469

```
3425 Если (!IsEditingMode())
3427   Возвращает false
3430 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3432   Возвращает (GraphAction->EdGraph ? GraphAction->EdGraph->bAllowDeletion : false)
3434 Иначе
3434   Если (FEdGraphSchemaAction_K2Delegate* DelegateAction = SelectionAsDelegate())
3436     Возвращает (DelegateAction->EdGraph != nullptr) && (DelegateAction->EdGraph->bAllowDeletion) && FDeleteEntryHelper::CanDeleteVariable(GetBlueprintObj(), DelegateAction->GetDelegateName())
3439   Иначе
3439     Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3441       Возвращает FDeleteEntryHelper::CanDeleteVariable(GetBlueprintObj(), VarAction->GetVariableName())
3443     Иначе
3443       Если (FEdGraphSchemaAction_K2Event* EventAction = SelectionAsEvent())
3445         Возвращает EventAction->NodeTemplate != nullptr
3447       Иначе
3447         Если (FEdGraphSchemaAction_K2LocalVar* LocalVariable = SelectionAsLocalVar())
3449           Возвращает true
3451         Иначе
3451           Если (FEdGraphSchemaAction_BlueprintVariableBase* BPVariable = SelectionAsBlueprintVariable())
3453             Возвращает true
3455           Иначе
3455             Если (SelectionIsCategory())
3458               Если (GraphActionMenu->CanRequestRenameOnActionNode())
3460                 Возвращает true
3463             Иначе
3463               Если (FEdGraphSchemaAction* Action = SelectionAsType<FEdGraphSchemaAction>(GraphActionMenu))
3465                 Возвращает Action->CanBeDeleted()
3468 Возвращает false
```

<a id="sym-1045571"></a>

## SMyBlueprint::IsDuplicateActionVisible

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3471 · function

```
bool SMyBlueprint::IsDuplicateActionVisible() const
```

AST · строки 3471–3487

```
3473 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3476   Если (GetBlueprintObj()->BlueprintType != BPTYPE_Interface)
3479     Возвращает GraphAction->EdGraph && GraphAction->EdGraph->GetSchema()->CanDuplicateGraph(GraphAction->EdGraph)
3482 Иначе
3482   Если (SelectionAsVar() || SelectionAsLocalVar())
3484     Возвращает true
3486 Возвращает false
```

<a id="sym-1045572"></a>

## SMyBlueprint::CanDuplicateAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3489 · function

```
bool SMyBlueprint::CanDuplicateAction() const
```

AST · строки 3489–3523

```
3492 Если (!IsEditingMode())
3494   Возвращает false
3497 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3500   Если (GraphAction->EdGraph)
3502     Возвращает GraphAction->EdGraph->GetSchema()->CanDuplicateGraph(GraphAction->EdGraph)
3505 Иначе
3505   Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3509     Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(VarAction->GetProperty());
3510     Если (ObjectProperty && ObjectProperty->PropertyClass && !UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ObjectProperty->PropertyClass))
3514       Возвращает false
3516     Возвращает true
3518   Иначе
3518     Если (SelectionAsBlueprintVariable())
3520       Возвращает true
3522 Возвращает false
```

<a id="sym-1045573"></a>

## SMyBlueprint::OnDuplicateAction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3525 · function

```
void SMyBlueprint::OnDuplicateAction()
```

AST · строки 3525–3622

```
3527 Объявляет — FName DuplicateActionName = NAME_None;
3529 Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3532   Объявляет — EGraphType GraphType = GraphAction->EdGraph->GetSchema()->GetGraphType(GraphAction->EdGraph);
3533   Вызывает check(GraphType == GT_StateMachine || GraphType == GT_Function || GraphType == GT_Macro || GraphType == GT_Animation)
3535   Если (GraphType == GT_StateMachine)
3538     Если (const UAnimationStateMachineGraph* AnimationStateMachineGraph = Cast<UAnimationStateMachineGraph>(GraphAction->EdGraph))
3540       Вызывает BlueprintEditorPtr.Pin()->SelectAndDuplicateNode(AnimationStateMachineGraph->OwnerAnimGraphNode.Get())
3543   Иначе
3545     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateGraph", "Duplicate Graph"));
3546     Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
3547     Объявляет — UEdGraph* GraphToDuplicate = GraphAction->EdGraph;
3549     Вызывает BlueprintObj->Modify()
3551     Объявляет — UEdGraph* DuplicatedGraph = GraphToDuplicate->GetSchema()->DuplicateGraph(GraphToDuplicate);
3552     Вызывает check(DuplicatedGraph)
3554     Вызывает DuplicatedGraph->Modify()
3558     Перебор — for (UEdGraphNode* EdGraphNode : DuplicatedGraph->Nodes)
3560       Если (EdGraphNode)
3562         Вызывает EdGraphNode->CreateNewGuid()
3564         Если (UK2Node_AddComponent* AddComponentNode = Cast<UK2Node_AddComponent>(EdGraphNode))
3566           Вызывает AddComponentNode->MakeNewComponentTemplate()
3571     Если (GraphType == GT_Function || GraphType == GT_Animation)
3573       Вызывает BlueprintObj->FunctionGraphs.Add(DuplicatedGraph)
3575     Иначе
3575       Если (GraphType == GT_Macro)
3577         Вызывает BlueprintObj->MacroGraphs.Add(DuplicatedGraph)
3583     Объявляет — FName NewGraphName = FBlueprintEditorUtils::FindUniqueKismetName(BlueprintObj, GraphToDuplicate->GetFName().GetPlainNameString());
3584     Вызывает FBlueprintEditorUtils::RenameGraph(DuplicatedGraph, NewGraphName.ToString())
3586     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintObj)
3588     Вызывает BlueprintEditorPtr.Pin()->OpenDocument(DuplicatedGraph, FDocumentTracker::ForceOpenNewDocument)
3589     Записывает в DuplicateActionName значение DuplicatedGraph->GetFName()
3592 Иначе
3592   Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3594     Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DuplicateVariable", "Duplicate Variable" ) );
3595     Вызывает GetBlueprintObj()->Modify()
3597     Записывает в DuplicateActionName значение FBlueprintEditorUtils::DuplicateVariable(GetBlueprintObj(), nullptr, VarAction->GetVariableName())
3598     Если (DuplicateActionName == NAME_None)
3602       Объявляет — FEdGraphPinType VarPinType;
3603       Вызывает GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(VarAction->GetProperty(), VarPinType)
3604       Вызывает FBlueprintEditorUtils::AddMemberVariable(GetBlueprintObj(), FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, VarAction->GetVariableName().ToString()), VarPinType)
3607   Иначе
3607     Если (FEdGraphSchemaAction_K2LocalVar* LocalVarAction = SelectionAsLocalVar())
3609       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "Duplicate Local Variable", "Duplicate Local Variable" ) );
3610       Вызывает GetBlueprintObj()->Modify()
3612       Записывает в DuplicateActionName значение FBlueprintEditorUtils::DuplicateVariable(GetBlueprintObj(), Cast<UStruct>(LocalVarAction->GetVariableScope()), LocalVarAction->GetVariableName())
3616 Если (DuplicateActionName != NAME_None)
3618   Вызывает SelectItemByName(DuplicateActionName)
3619   Вызывает Refresh()
3620   Вызывает OnRequestRenameOnActionNode()
```

<a id="sym-1045574"></a>

## SMyBlueprint::GotoNativeCodeVarDefinition

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3624 · function

```
void SMyBlueprint::GotoNativeCodeVarDefinition()
```

AST · строки 3624–3633

```
3626 Если ( FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar() )
3628   Если ( FProperty* VarProperty = VarAction->GetProperty() )
3630     Вызывает FSourceCodeNavigation::NavigateToProperty( VarProperty )
```

<a id="sym-1045575"></a>

## SMyBlueprint::IsNativeVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3635 · function

```
bool SMyBlueprint::IsNativeVariable() const
```

AST · строки 3635–3647

```
3637 Если ( FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar() )
3639   Объявляет — FProperty* VarProperty = VarAction->GetProperty();
3641   Если ( VarProperty && VarProperty->IsNative())
3643     Возвращает true
3646 Возвращает false
```

<a id="sym-1045576"></a>

## SMyBlueprint::OnMoveToParent

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3649 · function

```
void SMyBlueprint::OnMoveToParent()
```

AST · строки 3649–3717

```
3651 Если (UBlueprint* ParentBlueprint = UBlueprint::GetBlueprintFromClass(Blueprint->ParentClass))
3653   Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3655     Объявляет — int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, VarAction->GetVariableName());
3656     Если (VarIndex != INDEX_NONE)
3658       Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveVarToParent", "Move Variable To Parent"));
3659       Вызывает Blueprint->Modify()
3660       Вызывает ParentBlueprint->Modify()
3662       Объявляет — FBPVariableDescription VarDesc = Blueprint->NewVariables[VarIndex];
3663       Вызывает Blueprint->NewVariables.RemoveAt(VarIndex)
3668       Объявляет — UClass* GeneratedClass = Blueprint->GeneratedClass;
3669       Объявляет — UObject* GeneratedCDO = GeneratedClass->GetDefaultObject();
3671       Если (FProperty* TargetProperty = FindFProperty<FProperty>(GeneratedClass, VarDesc.VarName))
3673         Если (void* OldPropertyAddr = TargetProperty->ContainerPtrToValuePtr<void>(GeneratedCDO))
3676           Вызывает VarDesc.DefaultValue.Empty()
3677           Вызывает TargetProperty->ExportTextItem_Direct(VarDesc.DefaultValue, OldPropertyAddr, OldPropertyAddr, nullptr, PPF_SerializedAsImportText)
3682       Вызывает ParentBlueprint->NewVariables.Add(VarDesc)
3684       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
3685       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ParentBlueprint)
3686       Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(ParentBlueprint, VarDesc.VarName)
3689   Иначе
3689     Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3691       Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
3692       Если (PinnedEditor.IsValid())
3694         Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveFuncToParent", "Move Function To Parent"));
3695         Вызывает Blueprint->Modify()
3696         Вызывает ParentBlueprint->Modify()
3698         Объявляет — FBPGraphClipboardData CopiedGraph(GraphAction->EdGraph);
3699         Если (CopiedGraph.CreateAndPopulateGraph(ParentBlueprint, CopiedGraph.GetOriginalBlueprint(), PinnedEditor.Get(), GraphAction->GetCategory()))
3701           Вызывает PinnedEditor->CloseDocumentTab(GraphAction->EdGraph)
3702           Вызывает OnDeleteEntry()
3708   Если (UObject* ParentClass = Blueprint->ParentClass)
3710     Объявляет — UBlueprintGeneratedClass* ParentBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(ParentClass);
3711     Если (ParentBlueprintGeneratedClass != NULL)
3713       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ParentBlueprintGeneratedClass->ClassGeneratedBy)
```

<a id="sym-1045577"></a>

## SMyBlueprint::CanMoveVariableToParent

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3719 · function

```
bool SMyBlueprint::CanMoveVariableToParent() const
```

AST · строки 3719–3736

```
3721 Объявляет — bool bCanMove = false;
3723 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
3724 Если (PinnedEditor.IsValid() && PinnedEditor->IsParentClassABlueprint())
3726   Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3729     Объявляет — UBlueprint* SourceBlueprint;
3730     Объявляет — int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndexAndBlueprint(Blueprint, VarAction->GetVariableName(), SourceBlueprint);
3731     Записывает в bCanMove значение (VarIndex != INDEX_NONE) && (SourceBlueprint == Blueprint)
3735 Возвращает bCanMove
```

<a id="sym-1045578"></a>

## SMyBlueprint::CanMoveFunctionToParent

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3738 · function

```
bool SMyBlueprint::CanMoveFunctionToParent() const
```

AST · строки 3738–3755

```
3740 Объявляет — bool bCanMove = false;
3742 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
3743 Если (PinnedEditor.IsValid() && PinnedEditor->IsParentClassABlueprint())
3745   Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3747     Если (CanDeleteEntry())
3749       Возвращает PinnedEditor->IsGraphInCurrentBlueprint(GraphAction->EdGraph) && GraphAction->GraphType == EEdGraphSchemaAction_K2Graph::Function
3754 Возвращает bCanMove
```

<a id="sym-1045579"></a>

## SMyBlueprint::OnCopy

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3757 · function

```
void SMyBlueprint::OnCopy()
```

AST · строки 3757–3833

```
3759 Объявляет — FString OutputString;
3761 Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3763   Объявляет — UBlueprint* SourceBlueprint;
3764   Объявляет — int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndexAndBlueprint(Blueprint, VarAction->GetVariableName(), SourceBlueprint);
3765   Если (VarIndex != INDEX_NONE)
3768     Объявляет — FBPVariableDescription Description = SourceBlueprint->NewVariables[VarIndex];
3771     Объявляет — UClass* GeneratedClass = SourceBlueprint->GeneratedClass;
3772     Объявляет — UObject* GeneratedCDO = GeneratedClass->GetDefaultObject();
3773     Объявляет — FProperty* TargetProperty = FindFProperty<FProperty>(GeneratedClass, Description.VarName);
3775     Если (TargetProperty)
3778       Объявляет — void* OldPropertyAddr = TargetProperty->ContainerPtrToValuePtr<void>(GeneratedCDO);
3779       Если (OldPropertyAddr)
3781         Вызывает TargetProperty->ExportTextItem_Direct(Description.DefaultValue, OldPropertyAddr, OldPropertyAddr, nullptr, PPF_SerializedAsImportText)
3785     Вызывает FBPVariableDescription::StaticStruct()->ExportText(OutputString, &Description, &Description, nullptr, 0, nullptr, false)
3786     Записывает в OutputString значение VAR_PREFIX + OutputString
3789 Иначе
3789   Если (FEdGraphSchemaAction_K2LocalVar* LocalVarAction = SelectionAsLocalVar())
3791     Объявляет — FBPVariableDescription* Description = FBlueprintEditorUtils::FindLocalVariable(Blueprint, CastChecked<UStruct>(LocalVarAction->GetVariableScope()), LocalVarAction->GetVariableName());
3793     Если (Description)
3795       Вызывает FBPVariableDescription::StaticStruct()->ExportText(OutputString, Description, Description, nullptr, 0, nullptr, false)
3796       Записывает в OutputString значение VAR_PREFIX + OutputString
3799   Иначе
3799     Если (FEdGraphSchemaAction_BlueprintVariableBase* BPVariable = SelectionAsBlueprintVariable())
3801       Если (const UEdGraph* FocusedGraph = Cast<UEdGraph>(BPVariable->GetVariableScope()))
3803         Если (const UEdGraphSchema* Schema = FocusedGraph->GetSchema())
3805           Объявляет — TArray<FBPVariableDescription> LocalVariables;
3806           Вызывает Schema->GetLocalVariables(FocusedGraph, LocalVariables)
3807           Перебор — for (const FBPVariableDescription& VariableDescription : LocalVariables)
3809             Если (VariableDescription.VarName == BPVariable->GetVariableName())
3811               Вызывает FBPVariableDescription::StaticStruct()->ExportText(OutputString, &VariableDescription, &VariableDescription, nullptr, 0, nullptr, false)
3812               Записывает в OutputString значение VAR_PREFIX + OutputString
3813               Выходит из ближайшего цикла или switch — break;
3819     Иначе
3819       Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3821         Если (!Blueprint->ExportGraphToText(GraphAction->EdGraph, OutputString))
3823           Объявляет — FBPGraphClipboardData FuncData(GraphAction->EdGraph);
3824           Вызывает FBPGraphClipboardData::StaticStruct()->ExportText(OutputString, &FuncData, &FuncData, nullptr, 0, nullptr, false)
3825           Записывает в OutputString значение GRAPH_PREFIX + OutputString
3829 Если (!OutputString.IsEmpty())
3831   Вызывает FPlatformApplicationMisc::ClipboardCopy(OutputString.GetCharArray().GetData())
```

<a id="sym-1045580"></a>

## SMyBlueprint::CanCopy

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3835 · function

```
bool SMyBlueprint::CanCopy() const
```

AST · строки 3835–3875

```
3837 Если (FEdGraphSchemaAction_K2Var* VarAction = SelectionAsVar())
3839   Возвращает FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, VarAction->GetVariableName()) != INDEX_NONE
3841 Иначе
3841   Если (FEdGraphSchemaAction_K2LocalVar* LocalVarAction = SelectionAsLocalVar())
3843     Возвращает FBlueprintEditorUtils::FindLocalVariable(Blueprint, Cast<UStruct>(LocalVarAction->GetVariableScope()), LocalVarAction->GetVariableName()) != nullptr
3845   Иначе
3845     Если (FEdGraphSchemaAction_BlueprintVariableBase* BPVariable = SelectionAsBlueprintVariable())
3847       Если (const UEdGraph* FocusedGraph = Cast<UEdGraph>(BPVariable->GetVariableScope()))
3849         Если (const UEdGraphSchema* Schema = FocusedGraph->GetSchema())
3851           Объявляет — TArray<FBPVariableDescription> LocalVariables;
3852           Вызывает Schema->GetLocalVariables(FocusedGraph, LocalVariables)
3854           Перебор — for (const FBPVariableDescription& VariableDescription : LocalVariables)
3856             Если (VariableDescription.VarName == BPVariable->GetVariableName())
3858               Возвращает true
3863       Возвращает false
3865     Иначе
3865       Если (FEdGraphSchemaAction_K2Graph* GraphAction = SelectionAsGraph())
3867         Если (GraphAction->GraphType == EEdGraphSchemaAction_K2Graph::Function || GraphAction->GraphType == EEdGraphSchemaAction_K2Graph::Macro)
3870           Возвращает true
3874 Возвращает false
```

<a id="sym-1045581"></a>

## SMyBlueprint::OnCut

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3877 · function

```
void SMyBlueprint::OnCut()
```

AST · строки 3877–3881

```
3879 Вызывает OnCopy()
3880 Вызывает OnDeleteEntry()
```

<a id="sym-1045582"></a>

## SMyBlueprint::CanCut

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3883 · function

```
bool SMyBlueprint::CanCut() const
```

AST · строки 3883–3886

```
3885 Возвращает CanCopy() && CanDeleteEntry()
```

<a id="sym-1045583"></a>

## SMyBlueprint::OnPasteGeneric

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3888 · function

```
void SMyBlueprint::OnPasteGeneric()
```

AST · строки 3888–3907

```
3891 Если (CanPasteVariable())
3893   Вызывает OnPasteVariable()
3895 Иначе
3895   Если (CanPasteLocalVariable())
3897     Вызывает OnPasteLocalVariable()
3899   Иначе
3899     Если (CanPasteFunction())
3901       Вызывает OnPasteFunction()
3903     Иначе
3903       Если (CanPasteMacro())
3905         Вызывает OnPasteMacro()
```

<a id="sym-1045584"></a>

## SMyBlueprint::CanPasteGeneric

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3909 · function

```
bool SMyBlueprint::CanPasteGeneric()
```

AST · строки 3909–3912

```
3911 Возвращает CanPasteVariable() || CanPasteLocalVariable() || CanPasteFunction() || CanPasteMacro()
```

<a id="sym-1045585"></a>

## SMyBlueprint::OnPasteVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3914 · function

```
void SMyBlueprint::OnPasteVariable()
```

AST · строки 3914–3946

```
3916 Объявляет — FString ClipboardText;
3917 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
3918 Если (!ensure(ClipboardText.StartsWith(VAR_PREFIX, ESearchCase::CaseSensitive)))
3920   Завершает вызов без значения
3923 Объявляет — FBPVariableDescription Description;
3924 Объявляет — FStringOutputDevice Errors;
3925 Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(VAR_PREFIX);
3926 Вызывает FBPVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, PPF_None, &Errors, FBPVariableDescription::StaticStruct()->GetName())
3927 Если (Errors.IsEmpty())
3929   Объявляет — FBPVariableDescription NewVar = FBlueprintEditorUtils::DuplicateVariableDescription(Blueprint, Description);
3930   Если (NewVar.VarGuid.IsValid())
3932     Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("PasteVariable", "Paste Variable: {0}"), FText::FromName(NewVar.VarName)));
3933     Вызывает Blueprint->Modify()
3935     Записывает в NewVar.Category значение GetPasteCategory()
3937     Вызывает Blueprint->NewVariables.Add(NewVar)
3940     Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(Blueprint, NewVar.VarName)
3941     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
3943     Вызывает SelectItemByName(NewVar.VarName)
```

<a id="sym-1045586"></a>

## SMyBlueprint::OnPasteLocalVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 3948 · function

```
void SMyBlueprint::OnPasteLocalVariable()
```

AST · строки 3948–3999

```
3950 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
3951 Если (PinnedEditor.IsValid())
3953   Объявляет — UEdGraph* FocusedGraph = PinnedEditor->GetFocusedGraph();
3954   Если (FocusedGraph)
3956     Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntry;
3957     Вызывает FocusedGraph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntry)
3959     Объявляет — FString ClipboardText;
3960     Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
3961     Если (!ensure(ClipboardText.StartsWith(VAR_PREFIX, ESearchCase::CaseSensitive)))
3963       Завершает вызов без значения
3966     Объявляет — FBPVariableDescription Description;
3967     Объявляет — FStringOutputDevice Errors;
3968     Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(VAR_PREFIX);
3969     Вызывает FBPVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, 0, &Errors, FBPVariableDescription::StaticStruct()->GetName())
3970     Если (Errors.IsEmpty())
3972       Объявляет — FBPVariableDescription NewVar = FBlueprintEditorUtils::DuplicateVariableDescription(Blueprint, Description);
3973       Если (NewVar.VarGuid.IsValid())
3975         Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("PasteLocalVariable", "Paste Local Variable: {0}"), FText::FromName(NewVar.VarName)));
3977         Записывает в NewVar.Category значение GetPasteCategory()
3978         Вызывает NewVar.RemoveMetaData(FBlueprintMetadata::MD_Private)
3980         Если (FunctionEntry.Num() == 1)
3982           Вызывает FunctionEntry[0]->Modify()
3983           Вызывает FunctionEntry[0]->LocalVariables.Add(NewVar)
3985         Иначе
3987           Вызывает BlueprintEditorPtr.Pin()->OnPasteNewLocalVariable(NewVar)
3991         Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(Blueprint, NewVar.VarName)
3992         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
3994         Вызывает SelectItemByName(NewVar.VarName)
```

<a id="sym-1045587"></a>

## SMyBlueprint::CanPasteVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4001 · function

```
bool SMyBlueprint::CanPasteVariable() const
```

AST · строки 4001–4022

```
4003 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
4004 Если (PinnedEditor.IsValid() && !PinnedEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewVariable))
4006   Возвращает false
4009 Объявляет — FString ClipboardText;
4010 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4011 Если (ClipboardText.StartsWith(VAR_PREFIX, ESearchCase::CaseSensitive))
4013   Объявляет — FBPVariableDescription Description;
4014   Объявляет — FStringOutputDevice Errors;
4015   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(VAR_PREFIX);
4016   Вызывает FBPVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, 0, &Errors, FBPVariableDescription::StaticStruct()->GetName())
4018   Возвращает Errors.IsEmpty()
4021 Возвращает false
```

<a id="sym-1045588"></a>

## SMyBlueprint::CanPasteLocalVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4024 · function

```
bool SMyBlueprint::CanPasteLocalVariable() const
```

AST · строки 4024–4045

```
4026 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
4027 Если (PinnedEditor.IsValid() && !PinnedEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewLocalVariable))
4029   Возвращает false
4032 Объявляет — FString ClipboardText;
4033 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4034 Если (ClipboardText.StartsWith(VAR_PREFIX, ESearchCase::CaseSensitive))
4036   Объявляет — FBPVariableDescription Description;
4037   Объявляет — FStringOutputDevice Errors;
4038   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(VAR_PREFIX);
4039   Вызывает FBPVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, 0, &Errors, FBPVariableDescription::StaticStruct()->GetName())
4041   Возвращает Errors.IsEmpty()
4044 Возвращает false
```

<a id="sym-1045589"></a>

## SMyBlueprint::OnPasteFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4047 · function

```
void SMyBlueprint::OnPasteFunction()
```

AST · строки 4047–4089

```
4049 Объявляет — FString ClipboardText;
4050 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4052 Если (Blueprint->TryImportGraphFromText(ClipboardText))
4054   Завершает вызов без значения
4057 Если (!ensure(ClipboardText.StartsWith(GRAPH_PREFIX, ESearchCase::CaseSensitive)))
4059   Завершает вызов без значения
4062 Объявляет — FBPGraphClipboardData FuncData;
4063 Объявляет — FStringOutputDevice Errors;
4064 Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(GRAPH_PREFIX);
4065 Вызывает FBPGraphClipboardData::StaticStruct()->ImportText(Import, &FuncData, nullptr, 0, &Errors, FBPGraphClipboardData::StaticStruct()->GetName())
4066 Если (Errors.IsEmpty() && FuncData.IsValid())
4068   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteFunction", "Paste Function"));
4070   Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
4071   Если (PinnedEditor.IsValid())
4073     Вызывает Blueprint->Modify()
4074     Объявляет — UEdGraph* Graph = FuncData.CreateAndPopulateGraph(Blueprint, FuncData.GetOriginalBlueprint(), PinnedEditor.Get(), GetPasteCategory());
4076     Если (Graph)
4078       Вызывает PinnedEditor->OpenDocument(Graph, FDocumentTracker::OpenNewDocument)
4079       Вызывает SelectItemByName(Graph->GetFName())
4080       Вызывает Refresh()
4081       Вызывает OnRequestRenameOnActionNode()
4083     Иначе
4085       Вызывает Transaction.Cancel()
```

<a id="sym-1045590"></a>

## SMyBlueprint::CanPasteFunction

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4091 · function

```
bool SMyBlueprint::CanPasteFunction() const
```

AST · строки 4091–4118

```
4093 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
4094 Если (PinnedEditor.IsValid() && !PinnedEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewFunctionGraph))
4096   Возвращает false
4099 Объявляет — FString ClipboardText;
4100 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4102 Если (Blueprint->CanImportGraphFromText(ClipboardText))
4104   Возвращает true
4107 Если (ClipboardText.StartsWith(GRAPH_PREFIX, ESearchCase::CaseSensitive))
4109   Объявляет — FBPGraphClipboardData FuncData;
4110   Объявляет — FStringOutputDevice Errors;
4111   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(GRAPH_PREFIX);
4112   Вызывает FBPGraphClipboardData::StaticStruct()->ImportText(Import, &FuncData, nullptr, 0, &Errors, FBPGraphClipboardData::StaticStruct()->GetName())
4114   Возвращает Errors.IsEmpty() && FuncData.IsFunction()
4117 Возвращает false
```

<a id="sym-1045591"></a>

## SMyBlueprint::OnPasteMacro

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4120 · function

```
void SMyBlueprint::OnPasteMacro()
```

AST · строки 4120–4155

```
4122 Объявляет — FString ClipboardText;
4123 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4124 Если (!ensure(ClipboardText.StartsWith(GRAPH_PREFIX, ESearchCase::CaseSensitive)))
4126   Завершает вызов без значения
4129 Объявляет — FBPGraphClipboardData FuncData;
4130 Объявляет — FStringOutputDevice Errors;
4131 Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(GRAPH_PREFIX);
4132 Вызывает FBPGraphClipboardData::StaticStruct()->ImportText(Import, &FuncData, nullptr, 0, &Errors, FBPGraphClipboardData::StaticStruct()->GetName())
4133 Если (Errors.IsEmpty() && FuncData.IsValid())
4135   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteMacro", "Paste Macro"));
4137   Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
4138   Если (PinnedEditor.IsValid())
4140     Вызывает Blueprint->Modify()
4141     Объявляет — UEdGraph* Graph = FuncData.CreateAndPopulateGraph(Blueprint, FuncData.GetOriginalBlueprint(), PinnedEditor.Get(), GetPasteCategory());
4143     Если (Graph)
4145       Вызывает PinnedEditor->OpenDocument(Graph, FDocumentTracker::OpenNewDocument)
4146       Вызывает SelectItemByName(Graph->GetFName())
4147       Вызывает OnRequestRenameOnActionNode()
4149     Иначе
4151       Вызывает Transaction.Cancel()
```

<a id="sym-1045592"></a>

## SMyBlueprint::CanPasteMacro

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4157 · function

```
bool SMyBlueprint::CanPasteMacro() const
```

AST · строки 4157–4178

```
4159 Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditorPtr.Pin();
4160 Если (PinnedEditor.IsValid() && !PinnedEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewMacroGraph))
4162   Возвращает false
4165 Объявляет — FString ClipboardText;
4166 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4167 Если (ClipboardText.StartsWith(GRAPH_PREFIX, ESearchCase::CaseSensitive))
4169   Объявляет — FBPGraphClipboardData MacroData;
4170   Объявляет — FStringOutputDevice Errors;
4171   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(GRAPH_PREFIX);
4172   Вызывает FBPGraphClipboardData::StaticStruct()->ImportText(Import, &MacroData, nullptr, 0, &Errors, FBPGraphClipboardData::StaticStruct()->GetName())
4174   Возвращает Errors.IsEmpty() && MacroData.IsMacro()
4177 Возвращает false
```

<a id="sym-1045593"></a>

## SMyBlueprint::GetPasteCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4180 · function

```
FText SMyBlueprint::GetPasteCategory() const
```

AST · строки 4180–4192

```
4182 Если (SelectionIsCategory() && GraphActionMenu.IsValid())
4184   Объявляет — FString CategoryName = GraphActionMenu->GetSelectedCategoryName();
4185   Если (!CategoryName.IsEmpty())
4187     Возвращает FText::FromString(GraphActionMenu->GetSelectedCategoryName())
4191 Возвращает UEdGraphSchema_K2::VR_DefaultCategory
```

<a id="sym-1045594"></a>

## SMyBlueprint::OnResetItemFilter

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4194 · function

```
void SMyBlueprint::OnResetItemFilter()
```

AST · строки 4194–4197

```
4196 Вызывает FilterBox->SetText(FText::GetEmpty())
```

<a id="sym-1045595"></a>

## SMyBlueprint::EnsureLastPinTypeValid

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4199 · function

```
void SMyBlueprint::EnsureLastPinTypeValid()
```

AST · строки 4199–4211

```
4201 Записывает в LastPinType.bIsWeakPointer значение false
4202 Записывает в LastFunctionPinType.bIsWeakPointer значение false
4204 Объявляет — const bool bLastPinTypeValid = (UEdGraphSchema_K2::PC_Struct != LastPinType.PinCategory) || LastPinType.PinSubCategoryObject.IsValid();
4205 Объявляет — const bool bLastFunctionPinTypeValid = (UEdGraphSchema_K2::PC_Struct != LastFunctionPinType.PinCategory) || LastFunctionPinType.PinSubCategoryObject.IsValid();
4206 Объявляет — const bool bConstType = LastPinType.bIsConst || LastFunctionPinType.bIsConst;
4207 Если (!bLastPinTypeValid || !bLastFunctionPinTypeValid || bConstType)
4209   Вызывает ResetLastPinType()
```

<a id="sym-1045596"></a>

## SMyBlueprint::ResetLastPinType

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4213 · function

```
void SMyBlueprint::ResetLastPinType()
```

AST · строки 4213–4218

```
4215 Вызывает LastPinType.ResetToDefaults()
4216 Записывает в LastPinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
4217 Записывает в LastFunctionPinType значение LastPinType
```

<a id="sym-1045597"></a>

## SMyBlueprint::UpdateNodeCreation

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4220 · function

```
void SMyBlueprint::UpdateNodeCreation()
```

AST · строки 4220–4226

```
4222 Если ( BlueprintEditorPtr.IsValid() )
4224   Вызывает BlueprintEditorPtr.Pin()->UpdateNodeCreationStats( ENodeCreateAction::MyBlueprintDragPlacement )
```

<a id="sym-1045598"></a>

## SMyBlueprint::OnAddNewLocalVariable

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4228 · function

```
FReply SMyBlueprint::OnAddNewLocalVariable()
```

AST · строки 4228–4236

```
4230 Если ( BlueprintEditorPtr.IsValid() )
4232   Вызывает BlueprintEditorPtr.Pin()->OnAddNewLocalVariable()
4235 Возвращает FReply::Handled()
```

<a id="sym-1045599"></a>

## SMyBlueprint::OnFilterTextChanged

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4238 · function

```
void SMyBlueprint::OnFilterTextChanged(const FText & InFilterText)
```

Передаёт управление GraphActionMenu->GenerateFilteredItems с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 4238–4241

```
4240 Вызывает GraphActionMenu->GenerateFilteredItems(false)
```

<a id="sym-1045600"></a>

## SMyBlueprint::GetFilterText

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4243 · function

```
FText SMyBlueprint::GetFilterText() const
```

Возвращает результат FilterBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4243–4246

```
4245 Возвращает FilterBox->GetText()
```

<a id="sym-1045601"></a>

## SMyBlueprint::OnRequestRenameOnActionNode

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4248 · function

```
void SMyBlueprint::OnRequestRenameOnActionNode()
```

Передаёт управление GraphActionMenu->OnRequestRenameOnActionNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4248–4252

```
4251 Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
```

<a id="sym-1045602"></a>

## SMyBlueprint::CanRequestRenameOnActionNode

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4254 · function

```
bool SMyBlueprint::CanRequestRenameOnActionNode() const
```

AST · строки 4254–4265

```
4256 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
4257 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
4260 Если (SelectedActions.Num() || SelectionIsCategory())
4262   Возвращает GraphActionMenu->CanRequestRenameOnActionNode()
4264 Возвращает false
```

<a id="sym-1045603"></a>

## SMyBlueprint::SelectItemByName

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4267 · function

```
void SMyBlueprint::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo,int32 SectionId,bool bIsCategory)
```

AST · строки 4267–4287

```
4270 Если (ItemName == NAME_None)
4272   Вызывает ClearGraphActionMenuSelection()
4274 Иначе
4277   Объявляет — const bool bSucceededAtSelecting = GraphActionMenu->SelectItemByName(ItemName, SelectInfo, SectionId, bIsCategory);
4278   Если (!bSucceededAtSelecting)
4283     Вызывает OnResetItemFilter()
4284     Вызывает GraphActionMenu->SelectItemByName(ItemName, SelectInfo, SectionId, bIsCategory)
```

<a id="sym-1045604"></a>

## SMyBlueprint::ClearGraphActionMenuSelection

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4289 · function

```
void SMyBlueprint::ClearGraphActionMenuSelection()
```

Передаёт управление GraphActionMenu->SelectItemByName с аргументами NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 4289–4292

```
4291 Вызывает GraphActionMenu->SelectItemByName(NAME_None)
```

<a id="sym-1045605"></a>

## SMyBlueprint::ExpandCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4294 · function

```
void SMyBlueprint::ExpandCategory(const FText & CategoryName)
```

Передаёт управление GraphActionMenu->ExpandCategory с аргументами CategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 4294–4297

```
4296 Вызывает GraphActionMenu->ExpandCategory(CategoryName)
```

<a id="sym-1045606"></a>

## SMyBlueprint::MoveCategoryBeforeCategory

Source/Editor/Kismet/Private/SMyBlueprint.cpp, строка 4299 · function

```
bool SMyBlueprint::MoveCategoryBeforeCategory(const FText & InCategoryToMove,const FText & InTargetCategory)
```

AST · строки 4299–4336

```
4301 Объявляет — bool bResult = false;
4303 Объявляет — FString CategoryToMoveString = InCategoryToMove.ToString();
4304 Объявляет — FString TargetCategoryString = InTargetCategory.ToString();
4305 Если (UBlueprint* BlueprintObj = BlueprintEditorPtr.Pin()->GetBlueprintObj())
4307   Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderCategories", "Reorder Categories"));
4308   Вызывает BlueprintObj->Modify()
4311   Объявляет — int32 RootCategoryDelim = CategoryToMoveString.Find(TEXT("|"), ESearchCase::CaseSensitive);
4312   Объявляет — FName CategoryToMove = RootCategoryDelim == INDEX_NONE ? *CategoryToMoveString : *CategoryToMoveString.Left(RootCategoryDelim);
4313   Записывает в RootCategoryDelim значение TargetCategoryString.Find(TEXT("|"), ESearchCase::CaseSensitive)
4314   Объявляет — FName TargetCategory = RootCategoryDelim == INDEX_NONE ? *TargetCategoryString : *TargetCategoryString.Left(RootCategoryDelim);
4316   Объявляет — TArray<FName>& CategorySort = BlueprintObj->CategorySorting;
4319   Объявляет — const int32 RemovalIndex = CategorySort.Find(CategoryToMove);
4320   Если (RemovalIndex != INDEX_NONE)
4322     Вызывает CategorySort.RemoveAt(RemovalIndex)
4326   Объявляет — const int32 InsertIndex = CategorySort.Find(TargetCategory);
4327   Если (InsertIndex != INDEX_NONE)
4329     Вызывает CategorySort.Insert(CategoryToMove, InsertIndex)
4330     Вызывает Refresh()
4331     Записывает в bResult значение true
4335 Возвращает bResult
```

<a id="sym-1045607"></a>

## SPinValueInspector_ConstrainedBox::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 43 · function

```
SPinValueInspector_ConstrainedBox::SLATE_BEGIN_ARGS(SPinValueInspector_ConstrainedBox)
```

AST · строки 43–48

```
44 Инициализирует — : _MinWidth() , _MaxWidth() , _MinHeight() , _MaxHeight()
48 Пустое тело функции.
```

<a id="sym-1045608"></a>

## SPinValueInspector_ConstrainedBox::SLATE_DEFAULT_SLOT

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 49 · function

```
SPinValueInspector_ConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 49–68

```
59 Записывает в MinWidth значение InArgs._MinWidth
60 Записывает в MaxWidth значение InArgs._MaxWidth
61 Записывает в MinHeight значение InArgs._MinHeight
62 Записывает в MaxHeight значение InArgs._MaxHeight
64 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1045609"></a>

## SPinValueInspector_ConstrainedBox::ComputeDesiredSize

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 70 · function

```
FVector2D SPinValueInspector_ConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 70–114

```
72 Объявляет — const float MinWidthVal = MinWidth.Get().Get(0.0f);
73 Объявляет — const float MaxWidthVal = MaxWidth.Get().Get(0.0f);
74 Объявляет — const float MinHeightVal = MinHeight.Get().Get(0.0f);
75 Объявляет — const float MaxHeightVal = MaxHeight.Get().Get(0.0f);
77 Если (MinWidthVal == 0.0f && MaxWidthVal == 0.0f && MinHeightVal == 0.0f && MaxHeightVal == 0.0f)
79   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
82 Объявляет — FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
84 Если (MinWidthVal != 0.0f || MaxWidthVal != 0.0f)
86   Записывает в ChildSize.X значение FMath::Max(MinWidthVal, ChildSize.X)
87   Если (MaxWidthVal > MinWidthVal)
89     Записывает в ChildSize.X значение FMath::Min(MaxWidthVal, ChildSize.X)
92 Если (CachedXSize.IsSet() && ChildSize.X < *CachedXSize)
94   Записывает в ChildSize.X значение *CachedXSize
97 Если (MinHeightVal != 0.0f || MaxHeightVal != 0.0f)
99   Записывает в ChildSize.Y значение FMath::Max(MinHeightVal, ChildSize.Y)
100   Если (MaxHeightVal > MinHeightVal)
102     Записывает в ChildSize.Y значение FMath::Min(MaxHeightVal, ChildSize.Y)
106 Если ((!CachedXSize.IsSet() && ChildSize.X != 0.0f) || (CachedXSize.IsSet() && ChildSize.X > *CachedXSize))
109   Вызывает CachedXSize.Reset()
110   Вызывает CachedXSize.Emplace(ChildSize.X)
113 Возвращает ChildSize
```

<a id="sym-1045610"></a>

## SPinValueInspector_ConstrainedBox::RequestResize

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 116 · function

```
void SPinValueInspector_ConstrainedBox::RequestResize()
```

Передаёт управление CachedXSize.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает CachedXSize.Reset()
```

<a id="sym-1045611"></a>

## SPinValueInspector::Construct

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 131 · function

```
void SPinValueInspector::Construct(const FArguments & InArgs)
```

AST · строки 131–163

```
133 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .Visibility(this, &SPinValueInspector::GetSearchFilterVisibility) .OnTextChanged(this, &SPinValueInspector::OnSearchTextChanged) ] +SVerticalBox::Slot() [ SAssignNew(ConstrainedBox, SPinValueInspector_ConstrainedBox) .MinWidth(300.0f) .MaxWidth(800.0f) .MaxHeight(300.0f) [ SAssignNew(TreeViewWidget, SKismetDebugTreeView) //.OnContextMenuOpening .OnExpansionChanged(this, &SPinValueInspector::OnExpansionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(SKismetDebugTreeView::ColumnId_Name) + SHeaderRow::Column(SKismetDebugTreeView::ColumnId_Value) ) ] ] ]
```

<a id="sym-1045612"></a>

## SPinValueInspector::ShouldShowSearchFilter

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 165 · function

```
bool SPinValueInspector::ShouldShowSearchFilter() const
```

AST · строки 165–177

```
168 Перебор — for (const FDebugTreeItemPtr& RootNode : TreeViewWidget->GetRootTreeItems())
170   Если (RootNode->HasChildren())
172     Возвращает true
176 Возвращает false
```

<a id="sym-1045613"></a>

## SPinValueInspector::GetSearchFilterVisibility

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 179 · function

```
EVisibility SPinValueInspector::GetSearchFilterVisibility() const
```

AST · строки 179–182

```
181 Возвращает ShouldShowSearchFilter() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045614"></a>

## SPinValueInspector::OnSearchTextChanged

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 184 · function

```
void SPinValueInspector::OnSearchTextChanged(const FText & InSearchText)
```

AST · строки 184–188

```
186 Вызывает TreeViewWidget->ClearExpandedItems()
187 Вызывает TreeViewWidget->SetSearchText(InSearchText)
```

<a id="sym-1045615"></a>

## SPinValueInspector::OnExpansionChanged

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 190 · function

```
void SPinValueInspector::OnExpansionChanged(FDebugTreeItemPtr InItem,bool bItemIsExpanded)
```

Передаёт управление ConstrainedBox->RequestResize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает ConstrainedBox->RequestResize()
```

<a id="sym-1045616"></a>

## SPinValueInspector::AddTreeItemUnique

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 195 · function

```
void SPinValueInspector::AddTreeItemUnique(const FDebugTreeItemPtr & Item)
```

Передаёт управление TreeViewWidget->AddTreeItemUnique с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает TreeViewWidget->AddTreeItemUnique(Item)
```

<a id="sym-1045617"></a>

## SPinValueInspector::PopulateTreeView

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 200 · function

```
void SPinValueInspector::PopulateTreeView()
```

AST · строки 200–234

```
203 Объявляет — const UEdGraphPin* GraphPin = PinRef.Get();
204 Если (!GraphPin)
206   Завершает вызов без значения
209 Объявляет — const UEdGraphNode* GraphNode = GraphPin->GetOwningNodeUnchecked();
210 Если (!GraphNode)
212   Вызывает TreeViewWidget->AddTreeItemUnique(SKismetDebugTreeView::MakeMessageItem(LOCTEXT("InvalidNode", "Owning Node Not Found").ToString()))
213   Завершает вызов без значения
216 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode);
217 Если (!Blueprint)
219   Вызывает TreeViewWidget->AddTreeItemUnique(SKismetDebugTreeView::MakeMessageItem(LOCTEXT("InvalidBlueprint", "Owning Blueprint Not Found").ToString()))
220   Завершает вызов без значения
223 Если (GraphPin->Direction == EGPD_Input)
225   Перебор — for (const UEdGraphPin* Pin : GraphPin->LinkedTo)
227     Вызывает AddPinToTreeView(Pin, Blueprint)
230 Иначе
232   Вызывает AddPinToTreeView(GraphPin, Blueprint)
```

<a id="sym-1045618"></a>

## SPinValueInspector::AddPinToTreeView

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 236 · function

```
void SPinValueInspector::AddPinToTreeView(const UEdGraphPin * Pin,UBlueprint * Blueprint)
```

AST · строки 236–265

```
238 Объявляет — TSharedPtr<FPropertyInstanceInfo> DebugInfo;
239 Объявляет — const FKismetDebugUtilities::EWatchTextResult WatchStatus = FKismetDebugUtilities::GetDebugInfo(DebugInfo, Blueprint, Blueprint->GetObjectBeingDebugged(), Pin);
240 Если (WatchStatus != FKismetDebugUtilities::EWTR_Valid)
242   Выбор ветви — switch (WatchStatus)
244     Ветка FKismetDebugUtilities::EWTR_NotInScope
245       Вызывает TreeViewWidget->AddTreeItemUnique(SKismetDebugTreeView::MakeMessageItem(LOCTEXT("NotInScope", "Not in scope").ToString()))
246       Выходит из ближайшего цикла или switch — break;
248     Ветка FKismetDebugUtilities::EWTR_NoProperty
249       Вызывает TreeViewWidget->AddTreeItemUnique(SKismetDebugTreeView::MakeMessageItem(LOCTEXT("UnknownProperty", "No debug data").ToString()))
250       Выходит из ближайшего цикла или switch — break;
252     Ветка default
253     Ветка FKismetDebugUtilities::EWTR_NoDebugObject
254       Вызывает TreeViewWidget->AddTreeItemUnique(SKismetDebugTreeView::MakeMessageItem(LOCTEXT("NoDebugObject", "No debug object").ToString()))
255       Выходит из ближайшего цикла или switch — break;
258   Завершает вызов без значения
261 Если (ensureMsgf(DebugInfo.IsValid(), TEXT("GetDebugInfo returned EWTR_Valid, but DebugInfo wasn't valid")))
263   Вызывает TreeViewWidget->AddTreeItemUnique(SKismetDebugTreeView::MakeWatchLineItem(Pin, Blueprint->GetObjectBeingDebugged()))
```

<a id="sym-1045619"></a>

## SPinValueInspector::RequestUpdateFilteredItems

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 267 · function

```
void SPinValueInspector::RequestUpdateFilteredItems()
```

Передаёт управление TreeViewWidget->RequestUpdateFilteredItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает TreeViewWidget->RequestUpdateFilteredItems()
```

<a id="sym-1045620"></a>

## SPinValueInspector::GetPinRef

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 272 · function

```
const FEdGraphPinReference & SPinValueInspector::GetPinRef() const
```

Границы Ctags · строки 272–275

```
274 Возвращает PinRef
```

<a id="sym-1045621"></a>

## SPinValueInspector::SetPinRef

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 277 · function

```
void SPinValueInspector::SetPinRef(const FEdGraphPinReference & InPinRef)
```

AST · строки 277–283

```
279 Вызывает TreeViewWidget->ClearTreeItems()
280 Записывает в PinRef значение InPinRef
281 Вызывает PopulateTreeView()
282 Вызывает ConstrainedBox->RequestResize()
```

<a id="sym-1045622"></a>

## FPinValueInspectorTooltip::SummonTooltip

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 285 · function

```
TWeakPtr<FPinValueInspectorTooltip> FPinValueInspectorTooltip::SummonTooltip(FEdGraphPinReference InPinRef,TSharedPtr<SPinValueInspector> InContentWidgetOverride)
```

AST · строки 285–318

```
287 Если (!FSlateApplication::Get().GetVisibleMenuWindow().Get())
289   Если (ensureMsgf(InPinRef.Get(), TEXT("SPinValueInspector::SummonTooltip was called with an invalid Pin")))
291     Если (!TooltipWindow.IsValid())
293       Вызывает CreatePinValueTooltipWindow()
295     Иначе
295       Если (Instance.IsValid())
297         Вызывает Instance->DismissTooltip()
300     Записывает в Instance значение MakeShared<FPinValueInspectorTooltip>()
301     Если (TooltipWidget.IsValid() && InContentWidgetOverride)
303       Вызывает TooltipWidget->SetContentWidget(InContentWidgetOverride->AsShared())
304       Вызывает InContentWidgetOverride->SetPinRef(InPinRef)
305       Вызывает ValueInspectorWidget->SetPinRef({ })
307     Иначе
309       Вызывает ValueInspectorWidget->SetPinRef(InPinRef)
312     Вызывает TooltipWindow->ShowWindow()
313     Возвращает Instance
317 Возвращает nullptr
```

<a id="sym-1045623"></a>

## FPinValueInspectorTooltip::ShutdownTooltip

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 320 · function

```
void FPinValueInspectorTooltip::ShutdownTooltip()
```

AST · строки 320–325

```
322 Вызывает TooltipWindow.Reset()
323 Вызывает TooltipWidget.Reset()
324 Вызывает ValueInspectorWidget.Reset()
```

<a id="sym-1045624"></a>

## FPinValueInspectorTooltip::MoveTooltip

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 327 · function

```
void FPinValueInspectorTooltip::MoveTooltip(const UE::Slate::FDeprecateVector2DParameter & InNewLocation)
```

AST · строки 327–333

```
329 Если (ensureMsgf(TooltipWindow.IsValid(), TEXT("SPinValueInspector::MoveTooltip was called before any tooltip was created")))
331   Вызывает TooltipWindow->MoveWindowTo(InNewLocation)
```

<a id="sym-1045625"></a>

## FPinValueInspectorTooltip::TryDismissTooltip

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 335 · function

```
void FPinValueInspectorTooltip::TryDismissTooltip(bool bForceDismiss)
```

AST · строки 335–345

```
337 Если (Instance.IsValid() && ValueInspectorWidget.IsValid())
340   Если (!FKismetDebugUtilities::CanInspectPinValue(ValueInspectorWidget->PinRef.Get()) || TooltipCanClose() || bForceDismiss)
342     Вызывает DismissTooltip()
```

<a id="sym-1045626"></a>

## FPinValueInspectorTooltip::DismissTooltip

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 347 · function

```
void FPinValueInspectorTooltip::DismissTooltip()
```

AST · строки 347–363

```
349 Если (TooltipHostsMenu())
351   Вызывает FSlateApplication::Get().DismissAllMenus()
354 Вызывает ValueInspectorWidget->SetPinRef(FEdGraphPinReference())
356 Вызывает TooltipWindow->HideWindow()
357 Если (TooltipWidget->GetContentWidget() != ValueInspectorWidget)
359   Вызывает TooltipWidget->SetContentWidget(ValueInspectorWidget->AsShared())
362 Вызывает Instance.Reset()
```

<a id="sym-1045627"></a>

## FPinValueInspectorTooltip::CreatePinValueTooltipWindow

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 365 · function

```
void FPinValueInspectorTooltip::CreatePinValueTooltipWindow()
```

AST · строки 365–380

```
367 Записывает в TooltipWindow значение SNew(SWindow) .Type(EWindowType::Notification) // EWindowType::Tooltip disables interactivity with child widgets .CreateTitleBar(false) .IsTopmostWindow(true) .SupportsMaximize(false) .SupportsMinimize(false) .IsPopupWindow(true) .SizingRule(ESizingRule::Autosized) .ActivationPolicy(EWindowActivationPolicy::Never)
377 Вызывает FSlateApplication::Get().AddWindow(TooltipWindow.ToSharedRef())
378 Вызывает TooltipWindow->SetContent(SAssignNew(TooltipWidget, SToolTip))
379 Вызывает TooltipWidget->SetContentWidget(SAssignNew(ValueInspectorWidget, SPinValueInspector))
```

<a id="sym-1045628"></a>

## FPinValueInspectorTooltip::TooltipCanClose

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 382 · function

```
bool FPinValueInspectorTooltip::TooltipCanClose() const
```

AST · строки 382–385

```
384 Возвращает !TooltipWindow->IsHovered() && !TooltipHostsMenu()
```

<a id="sym-1045629"></a>

## FPinValueInspectorTooltip::TooltipHostsMenu

Source/Editor/Kismet/Private/SPinValueInspector.cpp, строка 387 · function

```
bool FPinValueInspectorTooltip::TooltipHostsMenu() const
```

AST · строки 387–391

```
389 Объявляет — TSharedPtr<SWindow> MenuHostWindow = FSlateApplication::Get().GetVisibleMenuWindow();
390 Возвращает MenuHostWindow.IsValid() && (MenuHostWindow == TooltipWindow)
```

<a id="sym-1045630"></a>

## FTargetCategoryReplaceReferences::FTargetCategoryReplaceReferences

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 65 · function

```
FTargetCategoryReplaceReferences::FTargetCategoryReplaceReferences(FText InCategoryTitle)
```

AST · строки 65–67

```
66 Инициализирует — : CategoryTitle(InCategoryTitle)
67 Пустое тело функции.
```

<a id="sym-1045631"></a>

## FTargetCategoryReplaceReferences::CreateWidget

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 70 · function

```
TSharedRef<SWidget> FTargetCategoryReplaceReferences::CreateWidget() const
```

AST · строки 70–75

```
72 Возвращает SNew(STextBlock) .Text(CategoryTitle)
```

<a id="sym-1045632"></a>

## FTargetCategoryReplaceReferences::GetMemberReference

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 77 · function

```
bool FTargetCategoryReplaceReferences::GetMemberReference(FMemberReference & OutVariableReference) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-1045633"></a>

## FTargetCategoryReplaceReferences::GetDisplayTitle

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 82 · function

```
FText FTargetCategoryReplaceReferences::GetDisplayTitle() const
```

AST · строки 82–85

```
84 Возвращает CategoryTitle
```

<a id="sym-1045634"></a>

## FTargetCategoryReplaceReferences::IsCategory

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 87 · function

```
bool FTargetCategoryReplaceReferences::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1045635"></a>

## FTargetVariableReplaceReferences::CreateWidget

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 99 · function

```
TSharedRef<SWidget> FTargetVariableReplaceReferences::CreateWidget() const
```

AST · строки 99–131

```
101 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SLayeredImage, GetSecondaryIcon(), GetSecondaryIconColor()) .Image(GetIcon()) .ColorAndOpacity(GetIconColor()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GetDisplayTitle()) .ToolTipText(TooltipWarning) ] // type of the variable + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(1.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(GetPinClass() ? GetPinClass()->GetDisplayNameText() : FText::GetEmpty()) .ToolTipText(TooltipWarning) .ColorAndOpacity(GetVariableTypeColor()) ]
```

<a id="sym-1045636"></a>

## FTargetVariableReplaceReferences::GetMemberReference

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 133 · function

```
bool FTargetVariableReplaceReferences::GetMemberReference(FMemberReference & OutVariableReference) const
```

AST · строки 133–137

```
135 Записывает в OutVariableReference значение VariableReference
136 Возвращает true
```

<a id="sym-1045637"></a>

## FTargetVariableReplaceReferences::GetDisplayTitle

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 139 · function

```
FText FTargetVariableReplaceReferences::GetDisplayTitle() const
```

AST · строки 139–142

```
141 Возвращает FText::FromName(VariableReference.GetMemberName())
```

<a id="sym-1045638"></a>

## FTargetVariableReplaceReferences::GetIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 144 · function

```
const struct FSlateBrush * FTargetVariableReplaceReferences::GetIcon() const
```

Возвращает результат FBlueprintEditorUtils::GetIconFromPin с аргументами PinType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType)
```

<a id="sym-1045639"></a>

## FTargetVariableReplaceReferences::GetIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 149 · function

```
FSlateColor FTargetVariableReplaceReferences::GetIconColor() const
```

AST · строки 149–153

```
151 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
152 Возвращает K2Schema->GetPinTypeColor(PinType)
```

<a id="sym-1045640"></a>

## FTargetVariableReplaceReferences::GetSecondaryIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 155 · function

```
const struct FSlateBrush * FTargetVariableReplaceReferences::GetSecondaryIcon() const
```

Возвращает результат FBlueprintEditorUtils::GetSecondaryIconFromPin с аргументами PinType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FBlueprintEditorUtils::GetSecondaryIconFromPin(PinType)
```

<a id="sym-1045641"></a>

## FTargetVariableReplaceReferences::GetSecondaryIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 160 · function

```
FSlateColor FTargetVariableReplaceReferences::GetSecondaryIconColor() const
```

AST · строки 160–164

```
162 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
163 Возвращает K2Schema->GetSecondaryPinTypeColor(PinType)
```

<a id="sym-1045642"></a>

## FTargetVariableReplaceReferences::GetPinClass

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 168 · function

```
UClass * FTargetVariableReplaceReferences::GetPinClass() const
```

AST · строки 168–175

```
170 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Object && PinType.PinSubCategoryObject != nullptr)
172   Возвращает Cast<UClass>(PinType.PinSubCategoryObject)
174 Возвращает nullptr
```

<a id="sym-1045643"></a>

## FTargetVariableReplaceReferences::GetVariableTypeColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 178 · function

```
FSlateColor FTargetVariableReplaceReferences::GetVariableTypeColor() const
```

AST · строки 178–183

```
180 Объявляет — const FSlateColor TypeColor = TooltipWarning.IsEmpty() ? FSlateColor(EStyleColor::AccentGreen) : FSlateColor(EStyleColor::AccentYellow);
181 Объявляет — const FLinearColor LinearColor = TypeColor.GetSpecifiedColor();
182 Возвращает FSlateColor(LinearColor.Desaturate(.2f))
```

<a id="sym-1045644"></a>

## SReplaceNodeReferences::Construct

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 196 · function

```
void SReplaceNodeReferences::Construct(const FArguments & InArgs,TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

AST · строки 196–407

```
198 Записывает в BlueprintEditor значение InBlueprintEditor
199 Вызывает Refresh()
200 Записывает в bFindWithinBlueprint значение false
201 Записывает в bShowReplacementsWhenFinished значение true
203 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(3.0f, 5.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FindWhat", "Find what:")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .MinDesiredWidth(150.0f) [ SAssignNew( SourceReferencesComboBox, SComboButton ) .OnGetMenuContent(this, &SReplaceNodeReferences::GetSourceMenuContent) .ContentPadding(0.0f) .ToolTipText(this, &SReplaceNodeReferences::GetSourceDisplayText) .HasDownArrow(true) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew( SLayeredImage, TAttribute<const FSlateBrush*>(this, &SReplaceNodeReferences::GetSecondarySourceReferenceIcon), TAttribute<FSlateColor>(this, &SReplaceNodeReferences::GetSecondarySourceReferenceIconColor) ) .Image(this, &SReplaceNodeReferences::GetSourceReferenceIcon) .ColorAndOpacity(this, &SReplaceNodeReferences::GetSourceReferenceIconColor) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SReplaceNodeReferences::GetSourceDisplayText) ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(3.0f, 5.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ReplaceWith", "Replace with:")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .MinDesiredWidth(150.0f) [ SAssignNew( TargetReferencesComboBox, SComboButton ) .OnGetMenuContent(this, &SReplaceNodeReferences::GetTargetMenuContent) .ContentPadding(0.0f) .ToolTipText(this, &SReplaceNodeReferences::GetTargetDisplayText) .HasDownArrow(true) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew( SLayeredImage, TAttribute<const FSlateBrush*>(this, &SReplaceNodeReferences::GetSecondaryTargetIcon), TAttribute<FSlateColor>(this, &SReplaceNodeReferences::GetSecondaryTargetIconColor) ) .Image(this, &SReplaceNodeReferences::GetTargetIcon) .ColorAndOpacity(this, &SReplaceNodeReferences::GetTargetIconColor) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SReplaceNodeReferences::GetTargetDisplayText) ] ] ] ] ] +SVerticalBox::Slot() [ SNew(SBox) .MinDesiredHeight(150.0f) [ SAssignNew(FindInBlueprints, SFindInBlueprints, InBlueprintEditor) .bIsSearchWindow(false) .bHideSearchBar(true) .bHideFindGlobalButton(true) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(3.0f, 5.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SReplaceNodeReferences::GetLocalCheckBoxState) .OnCheckStateChanged(this, &SReplaceNodeReferences::OnLocalCheckBoxChanged) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SReplaceNodeReferences::GetLocalCheckBoxLabelText) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .Text(this, &SReplaceNodeReferences::GetFindAllButtonText) .ToolTipText(this, &SReplaceNodeReferences::GetFindAndReplaceToolTipText, false) .OnClicked(this, &SReplaceNodeReferences::OnFindAll) .IsEnabled(this, &SReplaceNodeReferences::CanBeginSearch, false) ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .Text(this, &SReplaceNodeReferences::GetFindAndReplaceAllButtonText) .ToolTipText(this, &SReplaceNodeReferences::GetFindAndReplaceToolTipText, true) .OnClicked(this, &SReplaceNodeReferences::OnFindAndReplaceAll) .IsEnabled(this, &SReplaceNodeReferences::CanBeginSearch, true) ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SReplaceNodeReferences::GetShowReplacementsCheckBoxState) .OnCheckStateChanged(this, &SReplaceNodeReferences::OnShowReplacementsCheckBoxChanged) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SReplaceNodeReferences::GetShowReplacementsCheckBoxLabelText) ] ] +SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .FillWidth(1.0f) [ SNew(STextBlock) .Text(this, &SReplaceNodeReferences::GetStatusText) ] ] ]
```

<a id="sym-1045645"></a>

## SReplaceNodeReferences::Refresh

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 409 · function

```
void SReplaceNodeReferences::Refresh()
```

AST · строки 409–417

```
411 Вызывает SetSourceVariable(nullptr)
412 Вызывает PossibleTargetVariableList.Empty()
413 Вызывает PossibleSourceVariableList.Empty()
414 Записывает в TargetClass значение BlueprintEditor.Pin()->GetBlueprintObj()->SkeletonGeneratedClass
415 Вызывает GatherAllAvailableBlueprintVariables(TargetClass, true)
416 Вызывает GatherAllAvailableBlueprintVariables(TargetClass, false)
```

<a id="sym-1045646"></a>

## SReplaceNodeReferences::SetSourceVariable

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 419 · function

```
void SReplaceNodeReferences::SetSourceVariable(FProperty * InProperty)
```

AST · строки 419–454

```
421 Если (InProperty)
423   Объявляет — FEdGraphPinType OldSourcePinType = SourcePinType;
424   Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
425   Вызывает K2Schema->ConvertPropertyToPinType(InProperty, SourcePinType)
427   Записывает в SourceProperty значение InProperty
430   Если (SourcePinType != OldSourcePinType)
432     Вызывает SelectedTargetReferenceItem.Reset()
435   Вызывает PossibleTargetVariableList.Empty()
436   Вызывает GatherAllAvailableBlueprintVariables(TargetClass, true)
438   Если (AvailableTargetReferencesTreeView.IsValid())
440     Вызывает AvailableTargetReferencesTreeView->RequestTreeRefresh()
443 Иначе
445   Записывает в SourceProperty значение nullptr
446   Вызывает SelectedTargetReferenceItem.Reset()
450 Если (FindInBlueprints.IsValid())
452   Вызывает FindInBlueprints->ClearResults()
```

<a id="sym-1045647"></a>

## SReplaceNodeReferences::~SReplaceNodeReferences

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 456 · function

```
SReplaceNodeReferences::~SReplaceNodeReferences()
```

AST · строки 456–459

```
457 Пустое тело функции.
```

<a id="sym-1045648"></a>

## SReplaceNodeReferences::GetTargetMenuContent

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 461 · function

```
TSharedRef<SWidget> SReplaceNodeReferences::GetTargetMenuContent()
```

AST · строки 461–468

```
463 Возвращает SAssignNew(AvailableTargetReferencesTreeView, SReplaceReferencesTreeViewType) .TreeItemsSource( &PossibleTargetVariableList ) .OnSelectionChanged(this, &SReplaceNodeReferences::OnTargetSelectionChanged) .OnGenerateRow( this, &SReplaceNodeReferences::OnGenerateRow ) .OnGetChildren( this, &SReplaceNodeReferences::OnGetChildren )
```

<a id="sym-1045649"></a>

## SReplaceNodeReferences::GetSourceMenuContent

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 470 · function

```
TSharedRef<SWidget> SReplaceNodeReferences::GetSourceMenuContent()
```

AST · строки 470–477

```
472 Возвращает SAssignNew(AvailableSourceReferencesTreeView, SReplaceReferencesTreeViewType) .TreeItemsSource(&PossibleSourceVariableList) .OnSelectionChanged(this, &SReplaceNodeReferences::OnSourceSelectionChanged) .OnGenerateRow(this, &SReplaceNodeReferences::OnGenerateRow) .OnGetChildren(this, &SReplaceNodeReferences::OnGetChildren)
```

<a id="sym-1045650"></a>

## SReplaceNodeReferences::GatherAllAvailableBlueprintVariables

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 479 · function

```
void SReplaceNodeReferences::GatherAllAvailableBlueprintVariables(UClass * InTargetClass,bool bForTarget)
```

AST с фрагментами · строки 479–640

```
481 Если (InTargetClass == nullptr)
483   Завершает вызов без значения
486 Если (bForTarget)
488   Вызывает GatherAllAvailableBlueprintVariables(InTargetClass->GetSuperClass(), bForTarget)
491 Объявляет — TMap<FString, TSharedPtr< FTargetCategoryReplaceReferences > > CategoryMap;
493 Объявляет — UObject* PathObject = InTargetClass->ClassGeneratedBy ? InTargetClass->ClassGeneratedBy.Get() : InTargetClass;
494 Объявляет — TSharedPtr< FTargetCategoryReplaceReferences > BlueprintCategory = MakeShareable(new FTargetCategoryReplaceReferences(FText::FromString(PathObject->GetPathName())));
495 Цикл — for (TFieldIterator<FProperty> PropertyIt(InTargetClass, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
497   Объявляет — FProperty* Property = *PropertyIt;
499   Если (Property == SourceProperty)
501     Переходит к следующей итерации — continue;
503   Объявляет — FName PropName = Property->GetFName();
506   Объявляет — const bool bMulticastDelegateProp = Property->IsA(FMulticastDelegateProperty::StaticClass());
507   Объявляет — const bool bDelegateProp = (Property->IsA(FDelegateProperty::StaticClass()) || bMulticastDelegateProp);
508   Объявляет — const bool bShouldShowAsVar = (!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintVisible)) && !bDelegateProp;
509   Объявляет — const bool bShouldShowAsDelegate = !Property->HasAnyPropertyFlags(CPF_Parm) && bMulticastDelegateProp && Property->HasAnyPropertyFlags(CPF_BlueprintAssignable | CPF_BlueprintCallable);
511   Объявляет — FObjectPropertyBase* Obj = CastField<FObjectPropertyBase>(Property);
512   Если (!bShouldShowAsVar && !bShouldShowAsDelegate)
514     Переходит к следующей итерации — continue;
517   Объявляет — const FText PropertyTooltip = Property->GetToolTipText();
518   Объявляет — const FName PropertyName = Property->GetFName();
519   Объявляет — const FText PropertyDesc = FText::FromName(PropertyName);
521   Объявляет — FText CategoryName = FObjectEditorUtils::GetCategoryText(Property);
522   Объявляет — FText PropertyCategory = FObjectEditorUtils::GetCategoryText(Property);
523   Объявляет — const FString UserCategoryName = FEditorCategoryUtils::GetCategoryDisplayString( PropertyCategory.ToString() );
525   Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
526   Если (CategoryName.EqualTo(FText::FromString(PathObject->GetName())) || CategoryName.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory))
528     Записывает в CategoryName значение FText::GetEmpty()
529     Записывает в PropertyCategory значение FText::GetEmpty()
532   Если (bShouldShowAsVar)
534     Объявляет — const bool bComponentProperty = Obj && Obj->PropertyClass ? Obj->PropertyClass->IsChildOf<UActorComponent>() : false;
537     Если ( bComponentProperty && CategoryName.IsEmpty() )
539       Записывает в PropertyCategory значение LOCTEXT("Components", "Components")
542     Объявляет — TSharedPtr< FTargetCategoryReplaceReferences > CategoryReference = BlueprintCategory;
543     Если (!CategoryName.IsEmpty())
545       Объявляет — TSharedPtr< FTargetCategoryReplaceReferences >* CategoryReferencePtr = CategoryMap.Find(PropertyCategory.ToString());
546       Если (CategoryReferencePtr)
548         Записывает в CategoryReference значение *CategoryReferencePtr
550       Иначе
552         Записывает в CategoryReference значение MakeShareable(new FTargetCategoryReplaceReferences(PropertyCategory))
553         Вызывает CategoryMap.Add(PropertyCategory.ToString(), CategoryReference)
557     Объявляет — TSharedPtr< FTargetVariableReplaceReferences > VariableItem = MakeShareable(new FTargetVariableReplaceReferences);
558     Вызывает VariableItem->VariableReference.SetFromField<FProperty>(Property, true, InTargetClass)
560     Объявляет — FEdGraphPinType Type;
561     Вызывает K2Schema->ConvertPropertyToPinType(Property, VariableItem->PinType)
564     Объявляет — bool bValidInheritance = false;
565     Если (SourcePinType.PinCategory == UEdGraphSchema_K2::PC_Object && SourcePinType.PinSubCategoryObject != nullptr)
568       Объявляет — const UClass* VariableItemClass = VariableItem->GetPinClass();
569       Объявляет — const UClass* SourceClass = Cast<UClass>(SourcePinType.PinSubCategoryObject);
572       Если (VariableItemClass && SourceClass)
574         Если (VariableItemClass->IsChildOf(SourceClass) || SourceClass->IsChildOf(VariableItemClass))
576           Записывает в bValidInheritance значение true
577           Если (VariableItemClass != SourceClass)
579             Записывает в VariableItem->TooltipWarning значение FText::Format( LOCTEXT("TooltipWarning", "Warning: Replacing a reference of type '{0}' with a reference of type '{1}' may break connections"), SourceClass->GetDisplayNameText(), VariableItemClass->GetDisplayNameText() )
589     Если (!bForTarget || bValidInheritance || VariableItem->PinType == SourcePinType)
591       Вызывает CategoryReference->Children.Add(VariableItem)
594       Если (CategoryReference != BlueprintCategory && CategoryReference->Children.Num() == 1)
596         Вызывает BlueprintCategory->Children.Add(CategoryReference)
602 Объявляет — TArray<FTreeViewItem>& CurrentList = bForTarget ? PossibleTargetVariableList : PossibleSourceVariableList;
604 Если (BlueprintCategory->Children.Num())
606   Вызывает CurrentList.Add(BlueprintCategory)
608   Операция — struct FCompareCategoryTitles { FORCEINLINE bool operator()(const TSharedPtr<FTargetReplaceReferences> A, const TSharedPtr<FTargetReplaceReferences> B) const { if (A->Children.Num() > 0 && B->Children.Num() == 0) { return true; } else if (A->Children.Num() == 0 && B->Children.Num() > 0) { return false; } return A->GetDisplayTitle().CompareTo(B->GetDisplayTitle()) < 0; } }
623   Вызывает BlueprintCategory->Children.Sort(FCompareCategoryTitles())
627 Если (TargetClass == InTargetClass && CurrentList.Num() == 0)
629   Если (bForTarget)
631     Объявляет — TSharedPtr< FTargetCategoryReplaceReferences > NoneFound = MakeShared<FTargetCategoryReplaceReferences>(LOCTEXT("NoReplacements", "No viable replacements found!"));
632     Вызывает CurrentList.Add(NoneFound)
634   Иначе
636     Объявляет — TSharedPtr< FTargetCategoryReplaceReferences > NoneFound = MakeShared<FTargetCategoryReplaceReferences>(LOCTEXT("NoSources", "No replaceable variables found!"));
637     Вызывает CurrentList.Add(NoneFound)
```

<a id="sym-1045651"></a>

## SReplaceNodeReferences::GatherAllAvailableBlueprintVariables::FCompareCategoryTitles::operator ()

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 610 · function

```
bool SReplaceNodeReferences::GatherAllAvailableBlueprintVariables::FCompareCategoryTitles::operator ()(const TSharedPtr<FTargetReplaceReferences> A,const TSharedPtr<FTargetReplaceReferences> B) const
```

AST · строки 610–621

```
612 Если (A->Children.Num() > 0 && B->Children.Num() == 0)
614   Возвращает true
616 Иначе
616   Если (A->Children.Num() == 0 && B->Children.Num() > 0)
618     Возвращает false
620 Возвращает A->GetDisplayTitle().CompareTo(B->GetDisplayTitle()) < 0
```

<a id="sym-1045652"></a>

## SReplaceNodeReferences::OnGenerateRow

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 642 · function

```
TSharedRef<ITableRow> SReplaceNodeReferences::OnGenerateRow(FTreeViewItem InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 642–648

```
644 Возвращает SNew( STableRow< TSharedPtr<FFindInBlueprintsResult> >, OwnerTable ) [ InItem->CreateWidget() ]
```

<a id="sym-1045653"></a>

## SReplaceNodeReferences::OnGetChildren

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 650 · function

```
void SReplaceNodeReferences::OnGetChildren(FTreeViewItem InItem,TArray<FTreeViewItem> & OutChildren)
```

AST · строки 650–653

```
652 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-1045654"></a>

## SReplaceNodeReferences::OnFindAll

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 655 · function

```
FReply SReplaceNodeReferences::OnFindAll()
```

AST · строки 655–669

```
657 Если (bFindWithinBlueprint)
659   Вызывает OnSubmitSearchQuery(false)
661 Иначе
663   Объявляет — FFindInBlueprintCachingOptions CachingOptions;
664   Записывает в CachingOptions.MinimiumVersionRequirement значение EFiBVersion::FIB_VER_VARIABLE_REFERENCE
665   Записывает в CachingOptions.OnFinished значение FSimpleDelegate::CreateSP(this, &SReplaceNodeReferences::OnSubmitSearchQuery, false)
666   Вызывает FindInBlueprints->CacheAllBlueprints(CachingOptions)
668 Возвращает FReply::Handled()
```

<a id="sym-1045655"></a>

## SReplaceNodeReferences::OnFindAndReplaceAll

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 671 · function

```
FReply SReplaceNodeReferences::OnFindAndReplaceAll()
```

AST · строки 671–688

```
673 Если (SelectedTargetReferenceItem.IsValid())
675   Если (bFindWithinBlueprint)
677     Вызывает OnSubmitSearchQuery(true)
679   Иначе
681     Объявляет — FFindInBlueprintCachingOptions CachingOptions;
682     Записывает в CachingOptions.MinimiumVersionRequirement значение EFiBVersion::FIB_VER_VARIABLE_REFERENCE
683     Записывает в CachingOptions.OnFinished значение FSimpleDelegate::CreateSP(this, &SReplaceNodeReferences::OnSubmitSearchQuery, true)
684     Вызывает FindInBlueprints->CacheAllBlueprints(CachingOptions)
687 Возвращает FReply::Handled()
```

<a id="sym-1045656"></a>

## SReplaceNodeReferences::OnSubmitSearchQuery

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 690 · function

```
void SReplaceNodeReferences::OnSubmitSearchQuery(bool bFindAndReplace)
```

AST · строки 690–711

```
692 Если (SourceProperty != nullptr)
694   Объявляет — FString SearchTerm;
696   Объявляет — FMemberReference SourceVariableReference;
697   Вызывает SourceVariableReference.SetFromField<FProperty>(SourceProperty, true, SourceProperty->GetOwnerClass())
698   Записывает в SearchTerm значение SourceVariableReference.GetReferenceSearchString(SourceProperty->GetOwnerClass())
700   Объявляет — FOnSearchComplete OnSearchComplete;
701   Если (bFindAndReplace)
703     Записывает в OnSearchComplete значение FOnSearchComplete::CreateSP(this, &SReplaceNodeReferences::FindAllReplacementsComplete)
706   Объявляет — FStreamSearchOptions SearchOptions;
707   Записывает в SearchOptions.ImaginaryDataFilter значение ESearchQueryFilter::NodesFilter
708   Записывает в SearchOptions.MinimiumVersionRequirement значение EFiBVersion::FIB_VER_VARIABLE_REFERENCE
709   Вызывает FindInBlueprints->MakeSearchQuery(SearchTerm, bFindWithinBlueprint, SearchOptions, OnSearchComplete)
```

<a id="sym-1045657"></a>

## SReplaceNodeReferences::FindAllReplacementsComplete

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 713 · function

```
void SReplaceNodeReferences::FindAllReplacementsComplete(TArray<FImaginaryFiBDataSharedPtr> & InRawDataList)
```

AST · строки 713–769

```
715 Если (InRawDataList.Num() == 0)
717   Завершает вызов без значения
720 Если (!bFindWithinBlueprint)
722   Объявляет — SReplaceReferencesConfirmation::EDialogResponse Response = SReplaceReferencesConfirmation::CreateModal(&InRawDataList);
724   Если (Response == SReplaceReferencesConfirmation::EDialogResponse::Cancel)
726     Завершает вызов без значения
730 Если (SourceProperty != nullptr && SelectedTargetReferenceItem.IsValid())
732   Объявляет — FMemberReference SourceVariableReference;
733   Объявляет — UClass* SourcePropertyScope = SourceProperty->GetOwnerClass();
734   Вызывает SourceVariableReference.SetFromField<FProperty>(SourceProperty, SourcePropertyScope)
735   Объявляет — FMemberReference TargetVariableReference;
736   Если (SelectedTargetReferenceItem->GetMemberReference(TargetVariableReference) && SourceVariableReference.ResolveMember<FProperty>(SourcePropertyScope))
738     Объявляет — TSharedPtr<FBlueprintEditor> PinnedEditor = BlueprintEditor.Pin();
739     Если (PinnedEditor.IsValid())
741       Объявляет — UBlueprint* Blueprint = PinnedEditor->GetBlueprintObj();
742       Если (Blueprint)
744         Объявляет — const FScopedTransaction Transaction(GetTransactionTitle(TargetVariableReference));
745         Вызывает Blueprint->Modify()
748         Вызывает FReplaceNodeReferencesHelper::ReplaceReferences(SourceVariableReference, TargetVariableReference, Blueprint, InRawDataList)
750         Если (bShowReplacementsWhenFinished)
756           Объявляет — TSharedPtr<SFindInBlueprints> GlobalResults = FFindInBlueprintSearchManager::Get().GetGlobalFindResults();
757           Если (GlobalResults)
759             Объявляет — FStreamSearchOptions SearchOptions;
760             Записывает в SearchOptions.ImaginaryDataFilter значение ESearchQueryFilter::NodesFilter
761             Записывает в SearchOptions.MinimiumVersionRequirement значение EFiBVersion::FIB_VER_VARIABLE_REFERENCE
762             Вызывает GlobalResults->MakeSearchQuery(TargetVariableReference.GetReferenceSearchString(SourcePropertyScope), /*bInIsFindWithinBlueprint =*/ false, SearchOptions)
```

<a id="sym-1045658"></a>

## SReplaceNodeReferences::OnTargetSelectionChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 771 · function

```
void SReplaceNodeReferences::OnTargetSelectionChanged(FTreeViewItem Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 771–781

```
774 Если (SelectInfo == ESelectInfo::OnNavigation || (Selection.IsValid() && Selection->IsCategory()))
776   Завершает вызов без значения
779 Записывает в SelectedTargetReferenceItem значение Selection
780 Вызывает TargetReferencesComboBox->SetIsOpen(false)
```

<a id="sym-1045659"></a>

## SReplaceNodeReferences::OnSourceSelectionChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 783 · function

```
void SReplaceNodeReferences::OnSourceSelectionChanged(FTreeViewItem Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 783–798

```
786 Если (SelectInfo == ESelectInfo::OnNavigation || (Selection.IsValid() && Selection->IsCategory()))
788   Завершает вызов без значения
791 Объявляет — FMemberReference NewSource;
792 Если (Selection->GetMemberReference(NewSource))
794   Вызывает SetSourceVariable(NewSource.ResolveMember<FProperty>(TargetClass))
797 Вызывает SourceReferencesComboBox->SetIsOpen(false)
```

<a id="sym-1045660"></a>

## SReplaceNodeReferences::GetSourceDisplayText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 800 · function

```
FText SReplaceNodeReferences::GetSourceDisplayText() const
```

AST · строки 800–807

```
802 Если (SourceProperty == nullptr)
804   Возвращает LOCTEXT("UnselectedSourceReference", "Please select a source reference!")
806 Возвращает FText::FromString(SourceProperty->GetName())
```

<a id="sym-1045661"></a>

## SReplaceNodeReferences::GetSourceReferenceIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 809 · function

```
const FSlateBrush * SReplaceNodeReferences::GetSourceReferenceIcon() const
```

AST · строки 809–817

```
811 Если (SourceProperty != nullptr)
813   Возвращает FBlueprintEditorUtils::GetIconFromPin(SourcePinType)
816 Возвращает nullptr
```

<a id="sym-1045662"></a>

## SReplaceNodeReferences::GetSourceReferenceIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 819 · function

```
FSlateColor SReplaceNodeReferences::GetSourceReferenceIconColor() const
```

AST · строки 819–823

```
821 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
822 Возвращает K2Schema->GetPinTypeColor(SourcePinType)
```

<a id="sym-1045663"></a>

## SReplaceNodeReferences::GetSecondarySourceReferenceIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 825 · function

```
const FSlateBrush * SReplaceNodeReferences::GetSecondarySourceReferenceIcon() const
```

AST · строки 825–833

```
827 Если (SourceProperty != nullptr)
829   Возвращает FBlueprintEditorUtils::GetSecondaryIconFromPin(SourcePinType)
832 Возвращает nullptr
```

<a id="sym-1045664"></a>

## SReplaceNodeReferences::GetSecondarySourceReferenceIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 835 · function

```
FSlateColor SReplaceNodeReferences::GetSecondarySourceReferenceIconColor() const
```

AST · строки 835–839

```
837 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
838 Возвращает K2Schema->GetSecondaryPinTypeColor(SourcePinType)
```

<a id="sym-1045665"></a>

## SReplaceNodeReferences::GetFindAllButtonText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 841 · function

```
FText SReplaceNodeReferences::GetFindAllButtonText() const
```

AST · строки 841–854

```
843 Если (bFindWithinBlueprint)
845   Объявляет — const UBlueprint* BlueprintObj = BlueprintEditor.Pin()->GetBlueprintObj();
846   Объявляет — FFormatNamedArguments Args;
847   Вызывает Args.Add(TEXT("BP"), BlueprintObj ? FText::FromString(BlueprintObj->GetName()) : FText::FromString(TEXT("<UNKNOWN>")))
848   Возвращает FText::Format(LOCTEXT("FindLocal", "Find References in {BP}"), Args)
850 Иначе
852   Возвращает LOCTEXT("FindAll", "Find All References")
```

<a id="sym-1045666"></a>

## SReplaceNodeReferences::GetFindAndReplaceAllButtonText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 856 · function

```
FText SReplaceNodeReferences::GetFindAndReplaceAllButtonText() const
```

AST · строки 856–869

```
858 Если (bFindWithinBlueprint)
860   Объявляет — const UBlueprint* BlueprintObj = BlueprintEditor.Pin()->GetBlueprintObj();
861   Объявляет — FFormatNamedArguments Args;
862   Вызывает Args.Add(TEXT("BP"), BlueprintObj ? FText::FromString(BlueprintObj->GetName()) : FText::FromString(TEXT("<UNKNOWN>")))
863   Возвращает FText::Format(LOCTEXT("ReplaceLocal", "Find and Replace References in {BP}"), Args)
865 Иначе
867   Возвращает LOCTEXT("ReplaceAll", "Find and Replace All References")
```

<a id="sym-1045667"></a>

## SReplaceNodeReferences::GetFindAndReplaceToolTipText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 871 · function

```
FText SReplaceNodeReferences::GetFindAndReplaceToolTipText(bool bFindAndReplace) const
```

AST · строки 871–892

```
873 Если (CanBeginSearch(bFindAndReplace))
875   Возвращает FText::GetEmpty()
877 Иначе
879   Если (SourceProperty == nullptr)
881     Возвращает LOCTEXT("PickSourceVariable", "Pick a source variable from the menu!")
883   Иначе
883     Если (bFindAndReplace && !SelectedTargetReferenceItem.IsValid())
885       Возвращает LOCTEXT("PickTarget", "Pick a target variable to replace with from the menu!")
887     Иначе
889       Возвращает LOCTEXT("SearchInProgress", "A search is already in progress!")
```

<a id="sym-1045668"></a>

## SReplaceNodeReferences::CanBeginSearch

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 894 · function

```
bool SReplaceNodeReferences::CanBeginSearch(bool bFindAndReplace) const
```

AST · строки 894–904

```
896 Объявляет — bool bCanSearch = SourceProperty != nullptr && !IsSearchInProgress();
898 Если (bFindAndReplace)
900   Записывает в bCanSearch значение bCanSearch && SelectedTargetReferenceItem.IsValid()
903 Возвращает bCanSearch
```

<a id="sym-1045669"></a>

## SReplaceNodeReferences::OnLocalCheckBoxChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 906 · function

```
void SReplaceNodeReferences::OnLocalCheckBoxChanged(ECheckBoxState Checked)
```

AST · строки 906–909

```
908 Записывает в bFindWithinBlueprint значение (Checked == ECheckBoxState::Checked)
```

<a id="sym-1045670"></a>

## SReplaceNodeReferences::GetLocalCheckBoxState

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 911 · function

```
ECheckBoxState SReplaceNodeReferences::GetLocalCheckBoxState() const
```

AST · строки 911–919

```
913 Если (FindInBlueprints.IsValid())
915   Возвращает bFindWithinBlueprint ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
918 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1045671"></a>

## SReplaceNodeReferences::GetShowReplacementsCheckBoxLabelText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 921 · function

```
FText SReplaceNodeReferences::GetShowReplacementsCheckBoxLabelText() const
```

Возвращает результат LOCTEXT с аргументами "ShowReplacements", "Show Replacements when complete?". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает LOCTEXT("ShowReplacements", "Show Replacements when complete?")
```

<a id="sym-1045672"></a>

## SReplaceNodeReferences::OnShowReplacementsCheckBoxChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 926 · function

```
void SReplaceNodeReferences::OnShowReplacementsCheckBoxChanged(ECheckBoxState Checked)
```

AST · строки 926–929

```
928 Записывает в bShowReplacementsWhenFinished значение (Checked == ECheckBoxState::Checked)
```

<a id="sym-1045673"></a>

## SReplaceNodeReferences::GetShowReplacementsCheckBoxState

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 931 · function

```
ECheckBoxState SReplaceNodeReferences::GetShowReplacementsCheckBoxState() const
```

Выбирает возвращаемое выражение по условию bShowReplacementsWhenFinished. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 931–934

```
933 Возвращает bShowReplacementsWhenFinished ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045674"></a>

## SReplaceNodeReferences::GetLocalCheckBoxLabelText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 936 · function

```
FText SReplaceNodeReferences::GetLocalCheckBoxLabelText() const
```

AST · строки 936–948

```
938 Если (BlueprintEditor.IsValid())
940   Объявляет — const UBlueprint* BlueprintObj = BlueprintEditor.Pin()->GetBlueprintObj();
942   Объявляет — FFormatNamedArguments Args;
943   Вызывает Args.Add(TEXT("BlueprintClass"), BlueprintObj ? FText::FromString(BlueprintObj->GetName()) : FText::GetEmpty())
944   Возвращает FText::Format(LOCTEXT("OnlyLocal", "Only show and replace results from {BlueprintClass} class?"), Args)
947 Возвращает FText::GetEmpty()
```

<a id="sym-1045675"></a>

## SReplaceNodeReferences::GetStatusText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 950 · function

```
FText SReplaceNodeReferences::GetStatusText() const
```

AST · строки 950–965

```
952 Если (IsSearchInProgress())
954   Если (FFindInBlueprintSearchManager::Get().IsCacheInProgress())
956     Возвращает LOCTEXT("Caching", "Caching...")
958   Иначе
960     Возвращает LOCTEXT("Searching", "Searching...")
964 Возвращает FText::GetEmpty()
```

<a id="sym-1045676"></a>

## SReplaceNodeReferences::IsSearchInProgress

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 967 · function

```
bool SReplaceNodeReferences::IsSearchInProgress() const
```

AST · строки 967–971

```
969 Возвращает FindInBlueprints.IsValid() && (FindInBlueprints->IsSearchInProgress() || FFindInBlueprintSearchManager::Get().IsCacheInProgress())
```

<a id="sym-1045677"></a>

## SReplaceNodeReferences::GetTransactionTitle

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 973 · function

```
FText SReplaceNodeReferences::GetTransactionTitle(const FMemberReference & TargetReference) const
```

AST · строки 973–989

```
975 Объявляет — FText BlueprintName;
977 Если (bFindWithinBlueprint && BlueprintEditor.IsValid())
979   Объявляет — const UBlueprint* BlueprintObj = BlueprintEditor.Pin()->GetBlueprintObj();
981   Записывает в BlueprintName значение BlueprintObj ? FText::FromString(BlueprintObj->GetName()) : FText::GetEmpty()
984 Объявляет — FFormatNamedArguments Args;
985 Вызывает Args.Add(TEXT("Source"), FText::FromString(SourceProperty->GetName()))
986 Вызывает Args.Add(TEXT("Target"), FText::FromName(TargetReference.GetMemberName()))
987 Вызывает Args.Add(TEXT("Scope"), bFindWithinBlueprint ? BlueprintName : LOCTEXT("AllBlueprints", "All Blueprints"))
988 Возвращает FText::Format(LOCTEXT("FindReplaceAllTransaction", "{Source} replaced with {Target} in {Scope}"), Args)
```

<a id="sym-1045678"></a>

## SReplaceNodeReferences::GetTargetDisplayText

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 991 · function

```
FText SReplaceNodeReferences::GetTargetDisplayText() const
```

AST · строки 991–1000

```
993 Объявляет — FText ReturnText = LOCTEXT("UnselectedTargetReference", "Please select a target reference!");
995 Если (SelectedTargetReferenceItem.IsValid())
997   Записывает в ReturnText значение SelectedTargetReferenceItem->GetDisplayTitle()
999 Возвращает ReturnText
```

<a id="sym-1045679"></a>

## SReplaceNodeReferences::GetTargetIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1002 · function

```
const FSlateBrush * SReplaceNodeReferences::GetTargetIcon() const
```

AST · строки 1002–1011

```
1004 Объявляет — const FSlateBrush* ReturnBrush = nullptr;
1006 Если (SelectedTargetReferenceItem.IsValid())
1008   Записывает в ReturnBrush значение SelectedTargetReferenceItem->GetIcon()
1010 Возвращает ReturnBrush
```

<a id="sym-1045680"></a>

## SReplaceNodeReferences::GetTargetIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1013 · function

```
FSlateColor SReplaceNodeReferences::GetTargetIconColor() const
```

AST · строки 1013–1022

```
1015 Объявляет — FSlateColor ReturnColor = FLinearColor::White;
1017 Если (SelectedTargetReferenceItem.IsValid())
1019   Записывает в ReturnColor значение SelectedTargetReferenceItem->GetIconColor()
1021 Возвращает ReturnColor
```

<a id="sym-1045681"></a>

## SReplaceNodeReferences::GetSecondaryTargetIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1024 · function

```
const FSlateBrush * SReplaceNodeReferences::GetSecondaryTargetIcon() const
```

AST · строки 1024–1033

```
1026 Объявляет — const FSlateBrush* ReturnBrush = nullptr;
1028 Если (SelectedTargetReferenceItem.IsValid())
1030   Записывает в ReturnBrush значение SelectedTargetReferenceItem->GetSecondaryIcon()
1032 Возвращает ReturnBrush
```

<a id="sym-1045682"></a>

## SReplaceNodeReferences::GetSecondaryTargetIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1035 · function

```
FSlateColor SReplaceNodeReferences::GetSecondaryTargetIconColor() const
```

AST · строки 1035–1044

```
1037 Объявляет — FSlateColor ReturnColor = FLinearColor::White;
1039 Если (SelectedTargetReferenceItem.IsValid())
1041   Записывает в ReturnColor значение SelectedTargetReferenceItem->GetSecondaryIconColor()
1043 Возвращает ReturnColor
```

<a id="sym-1045683"></a>

## FReplaceConfirmationListItem::CreateWidget

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1049 · function

```
TSharedRef<SWidget> FReplaceConfirmationListItem::CreateWidget()
```

AST · строки 1049–1067

```
1051 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked_Raw(this, &FReplaceConfirmationListItem::IsChecked) .OnCheckStateChanged_Raw(this, &FReplaceConfirmationListItem::OnCheckStateChanged) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 3.0f) [ SNew(STextBlock) .Text(Blueprint ? FText::FromString(Blueprint->GetPathName()) : FText::FromString(TEXT("<UNKNOWN>"))) ]
```

<a id="sym-1045684"></a>

## FReplaceConfirmationListItem::OnCheckStateChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1069 · function

```
void FReplaceConfirmationListItem::OnCheckStateChanged(ECheckBoxState State)
```

AST · строки 1069–1072

```
1071 Записывает в bReplace значение State == ECheckBoxState::Checked
```

<a id="sym-1045685"></a>

## FReplaceConfirmationListItem::IsChecked

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1074 · function

```
ECheckBoxState FReplaceConfirmationListItem::IsChecked() const
```

Выбирает возвращаемое выражение по условию bReplace. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1074–1077

```
1076 Возвращает bReplace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045686"></a>

## SReplaceReferencesConfirmation::Construct

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1079 · function

```
void SReplaceReferencesConfirmation::Construct(const FArguments & InArgs)
```

AST · строки 1079–1162

```
1081 Записывает в RawFindData значение InArgs._FindResults
1082 Записывает в Response значение EDialogResponse::Cancel
1084 Если (RawFindData)
1086   Перебор — for (FImaginaryFiBDataSharedPtr Data : *RawFindData)
1088     Объявляет — const UBlueprint* DataBlueprint = Data->GetBlueprint();
1090     Объявляет — const FListViewItem* FoundItem = AffectedBlueprints.FindByPredicate([DataBlueprint](FListViewItem Item) { return Item->GetBlueprint() == DataBlueprint; });
1095     Если (!FoundItem)
1097       Вызывает AffectedBlueprints.Add(MakeShared<FReplaceConfirmationListItem>(Data->GetBlueprint()))
1102 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ReplaceIn", "Replace references in the following Blueprints:")) ] +SVerticalBox::Slot() .Padding(5.0f, 5.0f) [ SNew(SBox) .MinDesiredHeight(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SListView<FListViewItem>) .ListItemsSource(&AffectedBlueprints) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SReplaceReferencesConfirmation::OnGenerateRow) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(5.0f, 3.0f) [ SNew(SButton) .Text(LOCTEXT("Confirm", "Confirm")) .OnClicked(this, &SReplaceReferencesConfirmation::CloseWindow, EDialogResponse::Confirm) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(5.0f, 3.0f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SReplaceReferencesConfirmation::CloseWindow, EDialogResponse::Cancel) ] ] ] ]
```

<a id="sym-1045687"></a>

## SReplaceReferencesConfirmation::Construct::__anon915854e90102

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1091 · function

```
SReplaceReferencesConfirmation::Construct::__anon915854e90102(FListViewItem Item)
```

Лямбда AST · строки 1091–1093

```
1090 Захват лямбды — [DataBlueprint]
1092 Возвращает Item->GetBlueprint() == DataBlueprint
```

<a id="sym-1045688"></a>

## SReplaceReferencesConfirmation::CreateModal

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1164 · function

```
SReplaceReferencesConfirmation::EDialogResponse SReplaceReferencesConfirmation::CreateModal(TArray<FImaginaryFiBDataSharedPtr> * InFindResults)
```

AST · строки 1164–1191

```
1166 Объявляет — TSharedPtr<SWindow> Window;
1167 Объявляет — TSharedPtr<SReplaceReferencesConfirmation> Widget;
1169 Записывает в Window значение SNew(SWindow) .Title(LOCTEXT("ConfirmReplace", "Confirm Replacements")) .SizingRule(ESizingRule::UserSized) .MinWidth(400.f) .MinHeight(300.f) .SupportsMaximize(true) .SupportsMinimize(false) [ SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(Widget, SReplaceReferencesConfirmation) .FindResults(InFindResults) ] ]
1186 Записывает в Widget->MyWindow значение Window
1188 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
1190 Возвращает Widget->Response
```

<a id="sym-1045689"></a>

## SReplaceReferencesConfirmation::OnGenerateRow

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1193 · function

```
TSharedRef<ITableRow> SReplaceReferencesConfirmation::OnGenerateRow(FListViewItem Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 1193–1199

```
1195 Возвращает SNew(STableRow<FListViewItem>, OwnerTable) [ Item->CreateWidget() ]
```

<a id="sym-1045690"></a>

## SReplaceReferencesConfirmation::CloseWindow

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1201 · function

```
FReply SReplaceReferencesConfirmation::CloseWindow(EDialogResponse InResponse)
```

AST · строки 1201–1219

```
1203 Если (InResponse == EDialogResponse::Confirm && RawFindData)
1206   Перебор — for (FListViewItem Item : AffectedBlueprints)
1208     Если (!Item->ShouldReplace())
1210       Объявляет — const UBlueprint* BP = Item->GetBlueprint();
1211       Вызывает RawFindData->SetNum(Algo::RemoveIf(*RawFindData, [BP](FImaginaryFiBDataSharedPtr Data) { return Data->GetBlueprint() == BP; }))
1216 Записывает в Response значение InResponse
1217 Вызывает MyWindow->RequestDestroyWindow()
1218 Возвращает FReply::Handled()
```

<a id="sym-1045691"></a>

## SReplaceReferencesConfirmation::CloseWindow::__anon915854e90202

Source/Editor/Kismet/Private/SReplaceNodeReferences.cpp, строка 1211 · function

```
SReplaceReferencesConfirmation::CloseWindow::__anon915854e90202(FImaginaryFiBDataSharedPtr Data)
```

Лямбда AST · строки 1211–1211

```
1211 Захват лямбды — [BP]
1211 Возвращает Data->GetBlueprint() == BP
```

<a id="sym-1045692"></a>

## FTargetReplaceReferences::~FTargetReplaceReferences

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 43 · prototype

```
FTargetReplaceReferences::~FTargetReplaceReferences()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1045693"></a>

## FTargetReplaceReferences::CreateWidget

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 46 · prototype

```
TSharedRef<SWidget> FTargetReplaceReferences::CreateWidget() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1045694"></a>

## FTargetReplaceReferences::GetMemberReference

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 54 · prototype

```
bool FTargetReplaceReferences::GetMemberReference(FMemberReference & OutVariableReference) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1045695"></a>

## FTargetReplaceReferences::GetDisplayTitle

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 57 · prototype

```
FText FTargetReplaceReferences::GetDisplayTitle() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1045696"></a>

## FTargetReplaceReferences::IsCategory

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 60 · function

```
bool FTargetReplaceReferences::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-1045697"></a>

## FTargetReplaceReferences::GetIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 63 · function

```
const struct FSlateBrush * FTargetReplaceReferences::GetIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-1045698"></a>

## FTargetReplaceReferences::GetIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 66 · function

```
FSlateColor FTargetReplaceReferences::GetIconColor() const
```

AST · строки 66–66

```
66 Возвращает FLinearColor::White
```

<a id="sym-1045699"></a>

## FTargetReplaceReferences::GetSecondaryIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 69 · function

```
const struct FSlateBrush * FTargetReplaceReferences::GetSecondaryIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–69

```
69 Возвращает nullptr
```

<a id="sym-1045700"></a>

## FTargetReplaceReferences::GetSecondaryIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 72 · function

```
FSlateColor FTargetReplaceReferences::GetSecondaryIconColor() const
```

AST · строки 72–72

```
72 Возвращает FLinearColor::White
```

<a id="sym-1045701"></a>

## SReplaceNodeReferences::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 85 · function

```
SReplaceNodeReferences::SLATE_BEGIN_ARGS(SReplaceNodeReferences)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1045702"></a>

## SReplaceNodeReferences::SReplaceNodeReferences

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 88 · function

```
SLATE_END_ARGS () SReplaceNodeReferences::SReplaceNodeReferences()
```

AST · строки 88–92

```
89 Инициализирует — : SourceProperty(nullptr)
90 Пустое тело функции.
```

<a id="sym-1045703"></a>

## SReplaceNodeReferences::Construct

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 94 · prototype

```
void SReplaceNodeReferences::Construct(const FArguments & InArgs,TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045644)

<a id="sym-1045704"></a>

## SReplaceNodeReferences::~SReplaceNodeReferences

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 95 · prototype

```
SReplaceNodeReferences::~SReplaceNodeReferences()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045647)

<a id="sym-1045705"></a>

## SReplaceNodeReferences::Refresh

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 98 · prototype

```
void SReplaceNodeReferences::Refresh()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045645)

Комментарий исходника

```
Forces a refresh on this widget when things in the Blueprint Editor have changed
```

<a id="sym-1045706"></a>

## SReplaceNodeReferences::SetSourceVariable

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 101 · prototype

```
void SReplaceNodeReferences::SetSourceVariable(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045646)

Комментарий исходника

```
Sets a source variable reference to replace
```

<a id="sym-1045707"></a>

## SReplaceNodeReferences::OnGenerateRow

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 106 · prototype

```
TSharedRef<ITableRow> SReplaceNodeReferences::OnGenerateRow(FTreeViewItem InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045652)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-1045708"></a>

## SReplaceNodeReferences::OnGetChildren

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 109 · prototype

```
void SReplaceNodeReferences::OnGetChildren(FTreeViewItem InItem,TArray<FTreeViewItem> & OutChildren)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045653)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-1045709"></a>

## SReplaceNodeReferences::GetTargetMenuContent

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 112 · prototype

```
TSharedRef<SWidget> SReplaceNodeReferences::GetTargetMenuContent()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045648)

Комментарий исходника

```
Returns the menu content for the Target Reference drop down section of the combo button
```

<a id="sym-1045710"></a>

## SReplaceNodeReferences::GetSourceMenuContent

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 115 · prototype

```
TSharedRef<SWidget> SReplaceNodeReferences::GetSourceMenuContent()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045649)

Комментарий исходника

```
Returns the menu content for the Source Reference drop down section of the combo button
```

<a id="sym-1045711"></a>

## SReplaceNodeReferences::OnTargetSelectionChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 118 · prototype

```
void SReplaceNodeReferences::OnTargetSelectionChanged(FTreeViewItem Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045658)

Комментарий исходника

```
Callback when selection in the target combo button has changed
```

<a id="sym-1045712"></a>

## SReplaceNodeReferences::OnSourceSelectionChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 121 · prototype

```
void SReplaceNodeReferences::OnSourceSelectionChanged(FTreeViewItem Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045659)

Комментарий исходника

```
Callback when selection in the target combo button has changed
```

<a id="sym-1045713"></a>

## SReplaceNodeReferences::OnSubmitSearchQuery

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 128 · prototype

```
void SReplaceNodeReferences::OnSubmitSearchQuery(bool bFindAndReplace)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045656)

Комментарий исходника

```
Submits a search query and potentially does a mass replace on results

@param bInFindAndReplace		TRUE if it's a Find-and-Replace action, FALSE if it should do a search of items that will be replaced
```

<a id="sym-1045714"></a>

## SReplaceNodeReferences::OnFindAll

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 131 · prototype

```
FReply SReplaceNodeReferences::OnFindAll()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045654)

Комментарий исходника

```
Callback for "Find All" button
```

<a id="sym-1045715"></a>

## SReplaceNodeReferences::OnFindAndReplaceAll

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 134 · prototype

```
FReply SReplaceNodeReferences::OnFindAndReplaceAll()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045655)

Комментарий исходника

```
Callback for "Find and Replace All" button
```

<a id="sym-1045716"></a>

## SReplaceNodeReferences::FindAllReplacementsComplete

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 137 · prototype

```
void SReplaceNodeReferences::FindAllReplacementsComplete(TArray<FImaginaryFiBDataSharedPtr> & InRawDataList)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045657)

Комментарий исходника

```
Callback when the search for "Find and Replace All" is complete so that the replacements can begin
```

<a id="sym-1045717"></a>

## SReplaceNodeReferences::GatherAllAvailableBlueprintVariables

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 145 · prototype

```
void SReplaceNodeReferences::GatherAllAvailableBlueprintVariables(UClass * InTargetClass,bool bForTarget)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045650)

Комментарий исходника

```
Gathers all Blueprint Variable references from the Target Class

@param InTargetClass Class to gather variables from
@param bForTarget    TRUE if we need to check that the type is the same as the source and recurse parent classes, FALSE if picking a new source
```

<a id="sym-1045718"></a>

## SReplaceNodeReferences::GetTargetDisplayText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 148 · prototype

```
FText SReplaceNodeReferences::GetTargetDisplayText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045678)

Комментарий исходника

```
Returns the display text for the target reference
```

<a id="sym-1045719"></a>

## SReplaceNodeReferences::GetTargetIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 151 · prototype

```
const struct FSlateBrush * SReplaceNodeReferences::GetTargetIcon() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045679)

Комментарий исходника

```
Returns the icon for the target reference
```

<a id="sym-1045720"></a>

## SReplaceNodeReferences::GetTargetIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 154 · prototype

```
FSlateColor SReplaceNodeReferences::GetTargetIconColor() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045680)

Комментарий исходника

```
Returns the icon color for the target reference
```

<a id="sym-1045721"></a>

## SReplaceNodeReferences::GetSecondaryTargetIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 157 · prototype

```
const struct FSlateBrush * SReplaceNodeReferences::GetSecondaryTargetIcon() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045681)

Комментарий исходника

```
Returns the icon for the target reference
```

<a id="sym-1045722"></a>

## SReplaceNodeReferences::GetSecondaryTargetIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 160 · prototype

```
FSlateColor SReplaceNodeReferences::GetSecondaryTargetIconColor() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045682)

Комментарий исходника

```
Returns the icon color for the target reference
```

<a id="sym-1045723"></a>

## SReplaceNodeReferences::GetSourceDisplayText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 163 · prototype

```
FText SReplaceNodeReferences::GetSourceDisplayText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045660)

Комментарий исходника

```
Returns the display text for the source reference
```

<a id="sym-1045724"></a>

## SReplaceNodeReferences::GetSourceReferenceIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 166 · prototype

```
const FSlateBrush * SReplaceNodeReferences::GetSourceReferenceIcon() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045661)

Комментарий исходника

```
Returns the icon for the source reference
```

<a id="sym-1045725"></a>

## SReplaceNodeReferences::GetSourceReferenceIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 169 · prototype

```
FSlateColor SReplaceNodeReferences::GetSourceReferenceIconColor() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045662)

Комментарий исходника

```
Returns the icon color for the source reference
```

<a id="sym-1045726"></a>

## SReplaceNodeReferences::GetSecondarySourceReferenceIcon

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 172 · prototype

```
const FSlateBrush * SReplaceNodeReferences::GetSecondarySourceReferenceIcon() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045663)

Комментарий исходника

```
Returns the secondary icon for the source reference
```

<a id="sym-1045727"></a>

## SReplaceNodeReferences::GetSecondarySourceReferenceIconColor

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 175 · prototype

```
FSlateColor SReplaceNodeReferences::GetSecondarySourceReferenceIconColor() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045664)

Комментарий исходника

```
Returns the secondary icon color for the source reference
```

<a id="sym-1045728"></a>

## SReplaceNodeReferences::GetFindAllButtonText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 178 · prototype

```
FText SReplaceNodeReferences::GetFindAllButtonText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045665)

Комментарий исходника

```
Returns the text for the Find All button
```

<a id="sym-1045729"></a>

## SReplaceNodeReferences::GetFindAndReplaceAllButtonText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 181 · prototype

```
FText SReplaceNodeReferences::GetFindAndReplaceAllButtonText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045666)

Комментарий исходника

```
Returns the text for the Find and Replace All button
```

<a id="sym-1045730"></a>

## SReplaceNodeReferences::GetFindAndReplaceToolTipText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 184 · prototype

```
FText SReplaceNodeReferences::GetFindAndReplaceToolTipText(bool bFindAndReplace) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045667)

Комментарий исходника

```
Returns tool tip text for the "Find All" and "Find And Replace All" buttons
```

<a id="sym-1045731"></a>

## SReplaceNodeReferences::CanBeginSearch

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 187 · prototype

```
bool SReplaceNodeReferences::CanBeginSearch(bool bFindAndReplace) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045668)

Комментарий исходника

```
Returns whether or not a search can be initiated right now
```

<a id="sym-1045732"></a>

## SReplaceNodeReferences::OnLocalCheckBoxChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 190 · prototype

```
void SReplaceNodeReferences::OnLocalCheckBoxChanged(ECheckBoxState Checked)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045669)

Комментарий исходника

```
Callback for when the "Only Local Results" CheckBox is changed
```

<a id="sym-1045733"></a>

## SReplaceNodeReferences::GetLocalCheckBoxState

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 193 · prototype

```
ECheckBoxState SReplaceNodeReferences::GetLocalCheckBoxState() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045670)

Комментарий исходника

```
Returns the current state of the "Only Local Results" CheckBox
```

<a id="sym-1045734"></a>

## SReplaceNodeReferences::GetLocalCheckBoxLabelText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 196 · prototype

```
FText SReplaceNodeReferences::GetLocalCheckBoxLabelText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045674)

Комментарий исходника

```
Returns the label text for the "OnlyLocalResults" CheckBox
```

<a id="sym-1045735"></a>

## SReplaceNodeReferences::OnShowReplacementsCheckBoxChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 199 · prototype

```
void SReplaceNodeReferences::OnShowReplacementsCheckBoxChanged(ECheckBoxState Checked)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045672)

Комментарий исходника

```
Callback for when the "Show When Finished" CheckBox is changed
```

<a id="sym-1045736"></a>

## SReplaceNodeReferences::GetShowReplacementsCheckBoxState

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 202 · prototype

```
ECheckBoxState SReplaceNodeReferences::GetShowReplacementsCheckBoxState() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045673)

Комментарий исходника

```
Returns the current state of the "Show When Finished" CheckBox
```

<a id="sym-1045737"></a>

## SReplaceNodeReferences::GetShowReplacementsCheckBoxLabelText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 205 · prototype

```
FText SReplaceNodeReferences::GetShowReplacementsCheckBoxLabelText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045671)

Комментарий исходника

```
Returns the label text for the "Show When Finished" CheckBox
```

<a id="sym-1045738"></a>

## SReplaceNodeReferences::GetStatusText

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 208 · prototype

```
FText SReplaceNodeReferences::GetStatusText() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045675)

Комментарий исходника

```
Returns the text to display in the bottom right corner of the window
```

<a id="sym-1045739"></a>

## SReplaceNodeReferences::IsSearchInProgress

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 211 · prototype

```
bool SReplaceNodeReferences::IsSearchInProgress() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045676)

Комментарий исходника

```
Determines whether a search is actively in progress
```

<a id="sym-1045740"></a>

## SReplaceNodeReferences::GetTransactionTitle

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 218 · prototype

```
FText SReplaceNodeReferences::GetTransactionTitle(const FMemberReference & TargetReference) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045677)

Комментарий исходника

```
Builds a title for the transaction of Replacing references 

@param TargetReference  The Target variable that will be replacing the source
```

<a id="sym-1045741"></a>

## FReplaceConfirmationListItem::FReplaceConfirmationListItem

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 268 · function

```
FReplaceConfirmationListItem::FReplaceConfirmationListItem(const UBlueprint * InBlueprint)
```

AST · строки 268–268

```
268 Инициализирует — : Blueprint(InBlueprint), bReplace(true)
268 Пустое тело функции.
```

<a id="sym-1045742"></a>

## FReplaceConfirmationListItem::GetBlueprint

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 271 · function

```
const UBlueprint * FReplaceConfirmationListItem::GetBlueprint() const
```

AST · строки 271–271

```
271 Возвращает Blueprint
```

<a id="sym-1045743"></a>

## FReplaceConfirmationListItem::ShouldReplace

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 274 · function

```
bool FReplaceConfirmationListItem::ShouldReplace() const
```

AST · строки 274–274

```
274 Возвращает bReplace
```

<a id="sym-1045744"></a>

## FReplaceConfirmationListItem::SetShouldReplace

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 277 · function

```
void FReplaceConfirmationListItem::SetShouldReplace(bool bInReplace)
```

Выполняет присваивание bReplace из bInReplace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–277

```
277 Записывает в bReplace значение bInReplace
```

<a id="sym-1045745"></a>

## FReplaceConfirmationListItem::CreateWidget

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 280 · prototype

```
TSharedRef<SWidget> FReplaceConfirmationListItem::CreateWidget()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045683)

Комментарий исходника

```
Sets whether the references in this blueprint will be replace when the modal is closed
```

<a id="sym-1045746"></a>

## FReplaceConfirmationListItem::OnCheckStateChanged

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 283 · prototype

```
void FReplaceConfirmationListItem::OnCheckStateChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045684)

Комментарий исходника

```
Callback for Checkbox status changed
```

<a id="sym-1045747"></a>

## FReplaceConfirmationListItem::IsChecked

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 286 · prototype

```
ECheckBoxState FReplaceConfirmationListItem::IsChecked() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045685)

Комментарий исходника

```
Callback for getting Checkbox State
```

<a id="sym-1045748"></a>

## SReplaceReferencesConfirmation::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 304 · function

```
SReplaceReferencesConfirmation::SLATE_BEGIN_ARGS(SReplaceReferencesConfirmation)
```

AST · строки 304–306

```
305 Инициализирует — : _FindResults(nullptr)
306 Пустое тело функции.
```

<a id="sym-1045749"></a>

## SReplaceReferencesConfirmation::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 308 · prototype

```
SReplaceReferencesConfirmation::SLATE_ARGUMENT(TArray<FImaginaryFiBDataSharedPtr> *,FindResults)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1045750"></a>

## SReplaceReferencesConfirmation::CreateModal

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 319 · prototype

```
EDialogResponse SReplaceReferencesConfirmation::CreateModal(TArray<FImaginaryFiBDataSharedPtr> * InFindResults)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045688)

Комментарий исходника

```
Creates a Confirmation Modal, this function will not return until the Dialog is closed 

@param InFindResults The Results to filter with this dialog
@return A constructed Confirmation Widget
```

<a id="sym-1045751"></a>

## SReplaceReferencesConfirmation::OnGenerateRow

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 323 · prototype

```
TSharedRef<ITableRow> SReplaceReferencesConfirmation::OnGenerateRow(FListViewItem Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045689)

Комментарий исходника

```
Generates a row for a List Item
```

<a id="sym-1045752"></a>

## SReplaceReferencesConfirmation::CloseWindow

Source/Editor/Kismet/Private/SReplaceNodeReferences.h, строка 326 · prototype

```
FReply SReplaceReferencesConfirmation::CloseWindow(EDialogResponse InResponse)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045690)

Комментарий исходника

```
Closes the window with the given response
```

<a id="sym-1045753"></a>

## FSCSEditorTreeNode::FSCSEditorTreeNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 144 · function

```
FSCSEditorTreeNode::FSCSEditorTreeNode(FSCSEditorTreeNode::ENodeType InNodeType)
```

AST · строки 144–148

```
145 Инициализирует — : NodeType(InNodeType) , FilterFlags((uint8)EFilteredState::Unknown)
147 Пустое тело функции.
```

<a id="sym-1045754"></a>

## FSCSEditorTreeNode::GetNodeID

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 150 · function

```
FName FSCSEditorTreeNode::GetNodeID() const
```

AST · строки 150–162

```
152 Объявляет — FName ItemName = GetVariableName();
153 Если (ItemName == NAME_None)
155   Объявляет — UActorComponent* ComponentTemplateOrInstance = GetComponentTemplate();
156   Если (ComponentTemplateOrInstance != nullptr)
158     Записывает в ItemName значение ComponentTemplateOrInstance->GetFName()
161 Возвращает ItemName
```

<a id="sym-1045755"></a>

## FSCSEditorTreeNode::GetVariableName

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 164 · function

```
FName FSCSEditorTreeNode::GetVariableName() const
```

AST · строки 164–167

```
166 Возвращает NAME_None
```

<a id="sym-1045756"></a>

## FSCSEditorTreeNode::GetDisplayString

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 169 · function

```
FString FSCSEditorTreeNode::GetDisplayString() const
```

Возвращает результат TEXT с аргументами "GetDisplayString not overridden". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает TEXT("GetDisplayString not overridden")
```

<a id="sym-1045757"></a>

## FSCSEditorTreeNode::GetDisplayName

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 174 · function

```
FText FSCSEditorTreeNode::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GetDisplayNameNotOverridden", "GetDisplayName not overridden". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает LOCTEXT("GetDisplayNameNotOverridden", "GetDisplayName not overridden")
```

<a id="sym-1045758"></a>

## FSCSEditorTreeNode::GetSCSNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 179 · function

```
class:USCS_Node * FSCSEditorTreeNode::GetSCSNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 179–182

```
181 Возвращает nullptr
```

<a id="sym-1045759"></a>

## FSCSEditorTreeNode::GetNodeType

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 184 · function

```
FSCSEditorTreeNode::ENodeType FSCSEditorTreeNode::GetNodeType() const
```

AST · строки 184–187

```
186 Возвращает NodeType
```

<a id="sym-1045760"></a>

## FSCSEditorTreeNode::IsAttachedTo

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 189 · function

```
bool FSCSEditorTreeNode::IsAttachedTo(FSCSEditorTreeNodePtrType InNodePtr) const
```

AST · строки 189–203

```
191 Объявляет — FSCSEditorTreeNodePtrType TestParentPtr = ParentNodePtr;
192 Цикл с условием — while(TestParentPtr.IsValid())
194   Если (TestParentPtr == InNodePtr)
196     Возвращает true
199   Записывает в TestParentPtr значение TestParentPtr->ParentNodePtr
202 Возвращает false
```

<a id="sym-1045761"></a>

## FSCSEditorTreeNode::MatchesFilterType

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 205 · function

```
bool FSCSEditorTreeNode::MatchesFilterType(const UClass * InFilterType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–209

```
208 Возвращает true
```

<a id="sym-1045762"></a>

## FSCSEditorTreeNode::RefreshFilteredState

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 211 · function

```
bool FSCSEditorTreeNode::RefreshFilteredState(const UClass * InFilterType,const TArray<FString> & InFilterTerms,bool bRecursive)
```

AST · строки 211–248

```
213 Объявляет — bool bHasAnyVisibleChildren = false;
214 Если (bRecursive)
216   Перебор — for (FSCSEditorTreeNodePtrType Child : GetChildren())
218     Обновляет bHasAnyVisibleChildren операцией |= с Child->RefreshFilteredState(InFilterType, InFilterTerms, bRecursive)
223 Если (GetNodeType() == FSCSEditorTreeNode::RootActorNode)
225   Вызывает SetCachedFilterState(bHasAnyVisibleChildren, /*bUpdateParent =*/!bRecursive)
226   Возвращает bHasAnyVisibleChildren
229 Объявляет — bool bIsFilteredOut = InFilterType && !MatchesFilterType(InFilterType);
230 Если (!bIsFilteredOut && GetNodeType() != FSCSEditorTreeNode::SeparatorNode)
233   Объявляет — FString DisplayStr = GetDisplayString();
234   Перебор — for (const FString& FilterTerm : InFilterTerms)
236     Если (!DisplayStr.Contains(FilterTerm))
238       Записывает в bIsFilteredOut значение true
245 Объявляет — const bool bUpdateParent = !bRecursive;
246 Вызывает SetCachedFilterState(!bIsFilteredOut, bUpdateParent)
247 Возвращает !bIsFilteredOut
```

<a id="sym-1045763"></a>

## FSCSEditorTreeNode::SetCachedFilterState

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 250 · function

```
void FSCSEditorTreeNode::SetCachedFilterState(bool bMatchesFilter,bool bUpdateParent)
```

AST · строки 250–279

```
252 Объявляет — bool bFlagsChanged = false;
253 Если ((FilterFlags & EFilteredState::Unknown) == EFilteredState::Unknown)
255   Записывает в FilterFlags значение 0x00
256   Записывает в bFlagsChanged значение true
259 Если (bMatchesFilter)
261   Обновляет bFlagsChanged операцией |= с (FilterFlags & EFilteredState::MatchesFilter) == 0
262   Обновляет FilterFlags операцией |= с EFilteredState::MatchesFilter
264 Иначе
266   Обновляет bFlagsChanged операцией |= с (FilterFlags & EFilteredState::MatchesFilter) != 0
267   Обновляет FilterFlags операцией &= с ~EFilteredState::MatchesFilter
270 Объявляет — const bool bHadChildMatch = (FilterFlags & EFilteredState::ChildMatches) != 0;
272 Вызывает RefreshCachedChildFilterState(/*bUpdateParent =*/false)
274 Обновляет bFlagsChanged операцией |= с bHadChildMatch != ((FilterFlags & EFilteredState::ChildMatches) != 0)
275 Если (bUpdateParent && bFlagsChanged)
277   Вызывает ApplyFilteredStateToParent()
```

<a id="sym-1045764"></a>

## FSCSEditorTreeNode::RefreshCachedChildFilterState

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 281 · function

```
void FSCSEditorTreeNode::RefreshCachedChildFilterState(bool bUpdateParent)
```

AST · строки 281–307

```
283 Объявляет — const bool bContainedMatch = !IsFlaggedForFiltration();
285 Обновляет FilterFlags операцией &= с ~EFilteredState::ChildMatches
286 Перебор — for (FSCSEditorTreeNodePtrType Child : Children)
289   Если (Child->GetNodeType() == FSCSEditorTreeNode::SeparatorNode)
291     Переходит к следующей итерации — continue;
294   Если (!Child->IsFlaggedForFiltration())
296     Обновляет FilterFlags операцией |= с EFilteredState::ChildMatches
297     Выходит из ближайшего цикла или switch — break;
300 Объявляет — const bool bContainsMatch = !IsFlaggedForFiltration();
302 Объявляет — const bool bStateChange = bContainedMatch != bContainsMatch;
303 Если (bUpdateParent && bStateChange)
305   Вызывает ApplyFilteredStateToParent()
```

<a id="sym-1045765"></a>

## FSCSEditorTreeNode::ApplyFilteredStateToParent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 309 · function

```
void FSCSEditorTreeNode::ApplyFilteredStateToParent()
```

AST · строки 309–354

```
311 Объявляет — FSCSEditorTreeNode* Child = this;
312 Цикл с условием — while (Child->ParentNodePtr.IsValid())
314   Объявляет — FSCSEditorTreeNode* Parent = Child->ParentNodePtr.Get();
316   Если ( !IsFlaggedForFiltration() )
318     Если ((Parent->FilterFlags & EFilteredState::ChildMatches) == 0)
320       Обновляет Parent->FilterFlags операцией |= с EFilteredState::ChildMatches
322     Иначе
325       Выходит из ближайшего цикла или switch — break;
329   Иначе
329     Если (Parent->FilterFlags & EFilteredState::ChildMatches)
331       Обновляет Parent->FilterFlags операцией &= с ~EFilteredState::ChildMatches
332       Перебор — for (const FSCSEditorTreeNodePtrType& Sibling : Parent->Children)
334         Если (Sibling.Get() == Child)
336           Переходит к следующей итерации — continue;
339         Если (Sibling->FilterFlags & EFilteredState::FilteredInMask)
341           Обновляет Parent->FilterFlags операцией |= с EFilteredState::ChildMatches
342           Выходит из ближайшего цикла или switch — break;
346       Если (Parent->FilterFlags & EFilteredState::ChildMatches)
349         Выходит из ближайшего цикла или switch — break;
352   Записывает в Child значение Parent
```

<a id="sym-1045766"></a>

## FSCSEditorTreeNode::FindClosestParent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 356 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindClosestParent(TArray<FSCSEditorTreeNodePtrType> InNodes)
```

AST · строки 356–378

```
358 Объявляет — uint32 MinDepth = MAX_uint32;
359 Объявляет — FSCSEditorTreeNodePtrType ClosestParentNodePtr;
361 Цикл — for(int32 i = 0; i < InNodes.Num() && MinDepth > 1; ++i)
363   Если (InNodes[i].IsValid())
365     Объявляет — uint32 CurDepth = 0;
366     Если (InNodes[i]->FindChild(GetComponentTemplate(), true, &CurDepth).IsValid())
368       Если (CurDepth < MinDepth)
370         Записывает в MinDepth значение CurDepth
371         Записывает в ClosestParentNodePtr значение InNodes[i]
377 Возвращает ClosestParentNodePtr
```

<a id="sym-1045767"></a>

## FSCSEditorTreeNode::SetActorRootNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 380 · function

```
void FSCSEditorTreeNode::SetActorRootNode(FSCSEditorActorNodePtrType InActorNodePtr)
```

AST · строки 380–391

```
382 Записывает в ActorRootNodePtr значение InActorNodePtr
384 Перебор — for (FSCSEditorTreeNodePtrType& ChildPtr : Children)
386   Если (ChildPtr.IsValid())
388     Вызывает ChildPtr->SetActorRootNode(InActorNodePtr)
```

<a id="sym-1045768"></a>

## FSCSEditorTreeNode::AddChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 393 · function

```
void FSCSEditorTreeNode::AddChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 393–495

```
396 Если (InChildNodePtr->GetParent().IsValid())
398   Вызывает InChildNodePtr->GetParent()->RemoveChild(InChildNodePtr)
402 Если (IsActorNode())
404   Записывает в ActorRootNodePtr значение StaticCastSharedRef<FSCSEditorTreeNodeActorBase>(AsShared())
408 Вызывает InChildNodePtr->SetActorRootNode(ActorRootNodePtr)
411 Вызывает Children.AddUnique(InChildNodePtr)
412 Записывает в InChildNodePtr->ParentNodePtr значение AsShared()
414 Если (InChildNodePtr->FilterFlags != EFilteredState::Unknown && !InChildNodePtr->IsFlaggedForFiltration())
416   Объявляет — FSCSEditorTreeNodePtrType AncestorPtr = InChildNodePtr->ParentNodePtr;
417   Цикл с условием — while (AncestorPtr.IsValid() && (AncestorPtr->FilterFlags & EFilteredState::ChildMatches) == 0)
419     Обновляет AncestorPtr->FilterFlags операцией |= с EFilteredState::ChildMatches
420     Записывает в AncestorPtr значение AncestorPtr->GetParent()
424 Если (InChildNodePtr->IsComponentNode())
426   Объявляет — USCS_Node* SCS_Node = GetSCSNode();
427   Объявляет — const UActorComponent* ComponentTemplate = GetObject<UActorComponent>();
430   Объявляет — USCS_Node* SCS_ChildNode = InChildNodePtr->GetSCSNode();
431   Если (SCS_ChildNode != NULL)
434     Объявляет — USimpleConstructionScript* SCS = SCS_ChildNode->GetSCS();
435     Если (SCS != NULL)
438       Если (SCS_Node != NULL)
441         Если (SCS_Node->GetSCS() == SCS)
444           Если (!SCS_Node->GetChildNodes().Contains(SCS_ChildNode))
446             Вызывает SCS_Node->AddChildNode(SCS_ChildNode)
449         Иначе
452           Вызывает SCS->AddNode(SCS_ChildNode)
455           Вызывает SCS_ChildNode->SetParent(SCS_Node)
458       Иначе
458         Если (ComponentTemplate != NULL)
461           Вызывает SCS->AddNode(SCS_ChildNode)
464           Вызывает SCS_ChildNode->SetParent(Cast<const USceneComponent>(ComponentTemplate))
466         Иначе
469           Вызывает SCS->AddNode(SCS_ChildNode)
473   Иначе
473     Если (IsInstancedComponent())
475       Объявляет — USceneComponent* ChildInstance = Cast<USceneComponent>(InChildNodePtr->GetComponentTemplate());
476       Если (ensure(ChildInstance != nullptr))
478         Объявляет — USceneComponent* ParentInstance = Cast<USceneComponent>(GetComponentTemplate());
479         Если (ensure(ParentInstance != nullptr))
482           Если (ChildInstance->GetAttachParent() != ParentInstance)
484             Объявляет — AActor* Owner = ParentInstance->GetOwner();
485             Если (Owner->GetRootComponent() == ChildInstance)
487               Вызывает Owner->SetRootComponent(ParentInstance)
489             Вызывает ChildInstance->AttachToComponent(ParentInstance, FAttachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1045769"></a>

## FSCSEditorTreeNode::AddChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 497 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::AddChild(USCS_Node * InSCSNode,bool bInIsInherited)
```

AST · строки 497–512

```
500 Вызывает check(InSCSNode != NULL)
503 Объявляет — FSCSEditorTreeNodePtrType ChildNodePtr = FindChild(InSCSNode);
504 Если (!ChildNodePtr.IsValid())
507   Записывает в ChildNodePtr значение MakeShareable(new FSCSEditorTreeNodeComponent(InSCSNode, bInIsInherited))
508   Вызывает AddChild(ChildNodePtr)
511 Возвращает ChildNodePtr
```

<a id="sym-1045770"></a>

## FSCSEditorTreeNode::AddChildFromComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 514 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::AddChildFromComponent(UActorComponent * InComponentTemplate)
```

AST · строки 514–529

```
517 Вызывает check(InComponentTemplate != NULL)
520 Объявляет — FSCSEditorTreeNodePtrType ChildNodePtr = FindChild(InComponentTemplate);
521 Если (!ChildNodePtr.IsValid())
524   Записывает в ChildNodePtr значение FactoryNodeFromComponent(InComponentTemplate)
525   Вызывает AddChild(ChildNodePtr)
528 Возвращает ChildNodePtr
```

<a id="sym-1045771"></a>

## FSCSEditorTreeNode::FindSCSNodeForInstance

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 532 · function

```
USCS_Node * FSCSEditorTreeNode::FindSCSNodeForInstance(const UActorComponent * InstanceComponent,UClass * ClassToSearch)
```

AST · строки 532–552

```
534 Если ((ClassToSearch != nullptr) && InstanceComponent->IsCreatedByConstructionScript())
536   Цикл — for (UClass* TestClass = ClassToSearch; TestClass->ClassGeneratedBy != nullptr; TestClass = TestClass->GetSuperClass())
538     Если (UBlueprint* TestBP = Cast<UBlueprint>(TestClass->ClassGeneratedBy))
540       Если (TestBP->SimpleConstructionScript != nullptr)
542         Если (USCS_Node* Result = TestBP->SimpleConstructionScript->FindSCSNode(InstanceComponent->GetFName()))
544           Возвращает Result
551 Возвращает nullptr
```

<a id="sym-1045772"></a>

## FSCSEditorTreeNode::FactoryNodeFromComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 554 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FactoryNodeFromComponent(UActorComponent * InComponent)
```

AST · строки 554–580

```
556 Вызывает check(InComponent)
558 Объявляет — bool bComponentIsInAnInstance = false;
560 Объявляет — AActor* Owner = InComponent->GetOwner();
561 Если ((Owner != nullptr) && !Owner->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
563   Записывает в bComponentIsInAnInstance значение true
566 Если (bComponentIsInAnInstance)
568   Если (InComponent->CreationMethod == EComponentCreationMethod::Instance)
570     Возвращает MakeShareable(new FSCSEditorTreeNodeInstanceAddedComponent(Owner, InComponent))
572   Иначе
574     Возвращает MakeShareable(new FSCSEditorTreeNodeInstancedInheritedComponent(Owner, InComponent))
579 Возвращает MakeShareable(new FSCSEditorTreeNodeComponent(InComponent))
```

<a id="sym-1045773"></a>

## FSCSEditorTreeNode::GetColorTintForIcon

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 582 · function

```
FSlateColor FSCSEditorTreeNode::GetColorTintForIcon(FSCSEditorTreeNodePtrType InNode)
```

AST · строки 582–608

```
584 Объявляет — const FLinearColor InheritedBlueprintComponentColor(0.08f, 0.35f, 0.6f);
585 Объявляет — const FLinearColor InstancedInheritedBlueprintComponentColor(0.08f, 0.35f, 0.6f);
586 Объявляет — const FLinearColor InheritedNativeComponentColor(0.7f, 0.9f, 0.7f);
587 Объявляет — const FLinearColor IntroducedHereColor(FLinearColor::White);
589 Если (InNode->IsInheritedComponent())
591   Если (InNode->IsNativeComponent())
593     Возвращает InheritedNativeComponentColor
595   Иначе
595     Если (InNode->IsInstancedComponent())
597       Возвращает InstancedInheritedBlueprintComponentColor
599     Иначе
601       Возвращает InheritedBlueprintComponentColor
604 Иначе
606   Возвращает IntroducedHereColor
```

<a id="sym-1045774"></a>

## FSCSEditorTreeNode::CloseOngoingCreateTransaction

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 610 · function

```
void FSCSEditorTreeNode::CloseOngoingCreateTransaction()
```

Передаёт управление OngoingCreateTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает OngoingCreateTransaction.Reset()
```

<a id="sym-1045775"></a>

## FSCSEditorTreeNode::FindChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 615 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindChild(const USCS_Node * InSCSNode,bool bRecursiveSearch,uint32 * OutDepth) const
```

AST · строки 615–642

```
617 Объявляет — FSCSEditorTreeNodePtrType Result;
620 Если (InSCSNode != NULL)
623   Цикл — for(int32 ChildIndex = 0; ChildIndex < Children.Num() && !Result.IsValid(); ++ChildIndex)
625     Если (InSCSNode == Children[ChildIndex]->GetSCSNode())
627       Записывает в Result значение Children[ChildIndex]
629     Иначе
629       Если (bRecursiveSearch)
631         Записывает в Result значение Children[ChildIndex]->FindChild(InSCSNode, true, OutDepth)
636 Если (OutDepth && Result.IsValid())
638   Обновляет *OutDepth операцией += с 1
641 Возвращает Result
```

<a id="sym-1045776"></a>

## FSCSEditorTreeNode::FindChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 644 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindChild(const UActorComponent * InComponentTemplate,bool bRecursiveSearch,uint32 * OutDepth) const
```

AST · строки 644–671

```
646 Объявляет — FSCSEditorTreeNodePtrType Result;
649 Если (InComponentTemplate != NULL)
652   Цикл — for(int32 ChildIndex = 0; ChildIndex < Children.Num() && !Result.IsValid(); ++ChildIndex)
654     Если (InComponentTemplate == Children[ChildIndex]->GetComponentTemplate())
656       Записывает в Result значение Children[ChildIndex]
658     Иначе
658       Если (bRecursiveSearch)
660         Записывает в Result значение Children[ChildIndex]->FindChild(InComponentTemplate, true, OutDepth)
665 Если (OutDepth && Result.IsValid())
667   Обновляет *OutDepth операцией += с 1
670 Возвращает Result
```

<a id="sym-1045777"></a>

## FSCSEditorTreeNode::FindChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 673 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNode::FindChild(const FName & InVariableOrInstanceName,bool bRecursiveSearch,uint32 * OutDepth) const
```

AST · строки 673–708

```
675 Объявляет — FSCSEditorTreeNodePtrType Result;
678 Если (InVariableOrInstanceName != NAME_None)
681   Цикл — for(int32 ChildIndex = 0; ChildIndex < Children.Num() && !Result.IsValid(); ++ChildIndex)
683     Объявляет — FName ItemName = Children[ChildIndex]->GetVariableName();
684     Если (ItemName == NAME_None && Children[ChildIndex]->GetNodeType() == ComponentNode)
686       Объявляет — UActorComponent* ComponentTemplateOrInstance = Children[ChildIndex]->GetComponentTemplate();
687       Вызывает check(ComponentTemplateOrInstance != nullptr)
688       Записывает в ItemName значение ComponentTemplateOrInstance->GetFName()
691     Если (InVariableOrInstanceName == ItemName)
693       Записывает в Result значение Children[ChildIndex]
695     Иначе
695       Если (bRecursiveSearch)
697         Записывает в Result значение Children[ChildIndex]->FindChild(InVariableOrInstanceName, true, OutDepth)
702 Если (OutDepth && Result.IsValid())
704   Обновляет *OutDepth операцией += с 1
707 Возвращает Result
```

<a id="sym-1045778"></a>

## FSCSEditorTreeNode::RemoveChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 710 · function

```
void FSCSEditorTreeNode::RemoveChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 710–724

```
713 Вызывает Children.Remove(InChildNodePtr)
714 Вызывает InChildNodePtr->ParentNodePtr.Reset()
715 Вызывает InChildNodePtr->RemoveMeAsChild()
718 Вызывает InChildNodePtr->ActorRootNodePtr.Reset()
720 Если (InChildNodePtr->IsFlaggedForFiltration())
722   Вызывает RefreshCachedChildFilterState(/*bUpdateParent =*/true)
```

<a id="sym-1045779"></a>

## FSCSEditorTreeNode::OnRequestRename

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 726 · function

```
void FSCSEditorTreeNode::OnRequestRename(TUniquePtr<FScopedTransaction> InOngoingCreateTransaction)
```

AST · строки 726–730

```
728 Записывает в OngoingCreateTransaction значение MoveTemp(InOngoingCreateTransaction)
729 Вызывает RenameRequestedDelegate.ExecuteIfBound()
```

<a id="sym-1045780"></a>

## FSCSEditorTreeNode::OnCompleteRename

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 732 · function

```
void FSCSEditorTreeNode::OnCompleteRename(const FText & InNewName)
```

Передаёт управление CloseOngoingCreateTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 732–736

```
735 Вызывает CloseOngoingCreateTransaction()
```

<a id="sym-1045781"></a>

## FSCSEditorTreeNode::GetOrCreateEditableObjectForBlueprint

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 738 · function

```
UObject * FSCSEditorTreeNode::GetOrCreateEditableObjectForBlueprint(UBlueprint * InBlueprint) const
```

AST · строки 738–746

```
740 Если (CanEdit())
742   Возвращает WeakObjectPtr.Get()
745 Возвращает nullptr
```

<a id="sym-1045782"></a>

## FSCSEditorTreeNodeComponentBase::GetVariableName

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 751 · function

```
FName FSCSEditorTreeNodeComponentBase::GetVariableName() const
```

AST · строки 751–778

```
753 Объявляет — FName VariableName = NAME_None;
755 Объявляет — USCS_Node* SCS_Node = GetSCSNode();
756 Объявляет — UActorComponent* ComponentTemplate = GetComponentTemplate();
758 Если (IsInstancedComponent() && (SCS_Node == nullptr) && (ComponentTemplate != nullptr))
760   Если (ComponentTemplate->GetOwner())
762     Записывает в SCS_Node значение FindSCSNodeForInstance(ComponentTemplate, ComponentTemplate->GetOwner()->GetClass())
766 Если (SCS_Node != NULL)
769   Записывает в VariableName значение SCS_Node->GetVariableName()
771 Иначе
771   Если (ComponentTemplate != NULL)
774     Записывает в VariableName значение FComponentEditorUtils::FindVariableNameGivenComponentInstance(ComponentTemplate)
777 Возвращает VariableName
```

<a id="sym-1045783"></a>

## FSCSEditorTreeNodeComponentBase::GetDisplayString

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 780 · function

```
FString FSCSEditorTreeNodeComponentBase::GetDisplayString() const
```

AST · строки 780–826

```
782 Объявляет — FName VariableName = GetVariableName();
783 Объявляет — UActorComponent* ComponentTemplate = GetComponentTemplate();
785 Объявляет — UBlueprint* Blueprint = GetBlueprint();
786 Объявляет — UClass* VariableOwner = (Blueprint != nullptr) ? *Blueprint->SkeletonGeneratedClass : nullptr;
787 Объявляет — FProperty* VariableProperty = FindFProperty<FProperty>(VariableOwner, VariableName);
789 Объявляет — bool const bHasValidVarName = (VariableName != NAME_None);
790 Объявляет — bool const bIsArrayVariable = bHasValidVarName && (VariableOwner != nullptr) && VariableProperty && VariableProperty->IsA<FArrayProperty>();
794 Если (bHasValidVarName && !bIsArrayVariable)
796   Если (IsNativeComponent() && GetDefault<UEditorStyleSettings>()->bShowNativeComponentNames)
798     Объявляет — FStringFormatNamedArguments Args;
799     Вызывает Args.Add(TEXT("VarName"), VariableProperty && VariableProperty->IsNative() ? VariableProperty->GetDisplayNameText().ToString() : VariableName.ToString())
800     Вызывает Args.Add(TEXT("CompName"), ComponentTemplate->GetName())
801     Возвращает FString::Format(TEXT("{VarName} ({CompName})"), Args)
803   Иначе
805     Возвращает VariableName.ToString()
808 Иначе
808   Если ( ComponentTemplate != nullptr )
810     Возвращает ComponentTemplate->GetFName().ToString()
812   Иначе
814     Объявляет — FString UnnamedString = LOCTEXT("UnnamedToolTip", "Unnamed").ToString();
815     Объявляет — FString NativeString = IsNativeComponent() ? LOCTEXT("NativeToolTip", "Native ").ToString() : TEXT("");
817     Если (ComponentTemplate != NULL)
819       Возвращает FString::Printf(TEXT("[%s %s%s]"), *UnnamedString, *NativeString, *ComponentTemplate->GetClass()->GetName())
821     Иначе
823       Возвращает FString::Printf(TEXT("[%s %s]"), *UnnamedString, *NativeString)
```

<a id="sym-1045784"></a>

## FSCSEditorTreeNodeComponentBase::CanReparent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 828 · function

```
bool FSCSEditorTreeNodeComponentBase::CanReparent() const
```

AST · строки 828–837

```
830 Если (FChildActorComponentEditorUtils::IsChildActorSubtreeNode(AsShared()))
833   Возвращает false
836 Возвращает !IsInheritedComponent() && !IsDefaultSceneRoot() && IsSceneComponent()
```

<a id="sym-1045785"></a>

## FSCSEditorTreeNodeComponentBase::GetBlueprint

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 839 · function

```
UBlueprint * FSCSEditorTreeNodeComponentBase::GetBlueprint() const
```

AST · строки 839–857

```
841 Если (const USCS_Node* SCS_Node = GetSCSNode())
843   Если (const USimpleConstructionScript* SCS = SCS_Node->GetSCS())
845     Возвращает SCS->GetBlueprint()
848 Иначе
848   Если (const UActorComponent* ActorComponent = GetObject<UActorComponent>())
850     Если (const AActor* Actor = ActorComponent->GetOwner())
852       Возвращает UBlueprint::GetBlueprintFromClass(Actor->GetClass())
856 Возвращает nullptr
```

<a id="sym-1045786"></a>

## FSCSEditorTreeNodeComponentBase::GetChildActorNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 859 · function

```
FSCSEditorChildActorNodePtrType FSCSEditorTreeNodeComponentBase::GetChildActorNode()
```

AST · строки 859–874

```
861 Если (!ChildActorNodePtr.IsValid() || ChildActorNodePtr->GetChildActorComponent() != GetObject<UActorComponent>())
863   Если (const UChildActorComponent* ChildActorComponent = GetObject<UChildActorComponent>())
865     Объявляет — AActor* ChildActor = IsInstanced() ? ChildActorComponent->GetChildActor() : ChildActorComponent->GetChildActorTemplate();
866     Записывает в ChildActorNodePtr значение MakeShareable(new FSCSEditorTreeNodeChildActor(ChildActor))
868     Вызывает check(ChildActorNodePtr.IsValid())
869     Вызывает ChildActorNodePtr->SetOwnerNode(this->AsShared())
873 Возвращает ChildActorNodePtr
```

<a id="sym-1045787"></a>

## FSCSEditorTreeNodeComponentBase::MatchesFilterType

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 876 · function

```
bool FSCSEditorTreeNodeComponentBase::MatchesFilterType(const UClass * InFilterType) const
```

AST · строки 876–892

```
878 Вызывает check(InFilterType)
880 Если (const UActorComponent* ComponentObject = GetObject<UActorComponent>())
882   Объявляет — const UClass* ComponentClass = ComponentObject->GetClass();
883   Вызывает check(ComponentClass)
885   Если (ComponentClass->IsChildOf(InFilterType))
887     Возвращает true
891 Возвращает false
```

<a id="sym-1045788"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::FSCSEditorTreeNodeInstancedInheritedComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 897 · function

```
FSCSEditorTreeNodeInstancedInheritedComponent::FSCSEditorTreeNodeInstancedInheritedComponent(AActor * Owner,UActorComponent * ComponentInstance)
```

AST · строки 897–904

```
899 Вызывает check(ComponentInstance != nullptr)
901 Записывает в InstancedComponentOwnerPtr значение Owner
903 Вызывает SetObject(ComponentInstance)
```

<a id="sym-1045789"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsNativeComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 906 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::IsNativeComponent() const
```

AST · строки 906–916

```
908 Если (UActorComponent* Template = GetComponentTemplate())
910   Возвращает Template->CreationMethod == EComponentCreationMethod::Native
912 Иначе
914   Возвращает false
```

<a id="sym-1045790"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsRootComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 918 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::IsRootComponent() const
```

AST · строки 918–931

```
920 Объявляет — UActorComponent* Template = GetComponentTemplate();
922 Если (AActor* OwnerActor = InstancedComponentOwnerPtr.Get())
924   Если (OwnerActor->GetRootComponent() == Template)
926     Возвращает true
930 Возвращает false
```

<a id="sym-1045791"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsInheritedSCSNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 933 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::IsInheritedSCSNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 933–936

```
935 Возвращает false
```

<a id="sym-1045792"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::IsDefaultSceneRoot

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 938 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::IsDefaultSceneRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 938–941

```
940 Возвращает false
```

<a id="sym-1045793"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::CanEdit

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 943 · function

```
bool FSCSEditorTreeNodeInstancedInheritedComponent::CanEdit() const
```

AST · строки 943–947

```
945 Объявляет — UActorComponent* Template = GetComponentTemplate();
946 Возвращает (Template ? Template->IsEditableWhenInherited() : false)
```

<a id="sym-1045794"></a>

## FSCSEditorTreeNodeInstancedInheritedComponent::GetDisplayName

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 949 · function

```
FText FSCSEditorTreeNodeInstancedInheritedComponent::GetDisplayName() const
```

AST · строки 949–958

```
951 Объявляет — FName VariableName = GetVariableName();
952 Если (VariableName != NAME_None)
954   Возвращает FText::FromName(VariableName)
957 Возвращает FText::GetEmpty()
```

<a id="sym-1045795"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::FSCSEditorTreeNodeInstanceAddedComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 963 · function

```
FSCSEditorTreeNodeInstanceAddedComponent::FSCSEditorTreeNodeInstanceAddedComponent(AActor * Owner,UActorComponent * InComponentTemplate)
```

AST · строки 963–969

```
965 Вызывает check(InComponentTemplate)
966 Записывает в InstancedComponentName значение InComponentTemplate->GetFName()
967 Записывает в InstancedComponentOwnerPtr значение Owner
968 Вызывает SetObject(InComponentTemplate)
```

<a id="sym-1045796"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::IsRootComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 971 · function

```
bool FSCSEditorTreeNodeInstanceAddedComponent::IsRootComponent() const
```

AST · строки 971–987

```
973 Объявляет — bool bIsRoot = true;
974 Объявляет — UActorComponent* Template = GetComponentTemplate();
976 Если (Template != NULL)
978   Объявляет — AActor* CDO = Template->GetOwner();
979   Если (CDO != NULL)
982     Записывает в bIsRoot значение (Template == CDO->GetRootComponent())
986 Возвращает bIsRoot
```

<a id="sym-1045797"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::IsDefaultSceneRoot

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 989 · function

```
bool FSCSEditorTreeNodeInstanceAddedComponent::IsDefaultSceneRoot() const
```

AST · строки 989–997

```
991 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(GetComponentTemplate()))
993   Возвращает SceneComponent->GetFName() == USceneComponent::GetDefaultSceneRootVariableName()
996 Возвращает false
```

<a id="sym-1045798"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayString

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 999 · function

```
FString FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayString() const
```

Возвращает результат InstancedComponentName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1002

```
1001 Возвращает InstancedComponentName.ToString()
```

<a id="sym-1045799"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayName

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1004 · function

```
FText FSCSEditorTreeNodeInstanceAddedComponent::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами InstancedComponentName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1004–1007

```
1006 Возвращает FText::FromName(InstancedComponentName)
```

<a id="sym-1045800"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::RemoveMeAsChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1009 · function

```
void FSCSEditorTreeNodeInstanceAddedComponent::RemoveMeAsChild()
```

AST · строки 1009–1017

```
1011 Объявляет — USceneComponent* ChildInstance = Cast<USceneComponent>(GetComponentTemplate());
1012 Если (ensure(ChildInstance))
1015   Вызывает ChildInstance->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1045801"></a>

## FSCSEditorTreeNodeInstanceAddedComponent::OnCompleteRename

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1019 · function

```
void FSCSEditorTreeNodeInstanceAddedComponent::OnCompleteRename(const FText & InNewName)
```

AST · строки 1019–1051

```
1022 Объявляет — TUniquePtr<FScopedTransaction> ScopedCreateTransaction(MoveTemp(OngoingCreateTransaction));
1025 Объявляет — FScopedTransaction TransactionContext(LOCTEXT("RenameComponentVariable", "Rename Component Variable"));
1027 Объявляет — UActorComponent* ComponentInstance = GetComponentTemplate();
1028 Если (ComponentInstance == nullptr)
1030   Завершает вызов без значения
1033 Объявляет — ERenameFlags RenameFlags = REN_DontCreateRedirectors;
1036 Объявляет — FString NewNameAsString = InNewName.ToString();
1037 Если (StaticFindObject(UObject::StaticClass(), ComponentInstance->GetOuter(), *NewNameAsString) == nullptr)
1039   Вызывает ComponentInstance->Rename(*NewNameAsString, nullptr, RenameFlags)
1040   Записывает в InstancedComponentName значение *NewNameAsString
1042 Иначе
1044   Объявляет — UObject* Collision = StaticFindObject(UObject::StaticClass(), ComponentInstance->GetOuter(), *NewNameAsString);
1045   Если (Collision != ComponentInstance)
1048     Записывает в InstancedComponentName значение ComponentInstance->GetFName()
```

<a id="sym-1045802"></a>

## FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1057 · function

```
FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent(USCS_Node * InSCSNode,bool bInIsInheritedSCS)
```

AST · строки 1057–1062

```
1058 Инициализирует — : bIsInheritedSCS(bInIsInheritedSCS) , SCSNodePtr(InSCSNode)
1061 Вызывает SetObject(( InSCSNode != nullptr ) ? InSCSNode->ComponentTemplate : nullptr)
```

<a id="sym-1045803"></a>

## FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1064 · function

```
FSCSEditorTreeNodeComponent::FSCSEditorTreeNodeComponent(UActorComponent * InComponentTemplate)
```

AST · строки 1064–1076

```
1065 Инициализирует — : bIsInheritedSCS(false) , SCSNodePtr(nullptr)
1068 Вызывает check(InComponentTemplate != nullptr)
1070 Вызывает SetObject(InComponentTemplate)
1071 Объявляет — AActor* Owner = InComponentTemplate->GetOwner();
1072 Если (Owner != nullptr)
1074   Вызывает ensureMsgf(Owner->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject), TEXT("Use a different node class for instanced components"))
```

<a id="sym-1045804"></a>

## FSCSEditorTreeNodeComponent::IsNativeComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1078 · function

```
bool FSCSEditorTreeNodeComponent::IsNativeComponent() const
```

AST · строки 1078–1081

```
1080 Возвращает GetSCSNode() == NULL && GetComponentTemplate() != NULL
```

<a id="sym-1045805"></a>

## FSCSEditorTreeNodeComponent::IsRootComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1083 · function

```
bool FSCSEditorTreeNodeComponent::IsRootComponent() const
```

AST · строки 1083–1109

```
1085 Объявляет — bool bIsRoot = true;
1086 Объявляет — USCS_Node* SCS_Node = GetSCSNode();
1087 Объявляет — UActorComponent* ComponentTemplate = GetComponentTemplate();
1089 Если (SCS_Node != NULL)
1091   Объявляет — USimpleConstructionScript* SCS = SCS_Node->GetSCS();
1092   Если (SCS != NULL)
1095     Записывает в bIsRoot значение SCS->GetRootNodes().Contains(SCS_Node) && SCS_Node->ParentComponentOrVariableName == NAME_None
1098 Иначе
1098   Если (ComponentTemplate != NULL)
1100     Объявляет — AActor* CDO = ComponentTemplate->GetOwner();
1101     Если (CDO != NULL)
1104       Записывает в bIsRoot значение (ComponentTemplate == CDO->GetRootComponent())
1108 Возвращает bIsRoot
```

<a id="sym-1045806"></a>

## FSCSEditorTreeNodeComponent::IsInheritedSCSNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1111 · function

```
bool FSCSEditorTreeNodeComponent::IsInheritedSCSNode() const
```

AST · строки 1111–1114

```
1113 Возвращает bIsInheritedSCS
```

<a id="sym-1045807"></a>

## FSCSEditorTreeNodeComponent::IsDefaultSceneRoot

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1116 · function

```
bool FSCSEditorTreeNodeComponent::IsDefaultSceneRoot() const
```

AST · строки 1116–1128

```
1118 Если (USCS_Node* SCS_Node = GetSCSNode())
1120   Объявляет — USimpleConstructionScript* SCS = SCS_Node->GetSCS();
1121   Если (SCS != nullptr)
1123     Возвращает SCS_Node == SCS->GetDefaultSceneRootNode()
1127 Возвращает false
```

<a id="sym-1045808"></a>

## FSCSEditorTreeNodeComponent::CanEdit

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1130 · function

```
bool FSCSEditorTreeNodeComponent::CanEdit() const
```

AST · строки 1130–1145

```
1132 Объявляет — bool bCanEdit = false;
1134 Если (!IsNativeComponent())
1136   Объявляет — USCS_Node* SCS_Node = GetSCSNode();
1137   Записывает в bCanEdit значение (SCS_Node != nullptr)
1139 Иначе
1139   Если (UActorComponent* ComponentTemplate = GetComponentTemplate())
1141     Записывает в bCanEdit значение (FComponentEditorUtils::GetPropertyForEditableNativeComponent(ComponentTemplate) != nullptr)
1144 Возвращает bCanEdit
```

<a id="sym-1045809"></a>

## FSCSEditorTreeNodeComponent::GetDisplayName

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1147 · function

```
FText FSCSEditorTreeNodeComponent::GetDisplayName() const
```

AST · строки 1147–1155

```
1149 Объявляет — FName VariableName = GetVariableName();
1150 Если (VariableName != NAME_None)
1152   Возвращает FText::FromName(VariableName)
1154 Возвращает FText::GetEmpty()
```

<a id="sym-1045810"></a>

## FSCSEditorTreeNodeComponent::GetSCSNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1157 · function

```
class:USCS_Node * FSCSEditorTreeNodeComponent::GetSCSNode() const
```

Возвращает результат SCSNodePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1160

```
1159 Возвращает SCSNodePtr.Get()
```

<a id="sym-1045811"></a>

## FSCSEditorTreeNodeComponent::GetOrCreateEditableObjectForBlueprint

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1162 · function

```
UObject * FSCSEditorTreeNodeComponent::GetOrCreateEditableObjectForBlueprint(UBlueprint * InBlueprint) const
```

AST · строки 1162–1170

```
1164 Если (CanEdit() && !IsNativeComponent() && IsInheritedSCSNode())
1166   Возвращает INTERNAL_GetOverridenComponentTemplate(InBlueprint)
1169 Возвращает FSCSEditorTreeNode::GetOrCreateEditableObjectForBlueprint(InBlueprint)
```

<a id="sym-1045812"></a>

## FSCSEditorTreeNode::FindComponentInstanceInActor

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1172 · function

```
UActorComponent * FSCSEditorTreeNode::FindComponentInstanceInActor(const AActor * InActor) const
```

AST · строки 1172–1208

```
1174 Объявляет — USCS_Node* SCS_Node = GetSCSNode();
1175 Объявляет — UActorComponent* ComponentTemplate = GetComponentTemplate();
1177 Объявляет — UActorComponent* ComponentInstance = NULL;
1178 Если (InActor != NULL)
1180   Если (SCS_Node != NULL)
1182     Объявляет — FName VariableName = SCS_Node->GetVariableName();
1183     Если (VariableName != NAME_None)
1185       Объявляет — UWorld* World = InActor->GetWorld();
1186       Объявляет — FObjectPropertyBase* Property = FindFProperty<FObjectPropertyBase>(InActor->GetClass(), VariableName);
1187       Если (Property != NULL)
1190         Записывает в ComponentInstance значение Cast<UActorComponent>(Property->GetObjectPropertyValue_InContainer(InActor))
1192       Иначе
1192         Если (World != nullptr && World->WorldType == EWorldType::EditorPreview)
1195           Записывает в ComponentInstance значение SCS_Node->EditorComponentInstance.Get()
1199   Иначе
1199     Если (ComponentTemplate != NULL)
1201       Объявляет — TInlineComponentArray<UActorComponent*> Components;
1202       Вызывает InActor->GetComponents(Components)
1203       Записывает в ComponentInstance значение FComponentEditorUtils::FindMatchingComponent(ComponentTemplate, Components)
1207 Возвращает ComponentInstance
```

<a id="sym-1045813"></a>

## FSCSEditorTreeNodeComponent::OnCompleteRename

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1210 · function

```
void FSCSEditorTreeNodeComponent::OnCompleteRename(const FText & InNewName)
```

AST · строки 1210–1219

```
1213 Объявляет — TUniquePtr<FScopedTransaction> ScopedOngoingCreateTransaction(MoveTemp(OngoingCreateTransaction));
1216 Объявляет — FScopedTransaction RenameTransaction(LOCTEXT("RenameComponentVariable", "Rename Component Variable"));
1218 Вызывает FBlueprintEditorUtils::RenameComponentMemberVariable(GetBlueprint(), GetSCSNode(), FName(*InNewName.ToString()))
```

<a id="sym-1045814"></a>

## FSCSEditorTreeNodeComponent::RemoveMeAsChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1221 · function

```
void FSCSEditorTreeNodeComponent::RemoveMeAsChild()
```

AST · строки 1221–1238

```
1224 Если (FChildActorComponentEditorUtils::IsChildActorSubtreeNode(AsShared()))
1226   Завершает вызов без значения
1230 Если (USCS_Node* SCS_ChildNode = GetSCSNode())
1232   Объявляет — USimpleConstructionScript* SCS = SCS_ChildNode->GetSCS();
1233   Если (SCS != NULL)
1235     Вызывает SCS->RemoveNode(SCS_ChildNode)
```

<a id="sym-1045815"></a>

## FSCSEditorTreeNodeComponent::INTERNAL_GetOverridenComponentTemplate

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1240 · function

```
UActorComponent * FSCSEditorTreeNodeComponent::INTERNAL_GetOverridenComponentTemplate(UBlueprint * Blueprint) const
```

AST · строки 1240–1265

```
1242 Объявляет — UActorComponent* OverriddenComponent = nullptr;
1244 Объявляет — FComponentKey Key(GetSCSNode());
1246 Объявляет — const bool bBlueprintCanOverrideComponentFromKey = Key.IsValid() && Blueprint && Blueprint->ParentClass && Blueprint->ParentClass->IsChildOf(Key.GetComponentOwner());
1251 Если (bBlueprintCanOverrideComponentFromKey)
1253   Объявляет — const bool bCreateIfNecessary = true;
1254   Объявляет — UInheritableComponentHandler* InheritableComponentHandler = Blueprint->GetInheritableComponentHandler(bCreateIfNecessary);
1255   Если (InheritableComponentHandler)
1257     Записывает в OverriddenComponent значение InheritableComponentHandler->GetOverridenComponentTemplate(Key)
1258     Если (!OverriddenComponent && bCreateIfNecessary)
1260       Записывает в OverriddenComponent значение InheritableComponentHandler->CreateOverridenComponentTemplate(Key)
1264 Возвращает OverriddenComponent
```

<a id="sym-1045816"></a>

## FSCSEditorTreeNodeActorBase::GetOwnerNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1270 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNodeActorBase::GetOwnerNode() const
```

AST · строки 1270–1273

```
1272 Возвращает OwnerNodePtr
```

<a id="sym-1045817"></a>

## FSCSEditorTreeNodeActorBase::SetOwnerNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1275 · function

```
void FSCSEditorTreeNodeActorBase::SetOwnerNode(FSCSEditorTreeNodePtrType NewOwnerNode)
```

Выполняет присваивание OwnerNodePtr из NewOwnerNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1275–1278

```
1277 Записывает в OwnerNodePtr значение NewOwnerNode
```

<a id="sym-1045818"></a>

## FSCSEditorTreeNodeActorBase::GetSceneRootNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1280 · function

```
FSCSEditorTreeNodePtrType FSCSEditorTreeNodeActorBase::GetSceneRootNode() const
```

AST · строки 1280–1283

```
1282 Возвращает SceneRootNodePtr
```

<a id="sym-1045819"></a>

## FSCSEditorTreeNodeActorBase::SetSceneRootNode

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1285 · function

```
void FSCSEditorTreeNodeActorBase::SetSceneRootNode(FSCSEditorTreeNodePtrType NewSceneRootNode)
```

AST · строки 1285–1298

```
1287 Если (SceneRootNodePtr.IsValid())
1289   Вызывает ComponentNodes.Remove(SceneRootNodePtr)
1292 Записывает в SceneRootNodePtr значение NewSceneRootNode
1294 Если (!ComponentNodes.Contains(SceneRootNodePtr))
1296   Вызывает ComponentNodes.Add(SceneRootNodePtr)
```

<a id="sym-1045820"></a>

## FSCSEditorTreeNodeActorBase::GetComponentNodes

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1300 · function

```
const TArray<FSCSEditorTreeNodePtrType> & FSCSEditorTreeNodeActorBase::GetComponentNodes() const
```

Границы Ctags · строки 1300–1303

```
1302 Возвращает ComponentNodes
```

<a id="sym-1045821"></a>

## FSCSEditorTreeNodeActorBase::GetNodeID

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1305 · function

```
FName FSCSEditorTreeNodeActorBase::GetNodeID() const
```

AST · строки 1305–1312

```
1307 Если (const AActor* Actor = GetObject<AActor>())
1309   Возвращает Actor->GetFName()
1311 Возвращает NAME_None
```

<a id="sym-1045822"></a>

## FSCSEditorTreeNodeActorBase::IsInstanced

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1314 · function

```
bool FSCSEditorTreeNodeActorBase::IsInstanced() const
```

AST · строки 1314–1322

```
1316 Если (const AActor* Actor = GetObject<AActor>())
1318   Возвращает !Actor->IsTemplate()
1321 Возвращает false
```

<a id="sym-1045823"></a>

## FSCSEditorTreeNodeActorBase::AddChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1324 · function

```
void FSCSEditorTreeNodeActorBase::AddChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 1324–1336

```
1326 Если (InChildNodePtr.IsValid() && InChildNodePtr->IsComponentNode())
1328   Вызывает ComponentNodes.Add(InChildNodePtr)
1329   Если (!SceneRootNodePtr.IsValid() && InChildNodePtr->IsSceneComponent())
1331     Вызывает SetSceneRootNode(InChildNodePtr)
1335 Вызывает Super::AddChild(InChildNodePtr)
```

<a id="sym-1045824"></a>

## FSCSEditorTreeNodeActorBase::RemoveChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1338 · function

```
void FSCSEditorTreeNodeActorBase::RemoveChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 1338–1350

```
1340 Если (InChildNodePtr.IsValid() && InChildNodePtr->IsComponentNode())
1342   Вызывает ComponentNodes.Remove(InChildNodePtr)
1343   Если (InChildNodePtr == SceneRootNodePtr)
1345     Вызывает SceneRootNodePtr.Reset()
1349 Вызывает Super::RemoveChild(InChildNodePtr)
```

<a id="sym-1045825"></a>

## FSCSEditorTreeNodeActorBase::GetBlueprint

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1352 · function

```
UBlueprint * FSCSEditorTreeNodeActorBase::GetBlueprint() const
```

AST · строки 1352–1360

```
1354 Если (const AActor* Actor = GetObject<AActor>())
1356   Возвращает UBlueprint::GetBlueprintFromClass(Actor->GetClass())
1359 Возвращает nullptr
```

<a id="sym-1045826"></a>

## FSCSEditorTreeNodeRootActor::OnCompleteRename

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1365 · function

```
void FSCSEditorTreeNodeRootActor::OnCompleteRename(const FText & InNewName)
```

AST · строки 1365–1378

```
1367 Если (AActor* Actor = GetMutableObject<AActor>())
1369   Если (Actor->IsActorLabelEditable() && !InNewName.ToString().Equals(Actor->GetActorLabel(), ESearchCase::CaseSensitive))
1371     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SCSEditorRenameActorTransaction", "Rename Actor"));
1372     Вызывает FActorLabelUtilities::RenameExistingActor(Actor, InNewName.ToString())
1377 Вызывает CloseOngoingCreateTransaction()
```

<a id="sym-1045827"></a>

## FSCSEditorTreeNodeRootActor::AddChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1380 · function

```
void FSCSEditorTreeNodeRootActor::AddChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 1380–1410

```
1382 Если (InChildNodePtr.IsValid() && InChildNodePtr->IsComponentNode())
1384   Объявляет — TSharedPtr<FSCSEditorTreeNodeSeparator> NewSeparatorNodePtr;
1385   Объявляет — const bool bIsSceneComponentNode = InChildNodePtr->IsSceneComponent();
1388   Если (bIsSceneComponentNode && !SceneComponentSeparatorNodePtr.IsValid())
1390     Записывает в NewSeparatorNodePtr значение MakeShareable(new FSCSEditorTreeNodeSeparator())
1392     Записывает в SceneComponentSeparatorNodePtr значение NewSeparatorNodePtr
1394   Иначе
1394     Если (!bIsSceneComponentNode && !NonSceneComponentSeparatorNodePtr.IsValid())
1396       Записывает в NewSeparatorNodePtr значение MakeShareable(new FSCSEditorTreeNodeSeparator())
1397       Вызывает NewSeparatorNodePtr->AddFilteredComponentType(USceneComponent::StaticClass())
1399       Записывает в NonSceneComponentSeparatorNodePtr значение NewSeparatorNodePtr
1402   Если (NewSeparatorNodePtr.IsValid())
1404     Вызывает FSCSEditorTreeNodeActorBase::AddChild(NewSeparatorNodePtr)
1405     Вызывает NewSeparatorNodePtr->RefreshFilteredState(CachedFilterType, CachedFilterTerms, false)
1409 Вызывает FSCSEditorTreeNodeActorBase::AddChild(InChildNodePtr)
```

<a id="sym-1045828"></a>

## FSCSEditorTreeNodeRootActor::RemoveChild

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1412 · function

```
void FSCSEditorTreeNodeRootActor::RemoveChild(FSCSEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 1412–1443

```
1414 Объявляет — const TArray<FSCSEditorTreeNodePtrType>& ComponentNodePtrs = GetComponentNodes();
1415 Объявляет — const int32 IndexOfFirstSceneComponent = ComponentNodePtrs.IndexOfByPredicate([](const FSCSEditorTreeNodePtrType& NodePtr) { return NodePtr->IsSceneComponent(); });
1421 Объявляет — TSharedPtr<FSCSEditorTreeNodeSeparator> SceneComponentSeparatorNodeSharedPtr = SceneComponentSeparatorNodePtr.Pin();
1422 Если (IndexOfFirstSceneComponent == -1 && SceneComponentSeparatorNodeSharedPtr.IsValid())
1424   Вызывает FSCSEditorTreeNodeActorBase::RemoveChild(SceneComponentSeparatorNodeSharedPtr)
1428 Объявляет — const int32 IndexOfFirstNonSceneComponent = ComponentNodePtrs.IndexOfByPredicate([](const FSCSEditorTreeNodePtrType& NodePtr) { return !NodePtr->IsSceneComponent(); });
1434 Объявляет — TSharedPtr<FSCSEditorTreeNodeSeparator> NonSceneComponentSeparatorNodeSharedPtr = NonSceneComponentSeparatorNodePtr.Pin();
1436 Если (IndexOfFirstNonSceneComponent == -1 && NonSceneComponentSeparatorNodeSharedPtr.IsValid())
1438   Вызывает FSCSEditorTreeNodeActorBase::RemoveChild(NonSceneComponentSeparatorNodeSharedPtr)
1442 Вызывает FSCSEditorTreeNodeActorBase::RemoveChild(InChildNodePtr)
```

<a id="sym-1045829"></a>

## FSCSEditorTreeNodeRootActor::RemoveChild::__anon663b20d50102

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1416 · function

```
FSCSEditorTreeNodeRootActor::RemoveChild::__anon663b20d50102(const FSCSEditorTreeNodePtrType& NodePtr)
```

Лямбда AST · строки 1416–1418

```
1415 Захват лямбды — []
1417 Возвращает NodePtr->IsSceneComponent()
```

<a id="sym-1045830"></a>

## FSCSEditorTreeNodeRootActor::RemoveChild::__anon663b20d50202

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1429 · function

```
FSCSEditorTreeNodeRootActor::RemoveChild::__anon663b20d50202(const FSCSEditorTreeNodePtrType& NodePtr)
```

Лямбда AST · строки 1429–1431

```
1428 Захват лямбды — []
1430 Возвращает !NodePtr->IsSceneComponent()
```

<a id="sym-1045831"></a>

## FSCSEditorTreeNodeRootActor::RefreshFilteredState

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1445 · function

```
bool FSCSEditorTreeNodeRootActor::RefreshFilteredState(const UClass * InFilterType,const TArray<FString> & InFilterTerms,bool bRecursive)
```

AST · строки 1445–1451

```
1447 Записывает в CachedFilterType значение InFilterType
1448 Записывает в CachedFilterTerms значение InFilterTerms
1450 Возвращает FSCSEditorTreeNodeActorBase::RefreshFilteredState(InFilterType, InFilterTerms, bRecursive)
```

<a id="sym-1045832"></a>

## FSCSEditorTreeNodeChildActor::IsFlaggedForFiltration

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1456 · function

```
bool FSCSEditorTreeNodeChildActor::IsFlaggedForFiltration() const
```

AST · строки 1456–1475

```
1459 Перебор — for (const FSCSEditorTreeNodePtrType& Child : GetChildren())
1461   Если (!Child->IsFlaggedForFiltration())
1463     Возвращает false
1467 Объявляет — FSCSEditorTreeNodePtrType OwnerNode = GetOwnerNode();
1468 Если (OwnerNode.IsValid())
1471   Возвращает OwnerNode->IsFlaggedForFiltration()
1474 Возвращает false
```

<a id="sym-1045833"></a>

## FSCSEditorTreeNodeChildActor::GetChildActorComponent

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1477 · function

```
UChildActorComponent * FSCSEditorTreeNodeChildActor::GetChildActorComponent() const
```

AST · строки 1477–1486

```
1479 Объявляет — FSCSEditorTreeNodePtrType OwnerNode = GetOwnerNode();
1480 Если (OwnerNode.IsValid())
1482   Возвращает Cast<UChildActorComponent>(OwnerNode->GetComponentTemplate())
1485 Возвращает nullptr
```

<a id="sym-1045834"></a>

## FSCSEditorTreeNodeSeparator::MatchesFilterType

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1491 · function

```
bool FSCSEditorTreeNodeSeparator::MatchesFilterType(const UClass * InFilterType) const
```

AST · строки 1491–1505

```
1493 Вызывает check(InFilterType)
1495 Перебор — for (const UClass* FilteredType : FilteredTypes)
1498   Если (InFilterType->IsChildOf(FilteredType))
1500     Возвращает false
1504 Возвращает true
```

<a id="sym-1045835"></a>

## FSCSEditorTreeNodeSeparator::AddFilteredComponentType

Source/Editor/Kismet/Private/SSCSEditor.cpp, строка 1507 · function

```
void FSCSEditorTreeNodeSeparator::AddFilteredComponentType(const TSubclassOf<UActorComponent> & InFilterType)
```

AST · строки 1507–1513

```
1509 Если (const UClass* FilterType = InFilterType.Get())
1511   Вызывает FilteredTypes.Add(FilterType)
```

<a id="sym-1045836"></a>

## UE::SCSEditor::Private::IsViewModeSupported

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 63 · function

```
bool UE::SCSEditor::Private::IsViewModeSupported(EViewModeIndex InViewModeIndex)
```

AST · строки 63–82

```
65 Выбор ветви — switch (InViewModeIndex)
67   Ветка VMI_Unlit
68   Ветка VMI_Lit
69   Ветка VMI_BrushWireframe
70   Ветка VMI_ReflectionOverride
71   Ветка VMI_CollisionPawn
72   Ветка VMI_CollisionVisibility
73   Ветка VMI_PathTracing
74   Ветка VMI_Clay
75   Ветка VMI_Zebra
76   Ветка VMI_FrontBackFace
77   Ветка VMI_RandomColor
78     Возвращает true
79   Ветка default
80     Возвращает false
```

<a id="sym-1045837"></a>

## UE::SCSEditor::Private::DoesViewModeMenuShowSection

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 84 · function

```
bool UE::SCSEditor::Private::DoesViewModeMenuShowSection(UE::UnrealEd::EHidableViewModeMenuSections)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–87

```
86 Возвращает false
```

<a id="sym-1045838"></a>

## SSCSEditorViewport::Construct

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 95 · function

```
void SSCSEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 95–136

```
97 Записывает в bIsActiveTimerRegistered значение false
100 Записывает в BlueprintEditorPtr значение InArgs._BlueprintEditor
103 Записывает в ModeTools значение InArgs._ModeTools
105 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
108 Если (ViewportClient.IsValid())
110   Объявляет — UWorld* World = ViewportClient->GetPreviewScene()->GetWorld();
111   Если (World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
113     Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
118 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
119 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { if(ViewportClient.IsValid()) { UWorld* World = ViewportClient->GetPreviewScene()->GetWorld(); if (World != nullptr) { World->ShaderPlatformChanged(NewShaderPlatform); // Refresh the preview scene. Don't change the camera. RequestRefresh(false); } } })
135 Вызывает RequestRefresh(true)
```

<a id="sym-1045839"></a>

## SSCSEditorViewport::Construct::__anon839270d50102

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 120 · function

```
SSCSEditorViewport::Construct::__anon839270d50102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 120–132

```
119 Захват лямбды — [this]
121 Если (ViewportClient.IsValid())
123   Объявляет — UWorld* World = ViewportClient->GetPreviewScene()->GetWorld();
124   Если (World != nullptr)
126     Вызывает World->ShaderPlatformChanged(NewShaderPlatform)
129     Вызывает RequestRefresh(false)
```

<a id="sym-1045840"></a>

## SSCSEditorViewport::~SSCSEditorViewport

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 138 · function

```
SSCSEditorViewport::~SSCSEditorViewport()
```

AST · строки 138–142

```
140 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
141 Вызывает Editor->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
```

<a id="sym-1045841"></a>

## SSCSEditorViewport::IsVisible

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 144 · function

```
bool SSCSEditorViewport::IsVisible() const
```

AST · строки 144–148

```
147 Возвращает ViewportWidget.IsValid() && SEditorViewport::IsVisible()
```

<a id="sym-1045842"></a>

## SSCSEditorViewport::MakeEditorViewportClient

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 150 · function

```
TSharedRef<FEditorViewportClient> SSCSEditorViewport::MakeEditorViewportClient()
```

AST · строки 150–161

```
152 Объявляет — FPreviewScene* PreviewScene = BlueprintEditorPtr.Pin()->GetPreviewScene();
155 Записывает в ViewportClient значение MakeShareable(new FSCSEditorViewportClient(BlueprintEditorPtr, PreviewScene, SharedThis(this), ModeTools.Get()))
156 Вызывает ViewportClient->SetRealtime(true)
157 Записывает в ViewportClient->bSetListenerPosition значение false
158 Вызывает ViewportClient->VisibilityDelegate.BindSP(this, &SSCSEditorViewport::IsVisible)
160 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-1045843"></a>

## SSCSEditorViewport::BuildViewportToolbar

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 163 · function

```
TSharedPtr<SWidget> SSCSEditorViewport::BuildViewportToolbar()
```

AST · строки 163–305

```
166 Объявляет — const FName ViewportToolbarName = "SCSEditor.ViewportToolbar";
167 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
169   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
173   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
177   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
179   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateTransformsSubmenu())
180   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
185   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
186   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
191   Объявляет — UE::UnrealEd::FViewportCameraMenuOptions CameraMenuOptions;
192   Вызывает CameraMenuOptions.ShowAll()
193   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(CameraMenuOptions))
195   Объявляет — const FName SubmenuName = UToolMenus::JoinMenuPaths(ViewportToolbarName, "Camera");
196   Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(SubmenuName);
197   Объявляет — FToolMenuSection& MovementSection = Submenu->FindOrAddSection("Movement");
198   Вызывает MovementSection.AddMenuEntry(FBlueprintEditorCommands::Get().ResetCamera)
205   Объявляет — const FName ParentSubmenuName = "UnrealEd.ViewportToolbar.View";
207   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
209     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
213   Вызывает UToolMenus::Get()->RegisterMenu("SCSEditor.ViewportToolbar.ViewModes", ParentSubmenuName)
216   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
221   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
226   Объявляет — FToolMenuEntry PerfSubmenu = FToolMenuEntry::InitSubMenu( "PerformanceAndScalability", LOCTEXT("PerformanceAndScalabilityLabel", "Performance and Scalability"), LOCTEXT("PerformanceAndScalabilityTooltip", "Performance and Scalability tools tied to this viewport"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None); UnnamedSection.AddEntry(UE::UnrealEd::CreateToggleRealtimeEntry()); if (const UUnrealEdViewportToolbarContext* Context = Submenu->FindContext<UUnrealEdViewportToolbarContext>()) { UnnamedSection.AddEntry(UE::UnrealEd::CreateRemoveRealtimeOverrideEntry(Context->Viewport)); } } ) );
244   Записывает в PerfSubmenu.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Scalability")
245   Записывает в PerfSubmenu.ToolBarData.LabelOverride значение FText()
246   Записывает в PerfSubmenu.ToolBarData.ResizeParams.ClippingPriority значение 800
247   Вызывает RightSection.AddEntry(PerfSubmenu)
252 Объявляет — FToolMenuContext ViewportToolbarContext;
254 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
258 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
259 Записывает в ContextObject->Viewport значение SharedThis(this)
262 Объявляет — const TArray<FEngineShowFlags::EShowFlag> ExcludedShowFlags { FEngineShowFlags::EShowFlag::SF_Atmosphere, FEngineShowFlags::EShowFlag::SF_BSP, FEngineShowFlags::EShowFlag::SF_Cloud, FEngineShowFlags::EShowFlag::SF_Fog, FEngineShowFlags::EShowFlag::SF_Landscape, FEngineShowFlags::EShowFlag::SF_MediaPlanes, FEngineShowFlags::EShowFlag::SF_Navigation, };
272 Вызывает ContextObject->ExcludedShowMenuFlags.Append(ExcludedShowFlags)
274 Объявляет — const TArray<EShowFlagGroup> ExcludedShowGroupFlags { EShowFlagGroup::SFG_PostProcess, EShowFlagGroup::SFG_LightTypes, EShowFlagGroup::SFG_LightingComponents, EShowFlagGroup::SFG_LightingFeatures, EShowFlagGroup::SFG_Lumen, EShowFlagGroup::SFG_MegaLights, EShowFlagGroup::SFG_Nanite, EShowFlagGroup::SFG_Developer, EShowFlagGroup::SFG_Visualize, EShowFlagGroup::SFG_Advanced, EShowFlagGroup::SFG_Custom, };
288 Вызывает ContextObject->ExcludedShowMenuGroupFlags.Append(ExcludedShowGroupFlags)
291 Записывает в ContextObject->IsViewModeSupported значение UE::UnrealEd::IsViewModeSupportedDelegate::CreateStatic( &UE::SCSEditor::Private::IsViewModeSupported )
296 Записывает в ContextObject->DoesViewModeMenuShowSection значение UE::UnrealEd::DoesViewModeMenuShowSectionDelegate::CreateStatic( &UE::SCSEditor::Private::DoesViewModeMenuShowSection )
300 Вызывает ViewportToolbarContext.AddObject(ContextObject)
304 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-1045844"></a>

## SSCSEditorViewport::BuildViewportToolbar::__anon839270d50202

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 232 · function

```
void SSCSEditorViewport::BuildViewportToolbar::__anon839270d50202(UToolMenu* Submenu)
```

Лямбда AST · строки 232–241

```
231 Захват лямбды — []
233 Объявляет — FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None);
234 Вызывает UnnamedSection.AddEntry(UE::UnrealEd::CreateToggleRealtimeEntry())
236 Если (const UUnrealEdViewportToolbarContext* Context = Submenu->FindContext<UUnrealEdViewportToolbarContext>())
239   Вызывает UnnamedSection.AddEntry(UE::UnrealEd::CreateRemoveRealtimeOverrideEntry(Context->Viewport))
```

<a id="sym-1045845"></a>

## SSCSEditorViewport::PopulateViewportOverlays

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 307 · function

```
void SSCSEditorViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

AST · строки 307–319

```
309 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
312 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-1045846"></a>

## SSCSEditorViewport::BindCommands

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 321 · function

```
void SSCSEditorViewport::BindCommands()
```

AST · строки 321–376

```
323 Вызывает FSCSEditorViewportCommands::Register()
325 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
326 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditorPtr = BlueprintEditor->GetSubobjectEditor();
327 Объявляет — SSubobjectEditor* SubobjectEditorWidget = SubobjectEditorPtr.Get();
337 Если (SubobjectEditorWidget)
339   Вызывает CommandList->MapAction( FSCSEditorViewportCommands::Get().DeleteComponent, FExecuteAction::CreateSP(SubobjectEditorWidget, &SSubobjectEditor::OnDeleteNodes), FCanExecuteAction::CreateSP(SubobjectEditorWidget, &SSubobjectEditor::CanDeleteNodes) )
345   Вызывает CommandList->Append(SubobjectEditorWidget->GetCommandList().ToSharedRef())
348 Вызывает CommandList->Append(BlueprintEditor->GetToolkitCommands())
349 Вызывает SEditorViewport::BindCommands()
351 Объявляет — const FBlueprintEditorCommands& Commands = FBlueprintEditorCommands::Get();
353 Вызывает BlueprintEditorPtr.Pin()->GetToolkitCommands()->MapAction( Commands.EnableSimulation, FExecuteAction::CreateSP(this, &SSCSEditorViewport::ToggleIsSimulateEnabled), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FSCSEditorViewportClient::GetIsSimulateEnabled), FIsActionButtonVisible::CreateSP(this, &SSCSEditorViewport::ShouldShowViewportCommands))
361 Вызывает CommandList->MapAction( Commands.ResetCamera, FExecuteAction::CreateSP(ViewportClient.Get(), &FSCSEditorViewportClient::ResetCamera))
365 Вызывает CommandList->MapAction( Commands.ShowFloor, FExecuteAction::CreateSP(ViewportClient.Get(), &FSCSEditorViewportClient::ToggleShowFloor), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FSCSEditorViewportClient::GetShowFloor))
371 Вызывает CommandList->MapAction( Commands.ShowGrid, FExecuteAction::CreateSP(ViewportClient.Get(), &FSCSEditorViewportClient::ToggleShowGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FSCSEditorViewportClient::GetShowGrid))
```

<a id="sym-1045847"></a>

## SSCSEditorViewport::Invalidate

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 378 · function

```
void SSCSEditorViewport::Invalidate()
```

Передаёт управление ViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает ViewportClient->Invalidate()
```

<a id="sym-1045848"></a>

## SSCSEditorViewport::ToggleIsSimulateEnabled

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 383 · function

```
void SSCSEditorViewport::ToggleIsSimulateEnabled()
```

AST · строки 383–395

```
386 Если ( !ViewportClient->GetIsSimulateEnabled() )
388   Если ( GetDefault<UBlueprintEditorSettings>()->bShowViewportOnSimulate )
390     Вызывает BlueprintEditorPtr.Pin()->GetTabManager()->TryInvokeTab(FBlueprintEditorTabs::SCSViewportID)
394 Вызывает ViewportClient->ToggleIsSimulateEnabled()
```

<a id="sym-1045849"></a>

## SSCSEditorViewport::EnablePreview

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 397 · function

```
void SSCSEditorViewport::EnablePreview(bool bEnable)
```

AST · строки 397–411

```
399 Объявляет — const FText SystemDisplayName = NSLOCTEXT("BlueprintEditor", "RealtimeOverrideMessage_Blueprints", "the active blueprint mode");
400 Если (bEnable)
403   Вызывает ViewportClient->RemoveRealtimeOverride(SystemDisplayName)
405 Иначе
408   Объявляет — const bool bShouldBeRealtime = false;
409   Вызывает ViewportClient->AddRealtimeOverride(bShouldBeRealtime, SystemDisplayName)
```

<a id="sym-1045850"></a>

## SSCSEditorViewport::RequestRefresh

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 413 · function

```
void SSCSEditorViewport::RequestRefresh(bool bResetCamera,bool bRefreshNow)
```

AST · строки 413–431

```
415 Если (bRefreshNow)
417   Если (ViewportClient.IsValid())
419     Вызывает ViewportClient->InvalidatePreview(bResetCamera)
422 Иначе
425   Если (!bIsActiveTimerRegistered)
427     Записывает в bIsActiveTimerRegistered значение true
428     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SSCSEditorViewport::DeferredUpdatePreview, bResetCamera))
```

<a id="sym-1045851"></a>

## SSCSEditorViewport::OnComponentSelectionChanged

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 433 · function

```
void SSCSEditorViewport::OnComponentSelectionChanged()
```

Передаёт управление SceneViewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–437

```
436 Вызывает SceneViewport->Invalidate()
```

<a id="sym-1045852"></a>

## SSCSEditorViewport::OnFocusViewportToSelection

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 439 · function

```
void SSCSEditorViewport::OnFocusViewportToSelection()
```

Передаёт управление ViewportClient->FocusViewportToSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает ViewportClient->FocusViewportToSelection()
```

<a id="sym-1045853"></a>

## SSCSEditorViewport::ShouldShowViewportCommands

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 444 · function

```
bool SSCSEditorViewport::ShouldShowViewportCommands() const
```

Возвращает результат применения оператора ! к GIntraFrameDebuggingGameThread.

AST · строки 444–448

```
447 Возвращает !GIntraFrameDebuggingGameThread
```

<a id="sym-1045854"></a>

## SSCSEditorViewport::GetIsSimulateEnabled

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 450 · function

```
bool SSCSEditorViewport::GetIsSimulateEnabled()
```

Возвращает результат ViewportClient->GetIsSimulateEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает ViewportClient->GetIsSimulateEnabled()
```

<a id="sym-1045855"></a>

## SSCSEditorViewport::SetOwnerTab

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 455 · function

```
void SSCSEditorViewport::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

Выполняет присваивание OwnerTab из Tab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 455–458

```
457 Записывает в OwnerTab значение Tab
```

<a id="sym-1045856"></a>

## SSCSEditorViewport::GetOwnerTab

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 460 · function

```
TSharedPtr<SDockTab> SSCSEditorViewport::GetOwnerTab() const
```

Возвращает результат OwnerTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает OwnerTab.Pin()
```

<a id="sym-1045857"></a>

## SSCSEditorViewport::OnDrop

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 465 · function

```
FReply SSCSEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 465–470

```
467 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = BlueprintEditorPtr.Pin()->GetSubobjectEditor();
469 Возвращает SubobjectEditor->TryHandleAssetDragDropOperation(DragDropEvent)
```

<a id="sym-1045858"></a>

## SSCSEditorViewport::DeferredUpdatePreview

Source/Editor/Kismet/Private/SSCSEditorViewport.cpp, строка 472 · function

```
EActiveTimerReturnType SSCSEditorViewport::DeferredUpdatePreview(double InCurrentTime,float InDeltaTime,bool bResetCamera)
```

AST · строки 472–481

```
474 Если (ViewportClient.IsValid())
476   Вызывает ViewportClient->InvalidatePreview(bResetCamera)
479 Записывает в bIsActiveTimerRegistered значение false
480 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1045859"></a>

## SSCSEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 22 · function

```
SSCSEditorViewport::SLATE_BEGIN_ARGS(SSCSEditorViewport)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1045860"></a>

## SSCSEditorViewport::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 23 · prototype

```
SSCSEditorViewport::SLATE_ARGUMENT(TWeakPtr<class FBlueprintEditor>,BlueprintEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1045861"></a>

## SSCSEditorViewport::~SSCSEditorViewport

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 37 · prototype

```
SSCSEditorViewport::~SSCSEditorViewport()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045840)

Комментарий исходника

```
Destructor.
```

<a id="sym-1045862"></a>

## SSCSEditorViewport::Invalidate

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 42 · prototype

```
void SSCSEditorViewport::Invalidate()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045847)

Комментарий исходника

```
Invalidates the viewport client
```

<a id="sym-1045863"></a>

## SSCSEditorViewport::EnablePreview

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 49 · prototype

```
void SSCSEditorViewport::EnablePreview(bool bEnable)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045849)

Комментарий исходника

```
Sets whether or not the preview should be enabled.

@param bEnable Whether or not to enable the preview.
```

<a id="sym-1045864"></a>

## SSCSEditorViewport::RequestRefresh

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 57 · prototype

```
void SSCSEditorViewport::RequestRefresh(bool bResetCamera=false,bool bRefreshNow=false)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045850)

Комментарий исходника

```
Request a refresh of the preview scene/world. Will recreate actors as needed.

@param bResetCamera If true, the camera will be reset to its default position based on the preview.
@param bRefreshNow If true, the preview will be refreshed immediately. Otherwise, it will be deferred until the next tick (default behavior).
```

<a id="sym-1045865"></a>

## SSCSEditorViewport::OnDrop

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 60 · prototype

```
FReply SSCSEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045857)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1045866"></a>

## SSCSEditorViewport::OnComponentSelectionChanged

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 66 · prototype

```
void SSCSEditorViewport::OnComponentSelectionChanged()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045851)

Комментарий исходника

```
Called when the selected component changes in the SCS editor.
```

<a id="sym-1045867"></a>

## SSCSEditorViewport::OnFocusViewportToSelection

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 71 · prototype

```
void SSCSEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045852)

Комментарий исходника

```
Focuses the viewport on the currently selected components
```

<a id="sym-1045868"></a>

## SSCSEditorViewport::GetIsSimulateEnabled

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 76 · prototype

```
bool SSCSEditorViewport::GetIsSimulateEnabled()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045854)

Комментарий исходника

```
Returns true if simulation is enabled for the viewport
```

<a id="sym-1045869"></a>

## SSCSEditorViewport::SetOwnerTab

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 78 · prototype

```
void SSCSEditorViewport::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045855)

<a id="sym-1045870"></a>

## SSCSEditorViewport::GetOwnerTab

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 80 · prototype

```
TSharedPtr<SDockTab> SSCSEditorViewport::GetOwnerTab() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045856)

<a id="sym-1045871"></a>

## SSCSEditorViewport::IsVisible

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 88 · prototype

```
bool SSCSEditorViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045841)

Комментарий исходника

```
Determines if the viewport widget is visible.

@return true if the viewport is visible; false otherwise.
```

<a id="sym-1045872"></a>

## SSCSEditorViewport::ShouldShowViewportCommands

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 93 · prototype

```
bool SSCSEditorViewport::ShouldShowViewportCommands() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045853)

Комментарий исходника

```
Returns true if the viewport commands should be shown
```

<a id="sym-1045873"></a>

## SSCSEditorViewport::ToggleIsSimulateEnabled

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 96 · prototype

```
void SSCSEditorViewport::ToggleIsSimulateEnabled()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045848)

Комментарий исходника

```
Called when the simulation toggle command is fired
```

<a id="sym-1045874"></a>

## SSCSEditorViewport::MakeEditorViewportClient

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 99 · prototype

```
TSharedRef<class FEditorViewportClient> SSCSEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045842)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-1045875"></a>

## SSCSEditorViewport::BuildViewportToolbar

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 100 · prototype

```
TSharedPtr<SWidget> SSCSEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045843)

<a id="sym-1045876"></a>

## SSCSEditorViewport::PopulateViewportOverlays

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 101 · prototype

```
void SSCSEditorViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045845)

<a id="sym-1045877"></a>

## SSCSEditorViewport::BindCommands

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 102 · prototype

```
void SSCSEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045846)

<a id="sym-1045878"></a>

## SSCSEditorViewport::DeferredUpdatePreview

Source/Editor/Kismet/Private/SSCSEditorViewport.h, строка 106 · prototype

```
EActiveTimerReturnType SSCSEditorViewport::DeferredUpdatePreview(double InCurrentTime,float InDeltaTime,bool bResetCamera)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045858)

Комментарий исходника

```
One-off active timer to update the preview
```

<a id="sym-1045879"></a>

## TimelineEditorHelpers::GetTrackFromTimeline

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 98 · function

```
FTTTrackBase * TimelineEditorHelpers::GetTrackFromTimeline(UTimelineTemplate * InTimeline,TSharedPtr<FTimelineEdTrack> InTrack)
```

AST · строки 98–131

```
100 Объявляет — FTTTrackId TrackId = InTimeline->GetDisplayTrackId(InTrack->DisplayIndex);
101 Объявляет — FTTTrackBase::ETrackType TrackType = (FTTTrackBase::ETrackType)TrackId.TrackType;
102 Если (TrackType == FTTTrackBase::TT_Event)
104   Если (InTimeline->EventTracks.IsValidIndex(TrackId.TrackIndex))
106     Возвращает &InTimeline->EventTracks[TrackId.TrackIndex]
109 Иначе
109   Если (TrackType == FTTTrackBase::TT_FloatInterp)
111     Если (InTimeline->FloatTracks.IsValidIndex(TrackId.TrackIndex))
113       Возвращает &InTimeline->FloatTracks[TrackId.TrackIndex]
116   Иначе
116     Если (TrackType == FTTTrackBase::TT_VectorInterp)
118       Если (InTimeline->VectorTracks.IsValidIndex(TrackId.TrackIndex))
120         Возвращает &InTimeline->VectorTracks[TrackId.TrackIndex]
123     Иначе
123       Если (TrackType == FTTTrackBase::TT_LinearColorInterp)
125         Если (InTimeline->LinearColorTracks.IsValidIndex(TrackId.TrackIndex))
127           Возвращает &InTimeline->LinearColorTracks[TrackId.TrackIndex]
130 Возвращает nullptr
```

<a id="sym-1045880"></a>

## TimelineEditorHelpers::GetTrackNameFromTimeline

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 133 · function

```
FName TimelineEditorHelpers::GetTrackNameFromTimeline(UTimelineTemplate * InTimeline,TSharedPtr<FTimelineEdTrack> InTrack)
```

AST · строки 133–141

```
135 Объявляет — FTTTrackBase* TrackBase = GetTrackFromTimeline(InTimeline, InTrack);
136 Если (TrackBase)
138   Возвращает TrackBase->GetTrackName()
140 Возвращает NAME_None
```

<a id="sym-1045881"></a>

## TimelineEditorHelpers::TrackTypeToAllowedClass

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 143 · function

```
TSubclassOf<UCurveBase> TimelineEditorHelpers::TrackTypeToAllowedClass(FTTTrackBase::ETrackType TrackType)
```

AST · строки 143–157

```
145 Выбор ветви — switch (TrackType)
147   Ветка FTTTrackBase::TT_Event
148   Ветка FTTTrackBase::TT_FloatInterp
149     Возвращает UCurveFloat::StaticClass()
150   Ветка FTTTrackBase::TT_VectorInterp
151     Возвращает UCurveVector::StaticClass()
152   Ветка FTTTrackBase::TT_LinearColorInterp
153     Возвращает UCurveLinearColor::StaticClass()
154   Ветка default
155     Возвращает UCurveBase::StaticClass()
```

<a id="sym-1045882"></a>

## STimelineEdTrack::Construct

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 164 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STimelineEdTrack::Construct(const FArguments & InArgs,TSharedPtr<FTimelineEdTrack> InTrack,TSharedPtr<STimelineEditor> InTimelineEd)
```

AST · строки 164–446

```
166 Записывает в Track значение InTrack
167 Записывает в TimelineEdPtr значение InTimelineEd
169 Вызывает ResetExternalCurveInfo()
172 Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
173 Вызывает check(TimelineEd.IsValid())
174 Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
175 Вызывает check(TimelineObj)
178 Записывает в CurveBasePtr значение nullptr
179 Объявляет — FTTTrackBase* TrackBase = nullptr;
180 Объявляет — bool bDrawCurve = true;
182 Объявляет — FTTTrackId TrackId = TimelineObj->GetDisplayTrackId(InTrack->DisplayIndex);
183 Объявляет — FTTTrackBase::ETrackType TrackType = (FTTTrackBase::ETrackType)TrackId.TrackType;
185 Если (TrackType == FTTTrackBase::TT_Event)
187   Вызывает check(TrackId.TrackIndex < TimelineObj->EventTracks.Num())
188   Объявляет — FTTEventTrack* EventTrack = &(TimelineObj->EventTracks[TrackId.TrackIndex]);
189   Записывает в CurveBasePtr значение EventTrack->CurveKeys
190   Записывает в TrackBase значение EventTrack
191   Записывает в bDrawCurve значение false
193 Иначе
193   Если (TrackType == FTTTrackBase::TT_FloatInterp)
195     Вызывает check(TrackId.TrackIndex < TimelineObj->FloatTracks.Num())
196     Объявляет — FTTFloatTrack* FloatTrack = &(TimelineObj->FloatTracks[TrackId.TrackIndex]);
197     Записывает в CurveBasePtr значение FloatTrack->CurveFloat
198     Записывает в TrackBase значение FloatTrack
200   Иначе
200     Если (TrackType == FTTTrackBase::TT_VectorInterp)
202       Вызывает check(TrackId.TrackIndex < TimelineObj->VectorTracks.Num())
203       Объявляет — FTTVectorTrack* VectorTrack = &(TimelineObj->VectorTracks[TrackId.TrackIndex]);
204       Записывает в CurveBasePtr значение VectorTrack->CurveVector
205       Записывает в TrackBase значение VectorTrack
207     Иначе
207       Если (TrackType == FTTTrackBase::TT_LinearColorInterp)
209         Вызывает check(TrackId.TrackIndex < TimelineObj->LinearColorTracks.Num())
210         Объявляет — FTTLinearColorTrack* LinearColorTrack = &(TimelineObj->LinearColorTracks[TrackId.TrackIndex]);
211         Записывает в CurveBasePtr значение LinearColorTrack->CurveLinearColor
212         Записывает в TrackBase значение LinearColorTrack
215 Если ( TrackBase && TrackBase->bIsExternalCurve )
218   Вызывает UseExternalCurve( CurveBasePtr )
221 Объявляет — TSharedRef<STimelineEditor> TimelineRef = TimelineEd.ToSharedRef();
222 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineTextBlock;
224 Операция — this->ChildSlot [ SNew(SVerticalBox) // Heading Slot + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered")) .ForegroundColor(FLinearColor::White) [ SNew(SHorizontalBox) // Expander Button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &STimelineEdTrack::GetIsExpandedState) .OnCheckStateChanged(this, &STimelineEdTrack::OnIsExpandedStateChanged) .CheckedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .CheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")) .CheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .UncheckedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .UncheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")) .UncheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) ] // Track Name + SHorizontalBox::Slot() .FillWidth(1) [ // Name of track SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(FText::FromName(TrackBase->GetTrackName())) .ToolTipText(LOCTEXT("TrackNameTooltip", "Enter track name")) .OnVerifyTextChanged(TimelineRef, &STimelineEditor::OnVerifyTrackNameCommit, TrackBase, this) .OnTextCommitted(TimelineRef, &STimelineEditor::OnTrackNameCommitted, TrackBase, this) ] ] ] // Content Slot + SVerticalBox::Slot() [ // Box for content visibility SNew(SBox) .Visibility(this, &STimelineEdTrack::GetContentVisibility) [ SNew(SHorizontalBox) // Label Area +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) // External Curve Label +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("ExternalCurveLabel", "External Curve")) .ColorAndOpacity(FStyleColors::Foreground) ] // External Curve Controls +SVerticalBox::Slot() .AutoHeight() .Padding(2, 0, 0, 4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBrush")) .ForegroundColor(FStyleColors::Foreground) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SObjectPropertyEntryBox) .AllowedClass(TimelineEditorHelpers::TrackTypeToAllowedClass(TrackType)) .ObjectPath(this, &STimelineEdTrack::GetExternalCurvePath) .OnObjectChanged(FOnSetObject::CreateSP(this, &STimelineEdTrack::OnChooseCurve)) ] // Convert to internal curve button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &STimelineEdTrack::OnClickClear) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("TimelineEdTrack", "TimelineEdTrack_Clear", "Convert to Internal Curve")) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("PropertyWindow.Button_Clear"))) .ColorAndOpacity(FStyleColors::Foreground) ] ] ] ] // Synchronize curve view checkbox. + SVerticalBox::Slot() .AutoHeight() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &STimelineEdTrack::GetIsCurveViewSynchronizedState) .OnCheckStateChanged(this, &STimelineEdTrack::OnIsCurveViewSynchronizedStateChanged) .ToolTipText(LOCTEXT("SynchronizeViewToolTip", "Keep the zoom and pan of this curve synchronized with other curves.")) [ SNew(STextBlock) .Text(LOCTEXT("SynchronizeViewLabel", "Synchronize View")) .ColorAndOpacity(FStyleColors::Foreground) ] ] // Re-ordering timeline tracks. + SVerticalBox::Slot() .AutoHeight() .Padding(2, 0, 2, 0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &STimelineEdTrack::OnMoveUp) .IsEnabled(this, &STimelineEdTrack::CanMoveUp) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("TimelineEdTrack", "TimelineEdTrack_MoveUp", "Move track up list")) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("ArrowUp")) ) .ColorAndOpacity(FStyleColors::Foreground) ] ] // Convert to internal curve button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &STimelineEdTrack::OnMoveDown) .IsEnabled(this, &STimelineEdTrack::CanMoveDown) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("TimelineEdTrack", "TimelineEdTrack_MoveDown", "Move track down list")) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("ArrowDown")) ) .ColorAndOpacity(FStyleColors::Foreground) ] ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Left) .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("ReorderLabel", "Reorder")) .ColorAndOpacity(FStyleColors::Foreground) ] ] ] // Graph Area +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBorder) .VAlign(VAlign_Fill) [ SAssignNew(TrackWidget, SCurveEditor) .ViewMinInput(this, &STimelineEdTrack::GetMinInput) .ViewMaxInput(this, &STimelineEdTrack::GetMaxInput) .ViewMinOutput(this, &STimelineEdTrack::GetMinOutput) .ViewMaxOutput(this, &STimelineEdTrack::GetMaxOutput) .TimelineLength(TimelineRef, &STimelineEditor::GetTimelineLength) .OnSetInputViewRange(this, &STimelineEdTrack::OnSetInputViewRange) .OnSetOutputViewRange(this, &STimelineEdTrack::OnSetOutputViewRange) .DesiredSize(TimelineRef, &STimelineEditor::GetTimelineDesiredSize) .DrawCurve(bDrawCurve) .HideUI(false) .OnCreateAsset(this, &STimelineEdTrack::OnCreateExternalCurve ) ] ] ] ] ]
422 Если ( TrackBase )
424   Объявляет — bool bZoomToFit = false;
425   Если ((GetMaxInput() == 0) && (GetMinInput() == 0))
428     Записывает в bZoomToFit значение true
432   Вызывает TrackWidget->SetZoomToFit(bZoomToFit, bZoomToFit)
433   Вызывает TrackWidget->SetCurveOwner(CurveBasePtr, !TrackBase->bIsExternalCurve)
437   Если (!TrackWidget->GetAutoFrame() && bZoomToFit)
439     Вызывает TrackWidget->ZoomToFitVertical()
440     Вызывает TrackWidget->ZoomToFitHorizontal()
444 Вызывает InTrack->OnRenameRequest.BindSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
```

<a id="sym-1045883"></a>

## STimelineEdTrack::CreateUniqueCurveAssetPathName

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 449 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FString STimelineEdTrack::CreateUniqueCurveAssetPathName()
```

AST · строки 449–466

```
452 Объявляет — FString BasePath = FString(TEXT( "/Game/Unsorted" ));
454 Объявляет — TSharedRef<STimelineEditor> TimelineRef = TimelineEdPtr.Pin().ToSharedRef();
457 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
460 Объявляет — FString AssetName = TimelineEditorHelpers::GetTrackNameFromTimeline(TimelineEdPtr.Pin()->GetTimeline(), Track).ToString();
461 Объявляет — FString PackageName;
462 Записывает в BasePath значение BasePath + TEXT("/") + AssetName
463 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePath, TEXT(""), PackageName, AssetName)
465 Возвращает PackageName
```

<a id="sym-1045884"></a>

## STimelineEdTrack::OnCloseCreateCurveWindow

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 468 · function

```
void STimelineEdTrack::OnCloseCreateCurveWindow()
```

AST · строки 468–477

```
470 Если (AssetCreationWindow.IsValid())
473   Объявляет — TSharedPtr<SWindow> ParentWindow = AssetCreationWindow->GetParentWindow();
474   Вызывает AssetCreationWindow->RequestDestroyWindow()
475   Вызывает AssetCreationWindow.Reset()
```

<a id="sym-1045885"></a>

## STimelineEdTrack::OnCreateExternalCurve

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 479 · function

```
void STimelineEdTrack::OnCreateExternalCurve()
```

AST · строки 479–489

```
481 Объявляет — UCurveBase* NewCurveAsset = CreateCurveAsset();
482 Если ( NewCurveAsset )
485   Вызывает SwitchToExternalCurve(NewCurveAsset)
488 Вызывает OnCloseCreateCurveWindow()
```

<a id="sym-1045886"></a>

## STimelineEdTrack::SwitchToExternalCurve

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 491 · function

```
void STimelineEdTrack::SwitchToExternalCurve(UCurveBase * AssetCurvePtr)
```

AST · строки 491–552

```
493 Если ( AssetCurvePtr )
496   Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
497   Вызывает check(TimelineEd.IsValid())
498   Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
499   Вызывает check(TimelineObj)
501   Объявляет — FTTTrackId TrackId = TimelineObj->GetDisplayTrackId(Track->DisplayIndex);
502   Объявляет — FTTTrackBase::ETrackType TrackType = (FTTTrackBase::ETrackType)TrackId.TrackType;
504   Объявляет — FTTTrackBase* TrackBase = nullptr;
505   Если (TrackType == FTTTrackBase::TT_Event)
507     Если (AssetCurvePtr->IsA(UCurveFloat::StaticClass()))
509       Объявляет — FTTEventTrack& NewTrack = TimelineObj->EventTracks[ TrackId.TrackIndex ];
510       Записывает в NewTrack.CurveKeys значение Cast<UCurveFloat>(AssetCurvePtr)
511       Записывает в TrackBase значение &NewTrack
514   Иначе
514     Если (TrackType == FTTTrackBase::TT_FloatInterp)
516       Если (AssetCurvePtr->IsA(UCurveFloat::StaticClass()))
518         Объявляет — FTTFloatTrack& NewTrack = TimelineObj->FloatTracks[ TrackId.TrackIndex ];
519         Записывает в NewTrack.CurveFloat значение Cast<UCurveFloat>(AssetCurvePtr)
520         Записывает в TrackBase значение &NewTrack
523     Иначе
523       Если (TrackType == FTTTrackBase::TT_VectorInterp)
525         Если (AssetCurvePtr->IsA(UCurveVector::StaticClass()))
527           Объявляет — FTTVectorTrack& NewTrack = TimelineObj->VectorTracks[ TrackId.TrackIndex ];
528           Записывает в NewTrack.CurveVector значение Cast<UCurveVector>(AssetCurvePtr)
529           Записывает в TrackBase значение &NewTrack
532       Иначе
532         Если (TrackType == FTTTrackBase::TT_LinearColorInterp)
534           Если (AssetCurvePtr->IsA(UCurveLinearColor::StaticClass()))
536             Объявляет — FTTLinearColorTrack& NewTrack = TimelineObj->LinearColorTracks[ TrackId.TrackIndex ];
537             Записывает в NewTrack.CurveLinearColor значение Cast<UCurveLinearColor>(AssetCurvePtr)
538             Записывает в TrackBase значение &NewTrack
542   Если ( TrackBase )
545     Записывает в TrackBase->bIsExternalCurve значение true
546     Вызывает TrackWidget->SetCurveOwner( AssetCurvePtr, false )
547     Записывает в CurveBasePtr значение AssetCurvePtr
549     Вызывает UseExternalCurve(CurveBasePtr)
```

<a id="sym-1045887"></a>

## STimelineEdTrack::UseExternalCurve

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 554 · function

```
void STimelineEdTrack::UseExternalCurve(UObject * AssetObj)
```

AST · строки 554–564

```
556 Если (AssetObj)
558   Записывает в ExternalCurvePath значение AssetObj->GetPathName()
560 Иначе
562   Вызывает ResetExternalCurveInfo()
```

<a id="sym-1045888"></a>

## STimelineEdTrack::UseInternalCurve

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 567 · function

```
void STimelineEdTrack::UseInternalCurve()
```

AST · строки 567–669

```
569 Если ( CurveBasePtr )
571   Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
572   Вызывает check(TimelineEd.IsValid())
573   Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
574   Вызывает check(TimelineObj)
576   Объявляет — FTTTrackId TrackId = TimelineObj->GetDisplayTrackId(Track->DisplayIndex);
577   Объявляет — FTTTrackBase::ETrackType TrackType = (FTTTrackBase::ETrackType)TrackId.TrackType;
579   Объявляет — FTTTrackBase* TrackBase = nullptr;
580   Объявляет — UCurveBase* CurveBase = nullptr;
582   Если (TrackType == FTTTrackBase::TT_Event)
584     Объявляет — FTTEventTrack& NewTrack = TimelineObj->EventTracks[ TrackId.TrackIndex ];
586     Если (NewTrack.bIsExternalCurve )
588       Объявляет — UCurveFloat* SrcCurve = NewTrack.CurveKeys;
589       Объявляет — UCurveFloat* DestCurve = Cast<UCurveFloat>(TimelineEd->CreateNewCurve( TrackType) );
590       Если ( SrcCurve && DestCurve )
593         Вызывает CopyCurveData( &SrcCurve->FloatCurve, &DestCurve->FloatCurve )
594         Записывает в NewTrack.CurveKeys значение DestCurve
595         Записывает в CurveBase значение DestCurve
598     Записывает в TrackBase значение &NewTrack
600   Иначе
600     Если (TrackType == FTTTrackBase::TT_FloatInterp)
602       Объявляет — FTTFloatTrack& NewTrack = TimelineObj->FloatTracks[ TrackId.TrackIndex ];
603       Если (NewTrack.bIsExternalCurve)
605         Объявляет — UCurveFloat* SrcCurve = NewTrack.CurveFloat;
606         Объявляет — UCurveFloat* DestCurve = Cast<UCurveFloat>(TimelineEd->CreateNewCurve( TrackType) );
607         Если ( SrcCurve && DestCurve )
610           Вызывает CopyCurveData( &SrcCurve->FloatCurve, &DestCurve->FloatCurve )
611           Записывает в NewTrack.CurveFloat значение DestCurve
612           Записывает в CurveBase значение DestCurve
615       Записывает в TrackBase значение &NewTrack
617     Иначе
617       Если (TrackType == FTTTrackBase::TT_VectorInterp)
619         Объявляет — FTTVectorTrack& NewTrack = TimelineObj->VectorTracks[ TrackId.TrackIndex ];
620         Если (NewTrack.bIsExternalCurve )
622           Объявляет — UCurveVector* SrcCurve = NewTrack.CurveVector;
623           Объявляет — UCurveVector* DestCurve = Cast<UCurveVector>(TimelineEd->CreateNewCurve( TrackType) );
624           Если ( SrcCurve && DestCurve )
626             Цикл — for( int32 i=0; i<3; i++ )
629               Вызывает CopyCurveData( &SrcCurve->FloatCurves[i], &DestCurve->FloatCurves[i] )
631             Записывает в NewTrack.CurveVector значение DestCurve
632             Записывает в CurveBase значение DestCurve
635         Записывает в TrackBase значение &NewTrack
637       Иначе
637         Если (TrackType == FTTTrackBase::TT_LinearColorInterp)
639           Объявляет — FTTLinearColorTrack& NewTrack = TimelineObj->LinearColorTracks[ TrackId.TrackIndex ];
640           Если (NewTrack.bIsExternalCurve )
642             Объявляет — UCurveLinearColor* SrcCurve = NewTrack.CurveLinearColor;
643             Объявляет — UCurveLinearColor* DestCurve = Cast<UCurveLinearColor>(TimelineEd->CreateNewCurve( TrackType) );
644             Если ( SrcCurve && DestCurve )
646               Цикл — for( int32 i=0; i<4; i++ )
649                 Вызывает CopyCurveData( &SrcCurve->FloatCurves[i], &DestCurve->FloatCurves[i] )
651               Записывает в NewTrack.CurveLinearColor значение DestCurve
652               Записывает в CurveBase значение DestCurve
655           Записывает в TrackBase значение &NewTrack
658   Если ( TrackBase && CurveBase )
661     Записывает в TrackBase->bIsExternalCurve значение false
663     Вызывает TrackWidget->SetCurveOwner( CurveBase )
664     Записывает в CurveBasePtr значение CurveBase
666     Вызывает ResetExternalCurveInfo()
```

<a id="sym-1045889"></a>

## STimelineEdTrack::OnClickClear

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 671 · function

```
FReply STimelineEdTrack::OnClickClear()
```

AST · строки 671–675

```
673 Вызывает UseInternalCurve()
674 Возвращает FReply::Handled()
```

<a id="sym-1045890"></a>

## STimelineEdTrack::OnChooseCurve

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 677 · function

```
void STimelineEdTrack::OnChooseCurve(const FAssetData & InObject)
```

AST · строки 677–688

```
679 Объявляет — UCurveBase* SelectedObj = Cast<UCurveBase>(InObject.GetAsset());
680 Если (SelectedObj)
682   Вызывает SwitchToExternalCurve(SelectedObj)
684 Иначе
686   Вызывает UseInternalCurve()
```

<a id="sym-1045891"></a>

## STimelineEdTrack::GetExternalCurvePath

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 690 · function

```
FString STimelineEdTrack::GetExternalCurvePath() const
```

AST · строки 690–693

```
692 Возвращает ExternalCurvePath
```

<a id="sym-1045892"></a>

## STimelineEdTrack::CreateCurveAsset

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 695 · function

```
UCurveBase * STimelineEdTrack::CreateCurveAsset()
```

AST · строки 695–803

```
697 Объявляет — UCurveBase* AssetCurve = nullptr;
699 Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
700 Вызывает check(TimelineEd.IsValid())
701 Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
702 Вызывает check(TimelineObj)
704 Объявляет — FTTTrackId TrackId = TimelineObj->GetDisplayTrackId(Track->DisplayIndex);
705 Объявляет — FTTTrackBase::ETrackType TrackType = (FTTTrackBase::ETrackType)TrackId.TrackType;
707 Если ( TrackWidget.IsValid() )
709   Объявляет — TSharedRef<SDlgPickAssetPath> NewLayerDlg = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateExternalCurve", "Create External Curve")) .DefaultAssetPath(FText::FromString(CreateUniqueCurveAssetPathName()));
714   Если (NewLayerDlg->ShowModal() != EAppReturnType::Cancel)
716     Объявляет — FString PackageName = NewLayerDlg->GetFullAssetPath().ToString();
717     Объявляет — FName AssetName = FName(*NewLayerDlg->GetAssetName().ToString());
719     Объявляет — UPackage* Package = CreatePackage( *PackageName);
722     Объявляет — TSubclassOf<UCurveBase> CurveType;
724     Если ( TrackType == FTTTrackBase::TT_Event || TrackType == FTTTrackBase::TT_FloatInterp )
726       Записывает в CurveType значение UCurveFloat::StaticClass()
728     Иначе
728       Если ( TrackType == FTTTrackBase::TT_LinearColorInterp )
730         Записывает в CurveType значение UCurveLinearColor::StaticClass()
732       Иначе
734         Записывает в CurveType значение UCurveVector::StaticClass()
738     Объявляет — UObject* NewObj = TrackWidget->CreateCurveObject( CurveType, Package, AssetName );
739     Если ( NewObj )
742       Если ( TrackType == FTTTrackBase::TT_Event || TrackType == FTTTrackBase::TT_FloatInterp )
744         Объявляет — UCurveFloat* DestCurve = CastChecked<UCurveFloat>(NewObj);
746         Записывает в AssetCurve значение DestCurve
747         Объявляет — UCurveFloat* SourceCurve = CastChecked<UCurveFloat>(CurveBasePtr);
749         Если ( SourceCurve && DestCurve )
751           Вызывает CopyCurveData( &SourceCurve->FloatCurve, &DestCurve->FloatCurve )
754         Записывает в DestCurve->bIsEventCurve значение ( TrackType == FTTTrackBase::TT_Event ) ? true : false
756       Иначе
756         Если ( TrackType == FTTTrackBase::TT_VectorInterp)
758           Объявляет — UCurveVector* DestCurve = Cast<UCurveVector>(NewObj);
760           Записывает в AssetCurve значение DestCurve
761           Объявляет — UCurveVector* SrcCurve = CastChecked<UCurveVector>(CurveBasePtr);
763           Если ( SrcCurve && DestCurve )
765             Цикл — for( int32 i=0; i<3; i++ )
767               Вызывает CopyCurveData( &SrcCurve->FloatCurves[i], &DestCurve->FloatCurves[i] )
771         Иначе
771           Если ( TrackType == FTTTrackBase::TT_LinearColorInterp)
773             Объявляет — UCurveLinearColor* DestCurve = Cast<UCurveLinearColor>(NewObj);
775             Записывает в AssetCurve значение DestCurve
776             Объявляет — UCurveLinearColor* SrcCurve = CastChecked<UCurveLinearColor>(CurveBasePtr);
778             Если ( SrcCurve && DestCurve )
780               Цикл — for( int32 i=0; i<4; i++ )
782                 Вызывает CopyCurveData( &SrcCurve->FloatCurves[i], &DestCurve->FloatCurves[i] )
788       Объявляет — USelection* SelectionSet = GEditor->GetSelectedObjects();
789       Вызывает SelectionSet->DeselectAll()
790       Вызывает SelectionSet->Select( NewObj )
793       Вызывает FAssetRegistryModule::AssetCreated(NewObj)
796       Вызывает Package->GetOutermost()->MarkPackageDirty()
797       Возвращает AssetCurve
802 Возвращает nullptr
```

<a id="sym-1045893"></a>

## STimelineEdTrack::CopyCurveData

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 806 · function

```
void STimelineEdTrack::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

AST · строки 806–817

```
808 Если ( SrcCurve && DestCurve )
810   Цикл — for (auto It(SrcCurve->GetKeyIterator()); It; ++It)
812     Объявляет — const FRichCurveKey& Key = *It;
813     Объявляет — FKeyHandle KeyHandle = DestCurve->AddKey(Key.Time, Key.Value);
814     Записывает в DestCurve->GetKey(KeyHandle) значение Key
```

<a id="sym-1045894"></a>

## STimelineEdTrack::GetIsExpandedState

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 819 · function

```
ECheckBoxState STimelineEdTrack::GetIsExpandedState() const
```

AST · строки 819–824

```
821 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
823 Возвращает (TrackBase && TrackBase->bIsExpanded) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045895"></a>

## STimelineEdTrack::OnIsExpandedStateChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 826 · function

```
void STimelineEdTrack::OnIsExpandedStateChanged(ECheckBoxState IsExpandedState)
```

AST · строки 826–838

```
828 Объявляет — FTTTrackBase* TrackBase = GetTrackBase();
830 Если (TrackBase)
832   Записывает в TrackBase->bIsExpanded значение IsExpandedState == ECheckBoxState::Checked
836 Объявляет — TSharedPtr<STimelineEditor> TimelineEditor = TimelineEdPtr.Pin();
837 Вызывает TimelineEditor->OnTimelineChanged()
```

<a id="sym-1045896"></a>

## STimelineEdTrack::GetContentVisibility

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 840 · function

```
EVisibility STimelineEdTrack::GetContentVisibility() const
```

AST · строки 840–845

```
842 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
844 Возвращает (TrackBase && TrackBase->bIsExpanded) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1045897"></a>

## STimelineEdTrack::GetIsCurveViewSynchronizedState

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 847 · function

```
ECheckBoxState STimelineEdTrack::GetIsCurveViewSynchronizedState() const
```

AST · строки 847–852

```
849 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
851 Возвращает (TrackBase && TrackBase->bIsCurveViewSynchronized) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045898"></a>

## STimelineEdTrack::OnIsCurveViewSynchronizedStateChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 854 · function

```
void STimelineEdTrack::OnIsCurveViewSynchronizedStateChanged(ECheckBoxState IsCurveViewSynchronizedState)
```

AST · строки 854–879

```
856 Объявляет — FTTTrackBase* TrackBase = GetTrackBase();
858 Если (TrackBase)
860   Записывает в TrackBase->bIsCurveViewSynchronized значение IsCurveViewSynchronizedState == ECheckBoxState::Checked
864 Объявляет — TSharedPtr<STimelineEditor> TimelineEditor = TimelineEdPtr.Pin();
865 Если ((TimelineEditor->GetViewMaxInput() == 0) && (TimelineEditor->GetViewMinInput() == 0))
868   Вызывает TimelineEditor->SetInputViewRange(LocalInputMin, LocalInputMax)
869   Вызывает TimelineEditor->SetOutputViewRange(LocalOutputMin, LocalOutputMax)
872 Если ((TrackBase && TrackBase->bIsCurveViewSynchronized) || ((LocalInputMax == 0.0f) && (LocalInputMin == 0.0f)))
874   Записывает в LocalInputMin значение TimelineEditor->GetViewMinInput()
875   Записывает в LocalInputMax значение TimelineEditor->GetViewMaxInput()
876   Записывает в LocalOutputMin значение TimelineEditor->GetViewMinOutput()
877   Записывает в LocalOutputMax значение TimelineEditor->GetViewMaxOutput()
```

<a id="sym-1045899"></a>

## STimelineEdTrack::OnMoveUp

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 881 · function

```
FReply STimelineEdTrack::OnMoveUp()
```

AST · строки 881–886

```
883 Вызывает MoveTrack(-1)
885 Возвращает FReply::Handled()
```

<a id="sym-1045900"></a>

## STimelineEdTrack::CanMoveUp

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 887 · function

```
bool STimelineEdTrack::CanMoveUp() const
```

AST · строки 887–890

```
889 Возвращает (Track->DisplayIndex > 0)
```

<a id="sym-1045901"></a>

## STimelineEdTrack::OnMoveDown

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 891 · function

```
FReply STimelineEdTrack::OnMoveDown()
```

AST · строки 891–896

```
893 Вызывает MoveTrack(1)
895 Возвращает FReply::Handled()
```

<a id="sym-1045902"></a>

## STimelineEdTrack::CanMoveDown

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 898 · function

```
bool STimelineEdTrack::CanMoveDown() const
```

AST · строки 898–906

```
900 Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
901 Вызывает check(TimelineEd.IsValid())
902 Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
903 Вызывает check(TimelineObj)
905 Возвращает (Track->DisplayIndex < (TimelineObj->GetNumDisplayTracks() - 1))
```

<a id="sym-1045903"></a>

## STimelineEdTrack::MoveTrack

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 908 · function

```
void STimelineEdTrack::MoveTrack(int32 DirectionDelta)
```

AST · строки 908–914

```
910 Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
911 Вызывает check(TimelineEd.IsValid())
913 Вызывает TimelineEd->OnReorderTracks(Track->DisplayIndex, DirectionDelta)
```

<a id="sym-1045904"></a>

## STimelineEdTrack::GetMinInput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 917 · function

```
float STimelineEdTrack::GetMinInput() const
```

AST · строки 917–923

```
919 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
920 Возвращает (TrackBase && TrackBase->bIsCurveViewSynchronized) ? TimelineEdPtr.Pin()->GetViewMinInput() : LocalInputMin
```

<a id="sym-1045905"></a>

## STimelineEdTrack::GetMaxInput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 925 · function

```
float STimelineEdTrack::GetMaxInput() const
```

AST · строки 925–931

```
927 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
928 Возвращает (TrackBase && TrackBase->bIsCurveViewSynchronized) ? TimelineEdPtr.Pin()->GetViewMaxInput() : LocalInputMax
```

<a id="sym-1045906"></a>

## STimelineEdTrack::GetMinOutput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 933 · function

```
float STimelineEdTrack::GetMinOutput() const
```

AST · строки 933–939

```
935 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
936 Возвращает (TrackBase && TrackBase->bIsCurveViewSynchronized) ? TimelineEdPtr.Pin()->GetViewMinOutput() : LocalOutputMin
```

<a id="sym-1045907"></a>

## STimelineEdTrack::GetMaxOutput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 941 · function

```
float STimelineEdTrack::GetMaxOutput() const
```

AST · строки 941–947

```
943 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
944 Возвращает (TrackBase && TrackBase->bIsCurveViewSynchronized) ? TimelineEdPtr.Pin()->GetViewMaxOutput() : LocalOutputMax
```

<a id="sym-1045908"></a>

## STimelineEdTrack::OnSetInputViewRange

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 949 · function

```
void STimelineEdTrack::OnSetInputViewRange(float Min,float Max)
```

AST · строки 949–959

```
951 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
952 Если (TrackBase && TrackBase->bIsCurveViewSynchronized)
954   Вызывает TimelineEdPtr.Pin()->SetInputViewRange(Min, Max)
957 Записывает в LocalInputMin значение Min
958 Записывает в LocalInputMax значение Max
```

<a id="sym-1045909"></a>

## STimelineEdTrack::OnSetOutputViewRange

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 961 · function

```
void STimelineEdTrack::OnSetOutputViewRange(float Min,float Max)
```

AST · строки 961–971

```
963 Объявляет — const FTTTrackBase* TrackBase = GetTrackBase();
964 Если (TrackBase && TrackBase->bIsCurveViewSynchronized)
966   Вызывает TimelineEdPtr.Pin()->SetOutputViewRange(Min, Max)
969 Записывает в LocalOutputMin значение Min
970 Записывает в LocalOutputMax значение Max
```

<a id="sym-1045910"></a>

## STimelineEdTrack::ResetExternalCurveInfo

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 973 · function

```
void STimelineEdTrack::ResetExternalCurveInfo()
```

AST · строки 973–976

```
975 Записывает в ExternalCurvePath значение FString( TEXT( "None" ) )
```

<a id="sym-1045911"></a>

## STimelineEdTrack::GetTrackBase

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 978 · function

```
FTTTrackBase * STimelineEdTrack::GetTrackBase()
```

AST · строки 978–986

```
980 Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
981 Вызывает check(TimelineEd.IsValid())
982 Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
983 Вызывает check(TimelineObj)
984 Объявляет — FTTTrackBase* TrackBase = TimelineEditorHelpers::GetTrackFromTimeline(TimelineObj, Track);
985 Возвращает TrackBase
```

<a id="sym-1045912"></a>

## STimelineEdTrack::GetTrackBase

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 987 · function

```
const FTTTrackBase * STimelineEdTrack::GetTrackBase() const
```

AST · строки 987–995

```
989 Объявляет — TSharedPtr<STimelineEditor> TimelineEd = TimelineEdPtr.Pin();
990 Вызывает check(TimelineEd.IsValid())
991 Объявляет — UTimelineTemplate* TimelineObj = TimelineEd->GetTimeline();
992 Вызывает check(TimelineObj)
993 Объявляет — FTTTrackBase* TrackBase = TimelineEditorHelpers::GetTrackFromTimeline(TimelineObj, Track);
994 Возвращает TrackBase
```

<a id="sym-1045913"></a>

## STimelineEditor::Construct

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1001 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void STimelineEditor::Construct(const FArguments & InArgs,TSharedPtr<FBlueprintEditor> InKismet2,UTimelineTemplate * InTimelineObj)
```

AST · строки 1001–1260

```
1003 Записывает в NewTrackPendingRename значение NAME_None
1005 Записывает в Kismet2Ptr значение InKismet2
1006 Записывает в TimelineObj значение nullptr
1008 Записывает в NominalTimelineDesiredHeight значение 300.0f
1009 Записывает в TimelineDesiredSize значение FVector2f(128.0f, NominalTimelineDesiredHeight)
1012 Записывает в ViewMinInput значение 0.f
1013 Записывает в ViewMaxInput значение 0.f
1014 Записывает в ViewMinOutput значение 0.f
1015 Записывает в ViewMaxOutput значение 0.f
1017 Записывает в CommandList значение MakeShareable( new FUICommandList )
1019 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &STimelineEditor::OnRequestTrackRename), FCanExecuteAction::CreateSP(this, &STimelineEditor::CanRenameSelectedTrack) )
1023 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &STimelineEditor::OnDeleteSelectedTracks), FCanExecuteAction::CreateSP(this, &STimelineEditor::CanDeleteSelectedTracks) )
1028 Объявляет — int32 CurrentTickGroupNameStringIndex = 0;
1029 Объявляет — const UEnum* TickGroupEnum = StaticEnum<ETickingGroup>();
1030 Если (!TickGroupNamesInitialized && TickGroupEnum)
1033   Вызывает TickGroupNameStrings.Empty()
1034   Цикл — for (int32 TickGroupIndex = 0; TickGroupIndex < TickGroupEnum->NumEnums() - 1; TickGroupIndex++)
1036     Если (!TickGroupEnum->HasMetaData(TEXT("Hidden"), TickGroupIndex))
1038       Вызывает TickGroupNameStrings.Add(MakeShareable(new FString(TickGroupEnum->GetNameStringByIndex(TickGroupIndex))))
1041   Записывает в TickGroupNamesInitialized значение true
1043 Если (TickGroupNamesInitialized && InTimelineObj)
1046   Объявляет — FString CurrentTickGroupNameString = TickGroupEnum->GetNameStringByValue((int64)InTimelineObj->TimelineTickGroup);
1047   Записывает в CurrentTickGroupNameStringIndex значение TickGroupNameStrings.IndexOfByPredicate([CurrentTickGroupNameString](const TSharedPtr<FString> NameString) { return *NameString.Get() == CurrentTickGroupNameString; })
1052 Иначе
1055   Вызывает TickGroupNameStrings.Empty()
1056   Вызывает TickGroupNameStrings.Add(MakeShareable(new FString(TEXT("EnumNotReady"))))
1059 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ // Header, shows name of timeline we are editing SNew(SBorder) . BorderImage( FAppStyle::GetBrush( TEXT("Graph.TitleBackground") ) ) . HAlign(HAlign_Center) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.Title")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 10,0 ) .VAlign(VAlign_Center) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("GraphEditor.TimelineGlyph")) ) ] + SHorizontalBox::Slot() .AutoWidth() . VAlign(VAlign_Center) [ SNew(STextBlock) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 14) ) .ColorAndOpacity( FLinearColor(1,1,1,0.5) ) .Text( this, &STimelineEditor::GetTimelineName ) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ // Box for holding buttons SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f) [ SNew(SPositiveActionButton) .OnGetMenuContent(this, &STimelineEditor::MakeAddButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("Track", "Track")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ // Length label SNew(STextBlock) .Text( LOCTEXT( "Length", "Length" ) ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.0f, 2.0f, 2.0f, 2.0f)) .VAlign(VAlign_Center) [ // Length edit box SAssignNew(TimelineLengthEdit, SEditableTextBox) .Text( this, &STimelineEditor::GetLengthString ) .OnTextCommitted( this, &STimelineEditor::OnLengthStringChanged ) .SelectAllTextWhenFocused(true) .MinDesiredWidth(64) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.Length")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ // Use last keyframe as length check box SAssignNew(UseLastKeyframeCheckBox, SCheckBox) .IsChecked( this, &STimelineEditor::IsUseLastKeyframeChecked ) .OnCheckStateChanged( this, &STimelineEditor::OnUseLastKeyframeChanged ) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("UseLastKeyframe", "Use Last Keyframe")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("TimelineEditor.UseLastKeyframe")) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.UseLastKeyframe")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ // Play check box SAssignNew(PlayCheckBox, SCheckBox) .IsChecked( this, &STimelineEditor::IsAutoPlayChecked ) .OnCheckStateChanged( this, &STimelineEditor::OnAutoPlayChanged ) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("AutoPlay", "AutoPlay")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("TimelineEditor.AutoPlay")) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.AutoPlay")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ // Loop check box SAssignNew(LoopCheckBox, SCheckBox) .IsChecked( this, &STimelineEditor::IsLoopChecked ) .OnCheckStateChanged( this, &STimelineEditor::OnLoopChanged ) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("Loop", "Loop")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("TimelineEditor.Loop")) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.Loop")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ // Replicated check box SAssignNew(ReplicatedCheckBox, SCheckBox) .IsChecked( this, &STimelineEditor::IsReplicatedChecked ) .OnCheckStateChanged( this, &STimelineEditor::OnReplicatedChanged ) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("Replicated", "Replicated")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("TimelineEditor.Replicated")) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.Replicated")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ // Ignore Time Dilation check box SAssignNew(IgnoreTimeDilationCheckBox, SCheckBox) .IsChecked( this, &STimelineEditor::IsIgnoreTimeDilationChecked ) .OnCheckStateChanged( this, &STimelineEditor::OnIgnoreTimeDilationChanged ) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("IgnoreTimeDilation", "Ignore Time Dilation")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("TimelineEditor.IgnoreTimeDilation")) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.IgnoreTimeDilation")) ] ] // Tick Group Controls + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TickGroupLabel", "Tick Group")) .AddMetaData<FTagMetaData>(TEXT("TimelineEditor.TickGroup")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f) .VAlign(VAlign_Center) [ SNew(STextComboBox) .OptionsSource(&TickGroupNameStrings) .InitiallySelectedItem(TickGroupNameStrings[CurrentTickGroupNameStringIndex]) .OnSelectionChanged(this, &STimelineEditor::OnTimelineTickGroupChanged) .ToolTipText(LOCTEXT("TimelineTickGroupDropdownTooltip", "Select the TickGroup you want this timeline to run in.\nTo assign options use context menu on timelines.")) ] ] +SVerticalBox::Slot() .FillHeight(1) [ // The list of tracks SAssignNew( TrackListView, STimelineEdTrackListType ) .ListItemsSource( &TrackList ) .OnGenerateRow( this, &STimelineEditor::MakeTrackWidget ) .OnItemScrolledIntoView(this, &STimelineEditor::OnItemScrolledIntoView) .OnContextMenuOpening(this, &STimelineEditor::MakeContextMenu) .SelectionMode(ESelectionMode::SingleToggle) ] ]
1255 Записывает в TimelineObj значение InTimelineObj
1256 Вызывает check(TimelineObj)
1259 Вызывает OnTimelineChanged()
```

<a id="sym-1045914"></a>

## STimelineEditor::Construct::__anon9826a7630102

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1048 · function

```
STimelineEditor::Construct::__anon9826a7630102(const TSharedPtr<FString> NameString)
```

Лямбда AST · строки 1048–1050

```
1047 Захват лямбды — [CurrentTickGroupNameString]
1049 Возвращает *NameString.Get() == CurrentTickGroupNameString
```

<a id="sym-1045915"></a>

## STimelineEditor::OnTimelineTickGroupChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1263 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void STimelineEditor::OnTimelineTickGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1263–1284

```
1265 Если (TickGroupNamesInitialized && TimelineObj && NewValue.IsValid())
1267   Если (const UEnum* TickGroupEnum = StaticEnum<ETickingGroup>())
1269     Объявляет — ETickingGroup NewTickGroup = (ETickingGroup)TickGroupEnum->GetValueByNameString(*NewValue.Get());
1270     Если (NewTickGroup != TimelineObj->TimelineTickGroup)
1272       Записывает в TimelineObj->TimelineTickGroup значение NewTickGroup
1275       Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1276       Если (UBlueprint* Blueprint = Kismet2->GetBlueprintObj())
1278         Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
1283 Завершает вызов без значения
```

<a id="sym-1045916"></a>

## STimelineEditor::GetTimelineName

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1286 · function

```
FText STimelineEditor::GetTimelineName() const
```

AST · строки 1286–1296

```
1288 Если (TimelineObj != nullptr)
1290   Возвращает FText::FromString(TimelineObj->GetVariableName().ToString())
1292 Иначе
1294   Возвращает LOCTEXT( "NoTimeline", "No Timeline" )
```

<a id="sym-1045917"></a>

## STimelineEditor::GetViewMaxInput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1298 · function

```
float STimelineEditor::GetViewMaxInput() const
```

AST · строки 1298–1301

```
1300 Возвращает ViewMaxInput
```

<a id="sym-1045918"></a>

## STimelineEditor::GetViewMinInput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1303 · function

```
float STimelineEditor::GetViewMinInput() const
```

AST · строки 1303–1306

```
1305 Возвращает ViewMinInput
```

<a id="sym-1045919"></a>

## STimelineEditor::GetViewMaxOutput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1308 · function

```
float STimelineEditor::GetViewMaxOutput() const
```

AST · строки 1308–1311

```
1310 Возвращает ViewMaxOutput
```

<a id="sym-1045920"></a>

## STimelineEditor::GetViewMinOutput

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1313 · function

```
float STimelineEditor::GetViewMinOutput() const
```

AST · строки 1313–1316

```
1315 Возвращает ViewMinOutput
```

<a id="sym-1045921"></a>

## STimelineEditor::GetTimelineLength

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1318 · function

```
float STimelineEditor::GetTimelineLength() const
```

AST · строки 1318–1321

```
1320 Возвращает (TimelineObj != nullptr) ? TimelineObj->TimelineLength : 0.f
```

<a id="sym-1045922"></a>

## STimelineEditor::SetInputViewRange

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1323 · function

```
void STimelineEditor::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 1323–1327

```
1325 Записывает в ViewMaxInput значение InViewMaxInput
1326 Записывает в ViewMinInput значение InViewMinInput
```

<a id="sym-1045923"></a>

## STimelineEditor::SetOutputViewRange

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1329 · function

```
void STimelineEditor::SetOutputViewRange(float InViewMinOutput,float InViewMaxOutput)
```

AST · строки 1329–1333

```
1331 Записывает в ViewMaxOutput значение InViewMaxOutput
1332 Записывает в ViewMinOutput значение InViewMinOutput
```

<a id="sym-1045924"></a>

## STimelineEditor::MakeTrackWidget

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1335 · function

```
TSharedRef<ITableRow> STimelineEditor::MakeTrackWidget(TSharedPtr<FTimelineEdTrack> Track,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1335–1346

```
1337 Вызывает check( Track.IsValid() )
1339 Возвращает SNew(STableRow< TSharedPtr<FTimelineEdTrack> >, OwnerTable ) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TimelineEditor.TrackRowSubtleHighlight")) .Padding(FMargin(0, 0, 0, 2)) [ SNew(STimelineEdTrack, Track, SharedThis(this)) ]
```

<a id="sym-1045925"></a>

## STimelineEditor::CreateNewTrack

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1348 · function

```
void STimelineEditor::CreateNewTrack(FTTTrackBase::ETrackType Type)
```

AST · строки 1348–1447

```
1350 Объявляет — FName TrackName;
1351 Тело цикла — do
1355   Записывает в TrackName значение MakeUniqueObjectName(TimelineObj, UTimelineTemplate::StaticClass(), FName(*(LOCTEXT("NewTrack_DefaultName", "NewTrack").ToString())))
1351 Условие продолжения — (!TimelineObj->IsNewTrackNameValid(TrackName))
1358 Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1359 Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1360 Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1361 Объявляет — UClass* OwnerClass = Blueprint->GeneratedClass;
1362 Вызывает check(OwnerClass)
1364 Объявляет — FText ErrorMessage;
1366 Если (TimelineNode)
1368   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "TimelineEditor_AddNewTrack", "Add new track" ) );
1370   Вызывает TimelineNode->Modify()
1371   Вызывает TimelineObj->Modify()
1373   Записывает в NewTrackPendingRename значение TrackName
1375   Объявляет — FTTTrackId NewTrackId;
1376   Записывает в NewTrackId.TrackType значение Type
1378   Если (Type == FTTTrackBase::TT_Event)
1380     Записывает в NewTrackId.TrackIndex значение TimelineObj->EventTracks.Num()
1382     Объявляет — FTTEventTrack NewTrack;
1383     Вызывает NewTrack.SetTrackName(TrackName, TimelineObj)
1384     Записывает в NewTrack.CurveKeys значение NewObject<UCurveFloat>(OwnerClass, NAME_None, RF_Public)
1385     Записывает в NewTrack.CurveKeys->bIsEventCurve значение true
1386     Вызывает TimelineObj->EventTracks.Add(NewTrack)
1388   Иначе
1388     Если (Type == FTTTrackBase::TT_FloatInterp)
1390       Записывает в NewTrackId.TrackIndex значение TimelineObj->FloatTracks.Num()
1392       Объявляет — FTTFloatTrack NewTrack;
1393       Вызывает NewTrack.SetTrackName(TrackName, TimelineObj)
1395       Записывает в NewTrack.CurveFloat значение FindFirstObject<UCurveFloat>(*TrackName.ToString(), EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous)
1396       Если (NewTrack.CurveFloat == nullptr)
1398         Записывает в NewTrack.CurveFloat значение NewObject<UCurveFloat>(OwnerClass, NAME_None, RF_Public)
1400       Вызывает TimelineObj->FloatTracks.Add(NewTrack)
1402     Иначе
1402       Если (Type == FTTTrackBase::TT_VectorInterp)
1404         Записывает в NewTrackId.TrackIndex значение TimelineObj->VectorTracks.Num()
1406         Объявляет — FTTVectorTrack NewTrack;
1407         Вызывает NewTrack.SetTrackName(TrackName, TimelineObj)
1408         Записывает в NewTrack.CurveVector значение NewObject<UCurveVector>(OwnerClass, NAME_None, RF_Public)
1409         Вызывает TimelineObj->VectorTracks.Add(NewTrack)
1411       Иначе
1411         Если (Type == FTTTrackBase::TT_LinearColorInterp)
1413           Записывает в NewTrackId.TrackIndex значение TimelineObj->LinearColorTracks.Num()
1415           Объявляет — FTTLinearColorTrack NewTrack;
1416           Вызывает NewTrack.SetTrackName(TrackName, TimelineObj)
1417           Записывает в NewTrack.CurveLinearColor значение NewObject<UCurveLinearColor>(OwnerClass, NAME_None, RF_Public)
1418           Вызывает TimelineObj->LinearColorTracks.Add(NewTrack)
1421   Вызывает TimelineObj->AddDisplayTrack(NewTrackId)
1424   Вызывает TimelineNode->ReconstructNode()
1425   Вызывает Kismet2->RefreshEditors()
1428   Вызывает OnTimelineChanged()
1430 Иначе
1433   Записывает в ErrorMessage значение LOCTEXT( "InvalidTimelineNodeCreate","Failed to create track. Timeline node is invalid. Please remove timeline node." )
1436 Если (!ErrorMessage.IsEmpty())
1438   Объявляет — FNotificationInfo Info(ErrorMessage);
1439   Записывает в Info.ExpireDuration значение 3.0f
1440   Записывает в Info.bUseLargeFont значение false
1441   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
1442   Если ( Notification.IsValid() )
1444     Вызывает Notification->SetCompletionState( SNotificationItem::CS_Fail )
```

<a id="sym-1045926"></a>

## STimelineEditor::CreateNewCurve

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1449 · function

```
UCurveBase * STimelineEditor::CreateNewCurve(FTTTrackBase::ETrackType Type)
```

AST · строки 1449–1474

```
1451 Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1452 Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1453 Объявляет — UClass* OwnerClass = Blueprint->GeneratedClass;
1454 Вызывает check(OwnerClass)
1455 Объявляет — UCurveBase* NewCurve = nullptr;
1456 Если (Type == FTTTrackBase::TT_Event)
1458   Записывает в NewCurve значение NewObject<UCurveFloat>(OwnerClass, NAME_None, RF_Public)
1460 Иначе
1460   Если (Type == FTTTrackBase::TT_FloatInterp)
1462     Записывает в NewCurve значение NewObject<UCurveFloat>(OwnerClass, NAME_None, RF_Public)
1464   Иначе
1464     Если (Type == FTTTrackBase::TT_VectorInterp)
1466       Записывает в NewCurve значение NewObject<UCurveVector>(OwnerClass, NAME_None, RF_Public)
1468     Иначе
1468       Если (Type == FTTTrackBase::TT_LinearColorInterp)
1470         Записывает в NewCurve значение NewObject<UCurveLinearColor>(OwnerClass, NAME_None, RF_Public)
1473 Возвращает NewCurve
```

<a id="sym-1045927"></a>

## STimelineEditor::CanDeleteSelectedTracks

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1476 · function

```
bool STimelineEditor::CanDeleteSelectedTracks() const
```

AST · строки 1476–1480

```
1478 Объявляет — int32 SelectedItems = TrackListView->GetNumItemsSelected();
1479 Возвращает (SelectedItems == 1)
```

<a id="sym-1045928"></a>

## STimelineEditor::OnDeleteSelectedTracks

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1482 · function

```
void STimelineEditor::OnDeleteSelectedTracks()
```

AST · строки 1482–1544

```
1484 Если (TimelineObj != nullptr)
1486   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1487   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1488   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1490   Объявляет — TArray< TSharedPtr<FTimelineEdTrack> > SelTracks = TrackListView->GetSelectedItems();
1491   Если (SelTracks.Num() == 1)
1493     Если (TimelineNode)
1495       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "TimelineEditor_DeleteTrack", "Delete track" ) );
1497       Вызывает TimelineNode->Modify()
1498       Вызывает TimelineObj->Modify()
1500       Объявляет — TSharedPtr<FTimelineEdTrack> SelTrack = SelTracks[0];
1501       Объявляет — FTTTrackId TrackId = TimelineObj->GetDisplayTrackId(SelTrack->DisplayIndex);
1502       Объявляет — FTTTrackBase::ETrackType TrackType = (FTTTrackBase::ETrackType)TrackId.TrackType;
1504       Вызывает TimelineObj->RemoveDisplayTrack(SelTrack->DisplayIndex)
1506       Если (TrackType == FTTTrackBase::TT_Event)
1508         Вызывает TimelineObj->EventTracks.RemoveAt(TrackId.TrackIndex)
1510       Иначе
1510         Если (TrackType == FTTTrackBase::TT_FloatInterp)
1512           Вызывает TimelineObj->FloatTracks.RemoveAt(TrackId.TrackIndex)
1514         Иначе
1514           Если (TrackType == FTTTrackBase::TT_VectorInterp)
1516             Вызывает TimelineObj->VectorTracks.RemoveAt(TrackId.TrackIndex)
1518           Иначе
1518             Если (TrackType == FTTTrackBase::TT_LinearColorInterp)
1520               Вызывает TimelineObj->LinearColorTracks.RemoveAt(TrackId.TrackIndex)
1524       Вызывает TimelineNode->ReconstructNode()
1525       Вызывает Kismet2->RefreshEditors()
1528       Вызывает OnTimelineChanged()
1529       Вызывает TrackListView->RebuildList()
1531     Иначе
1533       Объявляет — FNotificationInfo Info( LOCTEXT( "InvalidTimelineNodeDestroy","Failed to destroy track. Timeline node is invalid. Please remove timeline node." ) );
1534       Записывает в Info.ExpireDuration значение 3.0f
1535       Записывает в Info.bUseLargeFont значение false
1536       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
1537       Если ( Notification.IsValid() )
1539         Вызывает Notification->SetCompletionState( SNotificationItem::CS_Fail )
```

<a id="sym-1045929"></a>

## STimelineEditor::GetTimeline

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1546 · function

```
UTimelineTemplate * STimelineEditor::GetTimeline()
```

AST · строки 1546–1549

```
1548 Возвращает TimelineObj
```

<a id="sym-1045930"></a>

## STimelineEditor::OnTimelineChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1551 · function

```
void STimelineEditor::OnTimelineChanged()
```

AST · строки 1551–1579

```
1553 Вызывает TrackList.Empty()
1555 Объявляет — TSharedPtr<FTimelineEdTrack> NewlyCreatedTrack;
1558 Если (TimelineObj != nullptr)
1561   Цикл — for (int32 i = 0; i < TimelineObj->GetNumDisplayTracks(); ++i)
1563     Объявляет — FTTTrackId TrackId = TimelineObj->GetDisplayTrackId(i);
1565     Объявляет — TSharedRef<FTimelineEdTrack> Track = FTimelineEdTrack::Make(i);
1566     Вызывает TrackList.Add(Track)
1568     Объявляет — FTTTrackBase* TrackBase = TimelineEditorHelpers::GetTrackFromTimeline(TimelineObj, Track);
1569     Если (TrackBase->GetTrackName() == NewTrackPendingRename)
1571       Записывает в NewlyCreatedTrack значение Track
1576 Вызывает TrackListView->RequestListRefresh()
1578 Вызывает TrackListView->RequestScrollIntoView(NewlyCreatedTrack)
```

<a id="sym-1045931"></a>

## STimelineEditor::OnItemScrolledIntoView

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1581 · function

```
void STimelineEditor::OnItemScrolledIntoView(TSharedPtr<FTimelineEdTrack> InTrackNode,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 1581–1588

```
1583 Если (NewTrackPendingRename != NAME_None)
1585   Вызывает InTrackNode->OnRenameRequest.ExecuteIfBound()
1586   Записывает в NewTrackPendingRename значение NAME_None
```

<a id="sym-1045932"></a>

## STimelineEditor::IsAutoPlayChecked

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1590 · function

```
ECheckBoxState STimelineEditor::IsAutoPlayChecked() const
```

AST · строки 1590–1593

```
1592 Возвращает (TimelineObj && TimelineObj->bAutoPlay) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045933"></a>

## STimelineEditor::OnAutoPlayChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1595 · function

```
void STimelineEditor::OnAutoPlayChanged(ECheckBoxState NewType)
```

AST · строки 1595–1614

```
1597 Если (TimelineObj)
1599   Записывает в TimelineObj->bAutoPlay значение (NewType == ECheckBoxState::Checked) ? true : false
1602   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1603   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1605   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1606   Если (TimelineNode)
1608     Записывает в TimelineNode->bAutoPlay значение TimelineObj->bAutoPlay
1611     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1045934"></a>

## STimelineEditor::IsLoopChecked

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1617 · function

```
ECheckBoxState STimelineEditor::IsLoopChecked() const
```

AST · строки 1617–1620

```
1619 Возвращает (TimelineObj && TimelineObj->bLoop) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045935"></a>

## STimelineEditor::OnLoopChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1622 · function

```
void STimelineEditor::OnLoopChanged(ECheckBoxState NewType)
```

AST · строки 1622–1641

```
1624 Если (TimelineObj)
1626   Записывает в TimelineObj->bLoop значение (NewType == ECheckBoxState::Checked) ? true : false
1629   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1630   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1632   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1633   Если (TimelineNode)
1635     Записывает в TimelineNode->bLoop значение TimelineObj->bLoop
1638     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1045936"></a>

## STimelineEditor::IsReplicatedChecked

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1643 · function

```
ECheckBoxState STimelineEditor::IsReplicatedChecked() const
```

AST · строки 1643–1646

```
1645 Возвращает (TimelineObj && TimelineObj->bReplicated) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045937"></a>

## STimelineEditor::OnReplicatedChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1648 · function

```
void STimelineEditor::OnReplicatedChanged(ECheckBoxState NewType)
```

AST · строки 1648–1667

```
1650 Если (TimelineObj)
1652   Записывает в TimelineObj->bReplicated значение (NewType == ECheckBoxState::Checked) ? true : false
1655   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1656   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1658   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1659   Если (TimelineNode)
1661     Записывает в TimelineNode->bReplicated значение TimelineObj->bReplicated
1664     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1045938"></a>

## STimelineEditor::IsUseLastKeyframeChecked

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1669 · function

```
ECheckBoxState STimelineEditor::IsUseLastKeyframeChecked() const
```

AST · строки 1669–1672

```
1671 Возвращает (TimelineObj && TimelineObj->LengthMode == ETimelineLengthMode::TL_LastKeyFrame) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045939"></a>

## STimelineEditor::OnUseLastKeyframeChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1674 · function

```
void STimelineEditor::OnUseLastKeyframeChanged(ECheckBoxState NewType)
```

AST · строки 1674–1683

```
1676 Если (TimelineObj)
1678   Записывает в TimelineObj->LengthMode значение (NewType == ECheckBoxState::Checked) ? ETimelineLengthMode::TL_LastKeyFrame : ETimelineLengthMode::TL_TimelineLength
1681   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Kismet2Ptr.Pin()->GetBlueprintObj())
```

<a id="sym-1045940"></a>

## STimelineEditor::IsIgnoreTimeDilationChecked

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1686 · function

```
ECheckBoxState STimelineEditor::IsIgnoreTimeDilationChecked() const
```

AST · строки 1686–1689

```
1688 Возвращает (TimelineObj && TimelineObj->bIgnoreTimeDilation) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1045941"></a>

## STimelineEditor::OnIgnoreTimeDilationChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1691 · function

```
void STimelineEditor::OnIgnoreTimeDilationChanged(ECheckBoxState NewType)
```

AST · строки 1691–1710

```
1693 Если (TimelineObj)
1695   Записывает в TimelineObj->bIgnoreTimeDilation значение (NewType == ECheckBoxState::Checked) ? true : false
1698   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1699   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1702   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
1704   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1705   Если (TimelineNode)
1707     Записывает в TimelineNode->bIgnoreTimeDilation значение TimelineObj->bIgnoreTimeDilation
```

<a id="sym-1045942"></a>

## STimelineEditor::GetLengthString

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1712 · function

```
FText STimelineEditor::GetLengthString() const
```

AST · строки 1712–1720

```
1714 Объявляет — FString LengthString(TEXT("0.0"));
1715 Если (TimelineObj != nullptr)
1717   Записывает в LengthString значение FString::Printf(TEXT("%.2f"), TimelineObj->TimelineLength)
1719 Возвращает FText::FromString(LengthString)
```

<a id="sym-1045943"></a>

## STimelineEditor::OnLengthStringChanged

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1722 · function

```
void STimelineEditor::OnLengthStringChanged(const FText & NewString,ETextCommit::Type CommitInfo)
```

AST · строки 1722–1736

```
1724 Объявляет — bool bCommitted = (CommitInfo == ETextCommit::OnEnter) || (CommitInfo == ETextCommit::OnUserMovedFocus);
1725 Если (TimelineObj != nullptr && bCommitted)
1727   Объявляет — float NewLength = FCString::Atof( *NewString.ToString() );
1728   Если (NewLength > KINDA_SMALL_NUMBER)
1730     Записывает в TimelineObj->TimelineLength значение NewLength
1733     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Kismet2Ptr.Pin()->GetBlueprintObj())
```

<a id="sym-1045944"></a>

## STimelineEditor::OnVerifyTrackNameCommit

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1738 · function

```
bool STimelineEditor::OnVerifyTrackNameCommit(const FText & TrackName,FText & OutErrorMessage,FTTTrackBase * TrackBase,STimelineEdTrack * Track)
```

AST · строки 1738–1780

```
1740 Объявляет — FName RequestedName( *TrackName.ToString() );
1741 Объявляет — bool bValid(true);
1743 Если (TrackName.IsEmpty())
1745   Записывает в OutErrorMessage значение LOCTEXT( "NameMissing_Error", "You must provide a name." )
1746   Записывает в bValid значение false
1748 Иначе
1748   Если (TrackBase->GetTrackName() != RequestedName && false == TimelineObj->IsNewTrackNameValid(RequestedName))
1751     Объявляет — FFormatNamedArguments Args;
1752     Вызывает Args.Add(TEXT("TrackName"), TrackName)
1753     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("AlreadyInUse", "\"{TrackName}\" is already in use."), Args)
1754     Записывает в bValid значение false
1756   Иначе
1758     Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1759     Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1760     Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1761     Если (TimelineNode)
1763       Цикл — for(TArray<UEdGraphPin*>::TIterator PinIt(TimelineNode->Pins);PinIt;++PinIt)
1765         Объявляет — UEdGraphPin* Pin = *PinIt;
1767         Если (Pin->PinName == RequestedName)
1769           Объявляет — FFormatNamedArguments Args;
1770           Вызывает Args.Add(TEXT("TrackName"), TrackName)
1771           Записывает в OutErrorMessage значение FText::Format(LOCTEXT("PinAlreadyInUse", "\"{TrackName}\" is already in use as a default pin!"), Args)
1772           Записывает в bValid значение false
1773           Выходит из ближайшего цикла или switch — break;
1779 Возвращает bValid
```

<a id="sym-1045945"></a>

## STimelineEditor::OnTrackNameCommitted

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1782 · function

```
void STimelineEditor::OnTrackNameCommitted(const FText & StringName,ETextCommit::Type,FTTTrackBase * TrackBase,STimelineEdTrack * Track)
```

AST · строки 1782–1816

```
1784 Объявляет — FName RequestedName( *StringName.ToString() );
1785 Если ( TimelineObj->IsNewTrackNameValid(RequestedName))
1787   Вызывает TimelineObj->Modify()
1788   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1789   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1791   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1793   Если (TimelineNode)
1798     Цикл — for (int32 PinIdx = TimelineNode->Pins.Num() - 1; PinIdx >= 0; --PinIdx)
1800       Объявляет — UEdGraphPin* Pin = TimelineNode->Pins[PinIdx];
1802       Если (Pin->PinName == TrackBase->GetTrackName())
1804         Вызывает Pin->Modify()
1805         Записывает в Pin->PinName значение RequestedName
1806         Выходит из ближайшего цикла или switch — break;
1810     Вызывает TrackBase->SetTrackName(RequestedName, TimelineObj)
1812     Вызывает Kismet2->RefreshEditors()
1813     Вызывает OnTimelineChanged()
```

<a id="sym-1045946"></a>

## STimelineEditor::OnReorderTracks

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1818 · function

```
void STimelineEditor::OnReorderTracks(int32 DisplayIndex,int32 DirectionDelta)
```

AST · строки 1818–1837

```
1820 Если (TimelineObj != nullptr)
1822   Объявляет — const FScopedTransaction Transaction(LOCTEXT("TimelineEditor_DeleteTrack", "Delete track"));
1824   Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1825   Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1826   Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1828   Вызывает TimelineNode->Modify()
1829   Вызывает TimelineObj->Modify()
1831   Вызывает TimelineObj->MoveDisplayTrack(DisplayIndex, DirectionDelta)
1834   Вызывает TimelineNode->ReconstructNode()
1835   Вызывает Kismet2->RefreshEditors()
```

<a id="sym-1045947"></a>

## STimelineEditor::IsCurveAssetSelected

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1839 · function

```
bool STimelineEditor::IsCurveAssetSelected() const
```

AST · строки 1839–1858

```
1842 Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
1844   Объявляет — TArray<UClass*> SelectionList;
1845   Вызывает GEditor->GetContentBrowserSelectionClasses(SelectionList)
1847   Цикл — for( int i=0; i<SelectionList.Num(); i++ )
1849     Объявляет — UClass* Item = SelectionList[i];
1850     Если ( Item->IsChildOf(UCurveBase::StaticClass()))
1852       Возвращает true
1857 Возвращает false
```

<a id="sym-1045948"></a>

## STimelineEditor::CreateNewTrackFromAsset

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1861 · function

```
void STimelineEditor::CreateNewTrackFromAsset()
```

AST · строки 1861–1922

```
1863 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
1864 Объявляет — UCurveBase* SelectedObj = GEditor->GetSelectedObjects()->GetTop<UCurveBase>();
1866 Объявляет — TSharedPtr<FBlueprintEditor> Kismet2 = Kismet2Ptr.Pin();
1867 Объявляет — UBlueprint* Blueprint = Kismet2->GetBlueprintObj();
1868 Объявляет — UK2Node_Timeline* TimelineNode = FBlueprintEditorUtils::FindNodeForTimeline(Blueprint, TimelineObj);
1870 Если ( SelectedObj && TimelineNode )
1872   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "TimelineEditor_CreateFromAsset", "Add new track from asset" ) );
1874   Вызывает TimelineNode->Modify()
1875   Вызывает TimelineObj->Modify()
1877   Объявляет — const FName TrackName = SelectedObj->GetFName();
1879   Если (SelectedObj->IsA( UCurveFloat::StaticClass() ) )
1881     Объявляет — UCurveFloat* FloatCurveObj = CastChecked<UCurveFloat>(SelectedObj);
1882     Если ( FloatCurveObj->bIsEventCurve )
1884       Объявляет — FTTEventTrack NewEventTrack;
1885       Вызывает NewEventTrack.SetTrackName(TrackName, TimelineObj)
1886       Записывает в NewEventTrack.CurveKeys значение CastChecked<UCurveFloat>(SelectedObj)
1887       Записывает в NewEventTrack.bIsExternalCurve значение true
1889       Вызывает TimelineObj->EventTracks.Add(NewEventTrack)
1891     Иначе
1893       Объявляет — FTTFloatTrack NewFloatTrack;
1894       Вызывает NewFloatTrack.SetTrackName(TrackName, TimelineObj)
1895       Записывает в NewFloatTrack.CurveFloat значение CastChecked<UCurveFloat>(SelectedObj)
1896       Записывает в NewFloatTrack.bIsExternalCurve значение true
1898       Вызывает TimelineObj->FloatTracks.Add(NewFloatTrack)
1901   Иначе
1901     Если (SelectedObj->IsA( UCurveVector::StaticClass() ))
1903       Объявляет — FTTVectorTrack NewTrack;
1904       Вызывает NewTrack.SetTrackName(TrackName, TimelineObj)
1905       Записывает в NewTrack.CurveVector значение CastChecked<UCurveVector>(SelectedObj)
1906       Записывает в NewTrack.bIsExternalCurve значение true
1907       Вызывает TimelineObj->VectorTracks.Add(NewTrack)
1909     Иначе
1909       Если (SelectedObj->IsA( UCurveLinearColor::StaticClass() ))
1911         Объявляет — FTTLinearColorTrack NewTrack;
1912         Вызывает NewTrack.SetTrackName(TrackName, TimelineObj)
1913         Записывает в NewTrack.CurveLinearColor значение CastChecked<UCurveLinearColor>(SelectedObj)
1914         Записывает в NewTrack.bIsExternalCurve значение true
1915         Вызывает TimelineObj->LinearColorTracks.Add(NewTrack)
1919   Вызывает TimelineNode->ReconstructNode()
1920   Вызывает Kismet2->RefreshEditors()
```

<a id="sym-1045949"></a>

## STimelineEditor::CanRenameSelectedTrack

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1924 · function

```
bool STimelineEditor::CanRenameSelectedTrack() const
```

AST · строки 1924–1927

```
1926 Возвращает TrackListView->GetNumItemsSelected() == 1
```

<a id="sym-1045950"></a>

## STimelineEditor::OnRequestTrackRename

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1929 · function

```
void STimelineEditor::OnRequestTrackRename() const
```

AST · строки 1929–1934

```
1931 Вызывает check(TrackListView->GetNumItemsSelected() == 1)
1933 Вызывает TrackListView->GetSelectedItems()[0]->OnRenameRequest.Execute()
```

<a id="sym-1045951"></a>

## STimelineEditor::OnKeyDown

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1936 · function

```
FReply STimelineEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1936–1943

```
1938 Если (CommandList->ProcessCommandBindings(InKeyEvent))
1940   Возвращает FReply::Handled()
1942 Возвращает FReply::Unhandled()
```

<a id="sym-1045952"></a>

## STimelineEditor::MakeContextMenu

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1945 · function

```
TSharedPtr<SWidget> STimelineEditor::MakeContextMenu() const
```

AST · строки 1945–1963

```
1948 Объявляет — FMenuBuilder MenuBuilder( true, CommandList );
1950 Вызывает MenuBuilder.AddMenuEntry( FGenericCommands::Get().Rename )
1951 Вызывает MenuBuilder.AddMenuEntry( FGenericCommands::Get().Delete )
1955 Объявляет — TSharedRef<SWidget> SizeSlider = SNew(SSlider) .Value(this, &STimelineEditor::GetSizeScaleValue) .OnValueChanged(const_cast<STimelineEditor*>(this), &STimelineEditor::SetSizeScaleValue);
1959 Вызывает MenuBuilder.AddWidget(SizeSlider, LOCTEXT("TimelineEditorVerticalSize", "Height"))
1962 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1045953"></a>

## STimelineEditor::MakeAddButton

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 1966 · function

```
TSharedRef<SWidget> STimelineEditor::MakeAddButton()
```

AST · строки 1966–2003

```
1968 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1970 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddFloatTrack", "Add Float Track"), LOCTEXT("AddFloatTrackToolTip", "Adds a Float Track."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimelineEditor.AddFloatTrack"), FUIAction(FExecuteAction::CreateRaw(this, &STimelineEditor::CreateNewTrack, FTTTrackBase::TT_FloatInterp)))
1976 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddVectorTrack", "Add Vector Track"), LOCTEXT("AddVectorTrackToolTip", "Adds a Vector Track."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimelineEditor.AddVectorTrack"), FUIAction(FExecuteAction::CreateRaw(this, &STimelineEditor::CreateNewTrack, FTTTrackBase::TT_VectorInterp)))
1982 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddEventTrack", "Add Event Track"), LOCTEXT("AddEventTrackToolTip", "Adds an Event Track."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimelineEditor.AddEventTrack"), FUIAction(FExecuteAction::CreateRaw(this, &STimelineEditor::CreateNewTrack, FTTTrackBase::TT_Event)))
1988 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddColorTrack", "Add Color Track"), LOCTEXT("AddColorTrackToolTip", "Adds a Color Track."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimelineEditor.AddColorTrack"), FUIAction(FExecuteAction::CreateRaw(this, &STimelineEditor::CreateNewTrack, FTTTrackBase::TT_LinearColorInterp)))
1994 Объявляет — FUIAction AddCurveAssetAction(FExecuteAction::CreateRaw(this, &STimelineEditor::CreateNewTrackFromAsset), FCanExecuteAction::CreateRaw(this, &STimelineEditor::IsCurveAssetSelected));
1996 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddExternalAsset", "Add Selected Curve Asset"), LOCTEXT("AddExternalAssetToolTip", "Add the currently selected curve asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TimelineEditor.AddCurveAssetTrack"), AddCurveAssetAction)
2002 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1045954"></a>

## STimelineEditor::GetTimelineDesiredSize

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 2005 · function

```
FVector2D STimelineEditor::GetTimelineDesiredSize() const
```

AST · строки 2005–2008

```
2007 Возвращает FVector2D{ TimelineDesiredSize }
```

<a id="sym-1045955"></a>

## STimelineEditor::SetSizeScaleValue

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 2010 · function

```
void STimelineEditor::SetSizeScaleValue(float NewValue)
```

AST · строки 2010–2014

```
2012 Записывает в TimelineDesiredSize.Y значение NominalTimelineDesiredHeight * (1.0f + NewValue * 5.0f)
2013 Вызывает TrackListView->RequestListRefresh()
```

<a id="sym-1045956"></a>

## STimelineEditor::GetSizeScaleValue

Source/Editor/Kismet/Private/STimelineEditor.cpp, строка 2016 · function

```
float STimelineEditor::GetSizeScaleValue() const
```

AST · строки 2016–2019

```
2018 Возвращает ((TimelineDesiredSize.Y / NominalTimelineDesiredHeight) - 1.0f) / 5.0f
```

<a id="sym-1045957"></a>

## FTimelineEdTrack::Make

Source/Editor/Kismet/Private/STimelineEditor.h, строка 61 · function

```
TSharedRef<FTimelineEdTrack> FTimelineEdTrack::Make(int32 DisplayIndex)
```

AST · строки 61–64

```
63 Возвращает MakeShareable(new FTimelineEdTrack(DisplayIndex))
```

<a id="sym-1045958"></a>

## FTimelineEdTrack::FTimelineEdTrack

Source/Editor/Kismet/Private/STimelineEditor.h, строка 68 · function

```
FTimelineEdTrack::FTimelineEdTrack(int32 InDisplayIndex)
```

AST · строки 68–71

```
69 Инициализирует — : DisplayIndex(InDisplayIndex)
70 Пустое тело функции.
```

<a id="sym-1045959"></a>

## FTimelineEdTrack::FTimelineEdTrack

Source/Editor/Kismet/Private/STimelineEditor.h, строка 74 · function

```
FTimelineEdTrack::FTimelineEdTrack()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1045960"></a>

## STimelineEdTrack::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/STimelineEditor.h, строка 84 · function

```
STimelineEdTrack::SLATE_BEGIN_ARGS(STimelineEdTrack)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1045961"></a>

## STimelineEdTrack::SLATE_END_ARGS

Source/Editor/Kismet/Private/STimelineEditor.h, строка 85 · prototype

```
STimelineEdTrack::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1045962"></a>

## STimelineEdTrack::OnCloseCreateCurveWindow

Source/Editor/Kismet/Private/STimelineEditor.h, строка 120 · prototype

```
void STimelineEdTrack::OnCloseCreateCurveWindow()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045884)

Комментарий исходника

```
Function to destroy popup window
```

<a id="sym-1045963"></a>

## STimelineEdTrack::CreateCurveAsset

Source/Editor/Kismet/Private/STimelineEditor.h, строка 123 · prototype

```
UCurveBase * STimelineEdTrack::CreateCurveAsset()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045892)

Комментарий исходника

```
Function to create curve asset inside the user specified package
```

<a id="sym-1045964"></a>

## STimelineEdTrack::OnCreateExternalCurve

Source/Editor/Kismet/Private/STimelineEditor.h, строка 126 · prototype

```
void STimelineEdTrack::OnCreateExternalCurve()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045885)

Комментарий исходника

```
Callback function to initiate the external curve asset creation process
```

<a id="sym-1045965"></a>

## STimelineEdTrack::CreateUniqueCurveAssetPathName

Source/Editor/Kismet/Private/STimelineEditor.h, строка 129 · prototype

```
FString STimelineEdTrack::CreateUniqueCurveAssetPathName()
```

Комментарий исходника

```
Creates default asset path
```

<a id="sym-1045966"></a>

## STimelineEdTrack::GetExternalCurvePath

Source/Editor/Kismet/Private/STimelineEditor.h, строка 132 · prototype

```
FString STimelineEdTrack::GetExternalCurvePath() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045891)

Комментарий исходника

```
Get the current external curve path
```

<a id="sym-1045967"></a>

## STimelineEdTrack::SwitchToExternalCurve

Source/Editor/Kismet/Private/STimelineEditor.h, строка 135 · prototype

```
void STimelineEdTrack::SwitchToExternalCurve(UCurveBase * AssetCurvePtr)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045886)

Комментарий исходника

```
Function to replace internal curve with an external curve
```

<a id="sym-1045968"></a>

## STimelineEdTrack::UseExternalCurve

Source/Editor/Kismet/Private/STimelineEditor.h, строка 138 · prototype

```
void STimelineEdTrack::UseExternalCurve(UObject * AssetObj)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045887)

Комментарий исходника

```
Function to update track with external curve reference
```

<a id="sym-1045969"></a>

## STimelineEdTrack::UseInternalCurve

Source/Editor/Kismet/Private/STimelineEditor.h, строка 141 · prototype

```
void STimelineEdTrack::UseInternalCurve()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045888)

Комментарий исходника

```
Function to convert external curve to an internal curve
```

<a id="sym-1045970"></a>

## STimelineEdTrack::OnClickClear

Source/Editor/Kismet/Private/STimelineEditor.h, строка 144 · prototype

```
FReply STimelineEdTrack::OnClickClear()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045889)

Комментарий исходника

```
Callback function to replace external curve with an internal curve
```

<a id="sym-1045971"></a>

## STimelineEdTrack::ResetExternalCurveInfo

Source/Editor/Kismet/Private/STimelineEditor.h, строка 147 · prototype

```
void STimelineEdTrack::ResetExternalCurveInfo()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045910)

Комментарий исходника

```
Function to reset external curve info
```

<a id="sym-1045972"></a>

## STimelineEdTrack::CopyCurveData

Source/Editor/Kismet/Private/STimelineEditor.h, строка 150 · prototype

```
void STimelineEdTrack::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045893)

Комментарий исходника

```
Function to copy data from one curve to another
```

<a id="sym-1045973"></a>

## STimelineEdTrack::GetIsExpandedState

Source/Editor/Kismet/Private/STimelineEditor.h, строка 153 · prototype

```
ECheckBoxState STimelineEdTrack::GetIsExpandedState() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045894)

Комментарий исходника

```
Gets whether this track is expanded.
```

<a id="sym-1045974"></a>

## STimelineEdTrack::OnIsExpandedStateChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 155 · prototype

```
void STimelineEdTrack::OnIsExpandedStateChanged(ECheckBoxState IsExpandedState)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045895)

Комментарий исходника

```
Callback for when the expanded state for this track changes.
```

<a id="sym-1045975"></a>

## STimelineEdTrack::GetContentVisibility

Source/Editor/Kismet/Private/STimelineEditor.h, строка 158 · prototype

```
EVisibility STimelineEdTrack::GetContentVisibility() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045896)

Комментарий исходника

```
Gets whether or not the content of this track should be visible, based on whether or not it's expanded.
```

<a id="sym-1045976"></a>

## STimelineEdTrack::GetIsCurveViewSynchronizedState

Source/Editor/Kismet/Private/STimelineEditor.h, строка 161 · prototype

```
ECheckBoxState STimelineEdTrack::GetIsCurveViewSynchronizedState() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045897)

Комментарий исходника

```
Gets a check box state representing whether or not this track's curve view is synchronized with other tracks.
```

<a id="sym-1045977"></a>

## STimelineEdTrack::OnIsCurveViewSynchronizedStateChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 163 · prototype

```
void STimelineEdTrack::OnIsCurveViewSynchronizedStateChanged(ECheckBoxState IsCurveViewSynchronized)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045898)

Комментарий исходника

```
Callback for when the check box state representing whether or not this track's curve view is synchronized with other tracks changes.
```

<a id="sym-1045978"></a>

## STimelineEdTrack::OnMoveUp

Source/Editor/Kismet/Private/STimelineEditor.h, строка 166 · prototype

```
FReply STimelineEdTrack::OnMoveUp()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045899)

Комментарий исходника

```
Moves selected track up in the track list
```

<a id="sym-1045979"></a>

## STimelineEdTrack::CanMoveUp

Source/Editor/Kismet/Private/STimelineEditor.h, строка 168 · prototype

```
bool STimelineEdTrack::CanMoveUp() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045900)

Комментарий исходника

```
Checks if you can move the selected track up
```

<a id="sym-1045980"></a>

## STimelineEdTrack::OnMoveDown

Source/Editor/Kismet/Private/STimelineEditor.h, строка 171 · prototype

```
FReply STimelineEdTrack::OnMoveDown()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045901)

Комментарий исходника

```
Moves selected track down in the track list
```

<a id="sym-1045981"></a>

## STimelineEdTrack::CanMoveDown

Source/Editor/Kismet/Private/STimelineEditor.h, строка 173 · prototype

```
bool STimelineEdTrack::CanMoveDown() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045902)

Комментарий исходника

```
Checks if you can move the selected track down
```

<a id="sym-1045982"></a>

## STimelineEdTrack::MoveTrack

Source/Editor/Kismet/Private/STimelineEditor.h, строка 175 · prototype

```
void STimelineEdTrack::MoveTrack(int32 DirectionDelta)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045903)

<a id="sym-1045983"></a>

## STimelineEdTrack::GetMinInput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 178 · prototype

```
float STimelineEdTrack::GetMinInput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045904)

Комментарий исходника

```
Get the minimum input for the curve view.
```

<a id="sym-1045984"></a>

## STimelineEdTrack::GetMaxInput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 180 · prototype

```
float STimelineEdTrack::GetMaxInput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045905)

Комментарий исходника

```
Get the maximum input for the curve view.
```

<a id="sym-1045985"></a>

## STimelineEdTrack::GetMinOutput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 183 · prototype

```
float STimelineEdTrack::GetMinOutput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045906)

Комментарий исходника

```
Get the minimum output for the curve view.
```

<a id="sym-1045986"></a>

## STimelineEdTrack::GetMaxOutput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 185 · prototype

```
float STimelineEdTrack::GetMaxOutput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045907)

Комментарий исходника

```
Get the maximum output for the curve view.
```

<a id="sym-1045987"></a>

## STimelineEdTrack::OnSetInputViewRange

Source/Editor/Kismet/Private/STimelineEditor.h, строка 188 · prototype

```
void STimelineEdTrack::OnSetInputViewRange(float Min,float Max)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045908)

Комментарий исходника

```
Callback to set the input view range for the curve editor.
```

<a id="sym-1045988"></a>

## STimelineEdTrack::OnSetOutputViewRange

Source/Editor/Kismet/Private/STimelineEditor.h, строка 190 · prototype

```
void STimelineEdTrack::OnSetOutputViewRange(float Min,float Max)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045909)

Комментарий исходника

```
Callback to set the output view range for the curve editor.
```

<a id="sym-1045989"></a>

## STimelineEdTrack::OnChooseCurve

Source/Editor/Kismet/Private/STimelineEditor.h, строка 192 · prototype

```
void STimelineEdTrack::OnChooseCurve(const FAssetData & InObject)
```

[Разбор связанной реализации](symbols-1046.md#sym-1045890)

Комментарий исходника

```
Callback when the user picks a curve from the asset picker for a track
```

<a id="sym-1045990"></a>

## STimelineEdTrack::GetTrackBase

Source/Editor/Kismet/Private/STimelineEditor.h, строка 195 · prototype

```
FTTTrackBase * STimelineEdTrack::GetTrackBase()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045911)

Комментарий исходника

```
helper function to make getting expanded and synchronized state easier
```

<a id="sym-1045991"></a>

## STimelineEdTrack::GetTrackBase

Source/Editor/Kismet/Private/STimelineEditor.h, строка 196 · prototype

```
const FTTTrackBase * STimelineEdTrack::GetTrackBase() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045912)

<a id="sym-1045992"></a>

## STimelineEditor::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/STimelineEditor.h, строка 213 · function

```
STimelineEditor::SLATE_BEGIN_ARGS(STimelineEditor)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1045993"></a>

## STimelineEditor::GetTimeline

Source/Editor/Kismet/Private/STimelineEditor.h, строка 272 · prototype

```
UTimelineTemplate * STimelineEditor::GetTimeline()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045929)

Комментарий исходника

```
Get the timeline object that we are currently editing
```

<a id="sym-1045994"></a>

## STimelineEditor::OnTimelineChanged

Source/Editor/Kismet/Private/STimelineEditor.h, строка 275 · prototype

```
void STimelineEditor::OnTimelineChanged()
```

[Разбор связанной реализации](symbols-1046.md#sym-1045930)

Комментарий исходника

```
Called when the timeline changes to get the editor to refresh its state
```

<a id="sym-1045995"></a>

## STimelineEditor::Construct

Source/Editor/Kismet/Private/STimelineEditor.h, строка 277 · prototype

```
void STimelineEditor::Construct(const FArguments & InArgs,TSharedPtr<FBlueprintEditor> InKismet2,UTimelineTemplate * InTimelineObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1045996"></a>

## STimelineEditor::GetViewMinInput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 279 · prototype

```
float STimelineEditor::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045918)

<a id="sym-1045997"></a>

## STimelineEditor::GetViewMaxInput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 280 · prototype

```
float STimelineEditor::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045917)

<a id="sym-1045998"></a>

## STimelineEditor::GetViewMinOutput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 281 · prototype

```
float STimelineEditor::GetViewMinOutput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045920)

<a id="sym-1045999"></a>

## STimelineEditor::GetViewMaxOutput

Source/Editor/Kismet/Private/STimelineEditor.h, строка 282 · prototype

```
float STimelineEditor::GetViewMaxOutput() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045919)

<a id="sym-1046000"></a>

## STimelineEditor::GetTimelineLength

Source/Editor/Kismet/Private/STimelineEditor.h, строка 285 · prototype

```
float STimelineEditor::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1046.md#sym-1045921)

Комментарий исходника

```
Return length of timeline
```

