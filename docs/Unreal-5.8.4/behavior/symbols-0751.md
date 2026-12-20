# Записи 750001–751000

[По модулям](README.md) · [Предыдущий том](symbols-0750.md) · [Следующий том](symbols-0752.md)

<a id="sym-750001"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 275 · function

```
TSharedPtr<FStateTreeEditorModeToolkit> FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740202(const UAssetEditorToolkitMenuContext* InContext)
```

Лямбда AST · строки 275–291

```
274 Захват лямбды — []
276 Если (InContext)
278   Если (TSharedPtr<FAssetEditorToolkit> SharedToolkit = InContext->Toolkit.Pin())
280     Если (UStateTreeEditorMode* Mode = Cast<UStateTreeEditorMode>(SharedToolkit->GetEditorModeManager().GetActiveScriptableMode(UStateTreeEditorMode::EM_StateTree)))
282       Если (TSharedPtr<FModeToolkit> Toolkit = Mode->GetToolkit().Pin())
284         Возвращает StaticCastSharedPtr<FStateTreeEditorModeToolkit>(Toolkit)
290 Возвращает nullptr
```

<a id="sym-750002"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 294 · function

```
FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740302(FToolMenuSection& InSection)
```

Лямбда AST · строки 294–324

```
293 Захват лямбды — [GetToolkitFromAssetEditorContext]
295 Если (UAssetEditorToolkitMenuContext* ToolkitContextObject = InSection.FindContext<UAssetEditorToolkitMenuContext>())
297   Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
298   Объявляет — FToolMenuEntry& CompileButton = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Compile, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateLambda([GetToolkitFromAssetEditorContext, ToolkitContextObject]() -> FSlateIcon { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GetCompileStatusImage(); } return FSlateIcon(); })) );
312   Записывает в CompileButton.Name значение "StateTreeCompile"
313   Записывает в CompileButton.StyleNameOverride значение "CalloutToolbar"
315   Объявляет — FToolMenuEntry& CompileOptions = InSection.AddEntry(FToolMenuEntry::InitComboButton( "CompileComboButton", FUIAction(), FNewToolMenuDelegate::CreateStatic(&UE::StateTree::Editor::Internal::GenerateCompileOptionsMenu), LOCTEXT("CompileOptions_ToolbarTooltip", "Options to customize how State Trees compile") ));
321   Записывает в CompileOptions.StyleNameOverride значение "CalloutToolbar"
322   Записывает в CompileOptions.ToolBarData.bSimpleComboBox значение true
```

<a id="sym-750003"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740302::__anon68dd6f740402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 303 · function

```
FSlateIcon FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740302::__anon68dd6f740402()
```

Лямбда AST · строки 303–310

```
302 Захват лямбды — [GetToolkitFromAssetEditorContext, ToolkitContextObject]
304 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
306   Возвращает SharedToolkit->GetCompileStatusImage()
309 Возвращает FSlateIcon()
```

<a id="sym-750004"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 330 · function

```
FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502(FToolMenuSection& InSection)
```

Лямбда AST · строки 330–438

```
329 Захват лямбды — [GetToolkitFromAssetEditorContext]
331 Если (UAssetEditorToolkitMenuContext* ToolkitContextObject = InSection.FindContext<UAssetEditorToolkitMenuContext>())
333   Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton( "CreateNewTaskComboButton", FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> bool { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { if(UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree()) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData)) { if (const UStateTreeSchema* Schema = EditorData->Schema.Get()) { return Schema->IsClassAllowed(UStateTreeTaskBlueprintBase::StaticClass()); } } } } return false; })), FOnGetContent::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> TSharedRef<SWidget> { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GenerateTaskBPBaseClassesMenu(); } return SNullWidget::NullWidget; }), LOCTEXT("CreateNewTask_Title", "New Task"), LOCTEXT("CreateNewTask_ToolbarTooltip", "Create a new Blueprint State Tree Task"), GetNewTaskButtonImage() ))
368   Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton( "CreateNewConditionComboButton", FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> bool { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { if(UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree()) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData)) { if (const UStateTreeSchema* Schema = EditorData->Schema.Get()) { return Schema->IsClassAllowed(UStateTreeConditionBlueprintBase::StaticClass()); } } } } return false; })), FOnGetContent::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> TSharedRef<SWidget> { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GenerateConditionBPBaseClassesMenu(); } return SNullWidget::NullWidget; }), LOCTEXT("CreateNewCondition_Title", "New Condition"), LOCTEXT("CreateNewCondition_ToolbarTooltip", "Create a new Blueprint State Tree Condition"), GetNewConditionButtonImage() ))
403   Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton( "CreateNewConsiderationComboButton", FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> bool { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { if(UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree()) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData)) { if (const UStateTreeSchema* Schema = EditorData->Schema.Get()) { return Schema->IsClassAllowed(UStateTreeConsiderationBlueprintBase::StaticClass()); } } } } return false; })), FOnGetContent::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> TSharedRef<SWidget> { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GenerateConsiderationBPBaseClassesMenu(); } return SNullWidget::NullWidget; }), LOCTEXT("CreateNewConsideration_Title", "New Consideration"), LOCTEXT("CreateNewConsideration_ToolbarTooltip", "Create a new Blueprint State Tree Utility Consideration"), GetNewConsiderationButtonImage() ))
```

<a id="sym-750005"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 337 · function

```
bool FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740602()
```

Лямбда AST · строки 337–353

```
336 Захват лямбды — [ToolkitContextObject, GetToolkitFromAssetEditorContext]
338 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
340   Если (UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree())
342     Если (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData))
344       Если (const UStateTreeSchema* Schema = EditorData->Schema.Get())
346         Возвращает Schema->IsClassAllowed(UStateTreeTaskBlueprintBase::StaticClass())
352 Возвращает false
```

<a id="sym-750006"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 355 · function

```
TSharedRef<SWidget> FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740702()
```

Лямбда AST · строки 355–362

```
354 Захват лямбды — [ToolkitContextObject, GetToolkitFromAssetEditorContext]
356 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
358   Возвращает SharedToolkit->GenerateTaskBPBaseClassesMenu()
361 Возвращает SNullWidget::NullWidget
```

<a id="sym-750007"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 372 · function

```
bool FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740802()
```

Лямбда AST · строки 372–388

```
371 Захват лямбды — [ToolkitContextObject, GetToolkitFromAssetEditorContext]
373 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
375   Если (UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree())
377     Если (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData))
379       Если (const UStateTreeSchema* Schema = EditorData->Schema.Get())
381         Возвращает Schema->IsClassAllowed(UStateTreeConditionBlueprintBase::StaticClass())
387 Возвращает false
```

<a id="sym-750008"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 390 · function

```
TSharedRef<SWidget> FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740902()
```

Лямбда AST · строки 390–397

```
389 Захват лямбды — [ToolkitContextObject, GetToolkitFromAssetEditorContext]
391 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
393   Возвращает SharedToolkit->GenerateConditionBPBaseClassesMenu()
396 Возвращает SNullWidget::NullWidget
```

<a id="sym-750009"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 407 · function

```
bool FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740a02()
```

Лямбда AST · строки 407–423

```
406 Захват лямбды — [ToolkitContextObject, GetToolkitFromAssetEditorContext]
408 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
410   Если (UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree())
412     Если (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData))
414       Если (const UStateTreeSchema* Schema = EditorData->Schema.Get())
416         Возвращает Schema->IsClassAllowed(UStateTreeConsiderationBlueprintBase::StaticClass())
422 Возвращает false
```

<a id="sym-750010"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 425 · function

```
TSharedRef<SWidget> FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar::__anon68dd6f740502::__anon68dd6f740b02()
```

Лямбда AST · строки 425–432

```
424 Захват лямбды — [ToolkitContextObject, GetToolkitFromAssetEditorContext]
426 Если (TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject))
428   Возвращает SharedToolkit->GenerateConsiderationBPBaseClassesMenu()
431 Возвращает SNullWidget::NullWidget
```

<a id="sym-750011"></a>

## FStateTreeEditorModeToolkit::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 450 · function

```
UStateTree * FStateTreeEditorModeToolkit::GetStateTree() const
```

AST · строки 450–453

```
452 Возвращает EditorHost ? EditorHost->GetStateTree() : nullptr
```

<a id="sym-750012"></a>

## FStateTreeEditorModeToolkit::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 455 · function

```
void FStateTreeEditorModeToolkit::OnStateTreeChanged()
```

AST · строки 455–463

```
458 Вызывает UpdateStateTreeOutliner()
460 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
461   Вызывает UpdateDebuggerView()
```

<a id="sym-750013"></a>

## UE::StateTree::Editor::FEditorNodeClassFilter::IsClassAllowed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 472 · function

```
bool UE::StateTree::Editor::FEditorNodeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 472–476

```
474 Вызывает check(InClass)
475 Возвращает InClass->IsChildOf(ClassType::StaticClass())
```

<a id="sym-750014"></a>

## UE::StateTree::Editor::FEditorNodeClassFilter::IsUnloadedClassAllowed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 478 · function

```
bool UE::StateTree::Editor::FEditorNodeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 478–481

```
480 Возвращает InUnloadedClassData->IsChildOf(ClassType::StaticClass())
```

<a id="sym-750015"></a>

## FStateTreeEditorModeToolkit::GetNewTaskButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 489 · function

```
FSlateIcon FStateTreeEditorModeToolkit::GetNewTaskButtonImage()
```

Возвращает результат FSlateIcon с аргументами "StateTreeEditorStyle", "StateTreeEditor.Tasks.Large". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает FSlateIcon("StateTreeEditorStyle", "StateTreeEditor.Tasks.Large")
```

<a id="sym-750016"></a>

## FStateTreeEditorModeToolkit::GenerateTaskBPBaseClassesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 494 · function

```
TSharedRef<SWidget> FStateTreeEditorModeToolkit::GenerateTaskBPBaseClassesMenu() const
```

AST · строки 494–503

```
496 Объявляет — FClassViewerInitializationOptions Options;
497 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
498 Вызывает Options.ClassFilters.Add(MakeShareable(new UE::StateTree::Editor::FStateTreeTaskBPClassFilter))
500 Объявляет — FOnClassPicked OnPicked(FOnClassPicked::CreateSP(this, &FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked));
502 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-750017"></a>

## FStateTreeEditorModeToolkit::GetNewConditionButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 505 · function

```
FSlateIcon FStateTreeEditorModeToolkit::GetNewConditionButtonImage()
```

Возвращает результат FSlateIcon с аргументами "StateTreeEditorStyle", "StateTreeEditor.Conditions.Large". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает FSlateIcon("StateTreeEditorStyle", "StateTreeEditor.Conditions.Large")
```

<a id="sym-750018"></a>

## FStateTreeEditorModeToolkit::GenerateConditionBPBaseClassesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 510 · function

```
TSharedRef<SWidget> FStateTreeEditorModeToolkit::GenerateConditionBPBaseClassesMenu() const
```

AST · строки 510–519

```
512 Объявляет — FClassViewerInitializationOptions Options;
513 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
514 Вызывает Options.ClassFilters.Add(MakeShareable(new UE::StateTree::Editor::FStateTreeConditionBPClassFilter))
516 Объявляет — FOnClassPicked OnPicked(FOnClassPicked::CreateSP(this, &FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked));
518 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-750019"></a>

## FStateTreeEditorModeToolkit::GetNewConsiderationButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 521 · function

```
FSlateIcon FStateTreeEditorModeToolkit::GetNewConsiderationButtonImage()
```

Возвращает результат FSlateIcon с аргументами "StateTreeEditorStyle", "StateTreeEditor.Utility.Large". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает FSlateIcon("StateTreeEditorStyle", "StateTreeEditor.Utility.Large")
```

<a id="sym-750020"></a>

## FStateTreeEditorModeToolkit::GenerateConsiderationBPBaseClassesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 526 · function

```
TSharedRef<SWidget> FStateTreeEditorModeToolkit::GenerateConsiderationBPBaseClassesMenu() const
```

AST · строки 526–535

```
528 Объявляет — FClassViewerInitializationOptions Options;
529 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
530 Вызывает Options.ClassFilters.Add(MakeShareable(new UE::StateTree::Editor::FStateTreeConsiderationBPClassFilter))
532 Объявляет — FOnClassPicked OnPicked(FOnClassPicked::CreateSP(this, &FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked));
534 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-750021"></a>

## FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 537 · function

```
void FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked(UClass * NodeClass) const
```

AST · строки 537–587

```
539 Вызывает check(NodeClass)
541 Объявляет — UStateTreeEditorMode* EditorMode = WeakEditorMode.Get();
542 Если (EditorMode == nullptr)
544   Завершает вызов без значения
546 Объявляет — UStateTree* StateTree = EditorMode->GetStateTree();
547 Если (StateTree == nullptr)
549   Завершает вызов без значения
552 Объявляет — const FString ClassName = FBlueprintEditorUtils::GetClassNameWithoutSuffix(NodeClass);
553 Объявляет — const FString PathName = FPaths::GetPath(StateTree->GetOutermost()->GetPathName());
557 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
558 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
559 Записывает в SaveAssetDialogConfig.DefaultPath значение PathName
560 Записывает в SaveAssetDialogConfig.DefaultAssetName значение ClassName + TEXT("_New")
561 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
563 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
564 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
565 Если (!SaveObjectPath.IsEmpty())
567   Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
568   Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
569   Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
571   Если (UPackage* Package = CreatePackage(*SavePackageName))
574     Если (UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(NodeClass, Package, FName(*SaveAssetName), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass()))
576       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP)
579       Вызывает FAssetRegistryModule::AssetCreated(NewBP)
581       Вызывает Package->MarkPackageDirty()
586 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-750022"></a>

## FStateTreeEditorModeToolkit::GetStatisticsText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 589 · function

```
FText FStateTreeEditorModeToolkit::GetStatisticsText() const
```

AST · строки 589–619

```
591 Объявляет — UStateTreeEditorMode* EditorMode = WeakEditorMode.Get();
592 Если (EditorMode == nullptr)
594   Возвращает FText::GetEmpty()
597 Объявляет — UStateTree* StateTree = EditorMode->GetStateTree();
598 Если (StateTree == nullptr)
600   Возвращает FText::GetEmpty()
604 Объявляет — TArray<FStateTreeMemoryUsage> MemoryUsages = StateTree->CalculateEstimatedMemoryUsage();
605 Если (MemoryUsages.IsEmpty())
607   Возвращает FText::GetEmpty()
610 Объявляет — TArray<FText> Rows;
611 Перебор — for (const FStateTreeMemoryUsage& Usage : MemoryUsages)
613   Объявляет — const FText SizeText = FText::AsMemory(Usage.EstimatedMemoryUsage);
614   Объявляет — const FText NumNodesText = FText::AsNumber(Usage.NodeCount);
615   Вызывает Rows.Add(FText::Format(LOCTEXT("UsageRow", "{0}: {1}, {2} nodes"), FText::FromString(Usage.Name), SizeText, NumNodesText))
618 Возвращает FText::Join(FText::FromString(TEXT("\n")), Rows)
```

<a id="sym-750023"></a>

## FStateTreeEditorModeToolkit::GetBindingCollection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 621 · function

```
const FPropertyBindingBindingCollection * FStateTreeEditorModeToolkit::GetBindingCollection() const
```

AST · строки 621–637

```
623 Если (TStrongObjectPtr<UStateTreeEditorMode> EditorMode = WeakEditorMode.Pin())
625   Если (UStateTree* StateTree = EditorMode->GetStateTree())
627     Если (UStateTreeEditingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
629       Если (const UStateTreeEditorData* EditorData = Subsystem->FindOrAddViewModel(StateTree)->GetStateTreeEditorData())
631         Возвращает EditorData->GetPropertyEditorBindings()
636 Возвращает nullptr
```

<a id="sym-750024"></a>

## FStateTreeEditorModeToolkit::UpdateStateTreeOutliner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 639 · function

```
void FStateTreeEditorModeToolkit::UpdateStateTreeOutliner()
```

AST · строки 639–657

```
641 Записывает в StateTreeOutliner значение SNullWidget::NullWidget
642 Если (UStateTreeEditorMode* EditorMode = WeakEditorMode.Get())
644   Если (EditorMode && EditorMode->GetStateTree())
646     Если (UStateTreeEditingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
648       Записывает в StateTreeOutliner значение SNew(SStateTreeOutliner, Subsystem->FindOrAddViewModel(EditorMode->GetStateTree()), GetToolkitCommands())
653 Если (TSharedPtr<SDockTab> SharedOutlinerTab = WeakOutlinerTab.Pin())
655   Вызывает SharedOutlinerTab->SetContent(StateTreeOutliner.ToSharedRef())
```

<a id="sym-750025"></a>

## FStateTreeEditorModeToolkit::UpdateDebuggerView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 660 · function

```
void FStateTreeEditorModeToolkit::UpdateDebuggerView()
```

AST · строки 660–688

```
662 Объявляет — TSharedRef<SWidget> DebuggerView = SNullWidget::NullWidget;
663 Объявляет — TSharedPtr<SDockTab> SharedDebuggerTab = WeakDebuggerTab.Pin();
665 Если (SharedDebuggerTab)
670   Вызывает SharedDebuggerTab->SetContent(DebuggerView)
673 Если (UStateTreeEditorMode* EditorMode = WeakEditorMode.Get())
675   Если (UStateTree* StateTree = EditorMode->GetStateTree())
677     Если (UStateTreeEditingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
679       Записывает в DebuggerView значение SNew(SStateTreeDebuggerView, StateTree, Subsystem->FindOrAddViewModel(StateTree), GetToolkitCommands())
684 Если (SharedDebuggerTab)
686   Вызывает SharedDebuggerTab->SetContent(DebuggerView)
```

<a id="sym-750026"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogStateTreeEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-750027"></a>

## UE::StateTree::Editor::InitNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 69 · function

```
TSharedRef<FStateTreeNodeClassCache> UE::StateTree::Editor::InitNodeClassCache()
```

AST · строки 69–83

```
71 Объявляет — TSharedRef<FStateTreeNodeClassCache> NodeClassCache = MakeShareable(new FStateTreeNodeClassCache());
72 Вызывает NodeClassCache->AddRootScriptStruct(FStateTreeEvaluatorBase::StaticStruct())
73 Вызывает NodeClassCache->AddRootScriptStruct(FStateTreeTaskBase::StaticStruct())
74 Вызывает NodeClassCache->AddRootScriptStruct(FStateTreeConditionBase::StaticStruct())
75 Вызывает NodeClassCache->AddRootScriptStruct(FStateTreeConsiderationBase::StaticStruct())
76 Вызывает NodeClassCache->AddRootScriptStruct(FStateTreePropertyFunctionBase::StaticStruct())
77 Вызывает NodeClassCache->AddRootClass(UStateTreeEvaluatorBlueprintBase::StaticClass())
78 Вызывает NodeClassCache->AddRootClass(UStateTreeTaskBlueprintBase::StaticClass())
79 Вызывает NodeClassCache->AddRootClass(UStateTreeConditionBlueprintBase::StaticClass())
80 Вызывает NodeClassCache->AddRootClass(UStateTreeConsiderationBlueprintBase::StaticClass())
81 Вызывает NodeClassCache->AddRootClass(UStateTreeSchema::StaticClass())
82 Возвращает NodeClassCache
```

<a id="sym-750028"></a>

## UE::StateTree::Editor::Private::FStateTreeEditorDebugInfoProvider::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 94 · function

```
FText UE::StateTree::Editor::Private::FStateTreeEditorDebugInfoProvider::GetNodeDescription(TNotNull<const UStateTree * > StateTree,FStateTreeIndex16 NodeIndex) const
```

AST · строки 94–144

```
96 Объявляет — const FStateTreeNodeBase* Node = StateTree->GetNode(NodeIndex.Get()).GetPtr<FStateTreeNodeBase>();
98 Если (Node)
100   Если (UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData))
102     Объявляет — FStateTreeDataView NodeDataView;
104     Объявляет — auto SetNodeDataView = [&NodeDataView, Node](auto& DataContainer) { // const casts needed as FStateTreeDataView doesn't accept const UObject* & FConstStructView if (Node->InstanceDataHandle.IsObjectSource()) { NodeDataView = FStateTreeDataView(const_cast<UObject*>(DataContainer.GetObject(Node->InstanceTemplateIndex.Get()))); } else { FConstStructView StructView = DataContainer.GetStruct(Node->InstanceTemplateIndex.Get()); NodeDataView = FStateTreeDataView(StructView.GetScriptStruct(), const_cast<uint8*>(StructView.GetMemory())); } };
118     Если (Node->InstanceDataHandle.GetSource() == EStateTreeDataSourceType::EvaluationScopeInstanceData || Node->InstanceDataHandle.GetSource() == EStateTreeDataSourceType::EvaluationScopeInstanceDataObject)
121       Вызывает SetNodeDataView(StateTree->GetDefaultEvaluationScopeInstanceData())
123     Иначе
123       Если (Node->InstanceDataHandle.GetSource() == EStateTreeDataSourceType::SharedInstanceData || Node->InstanceDataHandle.GetSource() == EStateTreeDataSourceType::SharedInstanceDataObject)
126         Вызывает SetNodeDataView(*StateTree->GetSharedInstanceData())
128       Иначе
130         Вызывает SetNodeDataView(StateTree->GetDefaultInstanceData())
133     Если (NodeDataView.IsValid())
135       Объявляет — const FGuid NodeID = StateTree->GetNodeIdFromIndex(NodeIndex);
136       Объявляет — const FStateTreeBindingLookup BindingLookup(EditorData);
138       Возвращает Node->GetDescription(NodeID, NodeDataView, BindingLookup, EStateTreeNodeFormatting::Text)
143 Возвращает FText::FromString(FString::Printf(TEXT("%s"), Node ? *Node->Name.ToString() : *("Invalid Node Index: " + LexToString(NodeIndex.Get()))))
```

<a id="sym-750029"></a>

## UE::StateTree::Editor::Private::FStateTreeEditorDebugInfoProvider::GetNodeDescription::__anone3548e0f0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 105 · function

```
UE::StateTree::Editor::Private::FStateTreeEditorDebugInfoProvider::GetNodeDescription::__anone3548e0f0102(auto& DataContainer)
```

Лямбда AST · строки 105–116

```
104 Захват лямбды — [&NodeDataView, Node]
107 Если (Node->InstanceDataHandle.IsObjectSource())
109   Записывает в NodeDataView значение FStateTreeDataView(const_cast<UObject*>(DataContainer.GetObject(Node->InstanceTemplateIndex.Get())))
111 Иначе
113   Объявляет — FConstStructView StructView = DataContainer.GetStruct(Node->InstanceTemplateIndex.Get());
114   Записывает в NodeDataView значение FStateTreeDataView(StructView.GetScriptStruct(), const_cast<uint8*>(StructView.GetMemory()))
```

<a id="sym-750030"></a>

## UE::StateTree::Editor::Private::HandleEnableEditorDebugInfoProvider

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 149 · function

```
void UE::StateTree::Editor::Private::HandleEnableEditorDebugInfoProvider(IConsoleVariable *)
```

AST · строки 149–159

```
151 Если (bEnableEditorDebugInfoProvider)
153   Вызывает IStateTreeModule::Get().SetDebugInfoProvider(MakeShared<UE::StateTree::Editor::Private::FStateTreeEditorDebugInfoProvider>())
155 Иначе
157   Вызывает IStateTreeModule::Get().SetDebugInfoProvider(nullptr)
```

<a id="sym-750031"></a>

## FStateTreeEditorModule::GetModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 172 · function

```
FStateTreeEditorModule & FStateTreeEditorModule::GetModule()
```

Границы Ctags · строки 172–175

```
174 Возвращает FModuleManager::LoadModuleChecked<FStateTreeEditorModule>("StateTreeEditorModule")
```

<a id="sym-750032"></a>

## FStateTreeEditorModule::GetModulePtr

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 177 · function

```
FStateTreeEditorModule * FStateTreeEditorModule::GetModulePtr()
```

AST · строки 177–180

```
179 Возвращает FModuleManager::GetModulePtr<FStateTreeEditorModule>("StateTreeEditorModule")
```

<a id="sym-750033"></a>

## FStateTreeEditorModule::StartupModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 182 · function

```
void FStateTreeEditorModule::StartupModule()
```

AST · строки 182–281

```
184 Вызывает UE::StateTree::Compiler::FCompilerManager::Startup()
186 Вызывает UE::StateTree::Delegates::OnRequestEditorHash.BindRaw(this, &FStateTreeEditorModule::HandleRequestEditorHash)
187 Вызывает UE::StateTree::Delegates::Private::OnCompileIfChanged.BindRaw(this, &FStateTreeEditorModule::HandleCompileIfChanged)
188 Вызывает UE::StateTree::Delegates::Private::OnStateTreeMarkedAsModified.BindStatic(&UE::StateTree::Compiler::FCompilerManager::MarkAsModified)
189 Вызывает UE::StateTree::Delegates::Private::OnRequestAssetRegistryTags.BindRaw(this, &FStateTreeEditorModule::HandleRequestAssetRegistryTags)
190 Вызывает UE::StateTree::Delegates::Private::OnStateTreeAssetLoaded.BindRaw(this, &FStateTreeEditorModule::HandleStateTreeAssetLoaded)
191 Вызывает UE::StateTree::Delegates::Private::OnStateTreeEditorBindingUpdated.BindRaw(this, &FStateTreeEditorModule::HandleStateTreeEditorBindingUpdated)
192 Вызывает UE::StateTree::Delegates::Private::OnAppendToClassSchema.BindRaw(this, &FStateTreeEditorModule::HandleAppendToStateTreeClassSchema)
195 Если (GIsEditor)
197   Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { NodeClassCache = UE::StateTree::Editor::InitNodeClassCache(); FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet"); { UE::BlueprintEditor::FAdditionalCategory ContextCategory; ContextCategory.Category = LOCTEXT("ContextCategory", "Context"); ContextCategory.ClassFilters.Add(FSoftClassPath(UStateTreeNodeBlueprintBase::StaticClass())); ContextCategory.Placeholders.Emplace( UE::BlueprintEditor::FAdditionalCategory::FPlaceholder{ .MenuDescription = LOCTEXT("ContextCategoryMenu", "Category for context bindings."), .Tooltip = LOCTEXT("ContextCategoryTooltip", "The property is connected to one of the context objects, or can be overridden with property binding."), .SectionID = NodeSectionID::VARIABLE }); ContextCategoryHandle = BlueprintEditorModule.RegisterAdditionalBlueprintCategory(ContextCategory); } { UE::BlueprintEditor::FAdditionalCategory InputCategory; InputCategory.Category = LOCTEXT("InputCategory", "Input"); InputCategory.ClassFilters.Add(FSoftClassPath(UStateTreeNodeBlueprintBase::StaticClass())); InputCategory.Placeholders.Emplace( UE::BlueprintEditor::FAdditionalCategory::FPlaceholder{ .MenuDescription = LOCTEXT("InputCategoryMenu", "Category for input bindings."), .Tooltip = LOCTEXT("InputCategoryTooltip", "The property is always expected to be bound to some other property."), .SectionID = NodeSectionID::VARIABLE }); InputCategoryHandle = BlueprintEditorModule.RegisterAdditionalBlueprintCategory(InputCategory); } { UE::BlueprintEditor::FAdditionalCategory OutputCategory; OutputCategory.Category = LOCTEXT("OutputCategory", "Output"); OutputCategory.ClassFilters.Add(FSoftClassPath(UStateTreeTaskBlueprintBase::StaticClass())); OutputCategory.ClassFilters.Add(FSoftClassPath(UStateTreeEvaluatorBlueprintBase::StaticClass())); OutputCategory.Placeholders.Emplace( UE::BlueprintEditor::FAdditionalCategory::FPlaceholder{ .MenuDescription = LOCTEXT("OutputCategoryMenu", "Category for output bindings."), .Tooltip = LOCTEXT("OutputCategoryTooltip", "The node will always set its value. The property can bind to another property to push the value. Other nodes can also bind to it to fetch the value."), .SectionID = NodeSectionID::VARIABLE }); OutputCategoryHandle = BlueprintEditorModule.RegisterAdditionalBlueprintCategory(OutputCategory); } })
242 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
243   Вызывает FStateTreeDebuggerCommands::Register()
245   Записывает в RewindDebuggerPlaybackExtension значение MakePimpl<UE::StateTreeDebugger::FRewindDebuggerPlaybackExtension>()
246   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, RewindDebuggerPlaybackExtension.Get())
248   Записывает в RewindDebuggerTrackCreator значение MakePimpl<UE::StateTreeDebugger::FRewindDebuggerTrackCreator>()
249   Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, RewindDebuggerTrackCreator.Get())
251   Если (UE::StateTree::Editor::Private::bEnableEditorDebugInfoProvider)
253     Вызывает IStateTreeModule::Get().SetDebugInfoProvider(MakeShared<UE::StateTree::Editor::Private::FStateTreeEditorDebugInfoProvider>())
257 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
258 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
260 Вызывает FStateTreeEditorStyle::Register()
261 Вызывает FStateTreeEditorCommands::Register()
264 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
265 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeTransition", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeTransitionDetails::MakeInstance))
266 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeEventDesc", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeEventDescDetails::MakeInstance))
267 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeStateLink", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeStateLinkDetails::MakeInstance))
268 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeEditorNode", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeEditorNodeDetails::MakeInstance))
269 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeStateParameters", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeStateParametersDetails::MakeInstance))
270 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeAnyEnum", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeAnyEnumDetails::MakeInstance))
271 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeReference", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeReferenceDetails::MakeInstance))
272 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeReferenceOverrides", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeReferenceOverridesDetails::MakeInstance))
273 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeEditorColorRef", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeEditorColorRefDetails::MakeInstance))
274 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeEditorColor", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeEditorColorDetails::MakeInstance))
275 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeBlueprintPropertyRef", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeBlueprintPropertyRefDetails::MakeInstance))
276 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("StateTreeEnumValueScorePairs", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStateTreeEnumValueScorePairsDetails::MakeInstance))
277 Вызывает PropertyModule.RegisterCustomClassLayout("StateTreeState", FOnGetDetailCustomizationInstance::CreateStatic(&FStateTreeStateDetails::MakeInstance))
278 Вызывает PropertyModule.RegisterCustomClassLayout("StateTreeEditorData", FOnGetDetailCustomizationInstance::CreateStatic(&FStateTreeEditorDataDetails::MakeInstance))
280 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-750034"></a>

## FStateTreeEditorModule::StartupModule::__anone3548e0f0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 198 · function

```
FStateTreeEditorModule::StartupModule::__anone3548e0f0202()
```

Лямбда AST · строки 198–239

```
197 Захват лямбды — [this]
199 Записывает в NodeClassCache значение UE::StateTree::Editor::InitNodeClassCache()
201 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
203 Объявляет — UE::BlueprintEditor::FAdditionalCategory ContextCategory;
204 Записывает в ContextCategory.Category значение LOCTEXT("ContextCategory", "Context")
205 Вызывает ContextCategory.ClassFilters.Add(FSoftClassPath(UStateTreeNodeBlueprintBase::StaticClass()))
206 Вызывает ContextCategory.Placeholders.Emplace( UE::BlueprintEditor::FAdditionalCategory::FPlaceholder{ .MenuDescription = LOCTEXT("ContextCategoryMenu", "Category for context bindings."), .Tooltip = LOCTEXT("ContextCategoryTooltip", "The property is connected to one of the context objects, or can be overridden with property binding."), .SectionID = NodeSectionID::VARIABLE })
212 Записывает в ContextCategoryHandle значение BlueprintEditorModule.RegisterAdditionalBlueprintCategory(ContextCategory)
215 Объявляет — UE::BlueprintEditor::FAdditionalCategory InputCategory;
216 Записывает в InputCategory.Category значение LOCTEXT("InputCategory", "Input")
217 Вызывает InputCategory.ClassFilters.Add(FSoftClassPath(UStateTreeNodeBlueprintBase::StaticClass()))
218 Вызывает InputCategory.Placeholders.Emplace( UE::BlueprintEditor::FAdditionalCategory::FPlaceholder{ .MenuDescription = LOCTEXT("InputCategoryMenu", "Category for input bindings."), .Tooltip = LOCTEXT("InputCategoryTooltip", "The property is always expected to be bound to some other property."), .SectionID = NodeSectionID::VARIABLE })
224 Записывает в InputCategoryHandle значение BlueprintEditorModule.RegisterAdditionalBlueprintCategory(InputCategory)
227 Объявляет — UE::BlueprintEditor::FAdditionalCategory OutputCategory;
228 Записывает в OutputCategory.Category значение LOCTEXT("OutputCategory", "Output")
229 Вызывает OutputCategory.ClassFilters.Add(FSoftClassPath(UStateTreeTaskBlueprintBase::StaticClass()))
230 Вызывает OutputCategory.ClassFilters.Add(FSoftClassPath(UStateTreeEvaluatorBlueprintBase::StaticClass()))
231 Вызывает OutputCategory.Placeholders.Emplace( UE::BlueprintEditor::FAdditionalCategory::FPlaceholder{ .MenuDescription = LOCTEXT("OutputCategoryMenu", "Category for output bindings."), .Tooltip = LOCTEXT("OutputCategoryTooltip", "The node will always set its value. The property can bind to another property to push the value. Other nodes can also bind to it to fetch the value."), .SectionID = NodeSectionID::VARIABLE })
237 Записывает в OutputCategoryHandle значение BlueprintEditorModule.RegisterAdditionalBlueprintCategory(OutputCategory)
```

<a id="sym-750035"></a>

## FStateTreeEditorModule::ShutdownModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 283 · function

```
void FStateTreeEditorModule::ShutdownModule()
```

AST · строки 283–339

```
286 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
288   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
289   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeTransition")
290   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeEventDesc")
291   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeStateLink")
292   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeEditorNode")
293   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeStateParameters")
294   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeAnyEnum")
295   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeReference")
296   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeReferenceOverrides")
297   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeEditorColorRef")
298   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeEditorColor")
299   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("StateTreeBlueprintPropertyRef")
300   Вызывает PropertyModule.UnregisterCustomClassLayout("StateTreeState")
301   Вызывает PropertyModule.UnregisterCustomClassLayout("StateTreeEditorData")
302   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
305 Вызывает FStateTreeEditorStyle::Unregister()
306 Вызывает FStateTreeEditorCommands::Unregister()
308 Вызывает MenuExtensibilityManager.Reset()
309 Вызывает ToolBarExtensibilityManager.Reset()
311 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
312   Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, RewindDebuggerTrackCreator.Get())
313   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, RewindDebuggerPlaybackExtension.Get())
314   Вызывает FStateTreeDebuggerCommands::Unregister()
317 Если (OnPostEngineInitHandle.IsValid())
319   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
321 Вызывает NodeClassCache.Reset()
323 Если (FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<FBlueprintEditorModule>("Kismet"))
325   Вызывает BlueprintEditorModule->UnregisterAdditionalBlueprintCategory(InputCategoryHandle)
326   Вызывает BlueprintEditorModule->UnregisterAdditionalBlueprintCategory(ContextCategoryHandle)
327   Вызывает BlueprintEditorModule->UnregisterAdditionalBlueprintCategory(OutputCategoryHandle)
330 Вызывает UE::StateTree::Compiler::FCompilerManager::Shutdown()
332 Вызывает UE::StateTree::Delegates::Private::OnAppendToClassSchema.Unbind()
333 Вызывает UE::StateTree::Delegates::Private::OnStateTreeAssetLoaded.Unbind()
334 Вызывает UE::StateTree::Delegates::Private::OnRequestAssetRegistryTags.Unbind()
335 Вызывает UE::StateTree::Delegates::Private::OnStateTreeMarkedAsModified.Unbind()
336 Вызывает UE::StateTree::Delegates::Private::OnCompileIfChanged.Unbind()
337 Вызывает UE::StateTree::Delegates::OnRequestEditorHash.Unbind()
338 Вызывает UE::StateTree::Delegates::Private::OnStateTreeEditorBindingUpdated.Unbind()
```

<a id="sym-750036"></a>

## FStateTreeEditorModule::CreateStateTreeEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 341 · function

```
TSharedRef<IStateTreeEditor> FStateTreeEditorModule::CreateStateTreeEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStateTree * StateTree)
```

AST · строки 341–350

```
343 Объявляет — TSharedRef<FStateTreeEditor> NewEditor(new FStateTreeEditor());
344 Вызывает NewEditor->InitEditor(Mode, InitToolkitHost, StateTree)
345 Если (StateTree->LastCompiledEditorDataHash == 0)
347   Вызывает UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(StateTree)
349 Возвращает NewEditor
```

<a id="sym-750037"></a>

## FStateTreeEditorModule::SetDetailPropertyHandlers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 352 · function

```
void FStateTreeEditorModule::SetDetailPropertyHandlers(IDetailsView & DetailsView)
```

AST · строки 352–356

```
354 Вызывает DetailsView.SetExtensionHandler(MakeShared<FStateTreeBindingExtension>())
355 Вызывает DetailsView.SetChildrenCustomizationHandler(MakeShared<FStateTreeBindingsChildrenCustomization>())
```

<a id="sym-750038"></a>

## FStateTreeEditorModule::GetNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 358 · function

```
TSharedPtr<FStateTreeNodeClassCache> FStateTreeEditorModule::GetNodeClassCache()
```

AST · строки 358–362

```
360 Вызывает check(NodeClassCache.IsValid())
361 Возвращает NodeClassCache
```

<a id="sym-750039"></a>

## FStateTreeEditorModule::HandleRequestEditorHash

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 364 · function

```
uint32 FStateTreeEditorModule::HandleRequestEditorHash(const UStateTree & InStateTree)
```

Возвращает результат UStateTreeEditingSubsystem::CalculateStateTreeHash с аргументами &InStateTree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает UStateTreeEditingSubsystem::CalculateStateTreeHash(&InStateTree)
```

<a id="sym-750040"></a>

## FStateTreeEditorModule::HandleCompileIfChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 369 · function

```
void FStateTreeEditorModule::HandleCompileIfChanged(const TNotNull<UStateTree * > InStateTree)
```

Передаёт управление UE::StateTree::Compiler::FCompilerManager::CompileIfNeededSynchronously с аргументами InStateTree. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает UE::StateTree::Compiler::FCompilerManager::CompileIfNeededSynchronously(InStateTree)
```

<a id="sym-750041"></a>

## FStateTreeEditorModule::HandleRequestAssetRegistryTags

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 374 · function

```
void FStateTreeEditorModule::HandleRequestAssetRegistryTags(TNotNull<const UStateTree * > InStateTree,FAssetRegistryTagsContext & Context)
```

AST · строки 374–397

```
377 Вызывает OnAssetRegistryTags().Broadcast(InStateTree, Context)
379 Если (UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(InStateTree->EditorData))
381   Если (EditorData->Schema)
383     Вызывает EditorData->Schema->GetAssetRegistryTags(Context)
385   Перебор — for (const UStateTreeEditorDataExtension* Extension : EditorData->Extensions)
387     Если (Extension)
389       Вызывает Extension->GetAssetRegistryTags(Context)
394   Объявляет — const FString SchemaClassName = EditorData->Schema ? EditorData->Schema->GetClass()->GetPathName() : TEXT("");
395   Вызывает Context.AddTag(UObject::FAssetRegistryTag(UE::StateTree::SchemaTag, SchemaClassName, UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-750042"></a>

## FStateTreeEditorModule::HandleStateTreeAssetLoaded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 399 · function

```
void FStateTreeEditorModule::HandleStateTreeAssetLoaded(TNotNull<UStateTree * > InStateTree)
```

AST · строки 399–411

```
401 Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, true);
402 Если (UE::StateTree::Editor::bEnableQueuedCompilationOnAssetLoad)
404   Вызывает UE::StateTree::Compiler::FCompilerManager::QueueForCompilation(InStateTree)
406 Иначе
408   Объявляет — FStateTreeCompilerLog Log;
409   Вызывает UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(InStateTree, Log)
```

<a id="sym-750043"></a>

## FStateTreeEditorModule::HandleStateTreeEditorBindingUpdated

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 413 · function

```
void FStateTreeEditorModule::HandleStateTreeEditorBindingUpdated(TNotNull<UStateTreeEditorData * > InStateTreeEditorData)
```

Передаёт управление UE::StateTree::Compiler::FCompilerManager::CacheEditorBindingExternalDependencies с аргументами InStateTreeEditorData. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает UE::StateTree::Compiler::FCompilerManager::CacheEditorBindingExternalDependencies(InStateTreeEditorData)
```

<a id="sym-750044"></a>

## FStateTreeEditorModule::HandleAppendToStateTreeClassSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 418 · function

```
void FStateTreeEditorModule::HandleAppendToStateTreeClassSchema(FAppendToClassSchemaContext & Context)
```

Передаёт управление FStateTreeCompiler::AppendToStateTreeClassSchema с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает FStateTreeCompiler::AppendToStateTreeClassSchema(Context)
```

<a id="sym-750045"></a>

## FStateTreeEditorModule::FEditorTypes::HasData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 423 · function

```
bool FStateTreeEditorModule::FEditorTypes::HasData() const
```

Границы Ctags · строки 423–426

```
425 Возвращает EditorData.IsValid() || EditorSchema.IsValid()
```

<a id="sym-750046"></a>

## UE::StateTreeEditor::Private::GetDepth

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 430 · function

```
TOptional<int32> UE::StateTreeEditor::Private::GetDepth(TNotNull<const UStruct * > Struct,TNotNull<const UStruct * > MatchingParent)
```

AST · строки 430–448

```
432 Объявляет — int32 Depth = 0;
433 Если (Struct == MatchingParent)
435   Возвращает Depth
438 Перебор — for (const UStruct* TempStruct : Struct->GetSuperStructIterator())
440   Операция — ++Depth
441   Если (TempStruct == MatchingParent)
443     Возвращает Depth
447 Возвращает {}
```

<a id="sym-750047"></a>

## FStateTreeEditorModule::RegisterEditorDataClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 451 · function

```
void FStateTreeEditorModule::RegisterEditorDataClass(TNonNullSubclassOf<const UStateTreeSchema> Schema,TNonNullSubclassOf<const UStateTreeEditorData> EditorData)
```

AST · строки 451–469

```
453 Объявляет — FEditorTypes* EditorType = EditorTypes.FindByPredicate( [Schema](const FEditorTypes& Other) { return Other.Schema == Schema.Get(); });
458 Если (EditorType)
460   Вызывает ensureMsgf(EditorType->EditorData.IsExplicitlyNull(), TEXT("The type %s is already registered."), *Schema.Get()->GetName())
461   Записывает в EditorType->EditorData значение EditorData.Get()
463 Иначе
465   Объявляет — FEditorTypes& NewEditorType = EditorTypes.AddDefaulted_GetRef();
466   Записывает в NewEditorType.Schema значение Schema.Get()
467   Записывает в NewEditorType.EditorData значение EditorData.Get()
```

<a id="sym-750048"></a>

## FStateTreeEditorModule::RegisterEditorDataClass::__anone3548e0f0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 455 · function

```
FStateTreeEditorModule::RegisterEditorDataClass::__anone3548e0f0302(const FEditorTypes& Other)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [Schema]
456 Возвращает Other.Schema == Schema.Get()
```

<a id="sym-750049"></a>

## FStateTreeEditorModule::UnregisterEditorDataClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 471 · function

```
void FStateTreeEditorModule::UnregisterEditorDataClass(TNonNullSubclassOf<const UStateTreeSchema> Schema)
```

AST · строки 471–486

```
473 Объявляет — const int32 FoundIndex = EditorTypes.IndexOfByPredicate( [Schema](const FEditorTypes& Other) { return Other.Schema == Schema.Get(); });
478 Если (FoundIndex != INDEX_NONE)
480   Вызывает EditorTypes[FoundIndex].EditorData.Reset()
481   Если (!EditorTypes[FoundIndex].HasData())
483     Вызывает EditorTypes.RemoveAtSwap(FoundIndex)
```

<a id="sym-750050"></a>

## FStateTreeEditorModule::UnregisterEditorDataClass::__anone3548e0f0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 475 · function

```
FStateTreeEditorModule::UnregisterEditorDataClass::__anone3548e0f0402(const FEditorTypes& Other)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [Schema]
476 Возвращает Other.Schema == Schema.Get()
```

<a id="sym-750051"></a>

## FStateTreeEditorModule::GetEditorDataClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 488 · function

```
TNonNullSubclassOf<UStateTreeEditorData> FStateTreeEditorModule::GetEditorDataClass(TNonNullSubclassOf<const UStateTreeSchema> Schema) const
```

AST · строки 488–505

```
490 Объявляет — int32 BestDepth = INT_MAX;
491 Объявляет — const FEditorTypes* BestEditorType = nullptr;
492 Перебор — for (const FEditorTypes& EditorType : EditorTypes)
494   Объявляет — const UClass* OtherSchema = EditorType.Schema.Get();
495   Объявляет — TOptional<int32> Depth = UE::StateTreeEditor::Private::GetDepth(OtherSchema, Schema.Get());
496   Если (Depth.IsSet() && Depth.GetValue() < BestDepth)
498     Записывает в BestDepth значение Depth.GetValue()
499     Записывает в BestEditorType значение &EditorType
503 Объявляет — const UClass* Result = BestEditorType && BestEditorType->EditorData.Get() ? BestEditorType->EditorData.Get() : UStateTreeEditorData::StaticClass();
504 Возвращает const_cast<UClass*>(Result)
```

<a id="sym-750052"></a>

## FStateTreeEditorModule::RegisterEditorSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 507 · function

```
void FStateTreeEditorModule::RegisterEditorSchemaClass(TNonNullSubclassOf<const UStateTreeSchema> Schema,TNonNullSubclassOf<const UStateTreeEditorSchema> EditorSchema)
```

AST · строки 507–525

```
509 Объявляет — FEditorTypes* EditorType = EditorTypes.FindByPredicate( [Schema](const FEditorTypes& Other) { return Other.Schema == Schema.Get(); });
514 Если (EditorType)
516   Вызывает ensureMsgf(EditorType->EditorSchema.IsExplicitlyNull(), TEXT("The type %s is already registered."), *Schema.Get()->GetName())
517   Записывает в EditorType->EditorSchema значение EditorSchema.Get()
519 Иначе
521   Объявляет — FEditorTypes& NewEditorType = EditorTypes.AddDefaulted_GetRef();
522   Записывает в NewEditorType.Schema значение Schema.Get()
523   Записывает в NewEditorType.EditorSchema значение EditorSchema.Get()
```

<a id="sym-750053"></a>

## FStateTreeEditorModule::RegisterEditorSchemaClass::__anone3548e0f0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 511 · function

```
FStateTreeEditorModule::RegisterEditorSchemaClass::__anone3548e0f0502(const FEditorTypes& Other)
```

Лямбда AST · строки 511–513

```
510 Захват лямбды — [Schema]
512 Возвращает Other.Schema == Schema.Get()
```

<a id="sym-750054"></a>

## FStateTreeEditorModule::UnregisterEditorSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 527 · function

```
void FStateTreeEditorModule::UnregisterEditorSchemaClass(TNonNullSubclassOf<const UStateTreeSchema> Schema)
```

AST · строки 527–542

```
529 Объявляет — const int32 FoundIndex = EditorTypes.IndexOfByPredicate( [Schema](const FEditorTypes& Other) { return Other.Schema == Schema.Get(); });
534 Если (FoundIndex != INDEX_NONE)
536   Вызывает EditorTypes[FoundIndex].EditorSchema.Reset()
537   Если (!EditorTypes[FoundIndex].HasData())
539     Вызывает EditorTypes.RemoveAtSwap(FoundIndex)
```

<a id="sym-750055"></a>

## FStateTreeEditorModule::UnregisterEditorSchemaClass::__anone3548e0f0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 531 · function

```
FStateTreeEditorModule::UnregisterEditorSchemaClass::__anone3548e0f0602(const FEditorTypes& Other)
```

Лямбда AST · строки 531–533

```
530 Захват лямбды — [Schema]
532 Возвращает Other.Schema == Schema.Get()
```

<a id="sym-750056"></a>

## FStateTreeEditorModule::GetEditorSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModule.cpp, строка 544 · function

```
TNonNullSubclassOf<UStateTreeEditorSchema> FStateTreeEditorModule::GetEditorSchemaClass(TNonNullSubclassOf<const UStateTreeSchema> Schema) const
```

AST · строки 544–561

```
546 Объявляет — int32 BestDepth = INT_MAX;
547 Объявляет — const FEditorTypes* BestEditorType = nullptr;
548 Перебор — for (const FEditorTypes& OtherEditorType : EditorTypes)
550   Объявляет — const UClass* OtherSchema = OtherEditorType.Schema.Get();
551   Объявляет — TOptional<int32> Depth = UE::StateTreeEditor::Private::GetDepth(OtherSchema, Schema.Get());
552   Если (Depth.IsSet() && Depth.GetValue() < BestDepth)
554     Записывает в BestDepth значение Depth.GetValue()
555     Записывает в BestEditorType значение &OtherEditorType
559 Объявляет — const UClass* Result = BestEditorType && BestEditorType->EditorSchema.Get() ? BestEditorType->EditorSchema.Get() : UStateTreeEditorSchema::StaticClass();
560 Возвращает const_cast<UClass*>(Result)
```

<a id="sym-750057"></a>

## FStateTreeEditorNode::Reset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 13 · function

```
void FStateTreeEditorNode::Reset()
```

AST · строки 13–23

```
15 Вызывает Node.Reset()
16 Вызывает Instance.Reset()
17 Записывает в InstanceObject значение nullptr
18 Вызывает ExecutionRuntimeData.Reset()
19 Записывает в ExecutionRuntimeDataObject значение nullptr
20 Записывает в ID значение FGuid()
21 Вызывает CachedNodeName.Reset()
```

<a id="sym-750058"></a>

## FStateTreeEditorNode::InitializeAs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 25 · function

```
void FStateTreeEditorNode::InitializeAs(TNotNull<UObject * > InOuter,TNotNull<const UScriptStruct * > InNodeStruct)
```

AST · строки 25–31

```
27 Вызывает Reset()
28 Вызывает Node.InitializeAs(InNodeStruct)
29 Записывает в ID значение FGuid::NewGuid()
30 Вызывает InitializeInstanceData(InOuter)
```

<a id="sym-750059"></a>

## FStateTreeEditorNode::ReallocInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 33 · function

```
void FStateTreeEditorNode::ReallocInstanceData(TNotNull<UObject * > InOuter)
```

AST · строки 33–41

```
35 Вызывает Instance.Reset()
36 Записывает в InstanceObject значение nullptr
37 Вызывает ExecutionRuntimeData.Reset()
38 Записывает в ExecutionRuntimeDataObject значение nullptr
39 Вызывает CachedNodeName.Reset()
40 Вызывает InitializeInstanceData(InOuter)
```

<a id="sym-750060"></a>

## FStateTreeEditorNode::InitializeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 43 · function

```
void FStateTreeEditorNode::InitializeInstanceData(TNotNull<UObject * > InOuter)
```

AST · строки 43–63

```
45 Объявляет — const FStateTreeNodeBase& NodeBase = GetNode().Get<FStateTreeNodeBase>();
46 Если (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(NodeBase.GetInstanceDataType()))
48   Вызывает Instance.InitializeAs(InstanceType)
50 Иначе
50   Если (const UClass* InstanceClass = Cast<const UClass>(NodeBase.GetInstanceDataType()))
52     Записывает в InstanceObject значение NewObject<UObject>(InOuter, InstanceClass, FName(), RF_Transactional)
55 Если (const UScriptStruct* RuntimeType = Cast<const UScriptStruct>(NodeBase.GetExecutionRuntimeDataType()))
57   Вызывает ExecutionRuntimeData.InitializeAs(RuntimeType)
59 Иначе
59   Если (const UClass* RuntimeClass = Cast<const UClass>(NodeBase.GetExecutionRuntimeDataType()))
61     Записывает в ExecutionRuntimeDataObject значение NewObject<UObject>(InOuter, RuntimeClass, FName(), RF_Transactional)
```

<a id="sym-750061"></a>

## FStateTreeEditorNode::FixObjectInstances

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 65 · function

```
bool FStateTreeEditorNode::FixObjectInstances(TSet<UObject * > & SeenObjects,TNotNull<UObject * > Outer)
```

AST · строки 65–189

```
67 Объявляет — auto NewInstances = [this, Outer](const UStruct* Struct, const UStruct* ExecutionRuntimeStruct) -> bool { bool bDirty = false; if (Struct && !GetInstance().IsValid()) { if (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(Struct)) { Instance.InitializeAs(InstanceType); bDirty = true; } else if (const UClass* InstanceClass = Cast<const UClass>(Struct)) { InstanceObject = NewObject<UObject>(Outer, InstanceClass, FName(), RF_Transactional); bDirty = true; } } if (ExecutionRuntimeStruct && !GetExecutionRuntimeData().IsValid()) { if (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(ExecutionRuntimeStruct)) { ExecutionRuntimeData.InitializeAs(InstanceType); bDirty = true; } else if (const UClass* InstanceClass = Cast<const UClass>(ExecutionRuntimeStruct)) { ExecutionRuntimeDataObject = NewObject<UObject>(Outer, InstanceClass, FName(), RF_Transactional); bDirty = true; } } return bDirty; };
98 Объявляет — auto FixInstance = [](FInstancedStruct& InInstance, const UStruct* Struct) -> bool { bool bDirty = false; if (InInstance.IsValid()) { if (InInstance.GetScriptStruct() != Struct) { InInstance.Reset(); bDirty = true; } } return bDirty; };
111 Объявляет — auto FixInstanceObject = [&SeenObjects, Outer](TObjectPtr<UObject>& InInstanceObject, const UStruct* Struct) -> bool { bool bDirty = false; if (InInstanceObject) { if (InInstanceObject->GetClass() != Struct) { InInstanceObject = nullptr; bDirty = true; } // Found a duplicate reference to an object, make unique copy. else if (SeenObjects.Contains(InInstanceObject)) { UE_LOGF(LogStateTreeEditor, Log, "%ls: Making duplicate node instance %ls unique.", *Outer->GetFullName(), *GetNameSafe(InInstanceObject)); InInstanceObject = DuplicateObject(InInstanceObject, Outer); bDirty = true; } else { // Make sure the instance object is properly outered. if (InInstanceObject->GetOuter() != Outer) { UE_LOGF(LogStateTreeEditor, Log, "%ls: Fixing outer on node instance %ls.", *Outer->GetFullName(), *GetNameSafe(InInstanceObject)); InInstanceObject->Rename(nullptr, Outer, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); bDirty = true; } } // Make sure state has transactional flags to make it work with undo (to fix a bug instance object created without this flag). InInstanceObject->SetFlags(RF_Transactional); SeenObjects.Add(InInstanceObject); } return bDirty; };
147 Объявляет — const FStateTreeNodeBase* NodeBase = GetNode().GetPtr<FStateTreeNodeBase>();
148 Объявляет — bool bDirty = false;
149 Если (NodeBase)
151   Если (FixInstance(Instance, NodeBase->GetInstanceDataType()))
153     Записывает в bDirty значение true
155   Если (FixInstanceObject(InstanceObject, NodeBase->GetInstanceDataType()))
157     Записывает в bDirty значение true
159   Если (FixInstance(ExecutionRuntimeData, NodeBase->GetExecutionRuntimeDataType()))
161     Записывает в bDirty значение true
163   Если (FixInstanceObject(ExecutionRuntimeDataObject, NodeBase->GetExecutionRuntimeDataType()))
165     Записывает в bDirty значение true
167   Если (NewInstances(NodeBase->GetInstanceDataType(), NodeBase->GetExecutionRuntimeDataType()))
169     Записывает в bDirty значение true
172 Иначе
174   Если (GetInstance().IsValid())
176     Вызывает Instance.Reset()
177     Записывает в InstanceObject значение nullptr
178     Записывает в bDirty значение true
180   Если (GetExecutionRuntimeData().IsValid())
182     Вызывает ExecutionRuntimeData.Reset()
183     Записывает в ExecutionRuntimeDataObject значение nullptr
184     Записывает в bDirty значение true
188 Возвращает bDirty
```

<a id="sym-750062"></a>

## FStateTreeEditorNode::FixObjectInstances::__anonbb7b34cf0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 68 · function

```
bool FStateTreeEditorNode::FixObjectInstances::__anonbb7b34cf0102(const UStruct* Struct, const UStruct* ExecutionRuntimeStruct)
```

Лямбда AST · строки 68–97

```
67 Захват лямбды — [this, Outer]
69 Объявляет — bool bDirty = false;
70 Если (Struct && !GetInstance().IsValid())
72   Если (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(Struct))
74     Вызывает Instance.InitializeAs(InstanceType)
75     Записывает в bDirty значение true
77   Иначе
77     Если (const UClass* InstanceClass = Cast<const UClass>(Struct))
79       Записывает в InstanceObject значение NewObject<UObject>(Outer, InstanceClass, FName(), RF_Transactional)
80       Записывает в bDirty значение true
83 Если (ExecutionRuntimeStruct && !GetExecutionRuntimeData().IsValid())
85   Если (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(ExecutionRuntimeStruct))
87     Вызывает ExecutionRuntimeData.InitializeAs(InstanceType)
88     Записывает в bDirty значение true
90   Иначе
90     Если (const UClass* InstanceClass = Cast<const UClass>(ExecutionRuntimeStruct))
92       Записывает в ExecutionRuntimeDataObject значение NewObject<UObject>(Outer, InstanceClass, FName(), RF_Transactional)
93       Записывает в bDirty значение true
96 Возвращает bDirty
```

<a id="sym-750063"></a>

## FStateTreeEditorNode::FixObjectInstances::__anonbb7b34cf0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 99 · function

```
bool FStateTreeEditorNode::FixObjectInstances::__anonbb7b34cf0202(FInstancedStruct& InInstance, const UStruct* Struct)
```

Лямбда AST · строки 99–110

```
98 Захват лямбды — []
100 Объявляет — bool bDirty = false;
101 Если (InInstance.IsValid())
103   Если (InInstance.GetScriptStruct() != Struct)
105     Вызывает InInstance.Reset()
106     Записывает в bDirty значение true
109 Возвращает bDirty
```

<a id="sym-750064"></a>

## FStateTreeEditorNode::FixObjectInstances::__anonbb7b34cf0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 112 · function

```
bool FStateTreeEditorNode::FixObjectInstances::__anonbb7b34cf0302(TObjectPtr<UObject>& InInstanceObject, const UStruct* Struct)
```

Лямбда AST · строки 112–145

```
111 Захват лямбды — [&SeenObjects, Outer]
113 Объявляет — bool bDirty = false;
114 Если (InInstanceObject)
116   Если (InInstanceObject->GetClass() != Struct)
118     Записывает в InInstanceObject значение nullptr
119     Записывает в bDirty значение true
122   Иначе
122     Если (SeenObjects.Contains(InInstanceObject))
124       Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Making duplicate node instance %ls unique.", *Outer->GetFullName(), *GetNameSafe(InInstanceObject))
125       Записывает в InInstanceObject значение DuplicateObject(InInstanceObject, Outer)
126       Записывает в bDirty значение true
128     Иначе
131       Если (InInstanceObject->GetOuter() != Outer)
133         Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Fixing outer on node instance %ls.", *Outer->GetFullName(), *GetNameSafe(InInstanceObject))
134         Вызывает InInstanceObject->Rename(nullptr, Outer, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
135         Записывает в bDirty значение true
140   Вызывает InInstanceObject->SetFlags(RF_Transactional)
142   Вызывает SeenObjects.Add(InInstanceObject)
144 Возвращает bDirty
```

<a id="sym-750065"></a>

## FStateTreeEditorNode::SetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 191 · function

```
void FStateTreeEditorNode::SetNodeName(FName NewName)
```

AST · строки 191–199

```
193 Объявляет — FStateTreeNodeBase* NodePtr = Node.GetMutablePtr<FStateTreeNodeBase>();
194 Если (NodePtr && NodePtr->Name != NewName)
196   Записывает в NodePtr->Name значение NewName
197   Вызывает CachedNodeName.Reset()
```

<a id="sym-750066"></a>

## FStateTreeEditorNode::GetName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 201 · function

```
FName FStateTreeEditorNode::GetName() const
```

AST · строки 201–234

```
203 Если (!CachedNodeName.IsSet())
205   Объявляет — auto MakeName = [this]() -> FName { const UScriptStruct* NodeType = Node.GetScriptStruct(); if (!NodeType) { return FName(); } if (const FStateTreeNodeBase* NodePtr = Node.GetPtr<FStateTreeNodeBase>()) { if (NodePtr->Name.IsNone()) { if (InstanceObject && (NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintTaskWrapper>::Get()) || NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintEvaluatorWrapper>::Get()) || NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintConditionWrapper>::Get()) || NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintConsiderationWrapper>::Get()))) { return FName(InstanceObject->GetClass()->GetDisplayNameText().ToString()); } return FName(NodeType->GetDisplayNameText().ToString()); } return NodePtr->Name; } return FName(); };
231   Записывает в CachedNodeName значение MakeName()
233 Возвращает CachedNodeName.GetValue()
```

<a id="sym-750067"></a>

## FStateTreeEditorNode::GetName::__anonbb7b34cf0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorNode.cpp, строка 206 · function

```
FName FStateTreeEditorNode::GetName::__anonbb7b34cf0402()
```

Лямбда AST · строки 206–230

```
205 Захват лямбды — [this]
207 Объявляет — const UScriptStruct* NodeType = Node.GetScriptStruct();
208 Если (!NodeType)
210   Возвращает FName()
213 Если (const FStateTreeNodeBase* NodePtr = Node.GetPtr<FStateTreeNodeBase>())
215   Если (NodePtr->Name.IsNone())
217     Если (InstanceObject && (NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintTaskWrapper>::Get()) || NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintEvaluatorWrapper>::Get()) || NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintConditionWrapper>::Get()) || NodeType->IsChildOf(TBaseStructure<FStateTreeBlueprintConsiderationWrapper>::Get())))
223       Возвращает FName(InstanceObject->GetClass()->GetDisplayNameText().ToString())
225     Возвращает FName(NodeType->GetDisplayNameText().ToString())
227   Возвращает NodePtr->Name
229 Возвращает FName()
```

<a id="sym-750068"></a>

## UStateTreeEditorPropertyBindingsOwner::UStateTreeEditorPropertyBindingsOwner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 16 · function

```
UStateTreeEditorPropertyBindingsOwner::UStateTreeEditorPropertyBindingsOwner(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-750069"></a>

## FStateTreeEditorPropertyBindings::AddFunctionBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 23 · function

```
FPropertyBindingPath FStateTreeEditorPropertyBindings::AddFunctionBinding(const UScriptStruct * InPropertyFunctionNodeStruct,TConstArrayView<FPropertyBindingPathSegment> InSourcePathSegments,const FPropertyBindingPath & TargetPath)
```

AST · строки 23–46

```
25 Вызывает check(InPropertyFunctionNodeStruct->IsChildOf<FStateTreePropertyFunctionBase>())
26 Объявляет — UObject* OwnerObject = GetBindingsOwnerObject();
27 Вызывает check(OwnerObject)
29 Объявляет — FStateTreeEditorNode PropertyFunction;
30 Вызывает PropertyFunction.InitializeAs(OwnerObject, InPropertyFunctionNodeStruct)
32 Вызывает Super::RemoveBindings(TargetPath, ESearchMode::Exact)
34 Объявляет — FConstStructView PropertyFunctionView = FConstStructView::Make(PropertyFunction);
35 Объявляет — FPropertyBindingPath SourcePath = FPropertyBindingPath(PropertyFunction.GetInstanceDataID(), InSourcePathSegments);
36 Вызывает PropertyBindings.Emplace(PropertyFunctionView, SourcePath, TargetPath)
38 Вызывает UpdateSegmentsForNewlyAddedBinding(PropertyBindings.Last())
40 Если (UStateTree* StateTree = OwnerObject->GetTypedOuter<UStateTree>())
42   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
45 Возвращает SourcePath
```

<a id="sym-750070"></a>

## FStateTreeEditorPropertyBindings::AddOutputBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 48 · function

```
const FStateTreePropertyPathBinding * FStateTreeEditorPropertyBindings::AddOutputBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 48–61

```
51 Если (FStateTreePropertyPathBinding* AddedBinding = static_cast<FStateTreePropertyPathBinding*>(AddBindingInternal(InSourcePath, InTargetPath)))
53   Вызывает AddedBinding->SetIsOutputBinding(true)
55   Вызывает UpdateSegmentsForNewlyAddedBinding(*AddedBinding)
57   Возвращает AddedBinding
60 Возвращает nullptr
```

<a id="sym-750071"></a>

## FStateTreeEditorPropertyBindings::AddTaskCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 63 · function

```
const FStateTreePropertyPathBinding * FStateTreeEditorPropertyBindings::AddTaskCompletionBinding(const FGuid & InSourceTask,const FPropertyBindingPath & InTargetPath,const UE::StateTree::ETaskCompletionCondition Completion)
```

AST · строки 63–77

```
67 Если (FStateTreePropertyPathBinding* AddedBinding = static_cast<FStateTreePropertyPathBinding*>(AddBindingInternal(FPropertyBindingPath(InSourceTask), InTargetPath)))
69   Вызывает AddedBinding->SetCompletionBinding(Completion)
71   Вызывает UpdateSegmentsForNewlyAddedBinding(*AddedBinding)
73   Возвращает AddedBinding
76 Возвращает nullptr
```

<a id="sym-750072"></a>

## FStateTreeEditorPropertyBindings::IsDependentOn

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 79 · function

```
bool FStateTreeEditorPropertyBindings::IsDependentOn(TConstArrayView<UStruct * > InStructsDependedOn) const
```

AST · строки 79–90

```
81 Перебор — for (const UStruct* Struct : InStructsDependedOn)
83   Если (CachedDependencies.Contains(Struct))
85     Возвращает true
89 Возвращает false
```

<a id="sym-750073"></a>

## FStateTreeEditorPropertyBindings::GatherDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 92 · function

```
TArray<TNotNull<const UStruct * >> FStateTreeEditorPropertyBindings::GatherDependencies() const
```

AST · строки 92–106

```
94 Объявляет — TArray<TNotNull<const UStruct*>> DependentStructs;
95 Вызывает DependentStructs.Reserve(CachedDependencies.Num())
97 Перебор — for (const TObjectKey<const UStruct> StructObjectKey : CachedDependencies)
99   Если (const UStruct* Struct = StructObjectKey.ResolveObjectPtr())
101     Вызывает DependentStructs.Emplace(Struct)
105 Возвращает DependentStructs
```

<a id="sym-750074"></a>

## FStateTreeEditorPropertyBindings::CacheDependency

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 108 · function

```
void FStateTreeEditorPropertyBindings::CacheDependency(const TConstArrayView<TNotNull<const UStruct * >> InDependentStructs)
```

AST · строки 108–114

```
110 Вызывает CachedDependencies.Reset()
111 Вызывает CachedDependencies.Reserve(InDependentStructs.Num())
113 Вызывает Algo::Copy(InDependentStructs, CachedDependencies, Algo::NoRef)
```

<a id="sym-750075"></a>

## FStateTreeEditorPropertyBindings::AddBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 116 · function

```
FPropertyBindingBinding * FStateTreeEditorPropertyBindings::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 116–121

```
119 Объявляет — constexpr bool bIsOutputBinding = false;
120 Возвращает &PropertyBindings.Emplace_GetRef(InSourcePath, InTargetPath, bIsOutputBinding)
```

<a id="sym-750076"></a>

## FStateTreeEditorPropertyBindings::CopyBindingsInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 123 · function

```
void FStateTreeEditorPropertyBindings::CopyBindingsInternal(const FGuid InFromStructID,const FGuid InToStructID)
```

AST · строки 123–157

```
126 Объявляет — TArray<TTuple<FGuid, FGuid>, TInlineAllocator<8>> TargetIDs;
127 Вызывает TargetIDs.Emplace(InFromStructID, InToStructID)
129 Цикл — for (int32 Index = 0; Index < TargetIDs.Num(); ++Index)
131   Объявляет — const FGuid& FromStructID = TargetIDs[Index].Get<0>();
132   Объявляет — const FGuid& ToStructID = TargetIDs[Index].Get<1>();
134   Объявляет — TArray<TTuple<const UScriptStruct*, FPropertyBindingPath, FPropertyBindingPath>, TInlineAllocator<8>> FunctionBindingsToCopy;
135   Вызывает CopyBindingsImplementation(FromStructID, ToStructID, [ToStructID, &FunctionBindingsToCopy](const FPropertyBindingBinding& Binding) { const bool bIsFunctionBinding = Binding.GetPropertyFunctionNode().IsValid(); if (bIsFunctionBinding) { const FStateTreeEditorNode* EditorNode = Binding.GetPropertyFunctionNode().GetPtr<const FStateTreeEditorNode>(); if (ensure(EditorNode)) { FunctionBindingsToCopy.Emplace(EditorNode->GetNode().GetScriptStruct(), Binding.GetSourcePath(), FPropertyBindingPath(ToStructID, Binding.GetTargetPath().GetSegments())); } } return !bIsFunctionBinding; })
150   Перебор — for (const TTuple<const UScriptStruct*, FPropertyBindingPath, FPropertyBindingPath>& FunctionBindingToCopy : FunctionBindingsToCopy)
152     Объявляет — const FGuid NewID = AddFunctionBinding(FunctionBindingToCopy.Get<0>(), FunctionBindingToCopy.Get<1>().GetSegments(), FunctionBindingToCopy.Get<2>()).GetStructID();
154     Вызывает TargetIDs.AddUnique(TTuple<FGuid, FGuid>{FunctionBindingToCopy.Get<1>().GetStructID(), NewID})
```

<a id="sym-750077"></a>

## FStateTreeEditorPropertyBindings::CopyBindingsInternal::__anone6d30c9c0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 136 · function

```
FStateTreeEditorPropertyBindings::CopyBindingsInternal::__anone6d30c9c0102(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 136–147

```
135 Захват лямбды — [ToStructID, &FunctionBindingsToCopy]
137 Объявляет — const bool bIsFunctionBinding = Binding.GetPropertyFunctionNode().IsValid();
138 Если (bIsFunctionBinding)
140   Объявляет — const FStateTreeEditorNode* EditorNode = Binding.GetPropertyFunctionNode().GetPtr<const FStateTreeEditorNode>();
141   Если (ensure(EditorNode))
143     Вызывает FunctionBindingsToCopy.Emplace(EditorNode->GetNode().GetScriptStruct(), Binding.GetSourcePath(), FPropertyBindingPath(ToStructID, Binding.GetTargetPath().GetSegments()))
146 Возвращает !bIsFunctionBinding
```

<a id="sym-750078"></a>

## FStateTreeEditorPropertyBindings::RemoveBindingsInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 159 · function

```
void FStateTreeEditorPropertyBindings::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

Передаёт управление PropertyBindings.RemoveAllSwap с аргументами InPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает PropertyBindings.RemoveAllSwap(InPredicate)
```

<a id="sym-750079"></a>

## FStateTreeEditorPropertyBindings::HasBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 164 · function

```
bool FStateTreeEditorPropertyBindings::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Возвращает результат PropertyBindings.ContainsByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает PropertyBindings.ContainsByPredicate(InPredicate)
```

<a id="sym-750080"></a>

## FStateTreeEditorPropertyBindings::FindBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 169 · function

```
const FPropertyBindingBinding * FStateTreeEditorPropertyBindings::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Возвращает результат PropertyBindings.FindByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает PropertyBindings.FindByPredicate(InPredicate)
```

<a id="sym-750081"></a>

## FStateTreeEditorPropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 174 · function

```
void FStateTreeEditorPropertyBindings::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 174–180

```
176 Перебор — for (const FStateTreePropertyPathBinding& Binding : PropertyBindings)
178   Вызывает InFunction(Binding)
```

<a id="sym-750082"></a>

## FStateTreeEditorPropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 182 · function

```
void FStateTreeEditorPropertyBindings::ForEachBinding(const FPropertyBindingIndex16 InBegin,const FPropertyBindingIndex16 InEnd,const TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 182–191

```
185 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("%hs expects valid indices."), __FUNCTION__)
187 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
189   Вызывает InFunction(PropertyBindings[BindingIndex], BindingIndex)
```

<a id="sym-750083"></a>

## FStateTreeEditorPropertyBindings::ForEachMutableBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 193 · function

```
void FStateTreeEditorPropertyBindings::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 193–199

```
195 Перебор — for (FStateTreePropertyPathBinding& Binding : PropertyBindings)
197   Вызывает InFunction(Binding)
```

<a id="sym-750084"></a>

## FStateTreeEditorPropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 201 · function

```
void FStateTreeEditorPropertyBindings::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 201–210

```
203 Перебор — for (const FStateTreePropertyPathBinding& Binding : PropertyBindings)
205   Если (InFunction(Binding) == EVisitResult::Break)
207     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-750085"></a>

## FStateTreeEditorPropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 212 · function

```
void FStateTreeEditorPropertyBindings::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 212–224

```
215 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("%hs expects valid indices."), __FUNCTION__)
217 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
219   Если (InFunction(PropertyBindings[BindingIndex], BindingIndex) == EVisitResult::Break)
221     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-750086"></a>

## FStateTreeEditorPropertyBindings::VisitMutableBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 226 · function

```
void FStateTreeEditorPropertyBindings::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 226–235

```
228 Перебор — for (FStateTreePropertyPathBinding& Binding : PropertyBindings)
230   Если (InFunction(Binding) == EVisitResult::Break)
232     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-750087"></a>

## FStateTreeEditorPropertyBindings::GetBindableStructDescriptorFromHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 237 · function

```
const FPropertyBindingBindableStructDescriptor * FStateTreeEditorPropertyBindings::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 237–242

```
241 Возвращает nullptr
```

<a id="sym-750088"></a>

## FStateTreeEditorPropertyBindings::GetNumBindableStructDescriptors

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 244 · function

```
int32 FStateTreeEditorPropertyBindings::GetNumBindableStructDescriptors() const
```

AST · строки 244–248

```
247 Возвращает 0
```

<a id="sym-750089"></a>

## FStateTreeEditorPropertyBindings::GetNumBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 250 · function

```
int32 FStateTreeEditorPropertyBindings::GetNumBindings() const
```

Возвращает результат PropertyBindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает PropertyBindings.Num()
```

<a id="sym-750090"></a>

## FStateTreeBindingLookup::FStateTreeBindingLookup

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 257 · function

```
FStateTreeBindingLookup::FStateTreeBindingLookup(const IStateTreeEditorPropertyBindingsOwner * InBindingOwner)
```

AST · строки 257–261

```
258 Инициализирует — : BindingOwner(InBindingOwner)
260 Вызывает check(BindingOwner)
```

<a id="sym-750091"></a>

## FStateTreeBindingLookup::GetPropertyBindingSource

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 263 · function

```
const FPropertyBindingPath * FStateTreeBindingLookup::GetPropertyBindingSource(const FPropertyBindingPath & InTargetPath) const
```

AST · строки 263–270

```
265 Вызывает check(BindingOwner)
266 Объявляет — const FStateTreeEditorPropertyBindings* EditorBindings = BindingOwner->GetPropertyEditorBindings();
267 Вызывает check(EditorBindings)
269 Возвращает static_cast<const FPropertyBindingPath*>(EditorBindings->FPropertyBindingBindingCollection::GetBindingSource(InTargetPath))
```

<a id="sym-750092"></a>

## FStateTreeBindingLookup::GetPropertyPathDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 272 · function

```
FText FStateTreeBindingLookup::GetPropertyPathDisplayName(const FPropertyBindingPath & InPath,EStateTreeNodeFormatting Formatting) const
```

AST · строки 272–330

```
274 Вызывает check(BindingOwner)
275 Объявляет — const FStateTreeEditorPropertyBindings* EditorBindings = BindingOwner->GetPropertyEditorBindings();
276 Вызывает check(EditorBindings)
278 Объявляет — FString StructName;
279 Объявляет — int32 FirstSegmentToStringify = 0;
283 Объявляет — const FPropertyBindingBinding* BindingToPath = EditorBindings->GetBindings().FindByPredicate([&InPath](const FPropertyBindingBinding& Binding) { return Binding.GetSourcePath() == InPath; });
288 Если (BindingToPath && BindingToPath->GetPropertyFunctionNode().IsValid())
290   Объявляет — const FConstStructView PropertyFuncEditorNodeView = BindingToPath->GetPropertyFunctionNode();
291   Объявляет — const FStateTreeEditorNode& EditorNode = PropertyFuncEditorNodeView.Get<const FStateTreeEditorNode>();
293   Если (!EditorNode.GetNode().IsValid())
295     Возвращает LOCTEXT("Unlinked", "???")
298   Объявляет — const FStateTreeNodeBase& Node = EditorNode.GetNode().Get<FStateTreeNodeBase>();
301   Если (UE::StateTree::GetStructSingleOutputProperty(*Node.GetInstanceDataType()))
303     Записывает в FirstSegmentToStringify значение 1
306   Объявляет — const FText Description = Node.GetDescription(BindingToPath->GetSourcePath().GetStructID(), EditorNode.GetInstance(), *this, Formatting);
307   Если (!Description.IsEmpty())
309     Записывает в StructName значение Description.ToString()
313 Если (StructName.IsEmpty())
315   Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> Struct;
316   Если (static_cast<const IPropertyBindingBindingCollectionOwner*>(BindingOwner)->GetBindableStructByID(InPath.GetStructID(), Struct))
318     Записывает в StructName значение Struct.Get().Name.ToString()
323 Объявляет — FString Result = MoveTemp(StructName);
324 Если (InPath.NumSegments() > FirstSegmentToStringify)
326   Обновляет Result операцией += с TEXT(".") + InPath.ToString(/*HighlightedSegment*/ INDEX_NONE, /*HighlightPrefix*/ nullptr, /*HighlightPostfix*/ nullptr, /*bOutputInstances*/ false, FirstSegmentToStringify)
329 Возвращает FText::FromString(Result)
```

<a id="sym-750093"></a>

## FStateTreeBindingLookup::GetPropertyPathDisplayName::__anone6d30c9c0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 284 · function

```
FStateTreeBindingLookup::GetPropertyPathDisplayName::__anone6d30c9c0202(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&InPath]
285 Возвращает Binding.GetSourcePath() == InPath
```

<a id="sym-750094"></a>

## FStateTreeBindingLookup::GetBindingSourceDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 332 · function

```
FText FStateTreeBindingLookup::GetBindingSourceDisplayName(const FPropertyBindingPath & InTargetPath,EStateTreeNodeFormatting Formatting) const
```

AST · строки 332–389

```
334 Вызывает check(BindingOwner)
335 Объявляет — const FStateTreeEditorPropertyBindings* EditorBindings = BindingOwner->GetPropertyEditorBindings();
336 Вызывает check(EditorBindings)
339 Если (const FPropertyBindingPath* SourcePath = GetPropertyBindingSource(InTargetPath))
341   Возвращает GetPropertyPathDisplayName(*SourcePath, Formatting)
345 Объявляет — const UStruct* TargetStruct = nullptr;
346 Объявляет — const FProperty* TargetProperty = nullptr;
347 Объявляет — EStateTreePropertyUsage Usage = EStateTreePropertyUsage::Invalid;
349 Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> TargetStructDesc;
350 Если (static_cast<const IPropertyBindingBindingCollectionOwner*>(BindingOwner)->GetBindableStructByID(InTargetPath.GetStructID(), TargetStructDesc))
352   Объявляет — TArray<FPropertyBindingPathIndirection> Indirection;
353   Если (InTargetPath.ResolveIndirections(TargetStructDesc.Get().Struct, Indirection) && Indirection.Num() > 0)
356     Объявляет — const FPropertyBindingPathIndirection& Leaf = Indirection.Last();
357     Записывает в TargetProperty значение Leaf.GetProperty()
358     Если (TargetProperty)
360       Записывает в Usage значение UE::StateTree::GetUsageFromMetaData(TargetProperty)
362     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(TargetProperty))
364       Записывает в TargetStruct значение StructProperty->Struct
366     Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(TargetProperty))
368       Записывает в TargetStruct значение ObjectProperty->PropertyClass
373 Если (Usage == EStateTreePropertyUsage::Context)
375   Если (TargetStruct)
377     Объявляет — const FStateTreeBindableStructDesc Desc = BindingOwner->FindContextData(TargetStruct, TargetProperty->GetName());
378     Если (Desc.IsValid())
381       Возвращает FText::FromName(Desc.Name)
384   Возвращает LOCTEXT("Unlinked", "???")
388 Возвращает FText::GetEmpty()
```

<a id="sym-750095"></a>

## FStateTreeBindingLookup::GetPropertyPathLeafProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorPropertyBindings.cpp, строка 391 · function

```
const FProperty * FStateTreeBindingLookup::GetPropertyPathLeafProperty(const FPropertyBindingPath & InPath) const
```

AST · строки 391–409

```
393 Вызывает check(BindingOwner)
394 Объявляет — const FStateTreeEditorPropertyBindings* EditorBindings = BindingOwner->GetPropertyEditorBindings();
395 Вызывает check(EditorBindings)
397 Объявляет — const FProperty* Result = nullptr;
398 Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> Struct;
399 Если (static_cast<const IPropertyBindingBindingCollectionOwner*>(BindingOwner)->GetBindableStructByID(InPath.GetStructID(), Struct))
401   Объявляет — TArray<FPropertyBindingPathIndirection> Indirection;
402   Если (InPath.ResolveIndirections(Struct.Get().Struct, Indirection) && Indirection.Num() > 0)
404     Возвращает Indirection.Last().GetProperty()
408 Возвращает Result
```

<a id="sym-750096"></a>

## UStateTreeEditorSchema::Validate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorSchema.cpp, строка 13 · function

```
void UStateTreeEditorSchema::Validate(TNotNull<UStateTree * > StateTree)
```

AST · строки 13–80

```
15 Объявляет — UStateTreeEditorData* TreeData = Cast<UStateTreeEditorData>(StateTree->EditorData);
16 Если (!TreeData)
18   Завершает вызов без значения
21 Объявляет — const UStateTreeSchema* Schema = TreeData->Schema;
22 Если (!Schema)
24   Завершает вызов без значения
28 Если (Schema->AllowEvaluators() == false && TreeData->Evaluators.Num() > 0)
30   Вызывает UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Evaluators due to current schema restrictions.", *StateTree->GetName())
31   Вызывает TreeData->Evaluators.Reset()
34 Вызывает TreeData->VisitHierarchy( [&StateTree, Schema](UStateTreeState& State, UStateTreeState* /*ParentState*/) { constexpr bool bMarkDirty = false; State.Modify(bMarkDirty); // Clear enter conditions if not allowed. if (Schema->AllowEnterConditions() == false && State.EnterConditions.Num() > 0) { UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Enter Conditions in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName()); State.EnterConditions.Reset(); } // Clear Utility if not allowed if (Schema->AllowUtilityConsiderations() == false && State.Considerations.Num() > 0) { UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Utility Considerations in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName()); State.Considerations.Reset(); } // Keep single and many tasks based on what is allowed. if (Schema->AllowMultipleTasks() == false) { if (State.Tasks.Num() > 0) { State.Tasks.Reset(); UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Tasks in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName()); } // Task name is the same as state name. if (FStateTreeTaskBase* Task = State.SingleTask.GetNode().GetPtr<FStateTreeTaskBase>()) { Task->Name = State.Name; } } else { if (State.SingleTask.GetNode().IsValid()) { State.SingleTask.Reset(); UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Single Task in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName()); } } return EStateTreeVisitor::Continue; })
```

<a id="sym-750097"></a>

## UStateTreeEditorSchema::Validate::__anon692ef6da0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorSchema.cpp, строка 36 · function

```
UStateTreeEditorSchema::Validate::__anon692ef6da0102(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 36–79

```
35 Захват лямбды — [&StateTree, Schema]
37 Объявляет — constexpr bool bMarkDirty = false;
38 Вызывает State.Modify(bMarkDirty)
41 Если (Schema->AllowEnterConditions() == false && State.EnterConditions.Num() > 0)
43   Вызывает UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Enter Conditions in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName())
44   Вызывает State.EnterConditions.Reset()
48 Если (Schema->AllowUtilityConsiderations() == false && State.Considerations.Num() > 0)
50   Вызывает UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Utility Considerations in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName())
51   Вызывает State.Considerations.Reset()
55 Если (Schema->AllowMultipleTasks() == false)
57   Если (State.Tasks.Num() > 0)
59     Вызывает State.Tasks.Reset()
60     Вызывает UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Tasks in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName())
64   Если (FStateTreeTaskBase* Task = State.SingleTask.GetNode().GetPtr<FStateTreeTaskBase>())
66     Записывает в Task->Name значение State.Name
69 Иначе
71   Если (State.SingleTask.GetNode().IsValid())
73     Вызывает State.SingleTask.Reset()
74     Вызывает UE_LOGF(LogStateTreeEditor, Warning, "%ls: Resetting Single Task in state %ls due to current schema restrictions.", *StateTree->GetName(), *State.GetName())
78 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750098"></a>

## UStateTreeEditorSettings::UStateTreeEditorSettings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorSettings.cpp, строка 7 · function

```
UStateTreeEditorSettings::UStateTreeEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-750099"></a>

## UStateTreeEditorSettings::GetSectionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorSettings.cpp, строка 14 · function

```
FText UStateTreeEditorSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "StateTreeEditorSettingsName", "StateTree Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("StateTreeEditor", "StateTreeEditorSettingsName", "StateTree Editor")
```

<a id="sym-750100"></a>

## UStateTreeEditorSettings::GetSectionDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorSettings.cpp, строка 19 · function

```
FText UStateTreeEditorSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "StateTreeEditorSettingsDescription", "Configure options for the StateTree Editor.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает NSLOCTEXT("StateTreeEditor", "StateTreeEditorSettingsDescription", "Configure options for the StateTree Editor.")
```

<a id="sym-750101"></a>

## UStateTreeEditorSettings::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorSettings.cpp, строка 26 · function

```
FName UStateTreeEditorSettings::GetCategoryName() const
```

AST · строки 26–29

```
28 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-750102"></a>

## FStateTreeEditorStyle::FStateTreeEditorStyle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorStyle.cpp, строка 15 · function

```
FStateTreeEditorStyle::FStateTreeEditorStyle()
```

AST · строки 15–491

```
16 Инициализирует — : FStateTreeStyle(TEXT("StateTreeEditorStyle"))
18 Объявляет — const FString EngineEditorSlateContentDir = FPaths::EngineContentDir() / TEXT("Editor/Slate");
20 Объявляет — const FScrollBarStyle ScrollBar = FAppStyle::GetWidgetStyle<FScrollBarStyle>("ScrollBar");
21 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
25 Объявляет — const FEditableTextBoxStyle StateTitleEditableText = FEditableTextBoxStyle() .SetTextStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 12)) .SetBackgroundImageNormal(CORE_BOX_BRUSH("Common/TextBox", FMargin(4.0f / 16.0f))) .SetBackgroundImageHovered(CORE_BOX_BRUSH("Common/TextBox_Hovered", FMargin(4.0f / 16.0f))) .SetBackgroundImageFocused(CORE_BOX_BRUSH("Common/TextBox_Hovered", FMargin(4.0f / 16.0f))) .SetBackgroundImageReadOnly(CORE_BOX_BRUSH("Common/TextBox_ReadOnly", FMargin(4.0f / 16.0f))) .SetBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.1f)) .SetPadding(FMargin(0)) .SetScrollBarStyle(ScrollBar);
35 Вызывает Set("StateTree.State.TitleEditableText", StateTitleEditableText)
37 Вызывает Set("StateTree.State.TitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(GetWidgetStyle<FTextBlockStyle>(StateTitleTextStyleName)) .SetEditableTextBoxStyle(StateTitleEditableText))
44 Объявляет — const FTextBlockStyle Details = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f, 0.75f));
47 Вызывает Set("StateTree.Details", Details)
49 Вызывает Set("StateTree.Node.Label", new FSlateRoundedBoxBrush(FStyleColors::AccentGray, 6.f))
52 Объявляет — const FLinearColor Color = FStyleColors::Hover.GetSpecifiedColor();
53 Объявляет — const FLinearColor HollowColor = Color.CopyWithNewOpacity(0.0);
54 Вызывает Set("StateTree.Node.Label.Mixed", new FSlateRoundedBoxBrush(HollowColor, 6.0f, Color, 1.0f))
56 Объявляет — const FTextBlockStyle DetailsCategory = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 8));
58 Вызывает Set("StateTree.Category", DetailsCategory)
63 Объявляет — const FLinearColor ForegroundCol = FStyleColors::Foreground.GetSpecifiedColor();
65 Вызывает Set("StateTree.Task.Title", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.8f)))
69 Вызывает Set("StateTree.Task.Title.Bold", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 10)) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.8f)))
73 Вызывает Set("StateTree.Task.Title.Subdued", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.4f)))
78 Вызывает Set("StateTree.Task.Rect", new FSlateColorBrush(FLinearColor(FVector3f(0.67f))))
83 Вызывает Set("Details.Normal", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))))
86 Вызывает Set("Details.Bold", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))))
89 Вызывает Set("Details.Italic", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.ItalicFont"))))
92 Вызывает Set("Details.Subdued", FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseSubduedForeground()) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))))
99 Объявляет — const FLinearColor ForegroundCol = FStyleColors::White.GetSpecifiedColor();
100 Вызывает Set("Transition.Normal", FTextBlockStyle(NormalText) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.9f)) .SetFont(DEFAULT_FONT("Regular", 11)))
104 Вызывает Set("Transition.Bold", FTextBlockStyle(NormalText) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.9f)) .SetFont(DEFAULT_FONT("Bold", 11)))
108 Вызывает Set("Transition.Italic", FTextBlockStyle(NormalText) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.9f)) .SetFont(DEFAULT_FONT("Italic", 11)))
112 Вызывает Set("Transition.Subdued", FTextBlockStyle(NormalText) .SetColorAndOpacity(ForegroundCol.CopyWithNewOpacity(0.5f)) .SetFont(DEFAULT_FONT("Regular", 11)))
119 Вызывает Set("DiffTools.Added", FLinearColor(0.3f, 1.f, 0.3f))
120 Вызывает Set("DiffTools.Removed", FLinearColor(1.0f, 0.2f, 0.3f))
121 Вызывает Set("DiffTools.Changed", FLinearColor(0.85f, 0.71f, 0.25f))
122 Вызывает Set("DiffTools.Moved", FLinearColor(0.5f, 0.8f, 1.f))
123 Вызывает Set("DiffTools.Enabled", FLinearColor(0.7f, 1.f, 0.7f))
124 Вызывает Set("DiffTools.Disabled", FLinearColor(1.0f, 0.6f, 0.5f))
125 Вызывает Set("DiffTools.Properties", FLinearColor(0.2f, 0.4f, 1.f))
128 Объявляет — const FLinearColor SelectionColor = FColor(0, 0, 0, 32);
129 Объявляет — const FTableRowStyle& NormalTableRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
130 Вызывает Set("StateTree.Selection", FTableRowStyle(NormalTableRowStyle) .SetActiveBrush(CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) .SetActiveHoveredBrush(CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) .SetInactiveBrush(CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) .SetInactiveHoveredBrush(CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) .SetSelectorFocusedBrush(CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) )
139 Объявляет — const FComboButtonStyle& ComboButtonStyle = FCoreStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
142 Объявляет — const FButtonStyle OperandButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.3f), 4.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.2f), 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.1f), 4.0f)) .SetNormalForeground(FStyleColors::Foreground) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::ForegroundHover) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
153 Вызывает Set("StateTree.Node.Operand.ComboBox", FComboButtonStyle(ComboButtonStyle).SetButtonStyle(OperandButton))
155 Вызывает Set("StateTree.Node.Operand", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .SetFontSize(8))
159 Вызывает Set("StateTree.Node.Parens", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SetFontSize(12))
164 Вызывает Set("StateTree.Param.Label", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .SetFontSize(7))
168 Вызывает Set("StateTree.Param.Background", new FSlateRoundedBoxBrush(FStyleColors::Hover, 6.f))
171 Объявляет — const FButtonStyle IndentButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 2.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Background, 2.0f, FStyleColors::InputOutline, 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Background, 2.0f, FStyleColors::Hover, 1.0f)) .SetNormalForeground(FStyleColors::Transparent) .SetHoveredForeground(FStyleColors::Hover) .SetPressedForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
181 Вызывает Set("StateTree.Node.Indent.ComboBox", FComboButtonStyle(ComboButtonStyle).SetButtonStyle(IndentButton))
185 Объявляет — FEditableTextStyle EditableTextStyle = FEditableTextStyle(FAppStyle::GetWidgetStyle<FEditableTextStyle>("NormalEditableText"));
186 Записывает в EditableTextStyle.Font значение FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))
187 Записывает в EditableTextStyle.Font.Size значение 10.0f
188 Вызывает Set("StateTree.Node.Editable", EditableTextStyle)
190 Объявляет — FEditableTextBoxStyle EditableTextBlockStyle = FEditableTextBoxStyle(FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox"));
191 Записывает в EditableTextStyle.Font значение FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))
192 Записывает в EditableTextStyle.Font.Size значение 10.0f
193 Вызывает Set("StateTree.Node.EditableTextBlock", EditableTextBlockStyle)
195 Объявляет — const FTextBlockStyle StateNodeNormalText = FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SetFontSize(10);
198 Вызывает Set("StateTree.Node.Normal", StateNodeNormalText)
200 Вызывает Set("StateTree.Node.Bold", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .SetFontSize(10))
204 Вызывает Set("StateTree.Node.Subdued", FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseSubduedForeground()) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SetFontSize(10))
209 Вызывает Set("StateTree.Node.TitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(StateNodeNormalText) .SetEditableTextBoxStyle(EditableTextBlockStyle))
223 Вызывает Set("StateTree.CentricView.Parent.HalfTopOutline", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue.GetSpecifiedColor().CopyWithNewOpacity(0.0f) , FVector4{ 10.0, 10.0, 90000.0, 90000.0 } , FStyleColors::AccentBlue , 2.0f))
229 Вызывает Set("StateTree.CentricView.Parent.Outline", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue.GetSpecifiedColor().CopyWithNewOpacity(0.0f) , FVector4{ 10.0, 10.0, 10.0, 10.0 } , FStyleColors::AccentBlue , 2.0f))
235 Вызывает Set("StateTree.CentricView.Parent.Header.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue , FVector4{ 10.0, 10.0, 0.0, 0.0 } , FStyleColors::AccentBlue , 0.0f , FVector2f{ 32.0f, 22.0f }))
242 Вызывает Set("StateTree.CentricView.Parent.Header.Background.Muted", new FSlateRoundedBoxBrush( FStyleColors::Header , FVector4{ 10.0, 10.0, 0.0, 0.0 } , FStyleColors::Header , 0.0f , FVector2f{ 32.0f, 22.0f }))
249 Вызывает Set("StateTree.CentricView.Parent.Background.Muted.Outlined", new FSlateRoundedBoxBrush( FStyleColors::AccentBlack , FVector4{ 10.0, 10.0, 10.0, 10.0 } , FStyleColors::AccentBlue , 2.0f , FVector2f{ 32.0f, 22.0f }))
257 Вызывает Set("StateTree.CentricView.Parent.Footnote.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlack , FVector4{ 90000.0, 90000.0, 10.0, 10.0 } , FStyleColors::AccentBlack , 0.0f , FVector2f{ 32.0f, 20.0f }))
264 Вызывает Set("StateTree.CentricView.Parent.Subnode.Background.Outlined", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue , FVector4{ 5.0, 5.0, 5.0, 5.0 } , FStyleColors::AccentBlue // Note: Will have bright state color outline , 1.0f , FVector2f{ 32.0f, 18.0f }))
271 Вызывает Set("StateTree.CentricView.Parent.SubNode.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue , FVector4{ 5.0, 5.0, 5.0, 5.0 } , FStyleColors::AccentBlue , 0.0f , FVector2f{ 32.0f, 18.0f }))
281 Вызывает Set("StateTree.CentricView.Leaf.Outline", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue.GetSpecifiedColor().CopyWithNewOpacity(0.0f) , FVector4{ 0.0 } , FStyleColors::AccentBlue , 2.0f))
287 Вызывает Set("StateTree.CentricView.Leaf.Header.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue , FVector4{ 0.0 } , FStyleColors::AccentBlue , 0.0f , FVector2f{ 32.0f, 22.0f }))
294 Вызывает Set("StateTree.CentricView.Leaf.Footnote.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlack , FVector4{ 0.0 } , FStyleColors::AccentBlack , 0.0f , FVector2f{ 32.0f, 10.0f }))
301 Вызывает Set("StateTree.CentricView.Leaf.Background.Outlined", new FSlateRoundedBoxBrush( FStyleColors::AccentBlack , FVector4{ 10.0, 10.0, 10.0, 10.0 } , FStyleColors::AccentBlue , 0.0f , FVector2f{ 32.0f, 22.0f }))
308 Вызывает Set("StateTree.CentricView.Leaf.Subnode.Background.Outlined", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue , FVector4{ 0.0 } , FStyleColors::AccentBlue // Note: Will have bright state color outline , 1.0f , FVector2f{ 32.0f, 18.0f }))
315 Вызывает Set("StateTree.CentricView.Leaf.SubNode.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlue , FVector4{ 0.0 } , FStyleColors::AccentBlue , 0.0f , FVector2f{ 32.0f, 18.0f }))
325 Вызывает Set("StateTree.CentricView.SubNode.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlack , FVector4{ 5.0, 5.0, 5.0, 5.0 } , FStyleColors::AccentBlack , 0.0f))
332 Вызывает Set("StateTree.CentricView.SubNode.Footnote.Background", new FSlateRoundedBoxBrush( FStyleColors::AccentBlack , FVector4{ 90000.0, 90000.0, 5.0, 5.0 } , FStyleColors::AccentBlack , 0.0f , FVector2f{ 32.0f, 10.0f }))
342 Вызывает Set("StateTree.CentricView.StateTitle.Bold", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 12)) .SetColorAndOpacity(FStyleColors::White))
347 Вызывает Set("StateTree.CentricView.StateTitle.Regular", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 12)) .SetColorAndOpacity(FStyleColors::White))
355 Объявляет — const FButtonStyle& SimpleButtonStyle = FAppStyle::GetWidgetStyle<FButtonStyle>("SimpleButton");
357 Объявляет — FButtonStyle HoverHighlight = FButtonStyle(SimpleButtonStyle) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::White.GetSpecifiedColor().CopyWithNewOpacity(0.2f), 5.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Black.GetSpecifiedColor().CopyWithNewOpacity(0.1f), 5.0f));
361 Вызывает Set("StateTree.CentricView.HoverHighlight", HoverHighlight)
368 Объявляет — FContentRootScope Scope(this, EngineSlateContentDir);
369 Вызывает Set("StateTreeEditor.CutStates", new IMAGE_BRUSH_SVG("Starship/Common/Cut", CoreStyleConstants::Icon16x16))
370 Вызывает Set("StateTreeEditor.CopyStates", new IMAGE_BRUSH_SVG("Starship/Common/Copy", CoreStyleConstants::Icon16x16))
371 Вызывает Set("StateTreeEditor.DuplicateStates", new IMAGE_BRUSH_SVG("Starship/Common/Duplicate", CoreStyleConstants::Icon16x16))
372 Вызывает Set("StateTreeEditor.DeleteStates", new IMAGE_BRUSH_SVG("Starship/Common/Delete", CoreStyleConstants::Icon16x16))
373 Вызывает Set("StateTreeEditor.RenameState", new IMAGE_BRUSH_SVG("Starship/Common/Rename", CoreStyleConstants::Icon16x16))
374 Вызывает Set("StateTreeEditor.AutoScroll", new IMAGE_BRUSH_SVG("Starship/Insights/AutoScrollRight_20", CoreStyleConstants::Icon16x16))
376 Вызывает Set("StateTreeEditor.Debugger.ResetTracks", new IMAGE_BRUSH_SVG("Starship/Common/Delete", CoreStyleConstants::Icon16x16))
378 Вызывает Set("StateTreeEditor.Debugger.Task.Enter", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-right", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
379 Вызывает Set("StateTreeEditor.Debugger.Task.Exit", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-left", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
381 Вызывает Set("StateTreeEditor.Debugger.Unset", new CORE_IMAGE_BRUSH_SVG("Starship/Common/help", CoreStyleConstants::Icon16x16, FStyleColors::AccentBlack))
384 Вызывает Set("Node.EnableDisable", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle", CoreStyleConstants::Icon16x16))
385 Вызывает Set("Node.Time", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Recent", CoreStyleConstants::Icon16x16))
386 Вызывает Set("Node.Sync", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Update", CoreStyleConstants::Icon16x16))
391 Объявляет — FContentRootScope Scope(this, FPaths::EngineDir() / TEXT("Plugins/Animation/GameplayInsights/Content"));
392 Вызывает Set("StateTreeEditor.Debugger.OpenRewindDebugger", new IMAGE_BRUSH("Rewind_24x", CoreStyleConstants::Icon16x16))
397 Объявляет — FContentRootScope Scope(this, EngineEditorSlateContentDir);
398 Вызывает Set("StateTreeEditor.Debugger.StartRewindDebuggerRecording", new IMAGE_BRUSH("Sequencer/Transport_Bar/Record_24x", CoreStyleConstants::Icon16x16))
400 Вызывает Set("StateTreeEditor.Debugger.StartRecording", new IMAGE_BRUSH("Sequencer/Transport_Bar/Record_24x", CoreStyleConstants::Icon16x16))
401 Вызывает Set("StateTreeEditor.Debugger.StopRecording", new IMAGE_BRUSH("Sequencer/Transport_Bar/Recording_24x", CoreStyleConstants::Icon16x16))
403 Вызывает Set("StateTreeEditor.Debugger.PreviousFrameWithStateChange", new IMAGE_BRUSH("Sequencer/Transport_Bar/Go_To_Front_24x", CoreStyleConstants::Icon16x16))
404 Вызывает Set("StateTreeEditor.Debugger.PreviousFrameWithEvents", new IMAGE_BRUSH("Sequencer/Transport_Bar/Step_Backwards_24x", CoreStyleConstants::Icon16x16))
405 Вызывает Set("StateTreeEditor.Debugger.NextFrameWithEvents", new IMAGE_BRUSH("Sequencer/Transport_Bar/Step_Forward_24x", CoreStyleConstants::Icon16x16))
406 Вызывает Set("StateTreeEditor.Debugger.NextFrameWithStateChange", new IMAGE_BRUSH("Sequencer/Transport_Bar/Go_To_End_24x", CoreStyleConstants::Icon16x16))
408 Вызывает Set("StateTreeEditor.Debugger.ToggleOnEnterStateBreakpoint", new IMAGE_BRUSH_SVG("Starship/Blueprints/Breakpoint_Valid", CoreStyleConstants::Icon16x16))
409 Вызывает Set("StateTreeEditor.Debugger.EnableOnEnterStateBreakpoint", new IMAGE_BRUSH_SVG("Starship/Blueprints/Breakpoint_Valid", CoreStyleConstants::Icon16x16))
410 Вызывает Set("StateTreeEditor.Debugger.EnableOnExitStateBreakpoint", new IMAGE_BRUSH_SVG("Starship/Blueprints/Breakpoint_Valid", CoreStyleConstants::Icon16x16))
411 Вызывает Set("StateTreeEditor.DebugOptions", new IMAGE_BRUSH_SVG("Starship/Common/Bug", CoreStyleConstants::Icon16x16))
413 Вызывает Set("StateTreeEditor.Debugger.OwnerTrack", new IMAGE_BRUSH_SVG("Starship/AssetIcons/AIController_64", CoreStyleConstants::Icon16x16))
414 Вызывает Set("StateTreeEditor.Debugger.InstanceTrack", new IMAGE_BRUSH_SVG("Starship/AssetIcons/AnimInstance_64", CoreStyleConstants::Icon16x16))
416 Вызывает Set("StateTreeEditor.EnableStates", new IMAGE_BRUSH("Icons/Empty_16x", CoreStyleConstants::Icon16x16))
417 Вызывает Set("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid", new IMAGE_BRUSH_SVG("Starship/Blueprints/Breakpoint_Valid", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
418 Вызывает Set("StateTreeEditor.Debugger.ResumeDebuggerAnalysis", new IMAGE_BRUSH_SVG("Starship/Common/Timeline", CoreStyleConstants::Icon16x16))
420 Вызывает Set("StateTreeEditor.Transition.None", new CORE_IMAGE_BRUSH_SVG("Starship/Common/x-circle", CoreStyleConstants::Icon16x16, FSlateColor::UseSubduedForeground()))
421 Вызывает Set("StateTreeEditor.Transition.Succeeded", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check", CoreStyleConstants::Icon16x16, FStyleColors::AccentGreen))
422 Вызывает Set("StateTreeEditor.Transition.Failed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
424 Вызывает Set("StateTreeEditor.Transition.Succeeded", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check", CoreStyleConstants::Icon16x16, FStyleColors::AccentGreen))
425 Вызывает Set("StateTreeEditor.Transition.Failed", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close-small", CoreStyleConstants::Icon16x16, FStyleColors::AccentRed))
428 Вызывает Set("Node.Navigation", new IMAGE_BRUSH_SVG("Starship/Common/Navigation", CoreStyleConstants::Icon16x16))
429 Вызывает Set("Node.Event", new IMAGE_BRUSH_SVG("Starship/Common/Event", CoreStyleConstants::Icon16x16))
430 Вызывает Set("Node.Animation", new IMAGE_BRUSH_SVG("Starship/Common/Animation", CoreStyleConstants::Icon16x16))
431 Вызывает Set("Node.Debug", new IMAGE_BRUSH_SVG("Starship/Common/Debug", CoreStyleConstants::Icon16x16))
432 Вызывает Set("Node.Find", new IMAGE_BRUSH_SVG("Starship/Common/Find", CoreStyleConstants::Icon16x16))
437 Вызывает Set("ClassThumbnail.StateTree", new IMAGE_BRUSH_SVG("Icons/StateTree_64", CoreStyleConstants::Icon64x64))
438 Вызывает Set("ClassIcon.StateTree", new IMAGE_BRUSH_SVG("Icons/StateTree", CoreStyleConstants::Icon16x16))
440 Вызывает Set("StateTreeEditor.AddSiblingState", new IMAGE_BRUSH_SVG("Icons/Sibling_State", CoreStyleConstants::Icon16x16))
441 Вызывает Set("StateTreeEditor.AddChildState", new IMAGE_BRUSH_SVG("Icons/Child_State", CoreStyleConstants::Icon16x16))
443 Вызывает Set("StateTreeEditor.PasteStatesAsSiblings", new IMAGE_BRUSH_SVG("Icons/Sibling_State", CoreStyleConstants::Icon16x16))
444 Вызывает Set("StateTreeEditor.PasteStatesAsChildren", new IMAGE_BRUSH_SVG("Icons/Child_State", CoreStyleConstants::Icon16x16))
446 Вызывает Set("StateTreeEditor.StateConditions", new IMAGE_BRUSH_SVG("Icons/State_Conditions", CoreStyleConstants::Icon16x16))
448 Вызывает Set("StateTreeEditor.Conditions", new IMAGE_BRUSH_SVG("Icons/Conditions", CoreStyleConstants::Icon16x16))
449 Вызывает Set("StateTreeEditor.Conditions.Large", new IMAGE_BRUSH_SVG("Icons/Conditions", CoreStyleConstants::Icon24x24))
450 Вызывает Set("StateTreeEditor.Evaluators", new IMAGE_BRUSH_SVG("Icons/Evaluators", CoreStyleConstants::Icon16x16))
451 Вызывает Set("StateTreeEditor.Parameters", new IMAGE_BRUSH_SVG("Icons/Parameters", CoreStyleConstants::Icon16x16))
452 Вызывает Set("StateTreeEditor.Utility", new IMAGE_BRUSH_SVG("Icons/Utility", CoreStyleConstants::Icon16x16))
453 Вызывает Set("StateTreeEditor.Utility.Large", new IMAGE_BRUSH_SVG("Icons/Utility", CoreStyleConstants::Icon24x24))
454 Вызывает Set("StateTreeEditor.Tasks", new IMAGE_BRUSH_SVG("Icons/Tasks", CoreStyleConstants::Icon16x16))
455 Вызывает Set("StateTreeEditor.Tasks.Large", new IMAGE_BRUSH_SVG("Icons/Tasks", CoreStyleConstants::Icon24x24))
456 Вызывает Set("StateTreeEditor.Transitions", new IMAGE_BRUSH_SVG("Icons/Transitions", CoreStyleConstants::Icon16x16))
458 Вызывает Set("StateTreeEditor.TasksCompletion.Enabled", new IMAGE_BRUSH_SVG("Icons/ConsiderTask", CoreStyleConstants::Icon16x16))
459 Вызывает Set("StateTreeEditor.TasksCompletion.Disabled", new IMAGE_BRUSH_SVG("Icons/NotConsiderTask", CoreStyleConstants::Icon16x16))
461 Вызывает Set("StateTreeEditor.StateSubtree", new IMAGE_BRUSH_SVG("Icons/State_Subtree", CoreStyleConstants::Icon16x16))
462 Вызывает Set("StateTreeEditor.StateLinked", new IMAGE_BRUSH_SVG("Icons/State_Linked", CoreStyleConstants::Icon16x16))
464 Вызывает Set("StateTreeEditor.Transition.Dash", new IMAGE_BRUSH_SVG("Icons/Transition_Dash", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
465 Вызывает Set("StateTreeEditor.Transition.Goto", new IMAGE_BRUSH_SVG("Icons/Transition_Goto", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
466 Вызывает Set("StateTreeEditor.Transition.Next", new IMAGE_BRUSH_SVG("Icons/Transition_Next", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
467 Вызывает Set("StateTreeEditor.Transition.Parent", new IMAGE_BRUSH_SVG("Icons/Transition_Parent", CoreStyleConstants::Icon16x16, FStyleColors::Foreground))
469 Вызывает Set("StateTreeEditor.Transition.Condition", new IMAGE_BRUSH_SVG("Icons/State_Conditions", CoreStyleConstants::Icon16x16, FStyleColors::AccentGray))
472 Вызывает Set("Node.Movement", new IMAGE_BRUSH_SVG("Icons/Movement", CoreStyleConstants::Icon16x16))
473 Вызывает Set("Node.Tag", new IMAGE_BRUSH_SVG("Icons/Tag", CoreStyleConstants::Icon16x16))
474 Вызывает Set("Node.RunParallel", new IMAGE_BRUSH_SVG("Icons/RunParallel", CoreStyleConstants::Icon16x16))
475 Вызывает Set("Node.Task", new IMAGE_BRUSH_SVG("Icons/Task", CoreStyleConstants::Icon16x16))
476 Вызывает Set("Node.Text", new IMAGE_BRUSH_SVG("Icons/Text", CoreStyleConstants::Icon16x16))
477 Вызывает Set("Node.Function", new IMAGE_BRUSH_SVG("Icons/Function", CoreStyleConstants::Icon16x16))
480 Вызывает Set("StateTreeEditor.Flags.Tick", new IMAGE_BRUSH_SVG("Icons/Tick", CoreStyleConstants::Icon16x16))
481 Вызывает Set("StateTreeEditor.Flags.TickOnEvent", new IMAGE_BRUSH_SVG("Icons/TickEvent", CoreStyleConstants::Icon16x16))
484 Вызывает Set("Colors.StateLinkingIn", FLinearColor::Yellow)
485 Вызывает Set("Colors.StateLinkedOut", FLinearColor::Green)
486 Вызывает Set("Colors.StateSelection", FLinearColor(FColor(236, 134, 39)))
487 Вызывает Set("Colors.Diff.MissingFromTree1", FLinearColor(0.f, 1.f, 0.f, .7f))
488 Вызывает Set("Colors.Diff.MissingFromTree2", FLinearColor(1.f, 0.f, 0.f, .7f))
489 Вызывает Set("Colors.Diff.Changed", FLinearColor(1.f, 1.f, 0.f, .7f))
```

<a id="sym-750103"></a>

## FStateTreeEditorStyle::Register

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorStyle.cpp, строка 493 · function

```
void FStateTreeEditorStyle::Register()
```

AST · строки 493–496

```
495 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-750104"></a>

## FStateTreeEditorStyle::Unregister

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorStyle.cpp, строка 498 · function

```
void FStateTreeEditorStyle::Unregister()
```

AST · строки 498–501

```
500 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-750105"></a>

## FStateTreeEditorStyle::Get

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorStyle.cpp, строка 503 · function

```
FStateTreeEditorStyle & FStateTreeEditorStyle::Get()
```

Границы Ctags · строки 503–507

```
505 Объявляет — static FStateTreeEditorStyle Instance;
506 Возвращает Instance
```

<a id="sym-750106"></a>

## FStateTreeEditorStyle::GetBrushForSelectionBehaviorType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorStyle.cpp, строка 509 · function

```
const FSlateBrush * FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(const EStateTreeStateSelectionBehavior InSelectionBehavior,const bool bInHasChildren,const EStateTreeStateType InStateType)
```

Возвращает результат FStateTreeStyle::GetBrushForSelectionBehaviorType с аргументами InSelectionBehavior, bInHasChildren, InStateType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–514

```
513 Возвращает FStateTreeStyle::GetBrushForSelectionBehaviorType(InSelectionBehavior, bInHasChildren, InStateType)
```

<a id="sym-750107"></a>

## FStateTreeEditorColor::ExportTextItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorTypes.cpp, строка 7 · function

```
bool FStateTreeEditorColor::ExportTextItem(FString & OutValueString,const FStateTreeEditorColor & DefaultValue,UObject * OwnerObject,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 7–58

```
9 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11   Если ((PortFlags & (PPF_Copy | PPF_Duplicate)) == 0)
13     Возвращает false
16   Объявляет — uint32 Count = 0;
18   Перебор — for (FProperty* Property : TFieldRange<FProperty>(FStateTreeEditorColor::StaticStruct()))
20     Если (!Property->ShouldPort(PortFlags) || Property->HasMetaData(TEXT("StructExportTransient")))
22       Переходит к следующей итерации — continue;
25     Цикл — for (int32 Index = 0; Index < Property->ArrayDim; Index++)
27       Объявляет — FString InnerValue;
28       Если (Property->ExportText_InContainer(Index, InnerValue, this, &DefaultValue, OwnerObject, PPF_Delimited | PortFlags, ExportRootScope))
30         Обновляет OutValueString операцией += с Count++ == 0 ? TEXT('(') : TEXT(',')
32         Если (Property->ArrayDim == 1)
34           Обновляет OutValueString операцией += с FString::Printf(TEXT("%s="), *Property->GetName())
36         Иначе
38           Обновляет OutValueString операцией += с FString::Printf(TEXT("%s[%i]="), *Property->GetName(), Index)
41         Обновляет OutValueString операцией += с InnerValue
46   Если (Count > 0)
48     Обновляет OutValueString операцией += с TEXT(")")
50   Иначе
52     Обновляет OutValueString операцией += с TEXT("()")
54   Возвращает true
55   Ветка препроцессора — #else
56     Возвращает false
```

<a id="sym-750108"></a>

## FStateTreeEditorModeUILayer::FStateTreeEditorModeUILayer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 12 · function

```
FStateTreeEditorModeUILayer::FStateTreeEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 12–14

```
12 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
13 Пустое тело функции.
```

<a id="sym-750109"></a>

## FStateTreeEditorModeUILayer::OnToolkitHostingStarted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 16 · function

```
void FStateTreeEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 16–32

```
18 Если (!Toolkit->IsAssetEditor())
20   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
21   Записывает в HostedToolkit значение Toolkit
22   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
23   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
24   Вызывает RegisterModeTabSpawners()
26   Вызывает OnToolkitHostReadyForUI.Execute()
29   Объявляет — UToolMenu* SecondaryModeToolbar = UToolMenus::Get()->ExtendMenu(GetSecondaryModeToolbarName());
30   Вызывает OnRegisterSecondaryModeToolbarExtension.ExecuteIfBound(SecondaryModeToolbar)
```

<a id="sym-750110"></a>

## FStateTreeEditorModeUILayer::OnToolkitHostingFinished

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 34 · function

```
void FStateTreeEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 34–40

```
36 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
38   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
```

<a id="sym-750111"></a>

## FStateTreeEditorModeUILayer::SetModeMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 42 · function

```
void FStateTreeEditorModeUILayer::SetModeMenuCategory(const TSharedPtr<FWorkspaceItem> & MenuCategoryIn)
```

Выполняет присваивание MenuCategory из MenuCategoryIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в MenuCategory значение MenuCategoryIn
```

<a id="sym-750112"></a>

## FStateTreeEditorModeUILayer::GetModeMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 47 · function

```
TSharedPtr<FWorkspaceItem> FStateTreeEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 47–51

```
49 Вызывает check(MenuCategory)
50 Возвращает MenuCategory
```

<a id="sym-750113"></a>

## UStateTreeEditorUISubsystem::Initialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 53 · function

```
void UStateTreeEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 53–57

```
55 Объявляет — FStateTreeEditorModule& StateTreeEditorModule = FModuleManager::LoadModuleChecked<FStateTreeEditorModule>("StateTreeEditorModule");
56 Вызывает StateTreeEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &UStateTreeEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-750114"></a>

## UStateTreeEditorUISubsystem::Deinitialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 59 · function

```
void UStateTreeEditorUISubsystem::Deinitialize()
```

AST · строки 59–63

```
61 Объявляет — FStateTreeEditorModule& StateTreeEditorModule = FModuleManager::LoadModuleChecked<FStateTreeEditorModule>("StateTreeEditorModule");
62 Вызывает StateTreeEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-750115"></a>

## UStateTreeEditorUISubsystem::RegisterLayoutExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.cpp, строка 65 · function

```
void UStateTreeEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 65–73

```
67 Вызывает Extender.ExtendStack(FStateTreeEditor::LayoutLeftStackId, ELayoutExtensionPosition::After, FTabManager::FTab(UAssetEditorUISubsystem::TopLeftTabID, ETabState::ClosedTab))
68 Вызывает Extender.ExtendStack(FStateTreeEditor::LayoutLeftStackId, ELayoutExtensionPosition::After, FTabManager::FTab(UAssetEditorUISubsystem::BottomRightTabID, ETabState::ClosedTab))
70 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
71   Вызывает Extender.ExtendStack(FStateTreeEditor::LayoutBottomMiddleStackId, ELayoutExtensionPosition::After, FTabManager::FTab(UAssetEditorUISubsystem::TopRightTabID, ETabState::ClosedTab))
```

<a id="sym-750116"></a>

## FStateTreeEditorModeUILayer::FStateTreeEditorModeUILayer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 12 · prototype

```
FStateTreeEditorModeUILayer::FStateTreeEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-0751.md#sym-750108)

<a id="sym-750117"></a>

## FStateTreeEditorModeUILayer::OnToolkitHostingStarted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 13 · prototype

```
void FStateTreeEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0751.md#sym-750109)

<a id="sym-750118"></a>

## FStateTreeEditorModeUILayer::OnToolkitHostingFinished

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 14 · prototype

```
void FStateTreeEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0751.md#sym-750110)

<a id="sym-750119"></a>

## FStateTreeEditorModeUILayer::GetModeMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 15 · prototype

```
TSharedPtr<FWorkspaceItem> FStateTreeEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750112)

<a id="sym-750120"></a>

## FStateTreeEditorModeUILayer::SetModeMenuCategory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 17 · prototype

```
void FStateTreeEditorModeUILayer::SetModeMenuCategory(const TSharedPtr<FWorkspaceItem> & MenuCategoryIn)
```

[Разбор связанной реализации](symbols-0751.md#sym-750111)

<a id="sym-750121"></a>

## UStateTreeEditorUISubsystem::Initialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 28 · prototype

```
void UStateTreeEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0751.md#sym-750113)

<a id="sym-750122"></a>

## UStateTreeEditorUISubsystem::Deinitialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 29 · prototype

```
void UStateTreeEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0751.md#sym-750114)

<a id="sym-750123"></a>

## UStateTreeEditorUISubsystem::RegisterLayoutExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUILayer.h, строка 30 · prototype

```
void UStateTreeEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-0751.md#sym-750115)

<a id="sym-750124"></a>

## UStateTreeEditorUserSettings::SetStatesViewDisplayNodeType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.cpp, строка 7 · function

```
void UStateTreeEditorUserSettings::SetStatesViewDisplayNodeType(EStateTreeEditorUserSettingsNodeType Value)
```

AST · строки 7–14

```
9 Если (StatesViewDisplayNodeType != Value)
11   Записывает в StatesViewDisplayNodeType значение Value
12   Вызывает OnSettingsChanged.Broadcast()
```

<a id="sym-750125"></a>

## UStateTreeEditorUserSettings::SetDetailsViewDisplayCount

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.cpp, строка 16 · function

```
void UStateTreeEditorUserSettings::SetDetailsViewDisplayCount(EStateTreeEditorUserSettingsNodeType Value)
```

AST · строки 16–23

```
18 Если (DetailsViewDisplayCount != Value)
20   Записывает в DetailsViewDisplayCount значение Value
21   Вызывает OnSettingsChanged.Broadcast()
```

<a id="sym-750126"></a>

## UStateTreeEditorUserSettings::SetDisplayMigrationToRewindDebuggerWarning

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.cpp, строка 25 · function

```
void UStateTreeEditorUserSettings::SetDisplayMigrationToRewindDebuggerWarning(bool bNewValue)
```

AST · строки 25–32

```
27 Если (bDisplayMigrationToRewindDebuggerWarning != bNewValue)
29   Записывает в bDisplayMigrationToRewindDebuggerWarning значение bNewValue
30   Вызывает SaveConfig()
```

<a id="sym-750127"></a>

## UStateTreeEditorUserSettings::PostEditChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.cpp, строка 34 · function

```
void UStateTreeEditorUserSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 34–47

```
36 Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
37 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorUserSettings, StatesViewDisplayNodeType) || PropertyName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorUserSettings, StatesViewStateRowHeight) || PropertyName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorUserSettings, StatesViewNodeRowHeight) || PropertyName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorUserSettings, DetailsViewDisplayCount))
42   Вызывает OnSettingsChanged.Broadcast()
43   Вызывает SaveConfig()
46 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-750128"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EStateTreeEditorUserSettingsNodeType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-750129"></a>

## UStateTreeEditorUserSettings::UStateTreeEditorUserSettings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 30 · prototype

```
UStateTreeEditorUserSettings::UStateTreeEditorUserSettings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750130"></a>

## UStateTreeEditorUserSettings::GetStatesViewDisplayNodeType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 32 · function

```
EStateTreeEditorUserSettingsNodeType UStateTreeEditorUserSettings::GetStatesViewDisplayNodeType() const
```

AST · строки 32–35

```
34 Возвращает StatesViewDisplayNodeType
```

<a id="sym-750131"></a>

## UStateTreeEditorUserSettings::SetStatesViewDisplayNodeType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 36 · prototype

```
void UStateTreeEditorUserSettings::SetStatesViewDisplayNodeType(EStateTreeEditorUserSettingsNodeType Value)
```

[Разбор связанной реализации](symbols-0751.md#sym-750124)

<a id="sym-750132"></a>

## UStateTreeEditorUserSettings::GetDetailsViewDisplayCount

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 38 · function

```
EStateTreeEditorUserSettingsNodeType UStateTreeEditorUserSettings::GetDetailsViewDisplayCount() const
```

AST · строки 38–41

```
40 Возвращает DetailsViewDisplayCount
```

<a id="sym-750133"></a>

## UStateTreeEditorUserSettings::SetDetailsViewDisplayCount

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 42 · prototype

```
void UStateTreeEditorUserSettings::SetDetailsViewDisplayCount(EStateTreeEditorUserSettingsNodeType Value)
```

[Разбор связанной реализации](symbols-0751.md#sym-750125)

<a id="sym-750134"></a>

## UStateTreeEditorUserSettings::GetStatesViewStateRowHeight

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 44 · function

```
float UStateTreeEditorUserSettings::GetStatesViewStateRowHeight() const
```

AST · строки 44–47

```
46 Возвращает StatesViewStateRowHeight
```

<a id="sym-750135"></a>

## UStateTreeEditorUserSettings::GetStatesViewNodeRowHeight

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 49 · function

```
float UStateTreeEditorUserSettings::GetStatesViewNodeRowHeight() const
```

AST · строки 49–52

```
51 Возвращает StatesViewNodeRowHeight
```

<a id="sym-750136"></a>

## UStateTreeEditorUserSettings::GetDisplayMigrationToRewindDebuggerWarning

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 54 · function

```
bool UStateTreeEditorUserSettings::GetDisplayMigrationToRewindDebuggerWarning() const
```

AST · строки 54–57

```
56 Возвращает bDisplayMigrationToRewindDebuggerWarning
```

<a id="sym-750137"></a>

## UStateTreeEditorUserSettings::SetDisplayMigrationToRewindDebuggerWarning

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 59 · prototype

```
void UStateTreeEditorUserSettings::SetDisplayMigrationToRewindDebuggerWarning(bool bNewValue)
```

[Разбор связанной реализации](symbols-0751.md#sym-750126)

<a id="sym-750138"></a>

## UStateTreeEditorUserSettings::PostEditChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorUserSettings.h, строка 65 · prototype

```
void UStateTreeEditorUserSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0751.md#sym-750127)

<a id="sym-750139"></a>

## FStateTreeClassFilter::IsClassAllowed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeFactory.cpp, строка 34 · function

```
bool FStateTreeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 34–38

```
36 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-750140"></a>

## FStateTreeClassFilter::IsUnloadedClassAllowed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeFactory.cpp, строка 40 · function

```
bool FStateTreeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 40–44

```
42 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-750141"></a>

## UStateTreeFactory::UStateTreeFactory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeFactory.cpp, строка 51 · function

```
UStateTreeFactory::UStateTreeFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–57

```
52 Инициализирует — : Super(ObjectInitializer)
54 Записывает в bCreateNew значение true
55 Записывает в bEditAfterNew значение true
56 Записывает в SupportedClass значение UStateTree::StaticClass()
```

<a id="sym-750142"></a>

## UStateTreeFactory::ConfigureProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeFactory.cpp, строка 59 · function

```
bool UStateTreeFactory::ConfigureProperties()
```

AST · строки 59–112

```
62 Если (StateTreeSchemaClass)
64   Возвращает true
68 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
71 Объявляет — FStateTreeEditorModule& EditorModule = FModuleManager::GetModuleChecked<FStateTreeEditorModule>(TEXT("StateTreeEditorModule"));
72 Объявляет — FStateTreeNodeClassCache* ClassCache = EditorModule.GetNodeClassCache().Get();
73 Вызывает check(ClassCache)
76 Объявляет — FClassViewerInitializationOptions Options;
77 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::Type::TreeView
78 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
79 Записывает в Options.bShowNoneOption значение false
80 Записывает в Options.bExpandAllNodes значение true
82 Объявляет — TSharedPtr<FStateTreeClassFilter> Filter = MakeShareable(new FStateTreeClassFilter);
83 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
86 Объявляет — TArray<TSharedPtr<FStateTreeNodeClassData>> AvailableClasses;
87 Вызывает ClassCache->GetClasses(UStateTreeSchema::StaticClass(), AvailableClasses)
88 Перебор — for (const TSharedPtr<FStateTreeNodeClassData>& ClassData : AvailableClasses)
90   Если (FStateTreeNodeClassData* Data = ClassData.Get())
92     Если (UClass* Class = Data->GetClass())
94       Если (Class->HasMetaData("CommonSchema"))
96         Вызывает Options.ExtraPickerCommonClasses.Add(Class)
102 Записывает в Filter->DisallowedClassFlags значение CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract | CLASS_HideDropDown
103 Вызывает Filter->AllowedChildrenOfClasses.Add(UStateTreeSchema::StaticClass())
105 Объявляет — const FText TitleText = LOCTEXT("CreateStateTree", "Pick Schema for State Tree");
107 Объявляет — UClass* ChosenClass = nullptr;
108 Объявляет — const bool bResult = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UStateTreeSchema::StaticClass());
109 Записывает в StateTreeSchemaClass значение ChosenClass
111 Возвращает bResult
```

<a id="sym-750143"></a>

## UStateTreeFactory::SetSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeFactory.cpp, строка 114 · function

```
void UStateTreeFactory::SetSchemaClass(const TObjectPtr<UClass> & InSchemaClass)
```

Выполняет присваивание StateTreeSchemaClass из InSchemaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в StateTreeSchemaClass значение InSchemaClass
```

<a id="sym-750144"></a>

## UStateTreeFactory::FactoryCreateNew

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeFactory.cpp, строка 119 · function

```
UObject * UStateTreeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 119–149

```
121 Если (StateTreeSchemaClass == nullptr)
123   Возвращает nullptr
127 Объявляет — UStateTree* NewStateTree = NewObject<UStateTree>(InParent, Class, Name, Flags);
130 Объявляет — TNonNullSubclassOf<UStateTreeEditorData> EditorDataClass = FStateTreeEditorModule::GetModule().GetEditorDataClass(StateTreeSchemaClass.Get());
131 Объявляет — UStateTreeEditorData* EditorData = NewObject<UStateTreeEditorData>(NewStateTree, EditorDataClass, FName(), RF_Transactional);
132 Записывает в NewStateTree->EditorData значение EditorData
134 Записывает в EditorData->Schema значение NewObject<UStateTreeSchema>(EditorData, StateTreeSchemaClass, FName(), RF_Transactional)
135 Вызывает EditorData->AddRootState()
137 Объявляет — TNonNullSubclassOf<UStateTreeEditorSchema> EditorSchemaClass = FStateTreeEditorModule::GetModule().GetEditorSchemaClass(StateTreeSchemaClass.Get());
138 Записывает в EditorData->EditorSchema значение NewObject<UStateTreeEditorSchema>(EditorData, EditorSchemaClass, FName(), RF_Transactional)
140 Объявляет — FStateTreeCompilerLog Log;
141 Объявляет — const bool bSuccess = UStateTreeEditingSubsystem::CompileStateTree(NewStateTree, Log);
143 Если (!bSuccess)
145   Записывает в NewStateTree значение nullptr
148 Возвращает NewStateTree
```

<a id="sym-750145"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 22 · function

```
FStateTreeNodeClassData::FStateTreeNodeClassData(TNotNull<UStruct * > InStruct)
```

AST · строки 22–26

```
23 Инициализирует — : StructAssetPath(InStruct->GetStructPathName()) , CachedStruct(InStruct)
25 Пустое тело функции.
```

<a id="sym-750146"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 29 · function

```
FStateTreeNodeClassData::FStateTreeNodeClassData(const FString & InClassAssetName,const FString & InClassPackageName,const FName InStructName,UStruct * InStruct)
```

AST · строки 29–33

```
30 Инициализирует — : StructAssetPath(*InClassPackageName, InStructName) , CachedStruct(InStruct)
32 Пустое тело функции.
```

<a id="sym-750147"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 35 · function

```
FStateTreeNodeClassData::FStateTreeNodeClassData(const FTopLevelAssetPath & AssetPath)
```

AST · строки 35–38

```
36 Инициализирует — : StructAssetPath(AssetPath)
37 Пустое тело функции.
```

<a id="sym-750148"></a>

## FStateTreeNodeClassData::GetStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 42 · function

```
UStruct * FStateTreeNodeClassData::GetStruct(bool bSilent)
```

AST · строки 42–79

```
44 Объявляет — UStruct* Result = CachedStruct.Get();
46 Если (Result == nullptr && StructAssetPath.IsValid())
48   Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadPackage", "Loading Package..."), true)
50   Объявляет — UObject* Object = StaticLoadAsset(nullptr, StructAssetPath);
51   Если (Object)
53     Если (UBlueprint* BlueprintOb = Cast<UBlueprint>(Object))
55       Записывает в Result значение *BlueprintOb->GeneratedClass
57     Иначе
57       Если (UStruct* Struct = Cast<UStruct>(Object))
59         Записывает в Result значение Struct
62     Записывает в CachedStruct значение Result
64   Иначе
66     Если (!bSilent)
68       Объявляет — FMessageLog EditorErrors("EditorErrors");
69       Вызывает EditorErrors.Error(LOCTEXT("PackageLoadFail", "Package Load Failed"))
70       Вызывает EditorErrors.Info(FText::FromName(StructAssetPath.GetPackageName()))
71       Вызывает EditorErrors.Notify(LOCTEXT("PackageLoadFail", "Package Load Failed"))
75   Вызывает GWarn->EndSlowTask()
78 Возвращает Result
```

<a id="sym-750149"></a>

## FStateTreeNodeClassData::GetInstanceDataStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 81 · function

```
const UStruct * FStateTreeNodeClassData::GetInstanceDataStruct(bool bSilent)
```

AST · строки 81–97

```
83 Объявляет — const UStruct* Result = CachedInstanceDataStruct.Get();
84 Если (Result == nullptr && StructAssetPath.IsValid())
86   Если (const UScriptStruct* ScriptStruct = GetScriptStruct(bSilent))
88     Объявляет — TInstancedStruct<FStateTreeNodeBase> NodeInstance;
89     Вызывает NodeInstance.InitializeAsScriptStruct(ScriptStruct)
91     Записывает в Result значение NodeInstance.Get().GetInstanceDataType()
92     Записывает в CachedInstanceDataStruct значение Result
96 Возвращает Result
```

<a id="sym-750150"></a>

## FStateTreeNodeClassCache::FStateTreeNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 102 · function

```
FStateTreeNodeClassCache::FStateTreeNodeClassCache()
```

AST · строки 102–120

```
105 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
106 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FStateTreeNodeClassCache::InvalidateCache)
107 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddRaw(this, &FStateTreeNodeClassCache::OnAssetAdded)
108 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FStateTreeNodeClassCache::OnAssetRemoved)
111 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FStateTreeNodeClassCache::OnReloadComplete)
114 Если (GIsEditor)
116   Вызывает check(GEditor)
117   Вызывает GEditor->OnBlueprintCompiled().AddRaw(this, &FStateTreeNodeClassCache::InvalidateCache)
118   Вызывает GEditor->OnClassPackageLoadedOrUnloaded().AddRaw(this, &FStateTreeNodeClassCache::InvalidateCache)
```

<a id="sym-750151"></a>

## FStateTreeNodeClassCache::~FStateTreeNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 122 · function

```
FStateTreeNodeClassCache::~FStateTreeNodeClassCache()
```

AST · строки 122–146

```
125 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
127   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
128   Если (AssetRegistry)
130     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
131     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
132     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
136   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
139   Если (GEditor != nullptr)
142     Вызывает GEditor->OnBlueprintCompiled().RemoveAll(this)
143     Вызывает GEditor->OnClassPackageLoadedOrUnloaded().RemoveAll(this)
```

<a id="sym-750152"></a>

## FStateTreeNodeClassCache::AddRootStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 148 · function

```
void FStateTreeNodeClassCache::AddRootStruct(TNotNull<UStruct * > RootStruct)
```

AST · строки 148–161

```
150 Если (RootClasses.ContainsByPredicate([RootStruct](const FRootClassContainer& RootClass) { return RootClass.BaseStruct == RootStruct; }))
155   Завершает вызов без значения
158 Вызывает RootClasses.Emplace(RootStruct, RootClasses.Num())
160 Вызывает InvalidateCache()
```

<a id="sym-750153"></a>

## FStateTreeNodeClassCache::AddRootStruct::__anon0a9fe6d20102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 151 · function

```
FStateTreeNodeClassCache::AddRootStruct::__anon0a9fe6d20102(const FRootClassContainer& RootClass)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [RootStruct]
152 Возвращает RootClass.BaseStruct == RootStruct
```

<a id="sym-750154"></a>

## FStateTreeNodeClassCache::GetStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 163 · function

```
void FStateTreeNodeClassCache::GetStructs(TNotNull<const UStruct * > BaseStruct,TArray<TSharedPtr<FStateTreeNodeClassData>> & AvailableClasses)
```

AST · строки 163–181

```
165 Вызывает AvailableClasses.Reset()
167 Объявляет — const int32 RootClassIndex = RootClasses.IndexOfByPredicate([BaseStruct](const FRootClassContainer& RootClass) { return RootClass.BaseStruct == BaseStruct; });
171 Если (RootClassIndex != INDEX_NONE)
173   Объявляет — FRootClassContainer& RootClass = RootClasses[RootClassIndex];
174   Если (!RootClass.bUpdated)
176     Вызывает CacheClasses(RootClass)
179   Вызывает AvailableClasses.Append(RootClass.ClassData)
```

<a id="sym-750155"></a>

## FStateTreeNodeClassCache::GetStructs::__anon0a9fe6d20202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 168 · function

```
FStateTreeNodeClassCache::GetStructs::__anon0a9fe6d20202(const FRootClassContainer& RootClass)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [BaseStruct]
169 Возвращает RootClass.BaseStruct == BaseStruct
```

<a id="sym-750156"></a>

## FStateTreeNodeClassCache::OnAssetAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 183 · function

```
void FStateTreeNodeClassCache::OnAssetAdded(const FAssetData & AssetData)
```

Передаёт управление UpdateBlueprintClass с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает UpdateBlueprintClass(AssetData)
```

<a id="sym-750157"></a>

## FStateTreeNodeClassCache::OnAssetRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 188 · function

```
void FStateTreeNodeClassCache::OnAssetRemoved(const FAssetData & AssetData)
```

AST · строки 188–204

```
190 Объявляет — FString AssetClassName;
191 Объявляет — FString AssetNativeParentClassName;
192 Если (AssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, AssetClassName) && AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, AssetNativeParentClassName))
194   Если (const int32* RootClassIndex = ClassNameToRootIndex.Find(AssetNativeParentClassName))
196     Объявляет — FRootClassContainer& RootClass = RootClasses[*RootClassIndex];
197     Объявляет — const FTopLevelAssetPath StructAssetPath = FTopLevelAssetPath(AssetClassName);
198     Вызывает RootClass.ClassData.RemoveAll([&StructAssetPath](const TSharedPtr<FStateTreeNodeClassData>& ClassData) { return ClassData->GetStructPath() == StructAssetPath; })
```

<a id="sym-750158"></a>

## FStateTreeNodeClassCache::OnAssetRemoved::__anon0a9fe6d20302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 199 · function

```
FStateTreeNodeClassCache::OnAssetRemoved::__anon0a9fe6d20302(const TSharedPtr<FStateTreeNodeClassData>& ClassData)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [&StructAssetPath]
200 Возвращает ClassData->GetStructPath() == StructAssetPath
```

<a id="sym-750159"></a>

## FStateTreeNodeClassCache::InvalidateCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 206 · function

```
void FStateTreeNodeClassCache::InvalidateCache()
```

AST · строки 206–214

```
208 Перебор — for (FRootClassContainer& RootClass : RootClasses)
210   Вызывает RootClass.ClassData.Reset()
211   Записывает в RootClass.bUpdated значение false
213 Вызывает ClassNameToRootIndex.Reset()
```

<a id="sym-750160"></a>

## FStateTreeNodeClassCache::OnReloadComplete

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 216 · function

```
void FStateTreeNodeClassCache::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление InvalidateCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает InvalidateCache()
```

<a id="sym-750161"></a>

## FStateTreeNodeClassCache::UpdateBlueprintClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 221 · function

```
void FStateTreeNodeClassCache::UpdateBlueprintClass(const FAssetData & AssetData)
```

AST · строки 221–277

```
223 Объявляет — FString AssetClassName;
224 Объявляет — FString AssetNativeParentClassName;
225 Если (AssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, AssetClassName) && AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, AssetNativeParentClassName))
227   Вызывает ConstructorHelpers::StripObjectClass(AssetNativeParentClassName)
228   Если (const int32* RootClassIndex = ClassNameToRootIndex.Find(AssetNativeParentClassName))
230     Объявляет — const FTopLevelAssetPath StructAssetPath = FTopLevelAssetPath(AssetClassName);
231     Если (StructAssetPath.IsValid())
233       Объявляет — FRootClassContainer& RootClass = RootClasses[*RootClassIndex];
234       Объявляет — int32 ClassDataIndex = RootClass.ClassData.IndexOfByPredicate([&StructAssetPath](const TSharedPtr<FStateTreeNodeClassData>& ClassData) { return ClassData->GetStructPath() == StructAssetPath; });
239       Объявляет — UObject* AssetOb = AssetData.IsAssetLoaded() ? AssetData.GetAsset() : nullptr;
240       Объявляет — UBlueprint* AssetBP = AssetOb ? Cast<UBlueprint>(AssetOb) : nullptr;
241       Объявляет — UClass* AssetClass = AssetBP ? *AssetBP->GeneratedClass : AssetOb ? AssetOb->GetClass() : nullptr;
242       Если (ClassDataIndex == INDEX_NONE && AssetClass != nullptr)
245         Объявляет — const TWeakObjectPtr<UStruct> WeakAsset = AssetClass;
246         Записывает в ClassDataIndex значение RootClass.ClassData.IndexOfByPredicate([WeakAsset](const TSharedPtr<FStateTreeNodeClassData>& ClassData) { return ClassData->GetWeakStruct() == WeakAsset; })
252       Если (ClassDataIndex == INDEX_NONE)
254         Если (AssetClass)
256           Объявляет — TSharedRef<FStateTreeNodeClassData> NewData = MakeShared<FStateTreeNodeClassData>(AssetClass);
257           Вызывает RootClass.ClassData.Add(NewData)
259         Иначе
261           Объявляет — TSharedRef<FStateTreeNodeClassData> NewData = MakeShared<FStateTreeNodeClassData>(AssetData.GetSoftObjectPath().GetAssetPath());
262           Вызывает RootClass.ClassData.Add(NewData)
265       Иначе
268         Если (AssetClass)
270           Объявляет — TSharedRef<FStateTreeNodeClassData> NewData = MakeShared<FStateTreeNodeClassData>(AssetClass);
271           Записывает в RootClass.ClassData[ClassDataIndex] значение NewData
```

<a id="sym-750162"></a>

## FStateTreeNodeClassCache::UpdateBlueprintClass::__anon0a9fe6d20402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 235 · function

```
FStateTreeNodeClassCache::UpdateBlueprintClass::__anon0a9fe6d20402(const TSharedPtr<FStateTreeNodeClassData>& ClassData)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [&StructAssetPath]
236 Возвращает ClassData->GetStructPath() == StructAssetPath
```

<a id="sym-750163"></a>

## FStateTreeNodeClassCache::UpdateBlueprintClass::__anon0a9fe6d20502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 247 · function

```
FStateTreeNodeClassCache::UpdateBlueprintClass::__anon0a9fe6d20502(const TSharedPtr<FStateTreeNodeClassData>& ClassData)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [WeakAsset]
248 Возвращает ClassData->GetWeakStruct() == WeakAsset
```

<a id="sym-750164"></a>

## FStateTreeNodeClassCache::CacheClasses

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 279 · function

```
void FStateTreeNodeClassCache::CacheClasses()
```

AST · строки 279–285

```
281 Перебор — for (TEnumerateRef<FRootClassContainer> RootClass : EnumerateRange(RootClasses))
283   Вызывает CacheClasses(*RootClass)
```

<a id="sym-750165"></a>

## FStateTreeNodeClassCache::CacheClasses

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeNodeClassCache.cpp, строка 287 · function

```
void FStateTreeNodeClassCache::CacheClasses(FRootClassContainer & RootClass)
```

AST · строки 287–332

```
289 Вызывает RootClass.ClassData.Reset()
290 Записывает в RootClass.bUpdated значение true
292 Объявляет — const UStruct* BaseStruct = RootClass.BaseStruct.Get();
295 Если (const UClass* Class = Cast<UClass>(BaseStruct))
297   Цикл — for (TObjectIterator<UClass> It; It; ++It)
299     Объявляет — UClass* TestClass = *It;
300     Если (TestClass->HasAnyClassFlags(CLASS_Native) && TestClass->IsChildOf(Class))
302       Вызывает RootClass.ClassData.Add(MakeShared<FStateTreeNodeClassData>(TestClass))
303       Вызывает ClassNameToRootIndex.Add(TestClass->GetPathName(), RootClass.Index)
307 Иначе
307   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(BaseStruct))
309     Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
311       Объявляет — UScriptStruct* TestStruct = *It;
312       Если (TestStruct->IsChildOf(ScriptStruct))
314         Вызывает RootClass.ClassData.Add(MakeShared<FStateTreeNodeClassData>(TestStruct))
315         Вызывает ClassNameToRootIndex.Add(TestStruct->GetPathName(), RootClass.Index)
321 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
322 Объявляет — TArray<FAssetData> BlueprintList;
324 Объявляет — FARFilter Filter;
325 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
326 Вызывает AssetRegistryModule.Get().GetAssets(Filter, BlueprintList)
328 Перебор — for (const FAssetData& AssetData : BlueprintList)
330   Вызывает UpdateBlueprintClass(AssetData)
```

<a id="sym-750166"></a>

## FStateTreeObjectCRC32::ShouldSkipProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeObjectHash.cpp, строка 8 · function

```
bool FStateTreeObjectCRC32::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 8–19

```
10 Если (InProperty == nullptr)
12   Возвращает false
15 Объявляет — static const FName ExcludeFromHashName(TEXT("ExcludeFromHash"));
16 Объявляет — const bool bExclude = InProperty->HasMetaData(ExcludeFromHashName);
18 Возвращает FArchiveObjectCrc32::ShouldSkipProperty(InProperty) || InProperty->HasAllPropertyFlags(CPF_Transient) || bExclude
```

<a id="sym-750167"></a>

## FStateTreeObjectCRC32::ShouldSkipProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeObjectHash.h, строка 18 · prototype

```
bool FStateTreeObjectCRC32::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750166)

<a id="sym-750168"></a>

## FStateTreePropertyBindingCompiler::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 16 · function

```
bool FStateTreePropertyBindingCompiler::Init(FStateTreePropertyBindings & InPropertyBindings,FStateTreeCompilerLog & InLog)
```

AST · строки 16–28

```
18 Записывает в Log значение &InLog
19 Записывает в PropertyBindings значение &InPropertyBindings
20 Вызывает PropertyBindings->Reset()
22 Вызывает SourceStructs.Reset()
23 Вызывает CompiledReferences.Reset()
24 Вызывает CompiledDelegateDispatchers.Reset()
25 Вызывает CompiledTaskCompletionDelegateDispatchers.Reset()
27 Возвращает true
```

<a id="sym-750169"></a>

## FStateTreePropertyBindingCompiler::CompileBatch

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 30 · function

```
bool FStateTreePropertyBindingCompiler::CompileBatch(const FStateTreeBindableStructDesc & TargetStruct,TConstArrayView<FStateTreePropertyPathBinding> BatchPropertyBindings,FStateTreeIndex16 PropertyFuncsBegin,FStateTreeIndex16 PropertyFuncsEnd,int32 & OutBatchIndex)
```

AST · строки 30–146

```
32 Вызывает check(Log)
33 Вызывает check(PropertyBindings)
34 Записывает в OutBatchIndex значение INDEX_NONE
36 Вызывает StoreSourceStructs()
38 Операция — struct FSortedBinding { FStateTreePropertyPathBinding Binding; TArray<FPropertyBindingPathIndirection> TargetIndirections; }
43 Объявляет — TArray<FSortedBinding> NewBindings;
45 Перебор — for (const FStateTreePropertyPathBinding& Binding : BatchPropertyBindings)
47   Если (Binding.GetTargetPath().GetStructID() != TargetStruct.ID)
49     Переходит к следующей итерации — continue;
52   Объявляет — const FStateTreeBindableStructDesc* SourceStruct = GetSourceStructDescByID(Binding.GetSourcePath().GetStructID());
53   Если (!SourceStruct)
55     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find a binding source."))
57     Возвращает false
60   Объявляет — FString Error;
61   Объявляет — TArray<FPropertyBindingPathIndirection> SourceIndirections;
62   Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
64   Если (!Binding.GetSourcePath().ResolveIndirections(SourceStruct->Struct, SourceIndirections, &Error))
66     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Resolving path in %s: %s"), *SourceStruct->ToString(), *Error)
67     Возвращает false
70   Если (!Binding.GetTargetPath().ResolveIndirections(TargetStruct.Struct, TargetIndirections, &Error))
72     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Resolving path in %s: %s"), *TargetStruct.ToString(), *Error)
73     Возвращает false
76   Объявляет — FPropertyBindingCopyInfo DummyCopy;
77   Объявляет — FPropertyBindingPathIndirection LastSourceIndirection = !SourceIndirections.IsEmpty() ? SourceIndirections.Last() : FPropertyBindingPathIndirection(SourceStruct->Struct);
78   Объявляет — FPropertyBindingPathIndirection LastTargetIndirection = !TargetIndirections.IsEmpty() ? TargetIndirections.Last() : FPropertyBindingPathIndirection(TargetStruct.Struct);
79   Если (!PropertyBindings->ResolveBindingCopyInfo(Binding, LastSourceIndirection, LastTargetIndirection, DummyCopy))
81     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Cannot copy properties between %s and %s, properties are incompatible."), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
85     Возвращает false
88   Объявляет — FSortedBinding& NewBinding = NewBindings.AddDefaulted_GetRef();
89   Записывает в NewBinding.Binding значение FStateTreePropertyPathBinding(SourceStruct->DataHandle, Binding.GetSourcePath(), Binding.GetTargetPath(), Binding.IsOutputBinding())
90   Записывает в NewBinding.TargetIndirections значение MoveTemp(TargetIndirections)
93 Если (!NewBindings.IsEmpty())
96   Вызывает NewBindings.StableSort([](const FSortedBinding& A, const FSortedBinding& B) { const int32 MaxSegments = FMath::Min(A.TargetIndirections.Num(), B.TargetIndirections.Num()); for (int32 Index = 0; Index < MaxSegments; Index++) { // If property A is in struct before B, copy A first. if (A.TargetIndirections[Index].GetPropertyOffset() < B.TargetIndirections[Index].GetPropertyOffset()) { return true; } if (A.TargetIndirections[Index].GetPropertyOffset() > B.TargetIndirections[Index].GetPropertyOffset()) { return false; } // If A and B points to the same property, choose the one that points to an earlier array item. // Note: this assumes that INDEX_NONE = -1, which means that binding directly to an array comes before an array access, // and non-array access will compare equal (both INDEX_NONE). if (A.TargetIndirections[Index].GetArrayIndex() < B.TargetIndirections[Index].GetArrayIndex()) { return true; } if (A.TargetIndirections[Index].GetArrayIndex() > B.TargetIndirections[Index].GetArrayIndex()) { return false; } } // We get here if the common path is the same, shorter path wins. return A.TargetIndirections.Num() <= B.TargetIndirections.Num(); })
129   Объявляет — const int32 BindingsBegin = PropertyBindings->PropertyPathBindings.Num();
130   Перебор — for (const FSortedBinding& NewBinding : NewBindings)
132     Вызывает PropertyBindings->PropertyPathBindings.Add(NewBinding.Binding)
134   Объявляет — const int32 BindingsEnd = PropertyBindings->PropertyPathBindings.Num();
136   Объявляет — FPropertyBindingCopyInfoBatch& Batch = PropertyBindings->AddCopyBatch();
137   Записывает в Batch.TargetStruct значение TInstancedStruct<FStateTreeBindableStructDesc>::Make(TargetStruct)
138   Записывает в Batch.BindingsBegin значение FPropertyBindingIndex16(BindingsBegin)
139   Записывает в Batch.BindingsEnd значение FPropertyBindingIndex16(BindingsEnd)
140   Записывает в Batch.PropertyFunctionsBegin значение PropertyFuncsBegin
141   Записывает в Batch.PropertyFunctionsEnd значение PropertyFuncsEnd
142   Записывает в OutBatchIndex значение PropertyBindings->GetNumCopyBatches() - 1
145 Возвращает true
```

<a id="sym-750170"></a>

## FStateTreePropertyBindingCompiler::CompileBatch::__anon4c58073d0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 97 · function

```
FStateTreePropertyBindingCompiler::CompileBatch::__anon4c58073d0102(const FSortedBinding& A, const FSortedBinding& B)
```

Лямбда AST · строки 97–126

```
96 Захват лямбды — []
98 Объявляет — const int32 MaxSegments = FMath::Min(A.TargetIndirections.Num(), B.TargetIndirections.Num());
99 Цикл — for (int32 Index = 0; Index < MaxSegments; Index++)
102   Если (A.TargetIndirections[Index].GetPropertyOffset() < B.TargetIndirections[Index].GetPropertyOffset())
104     Возвращает true
106   Если (A.TargetIndirections[Index].GetPropertyOffset() > B.TargetIndirections[Index].GetPropertyOffset())
108     Возвращает false
114   Если (A.TargetIndirections[Index].GetArrayIndex() < B.TargetIndirections[Index].GetArrayIndex())
116     Возвращает true
118   Если (A.TargetIndirections[Index].GetArrayIndex() > B.TargetIndirections[Index].GetArrayIndex())
120     Возвращает false
125 Возвращает A.TargetIndirections.Num() <= B.TargetIndirections.Num()
```

<a id="sym-750171"></a>

## FStateTreePropertyBindingCompiler::CompileDelegateDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 148 · function

```
bool FStateTreePropertyBindingCompiler::CompileDelegateDispatchers(const FStateTreeBindableStructDesc & SourceStruct,TConstArrayView<FStateTreeEditorDelegateDispatcherCompiledBinding> PreviousCompiledDistpatchers,TConstArrayView<FStateTreePropertyPathBinding> DelegateDispatcherBindings,FStateTreeDataView InstanceDataView)
```

AST · строки 148–236

```
154 Вызывает check(Log)
155 Вызывает check(PropertyBindings)
157 Вызывает StoreSourceStructs()
159 Объявляет — bool bSuccess = true;
160 Перебор — for (const FStateTreePropertyPathBinding& Binding : DelegateDispatcherBindings)
162   Если (Binding.GetSourcePath().GetStructID() != SourceStruct.ID)
164     Переходит к следующей итерации — continue;
168   Объявляет — const FStateTreeBindableStructDesc* DispatcherStruct = GetSourceStructDescByID(Binding.GetSourcePath().GetStructID());
169   Если (!DispatcherStruct)
171     Вызывает Log->Reportf(EMessageSeverity::Error, SourceStruct, TEXT("Could not find a binding source."))
172     Записывает в bSuccess значение false
173     Переходит к следующей итерации — continue;
176   Объявляет — auto FindBySourcePathPredicate = [&Binding](const FStateTreeEditorDelegateDispatcherCompiledBinding& Other) { return Other.DispatcherPath == Binding.GetSourcePath(); };
181   Если (!CompiledDelegateDispatchers.ContainsByPredicate(FindBySourcePathPredicate))
183     Объявляет — FString Error;
184     Объявляет — TArray<FPropertyBindingPathIndirection> DispatcherIndirections;
185     Если (!Binding.GetSourcePath().ResolveIndirectionsWithValue(InstanceDataView, DispatcherIndirections, &Error))
187       Вызывает Log->Reportf(EMessageSeverity::Error, SourceStruct, TEXT("Resolving path in %s: %s"), *DispatcherStruct->ToString(), *Error)
188       Записывает в bSuccess значение false
189       Переходит к следующей итерации — continue;
192     Объявляет — const FPropertyBindingPathIndirection& DispatcherLeafIndirection = DispatcherIndirections.Last();
193     Объявляет — const FStructProperty* LeafAsStructProperty = CastField<FStructProperty>(DispatcherLeafIndirection.GetProperty());
194     Если (LeafAsStructProperty == nullptr || LeafAsStructProperty->Struct != FStateTreeDelegateDispatcher::StaticStruct())
196       Вызывает Log->Reportf(EMessageSeverity::Error, SourceStruct, TEXT("The source is not a valid delegate dispatcher."))
197       Записывает в bSuccess значение false
198       Переходит к следующей итерации — continue;
201     Если (DispatcherLeafIndirection.GetContainerAddress() == nullptr)
203       Вызывает Log->Reportf(EMessageSeverity::Error, SourceStruct, TEXT("The dispatcher can't be initialized."))
204       Записывает в bSuccess значение false
205       Переходит к следующей итерации — continue;
208     Объявляет — FStateTreeDelegateDispatcher* Dispatcher = reinterpret_cast<FStateTreeDelegateDispatcher*>(DispatcherLeafIndirection.GetMutablePropertyAddress());
209     Если (Dispatcher == nullptr)
211       Вызывает Log->Reportf(EMessageSeverity::Error, SourceStruct, TEXT("The dispatcher can't be initialized."))
212       Записывает в bSuccess значение false
213       Переходит к следующей итерации — continue;
216     Если (const FStateTreeEditorDelegateDispatcherCompiledBinding* PreviousCompiled = PreviousCompiledDistpatchers.FindByPredicate(FindBySourcePathPredicate))
219       Записывает в *Dispatcher значение PreviousCompiled->ID
221     Иначе
223       Записывает в Dispatcher->ID значение FGuid::NewGuid()
226     Объявляет — const bool bFoundID = CompiledDelegateDispatchers.ContainsByPredicate([ID = Dispatcher->ID](const FStateTreeEditorDelegateDispatcherCompiledBinding& Other) { return Other.ID.ID == ID; });
230     Вызывает ensureMsgf(!bFoundID, TEXT("The ID is already used by another delegate dispatcher."))
231     Вызывает CompiledDelegateDispatchers.Add({ Binding.GetSourcePath(), *Dispatcher })
235 Возвращает bSuccess
```

<a id="sym-750172"></a>

## FStateTreePropertyBindingCompiler::CompileDelegateDispatchers::__anon4c58073d0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 177 · function

```
FStateTreePropertyBindingCompiler::CompileDelegateDispatchers::__anon4c58073d0202(const FStateTreeEditorDelegateDispatcherCompiledBinding& Other)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [&Binding]
178 Возвращает Other.DispatcherPath == Binding.GetSourcePath()
```

<a id="sym-750173"></a>

## FStateTreePropertyBindingCompiler::CompileDelegateDispatchers::__anon4c58073d0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 227 · function

```
FStateTreePropertyBindingCompiler::CompileDelegateDispatchers::__anon4c58073d0302(const FStateTreeEditorDelegateDispatcherCompiledBinding& Other)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [ID = Dispatcher->ID]
228 Возвращает Other.ID.ID == ID
```

<a id="sym-750174"></a>

## FStateTreePropertyBindingCompiler::CompileTaskCompletionDelegateDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 238 · function

```
bool FStateTreePropertyBindingCompiler::CompileTaskCompletionDelegateDispatchers(const FStateTreeBindableStructDesc & SourceStruct,TConstArrayView<FStateTreePropertyPathBinding> Bindings)
```

AST · строки 238–284

```
240 Вызывает check(Log)
241 Вызывает check(PropertyBindings)
243 Вызывает StoreSourceStructs()
245 Объявляет — bool bSuccess = true;
246 Перебор — for (const FStateTreePropertyPathBinding& Binding : Bindings)
248   Если (Binding.GetSourcePath().GetStructID() != SourceStruct.ID)
250     Переходит к следующей итерации — continue;
253   Если (Binding.IsTaskCompletionBinding())
256     Объявляет — const FStateTreeBindableStructDesc* DispatcherStruct = GetSourceStructDescByID(Binding.GetSourcePath().GetStructID());
257     Если (!DispatcherStruct)
259       Вызывает Log->Reportf(EMessageSeverity::Error, SourceStruct, TEXT("Could not find a binding source."))
260       Записывает в bSuccess значение false
261       Переходит к следующей итерации — continue;
264     Если (Binding.GetSourcePath().GetSegments().Num() != 0)
266       Вызывает Log->Reportf(EMessageSeverity::Error, *DispatcherStruct, TEXT("Task completion delegate listener source path should have no segment pointing to the task."))
267       Записывает в bSuccess значение false
268       Переходит к следующей итерации — continue;
272     Объявляет — const FGuid TaskNodeID = Binding.GetSourcePath().GetStructID();
273     Объявляет — const UE::StateTree::ETaskCompletionCondition Condition = Binding.GetCompletionBinding().GetValue();
274     Если (!GetTaskCompletionDispatcher(TaskNodeID, Condition).IsValid())
276       Объявляет — FStateTreeDelegateDispatcher Dispatcher;
277       Записывает в Dispatcher.ID значение FGuid::Combine(TaskNodeID, FGuid::NewDeterministicGuid(*UEnum::GetValueAsString(Condition)))
278       Вызывает CompiledTaskCompletionDelegateDispatchers.Emplace(TaskNodeID, Dispatcher, Condition)
283 Возвращает bSuccess
```

<a id="sym-750175"></a>

## FStateTreePropertyBindingCompiler::CompileDelegateListeners

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 286 · function

```
bool FStateTreePropertyBindingCompiler::CompileDelegateListeners(const FStateTreeBindableStructDesc & TargetStruct,TConstArrayView<FStateTreePropertyPathBinding> DelegateSourceBindings,FStateTreeDataView InstanceDataView)
```

AST · строки 286–364

```
291 Вызывает check(Log)
292 Вызывает check(PropertyBindings)
294 Вызывает StoreSourceStructs()
296 Объявляет — bool bSuccess = true;
298 Перебор — for (const FStateTreePropertyPathBinding& Binding : DelegateSourceBindings)
300   Если (Binding.GetTargetPath().GetStructID() != TargetStruct.ID)
302     Переходит к следующей итерации — continue;
306   Объявляет — const FStateTreeBindableStructDesc* DispatcherStruct = GetSourceStructDescByID(Binding.GetSourcePath().GetStructID());
307   Если (!DispatcherStruct)
309     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find a binding source."))
310     Записывает в bSuccess значение false
311     Переходит к следующей итерации — continue;
314   Объявляет — FString Error;
315   Объявляет — TArray<FPropertyBindingPathIndirection> ListenerIndirections;
316   Если (!Binding.GetTargetPath().ResolveIndirectionsWithValue(InstanceDataView, ListenerIndirections, &Error))
318     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Resolving path in %s: %s"), *TargetStruct.ToString(), *Error)
319     Записывает в bSuccess значение false
320     Переходит к следующей итерации — continue;
323   Объявляет — FStateTreeDelegateDispatcher Dispatcher;
324   Если (Binding.IsTaskCompletionBinding())
326     Объявляет — const FGuid TaskNodeID = Binding.GetSourcePath().GetStructID();
327     Объявляет — const UE::StateTree::ETaskCompletionCondition Condition = Binding.GetCompletionBinding().GetValue();
328     Записывает в Dispatcher значение GetTaskCompletionDispatcher(TaskNodeID, Condition)
330     Если (!Dispatcher.IsValid())
332       Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Delegate Listener %s is bound to an unknown task %s"), *TargetStruct.ToString(), *DispatcherStruct->ToString())
333       Записывает в bSuccess значение false
334       Переходит к следующей итерации — continue;
337   Иначе
339     Записывает в Dispatcher значение GetDispatcherFromPath(Binding.GetSourcePath())
340     Если (!Dispatcher.IsValid())
342       Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Delegate Listener %s is bound to an unknown dispatcher %s"), *TargetStruct.ToString(), *DispatcherStruct->ToString())
343       Записывает в bSuccess значение false
344       Переходит к следующей итерации — continue;
348   Объявляет — FPropertyBindingPathIndirection& ListenerLeafIndirection = ListenerIndirections.Last();
349   Объявляет — const FStructProperty* LeafAsStructProperty = CastField<FStructProperty>(ListenerLeafIndirection.GetProperty());
350   Вызывает check(LeafAsStructProperty && LeafAsStructProperty->Struct == FStateTreeDelegateListener::StaticStruct())
351   Если (LeafAsStructProperty == nullptr || LeafAsStructProperty->Struct != FStateTreeDelegateListener::StaticStruct())
353     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("The target is not a valid delegate listener."))
354     Записывает в bSuccess значение false
355     Переходит к следующей итерации — continue;
358   Объявляет — FStateTreeDelegateListener* Listener = reinterpret_cast<FStateTreeDelegateListener*>(ListenerLeafIndirection.GetMutablePropertyAddress());
359   Записывает в Listener->Dispatcher значение Dispatcher
360   Записывает в Listener->ID значение ++ListenersNum
363 Возвращает bSuccess
```

<a id="sym-750176"></a>

## FStateTreePropertyBindingCompiler::CompileReferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 366 · function

```
bool FStateTreePropertyBindingCompiler::CompileReferences(const FStateTreeBindableStructDesc & TargetStruct,TConstArrayView<FStateTreePropertyPathBinding> PropertyReferenceBindings,FStateTreeDataView InstanceDataView,const TMap<FGuid,const FStateTreeDataView> & IDToStructValue)
```

AST · строки 366–498

```
368 Перебор — for (const FStateTreePropertyPathBinding& Binding : PropertyReferenceBindings)
370   Если (Binding.GetTargetPath().GetStructID() != TargetStruct.ID)
372     Переходит к следующей итерации — continue;
376   Объявляет — const FStateTreeBindableStructDesc* SourceStruct = GetSourceStructDescByID(Binding.GetSourcePath().GetStructID());
377   Если (!SourceStruct)
379     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find a binding source."))
381     Возвращает false
384   Объявляет — const FStateTreeDataView* SourceDataView = IDToStructValue.Find(Binding.GetSourcePath().GetStructID());
385   Если (!SourceDataView)
387     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find a binding source data view."))
389     Возвращает false
392   Объявляет — FString Error;
393   Объявляет — TArray<FPropertyBindingPathIndirection> SourceIndirections;
394   Если (!Binding.GetSourcePath().ResolveIndirectionsWithValue(*SourceDataView, SourceIndirections, &Error))
396     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Resolving path in %s: %s"), *SourceStruct->ToString(), *Error)
397     Возвращает false
400   Если (!UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(SourceIndirections, *SourceStruct))
402     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("%s cannot reference non-output or property function output %s "), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()))
406     Возвращает false
409   Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
410   Если (!Binding.GetTargetPath().ResolveIndirectionsWithValue(InstanceDataView, TargetIndirections, &Error))
412     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Resolving path in %s: %s"), *TargetStruct.ToString(), *Error)
413     Возвращает false
416   Объявляет — FPropertyBindingPathIndirection& TargetLeafIndirection = TargetIndirections.Last();
417   Объявляет — FStateTreePropertyRef* PropertyRef = static_cast<FStateTreePropertyRef*>(const_cast<void*>(TargetLeafIndirection.GetPropertyAddress()));
418   Вызывает check(PropertyRef)
420   Объявляет — FPropertyBindingPathIndirection& SourceLeafIndirection = SourceIndirections.Last();
421   Если (!UE::StateTree::PropertyRefHelpers::IsPropertyRefCompatibleWithProperty(*TargetLeafIndirection.GetProperty(), *SourceLeafIndirection.GetProperty(), PropertyRef, SourceLeafIndirection.GetPropertyAddress()))
423     Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("%s cannot reference %s, types are incompatible."), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()))
427     Возвращает false
430   Объявляет — FStateTreeIndex16 ReferenceIndex;
434   Объявляет — int32 IndexOfAlreadyExisting = PropertyBindings->PropertyReferencePaths.IndexOfByPredicate([&Binding](const FStateTreePropertyRefPath& RefPath) { return RefPath.GetSourcePath() == Binding.GetSourcePath(); });
439   Если (IndexOfAlreadyExisting != INDEX_NONE)
441     Записывает в ReferenceIndex значение FStateTreeIndex16(IndexOfAlreadyExisting)
445   Если (!ReferenceIndex.IsValid() && UE::StateTree::PropertyRefHelpers::IsPropertyRef(*SourceIndirections.Last().GetProperty()))
447     Если (SourceStruct->DataHandle.GetSource() == EStateTreeDataSourceType::ExternalGlobalParameterData)
449       Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("ExternalGlobalParameter doesn't support chained Property Reference from %s to %s."), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
454       Возвращает false
458     Если (SourceStruct->DataHandle.GetSource() != EStateTreeDataSourceType::GlobalParameterData && SourceStruct->DataHandle.GetSource() != EStateTreeDataSourceType::SubtreeParameterData)
461       Объявляет — const FCompiledReference* ReferencedReference = CompiledReferences.FindByPredicate([&Binding](const FCompiledReference& CompiledReference) { return CompiledReference.Path == Binding.GetSourcePath(); });
466       Если (ReferencedReference)
468         Записывает в ReferenceIndex значение ReferencedReference->Index
470       Иначе
472         Если (!UE::StateTree::PropertyHelpers::HasOptionalMetadata(*TargetLeafIndirection.GetProperty()))
474           Вызывает Log->Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Referenced %s is not bound"), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()))
475           Возвращает false
478         Возвращает true
483   Если (!ReferenceIndex.IsValid())
485     Записывает в ReferenceIndex значение FStateTreeIndex16(PropertyBindings->PropertyReferencePaths.Num())
486     Вызывает PropertyBindings->PropertyReferencePaths.Emplace(SourceStruct->DataHandle, Binding.GetSourcePath())
490   Записывает в PropertyRef->RefAccessIndex значение ReferenceIndex
492   Объявляет — FCompiledReference& CompiledReference = CompiledReferences.AddDefaulted_GetRef();
493   Записывает в CompiledReference.Path значение Binding.GetTargetPath()
494   Записывает в CompiledReference.Index значение ReferenceIndex
497 Возвращает true
```

<a id="sym-750177"></a>

## FStateTreePropertyBindingCompiler::CompileReferences::__anon4c58073d0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 435 · function

```
FStateTreePropertyBindingCompiler::CompileReferences::__anon4c58073d0402(const FStateTreePropertyRefPath& RefPath)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [&Binding]
436 Возвращает RefPath.GetSourcePath() == Binding.GetSourcePath()
```

<a id="sym-750178"></a>

## FStateTreePropertyBindingCompiler::CompileReferences::__anon4c58073d0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 462 · function

```
FStateTreePropertyBindingCompiler::CompileReferences::__anon4c58073d0502(const FCompiledReference& CompiledReference)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [&Binding]
463 Возвращает CompiledReference.Path == Binding.GetSourcePath()
```

<a id="sym-750179"></a>

## FStateTreePropertyBindingCompiler::Finalize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 500 · function

```
void FStateTreePropertyBindingCompiler::Finalize()
```

Передаёт управление StoreSourceStructs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает StoreSourceStructs()
```

<a id="sym-750180"></a>

## FStateTreePropertyBindingCompiler::AddSourceStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 505 · function

```
int32 FStateTreePropertyBindingCompiler::AddSourceStruct(const FStateTreeBindableStructDesc & SourceStruct)
```

AST с фрагментами · строки 505–521

```
507 Объявляет — const FStateTreeBindableStructDesc* ExistingStruct = SourceStructs.FindByPredicate([&SourceStruct](const FStateTreeBindableStructDesc& Struct) { return (Struct.ID == SourceStruct.ID); });
508 Если (ExistingStruct)
510   Вызывает UE_LOGF(LogStateTree, Error, "%ls already exists as %ls using ID '%ls'", *SourceStruct.ToString(), *ExistingStruct->ToString(), *ExistingStruct->ID.ToString())
514 Если (SourceStruct.Struct && !SourceStruct.Struct->IsChildOf<FStateTreeNodeBase>())
516   Вызывает UE_CLOGF(!SourceStruct.DataHandle.IsValid(), LogStateTree, Error, "%ls does not have a valid data handle.", *SourceStruct.ToString())
519 Вызывает SourceStructs.Add(SourceStruct)
520 Возвращает SourceStructs.Num() - 1
```

<a id="sym-750181"></a>

## FStateTreePropertyBindingCompiler::AddSourceStruct::__anon4c58073d0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 507 · function

```
FStateTreePropertyBindingCompiler::AddSourceStruct::__anon4c58073d0602(const FStateTreeBindableStructDesc& Struct)
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [&SourceStruct]
507 Возвращает (Struct.ID == SourceStruct.ID)
```

<a id="sym-750182"></a>

## FStateTreePropertyBindingCompiler::GetDispatcherFromPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 523 · function

```
FStateTreeDelegateDispatcher FStateTreePropertyBindingCompiler::GetDispatcherFromPath(const FPropertyBindingPath & PathToDispatcher) const
```

AST · строки 523–536

```
525 Объявляет — const FStateTreeEditorDelegateDispatcherCompiledBinding* FoundDispatcher = CompiledDelegateDispatchers.FindByPredicate( [&PathToDispatcher](const FStateTreeEditorDelegateDispatcherCompiledBinding& Dispatcher) { return PathToDispatcher == Dispatcher.DispatcherPath; });
530 Если (FoundDispatcher)
532   Возвращает FoundDispatcher->ID
535 Возвращает FStateTreeDelegateDispatcher()
```

<a id="sym-750183"></a>

## FStateTreePropertyBindingCompiler::GetDispatcherFromPath::__anon4c58073d0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 527 · function

```
FStateTreePropertyBindingCompiler::GetDispatcherFromPath::__anon4c58073d0702(const FStateTreeEditorDelegateDispatcherCompiledBinding& Dispatcher)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [&PathToDispatcher]
528 Возвращает PathToDispatcher == Dispatcher.DispatcherPath
```

<a id="sym-750184"></a>

## FStateTreePropertyBindingCompiler::GetTaskCompletionDispatcher

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 538 · function

```
FStateTreeDelegateDispatcher FStateTreePropertyBindingCompiler::GetTaskCompletionDispatcher(FGuid TaskNodeID,UE::StateTree::ETaskCompletionCondition Condition) const
```

AST · строки 538–547

```
540 Объявляет — const FTaskCompletionDispatcher* FoundDispatcher = CompiledTaskCompletionDelegateDispatchers.FindByPredicate([TaskNodeID, Condition](const FTaskCompletionDispatcher& Other) { return Other.TaskNodeID == TaskNodeID && Other.Condition == Condition; });
546 Возвращает FoundDispatcher ? FoundDispatcher->Dispatcher : FStateTreeDelegateDispatcher()
```

<a id="sym-750185"></a>

## FStateTreePropertyBindingCompiler::GetTaskCompletionDispatcher::__anon4c58073d0802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 541 · function

```
FStateTreePropertyBindingCompiler::GetTaskCompletionDispatcher::__anon4c58073d0802(const FTaskCompletionDispatcher& Other)
```

Лямбда AST · строки 541–544

```
540 Захват лямбды — [TaskNodeID, Condition]
542 Возвращает Other.TaskNodeID == TaskNodeID && Other.Condition == Condition
```

<a id="sym-750186"></a>

## FStateTreePropertyBindingCompiler::GetDispatcherFromBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 549 · function

```
FStateTreeDelegateDispatcher FStateTreePropertyBindingCompiler::GetDispatcherFromBinding(const FStateTreePropertyPathBinding & Binding) const
```

AST · строки 549–559

```
551 Если (Binding.IsTaskCompletionBinding())
553   Возвращает GetTaskCompletionDispatcher(Binding.GetSourcePath().GetStructID(), Binding.GetCompletionBinding().GetValue())
555 Иначе
557   Возвращает GetDispatcherFromPath(Binding.GetSourcePath())
```

<a id="sym-750187"></a>

## FStateTreePropertyBindingCompiler::GetCompiledDelegateDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 561 · function

```
TConstArrayView<FStateTreeEditorDelegateDispatcherCompiledBinding> FStateTreePropertyBindingCompiler::GetCompiledDelegateDispatchers() const
```

AST · строки 561–564

```
563 Возвращает CompiledDelegateDispatchers
```

<a id="sym-750188"></a>

## FStateTreePropertyBindingCompiler::GetCompiledTaskCompletionDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 566 · function

```
TConstArrayView<FStateTreePropertyBindingCompiler::FTaskCompletionDispatcher> FStateTreePropertyBindingCompiler::GetCompiledTaskCompletionDispatchers() const
```

AST · строки 566–569

```
568 Возвращает CompiledTaskCompletionDelegateDispatchers
```

<a id="sym-750189"></a>

## FStateTreePropertyBindingCompiler::StoreSourceStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyBindingCompiler.cpp, строка 571 · function

```
void FStateTreePropertyBindingCompiler::StoreSourceStructs()
```

AST · строки 571–588

```
574 Вызывает check(PropertyBindings->SourceStructs.Num() <= SourceStructs.Num())
575 Цикл — for (int32 i = 0; i < PropertyBindings->SourceStructs.Num(); i++)
577   Вызывает check(PropertyBindings->SourceStructs[i] == SourceStructs[i])
581 Если (SourceStructs.Num() > PropertyBindings->SourceStructs.Num())
583   Цикл — for (int32 i = PropertyBindings->SourceStructs.Num(); i < SourceStructs.Num(); i++)
585     Вызывает PropertyBindings->SourceStructs.Add(SourceStructs[i])
```

<a id="sym-750190"></a>

## UE::StateTree::PropertyHelpers::Internal::DispatchPostEditToEditorNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 18 · function

```
void UE::StateTree::PropertyHelpers::Internal::DispatchPostEditToEditorNode(FPropertyChangedChainEvent & InPropertyChangedEvent,const TDoubleLinkedList<FProperty * >::TDoubleLinkedListNode * InEditorNodeInChain,FStateTreeEditorNode & InEditorNode)
```

AST · строки 18–80

```
20 Если (FStateTreeNodeBase* StateTreeNode = InEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
23   Если (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* EditorNodeMemberPropNode = InEditorNodeInChain->GetNextNode())
26     Если (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ActiveMemberPropNode = EditorNodeMemberPropNode->GetNextNode())
29       Объявляет — const FProperty* EditorNodeChildMember = EditorNodeMemberPropNode->GetValue();
30       Вызывает check(EditorNodeChildMember)
33       Объявляет — FEditPropertyChain PropertyChainCopy;
34       Цикл — for (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* Node = InPropertyChangedEvent.PropertyChain.GetHead(); Node; Node = Node->GetNextNode())
36         Вызывает PropertyChainCopy.AddTail(Node->GetValue())
38       Объявляет — FPropertyChangedChainEvent PropertyChangedEvent(PropertyChainCopy, InPropertyChangedEvent);
40       Вызывает PropertyChangedEvent.SetActiveMemberProperty(ActiveMemberPropNode->GetValue())
41       Вызывает PropertyChangedEvent.PropertyChain.SetActiveMemberPropertyNode(PropertyChangedEvent.MemberProperty)
44       Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ActivePropNode = ActiveMemberPropNode;
45       Цикл с условием — while (ActivePropNode->GetNextNode())
47         Если (CastField<FObjectProperty>(ActivePropNode->GetValue()))
49           Выходит из ближайшего цикла или switch — break;
51         Записывает в ActivePropNode значение ActivePropNode->GetNextNode()
54       Записывает в PropertyChangedEvent.Property значение ActivePropNode->GetValue()
55       Вызывает PropertyChangedEvent.PropertyChain.SetActivePropertyNode(PropertyChangedEvent.Property)
57       Если (EditorNodeChildMember->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Node))
59         Вызывает StateTreeNode->PostEditNodeChangeChainProperty(PropertyChangedEvent, InEditorNode.GetInstance())
61       Иначе
61         Если (EditorNodeChildMember->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Instance) || EditorNodeChildMember->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, InstanceObject))
64           Если (InEditorNode.GetInstance().IsValid())
66             Вызывает StateTreeNode->PostEditInstanceDataChangeChainProperty(PropertyChangedEvent, InEditorNode.GetInstance())
69         Иначе
69           Если (EditorNodeChildMember->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExecutionRuntimeData) || EditorNodeChildMember->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExecutionRuntimeDataObject))
72             Если (InEditorNode.GetExecutionRuntimeData().IsValid())
74               Вызывает StateTreeNode->PostEditInstanceDataChangeChainProperty(PropertyChangedEvent, InEditorNode.GetExecutionRuntimeData())
```

<a id="sym-750191"></a>

## UE::StateTree::PropertyHelpers::DispatchPostEditToNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 84 · function

```
void UE::StateTree::PropertyHelpers::DispatchPostEditToNodes(UObject & Owner,FPropertyChangedChainEvent & InPropertyChangedEvent,UStateTreeEditorData & EditorData)
```

AST · строки 84–236

```
88 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* CurrentPropNode = InPropertyChangedEvent.PropertyChain.GetHead();
89 Объявляет — const FProperty* HeadProperty = CurrentPropNode->GetValue();
90 Вызывает check(HeadProperty)
91 Если (HeadProperty->GetOwnerClass() != Owner.GetClass())
93   Завершает вызов без значения
96 Объявляет — FStateTreeEditorNode* LastEditorNode = nullptr;
97 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* LastEditorNodeInChain = nullptr;
99 Объявляет — uint8* CurrentAddress = reinterpret_cast<uint8*>(&Owner);
100 Объявляет — FPropertyBindingPath TargetPath;
101 Цикл с условием — while (CurrentPropNode)
103   Объявляет — const FProperty* CurrentProperty = CurrentPropNode->GetValue();
104   Вызывает check(CurrentProperty)
105   Записывает в CurrentAddress значение CurrentAddress + CurrentProperty->GetOffset_ForInternal()
107   Цикл с условием — while (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentProperty))
109     Объявляет — FScriptArrayHelper Helper(ArrayProperty, CurrentAddress);
110     Объявляет — const int32 Index = InPropertyChangedEvent.GetArrayIndex(ArrayProperty->GetName());
111     Если (!Helper.IsValidIndex(Index))
116       Выходит из ближайшего цикла или switch — break;
119     Если (TargetPath.GetStructID().IsValid())
123       Вызывает TargetPath.AddPathSegment(ArrayProperty->GetFName(), Index)
127     Записывает в CurrentAddress значение Helper.GetRawPtr(Index)
128     Записывает в CurrentProperty значение ArrayProperty->Inner
131   Объявляет — FPropertyBindingPathSegment PathSegment(CurrentProperty->GetFName());
132   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(CurrentProperty))
134     Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
136       Объявляет — FInstancedStruct& InstancedStruct = *reinterpret_cast<FInstancedStruct*>(CurrentAddress);
137       Записывает в CurrentAddress значение InstancedStruct.GetMutableMemory()
139       Вызывает PathSegment.SetInstanceStruct(InstancedStruct.GetScriptStruct())
141     Иначе
141       Если (StructProperty->Struct == FStateTreeEditorNode::StaticStruct())
143         Если (TargetPath.GetStructID().IsValid())
145           Объявляет — FPropertyBindingBinding* FoundBinding = EditorData.GetPropertyEditorBindings()->GetMutableBindings().FindByPredicate([&TargetPath](const FPropertyBindingBinding& Binding) { return TargetPath == Binding.GetTargetPath(); });
150           Если (!ensure(FoundBinding && FoundBinding->GetPropertyFunctionNode().IsValid()))
152             Завершает вызов без значения
155           Записывает в CurrentAddress значение FoundBinding->GetMutablePropertyFunctionNode().GetMemory()
156           Вызывает TargetPath.Reset()
159         Записывает в LastEditorNode значение reinterpret_cast<FStateTreeEditorNode*>(CurrentAddress)
160         Записывает в LastEditorNodeInChain значение CurrentPropNode
161         Вызывает TargetPath.SetStructID(LastEditorNode->ID)
163         Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
164         Если (CurrentPropNode)
166           Объявляет — const FName EditorNodeChildMemberName = CurrentPropNode->GetValue()->GetFName();
167           Если (EditorNodeChildMemberName == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Instance) || EditorNodeChildMemberName == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, InstanceObject))
170             Записывает в CurrentAddress значение static_cast<uint8*>(LastEditorNode->GetInstance().GetMutableMemory())
171             Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
172             Переходит к следующей итерации — continue;
174           Если (EditorNodeChildMemberName == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExecutionRuntimeData) || EditorNodeChildMemberName == GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, ExecutionRuntimeDataObject))
177             Записывает в CurrentAddress значение static_cast<uint8*>(LastEditorNode->GetExecutionRuntimeData().GetMutableMemory())
178             Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
179             Переходит к следующей итерации — continue;
183         Выходит из ближайшего цикла или switch — break;
185       Иначе
185         Если (StructProperty->Struct == FStateTreeStateParameters::StaticStruct())
187           Объявляет — FStateTreeStateParameters& StateParameters = *reinterpret_cast<FStateTreeStateParameters*>(CurrentAddress);
188           Вызывает check(!TargetPath.GetStructID().IsValid())
189           Вызывает TargetPath.SetStructID(StateParameters.ID)
191           Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
192           Если (CurrentPropNode && CurrentPropNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeStateParameters, Parameters))
194             Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
195             Если (CurrentPropNode && CurrentPropNode->GetValue()->GetFName() == TEXT("Value"))
197               Записывает в CurrentAddress значение StateParameters.Parameters.GetMutableValue().GetMemory()
198               Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
199               Переходит к следующей итерации — continue;
203           Завершает вызов без значения
206   Иначе
206     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(CurrentProperty))
208       Если (!TargetPath.GetStructID().IsValid())
210         Завершает вызов без значения
213       Если (UObject* Object = *reinterpret_cast<UObject**>(CurrentAddress))
215         Записывает в CurrentAddress значение reinterpret_cast<uint8*>(Object)
216         Вызывает PathSegment.SetInstanceStruct(Object->GetClass(), EPropertyBindingPropertyAccessType::ObjectInstance)
218       Иначе
220         Выходит из ближайшего цикла или switch — break;
224   Если (TargetPath.GetStructID().IsValid())
226     Вызывает TargetPath.AddPathSegment(PathSegment)
229   Записывает в CurrentPropNode значение CurrentPropNode->GetNextNode()
232 Если (LastEditorNode && LastEditorNodeInChain)
234   Вызывает Internal::DispatchPostEditToEditorNode(InPropertyChangedEvent, LastEditorNodeInChain, *LastEditorNode)
```

<a id="sym-750192"></a>

## UE::StateTree::PropertyHelpers::DispatchPostEditToNodes::__anondca6499a0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 146 · function

```
UE::StateTree::PropertyHelpers::DispatchPostEditToNodes::__anondca6499a0102(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [&TargetPath]
147 Возвращает TargetPath == Binding.GetTargetPath()
```

<a id="sym-750193"></a>

## UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 238 · function

```
void UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit(const FText & TransactionDescription,TNotNull<UStateTreeState * > State,TNotNull<UStateTreeEditorData * > EditorData,FStringView RelativeNodePath,TFunctionRef<void (TNotNull<UStateTreeState * > OwnerState,TNotNull<UStateTreeEditorData * > EditorData,const FStateTreeEditPropertyPath & PropertyPath)> Func,int32 ArrayIndex,EPropertyChangeType::Type ChangeType)
```

AST · строки 238–278

```
247 Объявляет — FScopedTransaction ScopedTransaction(TransactionDescription);
249 Объявляет — FEditPropertyChain PropertyChain;
251 Объявляет — FStateTreeEditPropertyPath PropertyPath = FStateTreeEditPropertyPath(State->GetClass(), RelativeNodePath);
252 Вызывает PropertyPath.MakeEditPropertyChain(PropertyChain)
254 Вызывает State->PreEditChange(PropertyChain)
256 Вызывает Func(State, EditorData, PropertyPath)
258 Объявляет — FProperty* ActiveNode = PropertyChain.GetActiveNode()->GetValue();
259 Объявляет — TArray<TMap<FString, int32>> ArrayIndicesPerObject;
261 Если (ArrayIndex != INDEX_NONE)
263   Вызывает ArrayIndicesPerObject.Add(TMap<FString, int32>())
264   Вызывает ArrayIndicesPerObject[0].Add(ActiveNode->GetName(), ArrayIndex)
267 Объявляет — FPropertyChangedEvent ChangedEvent(PropertyChain.GetActiveNode()->GetValue(), ChangeType);
268 Вызывает ChangedEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
271 Если (ArrayIndex != INDEX_NONE)
273   Записывает в ChangedEvent.ObjectIteratorIndex значение 0
276 Объявляет — FPropertyChangedChainEvent ChainEvent(PropertyChain, ChangedEvent);
277 Вызывает State->PostEditChangeChainProperty(ChainEvent)
```

<a id="sym-750194"></a>

## UE::StateTree::PropertyHelpers::MakeDeterministicID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 280 · function

```
FGuid UE::StateTree::PropertyHelpers::MakeDeterministicID(const UObject & Owner,const FString & PropertyPath,const uint64 Seed)
```

AST · строки 280–300

```
285 Объявляет — TUtf8StringBuilder<1024> Utf8ObjectPath(InPlace, Owner.GetPathName());
286 Объявляет — TUtf8StringBuilder<1024> Utf8PropertyPath(InPlace, PropertyPath);
288 Объявляет — FBlake3 Builder;
291 Объявляет — static FGuid BaseVersion(TEXT("bf324a38-a445-45a4-8921-249554b58189"));
292 Вызывает Builder.Update(&BaseVersion, sizeof(FGuid))
293 Вызывает Builder.Update(Utf8ObjectPath.GetData(), Utf8ObjectPath.Len() * sizeof(UTF8CHAR))
294 Вызывает Builder.Update(Utf8PropertyPath.GetData(), Utf8PropertyPath.Len() * sizeof(UTF8CHAR))
295 Вызывает Builder.Update(&Seed, sizeof(Seed))
297 Объявляет — const FBlake3Hash Hash = Builder.Finalize();
299 Возвращает FGuid::NewGuidFromHash(Hash)
```

<a id="sym-750195"></a>

## UE::StateTree::PropertyHelpers::HasOptionalMetadata

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 302 · function

```
bool UE::StateTree::PropertyHelpers::HasOptionalMetadata(const FProperty & Property)
```

AST · строки 302–305

```
304 Возвращает Property.HasMetaData(TEXT("Optional"))
```

<a id="sym-750196"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 312 · function

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath(const UStruct * BaseStruct,FStringView InPath)
```

AST · строки 312–346

```
314 Объявляет — TArray<FStringView> PathSegments;
315 Вызывает UE::String::ParseTokens(InPath, TEXT("."), PathSegments, UE::String::EParseTokensOptions::SkipEmpty)
317 Объявляет — const UStruct* CurrBase = BaseStruct;
318 Перебор — for (FStringView Segment : PathSegments)
320   Объявляет — const FName PropertyName(Segment);
321   Если (FProperty* Property = CurrBase->FindPropertyByName(PropertyName))
323     Вызывает Path.Emplace(Property, PropertyName)
325     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
327       Записывает в Property значение ArrayProperty->Inner
330     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
332       Записывает в CurrBase значение StructProperty->Struct
334     Иначе
334       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
336         Записывает в CurrBase значение ObjectProperty->PropertyClass
339   Иначе
341     Вызывает checkf(false, TEXT("Path %s id not part of type %s."), InPath.GetData(), *GetNameSafe(BaseStruct))
342     Вызывает Path.Reset()
343     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-750197"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 348 · function

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 348–361

```
350 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
351 Цикл с условием — while (PropertyNode != nullptr)
353   Если (FProperty* Property = PropertyNode->GetValue())
355     Объявляет — const FName PropertyName = Property->GetFName();
356     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
357     Вызывает Path.Emplace(Property, PropertyName, ArrayIndex)
359   Записывает в PropertyNode значение PropertyNode->GetNextNode()
```

<a id="sym-750198"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 363 · function

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath(const FEditPropertyChain & PropertyChain)
```

AST · строки 363–375

```
365 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = PropertyChain.GetActiveMemberNode();
366 Цикл с условием — while (PropertyNode != nullptr)
368   Если (FProperty* Property = PropertyNode->GetValue())
370     Объявляет — const FName PropertyName = Property->GetFName();
371     Вызывает Path.Emplace(Property, PropertyName, INDEX_NONE)
373   Записывает в PropertyNode значение PropertyNode->GetNextNode()
```

<a id="sym-750199"></a>

## FStateTreeEditPropertyPath::MakeEditPropertyChain

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 377 · function

```
void FStateTreeEditPropertyPath::MakeEditPropertyChain(FEditPropertyChain & OutPropertyChain) const
```

AST · строки 377–387

```
379 Вызывает OutPropertyChain.Empty()
381 Перебор — for (const FStateTreeEditPropertySegment& Segment : Path)
383   Вызывает OutPropertyChain.AddTail(Segment.Property)
386 Вызывает OutPropertyChain.SetActiveMemberPropertyNode(Path[0].Property)
```

<a id="sym-750200"></a>

## FStateTreeEditPropertyPath::ContainsPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 389 · function

```
bool FStateTreeEditPropertyPath::ContainsPath(const FStateTreeEditPropertyPath & InPath) const
```

AST · строки 389–404

```
391 Если (InPath.Path.Num() > Path.Num())
393   Возвращает false
396 Перебор — for (TConstEnumerateRef<FStateTreeEditPropertySegment> Segment : EnumerateRange(InPath.Path))
398   Если (Segment->PropertyName != Path[Segment.GetIndex()].PropertyName)
400     Возвращает false
403 Возвращает true
```

<a id="sym-750201"></a>

## FStateTreeEditPropertyPath::IsPathExact

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.cpp, строка 407 · function

```
bool FStateTreeEditPropertyPath::IsPathExact(const FStateTreeEditPropertyPath & InPath) const
```

AST · строки 407–422

```
409 Если (InPath.Path.Num() != Path.Num())
411   Возвращает false
414 Перебор — for (TConstEnumerateRef<FStateTreeEditPropertySegment> Segment : EnumerateRange(InPath.Path))
416   Если (Segment->PropertyName != Path[Segment.GetIndex()].PropertyName)
418     Возвращает false
421 Возвращает true
```

<a id="sym-750202"></a>

## UE::StateTree::PropertyHelpers::DispatchPostEditToNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 25 · prototype

```
void UE::StateTree::PropertyHelpers::DispatchPostEditToNodes(UObject & Owner,FPropertyChangedChainEvent & PropertyChangedEvent,UStateTreeEditorData & EditorData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750191)

Комментарий исходника

```
Dispatches PostEditChange to all FState
Assumes property chain head is member property of Owner.
```

<a id="sym-750203"></a>

## UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 30 · prototype

```
void UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit(const FText & TransactionDescription,TNotNull<UStateTreeState * > State,TNotNull<UStateTreeEditorData * > EditorData,FStringView RelativeNodePath,TFunctionRef<void (TNotNull<UStateTreeState * >,TNotNull<UStateTreeEditorData * >,const FStateTreeEditPropertyPath &)> Func,int32 ArrayIndex=INDEX_NONE,EPropertyChangeType::Type ChangeType=EPropertyChangeType::ValueSet)
```

Комментарий исходника

```
Modify a StateTreeState in PreEdit and PostEdit callbacks in a transaction.
```

<a id="sym-750204"></a>

## UE::StateTree::PropertyHelpers::MakeDeterministicID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 40 · prototype

```
FGuid UE::StateTree::PropertyHelpers::MakeDeterministicID(const UObject & Owner,const FString & PropertyPath,const uint64 Seed)
```

[Разбор связанной реализации](symbols-0751.md#sym-750194)

Комментарий исходника

```
Makes deterministic ID from the owners property path, a property path (or any string), and a seed value (e.g. array index).
```

<a id="sym-750205"></a>

## UE::StateTree::PropertyHelpers::IsScriptStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 44 · function

```
bool UE::StateTree::PropertyHelpers::IsScriptStruct(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 44–59

```
46 Если (!PropertyHandle)
48   Возвращает false
51 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
52 Если (!Property)
54   Возвращает false
57 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
58 Возвращает StructProperty && StructProperty->Struct->IsA(TBaseStructure<T>::Get()->GetClass())
```

<a id="sym-750206"></a>

## UE::StateTree::PropertyHelpers::HasOptionalMetadata

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 63 · prototype

```
bool UE::StateTree::PropertyHelpers::HasOptionalMetadata(const FProperty & Property)
```

[Разбор связанной реализации](symbols-0751.md#sym-750195)

Комментарий исходника

```
@return true if provided Property contains "Optional" metadata
```

<a id="sym-750207"></a>

## UE::StateTree::PropertyHelpers::GetStructValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 71 · function

```
FPropertyAccess::Result UE::StateTree::PropertyHelpers::GetStructValue(const TSharedPtr<const IPropertyHandle> & ValueProperty,T & OutValue)
```

AST · строки 71–114

```
73 Если (!ValueProperty)
75   Возвращает FPropertyAccess::Fail
78 Объявляет — FProperty* Property = ValueProperty->GetProperty();
79 Если (!Property)
81   Возвращает FPropertyAccess::Fail
84 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
85 Вызывает check(StructProperty)
86 Вызывает check(StructProperty->Struct == TBaseStructure<T>::Get())
88 Объявляет — T Value = T();
89 Объявляет — bool bValueSet = false;
91 Объявляет — TArray<const void*> RawData;
92 Вызывает ValueProperty->AccessRawData(RawData)
93 Перебор — for (const void* Data : RawData)
95   Если (Data)
97     Объявляет — const T& CurValue = *static_cast<const T*>(Data);
98     Если (!bValueSet)
100       Записывает в bValueSet значение true
101       Записывает в Value значение CurValue
103     Иначе
103       Если (CurValue != Value)
106         Возвращает FPropertyAccess::MultipleValues
111 Записывает в OutValue значение Value
113 Возвращает FPropertyAccess::Success
```

<a id="sym-750208"></a>

## UE::StateTree::PropertyHelpers::GetStructPtr

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 122 · function

```
const T * UE::StateTree::PropertyHelpers::GetStructPtr(const TSharedPtr<const IPropertyHandle> & ValueProperty)
```

AST · строки 122–144

```
124 Если (!ValueProperty)
126   Возвращает nullptr
129 Если (FProperty* Property = ValueProperty->GetProperty())
131   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
132   Вызывает check(StructProperty)
133   Вызывает check(StructProperty->Struct == TBaseStructure<T>::Get())
135   Объявляет — TArray<const void*> RawData;
136   Вызывает ValueProperty->AccessRawData(RawData)
137   Если (RawData.Num() == 1)
139     Возвращает static_cast<const T*>(RawData[0])
143 Возвращает nullptr
```

<a id="sym-750209"></a>

## UE::StateTree::PropertyHelpers::SetStructValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 152 · function

```
FPropertyAccess::Result UE::StateTree::PropertyHelpers::SetStructValue(const TSharedPtr<IPropertyHandle> & ValueProperty,const T & NewValue,EPropertyValueSetFlags::Type Flags=0)
```

AST · строки 152–210

```
154 Если (!ValueProperty)
156   Возвращает FPropertyAccess::Fail
159 Объявляет — FProperty* Property = ValueProperty->GetProperty();
160 Если (!Property)
162   Возвращает FPropertyAccess::Fail
165 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
166 Если (!StructProperty)
168   Возвращает FPropertyAccess::Fail
170 Если (StructProperty->Struct != TBaseStructure<T>::Get())
172   Возвращает FPropertyAccess::Fail
175 Объявляет — const bool bTransactable = (Flags & EPropertyValueSetFlags::NotTransactable) == 0;
176 Объявляет — bool bNotifiedPreChange = false;
177 Объявляет — TArray<void*> RawData;
178 Вызывает ValueProperty->AccessRawData(RawData)
179 Перебор — for (void* Data : RawData)
181   Если (Data)
183     Если (!bNotifiedPreChange)
185       Если (bTransactable && GEditor)
187         Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), ValueProperty->GetPropertyDisplayName()))
189       Вызывает ValueProperty->NotifyPreChange()
190       Записывает в bNotifiedPreChange значение true
193     Объявляет — T* Value = reinterpret_cast<T*>(Data);
194     Записывает в *Value значение NewValue
198 Если (bNotifiedPreChange)
200   Вызывает ValueProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
201   Если (bTransactable && GEditor)
203     Вызывает GEditor->EndTransaction()
207 Вызывает ValueProperty->NotifyFinishedChangingProperties()
209 Возвращает FPropertyAccess::Success
```

<a id="sym-750210"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 222 · prototype

```
FStateTreeEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750211"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 223 · function

```
FStateTreeEditPropertyPath::FStateTreeEditPropertySegment::FStateTreeEditPropertySegment(FProperty * InProperty,const FName InPropertyName,const int32 InArrayIndex=INDEX_NONE)
```

AST · строки 223–228

```
224 Инициализирует — : Property(InProperty) , PropertyName(InPropertyName) , ArrayIndex(InArrayIndex)
227 Пустое тело функции.
```

<a id="sym-750212"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 236 · prototype

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750213"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 239 · prototype

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath(const UStruct * BaseStruct,FStringView InPath)
```

[Разбор связанной реализации](symbols-0751.md#sym-750196)

Комментарий исходника

```
Makes property path relative to BaseStruct. Checks if the path is not part of the type.
```

<a id="sym-750214"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 242 · prototype

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0751.md#sym-750197)

Комментарий исходника

```
Makes property path from property change event.
```

<a id="sym-750215"></a>

## FStateTreeEditPropertyPath::FStateTreeEditPropertyPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 245 · prototype

```
FStateTreeEditPropertyPath::FStateTreeEditPropertyPath(const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0751.md#sym-750198)

Комментарий исходника

```
Makes property path from property chain.
```

<a id="sym-750216"></a>

## FStateTreeEditPropertyPath::MakeEditPropertyChain

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 251 · prototype

```
void FStateTreeEditPropertyPath::MakeEditPropertyChain(FEditPropertyChain & OutPropertyChain) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750199)

Комментарий исходника

```
Makes property chain from property path.
Copy Ctor of FEditPropertyChain is implicitly deleted so a conversion operator is not available here
```

<a id="sym-750217"></a>

## FStateTreeEditPropertyPath::ContainsPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 254 · prototype

```
bool FStateTreeEditPropertyPath::ContainsPath(const FStateTreeEditPropertyPath & InPath) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750200)

Комментарий исходника

```
@return true if the property path contains specified path.
```

<a id="sym-750218"></a>

## FStateTreeEditPropertyPath::IsPathExact

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 257 · prototype

```
bool FStateTreeEditPropertyPath::IsPathExact(const FStateTreeEditPropertyPath & InPath) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750201)

Комментарий исходника

```
@return true if the property path is exactly the specified path.
```

<a id="sym-750219"></a>

## FStateTreeEditPropertyPath::GetPropertyArrayIndex

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreePropertyHelpers.h, строка 260 · function

```
int32 FStateTreeEditPropertyPath::GetPropertyArrayIndex(const FStateTreeEditPropertyPath & InPath) const
```

AST · строки 260–263

```
262 Возвращает ContainsPath(InPath) ? Path[InPath.Path.Num() - 1].ArrayIndex : INDEX_NONE
```

<a id="sym-750220"></a>

## FStateTreeStateParameters::RemoveUnusedOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 31 · function

```
void FStateTreeStateParameters::RemoveUnusedOverrides()
```

AST · строки 31–47

```
34 Если (!PropertyOverrides.IsEmpty())
36   Если (const UPropertyBag* Bag = Parameters.GetPropertyBagStruct())
38     Цикл — for (TArray<FGuid>::TIterator It = PropertyOverrides.CreateIterator(); It; ++It)
40       Если (!Bag->FindPropertyDescByID(*It))
42         Вызывает It.RemoveCurrentSwap()
```

<a id="sym-750221"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 52 · function

```
FStateTreeTransition::FStateTreeTransition(const EStateTreeTransitionTrigger InTrigger,const EStateTreeTransitionType InType,const UStateTreeState * InState)
```

AST · строки 52–56

```
53 Инициализирует — : Trigger(InTrigger)
55 Записывает в State значение InState ? InState->GetLinkToState() : FStateTreeStateLink(InType)
```

<a id="sym-750222"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 58 · function

```
FStateTreeTransition::FStateTreeTransition(const EStateTreeTransitionTrigger InTrigger,const FGameplayTag InEventTag,const EStateTreeTransitionType InType,const UStateTreeState * InState)
```

AST · строки 58–63

```
59 Инициализирует — : Trigger(InTrigger) , RequiredEvent{InEventTag}
62 Записывает в State значение InState ? InState->GetLinkToState() : FStateTreeStateLink(InType)
```

<a id="sym-750223"></a>

## FStateTreeTransition::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 65 · function

```
void FStateTreeTransition::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 65–76

```
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
68   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (EventTag_DEPRECATED.IsValid())
71   Записывает в RequiredEvent.Tag значение EventTag_DEPRECATED
72   Записывает в EventTag_DEPRECATED значение FGameplayTag()
74   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-750224"></a>

## FStateTreeTransition::OnNodeAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 78 · function

```
void FStateTreeTransition::OnNodeAdded(TNotNull<UStateTreeState * > InState,FStateTreeEditorNode & EditorNode)
```

AST · строки 78–84

```
80 Если (UStateTree* StateTree = InState->GetTypedOuter<UStateTree>())
82   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-750225"></a>

## UStateTreeState::UStateTreeState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 89 · function

```
UStateTreeState::UStateTreeState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–98

```
90 Инициализирует — : Super(ObjectInitializer)
92 Если (!IsTemplate())
94   Записывает в ID значение FGuid::NewGuid()
95   Записывает в Parameters.ID значение FGuid::NewGuid()
96   Записывает в bCopyParameterBindingsOnTick значение UE::StateTree::Editor::bCopyParameterBindingsOnTickByDefault
```

<a id="sym-750226"></a>

## UStateTreeState::~UStateTreeState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 100 · function

```
UStateTreeState::~UStateTreeState()
```

Передаёт управление UE::StateTree::Delegates::OnPostCompile.Remove с аргументами PostCompileHandle. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает UE::StateTree::Delegates::OnPostCompile.Remove(PostCompileHandle)
```

<a id="sym-750227"></a>

## UStateTreeState::PostInitProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 105 · function

```
void UStateTreeState::PostInitProperties()
```

AST · строки 105–115

```
107 Вызывает Super::PostInitProperties()
111 Если (!HasAnyFlags(RF_NeedPostLoad | RF_ClassDefaultObject))
113   Записывает в PostCompileHandle значение UE::StateTree::Delegates::OnPostCompile.AddUObject(this, &UStateTreeState::OnTreeCompiled)
```

<a id="sym-750228"></a>

## UStateTreeState::OnTreeCompiled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 117 · function

```
void UStateTreeState::OnTreeCompiled(const UStateTree & StateTree)
```

AST · строки 117–123

```
119 Если (&StateTree == LinkedAsset)
121   Вызывает UpdateParametersFromLinkedSubtree()
```

<a id="sym-750229"></a>

## UStateTreeState::PreEditChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 125 · function

```
void UStateTreeState::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

AST · строки 125–149

```
127 Вызывает Super::PreEditChange(PropertyAboutToChange)
129 Объявляет — const FStateTreeEditPropertyPath PropertyChainPath(PropertyAboutToChange);
131 Объявляет — static const FStateTreeEditPropertyPath StateTypePath(UStateTreeState::StaticClass(), TEXT("Type"));
132 Объявляет — static const FStateTreeEditPropertyPath StateTransitionsPath(UStateTreeState::StaticClass(), TEXT("Transitions"));
134 Если (PropertyChainPath.IsPathExact(StateTypePath))
137   Если (Type == EStateTreeStateType::Linked || Type == EStateTreeStateType::LinkedAsset)
140     Вызывает Parameters.ResetParametersAndOverrides()
144 Если (PropertyChainPath.IsPathExact(StateTransitionsPath))
147   Записывает в PreEditTransitions значение Transitions
```

<a id="sym-750230"></a>

## UStateTreeState::PostEditChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 151 · function

```
void UStateTreeState::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 151–373

```
153 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
155 Объявляет — const FStateTreeEditPropertyPath ChangePropertyPath(PropertyChangedEvent);
157 Объявляет — static const FStateTreeEditPropertyPath StateNamePath(UStateTreeState::StaticClass(), TEXT("Name"));
158 Объявляет — static const FStateTreeEditPropertyPath StateTypePath(UStateTreeState::StaticClass(), TEXT("Type"));
159 Объявляет — static const FStateTreeEditPropertyPath SelectionBehaviorPath(UStateTreeState::StaticClass(), TEXT("SelectionBehavior"));
160 Объявляет — static const FStateTreeEditPropertyPath StateLinkedSubtreePath(UStateTreeState::StaticClass(), TEXT("LinkedSubtree"));
161 Объявляет — static const FStateTreeEditPropertyPath StateLinkedAssetPath(UStateTreeState::StaticClass(), TEXT("LinkedAsset"));
162 Объявляет — static const FStateTreeEditPropertyPath StateParametersPath(UStateTreeState::StaticClass(), TEXT("Parameters"));
163 Объявляет — static const FStateTreeEditPropertyPath StateTasksPath(UStateTreeState::StaticClass(), TEXT("Tasks"));
164 Объявляет — static const FStateTreeEditPropertyPath StateEnterConditionsPath(UStateTreeState::StaticClass(), TEXT("EnterConditions"));
165 Объявляет — static const FStateTreeEditPropertyPath StateConsiderationsPath(UStateTreeState::StaticClass(), TEXT("Considerations"));
166 Объявляет — static const FStateTreeEditPropertyPath StateTransitionsPath(UStateTreeState::StaticClass(), TEXT("Transitions"));
167 Объявляет — static const FStateTreeEditPropertyPath StateTransitionsConditionsPath(UStateTreeState::StaticClass(), TEXT("Transitions.Conditions"));
168 Объявляет — static const FStateTreeEditPropertyPath StateTransitionsIDPath(UStateTreeState::StaticClass(), TEXT("Transitions.ID"));
170 Объявляет — UStateTree* StateTree = GetTypedOuter<UStateTree>();
171 Вызывает ensure(StateTree)
173 Объявляет — TSharedPtr<FStateTreeViewModel> StateTreeViewModel = nullptr;
174 Если (UStateTreeEditorData* TreeData = GetTypedOuter<UStateTreeEditorData>())
176   Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = TreeData ? GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>() : nullptr)
179     Записывает в StateTreeViewModel значение StateTreeEditingSubsystem->FindViewModel(TreeData->GetOuterUStateTree())
184 Если (ChangePropertyPath.IsPathExact(StateNamePath))
186   Если (StateTree)
188     Вызывает UE::StateTree::Delegates::OnIdentifierChanged.Broadcast(*StateTree)
192 Если (ChangePropertyPath.IsPathExact(SelectionBehaviorPath))
195   Если (StateTree)
197     Вызывает UE::StateTree::Delegates::OnIdentifierChanged.Broadcast(*StateTree)
201 Если (ChangePropertyPath.IsPathExact(StateTypePath))
203   Если (Type == EStateTreeStateType::Group)
206     Вызывает Tasks.Reset()
209   Объявляет — const bool bHasPredefinedSelectionBehavior = Type == EStateTreeStateType::Linked || Type == EStateTreeStateType::LinkedAsset;
210   Если (bHasPredefinedSelectionBehavior)
213     Записывает в SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
215     Вызывает Tasks.Reset()
219   Если (Type != EStateTreeStateType::Linked)
221     Записывает в LinkedSubtree значение FStateTreeStateLink()
223   Если (Type != EStateTreeStateType::LinkedAsset)
225     Записывает в LinkedAsset значение nullptr
228   Если (Type == EStateTreeStateType::Linked || Type == EStateTreeStateType::LinkedAsset)
232     Записывает в Parameters.bFixedLayout значение true
233     Вызывает UpdateParametersFromLinkedSubtree()
235   Иначе
238     Записывает в Parameters.bFixedLayout значение false
243 Если (ChangePropertyPath.IsPathExact(StateLinkedSubtreePath))
245   Если (Type == EStateTreeStateType::Linked)
247     Вызывает UpdateParametersFromLinkedSubtree()
251 Если (ChangePropertyPath.IsPathExact(StateLinkedAssetPath))
253   Если (Type == EStateTreeStateType::LinkedAsset)
255     Вызывает UpdateParametersFromLinkedSubtree()
260 Если (ChangePropertyPath.IsPathExact(StateParametersPath))
262   Если (StateTree)
264     Вызывает UE::StateTree::Delegates::OnStateParametersChanged.Broadcast(*StateTree, ID)
268 Если (ChangePropertyPath.ContainsPath(StateTransitionsPath))
270   Объявляет — const int32 TransitionsIndex = ChangePropertyPath.GetPropertyArrayIndex(StateTransitionsPath);
271   Если (Transitions.IsValidIndex(TransitionsIndex))
273     Объявляет — FStateTreeTransition& Transition = Transitions[TransitionsIndex];
276     Если (EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
278       Записывает в Transition.bDelayTransition значение false
282     Если (StateTreeViewModel)
284       Вызывает StateTreeViewModel->GetTransitionViewModel().HandleOnTransitionModified(this, Transition.ID)
290 Если (ChangePropertyPath.IsPathExact(StateTransitionsPath))
292   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
294     Объявляет — const int32 TransitionsIndex = ChangePropertyPath.GetPropertyArrayIndex(StateTransitionsPath);
295     Если (Transitions.IsValidIndex(TransitionsIndex))
297       Объявляет — FStateTreeTransition& Transition = Transitions[TransitionsIndex];
300       Если (!Transition.State.ID.IsValid())
302         Вызывает ensureMsgf(Transition.Trigger == EStateTreeTransitionTrigger::OnStateCompleted , TEXT("Set transition trigger but did not set target state. Trigger will be overwritten."))
305         Записывает в Transition.Trigger значение EStateTreeTransitionTrigger::OnStateCompleted
306         Объявляет — const UStateTreeState* RootState = GetRootState();
307         Записывает в Transition.State значение RootState->GetLinkToState()
309       Записывает в Transition.ID значение FGuid::NewGuid()
312       Если (StateTreeViewModel)
314         Вызывает StateTreeViewModel->GetTransitionViewModel().HandleOnTransitionsAdded(this, { Transition.ID })
318   Иначе
318     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove || PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
320       Объявляет — TSet<FGuid> RemovedTransitions;
321       Вызывает RemovedTransitions.Reserve(PreEditTransitions.Num())
323       Перебор — for (const FStateTreeTransition& PreEditTransition : PreEditTransitions)
325         Если (!Transitions.Contains(PreEditTransition))
327           Вызывает RemovedTransitions.Add(PreEditTransition.ID)
332       Если (StateTreeViewModel)
334         Вызывает StateTreeViewModel->GetTransitionViewModel().HandleOnTransitionsRemoved(this, RemovedTransitions)
337     Иначе
337       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayMove)
339         Объявляет — TSet<FGuid> MovedTransitions;
340         Вызывает MovedTransitions.Reserve(PreEditTransitions.Num())
342         Если (ensure(PreEditTransitions.Num() == Transitions.Num()))
344           Цикл — for (int32 Index = 0; Index < PreEditTransitions.Num(); Index++)
346             Если (PreEditTransitions[Index].ID != Transitions[Index].ID)
348               Вызывает MovedTransitions.Add(PreEditTransitions[Index].ID)
354         Если (StateTreeViewModel)
356           Вызывает StateTreeViewModel->GetTransitionViewModel().HandleOnTransitionsMoved(this, MovedTransitions)
361   Вызывает PreEditTransitions.Reset()
364 Если (StateTree)
366   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
369 Если (UStateTreeEditorData* TreeData = GetTypedOuter<UStateTreeEditorData>())
371   Вызывает UE::StateTree::PropertyHelpers::DispatchPostEditToNodes(*this, PropertyChangedEvent, *TreeData)
```

<a id="sym-750231"></a>

## UStateTreeState::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 375 · function

```
void UStateTreeState::PostLoad()
```

AST с фрагментами · строки 375–480

```
377 Вызывает Super::PostLoad()
380 Если (!HasAnyFlags(RF_Transactional))
382   Вызывает SetFlags(RF_Transactional)
385 Если (!PostCompileHandle.IsValid() && !HasAnyFlags(RF_ClassDefaultObject))
387   Записывает в PostCompileHandle значение UE::StateTree::Delegates::OnPostCompile.AddUObject(this, &UStateTreeState::OnTreeCompiled)
390 Ветка препроцессора — #if WITH_EDITORONLY_DATA
391   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const int32 CurrentStateTreeCustomVersion = GetLinkerCustomVersion(FStateTreeCustomVersion::GUID);
393   Объявляет — constexpr int32 AddedTransitionIdsVersion = FStateTreeCustomVersion::AddedTransitionIds;
394   Объявляет — constexpr int32 OverridableStateParametersVersion = FStateTreeCustomVersion::OverridableStateParameters;
395   Объявляет — constexpr int32 AddedCheckingParentsPrerequisitesVersion = FStateTreeCustomVersion::AddedCheckingParentsPrerequisites;
396   Объявляет — constexpr int32 TickParameterBindingsVersion = FStateTreeCustomVersion::TickParameterBindings;
397   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CurrentStateTreeCustomVersion < AddedTransitionIdsVersion)
402   Цикл — for (int32 Index = 0; Index < Transitions.Num(); Index++)
404     Объявляет — FStateTreeTransition& Transition = Transitions[Index];
405     Записывает в Transition.ID значение FGuid::NewDeterministicGuid(GetPathName(), Index)
409   Если (CurrentStateTreeCustomVersion < OverridableStateParametersVersion)
412     Если (const UPropertyBag* Bag = Parameters.Parameters.GetPropertyBagStruct())
414       Перебор — for (const FPropertyBagPropertyDesc& Desc : Bag->GetPropertyDescs())
416         Вызывает Parameters.PropertyOverrides.Add(Desc.ID)
421   Если (CurrentStateTreeCustomVersion < AddedCheckingParentsPrerequisitesVersion)
423     Записывает в bCheckPrerequisitesWhenActivatingChildDirectly значение false
426   Если (CurrentStateTreeCustomVersion < TickParameterBindingsVersion)
429     Записывает в bCopyParameterBindingsOnTick значение (Type == EStateTreeStateType::Linked || Type == EStateTreeStateType::LinkedAsset)
434 Ветка препроцессора — #if WITH_EDITOR
435   Перебор — for (FStateTreeEditorNode& EnterConditionEditorNode : EnterConditions)
437     Если (FStateTreeNodeBase* ConditionNode = EnterConditionEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
439       Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(EnterConditionEditorNode, *this)
440       Вызывает ConditionNode->PostLoad(EnterConditionEditorNode.GetInstance())
444   Перебор — for (FStateTreeEditorNode& ConsiderationEditorNode : Considerations)
446     Если (FStateTreeNodeBase* ConsiderationNode = ConsiderationEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
448       Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(ConsiderationEditorNode, *this)
449       Вызывает ConsiderationNode->PostLoad(ConsiderationEditorNode.GetInstance())
453   Перебор — for (FStateTreeEditorNode& TaskEditorNode : Tasks)
455     Если (FStateTreeNodeBase* TaskNode = TaskEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
457       Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(TaskEditorNode, *this)
458       Вызывает TaskNode->PostLoad(TaskEditorNode.GetInstance())
462   Если (FStateTreeNodeBase* SingleTaskNode = SingleTask.GetNode().GetPtr<FStateTreeNodeBase>())
464     Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(SingleTask, *this)
465     Вызывает SingleTaskNode->PostLoad(SingleTask.GetInstance())
468   Перебор — for (FStateTreeTransition& Transition : Transitions)
470     Перебор — for (FStateTreeEditorNode& TransitionConditionEditorNode : Transition.Conditions)
472       Если (FStateTreeNodeBase* ConditionNode = TransitionConditionEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
474         Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(TransitionConditionEditorNode, *this)
475         Вызывает ConditionNode->PostLoad(TransitionConditionEditorNode.GetInstance())
```

<a id="sym-750232"></a>

## UStateTreeState::UpdateParametersFromLinkedSubtree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 482 · function

```
void UStateTreeState::UpdateParametersFromLinkedSubtree()
```

AST · строки 482–493

```
484 Если (const FInstancedPropertyBag* DefaultParameters = GetDefaultParameters())
486   Вызывает Parameters.Parameters.MigrateToNewBagInstanceWithOverrides(*DefaultParameters, Parameters.PropertyOverrides)
487   Вызывает Parameters.RemoveUnusedOverrides()
489 Иначе
491   Вызывает Parameters.ResetParametersAndOverrides()
```

<a id="sym-750233"></a>

## UStateTreeState::SetParametersPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 495 · function

```
void UStateTreeState::SetParametersPropertyOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

AST · строки 495–531

```
497 Если (bIsOverridden)
499   Вызывает Parameters.PropertyOverrides.AddUnique(PropertyID)
501 Иначе
503   Вызывает Parameters.PropertyOverrides.Remove(PropertyID)
504   Вызывает UpdateParametersFromLinkedSubtree()
507   Если (UStateTreeEditorData* EditorData = GetTypedOuter<UStateTreeEditorData>())
509     Если (FStateTreeEditorPropertyBindings* Bindings = EditorData->GetPropertyEditorBindings())
511       Если (const UPropertyBag* ParametersBag = Parameters.Parameters.GetPropertyBagStruct())
513         Если (const FPropertyBagPropertyDesc* Desc = ParametersBag->FindPropertyDescByID(PropertyID))
515           Вызывает check(Desc->CachedProperty)
517           Вызывает EditorData->Modify()
519           Объявляет — FPropertyBindingPath Path(Parameters.ID, Desc->CachedProperty->GetFName());
520           Вызывает Bindings->RemoveBindings(Path)
527 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
529   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-750234"></a>

## UStateTreeState::GetDefaultParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 533 · function

```
const FInstancedPropertyBag * UStateTreeState::GetDefaultParameters() const
```

AST · строки 533–554

```
535 Если (Type == EStateTreeStateType::Linked)
537   Если (const UStateTreeEditorData* TreeData = GetTypedOuter<UStateTreeEditorData>())
539     Если (const UStateTreeState* LinkTargetState = TreeData->GetStateByID(LinkedSubtree.ID))
541       Возвращает &LinkTargetState->Parameters.Parameters
545 Иначе
545   Если (Type == EStateTreeStateType::LinkedAsset)
547     Если (LinkedAsset)
549       Возвращает &LinkedAsset->GetDefaultParameters()
553 Возвращает nullptr
```

<a id="sym-750235"></a>

## UStateTreeState::GetRootState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 556 · function

```
const UStateTreeState * UStateTreeState::GetRootState() const
```

AST · строки 556–564

```
558 Объявляет — const UStateTreeState* RootState = this;
559 Цикл с условием — while (RootState->Parent != nullptr)
561   Записывает в RootState значение RootState->Parent
563 Возвращает RootState
```

<a id="sym-750236"></a>

## UStateTreeState::GetNextSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 566 · function

```
UStateTreeState * UStateTreeState::GetNextSiblingState() const
```

AST · строки 566–587

```
568 Если (!Parent)
570   Возвращает nullptr
572 Цикл — for (int32 ChildIdx = 0; ChildIdx < Parent->Children.Num(); ChildIdx++)
574   Если (Parent->Children[ChildIdx] == this)
576     Объявляет — const int NextIdx = ChildIdx + 1;
579     Если (NextIdx < Parent->Children.Num() && Parent->Children[NextIdx]->bEnabled)
581       Возвращает Parent->Children[NextIdx]
583     Выходит из ближайшего цикла или switch — break;
586 Возвращает nullptr
```

<a id="sym-750237"></a>

## UStateTreeState::GetNextSelectableSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 589 · function

```
UStateTreeState * UStateTreeState::GetNextSelectableSiblingState() const
```

AST · строки 589–614

```
591 Если (!Parent)
593   Возвращает nullptr
596 Объявляет — const int32 StartChildIndex = Parent->Children.IndexOfByKey(this);
597 Если (StartChildIndex == INDEX_NONE)
599   Возвращает nullptr
602 Цикл — for (int32 ChildIdx = StartChildIndex + 1; ChildIdx < Parent->Children.Num(); ChildIdx++)
605   Объявляет — UStateTreeState* State = Parent->Children[ChildIdx];
606   Если (State->SelectionBehavior != EStateTreeStateSelectionBehavior::None && State->bEnabled)
609     Возвращает State
613 Возвращает nullptr
```

<a id="sym-750238"></a>

## UStateTreeState::GetPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 616 · function

```
FString UStateTreeState::GetPath() const
```

AST · строки 616–636

```
618 Объявляет — TArray<const UStateTreeState*, TInlineAllocator<8>> States;
619 Цикл — for (const UStateTreeState* CurrState = this; CurrState; CurrState = CurrState->Parent)
621   Вызывает States.Add(CurrState)
623 Вызывает Algo::Reverse(States)
625 Объявляет — TStringBuilder<256> Result;
626 Перебор — for (const UStateTreeState* CurrState : States)
628   Если (Result.Len() > 0)
630     Вызывает Result.Append(TEXT("/"))
632   Вызывает Result.Append(CurrState->Name.ToString())
635 Возвращает FString(Result)
```

<a id="sym-750239"></a>

## UStateTreeState::GetLinkToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 638 · function

```
FStateTreeStateLink UStateTreeState::GetLinkToState() const
```

AST · строки 638–644

```
640 Объявляет — FStateTreeStateLink Link(EStateTreeTransitionType::GotoState);
641 Записывает в Link.Name значение Name
642 Записывает в Link.ID значение ID
643 Возвращает Link
```

<a id="sym-750240"></a>

## UStateTreeState::GetSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 646 · function

```
TSubclassOf<UStateTreeSchema> UStateTreeState::GetSchema() const
```

AST · строки 646–656

```
648 Если (const UStateTreeEditorData* EditorData = GetTypedOuter<UStateTreeEditorData>())
650   Если (EditorData->Schema)
652     Возвращает EditorData->Schema->GetClass()
655 Возвращает nullptr
```

<a id="sym-750241"></a>

## UStateTreeState::SetLinkedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 658 · function

```
void UStateTreeState::SetLinkedState(FStateTreeStateLink InStateLink)
```

AST · строки 658–673

```
660 Вызывает check(Type == EStateTreeStateType::Linked)
661 Записывает в LinkedSubtree значение InStateLink
663 Вызывает Tasks.Reset()
664 Записывает в LinkedAsset значение nullptr
665 Записывает в Parameters.bFixedLayout значение true
666 Вызывает UpdateParametersFromLinkedSubtree()
667 Записывает в SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
669 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
671   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-750242"></a>

## UStateTreeState::SetLinkedStateAsset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 675 · function

```
void UStateTreeState::SetLinkedStateAsset(UStateTree * InLinkedAsset)
```

AST · строки 675–690

```
677 Вызывает check(Type == EStateTreeStateType::LinkedAsset)
678 Записывает в LinkedAsset значение InLinkedAsset
680 Вызывает Tasks.Reset()
681 Записывает в LinkedSubtree значение FStateTreeStateLink()
682 Записывает в Parameters.bFixedLayout значение true
683 Вызывает UpdateParametersFromLinkedSubtree()
684 Записывает в SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
686 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
688   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-750243"></a>

## UStateTreeState::AddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 692 · function

```
UStateTreeState & UStateTreeState::AddChildState(const FName ChildName,const EStateTreeStateType StateType)
```

Границы Ctags · строки 692–705

```
694 Объявляет — UStateTreeState* ChildState = NewObject<UStateTreeState>(this, FName(), RF_Transactional);
695 Вызывает check(ChildState)
696 Записывает в ChildState->Name значение ChildName
697 Записывает в ChildState->Parent значение this
698 Записывает в ChildState->Type значение StateType
699 Вызывает Children.Add(ChildState)
700 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
702   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
704 Возвращает *ChildState
```

<a id="sym-750244"></a>

## UStateTreeState::OnNodeAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 707 · function

```
void UStateTreeState::OnNodeAdded(FStateTreeEditorNode & EditorNode)
```

AST · строки 707–713

```
709 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
711   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-750245"></a>

## UStateTreeState::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 715 · function

```
FStateTreeTransition & UStateTreeState::AddTransition(const EStateTreeTransitionTrigger InTrigger,const EStateTreeTransitionType InType,const UStateTreeState * InState)
```

Границы Ctags · строки 715–720

```
717 Объявляет — FStateTreeTransition& Transition = Transitions.Emplace_GetRef(InTrigger, InType, InState);
718 Вызывает AddTransitionImpl(Transition)
719 Возвращает Transition
```

<a id="sym-750246"></a>

## UStateTreeState::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 722 · function

```
FStateTreeTransition & UStateTreeState::AddTransition(const EStateTreeTransitionTrigger InTrigger,const FGameplayTag InEventTag,const EStateTreeTransitionType InType,const UStateTreeState * InState)
```

Границы Ctags · строки 722–727

```
724 Объявляет — FStateTreeTransition& Transition = Transitions.Emplace_GetRef(InTrigger, InEventTag, InType, InState);
725 Вызывает AddTransitionImpl(Transition)
726 Возвращает Transition
```

<a id="sym-750247"></a>

## UStateTreeState::AddTransitionImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeState.cpp, строка 729 · function

```
void UStateTreeState::AddTransitionImpl(FStateTreeTransition & Transition)
```

AST · строки 729–736

```
731 Записывает в Transition.ID значение FGuid::NewGuid()
732 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
734   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-750248"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionsAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeTransitionViewModel.cpp, строка 11 · function

```
void FStateTreeTransitionViewModel::HandleOnTransitionsAdded(const UStateTreeState * OwningState,const TSet<FGuid> & TransitionID) const
```

Передаёт управление OnTransitionsAdded.Broadcast с аргументами OwningState, TransitionID. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает OnTransitionsAdded.Broadcast(OwningState, TransitionID)
```

<a id="sym-750249"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionsRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeTransitionViewModel.cpp, строка 16 · function

```
void FStateTreeTransitionViewModel::HandleOnTransitionsRemoved(const UStateTreeState * OwningState,const TSet<FGuid> & TransitionIDs) const
```

Передаёт управление OnTransitionsRemoved.Broadcast с аргументами OwningState, TransitionIDs. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает OnTransitionsRemoved.Broadcast(OwningState, TransitionIDs)
```

<a id="sym-750250"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionsMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeTransitionViewModel.cpp, строка 21 · function

```
void FStateTreeTransitionViewModel::HandleOnTransitionsMoved(const UStateTreeState * OwningState,const TSet<FGuid> & TransitionIDs) const
```

Передаёт управление OnTransitionsMoved.Broadcast с аргументами OwningState, TransitionIDs. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает OnTransitionsMoved.Broadcast(OwningState, TransitionIDs)
```

<a id="sym-750251"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeTransitionViewModel.cpp, строка 26 · function

```
void FStateTreeTransitionViewModel::HandleOnTransitionModified(const UStateTreeState * OwningState,const FGuid & TransitionID) const
```

Передаёт управление OnTransitionModified.Broadcast с аргументами OwningState, TransitionID. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает OnTransitionModified.Broadcast(OwningState, TransitionID)
```

<a id="sym-750252"></a>

## UE::StateTree::Editor::FStateTreeStateTextFactory::FStateTreeStateTextFactory

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 48 · function

```
UE::StateTree::Editor::FStateTreeStateTextFactory::FStateTreeStateTextFactory()
```

AST · строки 48–50

```
49 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
50 Пустое тело функции.
```

<a id="sym-750253"></a>

## UE::StateTree::Editor::FStateTreeStateTextFactory::CanCreateClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 52 · function

```
bool UE::StateTree::Editor::FStateTreeStateTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 52–56

```
54 Возвращает InObjectClass->IsChildOf(UStateTreeState::StaticClass()) || InObjectClass->IsChildOf(UStateTreeClipboardBindings::StaticClass())
```

<a id="sym-750254"></a>

## UE::StateTree::Editor::FStateTreeStateTextFactory::ProcessConstructedObject

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 58 · function

```
void UE::StateTree::Editor::FStateTreeStateTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 58–68

```
60 Если (UStateTreeState* State = Cast<UStateTreeState>(NewObject))
62   Вызывает States.Add(State)
64 Иначе
64   Если (UStateTreeClipboardBindings* Bindings = Cast<UStateTreeClipboardBindings>(NewObject))
66     Записывает в ClipboardBindings значение Bindings
```

<a id="sym-750255"></a>

## UE::StateTree::Editor::CollectBindingsCopiesRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 76 · function

```
void UE::StateTree::Editor::CollectBindingsCopiesRecursive(UStateTreeEditorData * TreeData,UStateTreeState * State,TArray<FStateTreePropertyPathBinding> & AllBindings)
```

AST · строки 76–95

```
78 Если (!State)
80   Завершает вызов без значения
83 Вызывает TreeData->VisitStateNodes(*State, [TreeData, &AllBindings](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { TArray<const FPropertyBindingBinding*> NodeBindings; TreeData->GetPropertyEditorBindings()->FPropertyBindingBindingCollection::GetBindingsFor(Desc.ID, NodeBindings); Algo::Transform(NodeBindings, AllBindings, [](const FPropertyBindingBinding* BindingPtr) { return *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr); }); return EStateTreeVisitor::Continue; })
91 Перебор — for (UStateTreeState* ChildState : State->Children)
93   Вызывает CollectBindingsCopiesRecursive(TreeData, ChildState, AllBindings)
```

<a id="sym-750256"></a>

## UE::StateTree::Editor::CollectBindingsCopiesRecursive::__anon60b8972e0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 84 · function

```
UE::StateTree::Editor::CollectBindingsCopiesRecursive::__anon60b8972e0102(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 84–89

```
83 Захват лямбды — [TreeData, &AllBindings]
85 Объявляет — TArray<const FPropertyBindingBinding*> NodeBindings;
86 Вызывает TreeData->GetPropertyEditorBindings()->FPropertyBindingBindingCollection::GetBindingsFor(Desc.ID, NodeBindings)
87 Вызывает Algo::Transform(NodeBindings, AllBindings, [](const FPropertyBindingBinding* BindingPtr) { return *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr); })
88 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750257"></a>

## UE::StateTree::Editor::CollectBindingsCopiesRecursive::__anon60b8972e0102::__anon60b8972e0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 87 · function

```
UE::StateTree::Editor::CollectBindingsCopiesRecursive::__anon60b8972e0102::__anon60b8972e0202(const FPropertyBindingBinding* BindingPtr)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr)
```

<a id="sym-750258"></a>

## UE::StateTree::Editor::ExportStatesToText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 97 · function

```
FString UE::StateTree::Editor::ExportStatesToText(UStateTreeEditorData * TreeData,const TArrayView<UStateTreeState * > States)
```

AST · строки 97–124

```
99 Если (States.IsEmpty())
101   Возвращает FString()
105 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
107 Объявляет — FStringOutputDevice Archive;
108 Объявляет — const FExportObjectInnerContext Context;
110 Объявляет — UStateTreeClipboardBindings* ClipboardBindings = NewObject<UStateTreeClipboardBindings>();
111 Вызывает check(ClipboardBindings)
113 Перебор — for (UStateTreeState* State : States)
115   Объявляет — UObject* ThisOuter = State->GetOuter();
116   Вызывает UExporter::ExportToOutputDevice(&Context, State, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, ThisOuter)
118   Вызывает CollectBindingsCopiesRecursive(TreeData, State, ClipboardBindings->Bindings)
121 Вызывает UExporter::ExportToOutputDevice(&Context, ClipboardBindings, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
123 Возвращает *Archive
```

<a id="sym-750259"></a>

## UE::StateTree::Editor::CollectStateLinks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 126 · function

```
void UE::StateTree::Editor::CollectStateLinks(const UStruct * Struct,void * Memory,TArray<FStateTreeStateLink * > & Links)
```

AST · строки 126–136

```
128 Цикл — for (TPropertyValueIterator<FStructProperty> It(Struct, Memory); It; ++It)
130   Если (It->Key->Struct == TBaseStructure<FStateTreeStateLink>::Get())
132     Объявляет — FStateTreeStateLink* StateLink = static_cast<FStateTreeStateLink*>(const_cast<void*>(It->Value));
133     Вызывает Links.Add(StateLink)
```

<a id="sym-750260"></a>

## UE::StateTree::Editor::FixNodesAfterDuplication

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 139 · function

```
void UE::StateTree::Editor::FixNodesAfterDuplication(TArrayView<FStateTreeEditorNode> Nodes,TMap<FGuid,FGuid> & IDsMap,TArray<FStateTreeStateLink * > & Links)
```

AST · строки 139–160

```
141 Перебор — for (FStateTreeEditorNode& Node : Nodes)
143   Объявляет — const FGuid NewNodeID = FGuid::NewGuid();
144   Вызывает IDsMap.Emplace(Node.ID, NewNodeID)
145   Записывает в Node.ID значение NewNodeID
147   Если (Node.GetNode().IsValid())
149     Вызывает CollectStateLinks(Node.GetNode().GetScriptStruct(), Node.GetNode().GetMemory(), Links)
151   Если (Node.GetInstance().IsValid())
153     Вызывает CollectStateLinks(Node.GetInstance().GetStruct(), Node.GetInstance().GetMutableMemory(), Links)
155   Если (Node.GetExecutionRuntimeData().IsValid())
157     Вызывает CollectStateLinks(Node.GetExecutionRuntimeData().GetStruct(), Node.GetExecutionRuntimeData().GetMutableMemory(), Links)
```

<a id="sym-750261"></a>

## UE::StateTree::Editor::FixStateAfterDuplication

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 163 · function

```
void UE::StateTree::Editor::FixStateAfterDuplication(UStateTreeState * State,UStateTreeState * NewParentState,TMap<FGuid,FGuid> & IDsMap,TArray<FStateTreeStateLink * > & Links,TArray<UStateTreeState * > & NewStates)
```

AST · строки 163–205

```
165 Вызывает State->Modify()
167 Объявляет — const FGuid OldStateEventID = State->GetEventID();
169 Объявляет — const FGuid NewStateID = FGuid::NewGuid();
170 Вызывает IDsMap.Emplace(State->ID, NewStateID)
171 Записывает в State->ID значение NewStateID
173 Вызывает IDsMap.Emplace(OldStateEventID, State->GetEventID())
175 Объявляет — const FGuid NewParametersID = FGuid::NewGuid();
176 Вызывает IDsMap.Emplace(State->Parameters.ID, NewParametersID)
177 Записывает в State->Parameters.ID значение NewParametersID
179 Записывает в State->Parent значение NewParentState
180 Вызывает NewStates.Add(State)
182 Если (State->Type == EStateTreeStateType::Linked)
184   Вызывает Links.Emplace(&State->LinkedSubtree)
187 Вызывает FixNodesAfterDuplication(TArrayView<FStateTreeEditorNode>(&State->SingleTask, 1), IDsMap, Links)
188 Вызывает FixNodesAfterDuplication(State->Tasks, IDsMap, Links)
189 Вызывает FixNodesAfterDuplication(State->EnterConditions, IDsMap, Links)
190 Вызывает FixNodesAfterDuplication(State->Considerations, IDsMap, Links)
192 Перебор — for (FStateTreeTransition& Transition : State->Transitions)
195   Записывает в Transition.ID значение FGuid::NewGuid()
197   Вызывает FixNodesAfterDuplication(Transition.Conditions, IDsMap, Links)
198   Вызывает Links.Emplace(&Transition.State)
201 Перебор — for (UStateTreeState* Child : State->Children)
203   Вызывает FixStateAfterDuplication(Child, State, IDsMap, Links, NewStates)
```

<a id="sym-750262"></a>

## UE::StateTree::Editor::RemoveContainedChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 208 · function

```
void UE::StateTree::Editor::RemoveContainedChildren(TArray<UStateTreeState * > & States)
```

AST · строки 208–243

```
210 Объявляет — TSet<UStateTreeState*> UniqueStates;
211 Перебор — for (UStateTreeState* State : States)
213   Вызывает UniqueStates.Add(State)
216 Цикл — for (int32 i = 0; i < States.Num(); )
218   Объявляет — UStateTreeState* State = States[i];
222   Объявляет — UStateTreeState* StateParent = State->Parent;
223   Объявляет — bool bShouldRemove = false;
224   Цикл с условием — while (StateParent)
226     Если (UniqueStates.Contains(StateParent))
228       Записывает в bShouldRemove значение true
229       Выходит из ближайшего цикла или switch — break;
231     Записывает в StateParent значение StateParent->Parent
234   Если (bShouldRemove)
236     Вызывает States.RemoveAt(i)
238   Иначе
240     Операция — i++
```

<a id="sym-750263"></a>

## UE::StateTree::Editor::IsChildOf

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 246 · function

```
bool UE::StateTree::Editor::IsChildOf(const UStateTreeState * ParentState,const UStateTreeState * State)
```

AST · строки 246–260

```
248 Перебор — for (const UStateTreeState* Child : ParentState->Children)
250   Если (Child == State)
252     Возвращает true
254   Если (IsChildOf(Child, State))
256     Возвращает true
259 Возвращает false
```

<a id="sym-750264"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::FStateTreeStateNodeEditorHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 278 · function

```
UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::FStateTreeStateNodeEditorHandle(const TNotNull<UStateTreeEditorData * > InEditorData,const TNotNull<UStateTreeState * > InOwnerState,const FGuid & NodeID)
```

AST · строки 278–332

```
279 Инициализирует — : EditorData(InEditorData), OwnerState(InOwnerState)
282 Объявляет — auto FindNode = [Self = this, &NodeID]<typename T>(T& Nodes, FStringView Path) { for (int32 Index = 0; Index < Nodes.Num(); ++Index) { if (NodeID == Nodes[Index].ID) { Self->ArrayIndex = Index; Self->TargetArray = &Nodes; Self->TargetNode = &Nodes[Self->ArrayIndex]; Self->NodePath = Path; return true; } } return false; };
300 Если (!NodeID.IsValid())
302   Завершает вызов без значения
305 Если (FindNode(OwnerState->EnterConditions, TEXT("EnterConditions")))
307   Завершает вызов без значения
310 Если (FindNode(OwnerState->Tasks, TEXT("Tasks")))
312   Завершает вызов без значения
315 Если (NodeID == OwnerState->SingleTask.ID)
317   Записывает в NodePath значение TEXT("SingleTask")
318   Записывает в TargetNode значение &OwnerState->SingleTask
319   Завершает вызов без значения
322 Если (FindNode(OwnerState->Considerations, TEXT("Considerations")))
324   Завершает вызов без значения
327 Если (FindNode(OwnerState->Transitions, TEXT("Transitions")))
329   Записывает в bIsTransition значение true
330   Завершает вызов без значения
```

<a id="sym-750265"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::IsValid

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 334 · function

```
bool UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::IsValid() const
```

Результат определяет оператор != для левого операнда TargetNode и правого операнда nullptr.

AST · строки 334–337

```
336 Возвращает TargetNode != nullptr
```

<a id="sym-750266"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::IsTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 339 · function

```
bool UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::IsTransition() const
```

AST · строки 339–342

```
341 Возвращает bIsTransition
```

<a id="sym-750267"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetEditorNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 344 · function

```
FStateTreeEditorNode & UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetEditorNode() const
```

Границы Ctags · строки 344–349

```
346 Вызывает check(IsValid() && !IsTransition())
348 Возвращает *static_cast<FStateTreeEditorNode*>(TargetNode)
```

<a id="sym-750268"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetEditorNodeArray

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 351 · function

```
TArray<FStateTreeEditorNode> & UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetEditorNodeArray() const
```

Границы Ctags · строки 351–356

```
353 Вызывает check(IsValid() && !IsTransition() && GetNodeIndex() != INDEX_NONE)
355 Возвращает *static_cast<TArray<FStateTreeEditorNode>*>(TargetArray)
```

<a id="sym-750269"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 358 · function

```
FStateTreeTransition & UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetTransition() const
```

Границы Ctags · строки 358–363

```
360 Вызывает check(IsValid() && IsTransition())
362 Возвращает *static_cast<FStateTreeTransition*>(TargetNode)
```

<a id="sym-750270"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetTransitionArray

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 365 · function

```
TArray<FStateTreeTransition> & UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetTransitionArray() const
```

Границы Ctags · строки 365–370

```
367 Вызывает check(IsValid() && IsTransition() && GetNodeIndex() != INDEX_NONE)
369 Возвращает *static_cast<TArray<FStateTreeTransition>*>(TargetArray)
```

<a id="sym-750271"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetNodePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 372 · function

```
FStringView UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetNodePath() const
```

AST · строки 372–375

```
374 Возвращает NodePath
```

<a id="sym-750272"></a>

## UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetNodeIndex

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 377 · function

```
int32 UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle::GetNodeIndex() const
```

AST · строки 377–380

```
379 Возвращает ArrayIndex
```

<a id="sym-750273"></a>

## FStateTreeViewModel::FStateTreeViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 387 · function

```
FStateTreeViewModel::FStateTreeViewModel()
```

AST · строки 387–393

```
388 Инициализирует — : TreeDataWeak(nullptr) #if WITH_STATETREE_TRACE_DEBUGGER , Debugger(MakeShareable(new FStateTreeDebugger))
392 Пустое тело функции.
```

<a id="sym-750274"></a>

## FStateTreeViewModel::~FStateTreeViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 395 · function

```
FStateTreeViewModel::~FStateTreeViewModel()
```

AST · строки 395–403

```
397 Если (GEditor)
399   Вызывает GEditor->UnregisterForUndo(this)
402 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.RemoveAll(this)
```

<a id="sym-750275"></a>

## FStateTreeViewModel::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 405 · function

```
void FStateTreeViewModel::Init(UStateTreeEditorData * InTreeData)
```

AST · строки 405–421

```
407 Записывает в TreeDataWeak значение InTreeData
409 Вызывает GEditor->RegisterForUndo(this)
411 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.AddSP(this, &FStateTreeViewModel::HandleIdentifierChanged)
413 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
414   Вызывает UE::StateTree::Delegates::OnBreakpointsChanged.AddSP(this, &FStateTreeViewModel::HandleBreakpointsChanged)
415   Вызывает UE::StateTree::Delegates::OnPostCompile.AddSP(this, &FStateTreeViewModel::HandlePostCompile)
417   Вызывает Debugger->SetAsset(GetStateTree())
418   Вызывает BindToDebuggerDelegates()
419   Вызывает RefreshDebuggerBreakpoints()
```

<a id="sym-750276"></a>

## FStateTreeViewModel::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 423 · function

```
const UStateTree * FStateTreeViewModel::GetStateTree() const
```

AST · строки 423–431

```
425 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
427   Возвращает TreeData->GetTypedOuter<UStateTree>()
430 Возвращает nullptr
```

<a id="sym-750277"></a>

## FStateTreeViewModel::GetStateTreeEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 433 · function

```
const UStateTreeEditorData * FStateTreeViewModel::GetStateTreeEditorData() const
```

Возвращает результат TreeDataWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает TreeDataWeak.Get()
```

<a id="sym-750278"></a>

## FStateTreeViewModel::GetStateTreeSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 438 · function

```
const UStateTreeSchema * FStateTreeViewModel::GetStateTreeSchema() const
```

AST · строки 438–446

```
440 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
442   Возвращает TreeData->Schema
445 Возвращает nullptr
```

<a id="sym-750279"></a>

## FStateTreeViewModel::GetStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 448 · function

```
const UStateTreeState * FStateTreeViewModel::GetStateByID(const FGuid StateID) const
```

AST · строки 448–455

```
450 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
452   Возвращает const_cast<UStateTreeState*>(TreeData->GetStateByID(StateID))
454 Возвращает nullptr
```

<a id="sym-750280"></a>

## FStateTreeViewModel::GetMutableStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 457 · function

```
UStateTreeState * FStateTreeViewModel::GetMutableStateByID(const FGuid StateID) const
```

AST · строки 457–464

```
459 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
461   Возвращает TreeData->GetMutableStateByID(StateID)
463 Возвращает nullptr
```

<a id="sym-750281"></a>

## FStateTreeViewModel::GetTransitionByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 466 · function

```
const FStateTreeTransition * FStateTreeViewModel::GetTransitionByID(const FGuid TransitionID) const
```

Возвращает результат GetMutableTransitionByID с аргументами TransitionID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает GetMutableTransitionByID(TransitionID)
```

<a id="sym-750282"></a>

## FStateTreeViewModel::GetMutableTransitionByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 471 · function

```
FStateTreeTransition * FStateTreeViewModel::GetMutableTransitionByID(const FGuid TransitionID) const
```

AST · строки 471–495

```
473 Объявляет — FStateTreeTransition* Result = nullptr;
475 Объявляет — auto FindMatchingTransition = [&](UStateTreeState& HierarchyState, UStateTreeState* ParentState) { for (FStateTreeTransition& Transition : HierarchyState.Transitions) { if (Transition.ID == TransitionID) { Result = &Transition; return EStateTreeVisitor::Break; } } return EStateTreeVisitor::Continue; };
489 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
491   Вызывает TreeData->VisitHierarchy(FindMatchingTransition)
494 Возвращает Result
```

<a id="sym-750283"></a>

## FStateTreeViewModel::GetMutableTransitionByID::__anon60b8972e0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 476 · function

```
FStateTreeViewModel::GetMutableTransitionByID::__anon60b8972e0302(UStateTreeState& HierarchyState, UStateTreeState* ParentState)
```

Лямбда AST · строки 476–487

```
475 Захват лямбды — [&]
477 Перебор — for (FStateTreeTransition& Transition : HierarchyState.Transitions)
479   Если (Transition.ID == TransitionID)
481     Записывает в Result значение &Transition
482     Возвращает EStateTreeVisitor::Break
486 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750284"></a>

## FStateTreeViewModel::HandleIdentifierChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 497 · function

```
void FStateTreeViewModel::HandleIdentifierChanged(const UStateTree & StateTree) const
```

AST · строки 497–503

```
499 Если (GetStateTree() == &StateTree)
501   Вызывает NotifyAssetChangedExternally()
```

<a id="sym-750285"></a>

## FStateTreeViewModel::ToggleStateBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 507 · function

```
void FStateTreeViewModel::ToggleStateBreakpoints(TConstArrayView<TWeakObjectPtr<>> States,EStateTreeBreakpointType Type)
```

AST · строки 507–529

```
509 Объявляет — UStateTreeEditorData* EditorData = TreeDataWeak.Get();
510 Если (EditorData == nullptr || States.IsEmpty())
512   Завершает вызов без значения
515 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleStateBreakpoint", "Toggle State Breakpoint"));
516 Вызывает EditorData->Modify(/*bAlwaysMarkDirty*/false)
518 Перебор — for (const TWeakObjectPtr<>& WeakStateObject : States)
520   Если (const UStateTreeState* State = static_cast<const UStateTreeState*>(WeakStateObject.Get()))
522     Объявляет — const bool bRemoved = EditorData->RemoveBreakpoint(State->ID, Type);
523     Если (bRemoved == false)
525       Вызывает EditorData->AddBreakpoint(State->ID, Type)
```

<a id="sym-750286"></a>

## FStateTreeViewModel::ToggleTaskBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 531 · function

```
void FStateTreeViewModel::ToggleTaskBreakpoint(const FGuid ID,const EStateTreeBreakpointType Type)
```

AST · строки 531–544

```
533 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
535   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleTaskBreakpoint", "Toggle Task Breakpoint"));
536   Вызывает EditorData->Modify(/*bAlwaysMarkDirty*/false)
538   Объявляет — const bool bRemoved = EditorData->RemoveBreakpoint(ID, Type);
539   Если (bRemoved == false)
541     Вызывает EditorData->AddBreakpoint(ID, Type)
```

<a id="sym-750287"></a>

## FStateTreeViewModel::ToggleTransitionBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 546 · function

```
void FStateTreeViewModel::ToggleTransitionBreakpoint(const TConstArrayView<TNotNull<const FStateTreeTransition * >> Transitions,const ECheckBoxState ToggledState)
```

AST · строки 546–569

```
548 Объявляет — UStateTreeEditorData* EditorData = TreeDataWeak.Get();
549 Если (EditorData == nullptr)
551   Завершает вызов без значения
554 Объявляет — const FScopedTransaction Transaction(LOCTEXT("TransitionBreakpointToggled", "Transition Breakpoint Toggled"));
555 Вызывает EditorData->Modify(/*bAlwaysMarkDirty*/false)
557 Перебор — for (const FStateTreeTransition* Transition : Transitions)
559   Объявляет — const bool bHasBreakpoint = EditorData->HasBreakpoint(Transition->ID, EStateTreeBreakpointType::OnTransition);
560   Если (ToggledState == ECheckBoxState::Checked && bHasBreakpoint == false)
562     Вызывает EditorData->AddBreakpoint(Transition->ID, EStateTreeBreakpointType::OnTransition)
564   Иначе
564     Если (ToggledState == ECheckBoxState::Unchecked && bHasBreakpoint)
566       Вызывает EditorData->RemoveBreakpoint(Transition->ID, EStateTreeBreakpointType::OnTransition)
```

<a id="sym-750288"></a>

## FStateTreeViewModel::HasBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 571 · function

```
bool FStateTreeViewModel::HasBreakpoint(const FGuid ID,const EStateTreeBreakpointType Type)
```

AST · строки 571–579

```
573 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
575   Возвращает TreeData->HasBreakpoint(ID, Type)
578 Возвращает false
```

<a id="sym-750289"></a>

## FStateTreeViewModel::CanProcessBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 581 · function

```
bool FStateTreeViewModel::CanProcessBreakpoints() const
```

AST · строки 581–584

```
583 Возвращает Debugger.Get().CanProcessBreakpoints()
```

<a id="sym-750290"></a>

## FStateTreeViewModel::CanAddStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 586 · function

```
bool FStateTreeViewModel::CanAddStateBreakpoint(const EStateTreeBreakpointType Type) const
```

AST · строки 586–611

```
588 Если (!CanProcessBreakpoints())
590   Возвращает false
593 Объявляет — const UStateTreeEditorData* EditorData = TreeDataWeak.Get();
594 Если (!ensure(EditorData != nullptr))
596   Возвращает false
599 Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : SelectedStates)
601   Если (const UStateTreeState* State = WeakState.Get())
603     Если (EditorData->HasBreakpoint(State->ID, Type) == false)
605       Возвращает true
610 Возвращает false
```

<a id="sym-750291"></a>

## FStateTreeViewModel::CanRemoveStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 613 · function

```
bool FStateTreeViewModel::CanRemoveStateBreakpoint(const EStateTreeBreakpointType Type) const
```

AST · строки 613–633

```
615 Объявляет — const UStateTreeEditorData* EditorData = TreeDataWeak.Get();
616 Если (!ensure(EditorData != nullptr))
618   Возвращает false
621 Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : SelectedStates)
623   Если (const UStateTreeState* State = WeakState.Get())
625     Если (EditorData->HasBreakpoint(State->ID, Type))
627       Возвращает true
632 Возвращает false
```

<a id="sym-750292"></a>

## FStateTreeViewModel::GetStateBreakpointCheckState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 636 · function

```
ECheckBoxState FStateTreeViewModel::GetStateBreakpointCheckState(const EStateTreeBreakpointType Type) const
```

AST · строки 636–657

```
638 Объявляет — const bool bCanAdd = CanAddStateBreakpoint(Type);
639 Объявляет — const bool bCanRemove = CanRemoveStateBreakpoint(Type);
640 Если (bCanAdd && bCanRemove)
642   Возвращает ECheckBoxState::Undetermined
645 Если (bCanRemove)
647   Возвращает ECheckBoxState::Checked
650 Если (bCanAdd)
652   Возвращает ECheckBoxState::Unchecked
656 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-750293"></a>

## FStateTreeViewModel::HandleEnableStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 659 · function

```
void FStateTreeViewModel::HandleEnableStateBreakpoint(EStateTreeBreakpointType Type)
```

AST · строки 659–710

```
661 Объявляет — TArray<UStateTreeState*> ValidatedSelectedStates;
662 Вызывает GetSelectedStates(ValidatedSelectedStates)
663 Если (ValidatedSelectedStates.IsEmpty())
665   Завершает вызов без значения
668 Объявляет — UStateTreeEditorData* EditorData = TreeDataWeak.Get();
669 Если (!ensure(EditorData != nullptr))
671   Завершает вызов без значения
674 Объявляет — TBitArray<> HasBreakpoint;
675 Вызывает HasBreakpoint.Reserve(ValidatedSelectedStates.Num())
676 Перебор — for (const UStateTreeState* SelectedState : ValidatedSelectedStates)
678   Вызывает HasBreakpoint.Add(SelectedState != nullptr && EditorData->HasBreakpoint(SelectedState->ID, Type))
681 Вызывает check(HasBreakpoint.Num() == ValidatedSelectedStates.Num())
684 Если (CanAddStateBreakpoint(Type))
686   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddStateBreakpoint", "Add State Breakpoint(s)"));
687   Вызывает EditorData->Modify(/*bAlwaysMarkDirty*/false)
688   Цикл — for (int Index = 0; Index < ValidatedSelectedStates.Num(); ++Index)
690     Объявляет — const UStateTreeState* SelectedState = ValidatedSelectedStates[Index];
691     Если (HasBreakpoint[Index] == false && SelectedState != nullptr)
693       Вызывает EditorData->AddBreakpoint(SelectedState->ID, Type)
697 Иначе
697   Если (CanRemoveStateBreakpoint(Type))
699     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveStateBreakpoint", "Remove State Breakpoint(s)"));
700     Вызывает EditorData->Modify(/*bAlwaysMarkDirty*/false)
701     Цикл — for (int Index = 0; Index < ValidatedSelectedStates.Num(); ++Index)
703       Объявляет — const UStateTreeState* SelectedState = ValidatedSelectedStates[Index];
704       Если (HasBreakpoint[Index] && SelectedState != nullptr)
706         Вызывает EditorData->RemoveBreakpoint(SelectedState->ID, Type)
```

<a id="sym-750294"></a>

## FStateTreeViewModel::FindStateAssociatedToBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 712 · function

```
UStateTreeState * FStateTreeViewModel::FindStateAssociatedToBreakpoint(FStateTreeDebuggerBreakpoint Breakpoint) const
```

AST · строки 712–768

```
714 Объявляет — UStateTreeEditorData* EditorData = TreeDataWeak.Get();
715 Если (EditorData == nullptr)
717   Возвращает nullptr
719 Объявляет — const UStateTree* StateTree = GetStateTree();
720 Если (StateTree == nullptr)
722   Возвращает nullptr
725 Объявляет — UStateTreeState* StateTreeState = nullptr;
727 Если (const FStateTreeStateHandle* StateHandle = Breakpoint.ElementIdentifier.TryGet<FStateTreeStateHandle>())
729   Объявляет — const FGuid StateId = StateTree->GetStateIdFromHandle(*StateHandle);
730   Записывает в StateTreeState значение EditorData->GetMutableStateByID(StateId)
732 Иначе
732   Если (const FStateTreeDebuggerBreakpoint::FStateTreeTaskIndex* TaskIndex = Breakpoint.ElementIdentifier.TryGet<FStateTreeDebuggerBreakpoint::FStateTreeTaskIndex>())
734     Объявляет — const FGuid TaskId = StateTree->GetNodeIdFromIndex(TaskIndex->Index);
736     Вызывает EditorData->VisitHierarchy([&TaskId, &StateTreeState](UStateTreeState& State, UStateTreeState* /*ParentState*/) { for (const FStateTreeEditorNode& EditorNode : State.Tasks) { if (EditorNode.ID == TaskId) { StateTreeState = &State; return EStateTreeVisitor::Break; } } return EStateTreeVisitor::Continue; })
749   Иначе
749     Если (const FStateTreeDebuggerBreakpoint::FStateTreeTransitionIndex* TransitionIndex = Breakpoint.ElementIdentifier.TryGet<FStateTreeDebuggerBreakpoint::FStateTreeTransitionIndex>())
751       Объявляет — const FGuid TransitionId = StateTree->GetTransitionIdFromIndex(TransitionIndex->Index);
753       Вызывает EditorData->VisitHierarchy([&TransitionId, &StateTreeState](UStateTreeState& State, UStateTreeState* /*ParentState*/) { for (const FStateTreeTransition& StateTransition : State.Transitions) { if (StateTransition.ID == TransitionId) { StateTreeState = &State; return EStateTreeVisitor::Break; } } return EStateTreeVisitor::Continue; })
767 Возвращает StateTreeState
```

<a id="sym-750295"></a>

## FStateTreeViewModel::FindStateAssociatedToBreakpoint::__anon60b8972e0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 737 · function

```
FStateTreeViewModel::FindStateAssociatedToBreakpoint::__anon60b8972e0402(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 737–747

```
736 Захват лямбды — [&TaskId, &StateTreeState]
738 Перебор — for (const FStateTreeEditorNode& EditorNode : State.Tasks)
740   Если (EditorNode.ID == TaskId)
742     Записывает в StateTreeState значение &State
743     Возвращает EStateTreeVisitor::Break
746 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750296"></a>

## FStateTreeViewModel::FindStateAssociatedToBreakpoint::__anon60b8972e0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 754 · function

```
FStateTreeViewModel::FindStateAssociatedToBreakpoint::__anon60b8972e0502(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 754–764

```
753 Захват лямбды — [&TransitionId, &StateTreeState]
755 Перебор — for (const FStateTreeTransition& StateTransition : State.Transitions)
757   Если (StateTransition.ID == TransitionId)
759     Записывает в StateTreeState значение &State
760     Возвращает EStateTreeVisitor::Break
763 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750297"></a>

## FStateTreeViewModel::HandleBreakpointsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 770 · function

```
void FStateTreeViewModel::HandleBreakpointsChanged(const UStateTree & StateTree)
```

AST · строки 770–776

```
772 Если (GetStateTree() == &StateTree)
774   Вызывает RefreshDebuggerBreakpoints()
```

<a id="sym-750298"></a>

## FStateTreeViewModel::HandlePostCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 778 · function

```
void FStateTreeViewModel::HandlePostCompile(const UStateTree & StateTree)
```

AST · строки 778–784

```
780 Если (GetStateTree() == &StateTree)
782   Вызывает RefreshDebuggerBreakpoints()
```

<a id="sym-750299"></a>

## FStateTreeViewModel::RemoveAllBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 786 · function

```
void FStateTreeViewModel::RemoveAllBreakpoints()
```

AST · строки 786–794

```
788 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
790   Вызывает Debugger->ClearAllBreakpoints()
792   Вызывает TreeData->RemoveAllBreakpoints()
```

<a id="sym-750300"></a>

## FStateTreeViewModel::RefreshDebuggerBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 796 · function

```
void FStateTreeViewModel::RefreshDebuggerBreakpoints()
```

AST · строки 796–832

```
798 Объявляет — const UStateTree* StateTree = GetStateTree();
799 Объявляет — const UStateTreeEditorData* TreeData = TreeDataWeak.Get();
800 Если (StateTree != nullptr && TreeData != nullptr)
802   Вызывает Debugger->ClearAllBreakpoints()
804   Перебор — for (const FStateTreeEditorBreakpoint& Breakpoint : TreeData->Breakpoints)
807     Объявляет — const FStateTreeIndex16 Index = StateTree->GetNodeIndexFromId(Breakpoint.ID);
808     Если (Index.IsValid())
810       Вызывает Debugger->SetTaskBreakpoint(Index, Breakpoint.BreakpointType)
812     Иначе
815       Объявляет — FStateTreeStateHandle StateHandle = StateTree->GetStateHandleFromId(Breakpoint.ID);
816       Если (StateHandle.IsValid())
818         Вызывает Debugger->SetStateBreakpoint(StateHandle, Breakpoint.BreakpointType)
820       Иначе
823         Объявляет — const FStateTreeIndex16 TransitionIndex = StateTree->GetTransitionIndexFromId(Breakpoint.ID);
824         Если (TransitionIndex.IsValid())
826           Вызывает Debugger->SetTransitionBreakpoint(TransitionIndex, Breakpoint.BreakpointType)
```

<a id="sym-750301"></a>

## FStateTreeViewModel::NotifyAssetChangedExternally

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 836 · function

```
void FStateTreeViewModel::NotifyAssetChangedExternally() const
```

Передаёт управление OnAssetChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 836–839

```
838 Вызывает OnAssetChanged.Broadcast()
```

<a id="sym-750302"></a>

## FStateTreeViewModel::NotifyStatesChangedExternally

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 841 · function

```
void FStateTreeViewModel::NotifyStatesChangedExternally(const TSet<UStateTreeState * > & ChangedStates,const FPropertyChangedEvent & PropertyChangedEvent) const
```

Передаёт управление OnStatesChanged.Broadcast с аргументами ChangedStates, PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает OnStatesChanged.Broadcast(ChangedStates, PropertyChangedEvent)
```

<a id="sym-750303"></a>

## FStateTreeViewModel::GetSubTrees

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 846 · function

```
TArray<TObjectPtr<UStateTreeState>> * FStateTreeViewModel::GetSubTrees() const
```

AST · строки 846–850

```
848 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
849 Возвращает TreeData != nullptr ? &TreeData->SubTrees : nullptr
```

<a id="sym-750304"></a>

## FStateTreeViewModel::GetSubTreeCount

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 852 · function

```
int32 FStateTreeViewModel::GetSubTreeCount() const
```

AST · строки 852–856

```
854 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
855 Возвращает TreeData != nullptr ? TreeData->SubTrees.Num() : 0
```

<a id="sym-750305"></a>

## FStateTreeViewModel::GetSubTrees

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 858 · function

```
void FStateTreeViewModel::GetSubTrees(TArray<TWeakObjectPtr<UStateTreeState>> & OutSubtrees) const
```

AST · строки 858–868

```
860 Вызывает OutSubtrees.Reset()
861 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
863   Перебор — for (UStateTreeState* Subtree : TreeData->SubTrees)
865     Вызывает OutSubtrees.Add(Subtree)
```

<a id="sym-750306"></a>

## FStateTreeViewModel::GetLinkStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 870 · function

```
void FStateTreeViewModel::GetLinkStates(FGuid StateID,TArray<FGuid> & LinkingIn,TArray<FGuid> & LinkedOut) const
```

AST · строки 870–913

```
872 Объявляет — const UStateTreeState* State = GetStateByID(StateID);
873 Если (State == nullptr)
875   Завершает вызов без значения
878 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
880   Вызывает TreeData->VisitHierarchy([&LinkingIn, &LinkedOut, StateID = State->ID](UStateTreeState& State, UStateTreeState* ParentState) { if (State.ID == StateID) { return EStateTreeVisitor::Continue; } if (State.Type == EStateTreeStateType::Linked && StateID == State.LinkedSubtree.ID) { LinkingIn.AddUnique(State.ID); } else { for (const FStateTreeTransition& Transition : State.Transitions) { if (Transition.State.ID == StateID) { LinkingIn.AddUnique(State.ID); } } } return EStateTreeVisitor::Continue; })
903   Если (State->Type == EStateTreeStateType::Linked)
905     Вызывает LinkedOut.AddUnique(State->LinkedSubtree.ID)
908   Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
910     Вызывает LinkedOut.AddUnique(Transition.State.ID)
```

<a id="sym-750307"></a>

## FStateTreeViewModel::GetLinkStates::__anon60b8972e0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 881 · function

```
FStateTreeViewModel::GetLinkStates::__anon60b8972e0602(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 881–901

```
880 Захват лямбды — [&LinkingIn, &LinkedOut, StateID = State->ID]
882 Если (State.ID == StateID)
884   Возвращает EStateTreeVisitor::Continue
886 Если (State.Type == EStateTreeStateType::Linked && StateID == State.LinkedSubtree.ID)
888   Вызывает LinkingIn.AddUnique(State.ID)
890 Иначе
892   Перебор — for (const FStateTreeTransition& Transition : State.Transitions)
894     Если (Transition.State.ID == StateID)
896       Вызывает LinkingIn.AddUnique(State.ID)
900 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750308"></a>

## FStateTreeViewModel::GetTransitionToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 915 · function

```
UStateTreeState * FStateTreeViewModel::GetTransitionToState(TNotNull<const UStateTreeState * > TransitionOwningState,const FGuid TransitionID) const
```

AST · строки 915–942

```
917 Объявляет — const FStateTreeTransition* Transition = TransitionOwningState->GetTransitionByID(TransitionID);
918 Вызывает ensure(Transition)
919 Если (Transition == nullptr)
921   Возвращает nullptr
924 Выбор ветви — switch (Transition->State.LinkType)
926   Ветка EStateTreeTransitionType::GotoState
927     Возвращает GetMutableStateByID(Transition->State.ID)
928   Ветка EStateTreeTransitionType::Parent
929     Возвращает TransitionOwningState->Parent ? TransitionOwningState->Parent.Get() : nullptr
930   Ветка EStateTreeTransitionType::NextState
931   Ветка EStateTreeTransitionType::NextSelectableState
932     Возвращает TransitionOwningState->GetNextSelectableSiblingState()
933   Ветка EStateTreeTransitionType::NextParent
934   Ветка EStateTreeTransitionType::NextSelectableParent
935     Возвращает TransitionOwningState->Parent ? TransitionOwningState->Parent->GetNextSelectableSiblingState() : nullptr
936   Ветка EStateTreeTransitionType::None
937   Ветка EStateTreeTransitionType::Succeeded
938   Ветка EStateTreeTransitionType::Failed
939   Ветка default
940     Возвращает nullptr
```

<a id="sym-750309"></a>

## FStateTreeViewModel::PostUndo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 944 · function

```
void FStateTreeViewModel::PostUndo(bool bSuccess)
```

AST · строки 944–953

```
947 Вызывает NotifyAssetChangedExternally()
949 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
951   Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750310"></a>

## FStateTreeViewModel::PostRedo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 955 · function

```
void FStateTreeViewModel::PostRedo(bool bSuccess)
```

AST · строки 955–963

```
957 Вызывает NotifyAssetChangedExternally()
959 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
961   Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750311"></a>

## FStateTreeViewModel::ClearSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 965 · function

```
void FStateTreeViewModel::ClearSelection()
```

AST · строки 965–977

```
967 Если (SelectedStates.IsEmpty())
969   Завершает вызов без значения
972 Вызывает SelectedStates.Reset()
974 Объявляет — const TArray<TWeakObjectPtr<UStateTreeState>> SelectedStatesArr;
975 Записывает в LastSelectedState значение FGuid()
976 Вызывает OnSelectionChanged.Broadcast(SelectedStatesArr)
```

<a id="sym-750312"></a>

## FStateTreeViewModel::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 979 · function

```
void FStateTreeViewModel::SetSelection(UStateTreeState * Selected)
```

AST · строки 979–994

```
981 Если (SelectedStates.Num() == 1 && SelectedStates.Contains(Selected))
983   Завершает вызов без значения
986 Вызывает SelectedStates.Reset()
987 Если (Selected != nullptr)
989   Вызывает SelectedStates.Add(Selected)
992 Записывает в LastSelectedState значение Selected ? Selected->ID : FGuid()
993 Вызывает OnSelectionChanged.Broadcast({ Selected })
```

<a id="sym-750313"></a>

## FStateTreeViewModel::DeleteNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 996 · function

```
void FStateTreeViewModel::DeleteNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

AST · строки 996–1039

```
998 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1000   Если (UStateTreeState* OwnerState = State.Get())
1002     Объявляет — const UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, OwnerState, ID);
1004     Если (!StateNodeHandle.IsValid())
1006       Завершает вызов без значения
1009     Объявляет — auto DeleteFunc = [&StateNodeHandle](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { StateNodeHandle.EditorData->Modify(); if (StateNodeHandle.IsTransition()) { StateNodeHandle.GetTransitionArray().RemoveAt(StateNodeHandle.GetNodeIndex()); } else { StateNodeHandle.GetEditorNodeArray().RemoveAt(StateNodeHandle.GetNodeIndex()); } InEditorData->RemoveInvalidBindings(); };
1025     Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("DeleteNodeTransaction", "Delete Node"), StateNodeHandle.OwnerState, StateNodeHandle.EditorData, StateNodeHandle.GetNodePath(), DeleteFunc, StateNodeHandle.GetNodeIndex(), EPropertyChangeType::ArrayRemove)
1035     Вызывает OnStateNodesChanged.Broadcast(OwnerState)
1036     Вызывает UStateTreeEditingSubsystem::MarkAsModified(EditorData->GetTypedOuter<UStateTree>())
```

<a id="sym-750314"></a>

## FStateTreeViewModel::DeleteNode::__anon60b8972e0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1010 · function

```
FStateTreeViewModel::DeleteNode::__anon60b8972e0702(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 1010–1023

```
1009 Захват лямбды — [&StateNodeHandle]
1011 Вызывает StateNodeHandle.EditorData->Modify()
1013 Если (StateNodeHandle.IsTransition())
1015   Вызывает StateNodeHandle.GetTransitionArray().RemoveAt(StateNodeHandle.GetNodeIndex())
1017 Иначе
1019   Вызывает StateNodeHandle.GetEditorNodeArray().RemoveAt(StateNodeHandle.GetNodeIndex())
1022 Вызывает InEditorData->RemoveInvalidBindings()
```

<a id="sym-750315"></a>

## FStateTreeViewModel::DeleteAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1041 · function

```
void FStateTreeViewModel::DeleteAllNodes(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

AST · строки 1041–1084

```
1043 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1045   Если (UStateTreeState* OwnerState = State.Get())
1047     Объявляет — UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, OwnerState, ID);
1049     Если (!StateNodeHandle.IsValid())
1051       Завершает вызов без значения
1054     Объявляет — auto DeleteAllFunc = [&StateNodeHandle](const TNotNull<UStateTreeState*> InOwnerState, const TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { StateNodeHandle.EditorData->Modify(); if (StateNodeHandle.IsTransition()) { StateNodeHandle.GetTransitionArray().Empty(); } else { StateNodeHandle.GetEditorNodeArray().Empty(); } InEditorData->RemoveInvalidBindings(); };
1070     Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("DeleteAllNodesTransaction", "Delete All Nodes"), StateNodeHandle.OwnerState, StateNodeHandle.EditorData, StateNodeHandle.GetNodePath(), DeleteAllFunc, INDEX_NONE, // Pass Invalid Index to Array Clear Op EPropertyChangeType::ArrayClear)
1080     Вызывает OnStateNodesChanged.Broadcast(OwnerState)
1081     Вызывает UStateTreeEditingSubsystem::MarkAsModified(EditorData->GetTypedOuter<UStateTree>())
```

<a id="sym-750316"></a>

## FStateTreeViewModel::DeleteAllNodes::__anon60b8972e0802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1055 · function

```
FStateTreeViewModel::DeleteAllNodes::__anon60b8972e0802(const TNotNull<UStateTreeState*> InOwnerState, const TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 1055–1068

```
1054 Захват лямбды — [&StateNodeHandle]
1056 Вызывает StateNodeHandle.EditorData->Modify()
1058 Если (StateNodeHandle.IsTransition())
1060   Вызывает StateNodeHandle.GetTransitionArray().Empty()
1062 Иначе
1064   Вызывает StateNodeHandle.GetEditorNodeArray().Empty()
1067 Вызывает InEditorData->RemoveInvalidBindings()
```

<a id="sym-750317"></a>

## FStateTreeViewModel::CopyNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1086 · function

```
void FStateTreeViewModel::CopyNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

AST · строки 1086–1111

```
1088 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1090   Если (UStateTreeState* OwnerState = State.Get())
1092     Объявляет — UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, OwnerState, ID);
1094     Если (!StateNodeHandle.IsValid())
1096       Завершает вызов без значения
1099     Объявляет — UE::StateTreeEditor::FClipboardEditorData ClipboardEditorData;
1100     Если (StateNodeHandle.IsTransition())
1102       Вызывает ClipboardEditorData.Append(EditorData, TConstArrayView<FStateTreeTransition>(&StateNodeHandle.GetTransition(), 1))
1104     Иначе
1106       Вызывает ClipboardEditorData.Append(EditorData, TConstArrayView<FStateTreeEditorNode>(&StateNodeHandle.GetEditorNode(), 1))
1108     Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(ClipboardEditorData)
```

<a id="sym-750318"></a>

## FStateTreeViewModel::CopyAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1113 · function

```
void FStateTreeViewModel::CopyAllNodes(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

AST · строки 1113–1139

```
1115 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1117   Если (UStateTreeState* OwnerState = State.Get())
1119     Объявляет — UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, OwnerState, ID);
1121     Если (!StateNodeHandle.IsValid())
1123       Завершает вызов без значения
1126     Объявляет — UE::StateTreeEditor::FClipboardEditorData ClipboardEditorData;
1127     Если (StateNodeHandle.IsTransition())
1129       Вызывает ClipboardEditorData.Append(EditorData, StateNodeHandle.GetTransitionArray())
1131     Иначе
1133       Вызывает ClipboardEditorData.Append(EditorData, StateNodeHandle.GetEditorNodeArray())
1136     Вызывает UE::StateTreeEditor::ExportTextAsClipboardEditorData(ClipboardEditorData)
```

<a id="sym-750319"></a>

## FStateTreeViewModel::PasteNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1141 · function

```
void FStateTreeViewModel::PasteNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

AST · строки 1141–1248

```
1143 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1145   Если (UStateTreeState* OwnerState = State.Get())
1147     Объявляет — UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, OwnerState, ID);
1149     Если (!StateNodeHandle.IsValid())
1151       Завершает вызов без значения
1154     Объявляет — const UScriptStruct* TargetType = nullptr;
1155     Если (StateNodeHandle.IsTransition())
1157       Записывает в TargetType значение TBaseStructure<FStateTreeTransition>::Get()
1159     Иначе
1161       Объявляет — static const UScriptStruct* TaskBaseStruct = FStateTreeTaskBase::StaticStruct();
1162       Объявляет — static const UScriptStruct* ConditionBaseStruct = FStateTreeConditionBase::StaticStruct();
1163       Объявляет — static const UScriptStruct* ConsiderationBaseStruct = FStateTreeConsiderationBase::StaticStruct();
1165       Объявляет — const UScriptStruct* BaseNodeScriptStruct = nullptr;
1166       Объявляет — const UScriptStruct* NodeScriptStruct = StateNodeHandle.GetEditorNode().GetNode().GetScriptStruct();
1167       Если (NodeScriptStruct->IsChildOf(TaskBaseStruct))
1169         Записывает в BaseNodeScriptStruct значение TaskBaseStruct
1171       Иначе
1171         Если (NodeScriptStruct->IsChildOf(ConditionBaseStruct))
1173           Записывает в BaseNodeScriptStruct значение ConditionBaseStruct
1175         Иначе
1175           Если (NodeScriptStruct->IsChildOf(ConsiderationBaseStruct))
1177             Записывает в BaseNodeScriptStruct значение ConsiderationBaseStruct
1180       Записывает в TargetType значение BaseNodeScriptStruct
1183     Объявляет — UE::StateTreeEditor::FClipboardEditorData ClipboardEditorData;
1184     Объявляет — const bool bSucceeded = UE::StateTreeEditor::ImportTextAsClipboardEditorData(TargetType, EditorData, OwnerState, ClipboardEditorData);
1186     Если (!bSucceeded)
1188       Завершает вызов без значения
1191     Если (StateNodeHandle.IsTransition() && ClipboardEditorData.GetTransitionsInBuffer().IsEmpty())
1193       Завершает вызов без значения
1196     Если (!StateNodeHandle.IsTransition() && ClipboardEditorData.GetEditorNodesInBuffer().IsEmpty())
1198       Завершает вызов без значения
1201     Объявляет — auto PasteFunc = [&StateNodeHandle, &ClipboardEditorData](const TNotNull<UStateTreeState*> InOwnerState, const TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { auto PasteFuncInternal = [InEditorData, &ClipboardEditorData]<typename T>(TArray<T>& Dest, TArrayView<T> Source, int32 DestIndex) requires std::is_same_v<T, FStateTreeEditorNode> || std::is_same_v<T, FStateTreeTransition> { check(Source.Num()); const int32 DestStartIndex = DestIndex; Dest[DestIndex++] = MoveTemp(Source[0]); Dest.InsertUninitialized(DestIndex, Source.Num() - 1); for (int32 SourceIndex = 1; SourceIndex < Source.Num(); SourceIndex++, DestIndex++) { new (Dest.GetData() + DestIndex) T(MoveTemp(Source[SourceIndex])); } for (FStateTreePropertyPathBinding& Binding : ClipboardEditorData.GetBindingsInBuffer()) { InEditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding)); } }; InEditorData->Modify(); if (StateNodeHandle.IsTransition()) { PasteFuncInternal(StateNodeHandle.GetTransitionArray(), ClipboardEditorData.GetTransitionsInBuffer(), StateNodeHandle.GetNodeIndex()); } else { PasteFuncInternal(StateNodeHandle.GetEditorNodeArray(), ClipboardEditorData.GetEditorNodesInBuffer(), StateNodeHandle.GetNodeIndex()); } };
1235     Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("PasteNodeTransaction", "Paste Node"), StateNodeHandle.OwnerState, StateNodeHandle.EditorData, StateNodeHandle.GetNodePath(), PasteFunc, INDEX_NONE, // Value Set Op, skip the index EPropertyChangeType::ValueSet)
1244     Вызывает OnStateNodesChanged.Broadcast(OwnerState)
1245     Вызывает UStateTreeEditingSubsystem::MarkAsModified(EditorData->GetTypedOuter<UStateTree>())
```

<a id="sym-750320"></a>

## FStateTreeViewModel::PasteNode::__anon60b8972e0902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1202 · function

```
FStateTreeViewModel::PasteNode::__anon60b8972e0902(const TNotNull<UStateTreeState*> InOwnerState, const TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 1202–1233

```
1201 Захват лямбды — [&StateNodeHandle, &ClipboardEditorData]
1203 Объявляет — auto PasteFuncInternal = [InEditorData, &ClipboardEditorData]<typename T>(TArray<T>& Dest, TArrayView<T> Source, int32 DestIndex) requires std::is_same_v<T, FStateTreeEditorNode> || std::is_same_v<T, FStateTreeTransition> { check(Source.Num()); const int32 DestStartIndex = DestIndex; Dest[DestIndex++] = MoveTemp(Source[0]); Dest.InsertUninitialized(DestIndex, Source.Num() - 1); for (int32 SourceIndex = 1; SourceIndex < Source.Num(); SourceIndex++, DestIndex++) { new (Dest.GetData() + DestIndex) T(MoveTemp(Source[SourceIndex])); } for (FStateTreePropertyPathBinding& Binding : ClipboardEditorData.GetBindingsInBuffer()) { InEditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding)); } };
1223 Вызывает InEditorData->Modify()
1225 Если (StateNodeHandle.IsTransition())
1227   Вызывает PasteFuncInternal(StateNodeHandle.GetTransitionArray(), ClipboardEditorData.GetTransitionsInBuffer(), StateNodeHandle.GetNodeIndex())
1229 Иначе
1231   Вызывает PasteFuncInternal(StateNodeHandle.GetEditorNodeArray(), ClipboardEditorData.GetEditorNodesInBuffer(), StateNodeHandle.GetNodeIndex())
```

<a id="sym-750321"></a>

## FStateTreeViewModel::PasteNodesToSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1250 · function

```
void FStateTreeViewModel::PasteNodesToSelectedStates()
```

AST · строки 1250–1255

```
1252 Объявляет — TArray<UStateTreeState*> CurrentlySelectedStates;
1253 Вызывает GetSelectedStates(CurrentlySelectedStates)
1254 Вызывает PasteNodesToStates(CurrentlySelectedStates)
```

<a id="sym-750322"></a>

## FStateTreeViewModel::PasteNodesToStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1257 · function

```
void FStateTreeViewModel::PasteNodesToStates(TConstArrayView<UStateTreeState * > States)
```

AST · строки 1257–1294

```
1259 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1261   Если (!States.IsEmpty())
1263     Объявляет — using namespace UE::StateTreeEditor;
1264     Объявляет — TArray<FClipboardEditorData, TInlineAllocator<4>> Clipboards;
1265     Вызывает Clipboards.AddDefaulted(States.Num())
1267     Цикл — for (int32 Idx = 0; Idx < States.Num(); ++Idx)
1269       Объявляет — FClipboardEditorData& Clipboard = Clipboards[Idx];
1272       Объявляет — constexpr const UScriptStruct* TargetType = nullptr;
1273       Вызывает ImportTextAsClipboardEditorData(TargetType, EditorData, States[Idx], Clipboard)
1275       Если (!Clipboard.IsValid())
1277         Завершает вызов без значения
1281     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PasteNodesToSelectedStatesTransaction", "Paste Nodes To Selected States"));
1282     Вызывает EditorData->Modify()
1284     Цикл — for (int32 Idx = 0; Idx < States.Num(); ++Idx)
1286       Объявляет — UStateTreeState* SelectedState = States[Idx];
1288       Вызывает SelectedState->Modify()
1290       Вызывает PasteNodesToState(EditorData, SelectedState, Clipboards[Idx])
```

<a id="sym-750323"></a>

## FStateTreeViewModel::MoveNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1296 · function

```
void FStateTreeViewModel::MoveNode(TWeakObjectPtr<UStateTreeState> From,TWeakObjectPtr<UStateTreeState> To,const FGuid & ID)
```

AST · строки 1296–1372

```
1298 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1300   Объявляет — UStateTreeState* FromState = From.Get();
1301   Объявляет — UStateTreeState* ToState = To.Get();
1302   Если (FromState && ToState)
1304     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("MoveNodeTransaction", "Move Node To New State"));
1305     Объявляет — const UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, FromState, ID);
1306     Если (!StateNodeHandle.IsValid())
1308       Завершает вызов без значения
1311     Вызывает FromState->Modify()
1312     Вызывает ToState->Modify()
1313     Вызывает StateNodeHandle.EditorData->Modify()
1315     Если (StateNodeHandle.IsTransition())
1317       Объявляет — FStateTreeTransition& Transition = StateNodeHandle.GetTransitionArray()[StateNodeHandle.GetNodeIndex()];
1318       Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("MoveNodeToState", "Move Node To State"), ToState, EditorData, TEXT("Transitions"), [&Transition](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { InOwnerState->Transitions.Add(MoveTemp(Transition)); }, INDEX_NONE, EPropertyChangeType::ValueSet)
1329       Вызывает DeleteNode(From, ID)
1331     Иначе
1333       Объявляет — TArray<FStateTreeEditorNode>* TargetArray = nullptr;
1334       Объявляет — const UScriptStruct* NodeType = StateNodeHandle.GetEditorNode().GetNode().GetScriptStruct();
1335       Объявляет — FString RelativeNodePath;
1336       Если (NodeType->IsChildOf<FStateTreeTaskBase>())
1338         Записывает в TargetArray значение &ToState->Tasks
1339         Записывает в RelativeNodePath значение "Tasks"
1341       Иначе
1341         Если (NodeType->IsChildOf<FStateTreeConditionBase>())
1343           Записывает в TargetArray значение &ToState->EnterConditions
1344           Записывает в RelativeNodePath значение "EnterConditions"
1346         Иначе
1346           Если (NodeType->IsChildOf<FStateTreeConsiderationBase>())
1348             Записывает в TargetArray значение &ToState->Considerations
1349             Записывает в RelativeNodePath значение "Considerations"
1352       Объявляет — FStateTreeEditorNode& EditorNode = StateNodeHandle.GetEditorNodeArray()[StateNodeHandle.GetNodeIndex()];
1353       Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("MoveNodeToState", "Move Node To State"), ToState, EditorData, RelativeNodePath, [&TargetArray, &EditorNode](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { TargetArray->Add(MoveTemp(EditorNode)); }, INDEX_NONE, EPropertyChangeType::ValueSet)
1364       Вызывает DeleteNode(From, ID)
1367     Вызывает OnStateNodesChanged.Broadcast(FromState)
1368     Вызывает OnStateNodesChanged.Broadcast(ToState)
1369     Вызывает UStateTreeEditingSubsystem::MarkAsModified(EditorData->GetTypedOuter<UStateTree>())
```

<a id="sym-750324"></a>

## FStateTreeViewModel::MoveNode::__anon60b8972e0a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1324 · function

```
FStateTreeViewModel::MoveNode::__anon60b8972e0a02(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 1324–1326

```
1323 Захват лямбды — [&Transition]
1325 Вызывает InOwnerState->Transitions.Add(MoveTemp(Transition))
```

<a id="sym-750325"></a>

## FStateTreeViewModel::MoveNode::__anon60b8972e0b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1359 · function

```
FStateTreeViewModel::MoveNode::__anon60b8972e0b02(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 1359–1361

```
1358 Захват лямбды — [&TargetArray, &EditorNode]
1360 Вызывает TargetArray->Add(MoveTemp(EditorNode))
```

<a id="sym-750326"></a>

## FStateTreeViewModel::DuplicateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1374 · function

```
void FStateTreeViewModel::DuplicateNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

AST · строки 1374–1455

```
1376 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
1378   Если (UStateTreeState* OwnerState = State.Get())
1380     Объявляет — UE::StateTree::Editor::Private::FStateTreeStateNodeEditorHandle StateNodeHandle(EditorData, OwnerState, ID);
1382     Если (!StateNodeHandle.IsValid())
1384       Завершает вызов без значения
1387     Объявляет — auto DuplicateFunc = [&StateNodeHandle](const TNotNull<UStateTreeState*> InOwnerState, const TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { int32 DestIndex = StateNodeHandle.GetNodeIndex(); UE::StateTreeEditor::FClipboardEditorData Clipboard; auto DuplicateFuncInternal = [InEditorData, &Clipboard]<typename T>(TArray<T>& Dest, int32 Index, TArrayView<T> Source) requires std::is_same_v<T, FStateTreeEditorNode> || std::is_same_v<T, FStateTreeTransition> { check(Source.Num()); Dest.InsertUninitialized(Index, Source.Num()); T* BaseAddress = Dest.GetData() + Index; for (int32 SourceIdx = 0; SourceIdx < Source.Num(); ++SourceIdx) { ::new (BaseAddress + SourceIdx) T(MoveTemp(Source[SourceIdx])); } for (FStateTreePropertyPathBinding& Binding : Clipboard.GetBindingsInBuffer()) { InEditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding)); } }; InEditorData->Modify(); if (StateNodeHandle.IsTransition()) { FStateTreeTransition& SourceTransition = StateNodeHandle.GetTransition(); Clipboard.Append(InEditorData, TConstArrayView<FStateTreeTransition>(&SourceTransition, 1)); Clipboard.ProcessBuffer(nullptr, InEditorData, InOwnerState); if (!Clipboard.IsValid()) { return; } DuplicateFuncInternal(StateNodeHandle.GetTransitionArray(), DestIndex, Clipboard.GetTransitionsInBuffer()); } else { FStateTreeEditorNode& SourceEditorNode = StateNodeHandle.GetEditorNode(); Clipboard.Append(InEditorData, TConstArrayView<FStateTreeEditorNode>(&SourceEditorNode, 1)); Clipboard.ProcessBuffer(nullptr, InEditorData, InOwnerState); if (!Clipboard.IsValid()) { return; } DuplicateFuncInternal(StateNodeHandle.GetEditorNodeArray(), DestIndex, Clipboard.GetEditorNodesInBuffer()); } };
1442     Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("DuplicateNodeTransaction", "Duplicate Node"), StateNodeHandle.OwnerState, StateNodeHandle.EditorData, StateNodeHandle.GetNodePath(), DuplicateFunc, StateNodeHandle.GetNodeIndex(), EPropertyChangeType::Duplicate)
1451     Вызывает OnStateNodesChanged.Broadcast(OwnerState)
1452     Вызывает UStateTreeEditingSubsystem::MarkAsModified(EditorData->GetTypedOuter<UStateTree>())
```

<a id="sym-750327"></a>

## FStateTreeViewModel::DuplicateNode::__anon60b8972e0c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1388 · function

```
FStateTreeViewModel::DuplicateNode::__anon60b8972e0c02(const TNotNull<UStateTreeState*> InOwnerState, const TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 1388–1440

```
1387 Захват лямбды — [&StateNodeHandle]
1389 Объявляет — int32 DestIndex = StateNodeHandle.GetNodeIndex();
1390 Объявляет — UE::StateTreeEditor::FClipboardEditorData Clipboard;
1392 Объявляет — auto DuplicateFuncInternal = [InEditorData, &Clipboard]<typename T>(TArray<T>& Dest, int32 Index, TArrayView<T> Source) requires std::is_same_v<T, FStateTreeEditorNode> || std::is_same_v<T, FStateTreeTransition> { check(Source.Num()); Dest.InsertUninitialized(Index, Source.Num()); T* BaseAddress = Dest.GetData() + Index; for (int32 SourceIdx = 0; SourceIdx < Source.Num(); ++SourceIdx) { ::new (BaseAddress + SourceIdx) T(MoveTemp(Source[SourceIdx])); } for (FStateTreePropertyPathBinding& Binding : Clipboard.GetBindingsInBuffer()) { InEditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding)); } };
1410 Вызывает InEditorData->Modify()
1412 Если (StateNodeHandle.IsTransition())
1414   Объявляет — FStateTreeTransition& SourceTransition = StateNodeHandle.GetTransition();
1416   Вызывает Clipboard.Append(InEditorData, TConstArrayView<FStateTreeTransition>(&SourceTransition, 1))
1417   Вызывает Clipboard.ProcessBuffer(nullptr, InEditorData, InOwnerState)
1419   Если (!Clipboard.IsValid())
1421     Завершает вызов без значения
1424   Вызывает DuplicateFuncInternal(StateNodeHandle.GetTransitionArray(), DestIndex, Clipboard.GetTransitionsInBuffer())
1426 Иначе
1428   Объявляет — FStateTreeEditorNode& SourceEditorNode = StateNodeHandle.GetEditorNode();
1430   Вызывает Clipboard.Append(InEditorData, TConstArrayView<FStateTreeEditorNode>(&SourceEditorNode, 1))
1431   Вызывает Clipboard.ProcessBuffer(nullptr, InEditorData, InOwnerState)
1433   Если (!Clipboard.IsValid())
1435     Завершает вызов без значения
1438   Вызывает DuplicateFuncInternal(StateNodeHandle.GetEditorNodeArray(), DestIndex, Clipboard.GetEditorNodesInBuffer())
```

<a id="sym-750328"></a>

## FStateTreeViewModel::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1457 · function

```
void FStateTreeViewModel::SetSelection(const TArray<TWeakObjectPtr<UStateTreeState>> & InSelectedStates)
```

AST · строки 1457–1476

```
1459 Если (SelectedStates.Num() == InSelectedStates.Num() && SelectedStates.Array() == InSelectedStates)
1461   Завершает вызов без значения
1464 Вызывает SelectedStates.Reset()
1466 Перебор — for (const TWeakObjectPtr<UStateTreeState>& State : InSelectedStates)
1468   Если (State.Get())
1470     Вызывает SelectedStates.Add(State)
1471     Записывает в LastSelectedState значение State->ID
1475 Вызывает OnSelectionChanged.Broadcast(InSelectedStates)
```

<a id="sym-750329"></a>

## FStateTreeViewModel::IsSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1478 · function

```
bool FStateTreeViewModel::IsSelected(const UStateTreeState * State) const
```

AST · строки 1478–1482

```
1480 Объявляет — const TWeakObjectPtr<UStateTreeState> WeakState = const_cast<UStateTreeState*>(State);
1481 Возвращает SelectedStates.Contains(WeakState)
```

<a id="sym-750330"></a>

## FStateTreeViewModel::IsChildOfSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1484 · function

```
bool FStateTreeViewModel::IsChildOfSelection(const UStateTreeState * State) const
```

AST · строки 1484–1502

```
1486 Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakSelectedState : SelectedStates)
1488   Если (const UStateTreeState* SelectedState = Cast<UStateTreeState>(WeakSelectedState.Get()))
1490     Если (SelectedState == State)
1492       Возвращает true
1495     Если (UE::StateTree::Editor::IsChildOf(SelectedState, State))
1497       Возвращает true
1501 Возвращает false
```

<a id="sym-750331"></a>

## FStateTreeViewModel::GetSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1504 · function

```
void FStateTreeViewModel::GetSelectedStates(TArray<UStateTreeState * > & OutSelectedStates) const
```

AST · строки 1504–1514

```
1506 Вызывает OutSelectedStates.Reset()
1507 Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : SelectedStates)
1509   Если (UStateTreeState* State = WeakState.Get())
1511     Вызывает OutSelectedStates.Add(State)
```

<a id="sym-750332"></a>

## FStateTreeViewModel::GetSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1516 · function

```
void FStateTreeViewModel::GetSelectedStates(TArray<TWeakObjectPtr<UStateTreeState>> & OutSelectedStates) const
```

AST · строки 1516–1526

```
1518 Вызывает OutSelectedStates.Reset()
1519 Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : SelectedStates)
1521   Если (WeakState.Get())
1523     Вызывает OutSelectedStates.Add(WeakState)
```

<a id="sym-750333"></a>

## FStateTreeViewModel::HasSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1528 · function

```
bool FStateTreeViewModel::HasSelection() const
```

AST · строки 1528–1531

```
1530 Возвращает SelectedStates.Num() > 0
```

<a id="sym-750334"></a>

## FStateTreeViewModel::GetLastSelectedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1533 · function

```
UStateTreeState * FStateTreeViewModel::GetLastSelectedState() const
```

Возвращает результат GetMutableStateByID с аргументами LastSelectedState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1533–1536

```
1535 Возвращает GetMutableStateByID(LastSelectedState)
```

<a id="sym-750335"></a>

## FStateTreeViewModel::BringNodeToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1538 · function

```
void FStateTreeViewModel::BringNodeToFocus(UStateTreeState * State,const FGuid NodeID)
```

AST · строки 1538–1542

```
1540 Вызывает SetSelection(State)
1541 Вызывает OnBringNodeToFocus.Broadcast(State, NodeID)
```

<a id="sym-750336"></a>

## FStateTreeViewModel::BringBindingPathToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1544 · function

```
void FStateTreeViewModel::BringBindingPathToFocus(const FPropertyBindingPath & InBindingPath)
```

AST · строки 1544–1556

```
1546 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
1548   Объявляет — UStateTreeState* BindingPathOwnerState = const_cast<UStateTreeState*>(TreeData->GetStateByStructID(InBindingPath.GetStructID()));
1549   Если (BindingPathOwnerState)
1551     Вызывает SetSelection(BindingPathOwnerState)
1554   Вызывает OnBringBindingPathToFocus.Broadcast(BindingPathOwnerState, InBindingPath)
```

<a id="sym-750337"></a>

## FStateTreeViewModel::GetViewState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1558 · function

```
UStateTreeState * FStateTreeViewModel::GetViewState() const
```

AST · строки 1558–1575

```
1560 Объявляет — UStateTreeState* ViewState = GetLastSelectedState();
1563 Если (!ViewState)
1565   Объявляет — TArray<TWeakObjectPtr<UStateTreeState>> OutSubtrees;
1566   Вызывает GetSubTrees(OutSubtrees)
1568   Если (!OutSubtrees.IsEmpty())
1570     Записывает в ViewState значение OutSubtrees[0].Get()
1574 Возвращает ViewState
```

<a id="sym-750338"></a>

## FStateTreeViewModel::GetPersistentExpandedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1577 · function

```
void FStateTreeViewModel::GetPersistentExpandedStates(TSet<TWeakObjectPtr<UStateTreeState>> & OutExpandedStates)
```

AST · строки 1577–1587

```
1579 Вызывает OutExpandedStates.Reset()
1580 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
1582   Перебор — for (UStateTreeState* SubTree : TreeData->SubTrees)
1584     Вызывает GetExpandedStatesRecursive(SubTree, OutExpandedStates)
```

<a id="sym-750339"></a>

## FStateTreeViewModel::GetExpandedStatesRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1589 · function

```
void FStateTreeViewModel::GetExpandedStatesRecursive(UStateTreeState * State,TSet<TWeakObjectPtr<UStateTreeState>> & OutExpandedStates)
```

AST · строки 1589–1599

```
1591 Если (State->bExpanded)
1593   Вызывает OutExpandedStates.Add(State)
1595 Перебор — for (UStateTreeState* Child : State->Children)
1597   Вызывает GetExpandedStatesRecursive(Child, OutExpandedStates)
```

<a id="sym-750340"></a>

## FStateTreeViewModel::SetPersistentExpandedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1602 · function

```
void FStateTreeViewModel::SetPersistentExpandedStates(TSet<TWeakObjectPtr<UStateTreeState>> & InExpandedStates)
```

AST · строки 1602–1619

```
1604 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1605 Если (TreeData == nullptr)
1607   Завершает вызов без значения
1610 Вызывает TreeData->Modify()
1612 Перебор — for (TWeakObjectPtr<UStateTreeState>& WeakState : InExpandedStates)
1614   Если (UStateTreeState* State = WeakState.Get())
1616     Записывает в State->bExpanded значение true
```

<a id="sym-750341"></a>

## FStateTreeViewModel::AddState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1622 · function

```
void FStateTreeViewModel::AddState(UStateTreeState * AfterState)
```

AST · строки 1622–1687

```
1624 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1625 Если (TreeData == nullptr)
1627   Завершает вызов без значения
1630 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddStateTransaction", "Add State"));
1632 Объявляет — UStateTreeState* NewState = NewObject<UStateTreeState>(TreeData, FName(), RF_Transactional);
1633 Объявляет — UStateTreeState* ParentState = nullptr;
1635 Если (AfterState == nullptr)
1638   Если (TreeData->SubTrees.IsEmpty())
1640     Вызывает TreeData->Modify()
1641     Вызывает TreeData->SubTrees.Add(NewState)
1643   Иначе
1645     Объявляет — UStateTreeState* RootState = TreeData->SubTrees[0];
1646     Если (ensureMsgf(RootState, TEXT("%s: Root state is empty."), *GetNameSafe(TreeData->GetOuter())))
1648       Вызывает RootState->Modify()
1649       Вызывает RootState->Children.Add(NewState)
1650       Записывает в NewState->Parent значение RootState
1651       Записывает в ParentState значение RootState
1655 Иначе
1657   Записывает в ParentState значение AfterState->Parent
1658   Если (ParentState != nullptr)
1660     Вызывает ParentState->Modify()
1662   Иначе
1664     Вызывает TreeData->Modify()
1667   Объявляет — TArray<TObjectPtr<UStateTreeState>>& ParentArray = ParentState ? ParentState->Children : TreeData->SubTrees;
1669   Объявляет — const int32 TargetIndex = ParentArray.Find(AfterState);
1670   Если (TargetIndex != INDEX_NONE)
1673     Вызывает ParentArray.Insert(NewState, TargetIndex + 1)
1674     Записывает в NewState->Parent значение ParentState
1676   Иначе
1679     Вызывает ensureMsgf(false, TEXT("%s: Failed to find specified target state %s on state %s while adding new state."), *GetNameSafe(TreeData->GetOuter()), *GetNameSafe(AfterState), *GetNameSafe(ParentState))
1680     Вызывает ParentArray.Add(NewState)
1681     Записывает в NewState->Parent значение ParentState
1685 Вызывает OnStateAdded.Broadcast(ParentState, NewState)
1686 Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750342"></a>

## FStateTreeViewModel::AddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1689 · function

```
void FStateTreeViewModel::AddChildState(UStateTreeState * ParentState)
```

AST · строки 1689–1708

```
1691 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1692 Если (TreeData == nullptr || ParentState == nullptr)
1694   Завершает вызов без значения
1697 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddChildStateTransaction", "Add Child State"));
1699 Объявляет — UStateTreeState* NewState = NewObject<UStateTreeState>(ParentState, FName(), RF_Transactional);
1701 Вызывает ParentState->Modify()
1703 Вызывает ParentState->Children.Add(NewState)
1704 Записывает в NewState->Parent значение ParentState
1706 Вызывает OnStateAdded.Broadcast(ParentState, NewState)
1707 Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750343"></a>

## FStateTreeViewModel::RenameState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1710 · function

```
void FStateTreeViewModel::RenameState(UStateTreeState * State,FName NewName)
```

AST · строки 1710–1732

```
1712 Если (State == nullptr)
1714   Завершает вызов без значения
1717 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameTransaction", "Rename"));
1718 Вызывает State->Modify()
1719 Записывает в State->Name значение NewName
1721 Объявляет — TSet<UStateTreeState*> AffectedStates;
1722 Вызывает AffectedStates.Add(State)
1724 Объявляет — FProperty* NameProperty = FindFProperty<FProperty>(UStateTreeState::StaticClass(), GET_MEMBER_NAME_CHECKED(UStateTreeState, Name));
1725 Объявляет — FPropertyChangedEvent PropertyChangedEvent(NameProperty, EPropertyChangeType::ValueSet);
1726 Вызывает NotifyStatesChangedExternally(AffectedStates, PropertyChangedEvent)
1728 Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
1730   Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750344"></a>

## FStateTreeViewModel::RemoveSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1734 · function

```
void FStateTreeViewModel::RemoveSelectedStates()
```

AST · строки 1734–1788

```
1736 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1737 Если (TreeData == nullptr)
1739   Завершает вызов без значения
1742 Объявляет — TArray<UStateTreeState*> States;
1743 Вызывает GetSelectedStates(States)
1746 Вызывает UE::StateTree::Editor::RemoveContainedChildren(States)
1748 Если (States.Num() > 0)
1750   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteStateTransaction", "Delete State"));
1752   Объявляет — TSet<UStateTreeState*> AffectedParents;
1754   Перебор — for (UStateTreeState* StateToRemove : States)
1756     Если (StateToRemove)
1758       Вызывает StateToRemove->Modify()
1760       Объявляет — UStateTreeState* ParentState = StateToRemove->Parent;
1761       Если (ParentState != nullptr)
1763         Вызывает AffectedParents.Add(ParentState)
1764         Вызывает ParentState->Modify()
1766       Иначе
1768         Вызывает AffectedParents.Add(nullptr)
1769         Вызывает TreeData->Modify()
1772       Объявляет — TArray<TObjectPtr<UStateTreeState>>& ArrayToRemoveFrom = ParentState ? ParentState->Children : TreeData->SubTrees;
1773       Объявляет — const int32 ItemIndex = ArrayToRemoveFrom.Find(StateToRemove);
1774       Если (ItemIndex != INDEX_NONE)
1776         Вызывает ArrayToRemoveFrom.RemoveAt(ItemIndex)
1777         Записывает в StateToRemove->Parent значение nullptr
1783   Вызывает OnStatesRemoved.Broadcast(AffectedParents)
1784   Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
1786   Вызывает ClearSelection()
```

<a id="sym-750345"></a>

## FStateTreeViewModel::CopySelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1790 · function

```
void FStateTreeViewModel::CopySelectedStates()
```

AST · строки 1790–1805

```
1792 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1793 Если (TreeData == nullptr)
1795   Завершает вызов без значения
1798 Объявляет — TArray<UStateTreeState*> States;
1799 Вызывает GetSelectedStates(States)
1800 Вызывает UE::StateTree::Editor::RemoveContainedChildren(States)
1802 Объявляет — FString ExportedText = UE::StateTree::Editor::ExportStatesToText(TreeData, States);
1804 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-750346"></a>

## FStateTreeViewModel::CanPasteStatesFromClipboard

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1807 · function

```
bool FStateTreeViewModel::CanPasteStatesFromClipboard() const
```

AST · строки 1807–1814

```
1809 Объявляет — FString TextToImport;
1810 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1812 Объявляет — UE::StateTree::Editor::FStateTreeStateTextFactory Factory;
1813 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-750347"></a>

## FStateTreeViewModel::PasteStatesFromClipboard

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1816 · function

```
void FStateTreeViewModel::PasteStatesFromClipboard(UStateTreeState * AfterState)
```

AST · строки 1816–1836

```
1818 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1819 Если (TreeData == nullptr)
1821   Завершает вызов без значения
1824 Если (AfterState)
1826   Объявляет — const int32 Index = AfterState->Parent ? AfterState->Parent->Children.Find(AfterState) : TreeData->SubTrees.Find(AfterState);
1827   Если (Index != INDEX_NONE)
1829     Объявляет — FString TextToImport;
1830     Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1832     Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteStatesTransaction", "Paste State(s)"));
1833     Вызывает PasteStatesAsChildrenFromText(TextToImport, AfterState->Parent, Index + 1)
```

<a id="sym-750348"></a>

## FStateTreeViewModel::PasteStatesAsChildrenFromClipboard

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1838 · function

```
void FStateTreeViewModel::PasteStatesAsChildrenFromClipboard(UStateTreeState * ParentState)
```

AST · строки 1838–1851

```
1840 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1841 Если (TreeData == nullptr)
1843   Завершает вызов без значения
1846 Объявляет — FString TextToImport;
1847 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1849 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteStatesTransaction", "Paste State(s)"));
1850 Вызывает PasteStatesAsChildrenFromText(TextToImport, ParentState, INDEX_NONE)
```

<a id="sym-750349"></a>

## FStateTreeViewModel::PasteStatesAsChildrenFromText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1853 · function

```
void FStateTreeViewModel::PasteStatesAsChildrenFromText(const FString & TextToImport,UStateTreeState * ParentState,const int32 IndexToInsertAt)
```

AST · строки 1853–1927

```
1855 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1856 Если (TreeData == nullptr)
1858   Завершает вызов без значения
1861 Объявляет — UObject* Outer = ParentState ? static_cast<UObject*>(ParentState) : static_cast<UObject*>(TreeData);
1862 Вызывает Outer->Modify()
1864 Объявляет — UE::StateTree::Editor::FStateTreeStateTextFactory Factory;
1865 Вызывает Factory.ProcessBuffer(Outer, RF_Transactional, TextToImport)
1867 Объявляет — TArray<TObjectPtr<UStateTreeState>>& ParentArray = ParentState ? ParentState->Children : TreeData->SubTrees;
1868 Объявляет — const int32 TargetIndex = (IndexToInsertAt == INDEX_NONE) ? ParentArray.Num() : IndexToInsertAt;
1869 Вызывает ParentArray.Insert(Factory.States, TargetIndex)
1871 Объявляет — TArray<FStateTreeStateLink*> Links;
1872 Объявляет — TMap<FGuid, FGuid> IDsMap;
1873 Объявляет — TArray<UStateTreeState*> NewStates;
1875 Перебор — for (UStateTreeState* State : Factory.States)
1877   Вызывает UE::StateTree::Editor::FixStateAfterDuplication(State, ParentState, IDsMap, Links, NewStates)
1881 Если (Factory.ClipboardBindings)
1883   Перебор — for (FStateTreePropertyPathBinding& Binding : Factory.ClipboardBindings->Bindings)
1885     Если (Binding.GetPropertyFunctionNode().IsValid())
1887       Вызывает UE::StateTree::Editor::FixNodesAfterDuplication(TArrayView<FStateTreeEditorNode>(Binding.GetMutablePropertyFunctionNode().GetPtr<FStateTreeEditorNode>(), 1), IDsMap, Links)
1891   Перебор — for (const TPair<FGuid, FGuid>& Entry : IDsMap)
1893     Объявляет — const FGuid OldTargetID = Entry.Key;
1894     Объявляет — const FGuid NewTargetID = Entry.Value;
1896     Перебор — for (FStateTreePropertyPathBinding& Binding : Factory.ClipboardBindings->Bindings)
1898       Если (Binding.GetTargetPath().GetStructID() == OldTargetID)
1900         Вызывает Binding.GetMutableTargetPath().SetStructID(NewTargetID)
1902         Если (const FGuid* NewSourceID = IDsMap.Find(Binding.GetSourcePath().GetStructID()))
1904           Вызывает Binding.GetMutableSourcePath().SetStructID(*NewSourceID)
1907         Вызывает TreeData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
1914 Перебор — for (FStateTreeStateLink* Link : Links)
1916   Если (FGuid* NewID = IDsMap.Find(Link->ID))
1918     Записывает в Link->ID значение *NewID
1922 Перебор — for (UStateTreeState* State : NewStates)
1924   Вызывает OnStateAdded.Broadcast(State->Parent, State)
1926 Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750350"></a>

## FStateTreeViewModel::DuplicateSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1929 · function

```
void FStateTreeViewModel::DuplicateSelectedStates()
```

AST · строки 1929–1957

```
1931 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
1932 Если (TreeData == nullptr)
1934   Завершает вызов без значения
1937 Объявляет — TArray<UStateTreeState*> States;
1938 Вызывает GetSelectedStates(States)
1939 Вызывает UE::StateTree::Editor::RemoveContainedChildren(States)
1941 Если (States.IsEmpty())
1943   Завершает вызов без значения
1946 Объявляет — FString ExportedText = UE::StateTree::Editor::ExportStatesToText(TreeData, States);
1949 Объявляет — UStateTreeState* AfterState = States[0];
1951 Объявляет — const int32 Index = AfterState->Parent ? AfterState->Parent->Children.Find(AfterState) : TreeData->SubTrees.Find(AfterState);
1952 Если (Index != INDEX_NONE)
1954   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateStatesTransaction", "Duplicate State(s)"));
1955   Вызывает PasteStatesAsChildrenFromText(ExportedText, AfterState->Parent, Index + 1)
```

<a id="sym-750351"></a>

## FStateTreeViewModel::MoveSelectedStatesBefore

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1960 · function

```
void FStateTreeViewModel::MoveSelectedStatesBefore(UStateTreeState * TargetState)
```

Передаёт управление MoveSelectedStates с аргументами TargetState, EStateTreeViewModelInsert::Before. Сам вызов записан как отдельная инструкция.

AST · строки 1960–1963

```
1962 Вызывает MoveSelectedStates(TargetState, EStateTreeViewModelInsert::Before)
```

<a id="sym-750352"></a>

## FStateTreeViewModel::MoveSelectedStatesAfter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1965 · function

```
void FStateTreeViewModel::MoveSelectedStatesAfter(UStateTreeState * TargetState)
```

Передаёт управление MoveSelectedStates с аргументами TargetState, EStateTreeViewModelInsert::After. Сам вызов записан как отдельная инструкция.

AST · строки 1965–1968

```
1967 Вызывает MoveSelectedStates(TargetState, EStateTreeViewModelInsert::After)
```

<a id="sym-750353"></a>

## FStateTreeViewModel::MoveSelectedStatesInto

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1970 · function

```
void FStateTreeViewModel::MoveSelectedStatesInto(UStateTreeState * TargetState)
```

Передаёт управление MoveSelectedStates с аргументами TargetState, EStateTreeViewModelInsert::Into. Сам вызов записан как отдельная инструкция.

AST · строки 1970–1973

```
1972 Вызывает MoveSelectedStates(TargetState, EStateTreeViewModelInsert::Into)
```

<a id="sym-750354"></a>

## FStateTreeViewModel::CanEnableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1975 · function

```
bool FStateTreeViewModel::CanEnableStates() const
```

AST · строки 1975–1990

```
1977 Объявляет — TArray<UStateTreeState*> States;
1978 Вызывает GetSelectedStates(States)
1980 Перебор — for (const UStateTreeState* State : States)
1983   Если (State->bEnabled == false)
1985     Возвращает true
1989 Возвращает false
```

<a id="sym-750355"></a>

## FStateTreeViewModel::CanDisableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 1992 · function

```
bool FStateTreeViewModel::CanDisableStates() const
```

AST · строки 1992–2007

```
1994 Объявляет — TArray<UStateTreeState*> States;
1995 Вызывает GetSelectedStates(States)
1997 Перебор — for (const UStateTreeState* State : States)
2000   Если (State->bEnabled)
2002     Возвращает true
2006 Возвращает false
```

<a id="sym-750356"></a>

## FStateTreeViewModel::CanPasteNodesToSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2009 · function

```
bool FStateTreeViewModel::CanPasteNodesToSelectedStates() const
```

AST · строки 2009–2031

```
2011 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
2012 Если (!TreeData)
2014   Возвращает false
2017 Объявляет — TArray<UStateTreeState*> States;
2018 Вызывает GetSelectedStates(States)
2019 Если (States.IsEmpty())
2021   Возвращает false
2024 Объявляет — UE::StateTreeEditor::FClipboardEditorData ClipboardEditorData;
2026 Объявляет — constexpr const UScriptStruct* TargetType = nullptr;
2027 Объявляет — constexpr bool bProcessBuffer = false;
2028 Объявляет — const bool bSucceeded = UE::StateTreeEditor::ImportTextAsClipboardEditorData(TargetType, TreeData, States[0], ClipboardEditorData, bProcessBuffer);
2030 Возвращает bSucceeded && (ClipboardEditorData.GetEditorNodesInBuffer().Num() || ClipboardEditorData.GetTransitionsInBuffer().Num())
```

<a id="sym-750357"></a>

## FStateTreeViewModel::SetSelectedStatesEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2033 · function

```
void FStateTreeViewModel::SetSelectedStatesEnabled(const bool bEnable)
```

AST · строки 2033–2054

```
2035 Объявляет — TArray<UStateTreeState*> States;
2036 Вызывает GetSelectedStates(States)
2038 Если (States.Num() > 0)
2040   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStatesEnabledTransaction", "Set State Enabled"));
2042   Перебор — for (UStateTreeState* State : States)
2044     Вызывает State->Modify()
2045     Записывает в State->bEnabled значение bEnable
2048   Вызывает NotifyAssetChangedExternally()
2049   Если (UStateTreeEditorData* TreeData = TreeDataWeak.Get())
2051     Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
```

<a id="sym-750358"></a>

## FStateTreeViewModel::ForEachParent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2056 · function

```
void FStateTreeViewModel::ForEachParent(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (UStateTreeState & ParentState)> InFunc) const
```

AST · строки 2056–2069

```
2058 Объявляет — UStateTreeState* ParentState = State->Parent;
2059 Цикл с условием — while (ParentState)
2061   Объявляет — EStateTreeVisitor ContinueVisitor = InFunc(*ParentState);
2062   Если (ContinueVisitor != EStateTreeVisitor::Continue)
2064     Завершает вызов без значения
2067   Записывает в ParentState значение ParentState->Parent
```

<a id="sym-750359"></a>

## FStateTreeViewModel::ForEachInTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2071 · function

```
void FStateTreeViewModel::ForEachInTransition(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (FStateTreeTransition & TransitionToState)> InFunc) const
```

AST · строки 2071–2094

```
2073 Объявляет — auto VisitStateTransitionsToState = [&](UStateTreeState& HierarchyState, UStateTreeState* ParentState) { for (FStateTreeTransition& Transition : HierarchyState.Transitions) { if (Transition.State.ID == State->GetLinkToState().ID) { EStateTreeVisitor ContinueVisitor = InFunc(Transition); if (ContinueVisitor != EStateTreeVisitor::Continue) { return EStateTreeVisitor::Break; } } } return EStateTreeVisitor::Continue; };
2090 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
2092   Вызывает TreeData->VisitHierarchy(VisitStateTransitionsToState)
```

<a id="sym-750360"></a>

## FStateTreeViewModel::ForEachInTransition::__anon60b8972e0d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2074 · function

```
FStateTreeViewModel::ForEachInTransition::__anon60b8972e0d02(UStateTreeState& HierarchyState, UStateTreeState* ParentState)
```

Лямбда AST · строки 2074–2088

```
2073 Захват лямбды — [&]
2075 Перебор — for (FStateTreeTransition& Transition : HierarchyState.Transitions)
2077   Если (Transition.State.ID == State->GetLinkToState().ID)
2079     Объявляет — EStateTreeVisitor ContinueVisitor = InFunc(Transition);
2080     Если (ContinueVisitor != EStateTreeVisitor::Continue)
2082       Возвращает EStateTreeVisitor::Break
2087 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750361"></a>

## FStateTreeViewModel::ForEachOutTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2096 · function

```
void FStateTreeViewModel::ForEachOutTransition(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (FStateTreeTransition & TransitionFromState)> InFunc) const
```

AST · строки 2096–2107

```
2099 Перебор — for (FStateTreeTransition& Transition : State->Transitions)
2101   Объявляет — EStateTreeVisitor ContinueVisitor = InFunc(Transition);
2102   Если (ContinueVisitor != EStateTreeVisitor::Continue)
2104     Завершает вызов без значения
```

<a id="sym-750362"></a>

## FStateTreeViewModel::ForEachChild

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2109 · function

```
void FStateTreeViewModel::ForEachChild(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (UStateTreeState & ChildState)> InFunc) const
```

AST · строки 2109–2123

```
2112 Перебор — for (UStateTreeState* Child : State->Children)
2114   Если (Child)
2116     Объявляет — EStateTreeVisitor ContinueVisitor = InFunc(*Child);
2117     Если (ContinueVisitor != EStateTreeVisitor::Continue)
2119       Завершает вызов без значения
```

<a id="sym-750363"></a>

## FStateTreeViewModel::GetStateParents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2125 · function

```
TArray<UStateTreeState * > FStateTreeViewModel::GetStateParents(TNotNull<UStateTreeState * > State) const
```

AST · строки 2125–2136

```
2127 Объявляет — TArray<UStateTreeState*> ParentStates;
2128 Объявляет — auto GatherParentStates = [&](UStateTreeState& ParentState) { ParentStates.Add(&ParentState); return EStateTreeVisitor::Continue; };
2134 Вызывает ForEachParent(State, GatherParentStates)
2135 Возвращает ParentStates
```

<a id="sym-750364"></a>

## FStateTreeViewModel::GetStateParents::__anon60b8972e0e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2129 · function

```
FStateTreeViewModel::GetStateParents::__anon60b8972e0e02(UStateTreeState& ParentState)
```

Лямбда AST · строки 2129–2132

```
2128 Захват лямбды — [&]
2130 Вызывает ParentStates.Add(&ParentState)
2131 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750365"></a>

## FStateTreeViewModel::GetStateInTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2138 · function

```
TArray<FStateTreeTransition * > FStateTreeViewModel::GetStateInTransitions(TNotNull<UStateTreeState * > State) const
```

AST · строки 2138–2149

```
2140 Объявляет — TArray<FStateTreeTransition*> TransitionsToState;
2141 Объявляет — auto GatherInTransitions = [&](FStateTreeTransition& Transition) { TransitionsToState.Add(&Transition); return EStateTreeVisitor::Continue; };
2147 Вызывает ForEachInTransition(State, GatherInTransitions)
2148 Возвращает TransitionsToState
```

<a id="sym-750366"></a>

## FStateTreeViewModel::GetStateInTransitions::__anon60b8972e0f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2142 · function

```
FStateTreeViewModel::GetStateInTransitions::__anon60b8972e0f02(FStateTreeTransition& Transition)
```

Лямбда AST · строки 2142–2145

```
2141 Захват лямбды — [&]
2143 Вызывает TransitionsToState.Add(&Transition)
2144 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750367"></a>

## FStateTreeViewModel::GetStateOutTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2151 · function

```
TArray<FStateTreeTransition * > FStateTreeViewModel::GetStateOutTransitions(TNotNull<UStateTreeState * > State) const
```

AST · строки 2151–2162

```
2153 Объявляет — TArray<FStateTreeTransition*> TransitionsFromState;
2154 Объявляет — auto GatherOutTransitions = [&](FStateTreeTransition& Transition) { TransitionsFromState.Add(&Transition); return EStateTreeVisitor::Continue; };
2160 Вызывает ForEachOutTransition(State, GatherOutTransitions)
2161 Возвращает TransitionsFromState
```

<a id="sym-750368"></a>

## FStateTreeViewModel::GetStateOutTransitions::__anon60b8972e1002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2155 · function

```
FStateTreeViewModel::GetStateOutTransitions::__anon60b8972e1002(FStateTreeTransition& Transition)
```

Лямбда AST · строки 2155–2158

```
2154 Захват лямбды — [&]
2156 Вызывает TransitionsFromState.Add(&Transition)
2157 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750369"></a>

## FStateTreeViewModel::GetStateChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2164 · function

```
TArray<UStateTreeState * > FStateTreeViewModel::GetStateChildren(TNotNull<UStateTreeState * > State) const
```

AST · строки 2164–2175

```
2166 Объявляет — TArray<UStateTreeState*> ChildStates;
2167 Объявляет — auto GatherChildStates = [&](UStateTreeState& ChildState) { ChildStates.Add(&ChildState); return EStateTreeVisitor::Continue; };
2173 Вызывает ForEachChild(State, GatherChildStates)
2174 Возвращает ChildStates
```

<a id="sym-750370"></a>

## FStateTreeViewModel::GetStateChildren::__anon60b8972e1102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2168 · function

```
FStateTreeViewModel::GetStateChildren::__anon60b8972e1102(UStateTreeState& ChildState)
```

Лямбда AST · строки 2168–2171

```
2167 Захват лямбды — [&]
2169 Вызывает ChildStates.Add(&ChildState)
2170 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750371"></a>

## FStateTreeViewModel::GetSourceStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2177 · function

```
const UStateTreeState * FStateTreeViewModel::GetSourceStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

AST · строки 2177–2203

```
2179 Объявляет — const UStateTreeState* SourceState = nullptr;
2181 Объявляет — auto VisitStateFindTransitionSource = [&](UStateTreeState& HierarchyState, UStateTreeState* ParentState) { auto TransitionCompareID = [&](const FStateTreeTransition& Other) { return Other.ID == Transition->ID; }; if (HierarchyState.Transitions.ContainsByPredicate(TransitionCompareID)) { SourceState = &HierarchyState; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; };
2197 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
2199   Вызывает TreeData->VisitHierarchy(VisitStateFindTransitionSource)
2202 Возвращает SourceState
```

<a id="sym-750372"></a>

## FStateTreeViewModel::GetSourceStateFromTransition::__anon60b8972e1202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2182 · function

```
FStateTreeViewModel::GetSourceStateFromTransition::__anon60b8972e1202(UStateTreeState& HierarchyState, UStateTreeState* ParentState)
```

Лямбда AST · строки 2182–2195

```
2181 Захват лямбды — [&]
2183 Объявляет — auto TransitionCompareID = [&](const FStateTreeTransition& Other) { return Other.ID == Transition->ID; };
2188 Если (HierarchyState.Transitions.ContainsByPredicate(TransitionCompareID))
2190   Записывает в SourceState значение &HierarchyState
2191   Возвращает EStateTreeVisitor::Break
2194 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-750373"></a>

## FStateTreeViewModel::GetSourceStateFromTransition::__anon60b8972e1202::__anon60b8972e1302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2184 · function

```
FStateTreeViewModel::GetSourceStateFromTransition::__anon60b8972e1202::__anon60b8972e1302(const FStateTreeTransition& Other)
```

Лямбда AST · строки 2184–2186

```
2183 Захват лямбды — [&]
2185 Возвращает Other.ID == Transition->ID
```

<a id="sym-750374"></a>

## FStateTreeViewModel::GetSourceParentStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2205 · function

```
const UStateTreeState * FStateTreeViewModel::GetSourceParentStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

AST · строки 2205–2213

```
2207 Если (const UStateTreeState* TransitionState = GetSourceStateFromTransition(Transition))
2209   Возвращает TransitionState->Parent
2212 Возвращает nullptr
```

<a id="sym-750375"></a>

## FStateTreeViewModel::GetTargetStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2215 · function

```
const UStateTreeState * FStateTreeViewModel::GetTargetStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

AST · строки 2215–2223

```
2217 Если (const UStateTreeState* TransitionOwningState = GetSourceStateFromTransition(Transition))
2219   Возвращает GetTransitionToState(TransitionOwningState, Transition->ID)
2222 Возвращает nullptr
```

<a id="sym-750376"></a>

## FStateTreeViewModel::GetTargetParentStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2225 · function

```
const UStateTreeState * FStateTreeViewModel::GetTargetParentStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

AST · строки 2225–2233

```
2227 Если (const UStateTreeState* TransitionState = GetTargetStateFromTransition(Transition))
2229   Возвращает TransitionState->Parent
2232 Возвращает nullptr
```

<a id="sym-750377"></a>

## FStateTreeViewModel::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2235 · function

```
FStateTreeTransition & FStateTreeViewModel::AddTransition(TNotNull<UStateTreeState * > State,const EStateTreeTransitionTrigger InTrigger,const EStateTreeTransitionType InType,const UStateTreeState * InState) const
```

Границы Ctags · строки 2235–2264

```
2237 Объявляет — FStateTreeTransition* Result = nullptr;
2238 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
2240   Объявляет — static const FString TransitionsPropertyNodeName = GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions).ToString();
2242   Объявляет — auto AddFunc = [&](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { Result = &State->AddTransition(InTrigger, InType, InState); };
2247   Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("AddTransitionTransaction", "Add Transition"), State, EditorData, TransitionsPropertyNodeName, AddFunc, State->Transitions.Num(), EPropertyChangeType::ArrayAdd)
2258 Если (!Result)
2260   Записывает в Result значение &State->AddTransition(InTrigger, InType, InState)
2263 Возвращает *Result
```

<a id="sym-750378"></a>

## FStateTreeViewModel::AddTransition::__anon60b8972e1402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2243 · function

```
FStateTreeViewModel::AddTransition::__anon60b8972e1402(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 2243–2245

```
2242 Захват лямбды — [&]
2244 Записывает в Result значение &State->AddTransition(InTrigger, InType, InState)
```

<a id="sym-750379"></a>

## FStateTreeViewModel::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2266 · function

```
FStateTreeTransition & FStateTreeViewModel::AddTransition(TNotNull<UStateTreeState * > State,const EStateTreeTransitionTrigger InTrigger,const FGameplayTag InEventTag,const EStateTreeTransitionType InType,const UStateTreeState * InState) const
```

Границы Ctags · строки 2266–2295

```
2268 Объявляет — FStateTreeTransition* Result = nullptr;
2269 Если (UStateTreeEditorData* EditorData = TreeDataWeak.Get())
2271   Объявляет — static const FString TransitionsPropertyNodeName = GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions).ToString();
2273   Объявляет — auto AddFunc = [&](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { Result = &State->AddTransition(InTrigger, InEventTag, InType, InState); };
2278   Вызывает UE::StateTree::PropertyHelpers::ModifyStateInPreAndPostEdit( LOCTEXT("AddTransitionTransaction", "Add Transition"), State, EditorData, TransitionsPropertyNodeName, AddFunc, State->Transitions.Num(), EPropertyChangeType::ArrayAdd)
2289 Если (!Result)
2291   Записывает в Result значение &State->AddTransition(InTrigger, InEventTag, InType, InState)
2294 Возвращает *Result
```

<a id="sym-750380"></a>

## FStateTreeViewModel::AddTransition::__anon60b8972e1502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2274 · function

```
FStateTreeViewModel::AddTransition::__anon60b8972e1502(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 2274–2276

```
2273 Захват лямбды — [&]
2275 Записывает в Result значение &State->AddTransition(InTrigger, InEventTag, InType, InState)
```

<a id="sym-750381"></a>

## FStateTreeViewModel::RemoveTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2297 · function

```
void FStateTreeViewModel::RemoveTransition(TNotNull<UStateTreeState * > State,const FGuid TransitionID)
```

Передаёт управление DeleteNode с аргументами State, TransitionID. Сам вызов записан как отдельная инструкция.

AST · строки 2297–2301

```
2300 Вызывает DeleteNode(State, TransitionID)
```

<a id="sym-750382"></a>

## FStateTreeViewModel::GetStateColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2303 · function

```
FLinearColor FStateTreeViewModel::GetStateColor(TNotNull<const UStateTreeState * > State,EStateTreeViewModelColorAdjustment ColorAdjustment) const
```

AST · строки 2303–2321

```
2305 Если (bEnableSimpleHierarchyDrivenColors)
2307   Возвращает GetColorAdjusted(GetHierarchyBasedBackgroundColor(State), ColorAdjustment)
2310 Объявляет — FLinearColor Result = UE::StateTree::Editor::DefaultStateColor;
2312 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
2314   Если (const FStateTreeEditorColor* StateColor = TreeData->FindColor(FStateTreeEditorColorRef(State->ColorRef)))
2316     Записывает в Result значение StateColor->Color
2320 Возвращает GetColorAdjusted(Result, ColorAdjustment)
```

<a id="sym-750383"></a>

## FStateTreeViewModel::GetHierarchyBasedHighlightColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2323 · function

```
FLinearColor FStateTreeViewModel::GetHierarchyBasedHighlightColor(TNotNull<const UStateTreeState * > State,EStateTreeViewModelColorAdjustment ColorAdjustment) const
```

AST · строки 2323–2340

```
2326 Если (State->Children.IsEmpty())
2328   Возвращает GetColorAdjusted(UE::StateTree::Editor::DefaultStateColor, ColorAdjustment)
2331 Объявляет — int8 NumParents = 0;
2332 Объявляет — auto CountNumParents = [&](UStateTreeState& ParentState) { NumParents++; return NumParents == 1 ? EStateTreeVisitor::Break : EStateTreeVisitor::Continue; };
2337 Вызывает ForEachParent(const_cast<UStateTreeState*>(NotNullGet(State)), CountNumParents)
2339 Возвращает GetColorAdjusted(NumParents > 0 ? UE::StateTree::Editor::DefaultParentColor : UE::StateTree::Editor::DefaultRootColor, ColorAdjustment)
```

<a id="sym-750384"></a>

## FStateTreeViewModel::GetHierarchyBasedHighlightColor::__anon60b8972e1602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2333 · function

```
FStateTreeViewModel::GetHierarchyBasedHighlightColor::__anon60b8972e1602(UStateTreeState& ParentState)
```

Лямбда AST · строки 2333–2336

```
2332 Захват лямбды — [&]
2334 Операция — NumParents++
2335 Возвращает NumParents == 1 ? EStateTreeVisitor::Break : EStateTreeVisitor::Continue
```

<a id="sym-750385"></a>

## FStateTreeViewModel::GetHierarchyBasedBackgroundColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2342 · function

```
FLinearColor FStateTreeViewModel::GetHierarchyBasedBackgroundColor(TNotNull<const UStateTreeState * > State,EStateTreeViewModelColorAdjustment ColorAdjustment) const
```

AST · строки 2342–2386

```
2345 Если (State->Children.IsEmpty())
2347   Возвращает GetColorAdjusted(UE::StateTree::Editor::DefaultStateColor, ColorAdjustment)
2351 Объявляет — int8 NumParents = 0;
2352 Объявляет — auto CountNumParents = [&](UStateTreeState& ParentState) { NumParents++; return NumParents == 4 ? EStateTreeVisitor::Break : EStateTreeVisitor::Continue; };
2357 Вызывает ForEachParent(const_cast<UStateTreeState*>(NotNullGet(State)), CountNumParents)
2359 Объявляет — const FLinearColor DefaultParentColorHSV = UE::StateTree::Editor::DefaultParentColor.LinearRGBToHSV();
2360 Объявляет — const FLinearColor BrightnessScale = { 0.0f, 0.0f, 1.0f, 0.0f };
2362 Объявляет — FLinearColor Result = UE::StateTree::Editor::DefaultStateColor;
2363 Выбор ветви — switch (NumParents)
2365   Ветка 0
2366     Записывает в Result значение UE::StateTree::Editor::DefaultRootColor
2367     Выходит из ближайшего цикла или switch — break;
2368   Ветка 1
2369     Записывает в Result значение UE::StateTree::Editor::DefaultParentColor
2370     Выходит из ближайшего цикла или switch — break;
2371   Ветка 2
2372     Записывает в Result значение (DefaultParentColorHSV - DefaultParentColorHSV * BrightnessScale + BrightnessScale * 0.515f).HSVToLinearRGB()
2373     Выходит из ближайшего цикла или switch — break;
2374   Ветка 3
2375     Записывает в Result значение (DefaultParentColorHSV - DefaultParentColorHSV * BrightnessScale + BrightnessScale * 0.300f).HSVToLinearRGB()
2376     Выходит из ближайшего цикла или switch — break;
2377   Ветка 4
2378     Записывает в Result значение (DefaultParentColorHSV - DefaultParentColorHSV * BrightnessScale + BrightnessScale * 0.150f).HSVToLinearRGB()
2379     Выходит из ближайшего цикла или switch — break;
2380   Ветка default
2381     Записывает в Result значение (DefaultParentColorHSV - DefaultParentColorHSV * BrightnessScale + BrightnessScale * 0.150f).HSVToLinearRGB()
2382     Выходит из ближайшего цикла или switch — break;
2385 Возвращает GetColorAdjusted(Result, ColorAdjustment)
```

<a id="sym-750386"></a>

## FStateTreeViewModel::GetHierarchyBasedBackgroundColor::__anon60b8972e1702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2353 · function

```
FStateTreeViewModel::GetHierarchyBasedBackgroundColor::__anon60b8972e1702(UStateTreeState& ParentState)
```

Лямбда AST · строки 2353–2356

```
2352 Захват лямбды — [&]
2354 Операция — NumParents++
2355 Возвращает NumParents == 4 ? EStateTreeVisitor::Break : EStateTreeVisitor::Continue
```

<a id="sym-750387"></a>

## FStateTreeViewModel::GetColorAdjusted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2388 · function

```
FLinearColor FStateTreeViewModel::GetColorAdjusted(const FLinearColor & InColor,EStateTreeViewModelColorAdjustment ColorAdjustment) const
```

AST · строки 2388–2420

```
2390 Объявляет — FLinearColor ValueShift;
2391 Объявляет — FLinearColor ValueScale;
2392 Объявляет — FLinearColor InColorHSV = InColor.LinearRGBToHSV();
2394 Выбор ветви — switch (ColorAdjustment)
2396   Ветка EStateTreeViewModelColorAdjustment::Normal
2397     Возвращает InColor
2399   Ветка EStateTreeViewModelColorAdjustment::Bright
2400     Записывает в ValueShift значение { 0.0f, 0.0f, 0.5f, 0.0f }
2401     Записывает в ValueScale значение { 1.0f, 1.0f, 0.5f, 1.0f }
2402     Возвращает (InColorHSV * ValueScale + ValueShift).HSVToLinearRGB()
2404   Ветка EStateTreeViewModelColorAdjustment::Brighter
2405     Записывает в ValueShift значение { 0.0f, 0.0f, 0.7f, 0.0f }
2406     Записывает в ValueScale значение { 1.0f, 1.0f, 0.3f, 1.0f }
2407     Возвращает (InColorHSV * ValueScale + ValueShift).HSVToLinearRGB()
2409   Ветка EStateTreeViewModelColorAdjustment::Dark
2410     Записывает в ValueScale значение { 1.0f, 1.0f, 0.3f, 1.0f }
2411     Возвращает (InColorHSV * ValueScale).HSVToLinearRGB()
2413   Ветка EStateTreeViewModelColorAdjustment::Darker
2414     Записывает в ValueScale значение { 1.0f, 1.0f, 0.18f, 1.0f }
2415     Возвращает (InColorHSV * ValueScale).HSVToLinearRGB()
2417   Ветка default
2418     Возвращает InColor
```

<a id="sym-750388"></a>

## FStateTreeViewModel::GetSelectorIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2422 · function

```
const FSlateBrush * FStateTreeViewModel::GetSelectorIcon(TNotNull<const UStateTreeState * > State) const
```

AST · строки 2422–2425

```
2424 Возвращает FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(State->SelectionBehavior, !State->Children.IsEmpty(), State->Type)
```

<a id="sym-750389"></a>

## FStateTreeViewModel::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2427 · function

```
FText FStateTreeViewModel::GetNodeDescription(const FStateTreeEditorNode & Node,const EStateTreeNodeFormatting Formatting) const
```

AST · строки 2427–2435

```
2429 Если (const UStateTreeEditorData* TreeData = TreeDataWeak.Get())
2431   Возвращает TreeData->GetNodeDescription(Node, Formatting)
2434 Возвращает FText::GetEmpty()
```

<a id="sym-750390"></a>

## FStateTreeViewModel::MoveSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2437 · function

```
void FStateTreeViewModel::MoveSelectedStates(UStateTreeState * TargetState,const EStateTreeViewModelInsert RelativeLocation)
```

AST · строки 2437–2570

```
2439 Объявляет — UStateTreeEditorData* TreeData = TreeDataWeak.Get();
2440 Если (TreeData == nullptr || TargetState == nullptr)
2442   Завершает вызов без значения
2445 Объявляет — TArray<UStateTreeState*> States;
2446 Вызывает GetSelectedStates(States)
2449 Вызывает UE::StateTree::Editor::RemoveContainedChildren(States)
2452 Вызывает States.RemoveAll([TargetState](const UStateTreeState* State) { return UE::StateTree::Editor::IsChildOf(State, TargetState); })
2457 Если (States.Num() > 0 && TargetState != nullptr)
2459   Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveTransaction", "Move"));
2461   Объявляет — TSet<UStateTreeState*> AffectedParents;
2463   Объявляет — UStateTreeState* TargetParent = TargetState->Parent;
2464   Если (RelativeLocation == EStateTreeViewModelInsert::Into)
2466     Вызывает AffectedParents.Add(TargetState)
2468   Иначе
2470     Вызывает AffectedParents.Add(TargetParent)
2473   Цикл — for (int32 i = States.Num() - 1; i >= 0; i--)
2475     Если (UStateTreeState* State = States[i])
2477       Вызывает State->Modify()
2478       Вызывает AffectedParents.Add(State->Parent)
2482   Если (RelativeLocation == EStateTreeViewModelInsert::Into)
2485     Вызывает TargetState->Modify()
2488   Перебор — for (UStateTreeState* Parent : AffectedParents)
2490     Если (Parent)
2492       Вызывает Parent->Modify()
2494     Иначе
2496       Вызывает TreeData->Modify()
2500   Объявляет — TSet<UStateTreeState*> AffectedStates;
2502   Цикл — for (int32 Idx = States.Num() - 1; Idx >= 0; Idx--)
2504     Если (UStateTreeState* SelectedState = States[Idx])
2506       Вызывает AffectedStates.Add(SelectedState)
2508       Объявляет — UStateTreeState* SelectedParent = SelectedState->Parent;
2511       Объявляет — TArray<TObjectPtr<UStateTreeState>>& ArrayToRemoveFrom = SelectedParent ? SelectedParent->Children : TreeData->SubTrees;
2512       Объявляет — const int32 ItemIndex = ArrayToRemoveFrom.Find(SelectedState);
2513       Если (ItemIndex != INDEX_NONE)
2515         Вызывает ArrayToRemoveFrom.RemoveAt(ItemIndex)
2516         Записывает в SelectedState->Parent значение nullptr
2520       Если (RelativeLocation == EStateTreeViewModelInsert::Into)
2523         Вызывает TargetState->Children.Insert(SelectedState, /*Index*/0)
2524         Записывает в SelectedState->Parent значение TargetState
2526       Иначе
2528         Объявляет — TArray<TObjectPtr<UStateTreeState>>& ArrayToMoveTo = TargetParent ? TargetParent->Children : TreeData->SubTrees;
2529         Объявляет — const int32 TargetIndex = ArrayToMoveTo.Find(TargetState);
2530         Если (TargetIndex != INDEX_NONE)
2532           Если (RelativeLocation == EStateTreeViewModelInsert::Before)
2535             Объявляет — const int32 IndexToInsertBefore = TargetIndex - (States.Num() - 1 - Idx);
2536             Вызывает check(ArrayToMoveTo.IsValidIndex(IndexToInsertBefore))
2538             Вызывает ArrayToMoveTo.Insert(SelectedState, IndexToInsertBefore)
2539             Записывает в SelectedState->Parent значение TargetParent
2541           Иначе
2541             Если (RelativeLocation == EStateTreeViewModelInsert::After)
2544               Вызывает ArrayToMoveTo.Insert(SelectedState, TargetIndex + 1)
2545               Записывает в SelectedState->Parent значение TargetParent
2548         Иначе
2551           Вызывает ensureMsgf(false, TEXT("%s: Failed to find specified target state %s on state %s while moving a state."), *GetNameSafe(TreeData->GetOuter()), *GetNameSafe(TargetState), *GetNameSafe(SelectedParent))
2552           Вызывает ArrayToMoveTo.Add(SelectedState)
2553           Записывает в SelectedState->Parent значение TargetParent
2559   Вызывает OnStatesMoved.Broadcast(AffectedParents, AffectedStates)
2560   Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
2562   Объявляет — TArray<TWeakObjectPtr<UStateTreeState>> WeakStates;
2563   Перебор — for (UStateTreeState* State : States)
2565     Вызывает WeakStates.Add(State)
2568   Вызывает SetSelection(WeakStates)
```

<a id="sym-750391"></a>

## FStateTreeViewModel::MoveSelectedStates::__anon60b8972e1802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2453 · function

```
FStateTreeViewModel::MoveSelectedStates::__anon60b8972e1802(const UStateTreeState* State)
```

Лямбда AST · строки 2453–2455

```
2452 Захват лямбды — [TargetState]
2454 Возвращает UE::StateTree::Editor::IsChildOf(State, TargetState)
```

<a id="sym-750392"></a>

## FStateTreeViewModel::BindToDebuggerDelegates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2573 · function

```
void FStateTreeViewModel::BindToDebuggerDelegates()
```

AST · строки 2573–2599

```
2575 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
2576   Вызывает Debugger->OnActiveStatesChanged.BindSPLambda(this, [this](const FStateTreeTraceActiveStates& NewActiveStates) { if (NewActiveStates.PerAssetStates.Num() == 0) { ActiveStates.Empty(); } else if (const UStateTree* OuterStateTree = GetStateTree()) { for (const FStateTreeTraceActiveStates::FAssetActiveStates& AssetActiveStates : NewActiveStates.PerAssetStates) { // Only track states owned by the StateTree associated to the view model (skip linked assets) if (AssetActiveStates.WeakStateTree == OuterStateTree) { ActiveStates.Reset(AssetActiveStates.ActiveStates.Num()); for (const FStateTreeStateHandle Handle : AssetActiveStates.ActiveStates) { ActiveStates.Add(OuterStateTree->GetStateIdFromHandle(Handle)); } } } } })
```

<a id="sym-750393"></a>

## FStateTreeViewModel::BindToDebuggerDelegates::__anon60b8972e1902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2577 · function

```
FStateTreeViewModel::BindToDebuggerDelegates::__anon60b8972e1902(const FStateTreeTraceActiveStates& NewActiveStates)
```

Лямбда AST · строки 2577–2597

```
2576 Захват лямбды — [this]
2578 Если (NewActiveStates.PerAssetStates.Num() == 0)
2580   Вызывает ActiveStates.Empty()
2582 Иначе
2582   Если (const UStateTree* OuterStateTree = GetStateTree())
2584     Перебор — for (const FStateTreeTraceActiveStates::FAssetActiveStates& AssetActiveStates : NewActiveStates.PerAssetStates)
2587       Если (AssetActiveStates.WeakStateTree == OuterStateTree)
2589         Вызывает ActiveStates.Reset(AssetActiveStates.ActiveStates.Num())
2590         Перебор — for (const FStateTreeStateHandle Handle : AssetActiveStates.ActiveStates)
2592           Вызывает ActiveStates.Add(OuterStateTree->GetStateIdFromHandle(Handle))
```

<a id="sym-750394"></a>

## FStateTreeViewModel::PasteNodesToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2601 · function

```
void FStateTreeViewModel::PasteNodesToState(TNotNull<UStateTreeEditorData * > InEditorData,TNotNull<UStateTreeState * > InState,UE::StateTreeEditor::FClipboardEditorData & InProcessedClipboard)
```

AST · строки 2601–2703

```
2603 Объявляет — auto AppendFunc = [&InProcessedClipboard]<typename T>(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath & InPropertyPath) requires TIsDerivedFrom<T, FStateTreeNodeBase>::IsDerived || std::is_same_v<T, FStateTreeTransition> { if constexpr (std::is_same_v<T, FStateTreeTransition>) { TArrayView<FStateTreeTransition> TransitionsInBuffer = InProcessedClipboard.GetTransitionsInBuffer(); for (FStateTreeTransition& Transition : TransitionsInBuffer) { InOwnerState->Transitions.Add(MoveTemp(Transition)); } } else { const UScriptStruct* NodeType = TBaseStructure<T>::Get(); TArray<FStateTreeEditorNode>* TargetArray = nullptr; if (NodeType->IsChildOf<FStateTreeTaskBase>()) { TargetArray = &InOwnerState->Tasks; } else if (NodeType->IsChildOf<FStateTreeConditionBase>()) { TargetArray = &InOwnerState->EnterConditions; } else if (NodeType->IsChildOf<FStateTreeConsiderationBase>()) { TargetArray = &InOwnerState->Considerations; } TArrayView<FStateTreeEditorNode> EditorNodesInBuffer = InProcessedClipboard.GetEditorNodesInBuffer(); for (FStateTreeEditorNode& EditorNode : EditorNodesInBuffer) { TStructView<FStateTreeNodeBase> NodeView = EditorNode.GetNode(); if (NodeView.IsValid() && NodeView.GetScriptStruct()->IsChildOf(NodeType)) { TargetArray->Add(MoveTemp(EditorNode)); } } } };
2646 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("PasteNodesToStateTransaction", "Paste Nodes To State"));
2649 Объявляет — using namespace UE::StateTree::PropertyHelpers;
2652 Вызывает ModifyStateInPreAndPostEdit( LOCTEXT("PasteNodesToStateTransaction", "Paste Nodes To State"), InState, InEditorData, TEXT("EnterConditions"), [&AppendFunc](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { AppendFunc.operator() < FStateTreeConditionBase > (InOwnerState, InEditorData, InPropertyPath); }, INDEX_NONE, EPropertyChangeType::ValueSet)
2663 Вызывает ModifyStateInPreAndPostEdit( LOCTEXT("PasteNodesToStateTransaction", "Paste Nodes To State"), InState, InEditorData, TEXT("Considerations"), [&AppendFunc](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { AppendFunc.operator() < FStateTreeConsiderationBase > (InOwnerState, InEditorData, InPropertyPath); }, INDEX_NONE, EPropertyChangeType::ValueSet)
2674 Вызывает ModifyStateInPreAndPostEdit( LOCTEXT("PasteNodesToStateTransaction", "Paste Nodes To State"), InState, InEditorData, TEXT("Tasks"), [&AppendFunc](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { AppendFunc.operator() < FStateTreeTaskBase > (InOwnerState, InEditorData, InPropertyPath); }, INDEX_NONE, EPropertyChangeType::ValueSet)
2685 Вызывает ModifyStateInPreAndPostEdit( LOCTEXT("PasteNodesToStateTransaction", "Paste Nodes To State"), InState, InEditorData, TEXT("Transitions"), [&AppendFunc](TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath) { AppendFunc.operator() < FStateTreeTransition > (InOwnerState, InEditorData, InPropertyPath); }, INDEX_NONE, EPropertyChangeType::ValueSet)
2696 Перебор — for (FStateTreePropertyPathBinding& Binding : InProcessedClipboard.GetBindingsInBuffer())
2698   Вызывает InEditorData->GetPropertyEditorBindings()->AddStateTreeBinding(MoveTemp(Binding))
2701 Вызывает OnStateNodesChanged.Broadcast(InState)
2702 Вызывает UStateTreeEditingSubsystem::MarkAsModified(InEditorData->GetTypedOuter<UStateTree>())
```

<a id="sym-750395"></a>

## FStateTreeViewModel::PasteNodesToState::__anon60b8972e1a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2658 · function

```
FStateTreeViewModel::PasteNodesToState::__anon60b8972e1a02(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 2658–2658

```
2657 Захват лямбды — [&AppendFunc]
2658 Вызывает AppendFunc.operator() < FStateTreeConditionBase > (InOwnerState, InEditorData, InPropertyPath)
```

<a id="sym-750396"></a>

## FStateTreeViewModel::PasteNodesToState::__anon60b8972e1b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2669 · function

```
FStateTreeViewModel::PasteNodesToState::__anon60b8972e1b02(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 2669–2669

```
2668 Захват лямбды — [&AppendFunc]
2669 Вызывает AppendFunc.operator() < FStateTreeConsiderationBase > (InOwnerState, InEditorData, InPropertyPath)
```

<a id="sym-750397"></a>

## FStateTreeViewModel::PasteNodesToState::__anon60b8972e1c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2680 · function

```
FStateTreeViewModel::PasteNodesToState::__anon60b8972e1c02(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 2680–2680

```
2679 Захват лямбды — [&AppendFunc]
2680 Вызывает AppendFunc.operator() < FStateTreeTaskBase > (InOwnerState, InEditorData, InPropertyPath)
```

<a id="sym-750398"></a>

## FStateTreeViewModel::PasteNodesToState::__anon60b8972e1d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2691 · function

```
FStateTreeViewModel::PasteNodesToState::__anon60b8972e1d02(TNotNull<UStateTreeState*> InOwnerState, TNotNull<UStateTreeEditorData*> InEditorData, const FStateTreeEditPropertyPath& InPropertyPath)
```

Лямбда AST · строки 2691–2691

```
2690 Захват лямбды — [&AppendFunc]
2691 Вызывает AppendFunc.operator() < FStateTreeTransition > (InOwnerState, InEditorData, InPropertyPath)
```

<a id="sym-750399"></a>

## FStateTreeViewModel::IsStateActiveInDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeViewModel.cpp, строка 2705 · function

```
bool FStateTreeViewModel::IsStateActiveInDebugger(const UStateTreeState & State) const
```

AST · строки 2705–2712

```
2707 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
2708   Возвращает ActiveStates.Contains(State.ID)
2709   Ветка препроцессора — #else
2710     Возвращает false
```

<a id="sym-750400"></a>

## FTextStyleDecorator::Create

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.cpp, строка 7 · function

```
TSharedRef<FTextStyleDecorator> FTextStyleDecorator::Create(FString InName,const FTextBlockStyle & TextStyle)
```

AST · строки 7–10

```
9 Возвращает MakeShareable(new FTextStyleDecorator(MoveTemp(InName), TextStyle))
```

<a id="sym-750401"></a>

## FTextStyleDecorator::Supports

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.cpp, строка 12 · function

```
bool FTextStyleDecorator::Supports(const FTextRunParseResults & RunInfo,const FString & Text) const
```

Результат определяет оператор == для левого операнда RunInfo.Name и правого операнда DecoratorName.

AST · строки 12–15

```
14 Возвращает RunInfo.Name == DecoratorName
```

<a id="sym-750402"></a>

## FTextStyleDecorator::Create

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.cpp, строка 17 · function

```
TSharedRef<ISlateRun> FTextStyleDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & ModelText,const ISlateStyle * Style)
```

AST · строки 17–61

```
19 Объявляет — FRunInfo RunInfo(RunParseResult.Name);
20 Перебор — for (const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
22   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
25 Объявляет — FString Run;
26 Если (!RunParseResult.ContentRange.IsEmpty())
28   Записывает в Run значение OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.Len())
30 Иначе
33   Записывает в Run значение OriginalText.Mid(RunParseResult.OriginalRange.BeginIndex, RunParseResult.OriginalRange.Len())
37 Объявляет — int32 TagStartIndex = INDEX_NONE;
38 Цикл — for (int32 Index = 0; Index < Run.Len(); Index++)
40   Если (TagStartIndex == INDEX_NONE)
42     Если (Run[Index] == TCHAR('<'))
44       Записывает в TagStartIndex значение Index
47   Иначе
49     Если (Run[Index] == TCHAR('>'))
51       Вызывает Run.RemoveAt(TagStartIndex, Index - TagStartIndex + 1)
52       Записывает в Index значение TagStartIndex
53       Записывает в TagStartIndex значение INDEX_NONE
58 Вызывает ModelText->Append(Run)
60 Возвращает FSlateTextRun::Create(RunInfo, ModelText, TextStyle)
```

<a id="sym-750403"></a>

## FTextStyleDecorator::Create

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.h, строка 16 · prototype

```
TSharedRef<FTextStyleDecorator> FTextStyleDecorator::Create(FString InName,const FTextBlockStyle & TextStyle)
```

[Разбор связанной реализации](symbols-0751.md#sym-750400)

<a id="sym-750404"></a>

## FTextStyleDecorator::Supports

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.h, строка 18 · prototype

```
bool FTextStyleDecorator::Supports(const FTextRunParseResults & RunInfo,const FString & Text) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750401)

<a id="sym-750405"></a>

## FTextStyleDecorator::Create

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.h, строка 20 · prototype

```
TSharedRef<ISlateRun> FTextStyleDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & ModelText,const ISlateStyle * Style)
```

[Разбор связанной реализации](symbols-0751.md#sym-750402)

<a id="sym-750406"></a>

## FTextStyleDecorator::FTextStyleDecorator

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/TextStyleDecorator.h, строка 29 · function

```
FTextStyleDecorator::FTextStyleDecorator(FString && InName,const FTextBlockStyle & InTextStyle)
```

AST · строки 29–33

```
30 Инициализирует — : DecoratorName(MoveTemp(InName)) , TextStyle(InTextStyle)
32 Пустое тело функции.
```

<a id="sym-750407"></a>

## IStateTreeEditorHost::IStateTreeEditorHost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 23 · prototype

```
IStateTreeEditorHost::IStateTreeEditorHost()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750408"></a>

## IStateTreeEditorHost::~IStateTreeEditorHost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 24 · prototype

```
IStateTreeEditorHost::~IStateTreeEditorHost()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750409"></a>

## IStateTreeEditorHost::GetCompilerLogName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 26 · prototype

```
FName IStateTreeEditorHost::GetCompilerLogName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750410"></a>

## IStateTreeEditorHost::GetCompilerTabName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 27 · prototype

```
FName IStateTreeEditorHost::GetCompilerTabName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750411"></a>

## IStateTreeEditorHost::ShouldShowCompileButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 28 · prototype

```
bool IStateTreeEditorHost::ShouldShowCompileButton() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750412"></a>

## IStateTreeEditorHost::CanToolkitSpawnWorkspaceTab

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 29 · prototype

```
bool IStateTreeEditorHost::CanToolkitSpawnWorkspaceTab() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750413"></a>

## IStateTreeEditorHost::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 31 · prototype

```
UStateTree * IStateTreeEditorHost::GetStateTree() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750414"></a>

## IStateTreeEditorHost::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 32 · prototype

```
FSimpleMulticastDelegate & IStateTreeEditorHost::OnStateTreeChanged()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750415"></a>

## IStateTreeEditorHost::GetAssetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 34 · prototype

```
TSharedPtr<IDetailsView> IStateTreeEditorHost::GetAssetDetailsView()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750416"></a>

## IStateTreeEditorHost::GetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 35 · prototype

```
TSharedPtr<IDetailsView> IStateTreeEditorHost::GetDetailsView()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750417"></a>

## IStateTreeEditorHost::GetTabHost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/IStateTreeEditorHost.h, строка 36 · prototype

```
TSharedPtr<UE::StateTreeEditor::FWorkspaceTabHost> IStateTreeEditorHost::GetTabHost() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750418"></a>

## UE::StateTree::Compiler::FPostInternalContext::~FPostInternalContext

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 34 · prototype

```
UE::StateTree::Compiler::FPostInternalContext::~FPostInternalContext()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750419"></a>

## UE::StateTree::Compiler::FPostInternalContext::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 36 · prototype

```
TNotNull<const UStateTree * > UE::StateTree::Compiler::FPostInternalContext::GetStateTree() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750420"></a>

## UE::StateTree::Compiler::FPostInternalContext::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 37 · prototype

```
TNotNull<const UStateTreeEditorData * > UE::StateTree::Compiler::FPostInternalContext::GetEditorData() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750421"></a>

## UE::StateTree::Compiler::FPostInternalContext::GetLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 38 · prototype

```
FStateTreeCompilerLog & UE::StateTree::Compiler::FPostInternalContext::GetLog() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750422"></a>

## UE::StateTree::Compiler::FPostInternalContext::AddExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 40 · prototype

```
UStateTreeExtension * UE::StateTree::Compiler::FPostInternalContext::AddExtension(TNotNull<TSubclassOf<UStateTreeExtension>> ExtensionType) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-750423"></a>

## FStateTreeCompiler::FStateTreeCompiler

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 52 · function

```
FStateTreeCompiler::FStateTreeCompiler(FStateTreeCompilerLog & InLog)
```

AST · строки 52–55

```
53 Инициализирует — : Log(InLog)
54 Пустое тело функции.
```

<a id="sym-750424"></a>

## FStateTreeCompiler::CompilePublic

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 58 · prototype

```
UE_API bool FStateTreeCompiler::CompilePublic(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749514)

Комментарий исходника

```
Compile the public step of a state tree asset.
```

<a id="sym-750425"></a>

## FStateTreeCompiler::CompileInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 61 · prototype

```
UE_API bool FStateTreeCompiler::CompileInternal(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749516)

Комментарий исходника

```
Compile the internal step of a state tree asset.
```

<a id="sym-750426"></a>

## FStateTreeCompiler::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 64 · prototype

```
UE_API bool FStateTreeCompiler::Compile(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749517)

Комментарий исходника

```
Compile the public and internal steps of a state tree asset.
```

<a id="sym-750427"></a>

## FStateTreeCompiler::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 67 · prototype

```
UE_API bool FStateTreeCompiler::Compile(UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749518)

Комментарий исходника

```
Compile the public and internal steps of a state tree asset.
```

<a id="sym-750428"></a>

## FStateTreeCompiler::CheckCompiledStateTreeOuters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 70 · prototype

```
UE_API void FStateTreeCompiler::CheckCompiledStateTreeOuters(TNotNull<const UStateTree * > InStateTree,FStateTreeCompilerLog & InLog)
```

[Разбор связанной реализации](symbols-0750.md#sym-749519)

Комментарий исходника

```
Tests that all instanced sub-objects in the compiled StateTree have correct outers. Reports errors to the compiler log.
```

<a id="sym-750429"></a>

## FStateTreeCompiler::AppendToStateTreeClassSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 76 · prototype

```
UE_API void FStateTreeCompiler::AppendToStateTreeClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0750.md#sym-749510)

Комментарий исходника

```
Append config values that can change how state tree asset compiles when cooked.
When the context is different from the previous result, then a cook is needed.
```

<a id="sym-750430"></a>

## FStateTreeCompiler::PreCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 79 · prototype

```
bool FStateTreeCompiler::PreCompile(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749513)

<a id="sym-750431"></a>

## FStateTreeCompiler::CompileInternalImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 80 · prototype

```
bool FStateTreeCompiler::CompileInternalImpl()
```

[Разбор связанной реализации](symbols-0750.md#sym-749515)

<a id="sym-750432"></a>

## FStateTreeCompiler::FailCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 81 · prototype

```
bool FStateTreeCompiler::FailCompilation(UStateTree::ECompileStatus Status) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749512)

<a id="sym-750433"></a>

## FStateTreeCompiler::ResolveTransitionStateAndFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 84 · prototype

```
bool FStateTreeCompiler::ResolveTransitionStateAndFallback(const UStateTreeState * SourceState,const FStateTreeStateLink & Link,FStateTreeStateHandle & OutTransitionHandle,EStateTreeSelectionFallback & OutFallback) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749544)

Комментарий исходника

```
Resolves the state a transition points to, and the optional fallback for failing to enter the state. SourceState is nullptr for global tasks.
```

<a id="sym-750434"></a>

## FStateTreeCompiler::GetStateHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 85 · prototype

```
FStateTreeStateHandle FStateTreeCompiler::GetStateHandle(const FGuid & StateID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749520)

<a id="sym-750435"></a>

## FStateTreeCompiler::GetState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 86 · prototype

```
UStateTreeState * FStateTreeCompiler::GetState(const FGuid & StateID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749521)

<a id="sym-750436"></a>

## FStateTreeCompiler::GatherBindingSources

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 88 · prototype

```
void FStateTreeCompiler::GatherBindingSources()
```

[Разбор связанной реализации](symbols-0750.md#sym-749522)

<a id="sym-750437"></a>

## FStateTreeCompiler::CreateParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 90 · prototype

```
bool FStateTreeCompiler::CreateParameters()
```

[Разбор связанной реализации](symbols-0750.md#sym-749523)

<a id="sym-750438"></a>

## FStateTreeCompiler::CreateStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 91 · prototype

```
bool FStateTreeCompiler::CreateStates()
```

[Разбор связанной реализации](symbols-0750.md#sym-749524)

<a id="sym-750439"></a>

## FStateTreeCompiler::CreateStateRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 92 · prototype

```
bool FStateTreeCompiler::CreateStateRecursive(UStateTreeState & State,const FStateTreeStateHandle Parent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749525)

<a id="sym-750440"></a>

## FStateTreeCompiler::CreateEvaluators

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 93 · prototype

```
bool FStateTreeCompiler::CreateEvaluators()
```

[Разбор связанной реализации](symbols-0750.md#sym-749528)

<a id="sym-750441"></a>

## FStateTreeCompiler::CreateGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 94 · prototype

```
bool FStateTreeCompiler::CreateGlobalTasks()
```

[Разбор связанной реализации](symbols-0750.md#sym-749529)

<a id="sym-750442"></a>

## FStateTreeCompiler::CreateStateTasksAndParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 95 · prototype

```
bool FStateTreeCompiler::CreateStateTasksAndParameters()
```

[Разбор связанной реализации](symbols-0750.md#sym-749530)

<a id="sym-750443"></a>

## FStateTreeCompiler::CreateStateTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 97 · prototype

```
bool FStateTreeCompiler::CreateStateTransitions()
```

[Разбор связанной реализации](symbols-0750.md#sym-749532)

<a id="sym-750444"></a>

## FStateTreeCompiler::CreateStateEnterConditions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 98 · prototype

```
bool FStateTreeCompiler::CreateStateEnterConditions(int32 StateIndex)
```

[Разбор связанной реализации](symbols-0750.md#sym-749531)

<a id="sym-750445"></a>

## FStateTreeCompiler::CreateStateConsiderations

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 100 · prototype

```
bool FStateTreeCompiler::CreateStateConsiderations()
```

[Разбор связанной реализации](symbols-0750.md#sym-749534)

<a id="sym-750446"></a>

## FStateTreeCompiler::CreateStateConsideration

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 101 · prototype

```
bool FStateTreeCompiler::CreateStateConsideration(int32 StateIndex)
```

[Разбор связанной реализации](symbols-0750.md#sym-749533)

<a id="sym-750447"></a>

## FStateTreeCompiler::CreateBindingsForNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 103 · prototype

```
bool FStateTreeCompiler::CreateBindingsForNodes(TConstArrayView<FStateTreeEditorNode> EditorNodes,FStateTreeIndex16 NodesBegin,TArray<FInstancedStruct> & Instances)
```

[Разбор связанной реализации](symbols-0750.md#sym-749535)

<a id="sym-750448"></a>

## FStateTreeCompiler::CreateBindingsForStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 104 · prototype

```
bool FStateTreeCompiler::CreateBindingsForStruct(const FStateTreeBindableStructDesc & TargetStruct,FStateTreeDataView TargetValue,FStateTreeIndex16 PropertyFuncsBegin,FStateTreeIndex16 PropertyFuncsEnd,FStateTreeIndex16 & OutBatchIndex,FStateTreeIndex16 * OutOutputBindingBatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-0750.md#sym-749536)

<a id="sym-750449"></a>

## FStateTreeCompiler::CreatePropertyFunctionsForStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 106 · prototype

```
bool FStateTreeCompiler::CreatePropertyFunctionsForStruct(FGuid StructID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749538)

<a id="sym-750450"></a>

## FStateTreeCompiler::CreatePropertyFunction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 107 · prototype

```
bool FStateTreeCompiler::CreatePropertyFunction(const FStateTreeEditorNode & FuncEditorNode)
```

[Разбор связанной реализации](symbols-0750.md#sym-749539)

<a id="sym-750451"></a>

## FStateTreeCompiler::CreateConditions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 109 · prototype

```
bool FStateTreeCompiler::CreateConditions(UStateTreeState & State,const FString & StatePath,TConstArrayView<FStateTreeEditorNode> Conditions)
```

[Разбор связанной реализации](symbols-0750.md#sym-749527)

<a id="sym-750452"></a>

## FStateTreeCompiler::CreateCondition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 110 · prototype

```
bool FStateTreeCompiler::CreateCondition(UStateTreeState & State,const FString & StatePath,const FStateTreeEditorNode & CondNode,const EStateTreeExpressionOperand Operand,const int8 DeltaIndent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749545)

<a id="sym-750453"></a>

## FStateTreeCompiler::CreateConsiderations

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 111 · prototype

```
bool FStateTreeCompiler::CreateConsiderations(UStateTreeState & State,const FString & StatePath,TConstArrayView<FStateTreeEditorNode> Considerations)
```

[Разбор связанной реализации](symbols-0750.md#sym-749546)

<a id="sym-750454"></a>

## FStateTreeCompiler::CreateConsideration

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 112 · prototype

```
bool FStateTreeCompiler::CreateConsideration(UStateTreeState & State,const FString & StatePath,const FStateTreeEditorNode & ConsiderationNode,const EStateTreeExpressionOperand Operand,const int8 DeltaIndent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749547)

<a id="sym-750455"></a>

## FStateTreeCompiler::CreateTask

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 113 · prototype

```
bool FStateTreeCompiler::CreateTask(UStateTreeState * State,const FStateTreeEditorNode & TaskNode,const FStateTreeDataHandle TaskDataHandle)
```

[Разбор связанной реализации](symbols-0750.md#sym-749550)

<a id="sym-750456"></a>

## FStateTreeCompiler::CreateEvaluator

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 114 · prototype

```
bool FStateTreeCompiler::CreateEvaluator(const FStateTreeEditorNode & EvalNode,const FStateTreeDataHandle EvalDataHandle)
```

[Разбор связанной реализации](symbols-0750.md#sym-749551)

<a id="sym-750457"></a>

## FStateTreeCompiler::CreateTaskCompletionDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 116 · prototype

```
bool FStateTreeCompiler::CreateTaskCompletionDispatchers()
```

[Разбор связанной реализации](symbols-0750.md#sym-749543)

<a id="sym-750458"></a>

## FStateTreeCompiler::CreateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 118 · prototype

```
FInstancedStruct * FStateTreeCompiler::CreateNode(UStateTreeState * State,const FStateTreeEditorNode & EditorNode,FStateTreeBindableStructDesc & InstanceDesc,const FStateTreeDataHandle DataHandle,TArray<FInstancedStruct> & InstancedStructContainer)
```

[Разбор связанной реализации](symbols-0750.md#sym-749540)

<a id="sym-750459"></a>

## FStateTreeCompiler::CreateNodeWithSharedInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 119 · prototype

```
FInstancedStruct * FStateTreeCompiler::CreateNodeWithSharedInstanceData(UStateTreeState * State,const FStateTreeEditorNode & EditorNode,FStateTreeBindableStructDesc & InstanceDesc)
```

[Разбор связанной реализации](symbols-0750.md#sym-749541)

<a id="sym-750460"></a>

## FStateTreeCompiler::CreateNodeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 120 · prototype

```
TOptional<FStateTreeDataView> FStateTreeCompiler::CreateNodeInstanceData(const FStateTreeEditorNode & EditorNode,FStateTreeNodeBase & Node,FStateTreeBindableStructDesc & InstanceDesc,const FStateTreeDataHandle DataHandle,TArray<FInstancedStruct> & InstancedStructContainer)
```

[Разбор связанной реализации](symbols-0750.md#sym-749542)

<a id="sym-750461"></a>

## FStateTreeCompiler::GetAndValidateBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 131 · prototype

```
bool FStateTreeCompiler::GetAndValidateBindings(const FStateTreeBindableStructDesc & TargetStruct,FStateTreeDataView TargetValue,FValidatedPathBindings & OutValidatedBindings) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749554)

<a id="sym-750462"></a>

## FStateTreeCompiler::ValidateStructRef

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 132 · prototype

```
bool FStateTreeCompiler::ValidateStructRef(const FStateTreeBindableStructDesc & SourceStruct,const FPropertyBindingPath & SourcePath,const FStateTreeBindableStructDesc & TargetStruct,const FPropertyBindingPath & TargetPath) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749552)

<a id="sym-750463"></a>

## FStateTreeCompiler::ValidateBindingOnNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 134 · prototype

```
bool FStateTreeCompiler::ValidateBindingOnNode(const FStateTreeBindableStructDesc & TargetStruct,const FPropertyBindingPath & TargetPath) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749553)

<a id="sym-750464"></a>

## FStateTreeCompiler::CompileAndValidateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 135 · prototype

```
bool FStateTreeCompiler::CompileAndValidateNode(const UStateTreeState * SourceState,const FStateTreeBindableStructDesc & InstanceDesc,FStructView NodeView,const FStateTreeDataView InstanceData)
```

[Разбор связанной реализации](symbols-0750.md#sym-749548)

<a id="sym-750465"></a>

## FStateTreeCompiler::InstantiateStructSubobjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 137 · prototype

```
void FStateTreeCompiler::InstantiateStructSubobjects(FStructView Struct)
```

[Разбор связанной реализации](symbols-0750.md#sym-749558)

<a id="sym-750466"></a>

## FStateTreeCompiler::NotifyInternalPost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 139 · prototype

```
bool FStateTreeCompiler::NotifyInternalPost()
```

[Разбор связанной реализации](symbols-0750.md#sym-749559)

<a id="sym-750467"></a>

## FStateTreeCompiler::CreateBindingSourceStructsForNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 141 · prototype

```
void FStateTreeCompiler::CreateBindingSourceStructsForNode(const FStateTreeEditorNode & EditorNode,const FStateTreeBindableStructDesc & InstanceDesc)
```

[Разбор связанной реализации](symbols-0750.md#sym-749565)

<a id="sym-750468"></a>

## FStateTreeCompiler::GetStatePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 143 · prototype

```
const FString & FStateTreeCompiler::GetStatePath(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749566)

<a id="sym-750469"></a>

## UE::StateTree::Compiler::FValidationResult::FValidationResult

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 190 · prototype

```
UE::StateTree::Compiler::FValidationResult::FValidationResult()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750470"></a>

## UE::StateTree::Compiler::FValidationResult::FValidationResult

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 191 · function

```
UE::StateTree::Compiler::FValidationResult::FValidationResult(const bool bInResult,const int32 InValue,const int32 InMaxValue)
```

AST · строки 191–191

```
191 Инициализирует — : bResult(bInResult), Value(InValue), MaxValue(InMaxValue)
191 Пустое тело функции.
```

<a id="sym-750471"></a>

## UE::StateTree::Compiler::FValidationResult::DidSucceed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 194 · function

```
bool UE::StateTree::Compiler::FValidationResult::DidSucceed() const
```

Результат определяет оператор == для левого операнда bResult и правого операнда true.

AST · строки 194–194

```
194 Возвращает bResult == true
```

<a id="sym-750472"></a>

## UE::StateTree::Compiler::FValidationResult::DidFail

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 197 · function

```
bool UE::StateTree::Compiler::FValidationResult::DidFail() const
```

Результат определяет оператор == для левого операнда bResult и правого операнда false.

AST · строки 197–197

```
197 Возвращает bResult == false
```

<a id="sym-750473"></a>

## UE::StateTree::Compiler::FValidationResult::Log

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 205 · prototype

```
void UE::StateTree::Compiler::FValidationResult::Log(FStateTreeCompilerLog & Log,const TCHAR * ContextText,const FStateTreeBindableStructDesc & ContextStruct=FStateTreeBindableStructDesc ()) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749506)

Комментарий исходника

```
Logs common validation for IsValidIndex16(), IsValidIndex8(), IsValidCount16(), IsValidCount8().
@param Log reference to the compiler log.
@param ContextText Text identifier for the context where the test is done.
@param ContextStruct Struct identifier for the context where the test is done.
```

<a id="sym-750474"></a>

## UE::StateTree::Compiler::IsValidIndex16

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 217 · function

```
FValidationResult UE::StateTree::Compiler::IsValidIndex16(const int32 Index)
```

AST · строки 217–220

```
219 Возвращает FValidationResult(Index == INDEX_NONE || (Index >= 0 && Index < MAX_uint16), Index, MAX_uint16 - 1)
```

<a id="sym-750475"></a>

## UE::StateTree::Compiler::IsValidIndex8

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 227 · function

```
FValidationResult UE::StateTree::Compiler::IsValidIndex8(const int32 Index)
```

AST · строки 227–230

```
229 Возвращает FValidationResult(Index == INDEX_NONE || (Index >= 0 && Index < MAX_uint8), Index, MAX_uint8 - 1)
```

<a id="sym-750476"></a>

## UE::StateTree::Compiler::IsValidCount16

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 237 · function

```
FValidationResult UE::StateTree::Compiler::IsValidCount16(const int32 Count)
```

Возвращает результат FValidationResult с аргументами Count >= 0 && Count <= MAX_uint16, Count, MAX_uint16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FValidationResult(Count >= 0 && Count <= MAX_uint16, Count, MAX_uint16)
```

<a id="sym-750477"></a>

## UE::StateTree::Compiler::IsValidCount8

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 247 · function

```
FValidationResult UE::StateTree::Compiler::IsValidCount8(const int32 Count)
```

Возвращает результат FValidationResult с аргументами Count >= 0 && Count <= MAX_uint8, Count, MAX_uint8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает FValidationResult(Count >= 0 && Count <= MAX_uint8, Count, MAX_uint8)
```

<a id="sym-750478"></a>

## UE::StateTree::Compiler::GetBaseStructFromMetaData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompiler.h, строка 258 · prototype

```
const UScriptStruct * UE::StateTree::Compiler::GetBaseStructFromMetaData(const FProperty * Property,FString & OutBaseStructName)
```

[Разбор связанной реализации](symbols-0750.md#sym-749507)

Комментарий исходника

```
Returns UScriptStruct defined in "BaseStruct" metadata of given property.
@param Property Handle to property where value is got from.
@param OutBaseStructName Handle to property where value is got from.
@return Script struct defined by the BaseStruct or nullptr if not found.
```

<a id="sym-750479"></a>

## FStateTreeCompilerLogMessage::FStateTreeCompilerLogMessage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 19 · prototype

```
FStateTreeCompilerLogMessage::FStateTreeCompilerLogMessage()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750480"></a>

## FStateTreeCompilerLogMessage::FStateTreeCompilerLogMessage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 20 · function

```
FStateTreeCompilerLogMessage::FStateTreeCompilerLogMessage(const EMessageSeverity::Type InSeverity,const UStateTreeState * InState,const FStateTreeBindableStructDesc & InItem,const FString & InMessage)
```

AST · строки 20–26

```
21 Инициализирует — : Severity(InSeverity) , State(InState) , Item(InItem) , Message(InMessage)
25 Пустое тело функции.
```

<a id="sym-750481"></a>

## FStateTreeCompilerLog::PushState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 52 · function

```
void FStateTreeCompilerLog::PushState(const UStateTreeState * InState)
```

Передаёт управление StateStack.Add с аргументами InState. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает StateStack.Add(InState)
```

<a id="sym-750482"></a>

## FStateTreeCompilerLog::PopState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 58 · function

```
void FStateTreeCompilerLog::PopState(const UStateTreeState * InState)
```

AST · строки 58–63

```
61 Вызывает check(StateStack.Num() > 0 && StateStack.Last() == InState)
62 Вызывает StateStack.Pop()
```

<a id="sym-750483"></a>

## FStateTreeCompilerLog::CurrentState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 66 · function

```
const UStateTreeState * FStateTreeCompilerLog::CurrentState() const
```

AST · строки 66–66

```
66 Возвращает StateStack.Num() > 0 ? StateStack.Last() : nullptr
```

<a id="sym-750484"></a>

## FStateTreeCompilerLog::Report

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 74 · function

```
void FStateTreeCompilerLog::Report(EMessageSeverity::Type InSeverity,const FStateTreeBindableStructDesc & InItem,const FString & InMessage)
```

AST · строки 74–77

```
76 Вызывает Messages.Emplace(InSeverity, CurrentState(), InItem, InMessage)
```

<a id="sym-750485"></a>

## FStateTreeCompilerLog::Reportf

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 81 · function

```
void FStateTreeCompilerLog::Reportf(EMessageSeverity::Type InSeverity,const FStateTreeBindableStructDesc & InItem,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 81–87

```
86 Вызывает Report(InSeverity, InItem, FString::Printf(Fmt, Args...))
```

<a id="sym-750486"></a>

## FStateTreeCompilerLog::Reportf

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 91 · function

```
void FStateTreeCompilerLog::Reportf(EMessageSeverity::Type InSeverity,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 91–94

```
93 Вызывает Report(InSeverity, FStateTreeBindableStructDesc(), FString::Printf(Fmt, Args...))
```

<a id="sym-750487"></a>

## FStateTreeCompilerLog::ToTokenizedMessages

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 97 · prototype

```
UE_API TArray<TSharedRef<FTokenizedMessage>> FStateTreeCompilerLog::ToTokenizedMessages() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749567)

Комментарий исходника

```
Generates tokenized messages from the messages in this log
```

<a id="sym-750488"></a>

## FStateTreeCompilerLog::AppendToLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 100 · prototype

```
UE_API void FStateTreeCompilerLog::AppendToLog(class IMessageLogListing * LogListing) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749569)

Комментарий исходника

```
Appends StateTree log to log listing.
```

<a id="sym-750489"></a>

## FStateTreeCompilerLog::DumpToLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 103 · prototype

```
UE_API void FStateTreeCompilerLog::DumpToLog(const FLogCategoryBase & Category) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749570)

Комментарий исходника

```
Dumps StateTree log to log.
```

<a id="sym-750490"></a>

## FStateTreeCompilerLog::DumpToLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 109 · prototype

```
UE_API void FStateTreeCompilerLog::DumpToLog(const UStateTree * Asset,const FLogCategoryBase & Category) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749571)

Комментарий исходника

```
Dumps StateTree log to log.
Append the asset to the log if there are any messages.
```

<a id="sym-750491"></a>

## FStateTreeCompilerLogStateScope::FStateTreeCompilerLogStateScope

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 122 · function

```
FStateTreeCompilerLogStateScope::FStateTreeCompilerLogStateScope(const UStateTreeState * InState,FStateTreeCompilerLog & InLog)
```

AST · строки 122–127

```
123 Инициализирует — : Log(InLog) , State(InState)
126 Вызывает Log.PushState(State)
```

<a id="sym-750492"></a>

## FStateTreeCompilerLogStateScope::~FStateTreeCompilerLogStateScope

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerLog.h, строка 129 · function

```
FStateTreeCompilerLogStateScope::~FStateTreeCompilerLogStateScope()
```

Передаёт управление Log.PopState с аргументами State. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Log.PopState(State)
```

<a id="sym-750493"></a>

## UE::StateTree::Compiler::FCompilerManager::Startup

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 18 · prototype

```
UE_API void UE::StateTree::Compiler::FCompilerManager::Startup()
```

[Разбор связанной реализации](symbols-0750.md#sym-749647)

<a id="sym-750494"></a>

## UE::StateTree::Compiler::FCompilerManager::Shutdown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 19 · prototype

```
UE_API void UE::StateTree::Compiler::FCompilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0750.md#sym-749648)

<a id="sym-750495"></a>

## UE::StateTree::Compiler::FCompilerManager::QueueForCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 28 · prototype

```
UE_API void UE::StateTree::Compiler::FCompilerManager::QueueForCompilation(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749649)

Комментарий исходника

```
Queue the compilation of a dirty state tree asset for later.
The public step will be compiled synchronously if it is dirty.
The internal step will be compiled when requested by the game or asynchronously.
Queuing state tree asset can be disabled with cvar. When disabled, this function behaves like CompileSynchronously.
@note Can only compile on the game thread or async loading thread.
```

<a id="sym-750496"></a>

## UE::StateTree::Compiler::FCompilerManager::FlushCompilationQueue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 35 · prototype

```
UE_API void UE::StateTree::Compiler::FCompilerManager::FlushCompilationQueue()
```

[Разбор связанной реализации](symbols-0750.md#sym-749650)

Комментарий исходника

```
Compile the internal steps of all queued state tree assets.
Sort them to compile them with regard to their dependencies.
@note Can only flush on the game thread.
```

<a id="sym-750497"></a>

## UE::StateTree::Compiler::FCompilerManager::CompileSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 43 · prototype

```
UE_API bool UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749651)

Комментарий исходника

```
Compile the public and internal steps of a state tree asset.
It will compile all the pending state tree asset dependencies if they are queued.
@return whether the compilation succeeded or failed.
@note Can only compile on the game thread or async loading thread.
```

<a id="sym-750498"></a>

## UE::StateTree::Compiler::FCompilerManager::CompileSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 44 · prototype

```
UE_API bool UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

[Разбор связанной реализации](symbols-0750.md#sym-749652)

<a id="sym-750499"></a>

## UE::StateTree::Compiler::FCompilerManager::CompileIfNeededSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 52 · prototype

```
UE_API TOptional<bool> UE::StateTree::Compiler::FCompilerManager::CompileIfNeededSynchronously(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749653)

Комментарий исходника

```
Compile the public and internal steps of a state tree asset only if the editor data changed.
It will compile all the pending state tree asset dependencies if they are queued.
@return whether the compilation succeeded or failed. The optional is not set if a compilation was not necessary.
@note Can only compile on the game thread or async loading thread.
```

<a id="sym-750500"></a>

## UE::StateTree::Compiler::FCompilerManager::CacheEditorBindingExternalDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 59 · prototype

```
UE_API void UE::StateTree::Compiler::FCompilerManager::CacheEditorBindingExternalDependencies(TNotNull<UStateTreeEditorData * > EditorData)
```

[Разбор связанной реализации](symbols-0750.md#sym-749654)

Комментарий исходника

```
Cache dependent external objects for tree's editor bindings.
This includes any objects outside StateTree and CoreModule, that editor bindings are dependent on.
This function gets called when EditorData updates its bindings.
```

<a id="sym-750501"></a>

## UE::StateTree::Compiler::FCompilerManager::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 62 · prototype

```
UE_API void UE::StateTree::Compiler::FCompilerManager::MarkAsModified(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749655)

Комментарий исходника

```
Track a state tree as dirty for compilation.
```

<a id="sym-750502"></a>

## UE::StateTree::Compiler::FCompilerManager::FCompilerManager

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 65 · prototype

```
UE::StateTree::Compiler::FCompilerManager::FCompilerManager()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-750503"></a>

## UE::StateTree::Compiler::FCompilerManager::FCompilerManager

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 66 · prototype

```
UE::StateTree::Compiler::FCompilerManager::FCompilerManager(const FCompilerManager &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-750504"></a>

## UE::StateTree::Compiler::FCompilerManager::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeCompilerManager.h, строка 67 · prototype

```
FCompilerManager & UE::StateTree::Compiler::FCompilerManager::operator =(const FCompilerManager &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-750505"></a>

## UStateTreeEditingSubsystem::UStateTreeEditingSubsystem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 24 · prototype

```
UE_API UStateTreeEditingSubsystem::UStateTreeEditingSubsystem()
```

[Разбор связанной реализации](symbols-0750.md#sym-749729)

<a id="sym-750506"></a>

## UStateTreeEditingSubsystem::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 25 · prototype

```
UE_API void UStateTreeEditingSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0750.md#sym-749730)

<a id="sym-750507"></a>

## UStateTreeEditingSubsystem::FindViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 27 · prototype

```
UE_API TSharedPtr<FStateTreeViewModel> UStateTreeEditingSubsystem::FindViewModel(TNotNull<const UStateTree * > InStateTree) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749735)

<a id="sym-750508"></a>

## UStateTreeEditingSubsystem::FindOrAddViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 28 · prototype

```
UE_API TSharedRef<FStateTreeViewModel> UStateTreeEditingSubsystem::FindOrAddViewModel(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749736)

<a id="sym-750509"></a>

## UStateTreeEditingSubsystem::GetStateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 31 · prototype

```
UE_API TSharedRef<SWidget> UStateTreeEditingSubsystem::GetStateTreeView(TSharedRef<FStateTreeViewModel> InViewModel,const TSharedRef<FUICommandList> & TreeViewCommandList)
```

[Разбор связанной реализации](symbols-0750.md#sym-749737)

Комментарий исходника

```
Create a state tree view widget for the viewmodel.
```

<a id="sym-750510"></a>

## UStateTreeEditingSubsystem::CompileStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 37 · prototype

```
UE_API bool UStateTreeEditingSubsystem::CompileStateTree(TNotNull<UStateTree * > InStateTree,FStateTreeCompilerLog & InOutLog)
```

[Разбор связанной реализации](symbols-0750.md#sym-749731)

Комментарий исходника

```
Compile the state tree asset.
It will compile the public and internal steps.
```

<a id="sym-750511"></a>

## UStateTreeEditingSubsystem::NeedsRecompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 40 · prototype

```
UE_API bool UStateTreeEditingSubsystem::NeedsRecompile(TNotNull<const UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749732)

Комментарий исходника

```
Whether the state tree asset is dirty and requires a compilation.
```

<a id="sym-750512"></a>

## UStateTreeEditingSubsystem::MarkAsPubliclyModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 47 · prototype

```
UE_API void UStateTreeEditingSubsystem::MarkAsPubliclyModified(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749733)

Комментарий исходника

```
Mark the public and the internal steps of the state tree asset as dirty.
It will require the state tree to be compiled before it can be used.
It will affect the other assets that reference the state tree asset.
```

<a id="sym-750513"></a>

## UStateTreeEditingSubsystem::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 53 · prototype

```
UE_API void UStateTreeEditingSubsystem::MarkAsModified(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749734)

Комментарий исходника

```
Mark the internal step of the state tree asset as dirty.
It will require the state tree to be compiled before it can be used.
```

<a id="sym-750514"></a>

## UStateTreeEditingSubsystem::ValidateStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 60 · prototype

```
UE_API void UStateTreeEditingSubsystem::ValidateStateTree(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749738)

Комментарий исходника

```
Validates and applies the schema restrictions on the StateTree.
Also serves as the "safety net" of fixing up editor data following an editor operation.
Updates state's link, removes the unused node while validating the StateTree asset.
```

<a id="sym-750515"></a>

## UStateTreeEditingSubsystem::CalculateStateTreeHash

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 63 · prototype

```
UE_API uint32 UStateTreeEditingSubsystem::CalculateStateTreeHash(TNotNull<const UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749752)

Комментарий исходника

```
Calculates editor data hash of the asset.
```

<a id="sym-750516"></a>

## UStateTreeEditingSubsystem::HandlePostGarbageCollect

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 66 · prototype

```
void UStateTreeEditingSubsystem::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-0750.md#sym-749753)

<a id="sym-750517"></a>

## UStateTreeEditingSubsystem::HandlePostCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditingSubsystem.h, строка 67 · prototype

```
void UStateTreeEditingSubsystem::HandlePostCompile(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749754)

<a id="sym-750518"></a>

## FStateTreeEditorBreakpoint::FStateTreeEditorBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 38 · prototype

```
FStateTreeEditorBreakpoint::FStateTreeEditorBreakpoint()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750519"></a>

## FStateTreeEditorBreakpoint::FStateTreeEditorBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 39 · function

```
FStateTreeEditorBreakpoint::FStateTreeEditorBreakpoint(const FGuid & ID,const EStateTreeBreakpointType BreakpointType)
```

AST · строки 39–43

```
40 Инициализирует — : ID(ID) , BreakpointType(BreakpointType)
42 Пустое тело функции.
```

<a id="sym-750520"></a>

## UStateTreeEditorData::UStateTreeEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 70 · prototype

```
UE_API UStateTreeEditorData::UStateTreeEditorData()
```

[Разбор связанной реализации](symbols-0750.md#sym-749807)

<a id="sym-750521"></a>

## UStateTreeEditorData::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 74 · prototype

```
UStateTreeEditorData * UStateTreeEditorData::GetEditorData(UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749808)

Комментарий исходника

```
@return The editor data for a StateTree asset, or nullptr if unavailable.
```

<a id="sym-750522"></a>

## UStateTreeEditorData::PostInitProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 76 · prototype

```
UE_API void UStateTreeEditorData::PostInitProperties()
```

[Разбор связанной реализации](symbols-0750.md#sym-749810)

<a id="sym-750523"></a>

## UStateTreeEditorData::Serialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 77 · prototype

```
UE_API void UStateTreeEditorData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0750.md#sym-749811)

<a id="sym-750524"></a>

## UStateTreeEditorData::GetBindableStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 80 · prototype

```
UE_API void UStateTreeEditorData::GetBindableStructs(const FGuid TargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749820)

Комментарий исходника

```
~ Begin IStateTreeEditorPropertyBindingsOwner interface
```

<a id="sym-750525"></a>

## UStateTreeEditorData::GetBindableStructByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 81 · prototype

```
UE_API bool UStateTreeEditorData::GetBindableStructByID(const FGuid StructID,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutStructDesc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749835)

<a id="sym-750526"></a>

## UStateTreeEditorData::GetBindingDataViewByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 82 · prototype

```
UE_API bool UStateTreeEditorData::GetBindingDataViewByID(const FGuid StructID,FPropertyBindingDataView & OutDataView) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749837)

<a id="sym-750527"></a>

## UStateTreeEditorData::GetPropertyEditorBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 83 · function

```
const FStateTreeEditorPropertyBindings * UStateTreeEditorData::GetPropertyEditorBindings() const
```

Применяет унарный оператор & к EditorBindings и возвращает результат.

AST · строки 83–86

```
85 Возвращает &EditorBindings
```

<a id="sym-750528"></a>

## UStateTreeEditorData::GetEditorPropertyBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 88 · function

```
FPropertyBindingBindingCollection * UStateTreeEditorData::GetEditorPropertyBindings()
```

Применяет унарный оператор & к EditorBindings и возвращает результат.

AST · строки 88–91

```
90 Возвращает &EditorBindings
```

<a id="sym-750529"></a>

## UStateTreeEditorData::GetEditorPropertyBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 93 · function

```
const FPropertyBindingBindingCollection * UStateTreeEditorData::GetEditorPropertyBindings() const
```

Применяет унарный оператор & к EditorBindings и возвращает результат.

AST · строки 93–96

```
95 Возвращает &EditorBindings
```

<a id="sym-750530"></a>

## UStateTreeEditorData::GetPropertyEditorBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 98 · function

```
FStateTreeEditorPropertyBindings * UStateTreeEditorData::GetPropertyEditorBindings()
```

Применяет унарный оператор & к EditorBindings и возвращает результат.

AST · строки 98–101

```
100 Возвращает &EditorBindings
```

<a id="sym-750531"></a>

## UStateTreeEditorData::FindContextData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 103 · prototype

```
UE_API FStateTreeBindableStructDesc UStateTreeEditorData::FindContextData(const UStruct * ObjectType,const FString ObjectNameHint) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749825)

<a id="sym-750532"></a>

## UStateTreeEditorData::CanCreateParameter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 105 · prototype

```
UE_API bool UStateTreeEditorData::CanCreateParameter(const FGuid InStructID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749830)

<a id="sym-750533"></a>

## UStateTreeEditorData::CreateParametersForStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 106 · prototype

```
UE_API void UStateTreeEditorData::CreateParametersForStruct(const FGuid InStructID,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

[Разбор связанной реализации](symbols-0750.md#sym-749832)

<a id="sym-750534"></a>

## UStateTreeEditorData::OnPropertyBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 109 · prototype

```
UE_API void UStateTreeEditorData::OnPropertyBindingChanged(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0750.md#sym-749834)

Комментарий исходника

```
todo: (jira UE-337309) we have many sites that manipulate state/node which will change bindings, but not calling this function. Currently it is only called when you change binding from the details view
```

<a id="sym-750535"></a>

## UStateTreeEditorData::AppendBindablePropertyFunctionStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 111 · prototype

```
UE_API void UStateTreeEditorData::AppendBindablePropertyFunctionStructs(TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & InOutStructs) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749828)

<a id="sym-750536"></a>

## UStateTreeEditorData::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 120 · prototype

```
UE_API FText UStateTreeEditorData::GetNodeDescription(const FStateTreeEditorNode & Node,const EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749853)

Комментарий исходника

```
Returns the description for the node for UI.
Handles the name override logic, figures out required data for the GetDescription() call, and handles the fallbacks.
@return description for the node.
```

<a id="sym-750537"></a>

## UStateTreeEditorData::OnParametersChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 123 · prototype

```
UE_API void UStateTreeEditorData::OnParametersChanged(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749813)

<a id="sym-750538"></a>

## UStateTreeEditorData::OnStateParametersChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 124 · prototype

```
UE_API void UStateTreeEditorData::OnStateParametersChanged(const UStateTree & StateTree,const FGuid StateID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749814)

<a id="sym-750539"></a>

## UStateTreeEditorData::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 125 · prototype

```
UE_API void UStateTreeEditorData::BeginDestroy()
```

[Разбор связанной реализации](symbols-0750.md#sym-749812)

<a id="sym-750540"></a>

## UStateTreeEditorData::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 126 · prototype

```
UE_API void UStateTreeEditorData::PostLoad()
```

[Разбор связанной реализации](symbols-0750.md#sym-749815)

<a id="sym-750541"></a>

## UStateTreeEditorData::PostEditChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 127 · prototype

```
UE_API void UStateTreeEditorData::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749817)

<a id="sym-750542"></a>

## UStateTreeEditorData::PostDuplicate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 128 · prototype

```
UE_API void UStateTreeEditorData::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0750.md#sym-749819)

<a id="sym-750543"></a>

## UStateTreeEditorData::GetRootParametersGuid

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 132 · function

```
FGuid UStateTreeEditorData::GetRootParametersGuid() const
```

AST · строки 132–135

```
134 Возвращает RootParametersGuid
```

<a id="sym-750544"></a>

## UStateTreeEditorData::GetRootParametersPropertyBag

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 138 · function

```
const FInstancedPropertyBag & UStateTreeEditorData::GetRootParametersPropertyBag() const
```

Границы Ctags · строки 138–141

```
140 Возвращает RootParameterPropertyBag
```

<a id="sym-750545"></a>

## UStateTreeEditorData::GetStateByStructID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 144 · prototype

```
UE_API const UStateTreeState * UStateTreeEditorData::GetStateByStructID(const FGuid TargetStructID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749839)

Комментарий исходника

```
@returns parent state of a struct, or nullptr if not found.
```

<a id="sym-750546"></a>

## UStateTreeEditorData::GetStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 147 · prototype

```
UE_API const UStateTreeState * UStateTreeEditorData::GetStateByID(const FGuid StateID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749841)

Комментарий исходника

```
@returns state based on its ID, or nullptr if not found.
```

<a id="sym-750547"></a>

## UStateTreeEditorData::GetMutableStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 150 · prototype

```
UE_API UStateTreeState * UStateTreeEditorData::GetMutableStateByID(const FGuid StateID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749842)

Комментарий исходника

```
@returns mutable state based on its ID, or nullptr if not found.
```

<a id="sym-750548"></a>

## UStateTreeEditorData::GetAllStructValues

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 153 · prototype

```
UE_API void UStateTreeEditorData::GetAllStructValues(TMap<FGuid,const FStateTreeDataView> & OutAllValues) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749846)

Комментарий исходника

```
@returns the IDs and instance values of all bindable structs in the StateTree.
```

<a id="sym-750549"></a>

## UStateTreeEditorData::GetAllStructValues

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 156 · prototype

```
UE_API void UStateTreeEditorData::GetAllStructValues(TMap<FGuid,const FPropertyBindingDataView> & OutAllValues) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749844)

Комментарий исходника

```
@returns the IDs and instance values of all bindable structs in the StateTree.
```

<a id="sym-750550"></a>

## UStateTreeEditorData::VisitHierarchy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 162 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitHierarchy(TFunctionRef<EStateTreeVisitor (UStateTreeState & State,UStateTreeState * ParentState)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749870)

Комментарий исходника

```
Iterates over all structs that are related to binding
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750551"></a>

## UStateTreeEditorData::VisitGlobalNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 168 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitGlobalNodes(TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749871)

Комментарий исходника

```
Iterates over all structs at the global level (context, tree parameters, evaluators, global tasks) that are related to binding.
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750552"></a>

## UStateTreeEditorData::VisitHierarchyNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 174 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitHierarchyNodes(TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749874)

Комментарий исходника

```
Iterates over all structs in the state hierarchy that are related to binding.
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750553"></a>

## UStateTreeEditorData::VisitAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 180 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitAllNodes(TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749876)

Комментарий исходника

```
Iterates over all structs that are related to binding.
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750554"></a>

## UStateTreeEditorData::VisitStateNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 186 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitStateNodes(const UStateTreeState & State,TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749863)

Комментарий исходника

```
Iterates over all nodes in a given state.
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750555"></a>

## UStateTreeEditorData::VisitStructBoundPropertyFunctions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 192 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitStructBoundPropertyFunctions(FGuid StructID,const FString & StatePath,TFunctionRef<EStateTreeVisitor (const FStateTreeEditorNode & EditorNode,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749866)

Комментарий исходника

```
Iterates recursively over all property functions of the provided node. Also nested ones.
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750556"></a>

## UStateTreeEditorData::VisitStateBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 198 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::VisitStateBindings(TNotNull<const UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (TNotNull<const UStateTreeState * > State,const FStateTreePropertyPathBinding & Binding,const FStateTreeBindableStructDesc & BindingTargetNodeDesc,const FStateTreeDataView BindingTargetNodeValue)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749867)

Комментарий исходника

```
Iterates over all bindings whose target path is in a given state.
@param InFunc function called at each binding, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750557"></a>

## UStateTreeEditorData::GetAccessibleStructsInExecutionPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 206 · prototype

```
UE_API void UStateTreeEditorData::GetAccessibleStructsInExecutionPath(const TConstArrayView<const UStateTreeState * > Path,const FGuid TargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749821)

Комментарий исходника

```
Returns array of nodes along the execution path, up to the TargetStruct.
@param Path The states to visit during the check
@param TargetStructID The ID of the node where to stop.
@param OutStructDescs Array of nodes accessible on the given path.
```

<a id="sym-750558"></a>

## UStateTreeEditorData::EnumerateBindablePropertyFunctionNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 213 · prototype

```
UE_API EStateTreeVisitor UStateTreeEditorData::EnumerateBindablePropertyFunctionNodes(TFunctionRef<EStateTreeVisitor (const UScriptStruct * NodeStruct,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749827)

Комментарий исходника

```
Iterates over all template property function nodes.
Note it is different from calling VisitStructBoundPropertyFunctions which returns the instanced property functions for a node.
@param InFunc function called at each node, should return Continue if visiting is continued or Break to stop.
```

<a id="sym-750559"></a>

## UStateTreeEditorData::GetAccessibleStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 216 · function

```
void UStateTreeEditorData::GetAccessibleStruct(const TConstArrayView<const UStateTreeState * > Path,const FGuid TargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

Передаёт управление GetAccessibleStructsInExecutionPath с аргументами Path, TargetStructID, OutStructDescs. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает GetAccessibleStructsInExecutionPath(Path, TargetStructID, OutStructDescs)
```

<a id="sym-750560"></a>

## UStateTreeEditorData::GetExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 223 · function

```
ExtensionType * UStateTreeEditorData::GetExtension()
```

AST · строки 223–226

```
225 Возвращает CastChecked<ExtensionType>(K2_GetExtension(ExtensionType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-750561"></a>

## UStateTreeEditorData::GetOrCreateExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 230 · function

```
ExtensionType * UStateTreeEditorData::GetOrCreateExtension()
```

AST · строки 230–243

```
232 Операция — static_assert(std::is_base_of_v<UStateTreeEditorDataExtension, ExtensionType>, "Using a non state tree editor data class as extension.");
234 Если (ExtensionType* FoundExtension = CastChecked<ExtensionType>(K2_GetExtension(ExtensionType::StaticClass()), ECastCheckedType::NullAllowed))
236   Возвращает FoundExtension
239 Объявляет — UStateTreeEditorDataExtension* Result = NewObject<UStateTreeEditorDataExtension>(this, ExtensionType::StaticClass());
240 Вызывает Extensions.Add(Result)
242 Возвращает CastChecked<ExtensionType>(Result)
```

<a id="sym-750562"></a>

## UStateTreeEditorData::K2_GetExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 247 · prototype

```
UE_API UStateTreeEditorDataExtension * UStateTreeEditorData::K2_GetExtension(TSubclassOf<UStateTreeEditorDataExtension> ExtensionType)
```

[Разбор связанной реализации](symbols-0750.md#sym-749824)

Комментарий исходника

```
Find the first extension of the requested type.
```

<a id="sym-750563"></a>

## UStateTreeEditorData::ReparentStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 250 · prototype

```
UE_API void UStateTreeEditorData::ReparentStates()
```

[Разбор связанной реализации](symbols-0750.md#sym-749848)

Комментарий исходника

```
Make sure the child and parent states are pointing to each other.
```

<a id="sym-750564"></a>

## UStateTreeEditorData::FixDuplicateIDs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 252 · prototype

```
UE_API void UStateTreeEditorData::FixDuplicateIDs()
```

[Разбор связанной реализации](symbols-0750.md#sym-749854)

Комментарий исходника

```
Fix any nodes or bindings with duplicated ID.
```

<a id="sym-750565"></a>

## UStateTreeEditorData::UpdateBindingsInstanceStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 255 · function

```
void UStateTreeEditorData::UpdateBindingsInstanceStructs()
```

Передаёт управление UpdateBindings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает UpdateBindings()
```

<a id="sym-750566"></a>

## UStateTreeEditorData::UpdateBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 261 · prototype

```
UE_API void UStateTreeEditorData::UpdateBindings()
```

[Разбор связанной реализации](symbols-0750.md#sym-749859)

Комментарий исходника

```
Update the editor binding segments and cache editor bindings dependency.
```

<a id="sym-750567"></a>

## UStateTreeEditorData::RemoveInvalidBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 264 · prototype

```
UE_API void UStateTreeEditorData::RemoveInvalidBindings()
```

[Разбор связанной реализации](symbols-0750.md#sym-749861)

Комментарий исходника

```
Remove invalid editor property bindings.
```

<a id="sym-750568"></a>

## UStateTreeEditorData::AddSubTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 272 · function

```
UStateTreeState & UStateTreeEditorData::AddSubTree(const FName Name,EStateTreeStateType StateType=EStateTreeStateType::State)
```

Границы Ctags · строки 272–280

```
274 Объявляет — UStateTreeState* SubTreeState = NewObject<UStateTreeState>(this, FName(), RF_Transactional);
275 Вызывает check(SubTreeState)
276 Записывает в SubTreeState->Name значение Name
277 Записывает в SubTreeState->Type значение StateType
278 Вызывает SubTrees.Add(SubTreeState)
279 Возвращает *SubTreeState
```

<a id="sym-750569"></a>

## UStateTreeEditorData::AddRootState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 286 · function

```
UStateTreeState & UStateTreeEditorData::AddRootState()
```

Границы Ctags · строки 286–289

```
288 Возвращает AddSubTree(FName(TEXT("Root")))
```

<a id="sym-750570"></a>

## UStateTreeEditorData::AddEvaluator

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 296 · function

```
TStateTreeEditorNode<T> & UStateTreeEditorData::AddEvaluator(TArgs &&...InArgs)
```

Границы Ctags · строки 296–302

```
298 Объявляет — FStateTreeEditorNode& EditorNode = Evaluators.AddDefaulted_GetRef();
299 Вызывает EditorNode.InitializeAs<T>(this, Forward<TArgs>(InArgs)...)
300 Вызывает OnNodeAdded(EditorNode)
301 Возвращает static_cast<TStateTreeEditorNode<T>&>(EditorNode)
```

<a id="sym-750571"></a>

## UStateTreeEditorData::AddGlobalTask

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 309 · function

```
TStateTreeEditorNode<T> & UStateTreeEditorData::AddGlobalTask(TArgs &&...InArgs)
```

Границы Ctags · строки 309–315

```
311 Объявляет — FStateTreeEditorNode& EditorNode = GlobalTasks.AddDefaulted_GetRef();
312 Вызывает EditorNode.InitializeAs<T>(this, Forward<TArgs>(InArgs)...)
313 Вызывает OnNodeAdded(EditorNode)
314 Возвращает static_cast<TStateTreeEditorNode<T>&>(EditorNode)
```

<a id="sym-750572"></a>

## UStateTreeEditorData::AddPropertyBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 320 · function

```
void UStateTreeEditorData::AddPropertyBinding(const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath)
```

Передаёт управление EditorBindings.AddBinding с аргументами SourcePath, TargetPath. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает EditorBindings.AddBinding(SourcePath, TargetPath)
```

<a id="sym-750573"></a>

## UStateTreeEditorData::AddPropertyBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 328 · function

```
void UStateTreeEditorData::AddPropertyBinding(const UScriptStruct * PropertyFunctionNodeStruct,TConstArrayView<FPropertyBindingPathSegment> SourcePathSegments,const FPropertyBindingPath & TargetPath)
```

Передаёт управление EditorBindings.AddFunctionBinding с аргументами PropertyFunctionNodeStruct, SourcePathSegments, TargetPath. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает EditorBindings.AddFunctionBinding(PropertyFunctionNodeStruct, SourcePathSegments, TargetPath)
```

<a id="sym-750574"></a>

## UStateTreeEditorData::RemovePropertyBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 336 · function

```
void UStateTreeEditorData::RemovePropertyBinding(const FPropertyBindingPath & TargetPath)
```

AST · строки 336–340

```
338 Объявляет — constexpr FPropertyBindingBindingCollection::ESearchMode SearchMode = FPropertyBindingBindingCollection::ESearchMode::Includes;
339 Вызывает EditorBindings.RemoveBindings(TargetPath, SearchMode)
```

<a id="sym-750575"></a>

## UStateTreeEditorData::AddPropertyBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 345 · function

```
bool UStateTreeEditorData::AddPropertyBinding(const FStateTreeEditorNode & SourceNode,const FString SourcePathStr,const FStateTreeEditorNode & TargetNode,const FString TargetPathStr)
```

AST · строки 345–357

```
347 Объявляет — FPropertyBindingPath SourcePath;
348 Объявляет — FPropertyBindingPath TargetPath;
349 Вызывает SourcePath.SetStructID(SourceNode.ID)
350 Вызывает TargetPath.SetStructID(TargetNode.ID)
351 Если (SourcePath.FromString(SourcePathStr) && TargetPath.FromString(TargetPathStr))
353   Вызывает EditorBindings.AddBinding(SourcePath, TargetPath)
354   Возвращает true
356 Возвращает false
```

<a id="sym-750576"></a>

## UStateTreeEditorData::HasAnyBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 360 · prototype

```
UE_API bool UStateTreeEditorData::HasAnyBreakpoint(FGuid ID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749877)

<a id="sym-750577"></a>

## UStateTreeEditorData::HasBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 361 · prototype

```
UE_API bool UStateTreeEditorData::HasBreakpoint(FGuid ID,EStateTreeBreakpointType BreakpointType) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749879)

<a id="sym-750578"></a>

## UStateTreeEditorData::GetBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 362 · prototype

```
UE_API const FStateTreeEditorBreakpoint * UStateTreeEditorData::GetBreakpoint(FGuid ID,EStateTreeBreakpointType BreakpointType) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749880)

<a id="sym-750579"></a>

## UStateTreeEditorData::AddBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 363 · prototype

```
UE_API void UStateTreeEditorData::AddBreakpoint(FGuid ID,EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0750.md#sym-749882)

<a id="sym-750580"></a>

## UStateTreeEditorData::RemoveBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 364 · prototype

```
UE_API bool UStateTreeEditorData::RemoveBreakpoint(FGuid ID,EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0750.md#sym-749883)

<a id="sym-750581"></a>

## UStateTreeEditorData::RemoveAllBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 365 · prototype

```
UE_API void UStateTreeEditorData::RemoveAllBreakpoints()
```

[Разбор связанной реализации](symbols-0750.md#sym-749885)

<a id="sym-750582"></a>

## UStateTreeEditorData::FindColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 373 · function

```
const FStateTreeEditorColor * UStateTreeEditorData::FindColor(const FStateTreeEditorColorRef & ColorRef) const
```

AST · строки 373–376

```
375 Возвращает Colors.Find(FStateTreeEditorColor(ColorRef))
```

<a id="sym-750583"></a>

## UStateTreeEditorData::CreateRootProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 378 · prototype

```
UE_API void UStateTreeEditorData::CreateRootProperties(TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

[Разбор связанной реализации](symbols-0750.md#sym-749850)

<a id="sym-750584"></a>

## UStateTreeEditorData::FixObjectNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 381 · prototype

```
UE_API void UStateTreeEditorData::FixObjectNodes()
```

[Разбор связанной реализации](symbols-0750.md#sym-749851)

<a id="sym-750585"></a>

## UStateTreeEditorData::DuplicateIDs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 382 · prototype

```
UE_API void UStateTreeEditorData::DuplicateIDs()
```

[Разбор связанной реализации](symbols-0750.md#sym-749856)

<a id="sym-750586"></a>

## UStateTreeEditorData::CallPostLoadOnNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 383 · prototype

```
UE_API void UStateTreeEditorData::CallPostLoadOnNodes()
```

[Разбор связанной реализации](symbols-0750.md#sym-749862)

<a id="sym-750587"></a>

## UStateTreeEditorData::OnNodeAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorData.h, строка 384 · prototype

```
UE_API void UStateTreeEditorData::OnNodeAdded(FStateTreeEditorNode & EditorNode)
```

[Разбор связанной реализации](symbols-0750.md#sym-749809)

<a id="sym-750588"></a>

## UStateTreeEditorDataExtension::PreValidate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorDataExtension.h, строка 31 · function

```
void UStateTreeEditorDataExtension::PreValidate()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-750589"></a>

## UStateTreeEditorDataExtension::Validate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorDataExtension.h, строка 40 · function

```
void UStateTreeEditorDataExtension::Validate()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-750590"></a>

## UStateTreeEditorDataExtension::HandlePostInternalCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorDataExtension.h, строка 49 · function

```
bool UStateTreeEditorDataExtension::HandlePostInternalCompile(const UE::StateTree::Compiler::FPostInternalContext & Context)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-750591"></a>

## UStateTreeEditorDataExtension::CustomizeDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorDataExtension.h, строка 55 · function

```
void UStateTreeEditorDataExtension::CustomizeDetails(TNonNullPtr<UStateTreeState> State,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-750592"></a>

## UStateTreeEditorDataExtension::GetStateTreeEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorDataExtension.h, строка 60 · function

```
UStateTreeEditorData * UStateTreeEditorDataExtension::GetStateTreeEditorData() const
```

Возвращает результат GetOuterUStateTreeEditorData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает GetOuterUStateTreeEditorData()
```

<a id="sym-750593"></a>

## UStateTreeEditorMode::UStateTreeEditorMode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 25 · prototype

```
UE_API UStateTreeEditorMode::UStateTreeEditorMode()
```

[Разбор связанной реализации](symbols-0750.md#sym-749937)

<a id="sym-750594"></a>

## UStateTreeEditorMode::Enter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 27 · prototype

```
UE_API void UStateTreeEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0750.md#sym-749938)

<a id="sym-750595"></a>

## UStateTreeEditorMode::Exit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 28 · prototype

```
UE_API void UStateTreeEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0750.md#sym-749946)

<a id="sym-750596"></a>

## UStateTreeEditorMode::CreateToolkit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 29 · prototype

```
UE_API void UStateTreeEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0750.md#sym-749947)

<a id="sym-750597"></a>

## UStateTreeEditorMode::BindCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 30 · prototype

```
UE_API void UStateTreeEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0750.md#sym-749959)

<a id="sym-750598"></a>

## UStateTreeEditorMode::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 33 · prototype

```
UE_API void UStateTreeEditorMode::OnStateTreeChanged()
```

[Разбор связанной реализации](symbols-0750.md#sym-749948)

<a id="sym-750599"></a>

## UStateTreeEditorMode::BindToolkitCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 34 · prototype

```
UE_API void UStateTreeEditorMode::BindToolkitCommands(const TSharedRef<FUICommandList> & ToolkitCommands)
```

[Разбор связанной реализации](symbols-0750.md#sym-749957)

<a id="sym-750600"></a>

## UStateTreeEditorMode::OnPropertyBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 36 · prototype

```
UE_API void UStateTreeEditorMode::OnPropertyBindingChanged(const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath)
```

[Разбор связанной реализации](symbols-0750.md#sym-749958)

<a id="sym-750601"></a>

## UStateTreeEditorMode::OnIdentifierChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 37 · prototype

```
UE_API void UStateTreeEditorMode::OnIdentifierChanged(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749939)

<a id="sym-750602"></a>

## UStateTreeEditorMode::OnSchemaChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 38 · prototype

```
UE_API void UStateTreeEditorMode::OnSchemaChanged(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749940)

<a id="sym-750603"></a>

## UStateTreeEditorMode::ForceRefreshDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 39 · prototype

```
UE_API void UStateTreeEditorMode::ForceRefreshDetailsView() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749941)

<a id="sym-750604"></a>

## UStateTreeEditorMode::OnRefreshDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 40 · prototype

```
UE_API void UStateTreeEditorMode::OnRefreshDetailsView(const UStateTree & InStateTree) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749942)

<a id="sym-750605"></a>

## UStateTreeEditorMode::OnStateParametersChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 41 · prototype

```
UE_API void UStateTreeEditorMode::OnStateParametersChanged(const UStateTree & InStateTree,const FGuid ChangedStateID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749943)

<a id="sym-750606"></a>

## UStateTreeEditorMode::HandleMessageTokenClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 43 · prototype

```
UE_API void UStateTreeEditorMode::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749945)

<a id="sym-750607"></a>

## UStateTreeEditorMode::OnAssetFinishedChangingProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 45 · prototype

```
UE_API void UStateTreeEditorMode::OnAssetFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749986)

<a id="sym-750608"></a>

## UStateTreeEditorMode::OnSelectionFinishedChangingProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 46 · prototype

```
UE_API void UStateTreeEditorMode::OnSelectionFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749987)

<a id="sym-750609"></a>

## UStateTreeEditorMode::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 48 · prototype

```
UE_API void UStateTreeEditorMode::Compile()
```

[Разбор связанной реализации](symbols-0750.md#sym-749960)

<a id="sym-750610"></a>

## UStateTreeEditorMode::CanCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 49 · prototype

```
UE_API bool UStateTreeEditorMode::CanCompile() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749961)

<a id="sym-750611"></a>

## UStateTreeEditorMode::IsCompileVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 50 · prototype

```
UE_API bool UStateTreeEditorMode::IsCompileVisible() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749962)

<a id="sym-750612"></a>

## UStateTreeEditorMode::HasValidStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 52 · prototype

```
UE_API bool UStateTreeEditorMode::HasValidStateTree() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749963)

<a id="sym-750613"></a>

## UStateTreeEditorMode::HandleModelAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 54 · prototype

```
UE_API void UStateTreeEditorMode::HandleModelAssetChanged()
```

[Разбор связанной реализации](symbols-0750.md#sym-749964)

<a id="sym-750614"></a>

## UStateTreeEditorMode::HandleModelSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 55 · prototype

```
UE_API void UStateTreeEditorMode::HandleModelSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749965)

<a id="sym-750615"></a>

## UStateTreeEditorMode::HandleModelBringNodeToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 56 · prototype

```
UE_API void UStateTreeEditorMode::HandleModelBringNodeToFocus(const UStateTreeState * State,const FGuid NodeID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749966)

<a id="sym-750616"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 57 · prototype

```
UE_API void UStateTreeEditorMode::HandleModelBringBindingPathToFocus(const UStateTreeState * State,const FPropertyBindingPath & InBindingPath) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749967)

<a id="sym-750617"></a>

## UStateTreeEditorMode::HandleStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 59 · function

```
void UStateTreeEditorMode::HandleStateAdded(UStateTreeState *,UStateTreeState *)
```

Передаёт управление UpdateAsset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает UpdateAsset()
```

<a id="sym-750618"></a>

## UStateTreeEditorMode::HandleStatesRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 64 · function

```
void UStateTreeEditorMode::HandleStatesRemoved(const TSet<UStateTreeState * > &)
```

Передаёт управление UpdateAsset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает UpdateAsset()
```

<a id="sym-750619"></a>

## UStateTreeEditorMode::HandleOnStatesMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 69 · function

```
void UStateTreeEditorMode::HandleOnStatesMoved(const TSet<UStateTreeState * > &,const TSet<UStateTreeState * > &)
```

Передаёт управление UpdateAsset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает UpdateAsset()
```

<a id="sym-750620"></a>

## UStateTreeEditorMode::HandleOnStateNodesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 74 · function

```
void UStateTreeEditorMode::HandleOnStateNodesChanged(const UStateTreeState *)
```

AST · строки 74–80

```
76 Вызывает UpdateAsset()
79 Вызывает ForceRefreshDetailsView()
```

<a id="sym-750621"></a>

## UStateTreeEditorMode::UpdateAsset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 83 · prototype

```
UE_API void UStateTreeEditorMode::UpdateAsset()
```

[Разбор связанной реализации](symbols-0750.md#sym-749980)

Комментарий исходника

```
Resolve the internal editor data and fixup the StateTree nodes.
```

<a id="sym-750622"></a>

## UStateTreeEditorMode::GetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 85 · prototype

```
UE_API TSharedPtr<IDetailsView> UStateTreeEditorMode::GetDetailsView() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749981)

<a id="sym-750623"></a>

## UStateTreeEditorMode::GetAssetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 86 · prototype

```
UE_API TSharedPtr<IDetailsView> UStateTreeEditorMode::GetAssetDetailsView() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749982)

<a id="sym-750624"></a>

## UStateTreeEditorMode::GetMessageLogListing

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 88 · prototype

```
UE_API TSharedPtr<IMessageLogListing> UStateTreeEditorMode::GetMessageLogListing() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749983)

<a id="sym-750625"></a>

## UStateTreeEditorMode::ShowCompilerTab

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 89 · prototype

```
UE_API void UStateTreeEditorMode::ShowCompilerTab() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749984)

<a id="sym-750626"></a>

## UStateTreeEditorMode::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorMode.h, строка 91 · prototype

```
UE_API UStateTree * UStateTreeEditorMode::GetStateTree() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749985)

<a id="sym-750627"></a>

## FStateTreeEditorModeToolkit::FStateTreeEditorModeToolkit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 23 · prototype

```
UE_API FStateTreeEditorModeToolkit::FStateTreeEditorModeToolkit(UStateTreeEditorMode * InEditorMode)
```

[Разбор связанной реализации](symbols-0750.md#sym-749988)

<a id="sym-750628"></a>

## FStateTreeEditorModeToolkit::GetToolkitFName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 26 · prototype

```
UE_API FName FStateTreeEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749995)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-750629"></a>

## FStateTreeEditorModeToolkit::GetBaseToolkitName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 27 · prototype

```
UE_API FText FStateTreeEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749996)

<a id="sym-750630"></a>

## FStateTreeEditorModeToolkit::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 29 · prototype

```
UE_API void FStateTreeEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0750.md#sym-749990)

<a id="sym-750631"></a>

## FStateTreeEditorModeToolkit::InvokeUI

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 30 · prototype

```
UE_API void FStateTreeEditorModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0750.md#sym-749991)

<a id="sym-750632"></a>

## FStateTreeEditorModeToolkit::RequestModeUITabs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 31 · prototype

```
UE_API void FStateTreeEditorModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-0750.md#sym-749989)

<a id="sym-750633"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 33 · prototype

```
UE_API void FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar(UToolMenu * InModeToolbarMenu)
```

[Разбор связанной реализации](symbols-0750.md#sym-750000)

<a id="sym-750634"></a>

## FStateTreeEditorModeToolkit::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 35 · prototype

```
UE_API UStateTree * FStateTreeEditorModeToolkit::GetStateTree() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750011)

<a id="sym-750635"></a>

## FStateTreeEditorModeToolkit::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 36 · prototype

```
UE_API void FStateTreeEditorModeToolkit::OnStateTreeChanged()
```

[Разбор связанной реализации](symbols-0751.md#sym-750012)

<a id="sym-750636"></a>

## FStateTreeEditorModeToolkit::GetCompileStatusImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 39 · prototype

```
UE_API FSlateIcon FStateTreeEditorModeToolkit::GetCompileStatusImage() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749997)

<a id="sym-750637"></a>

## FStateTreeEditorModeToolkit::GetNewTaskButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 41 · prototype

```
UE_API FSlateIcon FStateTreeEditorModeToolkit::GetNewTaskButtonImage()
```

[Разбор связанной реализации](symbols-0751.md#sym-750015)

<a id="sym-750638"></a>

## FStateTreeEditorModeToolkit::GenerateTaskBPBaseClassesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 42 · prototype

```
UE_API TSharedRef<SWidget> FStateTreeEditorModeToolkit::GenerateTaskBPBaseClassesMenu() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750016)

<a id="sym-750639"></a>

## FStateTreeEditorModeToolkit::GetNewConditionButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 44 · prototype

```
UE_API FSlateIcon FStateTreeEditorModeToolkit::GetNewConditionButtonImage()
```

[Разбор связанной реализации](symbols-0751.md#sym-750017)

<a id="sym-750640"></a>

## FStateTreeEditorModeToolkit::GenerateConditionBPBaseClassesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 45 · prototype

```
UE_API TSharedRef<SWidget> FStateTreeEditorModeToolkit::GenerateConditionBPBaseClassesMenu() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750018)

<a id="sym-750641"></a>

## FStateTreeEditorModeToolkit::GetNewConsiderationButtonImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 47 · prototype

```
UE_API FSlateIcon FStateTreeEditorModeToolkit::GetNewConsiderationButtonImage()
```

[Разбор связанной реализации](symbols-0751.md#sym-750019)

<a id="sym-750642"></a>

## FStateTreeEditorModeToolkit::GenerateConsiderationBPBaseClassesMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> FStateTreeEditorModeToolkit::GenerateConsiderationBPBaseClassesMenu() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750020)

<a id="sym-750643"></a>

## FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 50 · prototype

```
UE_API void FStateTreeEditorModeToolkit::OnNodeBPBaseClassPicked(UClass * NodeClass) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750021)

<a id="sym-750644"></a>

## FStateTreeEditorModeToolkit::GetStatisticsText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 52 · prototype

```
UE_API FText FStateTreeEditorModeToolkit::GetStatisticsText() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750022)

<a id="sym-750645"></a>

## FStateTreeEditorModeToolkit::GetBindingCollection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 53 · prototype

```
UE_API const FPropertyBindingBindingCollection * FStateTreeEditorModeToolkit::GetBindingCollection() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750023)

<a id="sym-750646"></a>

## FStateTreeEditorModeToolkit::UpdateStateTreeOutliner

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 55 · prototype

```
UE_API void FStateTreeEditorModeToolkit::UpdateStateTreeOutliner()
```

[Разбор связанной реализации](symbols-0751.md#sym-750024)

<a id="sym-750647"></a>

## FStateTreeEditorModeToolkit::HandleTabSpawned

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 57 · prototype

```
UE_API void FStateTreeEditorModeToolkit::HandleTabSpawned(UE::StateTreeEditor::FSpawnedWorkspaceTab SpawnedTab)
```

[Разбор связанной реализации](symbols-0750.md#sym-749992)

<a id="sym-750648"></a>

## FStateTreeEditorModeToolkit::HandleTabClosed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 58 · prototype

```
UE_API void FStateTreeEditorModeToolkit::HandleTabClosed(UE::StateTreeEditor::FSpawnedWorkspaceTab SpawnedTab)
```

[Разбор связанной реализации](symbols-0750.md#sym-749994)

<a id="sym-750649"></a>

## FStateTreeEditorModeToolkit::UpdateDebuggerView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModeToolkit.h, строка 69 · prototype

```
UE_API void FStateTreeEditorModeToolkit::UpdateDebuggerView()
```

[Разбор связанной реализации](symbols-0751.md#sym-750025)

<a id="sym-750650"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStateTreeEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-750651"></a>

## FStateTreeEditorModule::StartupModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 44 · prototype

```
UE_API void FStateTreeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0751.md#sym-750033)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-750652"></a>

## FStateTreeEditorModule::ShutdownModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 45 · prototype

```
UE_API void FStateTreeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0751.md#sym-750035)

<a id="sym-750653"></a>

## FStateTreeEditorModule::GetModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 49 · prototype

```
UE_API FStateTreeEditorModule & FStateTreeEditorModule::GetModule()
```

[Разбор связанной реализации](symbols-0751.md#sym-750031)

Комментарий исходника

```
Gets this module, will attempt to load and should always exist.
```

<a id="sym-750654"></a>

## FStateTreeEditorModule::GetModulePtr

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 52 · prototype

```
UE_API FStateTreeEditorModule * FStateTreeEditorModule::GetModulePtr()
```

[Разбор связанной реализации](symbols-0751.md#sym-750032)

Комментарий исходника

```
Gets this module, will not attempt to load and may not exist.
```

<a id="sym-750655"></a>

## FStateTreeEditorModule::CreateStateTreeEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 55 · prototype

```
UE_API TSharedRef<IStateTreeEditor> FStateTreeEditorModule::CreateStateTreeEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750036)

Комментарий исходника

```
Creates an instance of StateTree editor. Only virtual so that it can be called across the DLL boundary.
```

<a id="sym-750656"></a>

## FStateTreeEditorModule::SetDetailPropertyHandlers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 58 · prototype

```
UE_API void FStateTreeEditorModule::SetDetailPropertyHandlers(IDetailsView & DetailsView)
```

[Разбор связанной реализации](symbols-0751.md#sym-750037)

Комментарий исходника

```
Sets the Details View with required State Tree Detail Property Handlers
```

<a id="sym-750657"></a>

## FStateTreeEditorModule::GetMenuExtensibilityManager

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 60 · function

```
TSharedPtr<FExtensibilityManager> FStateTreeEditorModule::GetMenuExtensibilityManager()
```

AST · строки 60–63

```
62 Возвращает MenuExtensibilityManager
```

<a id="sym-750658"></a>

## FStateTreeEditorModule::GetToolBarExtensibilityManager

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 64 · function

```
TSharedPtr<FExtensibilityManager> FStateTreeEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 64–67

```
66 Возвращает ToolBarExtensibilityManager
```

<a id="sym-750659"></a>

## FStateTreeEditorModule::GetNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 69 · prototype

```
UE_API TSharedPtr<FStateTreeNodeClassCache> FStateTreeEditorModule::GetNodeClassCache()
```

[Разбор связанной реализации](symbols-0751.md#sym-750038)

<a id="sym-750660"></a>

## FStateTreeEditorModule::DECLARE_EVENT_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 71 · prototype

```
FStateTreeEditorModule::DECLARE_EVENT_OneParam(FStateTreeEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 71–71

```
Объявляет событие. Аргументы объявления — (FStateTreeEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-750661"></a>

## FStateTreeEditorModule::OnRegisterLayoutExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 72 · function

```
FOnRegisterLayoutExtensions & FStateTreeEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 72–75

```
74 Возвращает RegisterLayoutExtensions
```

<a id="sym-750662"></a>

## FStateTreeEditorModule::DECLARE_EVENT_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 77 · prototype

```
FStateTreeEditorModule::DECLARE_EVENT_TwoParams(FStateTreeEditorModule,FOnAssetRegistryTags,TNotNull<const UStateTree * >,FAssetRegistryTagsContext &)
```

Явное объявление · строки 77–77

```
Объявляет событие. Аргументы объявления — (FStateTreeEditorModule,FOnAssetRegistryTags,TNotNull<const UStateTree * >,FAssetRegistryTagsContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-750663"></a>

## FStateTreeEditorModule::OnAssetRegistryTags

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 79 · function

```
FOnAssetRegistryTags & FStateTreeEditorModule::OnAssetRegistryTags()
```

Границы Ctags · строки 79–82

```
81 Возвращает AssetRegistryTags
```

<a id="sym-750664"></a>

## FStateTreeEditorModule::DECLARE_EVENT_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 84 · prototype

```
FStateTreeEditorModule::DECLARE_EVENT_OneParam(FStateTreeEditorModule,FValidateStateTree,TNotNull<UStateTree * > StateTree)
```

Явное объявление · строки 84–84

```
Объявляет событие. Аргументы объявления — (FStateTreeEditorModule,FValidateStateTree,TNotNull<UStateTree * > StateTree). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-750665"></a>

## FStateTreeEditorModule::OnPreValidateStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 92 · function

```
FValidateStateTree & FStateTreeEditorModule::OnPreValidateStateTree()
```

Границы Ctags · строки 92–95

```
94 Возвращает PreValidateStateTree
```

<a id="sym-750666"></a>

## FStateTreeEditorModule::OnValidateStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 104 · function

```
FValidateStateTree & FStateTreeEditorModule::OnValidateStateTree()
```

Границы Ctags · строки 104–107

```
106 Возвращает ValidateStateTree
```

<a id="sym-750667"></a>

## FStateTreeEditorModule::DECLARE_EVENT_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 109 · prototype

```
FStateTreeEditorModule::DECLARE_EVENT_OneParam(FStateTreeEditorModule,FPostInternalCompile,const UE::StateTree::Compiler::FPostInternalContext &)
```

Явное объявление · строки 109–109

```
Объявляет событие. Аргументы объявления — (FStateTreeEditorModule,FPostInternalCompile,const UE::StateTree::Compiler::FPostInternalContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-750668"></a>

## FStateTreeEditorModule::OnPostInternalCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 116 · function

```
FPostInternalCompile & FStateTreeEditorModule::OnPostInternalCompile()
```

Границы Ctags · строки 116–119

```
118 Возвращает PostInternalCompile
```

<a id="sym-750669"></a>

## FStateTreeEditorModule::RegisterEditorDataClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 122 · prototype

```
UE_API void FStateTreeEditorModule::RegisterEditorDataClass(TNonNullSubclassOf<const UStateTreeSchema> Schema,TNonNullSubclassOf<const UStateTreeEditorData> EditorData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750047)

Комментарий исходника

```
Register the editor data type for a specific schema.
```

<a id="sym-750670"></a>

## FStateTreeEditorModule::UnregisterEditorDataClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 124 · prototype

```
UE_API void FStateTreeEditorModule::UnregisterEditorDataClass(TNonNullSubclassOf<const UStateTreeSchema> Schema)
```

[Разбор связанной реализации](symbols-0751.md#sym-750049)

Комментарий исходника

```
Unregister the editor data type for a specific schema.
```

<a id="sym-750671"></a>

## FStateTreeEditorModule::GetEditorDataClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 126 · prototype

```
UE_API TNonNullSubclassOf<UStateTreeEditorData> FStateTreeEditorModule::GetEditorDataClass(TNonNullSubclassOf<const UStateTreeSchema> Schema) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750051)

Комментарий исходника

```
Get the editor data type for a specific schema.
```

<a id="sym-750672"></a>

## FStateTreeEditorModule::RegisterEditorSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 129 · prototype

```
UE_API void FStateTreeEditorModule::RegisterEditorSchemaClass(TNonNullSubclassOf<const UStateTreeSchema> Schema,TNonNullSubclassOf<const UStateTreeEditorSchema> EditorSchema)
```

[Разбор связанной реализации](symbols-0751.md#sym-750052)

Комментарий исходника

```
Register the editor schema type for a specific schema.
```

<a id="sym-750673"></a>

## FStateTreeEditorModule::UnregisterEditorSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 131 · prototype

```
UE_API void FStateTreeEditorModule::UnregisterEditorSchemaClass(TNonNullSubclassOf<const UStateTreeSchema> Schema)
```

[Разбор связанной реализации](symbols-0751.md#sym-750054)

Комментарий исходника

```
Unregister the editor schema type for a specific schema.
```

<a id="sym-750674"></a>

## FStateTreeEditorModule::GetEditorSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 133 · prototype

```
UE_API TNonNullSubclassOf<UStateTreeEditorSchema> FStateTreeEditorModule::GetEditorSchemaClass(TNonNullSubclassOf<const UStateTreeSchema> Schema) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750056)

Комментарий исходника

```
Get the editor schema type for a specific schema.
```

<a id="sym-750675"></a>

## FStateTreeEditorModule::HandleRequestEditorHash

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 136 · prototype

```
uint32 FStateTreeEditorModule::HandleRequestEditorHash(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750039)

<a id="sym-750676"></a>

## FStateTreeEditorModule::HandleCompileIfChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 137 · prototype

```
void FStateTreeEditorModule::HandleCompileIfChanged(TNotNull<UStateTree * > InStateTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-750677"></a>

## FStateTreeEditorModule::HandleRequestAssetRegistryTags

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 138 · prototype

```
void FStateTreeEditorModule::HandleRequestAssetRegistryTags(TNotNull<const UStateTree * > InStateTree,FAssetRegistryTagsContext & Context)
```

[Разбор связанной реализации](symbols-0751.md#sym-750041)

<a id="sym-750678"></a>

## FStateTreeEditorModule::HandleStateTreeAssetLoaded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 139 · prototype

```
void FStateTreeEditorModule::HandleStateTreeAssetLoaded(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750042)

<a id="sym-750679"></a>

## FStateTreeEditorModule::HandleStateTreeEditorBindingUpdated

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 140 · prototype

```
void FStateTreeEditorModule::HandleStateTreeEditorBindingUpdated(TNotNull<UStateTreeEditorData * > InStateTreeEditorData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750043)

<a id="sym-750680"></a>

## FStateTreeEditorModule::HandleAppendToStateTreeClassSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 141 · prototype

```
void FStateTreeEditorModule::HandleAppendToStateTreeClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0751.md#sym-750044)

<a id="sym-750681"></a>

## FStateTreeEditorModule::FEditorTypes::HasData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorModule.h, строка 153 · prototype

```
bool FStateTreeEditorModule::FEditorTypes::HasData() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750045)

<a id="sym-750682"></a>

## FStateTreeEditorNode::Reset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 31 · prototype

```
UE_API void FStateTreeEditorNode::Reset()
```

[Разбор связанной реализации](symbols-0751.md#sym-750057)

Комментарий исходника

```
Resets node and instance fields to their default values.
```

<a id="sym-750683"></a>

## FStateTreeEditorNode::InitializeAs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 39 · function

```
void FStateTreeEditorNode::InitializeAs(TNotNull<UObject * > InOuter,TArgs &&...InArgs)
```

AST · строки 39–45

```
41 Вызывает Reset()
42 Вызывает Node.InitializeAs<T>(Forward<TArgs>(InArgs)...)
43 Записывает в ID значение FGuid::NewGuid()
44 Вызывает InitializeInstanceData(InOuter)
```

<a id="sym-750684"></a>

## FStateTreeEditorNode::InitializeAs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 54 · prototype

```
UE_API void FStateTreeEditorNode::InitializeAs(TNotNull<UObject * > InOuter,TNotNull<const UScriptStruct * > InNodeStruct)
```

[Разбор связанной реализации](symbols-0751.md#sym-750058)

Комментарий исходника

```
Initializes the node with the given struct type, resetting any previous state.
Non-templated counterpart to the templated InitializeAs, for use when the node type is only known at runtime.
Handles both instance data and execution runtime data types.
@param InOuter Outer object used when creating UObject instance or execution runtime data.
@param InNodeStruct Node struct type to initialize with.
```

<a id="sym-750685"></a>

## FStateTreeEditorNode::ReallocInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 57 · prototype

```
UE_API void FStateTreeEditorNode::ReallocInstanceData(TNotNull<UObject * > InOuter)
```

[Разбор связанной реализации](symbols-0751.md#sym-750059)

Комментарий исходника

```
Resets and reallocates instance and execution runtime data to match the current node type, preserving the node ID.
```

<a id="sym-750686"></a>

## FStateTreeEditorNode::FixObjectInstances

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 72 · prototype

```
UE_API bool FStateTreeEditorNode::FixObjectInstances(TSet<UObject * > & SeenObjects,TNotNull<UObject * > Outer)
```

[Разбор связанной реализации](symbols-0751.md#sym-750061)

Комментарий исходника

```
Fixes UObject instance data of the node, ensuring proper outers and making duplicates unique.
Creates any missing instance or execution runtime data.

SeenObjects is threaded through all nodes in a single traversal so that shared UObject references
(e.g. from copy-paste) are detected and made unique on the spot, without a separate pre-pass to
collect reference counts. Each node adds its live instance objects to the set after processing,
so any later node holding the same pointer can immediately DuplicateObject it.

@param SeenObjects Set of UObject instances already assigned to earlier nodes. Updated in place.
@param Outer Outer used for re-parenting and creating new instances.
@return true if any changes were made.
```

<a id="sym-750687"></a>

## FStateTreeEditorNode::InitializeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 75 · prototype

```
UE_API void FStateTreeEditorNode::InitializeInstanceData(TNotNull<UObject * > InOuter)
```

[Разбор связанной реализации](symbols-0751.md#sym-750060)

<a id="sym-750688"></a>

## FStateTreeEditorNode::GetName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 83 · prototype

```
UE_API FName FStateTreeEditorNode::GetName() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750066)

Комментарий исходника

```
This is used to name nodes for runtime, as well as for error reporting.
If the node has a specified name, used that, or else of return the display name of the node.
@return name of the node.
```

<a id="sym-750689"></a>

## FStateTreeEditorNode::SetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 89 · prototype

```
UE_API void FStateTreeEditorNode::SetNodeName(FName NewName)
```

[Разбор связанной реализации](symbols-0751.md#sym-750065)

Комментарий исходника

```
Sets the name of the node. Resets the cached node name if the name changed.
@param NewName Name to set on the node.
```

<a id="sym-750690"></a>

## FStateTreeEditorNode::GetNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 95 · function

```
TStructView<FStateTreeNodeBase> FStateTreeEditorNode::GetNode() const
```

AST · строки 95–98

```
97 Возвращает TStructView<FStateTreeNodeBase>(Node.GetScriptStruct(), const_cast<uint8*>(Node.GetMemory()))
```

<a id="sym-750691"></a>

## FStateTreeEditorNode::GetNodeID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 104 · function

```
FGuid FStateTreeEditorNode::GetNodeID() const
```

AST · строки 104–107

```
106 Возвращает FGuid::Combine(ID, FGuid::NewDeterministicGuid(TEXT("Node Struct")))
```

<a id="sym-750692"></a>

## FStateTreeEditorNode::GetInstanceDataID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 113 · function

```
FGuid FStateTreeEditorNode::GetInstanceDataID() const
```

AST · строки 113–116

```
115 Возвращает ID
```

<a id="sym-750693"></a>

## FStateTreeEditorNode::GetInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 118 · function

```
FStateTreeDataView FStateTreeEditorNode::GetInstance() const
```

AST · строки 118–121

```
120 Возвращает InstanceObject ? FStateTreeDataView(InstanceObject) : FStateTreeDataView(const_cast<FInstancedStruct&>(Instance))
```

<a id="sym-750694"></a>

## FStateTreeEditorNode::GetInstance

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 123 · function

```
FStateTreeDataView FStateTreeEditorNode::GetInstance()
```

AST · строки 123–126

```
125 Возвращает InstanceObject ? FStateTreeDataView(InstanceObject) : FStateTreeDataView(Instance)
```

<a id="sym-750695"></a>

## FStateTreeEditorNode::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 128 · function

```
FStateTreeDataView FStateTreeEditorNode::GetExecutionRuntimeData() const
```

AST · строки 128–131

```
130 Возвращает ExecutionRuntimeDataObject ? FStateTreeDataView(ExecutionRuntimeDataObject) : FStateTreeDataView(const_cast<FInstancedStruct&>(ExecutionRuntimeData))
```

<a id="sym-750696"></a>

## FStateTreeEditorNode::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 133 · function

```
FStateTreeDataView FStateTreeEditorNode::GetExecutionRuntimeData()
```

AST · строки 133–136

```
135 Возвращает ExecutionRuntimeDataObject ? FStateTreeDataView(ExecutionRuntimeDataObject) : FStateTreeDataView(ExecutionRuntimeData)
```

<a id="sym-750697"></a>

## TStateTreeEditorNode::GetNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 171 · function

```
T & TStateTreeEditorNode::GetNode()
```

Границы Ctags · строки 171–174

```
173 Возвращает Node.template GetMutable<T>()
```

<a id="sym-750698"></a>

## TStateTreeEditorNode::GetInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 175 · function

```
T::FInstanceDataType & TStateTreeEditorNode::GetInstanceData()
```

Границы Ctags · строки 175–178

```
177 Возвращает Instance.template GetMutable<typename T::FInstanceDataType>()
```

<a id="sym-750699"></a>

## TStateTreeEditorNode::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorNode.h, строка 179 · function

```
T::FExecutionRuntimeDataType & TStateTreeEditorNode::GetExecutionRuntimeData()
```

Границы Ctags · строки 179–182

```
181 Возвращает ExecutionRuntimeData.template GetMutable<typename T::FExecutionRuntimeDataType>()
```

<a id="sym-750700"></a>

## FStateTreeEditorPropertyBindings::GetBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 28 · function

```
TConstArrayView<FStateTreePropertyPathBinding> FStateTreeEditorPropertyBindings::GetBindings() const
```

AST · строки 28–31

```
30 Возвращает PropertyBindings
```

<a id="sym-750701"></a>

## FStateTreeEditorPropertyBindings::GetMutableBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 34 · function

```
TArrayView<FStateTreePropertyPathBinding> FStateTreeEditorPropertyBindings::GetMutableBindings()
```

AST · строки 34–37

```
36 Возвращает PropertyBindings
```

<a id="sym-750702"></a>

## FStateTreeEditorPropertyBindings::AddStateTreeBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 39 · function

```
void FStateTreeEditorPropertyBindings::AddStateTreeBinding(FStateTreePropertyPathBinding && InBinding)
```

AST · строки 39–43

```
41 Вызывает RemoveBindings(InBinding.GetTargetPath(), ESearchMode::Exact)
42 Вызывает PropertyBindings.Add(MoveTemp(InBinding))
```

<a id="sym-750703"></a>

## FStateTreeEditorPropertyBindings::GetNumBindableStructDescriptors

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 46 · prototype

```
UE_API int32 FStateTreeEditorPropertyBindings::GetNumBindableStructDescriptors() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750088)

Комментарий исходника

```
~ Begin FPropertyBindingBindingCollection overrides
```

<a id="sym-750704"></a>

## FStateTreeEditorPropertyBindings::GetBindableStructDescriptorFromHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 47 · prototype

```
UE_API const FPropertyBindingBindableStructDescriptor * FStateTreeEditorPropertyBindings::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750087)

<a id="sym-750705"></a>

## FStateTreeEditorPropertyBindings::GetNumBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 49 · prototype

```
UE_API int32 FStateTreeEditorPropertyBindings::GetNumBindings() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750089)

<a id="sym-750706"></a>

## FStateTreeEditorPropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 50 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750081)

<a id="sym-750707"></a>

## FStateTreeEditorPropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 51 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::ForEachBinding(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-750708"></a>

## FStateTreeEditorPropertyBindings::ForEachMutableBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 52 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0751.md#sym-750083)

<a id="sym-750709"></a>

## FStateTreeEditorPropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 53 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750084)

<a id="sym-750710"></a>

## FStateTreeEditorPropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 54 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750085)

<a id="sym-750711"></a>

## FStateTreeEditorPropertyBindings::VisitMutableBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 55 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0751.md#sym-750086)

<a id="sym-750712"></a>

## FStateTreeEditorPropertyBindings::AddFunctionBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 65 · prototype

```
UE_API FPropertyBindingPath FStateTreeEditorPropertyBindings::AddFunctionBinding(const UScriptStruct * InPropertyFunctionNodeStruct,TConstArrayView<FPropertyBindingPathSegment> InSourcePathSegments,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0751.md#sym-750069)

Комментарий исходника

```
Adds binding between PropertyFunction of the provided type and destination path.
@param InPropertyFunctionNodeStruct Struct of PropertyFunction.
@param InSourcePathSegments Binding source property path segments.
@param InTargetPath Binding target property path.
@return Constructed binding source property path.
```

<a id="sym-750713"></a>

## FStateTreeEditorPropertyBindings::AddOutputBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 74 · prototype

```
UE_API const FStateTreePropertyPathBinding * FStateTreeEditorPropertyBindings::AddOutputBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0751.md#sym-750070)

Комментарий исходника

```
Adds an output binding between source and target path.
Output Binding will copy value from target to source
@param InSourcePath Binding source property path segments.
@param InTargetPath Binding target property path.
@return Constructed Binding.
```

<a id="sym-750714"></a>

## FStateTreeEditorPropertyBindings::AddTaskCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 84 · prototype

```
UE_API const FStateTreePropertyPathBinding * FStateTreeEditorPropertyBindings::AddTaskCompletionBinding(const FGuid & SourceTask,const FPropertyBindingPath & TargetPath,UE::StateTree::ETaskCompletionCondition Completion)
```

[Разбор связанной реализации](symbols-0751.md#sym-750071)

Комментарий исходника

```
Adds a task completion binding between a task and target delegate listener.
Task completion binding, generate a delegate dispatcher when compiled.
@param SourceTask The task that will broadcast the delegate.
@param TargetPath Listener target property path.
@param Completion The condition for the task to broadcast the delegate.
@return Constructed Binding.
```

<a id="sym-750715"></a>

## FStateTreeEditorPropertyBindings::IsDependentOn

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 91 · prototype

```
UE_API bool FStateTreeEditorPropertyBindings::IsDependentOn(TConstArrayView<UStruct * > InStructsDependedOn) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750072)

Комментарий исходника

```
Check if any editor binding is dependent on any of the structs
@param InStructsDependedOn Structs to check if any editor binding is dependent on
@return true if any editor binding is dependent on any of the passed in structs
```

<a id="sym-750716"></a>

## FStateTreeEditorPropertyBindings::GatherDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 96 · prototype

```
UE_API TArray<TNotNull<const UStruct * >> FStateTreeEditorPropertyBindings::GatherDependencies() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750073)

Комментарий исходника

```
Collect all the structs that this editor bindings are dependent on
```

<a id="sym-750717"></a>

## FStateTreeEditorPropertyBindings::GatherDependenciesByPredicate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 99 · function

```
TArray<TNotNull<const UStruct * >> FStateTreeEditorPropertyBindings::GatherDependenciesByPredicate(Predicate Pred) const
```

AST · строки 99–116

```
101 Объявляет — TArray<TNotNull<const UStruct*>> DependentStructs;
102 Вызывает DependentStructs.Reserve(CachedDependencies.Num())
104 Перебор — for (const TObjectKey<const UStruct> StructObjectKey : CachedDependencies)
106   Если (const UStruct* Struct = StructObjectKey.ResolveObjectPtr())
108     Если (::Invoke(Pred, Struct))
110       Вызывает DependentStructs.Emplace(Struct)
115 Возвращает DependentStructs
```

<a id="sym-750718"></a>

## FStateTreeEditorPropertyBindings::CacheDependency

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 122 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::CacheDependency(const TConstArrayView<TNotNull<const UStruct * >> InDependentStructs)
```

[Разбор связанной реализации](symbols-0751.md#sym-750074)

Комментарий исходника

```
Set Dependency for Editor Bindings
@param InDependentStructs Structs editor bindings are dependent on
```

<a id="sym-750719"></a>

## FStateTreeEditorPropertyBindings::AddBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 125 · prototype

```
FPropertyBindingBinding * FStateTreeEditorPropertyBindings::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0751.md#sym-750075)

Комментарий исходника

```
~ Begin FPropertyBindingBindingCollection overrides
```

<a id="sym-750720"></a>

## FStateTreeEditorPropertyBindings::CopyBindingsInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 126 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::CopyBindingsInternal(const FGuid InFromStructID,const FGuid InToStructID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750076)

<a id="sym-750721"></a>

## FStateTreeEditorPropertyBindings::RemoveBindingsInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 127 · prototype

```
UE_API void FStateTreeEditorPropertyBindings::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

[Разбор связанной реализации](symbols-0751.md#sym-750078)

<a id="sym-750722"></a>

## FStateTreeEditorPropertyBindings::HasBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 128 · prototype

```
UE_API bool FStateTreeEditorPropertyBindings::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750079)

<a id="sym-750723"></a>

## FStateTreeEditorPropertyBindings::FindBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 129 · prototype

```
UE_API const FPropertyBindingBinding * FStateTreeEditorPropertyBindings::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750080)

<a id="sym-750724"></a>

## IStateTreeEditorPropertyBindingsOwner::FindContextData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 156 · prototype

```
FStateTreeBindableStructDesc IStateTreeEditorPropertyBindingsOwner::FindContextData(const UStruct * ObjectType,const FString ObjectNameHint) const
```

Явное объявление · строки 156–156

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-750725"></a>

## IStateTreeEditorPropertyBindingsOwner::GetPropertyEditorBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 159 · prototype

```
FStateTreeEditorPropertyBindings * IStateTreeEditorPropertyBindingsOwner::GetPropertyEditorBindings()
```

Явное объявление · строки 159–159

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-750726"></a>

## IStateTreeEditorPropertyBindingsOwner::GetPropertyEditorBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 162 · prototype

```
const FStateTreeEditorPropertyBindings * IStateTreeEditorPropertyBindingsOwner::GetPropertyEditorBindings() const
```

Явное объявление · строки 162–162

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-750727"></a>

## IStateTreeEditorPropertyBindingsOwner::EnumerateBindablePropertyFunctionNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 164 · prototype

```
EStateTreeVisitor IStateTreeEditorPropertyBindingsOwner::EnumerateBindablePropertyFunctionNodes(TFunctionRef<EStateTreeVisitor (const UScriptStruct * NodeStruct,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

Явное объявление · строки 164–164

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-750728"></a>

## FStateTreeBindingLookup::FStateTreeBindingLookup

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 173 · prototype

```
UE_API FStateTreeBindingLookup::FStateTreeBindingLookup(const IStateTreeEditorPropertyBindingsOwner * InBindingOwner)
```

[Разбор связанной реализации](symbols-0751.md#sym-750090)

<a id="sym-750729"></a>

## FStateTreeBindingLookup::GetPropertyBindingSource

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 177 · prototype

```
UE_API const FPropertyBindingPath * FStateTreeBindingLookup::GetPropertyBindingSource(const FPropertyBindingPath & InTargetPath) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750091)

<a id="sym-750730"></a>

## FStateTreeBindingLookup::GetPropertyPathDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 178 · prototype

```
UE_API FText FStateTreeBindingLookup::GetPropertyPathDisplayName(const FPropertyBindingPath & InTargetPath,EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750092)

<a id="sym-750731"></a>

## FStateTreeBindingLookup::GetBindingSourceDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 179 · prototype

```
UE_API FText FStateTreeBindingLookup::GetBindingSourceDisplayName(const FPropertyBindingPath & InTargetPath,EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750094)

<a id="sym-750732"></a>

## FStateTreeBindingLookup::GetPropertyPathLeafProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorPropertyBindings.h, строка 180 · prototype

```
UE_API const FProperty * FStateTreeBindingLookup::GetPropertyPathLeafProperty(const FPropertyBindingPath & InPath) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750095)

<a id="sym-750733"></a>

## UStateTreeEditorSchema::AllowExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSchema.h, строка 41 · function

```
bool UStateTreeEditorSchema::AllowExtensions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-750734"></a>

## UStateTreeEditorSchema::GetParametersSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSchema.h, строка 52 · function

```
TOptional<FString> UStateTreeEditorSchema::GetParametersSchemaClass() const
```

AST · строки 52–55

```
54 Возвращает TOptional<FString>()
```

<a id="sym-750735"></a>

## UStateTreeEditorSchema::PreValidate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSchema.h, строка 62 · function

```
void UStateTreeEditorSchema::PreValidate(TNotNull<UStateTree * > StateTree)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-750736"></a>

## UStateTreeEditorSchema::Validate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSchema.h, строка 70 · prototype

```
UE_API void UStateTreeEditorSchema::Validate(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750096)

Комментарий исходника

```
Validates and applies the schema restrictions on the StateTree.
Also serves as the "safety net" of fixing up editor data following an editor operation.
```

<a id="sym-750737"></a>

## UStateTreeEditorSchema::HandlePostInternalCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSchema.h, строка 77 · function

```
bool UStateTreeEditorSchema::HandlePostInternalCompile(const UE::StateTree::Compiler::FPostInternalContext & Context)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-750738"></a>

## UStateTreeEditorSchema::GetTransitionEditingRules

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSchema.h, строка 83 · function

```
EStateTreeTransitionEditingRules UStateTreeEditorSchema::GetTransitionEditingRules(TNotNull<UStateTreeEditorData * > StateTree) const
```

AST · строки 83–86

```
85 Возвращает EStateTreeTransitionEditingRules::Default
```

<a id="sym-750739"></a>

## UStateTreeEditorSettings::Get

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSettings.h, строка 33 · function

```
UStateTreeEditorSettings & UStateTreeEditorSettings::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает *GetMutableDefault<UStateTreeEditorSettings>()
```

<a id="sym-750740"></a>

## UStateTreeEditorSettings::GetSectionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSettings.h, строка 71 · prototype

```
UE_API FText UStateTreeEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750099)

<a id="sym-750741"></a>

## UStateTreeEditorSettings::GetSectionDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSettings.h, строка 72 · prototype

```
UE_API FText UStateTreeEditorSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750100)

<a id="sym-750742"></a>

## UStateTreeEditorSettings::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorSettings.h, строка 75 · prototype

```
UE_API FName UStateTreeEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750101)

<a id="sym-750743"></a>

## FStateTreeEditorStyle::Get

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorStyle.h, строка 17 · prototype

```
UE_API FStateTreeEditorStyle & FStateTreeEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0751.md#sym-750105)

<a id="sym-750744"></a>

## FStateTreeEditorStyle::GetBrushForSelectionBehaviorType

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorStyle.h, строка 19 · prototype

```
UE_API const FSlateBrush * FStateTreeEditorStyle::GetBrushForSelectionBehaviorType(EStateTreeStateSelectionBehavior InSelectionBehavior,bool bInHasChildren,EStateTreeStateType InStateType)
```

[Разбор связанной реализации](symbols-0751.md#sym-750106)

<a id="sym-750745"></a>

## FStateTreeEditorStyle::Register

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorStyle.h, строка 24 · prototype

```
UE_API void FStateTreeEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0751.md#sym-750103)

<a id="sym-750746"></a>

## FStateTreeEditorStyle::Unregister

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorStyle.h, строка 25 · prototype

```
UE_API void FStateTreeEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0751.md#sym-750104)

<a id="sym-750747"></a>

## FStateTreeEditorStyle::FStateTreeEditorStyle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorStyle.h, строка 28 · prototype

```
UE_API FStateTreeEditorStyle::FStateTreeEditorStyle()
```

[Разбор связанной реализации](symbols-0751.md#sym-750102)

<a id="sym-750748"></a>

## FStateTreeEditorColorRef::FStateTreeEditorColorRef

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 22 · prototype

```
FStateTreeEditorColorRef::FStateTreeEditorColorRef()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750749"></a>

## FStateTreeEditorColorRef::FStateTreeEditorColorRef

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 24 · function

```
FStateTreeEditorColorRef::FStateTreeEditorColorRef(const FGuid & ID)
```

AST · строки 24–27

```
25 Инициализирует — : ID(ID)
26 Пустое тело функции.
```

<a id="sym-750750"></a>

## FStateTreeEditorColorRef::operator ==

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 29 · function

```
bool FStateTreeEditorColorRef::operator ==(const FStateTreeEditorColorRef & Other) const
```

Результат определяет оператор == для левого операнда ID и правого операнда Other.ID.

AST · строки 29–32

```
31 Возвращает ID == Other.ID
```

<a id="sym-750751"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 34 · function

```
uint32 GetTypeHash(const FStateTreeEditorColorRef & ColorRef)
```

Возвращает результат GetTypeHash с аргументами ColorRef.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает GetTypeHash(ColorRef.ID)
```

<a id="sym-750752"></a>

## FStateTreeEditorColor::FStateTreeEditorColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 51 · function

```
FStateTreeEditorColor::FStateTreeEditorColor()
```

AST · строки 51–54

```
52 Инициализирует — : ColorRef(FGuid::NewGuid())
53 Пустое тело функции.
```

<a id="sym-750753"></a>

## FStateTreeEditorColor::FStateTreeEditorColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 56 · function

```
FStateTreeEditorColor::FStateTreeEditorColor(const FStateTreeEditorColorRef & ColorRef)
```

AST · строки 56–59

```
57 Инициализирует — : ColorRef(ColorRef)
58 Пустое тело функции.
```

<a id="sym-750754"></a>

## FStateTreeEditorColor::ExportTextItem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 67 · prototype

```
bool FStateTreeEditorColor::ExportTextItem(FString & OutValueString,const FStateTreeEditorColor & DefaultValue,UObject * OwnerObject,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750107)

Комментарий исходника

```
Export Text Item override where properties marked with meta-data "StructExportTransient" are excluded from the exported string
This is so that copy/pasting State Tree Color entries don't have the effect of also copying over these properties into a new entry.
Since it works with meta-data, it's editor-only.
Side note: The existing "TextExportTransient" / "DuplicateTransient" specifiers apply for uclass properties only
```

<a id="sym-750755"></a>

## FStateTreeEditorColor::operator ==

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 69 · function

```
bool FStateTreeEditorColor::operator ==(const FStateTreeEditorColor & Other) const
```

Результат определяет оператор == для левого операнда ColorRef и правого операнда Other.ColorRef.

AST · строки 69–72

```
71 Возвращает ColorRef == Other.ColorRef
```

<a id="sym-750756"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorTypes.h, строка 74 · function

```
uint32 GetTypeHash(const FStateTreeEditorColor & InColor)
```

Возвращает результат GetTypeHash с аргументами InColor.ColorRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает GetTypeHash(InColor.ColorRef)
```

<a id="sym-750757"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::~FWorkspaceTabHost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 41 · prototype

```
UE::StateTreeEditor::FWorkspaceTabHost::~FWorkspaceTabHost()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750758"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::CreateSpawnDelegate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 43 · prototype

```
UE_API FOnSpawnTab UE::StateTreeEditor::FWorkspaceTabHost::CreateSpawnDelegate(FName TabID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749930)

<a id="sym-750759"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::GetTabConfigs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 44 · prototype

```
UE_API TConstArrayView<FMinorWorkspaceTabConfig> UE::StateTreeEditor::FWorkspaceTabHost::GetTabConfigs() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749928)

<a id="sym-750760"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::GetSpawnedTabs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 46 · function

```
TConstArrayView<FSpawnedWorkspaceTab> UE::StateTreeEditor::FWorkspaceTabHost::GetSpawnedTabs() const
```

AST · строки 46–49

```
48 Возвращает SpawnedTabs
```

<a id="sym-750761"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::Spawn

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 51 · prototype

```
UE_API TSharedRef<SDockTab> UE::StateTreeEditor::FWorkspaceTabHost::Spawn(FName TabID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749932)

<a id="sym-750762"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 53 · prototype

```
UE::StateTreeEditor::FWorkspaceTabHost::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorkspaceSpawnTab,FSpawnedWorkspaceTab)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorkspaceSpawnTab,FSpawnedWorkspaceTab). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750763"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::HandleSpawnDelegate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 58 · prototype

```
UE_API TSharedRef<SDockTab> UE::StateTreeEditor::FWorkspaceTabHost::HandleSpawnDelegate(const FSpawnTabArgs & Args,FName TabID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749931)

<a id="sym-750764"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::HandleTabClosed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeEditorWorkspaceTabHost.h, строка 59 · prototype

```
UE_API void UE::StateTreeEditor::FWorkspaceTabHost::HandleTabClosed(TSharedRef<SDockTab>)
```

[Разбор связанной реализации](symbols-0750.md#sym-749935)

<a id="sym-750765"></a>

## UStateTreeFactory::ConfigureProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeFactory.h, строка 22 · prototype

```
UE_API bool UStateTreeFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0751.md#sym-750142)

Комментарий исходника

```
~ UFactory interface
```

<a id="sym-750766"></a>

## UStateTreeFactory::FactoryCreateNew

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeFactory.h, строка 23 · prototype

```
UE_API UObject * UStateTreeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0751.md#sym-750144)

<a id="sym-750767"></a>

## UStateTreeFactory::SetSchemaClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeFactory.h, строка 26 · prototype

```
UE_API void UStateTreeFactory::SetSchemaClass(const TObjectPtr<UClass> & InSchemaClass)
```

[Разбор связанной реализации](symbols-0751.md#sym-750143)

<a id="sym-750768"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 24 · prototype

```
FStateTreeNodeClassData::FStateTreeNodeClassData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750769"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 25 · prototype

```
UE_API FStateTreeNodeClassData::FStateTreeNodeClassData(TNotNull<UStruct * > InStruct)
```

[Разбор связанной реализации](symbols-0751.md#sym-750145)

<a id="sym-750770"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 26 · prototype

```
UE_API FStateTreeNodeClassData::FStateTreeNodeClassData(const FTopLevelAssetPath & AssetPath)
```

[Разбор связанной реализации](symbols-0751.md#sym-750147)

<a id="sym-750771"></a>

## FStateTreeNodeClassData::FStateTreeNodeClassData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 29 · prototype

```
UE_API FStateTreeNodeClassData::FStateTreeNodeClassData(const FString & InClassAssetName,const FString & InClassPackage,const FName InStructName,UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0751.md#sym-750146)

<a id="sym-750772"></a>

## FStateTreeNodeClassData::GetStructName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 32 · function

```
FName FStateTreeNodeClassData::GetStructName() const
```

Возвращает результат StructAssetPath.GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает StructAssetPath.GetAssetName()
```

<a id="sym-750773"></a>

## FStateTreeNodeClassData::GetStructPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 37 · function

```
const FTopLevelAssetPath & FStateTreeNodeClassData::GetStructPath() const
```

Границы Ctags · строки 37–40

```
39 Возвращает StructAssetPath
```

<a id="sym-750774"></a>

## FStateTreeNodeClassData::GetStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 42 · prototype

```
UE_API UStruct * FStateTreeNodeClassData::GetStruct(bool bSilent=false)
```

[Разбор связанной реализации](symbols-0751.md#sym-750148)

<a id="sym-750775"></a>

## FStateTreeNodeClassData::GetWeakStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 44 · function

```
TWeakObjectPtr<UStruct> FStateTreeNodeClassData::GetWeakStruct() const
```

AST · строки 44–47

```
46 Возвращает CachedStruct
```

<a id="sym-750776"></a>

## FStateTreeNodeClassData::GetClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 49 · function

```
UClass * FStateTreeNodeClassData::GetClass(bool bSilent=false)
```

AST · строки 49–52

```
51 Возвращает Cast<UClass>(GetStruct(bSilent))
```

<a id="sym-750777"></a>

## FStateTreeNodeClassData::GetScriptStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 53 · function

```
UScriptStruct * FStateTreeNodeClassData::GetScriptStruct(bool bSilent=false)
```

AST · строки 53–56

```
55 Возвращает Cast<UScriptStruct>(GetStruct(bSilent))
```

<a id="sym-750778"></a>

## FStateTreeNodeClassData::GetInstanceDataStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 58 · prototype

```
UE_API const UStruct * FStateTreeNodeClassData::GetInstanceDataStruct(bool bSilent=false)
```

[Разбор связанной реализации](symbols-0751.md#sym-750149)

<a id="sym-750779"></a>

## FStateTreeNodeClassCache::FStateTreeNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 77 · prototype

```
UE_API FStateTreeNodeClassCache::FStateTreeNodeClassCache()
```

[Разбор связанной реализации](symbols-0751.md#sym-750150)

<a id="sym-750780"></a>

## FStateTreeNodeClassCache::~FStateTreeNodeClassCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 78 · prototype

```
UE_API FStateTreeNodeClassCache::~FStateTreeNodeClassCache()
```

[Разбор связанной реализации](symbols-0751.md#sym-750151)

<a id="sym-750781"></a>

## FStateTreeNodeClassCache::AddRootStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 81 · prototype

```
UE_API void FStateTreeNodeClassCache::AddRootStruct(TNotNull<UStruct * > RootStruct)
```

[Разбор связанной реализации](symbols-0751.md#sym-750152)

Комментарий исходника

```
Adds a Struct to keep track of
```

<a id="sym-750782"></a>

## FStateTreeNodeClassCache::AddRootClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 84 · function

```
void FStateTreeNodeClassCache::AddRootClass(TNotNull<UClass * > RootClass)
```

Передаёт управление AddRootStruct с аргументами RootClass. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает AddRootStruct(RootClass)
```

<a id="sym-750783"></a>

## FStateTreeNodeClassCache::AddRootScriptStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 90 · function

```
void FStateTreeNodeClassCache::AddRootScriptStruct(TNotNull<UScriptStruct * > RootStruct)
```

Передаёт управление AddRootStruct с аргументами RootStruct. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает AddRootStruct(RootStruct)
```

<a id="sym-750784"></a>

## FStateTreeNodeClassCache::GetStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 96 · prototype

```
UE_API void FStateTreeNodeClassCache::GetStructs(TNotNull<const UStruct * > BaseStruct,TArray<TSharedPtr<FStateTreeNodeClassData>> & AvailableClasses)
```

[Разбор связанной реализации](symbols-0751.md#sym-750154)

Комментарий исходника

```
Returns know derived Structs based on provided base. If the base Struct is not added as root Struct, nothing is returned.
```

<a id="sym-750785"></a>

## FStateTreeNodeClassCache::GetClasses

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 99 · function

```
void FStateTreeNodeClassCache::GetClasses(TNotNull<const UStruct * > BaseClass,TArray<TSharedPtr<FStateTreeNodeClassData>> & AvailableClasses)
```

Передаёт управление GetStructs с аргументами BaseClass, AvailableClasses. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает GetStructs(BaseClass, AvailableClasses)
```

<a id="sym-750786"></a>

## FStateTreeNodeClassCache::GetScripStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 105 · function

```
void FStateTreeNodeClassCache::GetScripStructs(TNotNull<const UScriptStruct * > BaseStruct,TArray<TSharedPtr<FStateTreeNodeClassData>> & AvailableClasses)
```

Передаёт управление GetStructs с аргументами BaseStruct, AvailableClasses. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает GetStructs(BaseStruct, AvailableClasses)
```

<a id="sym-750787"></a>

## FStateTreeNodeClassCache::InvalidateCache

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 111 · prototype

```
UE_API void FStateTreeNodeClassCache::InvalidateCache()
```

[Разбор связанной реализации](symbols-0751.md#sym-750159)

Комментарий исходника

```
Invalidates the cache, it will be rebuild on next access.
```

<a id="sym-750788"></a>

## FStateTreeNodeClassCache::OnAssetAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 114 · prototype

```
UE_API void FStateTreeNodeClassCache::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750156)

<a id="sym-750789"></a>

## FStateTreeNodeClassCache::OnAssetRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 115 · prototype

```
UE_API void FStateTreeNodeClassCache::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750157)

<a id="sym-750790"></a>

## FStateTreeNodeClassCache::OnReloadComplete

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 116 · prototype

```
UE_API void FStateTreeNodeClassCache::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-0751.md#sym-750160)

<a id="sym-750791"></a>

## FStateTreeNodeClassCache::FRootClassContainer::FRootClassContainer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 121 · prototype

```
FStateTreeNodeClassCache::FRootClassContainer::FRootClassContainer()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750792"></a>

## FStateTreeNodeClassCache::FRootClassContainer::FRootClassContainer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 122 · function

```
FStateTreeNodeClassCache::FRootClassContainer::FRootClassContainer(TNotNull<UStruct * > InBaseStruct,int32 InIndex)
```

AST · строки 122–126

```
123 Инициализирует — : BaseStruct(InBaseStruct) , Index(InIndex)
125 Пустое тело функции.
```

<a id="sym-750793"></a>

## FStateTreeNodeClassCache::UpdateBlueprintClass

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 133 · prototype

```
UE_API void FStateTreeNodeClassCache::UpdateBlueprintClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750161)

<a id="sym-750794"></a>

## FStateTreeNodeClassCache::CacheClasses

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 134 · prototype

```
UE_API void FStateTreeNodeClassCache::CacheClasses()
```

[Разбор связанной реализации](symbols-0751.md#sym-750164)

<a id="sym-750795"></a>

## FStateTreeNodeClassCache::CacheClasses

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeNodeClassCache.h, строка 135 · prototype

```
UE_API void FStateTreeNodeClassCache::CacheClasses(FRootClassContainer & RootClass)
```

[Разбор связанной реализации](symbols-0751.md#sym-750165)

<a id="sym-750796"></a>

## FStateTreePropertyBindingCompiler::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 30 · prototype

```
UE_API bool FStateTreePropertyBindingCompiler::Init(FStateTreePropertyBindings & InPropertyBindings,FStateTreeCompilerLog & InLog)
```

[Разбор связанной реализации](symbols-0751.md#sym-750168)

Комментарий исходника

```
Initializes the compiler to compile copies to specified Property Bindings.
@param PropertyBindings - Reference to the Property Bindings where all the batches will be stored.
@return true on success.
```

<a id="sym-750797"></a>

## FStateTreePropertyBindingCompiler::CompileBatch

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 41 · prototype

```
UE_API bool FStateTreePropertyBindingCompiler::CompileBatch(const FStateTreeBindableStructDesc & TargetStruct,TConstArrayView<FStateTreePropertyPathBinding> PropertyBindings,FStateTreeIndex16 PropertyFuncsBegin,FStateTreeIndex16 PropertyFuncsEnd,int32 & OutBatchIndex)
```

[Разбор связанной реализации](symbols-0751.md#sym-750169)

Комментарий исходника

```
Compiles a batch of property copies.
@param TargetStruct - Description of the structs which contains the target properties.
@param PropertyBindings - Array of bindings to compile, all bindings that point to TargetStructs will be added to the batch.
@param PropertyFuncsBegin - Index of the first PropertyFunction belonging to this batch.
@param PropertyFuncsEnd - Index of the last PropertyFunction belonging to this batch.
@param OutBatchIndex - Resulting batch index, if index is INDEX_NONE, no bindings were found and no batch was generated.
@return True on success, false on failure.
```

<a id="sym-750798"></a>

## FStateTreePropertyBindingCompiler::CompileDelegateDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 51 · prototype

```
UE_API bool FStateTreePropertyBindingCompiler::CompileDelegateDispatchers(const FStateTreeBindableStructDesc & SourceStruct,TConstArrayView<FStateTreeEditorDelegateDispatcherCompiledBinding> PreviousDistpatchers,TConstArrayView<FStateTreePropertyPathBinding> DelegateSourceBindings,FStateTreeDataView InstanceDataView)
```

[Разбор связанной реализации](symbols-0751.md#sym-750171)

Комментарий исходника

```
Compiles delegates dispatcher for selected struct.
@param SourceStruct - Description of the structs which contains the delegate dispatchers.
@param PreviousDistpatchers - Array of previous dispatchers IDs.
@param DelegateSourceBindings - Array of bindings dispatcher to compile.
@param InstanceDataView - View to the instance data
@return True on success, false on failure.
```

<a id="sym-750799"></a>

## FStateTreePropertyBindingCompiler::CompileTaskCompletionDelegateDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 59 · prototype

```
UE_API bool FStateTreePropertyBindingCompiler::CompileTaskCompletionDelegateDispatchers(const FStateTreeBindableStructDesc & SourceStruct,TConstArrayView<FStateTreePropertyPathBinding> AllBindings)
```

[Разбор связанной реализации](symbols-0751.md#sym-750174)

Комментарий исходника

```
Compiles delegates dispatcher for selected struct.
@param SourceStruct - Description of the structs which is the delegate dispatchers when it completes.
@param AllBindings - Array of all the bindings.
@return True on success, false on failure.
```

<a id="sym-750800"></a>

## FStateTreePropertyBindingCompiler::CompileDelegateListeners

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 68 · prototype

```
UE_API bool FStateTreePropertyBindingCompiler::CompileDelegateListeners(const FStateTreeBindableStructDesc & TargetStruct,TConstArrayView<FStateTreePropertyPathBinding> DelegateSourceBindings,FStateTreeDataView InstanceDataView)
```

[Разбор связанной реализации](symbols-0751.md#sym-750175)

Комментарий исходника

```
Compiles delegates listener for selected struct.
@param TargetStruct - Description of the structs which contains the delegate listeners.
@param DelegateTargetBindings - Array of bindings listeners to compile.
@param InstanceDataView - View to the instance data
@return True on success, false on failure.
```

<a id="sym-750801"></a>

## FStateTreePropertyBindingCompiler::CompileReferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 77 · prototype

```
UE_API bool FStateTreePropertyBindingCompiler::CompileReferences(const FStateTreeBindableStructDesc & TargetStruct,TConstArrayView<FStateTreePropertyPathBinding> PropertyReferenceBindings,FStateTreeDataView InstanceDataView,const TMap<FGuid,const FStateTreeDataView> & IDToStructValue)
```

[Разбор связанной реализации](symbols-0751.md#sym-750176)

Комментарий исходника

```
Compiles references for selected struct
@param TargetStruct - Description of the structs which contains the target properties.
@param PropertyReferenceBindings - Array of bindings to compile, all bindings that point to TargetStructs will be added.
@param InstanceDataView - view to the instance data
@return True on success, false on failure.
```

<a id="sym-750802"></a>

## FStateTreePropertyBindingCompiler::Finalize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 80 · prototype

```
UE_API void FStateTreePropertyBindingCompiler::Finalize()
```

[Разбор связанной реализации](symbols-0751.md#sym-750179)

Комментарий исходника

```
Finalizes compilation, should be called once all batches are compiled.
```

<a id="sym-750803"></a>

## FStateTreePropertyBindingCompiler::AddSourceStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 88 · prototype

```
UE_API int32 FStateTreePropertyBindingCompiler::AddSourceStruct(const FStateTreeBindableStructDesc & SourceStruct)
```

[Разбор связанной реализации](symbols-0751.md#sym-750180)

Комментарий исходника

```
Adds source struct. When compiling a batch, the bindings can be between any of the defined source structs, and the target struct.
Source structs can be added between calls to Compilebatch().
@param SourceStruct - Description of the source struct to add.
@return Source struct index.
```

<a id="sym-750804"></a>

## FStateTreePropertyBindingCompiler::GetDispatcherFromPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 91 · prototype

```
UE_API FStateTreeDelegateDispatcher FStateTreePropertyBindingCompiler::GetDispatcherFromPath(const FPropertyBindingPath & PathToDispatcher) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750182)

Комментарий исходника

```
@return delegate dispatcher residing behind given path.
```

<a id="sym-750805"></a>

## FStateTreePropertyBindingCompiler::GetTaskCompletionDispatcher

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 94 · prototype

```
UE_API FStateTreeDelegateDispatcher FStateTreePropertyBindingCompiler::GetTaskCompletionDispatcher(FGuid TaskNodeID,UE::StateTree::ETaskCompletionCondition Condition) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750184)

Комментарий исходника

```
@return the task completion delegate dispatcher given task node ID and condition.
```

<a id="sym-750806"></a>

## FStateTreePropertyBindingCompiler::GetDispatcherFromBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 97 · prototype

```
UE_API FStateTreeDelegateDispatcher FStateTreePropertyBindingCompiler::GetDispatcherFromBinding(const FStateTreePropertyPathBinding & Binding) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750186)

Комментарий исходника

```
@return the delegate dispatcher (can be a task completion) given the binding.
```

<a id="sym-750807"></a>

## FStateTreePropertyBindingCompiler::GetCompiledDelegateDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 100 · prototype

```
UE_API TConstArrayView<FStateTreeEditorDelegateDispatcherCompiledBinding> FStateTreePropertyBindingCompiler::GetCompiledDelegateDispatchers() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750187)

Комментарий исходника

```
@return the list of compiled delegate dispatcher.
```

<a id="sym-750808"></a>

## FStateTreePropertyBindingCompiler::GetCompiledTaskCompletionDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 110 · prototype

```
UE_API TConstArrayView<FTaskCompletionDispatcher> FStateTreePropertyBindingCompiler::GetCompiledTaskCompletionDispatchers() const
```

Комментарий исходника

```
@return the list of compiled task completion delegate dispatcher.
```

<a id="sym-750809"></a>

## FStateTreePropertyBindingCompiler::GetSourceStructDescByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 112 · function

```
const FStateTreeBindableStructDesc * FStateTreePropertyBindingCompiler::GetSourceStructDescByID(const FGuid & ID) const
```

AST · строки 112–115

```
114 Возвращает SourceStructs.FindByPredicate([ID](const FStateTreeBindableStructDesc& Structs) { return (Structs.ID == ID); })
```

<a id="sym-750810"></a>

## FStateTreePropertyBindingCompiler::GetSourceStructDescByID::__anond5a1c6060102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 114 · function

```
FStateTreePropertyBindingCompiler::GetSourceStructDescByID::__anond5a1c6060102(const FStateTreeBindableStructDesc& Structs)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [ID]
114 Возвращает (Structs.ID == ID)
```

<a id="sym-750811"></a>

## FStateTreePropertyBindingCompiler::GetDispatcherIDFromPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreePropertyBindingCompiler.h, строка 119 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FStateTreeIndex16 FStateTreePropertyBindingCompiler::GetDispatcherIDFromPath(const FStateTreePropertyPath & PathToDispatcher) const
```

Реализация для этой записи пока не установлена.

<a id="sym-750812"></a>

## FStateTreeEventDesc::FStateTreeEventDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 25 · prototype

```
FStateTreeEventDesc::FStateTreeEventDesc()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750813"></a>

## FStateTreeEventDesc::FStateTreeEventDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 27 · function

```
FStateTreeEventDesc::FStateTreeEventDesc(FGameplayTag InTag)
```

AST · строки 27–29

```
28 Инициализирует — : Tag(InTag)
29 Пустое тело функции.
```

<a id="sym-750814"></a>

## FStateTreeEventDesc::IsValid

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 43 · function

```
bool FStateTreeEventDesc::IsValid() const
```

AST · строки 43–46

```
45 Возвращает Tag.IsValid() || PayloadStruct
```

<a id="sym-750815"></a>

## FStateTreeEventDesc::GetTemporaryEvent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 48 · function

```
FStateTreeEvent & FStateTreeEventDesc::GetTemporaryEvent()
```

Границы Ctags · строки 48–54

```
50 Записывает в TemporaryEvent.Tag значение Tag
51 Записывает в TemporaryEvent.Payload значение FInstancedStruct(PayloadStruct)
53 Возвращает TemporaryEvent
```

<a id="sym-750816"></a>

## FStateTreeEventDesc::operator ==

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 56 · function

```
bool FStateTreeEventDesc::operator ==(const FStateTreeEventDesc & Other) const
```

AST · строки 56–59

```
58 Возвращает Tag == Other.Tag && PayloadStruct == Other.PayloadStruct
```

<a id="sym-750817"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 86 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeTransition::FStateTreeTransition()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750818"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 87 · prototype

```
UE_API FStateTreeTransition::FStateTreeTransition(const EStateTreeTransitionTrigger InTrigger,const EStateTreeTransitionType InType,const UStateTreeState * InState=nullptr)
```

[Разбор связанной реализации](symbols-0751.md#sym-750221)

<a id="sym-750819"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 88 · prototype

```
UE_API FStateTreeTransition::FStateTreeTransition(const EStateTreeTransitionTrigger InTrigger,const FGameplayTag InEventTag,const EStateTreeTransitionType InType,const UStateTreeState * InState=nullptr)
```

[Разбор связанной реализации](symbols-0751.md#sym-750222)

<a id="sym-750820"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 89 · prototype

```
FStateTreeTransition::FStateTreeTransition(const FStateTreeTransition &)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750821"></a>

## FStateTreeTransition::FStateTreeTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 90 · prototype

```
FStateTreeTransition::FStateTreeTransition(FStateTreeTransition &&)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-750822"></a>

## FStateTreeTransition::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 91 · prototype

```
FStateTreeTransition & FStateTreeTransition::operator =(const FStateTreeTransition &)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-750823"></a>

## FStateTreeTransition::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 92 · prototype

```
FStateTreeTransition & FStateTreeTransition::operator =(FStateTreeTransition &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-750824"></a>

## FStateTreeTransition::AddConditionWithOuter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 96 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TStateTreeEditorNode<T> & FStateTreeTransition::AddConditionWithOuter(TNotNull<UStateTreeState * > InState,TArgs &&...InArgs)
```

Границы Ctags · строки 96–102

```
98 Объявляет — FStateTreeEditorNode& CondNode = Conditions.AddDefaulted_GetRef();
99 Вызывает CondNode.InitializeAs<T>(InState, Forward<TArgs>(InArgs)...)
100 Вызывает OnNodeAdded(InState, CondNode)
101 Возвращает static_cast<TStateTreeEditorNode<T>&>(CondNode)
```

<a id="sym-750825"></a>

## FStateTreeTransition::AddCondition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 106 · function

```
TStateTreeEditorNode<T> & FStateTreeTransition::AddCondition(TArgs &&...InArgs)
```

Границы Ctags · строки 106–121

```
108 Объявляет — FStateTreeEditorNode& CondNode = Conditions.AddDefaulted_GetRef();
109 Записывает в CondNode.ID значение FGuid::NewGuid()
110 Вызывает CondNode.Node.InitializeAs<T>(Forward<TArgs>(InArgs)...)
111 Объявляет — const FStateTreeNodeBase& Node = CondNode.Node.GetMutable<FStateTreeNodeBase>();
112 Если (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(Node.GetInstanceDataType()))
114   Вызывает CondNode.Instance.InitializeAs(InstanceType)
116 Если (const UScriptStruct* InstanceType = Cast<const UScriptStruct>(Node.GetExecutionRuntimeDataType()))
118   Вызывает CondNode.ExecutionRuntimeData.InitializeAs(InstanceType)
120 Возвращает static_cast<TStateTreeEditorNode<T>&>(CondNode)
```

<a id="sym-750826"></a>

## FStateTreeTransition::GetEventID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 123 · function

```
FGuid FStateTreeTransition::GetEventID() const
```

AST · строки 123–126

```
125 Возвращает FGuid::Combine(ID, FGuid::NewDeterministicGuid(TEXT("Event")))
```

<a id="sym-750827"></a>

## FStateTreeTransition::operator ==

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 128 · function

```
bool FStateTreeTransition::operator ==(const FStateTreeTransition & Other) const
```

Результат определяет оператор == для левого операнда ID и правого операнда Other.ID.

AST · строки 128–131

```
130 Возвращает ID == Other.ID
```

<a id="sym-750828"></a>

## FStateTreeTransition::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 133 · prototype

```
UE_API void FStateTreeTransition::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0751.md#sym-750223)

<a id="sym-750829"></a>

## FStateTreeTransition::OnNodeAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 136 · prototype

```
UE_API void FStateTreeTransition::OnNodeAdded(TNotNull<UStateTreeState * > InState,FStateTreeEditorNode & EditorNode)
```

[Разбор связанной реализации](symbols-0751.md#sym-750224)

<a id="sym-750830"></a>

## FStateTreeStateParameters::ResetParametersAndOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 215 · function

```
void FStateTreeStateParameters::ResetParametersAndOverrides()
```

AST · строки 215–220

```
218 Вызывает Parameters.Reset()
219 Вызывает PropertyOverrides.Reset()
```

<a id="sym-750831"></a>

## FStateTreeStateParameters::RemoveUnusedOverrides

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 223 · prototype

```
UE_API void FStateTreeStateParameters::RemoveUnusedOverrides()
```

[Разбор связанной реализации](symbols-0751.md#sym-750220)

Комментарий исходника

```
Removes overrides that do appear in Parameters.
```

<a id="sym-750832"></a>

## UStateTreeState::UStateTreeState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 248 · prototype

```
UE_API UStateTreeState::UStateTreeState(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0751.md#sym-750225)

<a id="sym-750833"></a>

## UStateTreeState::~UStateTreeState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 249 · prototype

```
UE_API UStateTreeState::~UStateTreeState()
```

[Разбор связанной реализации](symbols-0751.md#sym-750226)

<a id="sym-750834"></a>

## UStateTreeState::PostInitProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 251 · prototype

```
UE_API void UStateTreeState::PostInitProperties()
```

[Разбор связанной реализации](symbols-0751.md#sym-750227)

<a id="sym-750835"></a>

## UStateTreeState::PreEditChange

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 252 · prototype

```
UE_API void UStateTreeState::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0751.md#sym-750229)

<a id="sym-750836"></a>

## UStateTreeState::PostEditChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 253 · prototype

```
UE_API void UStateTreeState::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0751.md#sym-750230)

<a id="sym-750837"></a>

## UStateTreeState::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 254 · prototype

```
UE_API void UStateTreeState::PostLoad()
```

[Разбор связанной реализации](symbols-0751.md#sym-750231)

<a id="sym-750838"></a>

## UStateTreeState::UpdateParametersFromLinkedSubtree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 255 · prototype

```
UE_API void UStateTreeState::UpdateParametersFromLinkedSubtree()
```

[Разбор связанной реализации](symbols-0751.md#sym-750232)

<a id="sym-750839"></a>

## UStateTreeState::OnTreeCompiled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 256 · prototype

```
UE_API void UStateTreeState::OnTreeCompiled(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750228)

<a id="sym-750840"></a>

## UStateTreeState::GetRootState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 258 · prototype

```
UE_API const UStateTreeState * UStateTreeState::GetRootState() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750235)

<a id="sym-750841"></a>

## UStateTreeState::GetNextSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 259 · prototype

```
UE_API UStateTreeState * UStateTreeState::GetNextSiblingState() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750236)

<a id="sym-750842"></a>

## UStateTreeState::GetNextSelectableSiblingState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 260 · prototype

```
UE_API UStateTreeState * UStateTreeState::GetNextSelectableSiblingState() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750237)

<a id="sym-750843"></a>

## UStateTreeState::GetPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 263 · prototype

```
UE_API FString UStateTreeState::GetPath() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750238)

Комментарий исходника

```
@return the path of the state as string.
```

<a id="sym-750844"></a>

## UStateTreeState::IsParametersPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 266 · function

```
bool UStateTreeState::IsParametersPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат Parameters.PropertyOverrides.Contains с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает Parameters.PropertyOverrides.Contains(PropertyID)
```

<a id="sym-750845"></a>

## UStateTreeState::SetParametersPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 272 · prototype

```
UE_API void UStateTreeState::SetParametersPropertyOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0751.md#sym-750233)

Комментарий исходника

```
Sets the override status of specified property by ID.
```

<a id="sym-750846"></a>

## UStateTreeState::GetDefaultParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 275 · prototype

```
UE_API const FInstancedPropertyBag * UStateTreeState::GetDefaultParameters() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750234)

Комментарий исходника

```
@returns Default parameters from linked state or asset).
```

<a id="sym-750847"></a>

## UStateTreeState::GetLinkToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 279 · prototype

```
UE_API FStateTreeStateLink UStateTreeState::GetLinkToState() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750239)

Комментарий исходника

```
@return state link to this state.
```

<a id="sym-750848"></a>

## UStateTreeState::AddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 282 · prototype

```
UE_API UStateTreeState & UStateTreeState::AddChildState(const FName ChildName,const EStateTreeStateType StateType=EStateTreeStateType::State)
```

[Разбор связанной реализации](symbols-0751.md#sym-750243)

Комментарий исходника

```
Adds child state with specified name.
```

<a id="sym-750849"></a>

## UStateTreeState::AddEnterCondition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 289 · function

```
TStateTreeEditorNode<T> & UStateTreeState::AddEnterCondition(TArgs &&...InArgs)
```

Границы Ctags · строки 289–295

```
291 Объявляет — FStateTreeEditorNode& CondNode = EnterConditions.AddDefaulted_GetRef();
292 Вызывает CondNode.InitializeAs<T>(this, Forward<TArgs>(InArgs)...)
293 Вызывает OnNodeAdded(CondNode)
294 Возвращает static_cast<TStateTreeEditorNode<T>&>(CondNode)
```

<a id="sym-750850"></a>

## UStateTreeState::AddConsideration

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 302 · function

```
TStateTreeEditorNode<T> & UStateTreeState::AddConsideration(TArgs &&...InArgs)
```

Границы Ctags · строки 302–308

```
304 Объявляет — FStateTreeEditorNode& ConsiderationNode = Considerations.AddDefaulted_GetRef();
305 Вызывает ConsiderationNode.InitializeAs<T>(this, Forward<TArgs>(InArgs)...)
306 Вызывает OnNodeAdded(ConsiderationNode)
307 Возвращает static_cast<TStateTreeEditorNode<T>&>(ConsiderationNode)
```

<a id="sym-750851"></a>

## UStateTreeState::AddTask

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 315 · function

```
TStateTreeEditorNode<T> & UStateTreeState::AddTask(TArgs &&...InArgs)
```

Границы Ctags · строки 315–321

```
317 Объявляет — FStateTreeEditorNode& TaskItem = Tasks.AddDefaulted_GetRef();
318 Вызывает TaskItem.InitializeAs<T>(this, Forward<TArgs>(InArgs)...)
319 Вызывает OnNodeAdded(TaskItem)
320 Возвращает static_cast<TStateTreeEditorNode<T>&>(TaskItem)
```

<a id="sym-750852"></a>

## UStateTreeState::OnNodeAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 324 · prototype

```
UE_API void UStateTreeState::OnNodeAdded(FStateTreeEditorNode & EditorNode)
```

[Разбор связанной реализации](symbols-0751.md#sym-750244)

<a id="sym-750853"></a>

## UStateTreeState::SetLinkedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 328 · prototype

```
UE_API void UStateTreeState::SetLinkedState(FStateTreeStateLink InStateLink)
```

[Разбор связанной реализации](symbols-0751.md#sym-750241)

Комментарий исходника

```
Sets linked state and updates parameters to match the linked state.
```

<a id="sym-750854"></a>

## UStateTreeState::SetLinkedStateAsset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 331 · prototype

```
UE_API void UStateTreeState::SetLinkedStateAsset(UStateTree * InLinkedAsset)
```

[Разбор связанной реализации](symbols-0751.md#sym-750242)

Комментарий исходника

```
Sets linked asset and updates parameters to match the linked asset.
```

<a id="sym-750855"></a>

## UStateTreeState::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 337 · prototype

```
UE_API FStateTreeTransition & UStateTreeState::AddTransition(const EStateTreeTransitionTrigger InTrigger,const EStateTreeTransitionType InType,const UStateTreeState * InState=nullptr)
```

[Разбор связанной реализации](symbols-0751.md#sym-750245)

Комментарий исходника

```
Adds Transition.
@return reference to the new Transition.
```

<a id="sym-750856"></a>

## UStateTreeState::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 342 · prototype

```
UE_API FStateTreeTransition & UStateTreeState::AddTransition(const EStateTreeTransitionTrigger InTrigger,const FGameplayTag InEventTag,const EStateTreeTransitionType InType,const UStateTreeState * InState=nullptr)
```

[Разбор связанной реализации](symbols-0751.md#sym-750246)

Комментарий исходника

```
Adds Transition.
@return reference to the new Transition.
```

<a id="sym-750857"></a>

## UStateTreeState::AddTransitionImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 345 · prototype

```
void UStateTreeState::AddTransitionImpl(FStateTreeTransition & Transition)
```

[Разбор связанной реализации](symbols-0751.md#sym-750247)

<a id="sym-750858"></a>

## UStateTreeState::GetTransitionByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 349 · function

```
const FStateTreeTransition * UStateTreeState::GetTransitionByID(const FGuid TransitionID) const
```

AST · строки 349–355

```
351 Возвращает Transitions.FindByPredicate([TransitionID](const FStateTreeTransition& Other) { return Other.ID == TransitionID; })
```

<a id="sym-750859"></a>

## UStateTreeState::GetTransitionByID::__anon685b79ec0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 352 · function

```
UStateTreeState::GetTransitionByID::__anon685b79ec0202(const FStateTreeTransition& Other)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — [TransitionID]
353 Возвращает Other.ID == TransitionID
```

<a id="sym-750860"></a>

## UStateTreeState::GetNodeByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 357 · function

```
const FStateTreeEditorNode * UStateTreeState::GetNodeByID(const FGuid NodeID) const
```

AST · строки 357–387

```
359 Перебор — for (const FStateTreeEditorNode& EnterCondition : EnterConditions)
361   Если (EnterCondition.ID == NodeID)
363     Возвращает &EnterCondition
366 Перебор — for (const FStateTreeEditorNode& Task : Tasks)
368   Если (Task.ID == NodeID)
370     Возвращает &Task
373 Перебор — for (const FStateTreeEditorNode& Consideration : Considerations)
375   Если (Consideration.ID == NodeID)
377     Возвращает &Consideration
381 Если (SingleTask.ID == NodeID)
383   Возвращает &SingleTask
386 Возвращает nullptr
```

<a id="sym-750861"></a>

## UStateTreeState::GetEventID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 389 · function

```
FGuid UStateTreeState::GetEventID() const
```

AST · строки 389–392

```
391 Возвращает FGuid::Combine(ID, FGuid::NewDeterministicGuid(TEXT("Event")))
```

<a id="sym-750862"></a>

## UStateTreeState::GetSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeState.h, строка 396 · prototype

```
UE_API TSubclassOf<UStateTreeSchema> UStateTreeState::GetSchema() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750240)

Комментарий исходника

```
@return Class of schema used by the state tree containing this state.
```

<a id="sym-750863"></a>

## FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 18 · prototype

```
FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTransitionsAdded,const UStateTreeState *,const TSet<FGuid> &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransitionsAdded,const UStateTreeState *,const TSet<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750864"></a>

## FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 19 · prototype

```
FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTransitionsRemoved,const UStateTreeState *,const TSet<FGuid> &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransitionsRemoved,const UStateTreeState *,const TSet<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750865"></a>

## FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 20 · prototype

```
FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTransitionsMoved,const UStateTreeState *,const TSet<FGuid> &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransitionsMoved,const UStateTreeState *,const TSet<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750866"></a>

## FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 21 · prototype

```
FStateTreeTransitionViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTransitionModified,const UStateTreeState *,const FGuid &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransitionModified,const UStateTreeState *,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750867"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionsAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 26 · prototype

```
void FStateTreeTransitionViewModel::HandleOnTransitionsAdded(const UStateTreeState * OwningState,const TSet<FGuid> & TransitionIDs) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750248)

Комментарий исходника

```
Fired externally to let the view model know a transition(s) was added.
```

<a id="sym-750868"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionsRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 29 · prototype

```
void FStateTreeTransitionViewModel::HandleOnTransitionsRemoved(const UStateTreeState * OwningState,const TSet<FGuid> & TransitionIDs) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750249)

Комментарий исходника

```
Fired externally to let the view model know a transition(s) was removed.
```

<a id="sym-750869"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionsMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 32 · prototype

```
void FStateTreeTransitionViewModel::HandleOnTransitionsMoved(const UStateTreeState * OwningState,const TSet<FGuid> & TransitionIDs) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750250)

Комментарий исходника

```
Fired externally to let the view model know a transition(s) was moved.
```

<a id="sym-750870"></a>

## FStateTreeTransitionViewModel::HandleOnTransitionModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 35 · prototype

```
void FStateTreeTransitionViewModel::HandleOnTransitionModified(const UStateTreeState * OwningState,const FGuid & TransitionID) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750251)

Комментарий исходника

```
Fired externally to let the view model know a transition was modified.
```

<a id="sym-750871"></a>

## FStateTreeTransitionViewModel::GetOnTransitionsAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 38 · function

```
FOnTransitionsAdded & FStateTreeTransitionViewModel::GetOnTransitionsAdded()
```

Границы Ctags · строки 38–41

```
40 Возвращает OnTransitionsAdded
```

<a id="sym-750872"></a>

## FStateTreeTransitionViewModel::GetOnTransitionsRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 44 · function

```
FOnTransitionsRemoved & FStateTreeTransitionViewModel::GetOnTransitionsRemoved()
```

Границы Ctags · строки 44–47

```
46 Возвращает OnTransitionsRemoved
```

<a id="sym-750873"></a>

## FStateTreeTransitionViewModel::GetOnTransitionsMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 50 · function

```
FOnTransitionsRemoved & FStateTreeTransitionViewModel::GetOnTransitionsMoved()
```

Границы Ctags · строки 50–53

```
52 Возвращает OnTransitionsMoved
```

<a id="sym-750874"></a>

## FStateTreeTransitionViewModel::GetOnTransitionModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeTransitionViewModel.h, строка 56 · function

```
FOnTransitionModified & FStateTreeTransitionViewModel::GetOnTransitionModified()
```

Границы Ctags · строки 56–59

```
58 Возвращает OnTransitionModified
```

<a id="sym-750875"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 73 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE(FOnAssetChanged)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-750876"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 74 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStatesChanged,const TSet<UStateTreeState * > &,const FPropertyChangedEvent &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStatesChanged,const TSet<UStateTreeState * > &,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750877"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 75 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStateAdded,UStateTreeState *,UStateTreeState *)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateAdded,UStateTreeState *,UStateTreeState *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750878"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 76 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStatesRemoved,const TSet<UStateTreeState * > &)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStatesRemoved,const TSet<UStateTreeState * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750879"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 77 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStatesMoved,const TSet<UStateTreeState * > &,const TSet<UStateTreeState * > &)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStatesMoved,const TSet<UStateTreeState * > &,const TSet<UStateTreeState * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750880"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 78 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStateNodesChanged,const UStateTreeState *)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateNodesChanged,const UStateTreeState *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750881"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 79 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChanged,const TArray<TWeakObjectPtr<UStateTreeState>> &)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,const TArray<TWeakObjectPtr<UStateTreeState>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750882"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 80 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnBringNodeToFocus,const UStateTreeState *,const FGuid)
```

Явное объявление · строки 80–80

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBringNodeToFocus,const UStateTreeState *,const FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750883"></a>

## FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 81 · prototype

```
FStateTreeViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnBringBindingPathToFocus,const UStateTreeState *,const FPropertyBindingPath &)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBringBindingPathToFocus,const UStateTreeState *,const FPropertyBindingPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-750884"></a>

## FStateTreeViewModel::FStateTreeViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 83 · prototype

```
UE_API FStateTreeViewModel::FStateTreeViewModel()
```

[Разбор связанной реализации](symbols-0751.md#sym-750273)

<a id="sym-750885"></a>

## FStateTreeViewModel::~FStateTreeViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 84 · prototype

```
UE_API FStateTreeViewModel::~FStateTreeViewModel()
```

[Разбор связанной реализации](symbols-0751.md#sym-750274)

<a id="sym-750886"></a>

## FStateTreeViewModel::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 86 · prototype

```
UE_API void FStateTreeViewModel::Init(UStateTreeEditorData * InTreeData)
```

[Разбор связанной реализации](symbols-0751.md#sym-750275)

<a id="sym-750887"></a>

## FStateTreeViewModel::PostUndo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 89 · prototype

```
UE_API void FStateTreeViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0751.md#sym-750309)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-750888"></a>

## FStateTreeViewModel::PostRedo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 90 · prototype

```
UE_API void FStateTreeViewModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0751.md#sym-750310)

<a id="sym-750889"></a>

## FStateTreeViewModel::ClearSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 93 · prototype

```
UE_API void FStateTreeViewModel::ClearSelection()
```

[Разбор связанной реализации](symbols-0751.md#sym-750311)

Комментарий исходника

```
Selection handling.
```

<a id="sym-750890"></a>

## FStateTreeViewModel::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 94 · prototype

```
UE_API void FStateTreeViewModel::SetSelection(UStateTreeState * Selected)
```

[Разбор связанной реализации](symbols-0751.md#sym-750312)

<a id="sym-750891"></a>

## FStateTreeViewModel::SetSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 95 · prototype

```
UE_API void FStateTreeViewModel::SetSelection(const TArray<TWeakObjectPtr<UStateTreeState>> & InSelection)
```

[Разбор связанной реализации](symbols-0751.md#sym-750328)

<a id="sym-750892"></a>

## FStateTreeViewModel::IsSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 96 · prototype

```
UE_API bool FStateTreeViewModel::IsSelected(const UStateTreeState * State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750329)

<a id="sym-750893"></a>

## FStateTreeViewModel::IsChildOfSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 97 · prototype

```
UE_API bool FStateTreeViewModel::IsChildOfSelection(const UStateTreeState * State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750330)

<a id="sym-750894"></a>

## FStateTreeViewModel::GetSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 98 · prototype

```
UE_API void FStateTreeViewModel::GetSelectedStates(TArray<UStateTreeState * > & OutSelectedStates) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750331)

<a id="sym-750895"></a>

## FStateTreeViewModel::GetSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 99 · prototype

```
UE_API void FStateTreeViewModel::GetSelectedStates(TArray<TWeakObjectPtr<UStateTreeState>> & OutSelectedStates) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750332)

<a id="sym-750896"></a>

## FStateTreeViewModel::HasSelection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 100 · prototype

```
UE_API bool FStateTreeViewModel::HasSelection() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750333)

<a id="sym-750897"></a>

## FStateTreeViewModel::GetLastSelectedState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 101 · prototype

```
UE_API UStateTreeState * FStateTreeViewModel::GetLastSelectedState() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750334)

<a id="sym-750898"></a>

## FStateTreeViewModel::BringNodeToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 103 · prototype

```
UE_API void FStateTreeViewModel::BringNodeToFocus(UStateTreeState * State,const FGuid NodeID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750335)

<a id="sym-750899"></a>

## FStateTreeViewModel::BringBindingPathToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 104 · prototype

```
UE_API void FStateTreeViewModel::BringBindingPathToFocus(const FPropertyBindingPath & InBindingPath)
```

[Разбор связанной реализации](symbols-0751.md#sym-750336)

<a id="sym-750900"></a>

## FStateTreeViewModel::GetViewState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 107 · prototype

```
UE_API UStateTreeState * FStateTreeViewModel::GetViewState() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750337)

Комментарий исходника

```
The view state is the last selected state, or first root if that is invalid. Nullptr if neither of those exist.
```

<a id="sym-750901"></a>

## FStateTreeViewModel::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 110 · prototype

```
UE_API const UStateTree * FStateTreeViewModel::GetStateTree() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750276)

Комментарий исходника

```
Returns associated state tree asset.
```

<a id="sym-750902"></a>

## FStateTreeViewModel::GetStateTreeEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 112 · prototype

```
UE_API const UStateTreeEditorData * FStateTreeViewModel::GetStateTreeEditorData() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750277)

<a id="sym-750903"></a>

## FStateTreeViewModel::GetStateTreeSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 113 · prototype

```
UE_API const UStateTreeSchema * FStateTreeViewModel::GetStateTreeSchema() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750278)

<a id="sym-750904"></a>

## FStateTreeViewModel::GetStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 115 · prototype

```
UE_API const UStateTreeState * FStateTreeViewModel::GetStateByID(const FGuid StateID) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750279)

<a id="sym-750905"></a>

## FStateTreeViewModel::GetMutableStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 116 · prototype

```
UE_API UStateTreeState * FStateTreeViewModel::GetMutableStateByID(const FGuid StateID) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750280)

<a id="sym-750906"></a>

## FStateTreeViewModel::GetTransitionByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 118 · prototype

```
UE_API const FStateTreeTransition * FStateTreeViewModel::GetTransitionByID(const FGuid TransitionID) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750281)

<a id="sym-750907"></a>

## FStateTreeViewModel::GetMutableTransitionByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 119 · prototype

```
UE_API FStateTreeTransition * FStateTreeViewModel::GetMutableTransitionByID(const FGuid TransitionID) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750282)

<a id="sym-750908"></a>

## FStateTreeViewModel::GetSubTrees

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 122 · prototype

```
UE_API TArray<TObjectPtr<UStateTreeState>> * FStateTreeViewModel::GetSubTrees() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750303)

Комментарий исходника

```
Returns array of subtrees to edit.
```

<a id="sym-750909"></a>

## FStateTreeViewModel::GetSubTreeCount

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 123 · prototype

```
UE_API int32 FStateTreeViewModel::GetSubTreeCount() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750304)

<a id="sym-750910"></a>

## FStateTreeViewModel::GetSubTrees

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 124 · prototype

```
UE_API void FStateTreeViewModel::GetSubTrees(TArray<TWeakObjectPtr<UStateTreeState>> & OutSubtrees) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750305)

<a id="sym-750911"></a>

## FStateTreeViewModel::GetLinkStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 127 · prototype

```
UE_API void FStateTreeViewModel::GetLinkStates(FGuid StateID,TArray<FGuid> & LinkingIn,TArray<FGuid> & LinkedOut) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750306)

Комментарий исходника

```
Find the states that are linked to the provided StateID.
```

<a id="sym-750912"></a>

## FStateTreeViewModel::GetTransitionToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 130 · prototype

```
UE_API UStateTreeState * FStateTreeViewModel::GetTransitionToState(TNotNull<const UStateTreeState * > TransitionOwningState,FGuid TransitionID) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750308)

Комментарий исходника

```
Find the states that the transition go to.
```

<a id="sym-750913"></a>

## FStateTreeViewModel::SetPersistentExpandedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 133 · prototype

```
UE_API void FStateTreeViewModel::SetPersistentExpandedStates(TSet<TWeakObjectPtr<UStateTreeState>> & InExpandedStates)
```

[Разбор связанной реализации](symbols-0751.md#sym-750340)

Комментарий исходника

```
Gets and sets StateTree view expansion state store in the asset.
```

<a id="sym-750914"></a>

## FStateTreeViewModel::GetPersistentExpandedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 134 · prototype

```
UE_API void FStateTreeViewModel::GetPersistentExpandedStates(TSet<TWeakObjectPtr<UStateTreeState>> & OutExpandedStates)
```

[Разбор связанной реализации](symbols-0751.md#sym-750338)

<a id="sym-750915"></a>

## FStateTreeViewModel::AddState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 137 · prototype

```
UE_API void FStateTreeViewModel::AddState(UStateTreeState * AfterState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750341)

Комментарий исходника

```
State manipulation
```

<a id="sym-750916"></a>

## FStateTreeViewModel::AddChildState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 138 · prototype

```
UE_API void FStateTreeViewModel::AddChildState(UStateTreeState * ParentState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750342)

<a id="sym-750917"></a>

## FStateTreeViewModel::RenameState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 139 · prototype

```
UE_API void FStateTreeViewModel::RenameState(UStateTreeState * State,FName NewName)
```

[Разбор связанной реализации](symbols-0751.md#sym-750343)

<a id="sym-750918"></a>

## FStateTreeViewModel::RemoveSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 140 · prototype

```
UE_API void FStateTreeViewModel::RemoveSelectedStates()
```

[Разбор связанной реализации](symbols-0751.md#sym-750344)

<a id="sym-750919"></a>

## FStateTreeViewModel::CopySelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 141 · prototype

```
UE_API void FStateTreeViewModel::CopySelectedStates()
```

[Разбор связанной реализации](symbols-0751.md#sym-750345)

<a id="sym-750920"></a>

## FStateTreeViewModel::CanPasteStatesFromClipboard

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 142 · prototype

```
UE_API bool FStateTreeViewModel::CanPasteStatesFromClipboard() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750346)

<a id="sym-750921"></a>

## FStateTreeViewModel::PasteStatesFromClipboard

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 143 · prototype

```
UE_API void FStateTreeViewModel::PasteStatesFromClipboard(UStateTreeState * AfterState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750347)

<a id="sym-750922"></a>

## FStateTreeViewModel::PasteStatesAsChildrenFromClipboard

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 144 · prototype

```
UE_API void FStateTreeViewModel::PasteStatesAsChildrenFromClipboard(UStateTreeState * ParentState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750348)

<a id="sym-750923"></a>

## FStateTreeViewModel::DuplicateSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 145 · prototype

```
UE_API void FStateTreeViewModel::DuplicateSelectedStates()
```

[Разбор связанной реализации](symbols-0751.md#sym-750350)

<a id="sym-750924"></a>

## FStateTreeViewModel::MoveSelectedStatesBefore

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 146 · prototype

```
UE_API void FStateTreeViewModel::MoveSelectedStatesBefore(UStateTreeState * TargetState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750351)

<a id="sym-750925"></a>

## FStateTreeViewModel::MoveSelectedStatesAfter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 147 · prototype

```
UE_API void FStateTreeViewModel::MoveSelectedStatesAfter(UStateTreeState * TargetState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750352)

<a id="sym-750926"></a>

## FStateTreeViewModel::MoveSelectedStatesInto

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 148 · prototype

```
UE_API void FStateTreeViewModel::MoveSelectedStatesInto(UStateTreeState * TargetState)
```

[Разбор связанной реализации](symbols-0751.md#sym-750353)

<a id="sym-750927"></a>

## FStateTreeViewModel::CanEnableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 149 · prototype

```
UE_API bool FStateTreeViewModel::CanEnableStates() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750354)

<a id="sym-750928"></a>

## FStateTreeViewModel::CanDisableStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 150 · prototype

```
UE_API bool FStateTreeViewModel::CanDisableStates() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750355)

<a id="sym-750929"></a>

## FStateTreeViewModel::CanPasteNodesToSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 151 · prototype

```
UE_API bool FStateTreeViewModel::CanPasteNodesToSelectedStates() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750356)

<a id="sym-750930"></a>

## FStateTreeViewModel::SetSelectedStatesEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 152 · prototype

```
UE_API void FStateTreeViewModel::SetSelectedStatesEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0751.md#sym-750357)

<a id="sym-750931"></a>

## FStateTreeViewModel::ForEachParent

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 155 · prototype

```
UE_API void FStateTreeViewModel::ForEachParent(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (UStateTreeState & ParentState)> InFunc) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750358)

Комментарий исходника

```
State utility methods
```

<a id="sym-750932"></a>

## FStateTreeViewModel::ForEachInTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 156 · prototype

```
UE_API void FStateTreeViewModel::ForEachInTransition(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (FStateTreeTransition & TransitionToState)> InFunc) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750359)

<a id="sym-750933"></a>

## FStateTreeViewModel::ForEachOutTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 157 · prototype

```
UE_API void FStateTreeViewModel::ForEachOutTransition(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (FStateTreeTransition & TransitionFromState)> InFunc) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750361)

<a id="sym-750934"></a>

## FStateTreeViewModel::ForEachChild

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 158 · prototype

```
UE_API void FStateTreeViewModel::ForEachChild(TNotNull<UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (UStateTreeState & ChildState)> InFunc) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750362)

<a id="sym-750935"></a>

## FStateTreeViewModel::GetStateParents

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 160 · prototype

```
UE_API TArray<UStateTreeState * > FStateTreeViewModel::GetStateParents(TNotNull<UStateTreeState * > State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750363)

<a id="sym-750936"></a>

## FStateTreeViewModel::GetStateInTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 161 · prototype

```
UE_API TArray<FStateTreeTransition * > FStateTreeViewModel::GetStateInTransitions(TNotNull<UStateTreeState * > State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750365)

<a id="sym-750937"></a>

## FStateTreeViewModel::GetStateOutTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 162 · prototype

```
UE_API TArray<FStateTreeTransition * > FStateTreeViewModel::GetStateOutTransitions(TNotNull<UStateTreeState * > State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750367)

<a id="sym-750938"></a>

## FStateTreeViewModel::GetStateChildren

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 163 · prototype

```
UE_API TArray<UStateTreeState * > FStateTreeViewModel::GetStateChildren(TNotNull<UStateTreeState * > State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750369)

<a id="sym-750939"></a>

## FStateTreeViewModel::GetSourceStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 165 · prototype

```
UE_API const UStateTreeState * FStateTreeViewModel::GetSourceStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750371)

<a id="sym-750940"></a>

## FStateTreeViewModel::GetSourceParentStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 166 · prototype

```
UE_API const UStateTreeState * FStateTreeViewModel::GetSourceParentStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750374)

<a id="sym-750941"></a>

## FStateTreeViewModel::GetTargetStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 167 · prototype

```
UE_API const UStateTreeState * FStateTreeViewModel::GetTargetStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750375)

<a id="sym-750942"></a>

## FStateTreeViewModel::GetTargetParentStateFromTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 168 · prototype

```
UE_API const UStateTreeState * FStateTreeViewModel::GetTargetParentStateFromTransition(TNotNull<const FStateTreeTransition * > Transition) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750376)

<a id="sym-750943"></a>

## FStateTreeViewModel::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 171 · prototype

```
UE_API FStateTreeTransition & FStateTreeViewModel::AddTransition(TNotNull<UStateTreeState * > State,const EStateTreeTransitionTrigger InTrigger,const EStateTreeTransitionType InType,const UStateTreeState * InState=nullptr) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750377)

Комментарий исходника

```
Transition Manipulation
```

<a id="sym-750944"></a>

## FStateTreeViewModel::AddTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 172 · prototype

```
UE_API FStateTreeTransition & FStateTreeViewModel::AddTransition(TNotNull<UStateTreeState * > State,const EStateTreeTransitionTrigger InTrigger,const FGameplayTag InEventTag,const EStateTreeTransitionType InType,const UStateTreeState * InState=nullptr) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750379)

<a id="sym-750945"></a>

## FStateTreeViewModel::RemoveTransition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 173 · prototype

```
UE_API void FStateTreeViewModel::RemoveTransition(TNotNull<UStateTreeState * > State,const FGuid TransitionID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750381)

<a id="sym-750946"></a>

## FStateTreeViewModel::GetStateColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 176 · prototype

```
UE_API FLinearColor FStateTreeViewModel::GetStateColor(TNotNull<const UStateTreeState * > State,EStateTreeViewModelColorAdjustment ColorAdjustment=EStateTreeViewModelColorAdjustment::Normal) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750382)

Комментарий исходника

```
Color manipulation
```

<a id="sym-750947"></a>

## FStateTreeViewModel::GetHierarchyBasedHighlightColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 177 · prototype

```
UE_API FLinearColor FStateTreeViewModel::GetHierarchyBasedHighlightColor(TNotNull<const UStateTreeState * > State,EStateTreeViewModelColorAdjustment ColorAdjustment=EStateTreeViewModelColorAdjustment::Normal) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750383)

<a id="sym-750948"></a>

## FStateTreeViewModel::GetHierarchyBasedBackgroundColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 178 · prototype

```
UE_API FLinearColor FStateTreeViewModel::GetHierarchyBasedBackgroundColor(TNotNull<const UStateTreeState * > State,EStateTreeViewModelColorAdjustment ColorAdjustment=EStateTreeViewModelColorAdjustment::Normal) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750385)

<a id="sym-750949"></a>

## FStateTreeViewModel::GetColorAdjusted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 180 · prototype

```
UE_API FLinearColor FStateTreeViewModel::GetColorAdjusted(const FLinearColor & InColor,EStateTreeViewModelColorAdjustment ColorAdjustment) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750387)

<a id="sym-750950"></a>

## FStateTreeViewModel::GetSelectorIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 182 · prototype

```
UE_API const FSlateBrush * FStateTreeViewModel::GetSelectorIcon(TNotNull<const UStateTreeState * > State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750388)

<a id="sym-750951"></a>

## FStateTreeViewModel::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 183 · prototype

```
UE_API FText FStateTreeViewModel::GetNodeDescription(const FStateTreeEditorNode & Node,const EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750389)

<a id="sym-750952"></a>

## FStateTreeViewModel::DeleteNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 187 · prototype

```
UE_API void FStateTreeViewModel::DeleteNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750313)

Комментарий исходника

```
EditorNode and Transition manipulation
@todo: support ReplaceWith and Rename
```

<a id="sym-750953"></a>

## FStateTreeViewModel::DeleteAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 188 · prototype

```
UE_API void FStateTreeViewModel::DeleteAllNodes(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750315)

<a id="sym-750954"></a>

## FStateTreeViewModel::CopyNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 189 · prototype

```
UE_API void FStateTreeViewModel::CopyNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750317)

<a id="sym-750955"></a>

## FStateTreeViewModel::CopyAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 190 · prototype

```
UE_API void FStateTreeViewModel::CopyAllNodes(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750318)

<a id="sym-750956"></a>

## FStateTreeViewModel::PasteNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 191 · prototype

```
UE_API void FStateTreeViewModel::PasteNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750319)

<a id="sym-750957"></a>

## FStateTreeViewModel::PasteNodesToSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 192 · prototype

```
UE_API void FStateTreeViewModel::PasteNodesToSelectedStates()
```

[Разбор связанной реализации](symbols-0751.md#sym-750321)

<a id="sym-750958"></a>

## FStateTreeViewModel::PasteNodesToStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 193 · prototype

```
UE_API void FStateTreeViewModel::PasteNodesToStates(TConstArrayView<UStateTreeState * > States)
```

[Разбор связанной реализации](symbols-0751.md#sym-750322)

<a id="sym-750959"></a>

## FStateTreeViewModel::MoveNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 194 · prototype

```
UE_API void FStateTreeViewModel::MoveNode(TWeakObjectPtr<UStateTreeState> From,TWeakObjectPtr<UStateTreeState> To,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750323)

<a id="sym-750960"></a>

## FStateTreeViewModel::DuplicateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 195 · prototype

```
UE_API void FStateTreeViewModel::DuplicateNode(TWeakObjectPtr<UStateTreeState> State,const FGuid & ID)
```

[Разбор связанной реализации](symbols-0751.md#sym-750326)

<a id="sym-750961"></a>

## FStateTreeViewModel::NotifyAssetChangedExternally

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 198 · prototype

```
UE_API void FStateTreeViewModel::NotifyAssetChangedExternally() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750301)

Комментарий исходника

```
Force to update the view externally.
```

<a id="sym-750962"></a>

## FStateTreeViewModel::NotifyStatesChangedExternally

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 199 · prototype

```
UE_API void FStateTreeViewModel::NotifyStatesChangedExternally(const TSet<UStateTreeState * > & ChangedStates,const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750302)

<a id="sym-750963"></a>

## FStateTreeViewModel::HasBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 203 · prototype

```
UE_API bool FStateTreeViewModel::HasBreakpoint(FGuid ID,EStateTreeBreakpointType Type)
```

[Разбор связанной реализации](symbols-0751.md#sym-750288)

<a id="sym-750964"></a>

## FStateTreeViewModel::CanProcessBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 204 · prototype

```
UE_API bool FStateTreeViewModel::CanProcessBreakpoints() const
```

[Разбор связанной реализации](symbols-0751.md#sym-750289)

<a id="sym-750965"></a>

## FStateTreeViewModel::CanAddStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 205 · prototype

```
UE_API bool FStateTreeViewModel::CanAddStateBreakpoint(EStateTreeBreakpointType Type) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750290)

<a id="sym-750966"></a>

## FStateTreeViewModel::CanRemoveStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 206 · prototype

```
UE_API bool FStateTreeViewModel::CanRemoveStateBreakpoint(EStateTreeBreakpointType Type) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750291)

<a id="sym-750967"></a>

## FStateTreeViewModel::GetStateBreakpointCheckState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 207 · prototype

```
UE_API ECheckBoxState FStateTreeViewModel::GetStateBreakpointCheckState(EStateTreeBreakpointType Type) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750292)

<a id="sym-750968"></a>

## FStateTreeViewModel::HandleEnableStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 208 · prototype

```
UE_API void FStateTreeViewModel::HandleEnableStateBreakpoint(EStateTreeBreakpointType Type)
```

[Разбор связанной реализации](symbols-0751.md#sym-750293)

<a id="sym-750969"></a>

## FStateTreeViewModel::ToggleStateBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 209 · prototype

```
UE_API void FStateTreeViewModel::ToggleStateBreakpoints(TConstArrayView<TWeakObjectPtr<>> States,EStateTreeBreakpointType Type)
```

[Разбор связанной реализации](symbols-0751.md#sym-750285)

<a id="sym-750970"></a>

## FStateTreeViewModel::ToggleTaskBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 210 · prototype

```
UE_API void FStateTreeViewModel::ToggleTaskBreakpoint(FGuid ID,EStateTreeBreakpointType Type)
```

[Разбор связанной реализации](symbols-0751.md#sym-750286)

<a id="sym-750971"></a>

## FStateTreeViewModel::ToggleTransitionBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 211 · prototype

```
UE_API void FStateTreeViewModel::ToggleTransitionBreakpoint(TConstArrayView<TNotNull<const FStateTreeTransition * >> Transitions,ECheckBoxState ToggledState)
```

Реализация для этой записи пока не установлена.

<a id="sym-750972"></a>

## FStateTreeViewModel::FindStateAssociatedToBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 213 · prototype

```
UE_API UStateTreeState * FStateTreeViewModel::FindStateAssociatedToBreakpoint(FStateTreeDebuggerBreakpoint Breakpoint) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750294)

<a id="sym-750973"></a>

## FStateTreeViewModel::GetDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 215 · function

```
TSharedRef<FStateTreeDebugger> FStateTreeViewModel::GetDebugger() const
```

AST · строки 215–218

```
217 Возвращает Debugger
```

<a id="sym-750974"></a>

## FStateTreeViewModel::RemoveAllBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 220 · prototype

```
UE_API void FStateTreeViewModel::RemoveAllBreakpoints()
```

[Разбор связанной реализации](symbols-0751.md#sym-750299)

<a id="sym-750975"></a>

## FStateTreeViewModel::RefreshDebuggerBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 221 · prototype

```
UE_API void FStateTreeViewModel::RefreshDebuggerBreakpoints()
```

[Разбор связанной реализации](symbols-0751.md#sym-750300)

<a id="sym-750976"></a>

## FStateTreeViewModel::IsStateActiveInDebugger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 224 · prototype

```
UE_API bool FStateTreeViewModel::IsStateActiveInDebugger(const UStateTreeState & State) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750399)

<a id="sym-750977"></a>

## FStateTreeViewModel::GetOnAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 227 · function

```
FOnAssetChanged & FStateTreeViewModel::GetOnAssetChanged()
```

Границы Ctags · строки 227–230

```
229 Возвращает OnAssetChanged
```

<a id="sym-750978"></a>

## FStateTreeViewModel::GetOnStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 233 · function

```
FOnStatesChanged & FStateTreeViewModel::GetOnStatesChanged()
```

Границы Ctags · строки 233–236

```
235 Возвращает OnStatesChanged
```

<a id="sym-750979"></a>

## FStateTreeViewModel::GetOnStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 239 · function

```
FOnStateAdded & FStateTreeViewModel::GetOnStateAdded()
```

Границы Ctags · строки 239–242

```
241 Возвращает OnStateAdded
```

<a id="sym-750980"></a>

## FStateTreeViewModel::GetOnStatesRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 245 · function

```
FOnStatesRemoved & FStateTreeViewModel::GetOnStatesRemoved()
```

Границы Ctags · строки 245–248

```
247 Возвращает OnStatesRemoved
```

<a id="sym-750981"></a>

## FStateTreeViewModel::GetOnStatesMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 251 · function

```
FOnStatesMoved & FStateTreeViewModel::GetOnStatesMoved()
```

Границы Ctags · строки 251–254

```
253 Возвращает OnStatesMoved
```

<a id="sym-750982"></a>

## FStateTreeViewModel::GetOnStateNodesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 257 · function

```
FOnStateNodesChanged & FStateTreeViewModel::GetOnStateNodesChanged()
```

Границы Ctags · строки 257–260

```
259 Возвращает OnStateNodesChanged
```

<a id="sym-750983"></a>

## FStateTreeViewModel::GetOnSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 263 · function

```
FOnSelectionChanged & FStateTreeViewModel::GetOnSelectionChanged()
```

Границы Ctags · строки 263–266

```
265 Возвращает OnSelectionChanged
```

<a id="sym-750984"></a>

## FStateTreeViewModel::GetOnBringNodeToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 268 · function

```
FOnBringNodeToFocus & FStateTreeViewModel::GetOnBringNodeToFocus()
```

Границы Ctags · строки 268–271

```
270 Возвращает OnBringNodeToFocus
```

<a id="sym-750985"></a>

## FStateTreeViewModel::GetOnBringBindingPathToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 273 · function

```
FOnBringBindingPathToFocus & FStateTreeViewModel::GetOnBringBindingPathToFocus()
```

Границы Ctags · строки 273–276

```
275 Возвращает OnBringBindingPathToFocus
```

<a id="sym-750986"></a>

## FStateTreeViewModel::GetTransitionViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 279 · function

```
FStateTreeTransitionViewModel & FStateTreeViewModel::GetTransitionViewModel()
```

Границы Ctags · строки 279–282

```
281 Возвращает TransitionViewModel
```

<a id="sym-750987"></a>

## FStateTreeViewModel::GetTransitionViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 284 · function

```
const FStateTreeTransitionViewModel & FStateTreeViewModel::GetTransitionViewModel() const
```

Границы Ctags · строки 284–287

```
286 Возвращает TransitionViewModel
```

<a id="sym-750988"></a>

## FStateTreeViewModel::GetExpandedStatesRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 290 · prototype

```
UE_API void FStateTreeViewModel::GetExpandedStatesRecursive(UStateTreeState * State,TSet<TWeakObjectPtr<UStateTreeState>> & ExpandedStates)
```

[Разбор связанной реализации](symbols-0751.md#sym-750339)

<a id="sym-750989"></a>

## FStateTreeViewModel::MoveSelectedStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 292 · prototype

```
UE_API void FStateTreeViewModel::MoveSelectedStates(UStateTreeState * TargetState,const EStateTreeViewModelInsert RelativeLocation)
```

[Разбор связанной реализации](symbols-0751.md#sym-750390)

<a id="sym-750990"></a>

## FStateTreeViewModel::PasteStatesAsChildrenFromText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 294 · prototype

```
UE_API void FStateTreeViewModel::PasteStatesAsChildrenFromText(const FString & TextToImport,UStateTreeState * ParentState,const int32 IndexToInsertAt)
```

[Разбор связанной реализации](symbols-0751.md#sym-750349)

<a id="sym-750991"></a>

## FStateTreeViewModel::HandleIdentifierChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 296 · prototype

```
UE_API void FStateTreeViewModel::HandleIdentifierChanged(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0751.md#sym-750284)

<a id="sym-750992"></a>

## FStateTreeViewModel::BindToDebuggerDelegates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 298 · prototype

```
UE_API void FStateTreeViewModel::BindToDebuggerDelegates()
```

[Разбор связанной реализации](symbols-0751.md#sym-750392)

<a id="sym-750993"></a>

## FStateTreeViewModel::PasteNodesToState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 300 · prototype

```
UE_API void FStateTreeViewModel::PasteNodesToState(TNotNull<UStateTreeEditorData * > InEditorData,TNotNull<UStateTreeState * > InState,UE::StateTreeEditor::FClipboardEditorData & InProcessedClipboard)
```

[Разбор связанной реализации](symbols-0751.md#sym-750394)

<a id="sym-750994"></a>

## FStateTreeViewModel::HandleBreakpointsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 307 · prototype

```
UE_API void FStateTreeViewModel::HandleBreakpointsChanged(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750297)

<a id="sym-750995"></a>

## FStateTreeViewModel::HandlePostCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Public/StateTreeViewModel.h, строка 308 · prototype

```
UE_API void FStateTreeViewModel::HandlePostCompile(const UStateTree & StateTree)
```

[Разбор связанной реализации](symbols-0751.md#sym-750298)

<a id="sym-750996"></a>

## UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Internal/StateTreeDelegatesInternal.h, строка 19 · prototype

```
UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam(FOnStateTreeAssetLoaded,TNotNull<UStateTree * >)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeAssetLoaded,TNotNull<UStateTree * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750997"></a>

## UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Internal/StateTreeDelegatesInternal.h, строка 22 · prototype

```
UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam(FOnStateTreeEditorBindingUpdated,TNotNull<UStateTreeEditorData * >)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeEditorBindingUpdated,TNotNull<UStateTreeEditorData * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750998"></a>

## UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Internal/StateTreeDelegatesInternal.h, строка 27 · prototype

```
UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam(FOnCompileIfChanged,TNotNull<UStateTree * >)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCompileIfChanged,TNotNull<UStateTree * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-750999"></a>

## UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Internal/StateTreeDelegatesInternal.h, строка 31 · prototype

```
UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam(FOnStateTreeMarkedDirty,TNotNull<UStateTree * >)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeMarkedDirty,TNotNull<UStateTree * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-751000"></a>

## UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Internal/StateTreeDelegatesInternal.h, строка 39 · prototype

```
UE::StateTree::Delegates::Private::DECLARE_DELEGATE_OneParam(FOnAppendToClassSchema,FAppendToClassSchemaContext &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAppendToClassSchema,FAppendToClassSchemaContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

