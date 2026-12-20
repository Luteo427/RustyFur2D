# Записи 865001–866000

[По модулям](README.md) · [Предыдущий том](symbols-0865.md) · [Следующий том](symbols-0867.md)

<a id="sym-865001"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 90 · function

```
UDMXControlConsoleData * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleData() const
```

AST · строки 90–93

```
92 Возвращает ControlConsole ? ControlConsole->GetControlConsoleData() : nullptr
```

<a id="sym-865002"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 95 · function

```
UDMXControlConsoleEditorData * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleEditorData() const
```

AST · строки 95–98

```
97 Возвращает ControlConsole ? Cast<UDMXControlConsoleEditorData>(ControlConsole->ControlConsoleEditorData) : nullptr
```

<a id="sym-865003"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 100 · function

```
UDMXControlConsoleEditorLayouts * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleLayouts() const
```

AST · строки 100–103

```
102 Возвращает ControlConsole ? Cast<UDMXControlConsoleEditorLayouts>(ControlConsole->ControlConsoleEditorLayouts) : nullptr
```

<a id="sym-865004"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 105 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements()
```

AST · строки 105–224

```
107 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
108 Если (!ControlConsoleLayouts || !EditorModel)
110   Завершает вызов без значения
113 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
114 Если (!ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
116   Завершает вызов без значения
119 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
120 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
121 Если (SelectedFaderGroupControllersObjects.IsEmpty())
123   Завершает вызов без значения
126 Объявляет — const FScopedTransaction RemoveAllSelectedElementsTransaction(LOCTEXT("RemoveAllSelectedElementsTransaction", "Selected Elements removed"));
129 Перебор — for (const TWeakObjectPtr<UObject>& SelectedFaderGroupControllerObject : SelectedFaderGroupControllersObjects)
131   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectedFaderGroupControllerObject);
132   Если (!SelectedFaderGroupController)
134     Переходит к следующей итерации — continue;
138   Объявляет — TArray<UDMXControlConsoleElementController*> SelectedElementControllersFromController = SelectionHandler->GetSelectedElementControllersFromFaderGroupController(SelectedFaderGroupController);
139   Объявляет — TArray<UDMXControlConsoleElementController*> AllElementControllers = SelectedFaderGroupController->GetAllElementControllers();
140   Объявляет — const auto RemoveMatrixCellControllersLambda = [](UDMXControlConsoleElementController* ElementController) { return IsValid(Cast<UDMXControlConsoleMatrixCellController>(ElementController)); };
146   Вызывает SelectedElementControllersFromController.RemoveAll(RemoveMatrixCellControllersLambda)
147   Вызывает AllElementControllers.RemoveAll(RemoveMatrixCellControllersLambda)
149   Объявляет — const bool bRemoveController = SelectedElementControllersFromController.IsEmpty() || SelectedElementControllersFromController.Num() == AllElementControllers.Num();
153   Если (!bRemoveController)
155     Переходит к следующей итерации — continue;
159   Если (SelectedFaderGroupControllersObjects.Num() == 1)
161     Вызывает SelectionHandler->ReplaceInSelection(SelectedFaderGroupController)
164   Объявляет — constexpr bool bNotifySelectedFaderGroupControllerChange = false;
165   Вызывает SelectionHandler->RemoveFromSelection(SelectedFaderGroupController, bNotifySelectedFaderGroupControllerChange)
168   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = SelectedFaderGroupController->GetFaderGroups();
169   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
171     Если (FaderGroup.IsValid() && !FaderGroup->HasFixturePatch())
173       Вызывает FaderGroup->Destroy()
177   Вызывает SelectedFaderGroupController->PreEditChange(nullptr)
178   Вызывает SelectedFaderGroupController->Destroy()
179   Вызывает SelectedFaderGroupController->PostEditChange()
181   Вызывает ActiveLayout->PreEditChange(nullptr)
182   Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(SelectedFaderGroupController)
183   Вызывает ActiveLayout->PostEditChange()
187 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedElementControllers = SelectionHandler->GetSelectedElementControllers();
188 Если (!SelectedElementControllers.IsEmpty())
190   Перебор — for (const TWeakObjectPtr<UObject>& SelectedElementControllerObject : SelectedElementControllers)
192     Объявляет — UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedElementControllerObject);
193     Если (!SelectedElementController || SelectedElementController->GetOwnerFaderGroupControllerChecked().HasFixturePatch())
195       Переходит к следующей итерации — continue;
199     Если (SelectedElementControllers.Num() == 1)
201       Вызывает SelectionHandler->ReplaceInSelection(SelectedElementController)
204     Объявляет — constexpr bool bNotifyFaderSelectionChange = false;
205     Вызывает SelectionHandler->RemoveFromSelection(SelectedElementController, bNotifyFaderSelectionChange)
208     Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = SelectedElementController->GetElements();
209     Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
211       Если (Element && !Element->GetOwnerFaderGroupChecked().HasFixturePatch())
213         Вызывает Element->Destroy()
217     Вызывает SelectedElementController->PreEditChange(nullptr)
218     Вызывает SelectedElementController->Destroy()
219     Вызывает SelectedElementController->PostEditChange()
223 Вызывает SelectionHandler->RemoveInvalidObjectsFromSelection()
```

<a id="sym-865005"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements::__anon035921b70102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 142 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements::__anon035921b70102(UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — []
143 Возвращает IsValid(Cast<UDMXControlConsoleMatrixCellController>(ElementController))
```

<a id="sym-865006"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 226 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ClearAll()
```

AST · строки 226–274

```
228 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
229 Если (!ensureMsgf(ControlConsoleLayouts, TEXT("Invalid control console layouts, cannot clear the active layout correctly.")))
231   Завершает вызов без значения
234 Если (!ensureMsgf(EditorModel, TEXT("Invalid control console editor model, cannot clear the active layout correctly.")))
236   Завершает вызов без значения
239 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
240 Вызывает SelectionHandler->ClearSelection()
242 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
243 Если (!ActiveLayout)
245   Завершает вызов без значения
248 Объявляет — const FScopedTransaction ClearAllTransaction(LOCTEXT("ClearAllTransaction", "Clear All"));
249 Вызывает ActiveLayout->PreEditChange(nullptr)
251 Объявляет — constexpr bool bClearPatchedControllers = true;
252 Объявляет — bool bClearUnpatchedControllers = true;
253 Вызывает ActiveLayout->ClearAll(bClearPatchedControllers, bClearUnpatchedControllers)
254 Если (ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
256   Записывает в bClearUnpatchedControllers значение false
257   Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutBase*> UserLayouts = ControlConsoleLayouts->GetUserLayouts();
258   Перебор — for (UDMXControlConsoleEditorGlobalLayoutBase* UserLayout : UserLayouts)
260     Вызывает UserLayout->PreEditChange(nullptr)
261     Вызывает UserLayout->ClearAll(bClearPatchedControllers, bClearUnpatchedControllers)
262     Вызывает UserLayout->PostEditChange()
265   Если (UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData())
267     Вызывает ControlConsoleData->PreEditChange(nullptr)
268     Объявляет — constexpr bool bClearPatchedFaderGroups = true;
269     Вызывает ControlConsoleData->Clear(bClearPatchedFaderGroups)
270     Вызывает ControlConsoleData->PostEditChange()
273 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865007"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 276 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToDefault()
```

AST · строки 276–323

```
278 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
279 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
280 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid layout, cannot reset to zero correctly.")))
282   Завершает вызов без значения
285 Объявляет — const FScopedTransaction ResetToDefaultTransaction(LOCTEXT("ResetToDefaultTransaction", "Reset to default"));
286 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
287 Перебор — for (const UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
289   Если (!FaderGroupController)
291     Переходит к следующей итерации — continue;
294   Объявляет — const TArray<UDMXControlConsoleElementController*> ElementControllers = FaderGroupController->GetAllElementControllers();
295   Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
297     Если (!ElementController)
299       Переходит к следующей итерации — continue;
302     Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = ElementController->GetFaders();
303     Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
305       Если (!Fader)
307         Переходит к следующей итерации — continue;
310       Вызывает Fader->Modify()
313     Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetValuePropertyName()))
314     Вызывает ElementController->ResetToDefault()
315     Вызывает ElementController->PostEditChange()
319 Если (TabManager.IsValid())
321   Вызывает FSlateApplication::Get().SetUserFocus(0, TabManager->GetOwnerTab())
```

<a id="sym-865008"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToZero

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 325 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToZero()
```

AST · строки 325–372

```
327 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
328 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
329 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid layout, cannot reset to zero correctly.")))
331   Завершает вызов без значения
334 Объявляет — const FScopedTransaction ResetToZeroTransaction(LOCTEXT("ResetToZeroTransaction", "Reset to zero"));
335 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
336 Перебор — for (const UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
338   Если (!FaderGroupController)
340     Переходит к следующей итерации — continue;
343   Объявляет — const TArray<UDMXControlConsoleElementController*> ElementControllers = FaderGroupController->GetAllElementControllers();
344   Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
346     Если (!ElementController)
348       Переходит к следующей итерации — continue;
351     Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = ElementController->GetFaders();
352     Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
354       Если (!Fader)
356         Переходит к следующей итерации — continue;
359       Вызывает Fader->Modify()
362     Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetValuePropertyName()))
363     Вызывает ElementController->SetValue(0.f)
364     Вызывает ElementController->PostEditChange()
368 Если (TabManager.IsValid())
370   Вызывает FSlateApplication::Get().SetUserFocus(0, TabManager->GetOwnerTab())
```

<a id="sym-865009"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::Reload

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 374 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::Reload()
```

AST · строки 374–390

```
377 Если (GIsPlayInEditorWorld)
379   Объявляет — FNotificationInfo Notification(LOCTEXT("CannotReloadAssetInPIE", "Assets cannot be reloaded while in PIE."));
380   Записывает в Notification.ExpireDuration значение 3.0f
381   Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
382   Завершает вызов без значения
385 Если (ControlConsole)
387   Объявляет — const TArray<UPackage*> PackagesToReload({ ControlConsole->GetOutermost() });
388   Вызывает UPackageTools::ReloadPackages(PackagesToReload)
```

<a id="sym-865010"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ShowCompactEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 392 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ShowCompactEditor()
```

AST · строки 392–413

```
394 Объявляет — const FDMXControlConsoleEditorModule& EditorModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
395 Если (const TSharedPtr<SDockTab> CompactEditorTab = EditorModule.GetCompactEditorTab())
398   Если (CompactEditorTab->GetTabManagerPtr() == GetTabManager())
400     Вызывает CompactEditorTab->RequestCloseTab()
404 Если (ControlConsole)
406   Записывает в bSwitchingToCompactEditor значение true
408   Вызывает CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
410   Объявляет — UDMXControlConsoleCompactEditorModel* CompactEditorModel = GetMutableDefault<UDMXControlConsoleCompactEditorModel>();
411   Вызывает CompactEditorModel->SetControlConsole(ControlConsole)
```

<a id="sym-865011"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::RegisterTabSpawners

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 415 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 415–446

```
417 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_ControlConsoleEditor", "DMX Control Console Editor"))
418 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
420 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
422 Вызывает InTabManager->RegisterTabSpawner(DMXLibraryViewTabID, FOnSpawnTab::CreateSP(this, &FDMXControlConsoleEditorToolkit::SpawnTab_DMXLibraryView)) .SetDisplayName(LOCTEXT("Tab_DMXLibraryView", "DMX Library")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.DMXLibrary"))
427 Вызывает InTabManager->RegisterTabSpawner(LayoutViewTabID, FOnSpawnTab::CreateSP(this, &FDMXControlConsoleEditorToolkit::SpawnTab_LayoutView)) .SetDisplayName(LOCTEXT("Tab_LayoutView", "Layout Editor")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.TabIcon"))
432 Вызывает InTabManager->RegisterTabSpawner(DetailsViewTabID, FOnSpawnTab::CreateSP(this, &FDMXControlConsoleEditorToolkit::SpawnTab_DetailsView)) .SetDisplayName(LOCTEXT("Tab_EditorView", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Details"))
437 Вызывает InTabManager->RegisterTabSpawner(FiltersViewTabID, FOnSpawnTab::CreateSP(this, &FDMXControlConsoleEditorToolkit::SpawnTab_FiltersView)) .SetDisplayName(LOCTEXT("Tab_FiltersView", "Filters")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Filter"))
442 Вызывает InTabManager->RegisterTabSpawner(CueStackViewTabID, FOnSpawnTab::CreateSP(this, &FDMXControlConsoleEditorToolkit::SpawnTab_CueStackView)) .SetDisplayName(LOCTEXT("Tab_CueStackView", "Cue Stack")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.CueStack"))
```

<a id="sym-865012"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 448 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 448–457

```
450 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
452 Вызывает InTabManager->UnregisterTabSpawner(DMXLibraryViewTabID)
453 Вызывает InTabManager->UnregisterTabSpawner(LayoutViewTabID)
454 Вызывает InTabManager->UnregisterTabSpawner(DetailsViewTabID)
455 Вызывает InTabManager->UnregisterTabSpawner(FiltersViewTabID)
456 Вызывает InTabManager->UnregisterTabSpawner(CueStackViewTabID)
```

<a id="sym-865013"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetDefaultTabIcon

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 459 · function

```
const FSlateBrush * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetDefaultTabIcon() const
```

AST · строки 459–462

```
461 Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.TabIcon")
```

<a id="sym-865014"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetBaseToolkitName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 464 · function

```
FText UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "DMX Control Console". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает LOCTEXT("AppLabel", "DMX Control Console")
```

<a id="sym-865015"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetToolkitFName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 469 · function

```
FName UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DMXControlConsole". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает FName("DMXControlConsole")
```

<a id="sym-865016"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 474 · function

```
FString UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 474–477

```
476 Возвращает LOCTEXT("WorldCentricTabPrefix", "DMX Control Console ").ToString()
```

<a id="sym-865017"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 479 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 479–484

```
481 Вызывает Collector.AddReferencedObject(EditorModel)
482 Вызывает Collector.AddReferencedObject(ControlConsole)
483 Вызывает Collector.AddReferencedObject(PlayMenuModel)
```

<a id="sym-865018"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetReferencerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 486 · function

```
FString UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXControlConsoleEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает TEXT("FDMXControlConsoleEditorToolkit")
```

<a id="sym-865019"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitializeInternal

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 491 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitializeInternal(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const FGuid & MessageLogGuid)
```

AST · строки 491–552

```
493 Объявляет — const UDMXControlConsoleData* ControlConsoleData = ControlConsole ? ControlConsole->GetControlConsoleData() : nullptr;
494 Если (!ControlConsole || !ControlConsoleData)
496   Завершает вызов без значения
499 Записывает в bStopSendingDMXOnDestruct значение !ControlConsoleData->IsSendingDMX()
501 Вызывает ExtendToolbar()
502 Вызывает GenerateInternalViews()
504 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_ControlConsole_Layout_2.5") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(DMXLibraryViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.2f) ) ->Split ( FTabManager::NewStack() ->AddTab(LayoutViewTabID, ETabState::OpenedTab) ->SetSizeCoefficient(.6f) ) ->Split ( FTabManager::NewStack() ->AddTab(DetailsViewTabID, ETabState::SidebarTab, ESidebarLocation::Right, .2f) ->SetSizeCoefficient(.2f) ) ->Split ( FTabManager::NewStack() ->AddTab(CueStackViewTabID, ETabState::SidebarTab, ESidebarLocation::Right, .2f) ->SetSizeCoefficient(.2f) ) ->Split ( FTabManager::NewStack() ->AddTab(FiltersViewTabID, ETabState::SidebarTab, ESidebarLocation::Right, .1f) ->SetSizeCoefficient(.1f) ) ) );
545 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
546 Объявляет — const bool bCreateDefaultToolbar = true;
547 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FDMXControlConsoleEditorModule::ControlConsoleEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ControlConsole)
550 Вызывает SetupCommands()
551 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-865020"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateInternalViews

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 554 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateInternalViews()
```

AST · строки 554–561

```
556 Вызывает GenerateDMXLibraryView()
557 Вызывает GenerateLayoutView()
558 Вызывает GenerateDetailsView()
559 Вызывает GenerateFiltersView()
560 Вызывает GenerateCueStackView()
```

<a id="sym-865021"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDMXLibraryView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 563 · function

```
TSharedRef<SDMXControlConsoleEditorDMXLibraryView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDMXLibraryView()
```

AST · строки 563–571

```
565 Если (!DMXLibraryView.IsValid())
567   Записывает в DMXLibraryView значение SNew(SDMXControlConsoleEditorDMXLibraryView, EditorModel)
570 Возвращает DMXLibraryView.ToSharedRef()
```

<a id="sym-865022"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateLayoutView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 573 · function

```
TSharedRef<SDMXControlConsoleEditorLayoutView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateLayoutView()
```

AST · строки 573–581

```
575 Если (!LayoutView.IsValid())
577   Записывает в LayoutView значение SNew(SDMXControlConsoleEditorLayoutView, EditorModel)
580 Возвращает LayoutView.ToSharedRef()
```

<a id="sym-865023"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDetailsView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 583 · function

```
TSharedRef<SDMXControlConsoleEditorDetailsView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDetailsView()
```

AST · строки 583–591

```
585 Если (!DetailsView.IsValid())
587   Записывает в DetailsView значение SNew(SDMXControlConsoleEditorDetailsView, EditorModel)
590 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-865024"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateFiltersView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 593 · function

```
TSharedRef<SDMXControlConsoleEditorFiltersView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateFiltersView()
```

AST · строки 593–601

```
595 Если (!FiltersView.IsValid())
597   Записывает в FiltersView значение SNew(SDMXControlConsoleEditorFiltersView, Toolbar, EditorModel)
600 Возвращает FiltersView.ToSharedRef()
```

<a id="sym-865025"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateCueStackView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 603 · function

```
TSharedRef<SDMXControlConsoleEditorCueStackView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateCueStackView()
```

AST · строки 603–611

```
605 Если (!CueStackView.IsValid() && CueStackModel.IsValid())
607   Записывает в CueStackView значение SNew(SDMXControlConsoleEditorCueStackView, CueStackModel)
610 Возвращает CueStackView.ToSharedRef()
```

<a id="sym-865026"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DMXLibraryView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 613 · function

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DMXLibraryView(const FSpawnTabArgs & Args)
```

AST · строки 613–624

```
615 Вызывает check(Args.GetTabId() == DMXLibraryViewTabID)
617 Объявляет — const TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("DMXLibraryViewTabID", "DMX Library")) [ DMXLibraryView.ToSharedRef() ];
623 Возвращает SpawnedTab
```

<a id="sym-865027"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_LayoutView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 626 · function

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_LayoutView(const FSpawnTabArgs & Args)
```

AST · строки 626–637

```
628 Вызывает check(Args.GetTabId() == LayoutViewTabID)
630 Объявляет — const TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("LayoutViewTabID", "Layout Editor")) [ LayoutView.ToSharedRef() ];
636 Возвращает SpawnedTab
```

<a id="sym-865028"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DetailsView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 639 · function

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DetailsView(const FSpawnTabArgs & Args)
```

AST · строки 639–650

```
641 Вызывает check(Args.GetTabId() == DetailsViewTabID)
643 Объявляет — const TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("DetailsViewTabID", "Details")) [ DetailsView.ToSharedRef() ];
649 Возвращает SpawnedTab
```

<a id="sym-865029"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_FiltersView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 652 · function

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_FiltersView(const FSpawnTabArgs & Args)
```

AST · строки 652–663

```
654 Вызывает check(Args.GetTabId() == FiltersViewTabID)
656 Объявляет — const TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("FiltersViewTabID", "Filters")) [ FiltersView.ToSharedRef() ];
662 Возвращает SpawnedTab
```

<a id="sym-865030"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_CueStackView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 665 · function

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_CueStackView(const FSpawnTabArgs & Args)
```

AST · строки 665–676

```
667 Вызывает check(Args.GetTabId() == CueStackViewTabID)
669 Объявляет — const TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("CueStackViewTabID", "Cue Stack")) [ CueStackView.ToSharedRef() ];
675 Возвращает SpawnedTab
```

<a id="sym-865031"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SetupCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 678 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::SetupCommands()
```

AST · строки 678–720

```
680 Вызывает GetToolkitCommands()->MapAction ( FDMXControlConsoleEditorCommands::Get().RemoveElements, FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements) )
686 Вызывает GetToolkitCommands()->MapAction ( FDMXControlConsoleEditorCommands::Get().ClearAll, FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolkit::ClearAll) )
692 Вызывает GetToolkitCommands()->MapAction ( FDMXControlConsoleEditorCommands::Get().ResetToDefault, FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolkit::ResetToDefault) )
698 Вызывает GetToolkitCommands()->MapAction ( FDMXControlConsoleEditorCommands::Get().ResetToZero, FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolkit::ResetToZero) )
704 Вызывает GetToolkitCommands()->MapAction ( FDMXControlConsoleEditorCommands::Get().Reload, FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolkit::Reload) )
710 Если (EditorModel)
712   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
713   Объявляет — constexpr bool bSelectOnlyVisible = true;
714   Вызывает GetToolkitCommands()->MapAction ( FDMXControlConsoleEditorCommands::Get().SelectAll, FExecuteAction::CreateSP(SelectionHandler, &FDMXControlConsoleEditorSelection::SelectAll, bSelectOnlyVisible) )
```

<a id="sym-865032"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ExtendToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 722 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ExtendToolbar()
```

AST · строки 722–735

```
724 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(GetToolMenuToolbarName());
725 Если (ensureMsgf(ToolMenu && PlayMenuModel, TEXT("Cannot find tool menu or play menu model for control console toolkit. Cannot build play menu.")))
727   Вызывает PlayMenuModel->CreatePlayMenu(*ToolMenu)
730 Записывает в Toolbar значение MakeShared<FDMXControlConsoleEditorToolbar>(SharedThis(this))
732 Объявляет — const TSharedRef<FExtender> ToolbarExtender = MakeShareable(new FExtender);
733 Вызывает Toolbar->BuildToolbar(ToolbarExtender)
734 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-865033"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::FDMXControlConsoleEditorToolkit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 40 · prototype

```
UE::DMX::Private::FDMXControlConsoleEditorToolkit::FDMXControlConsoleEditorToolkit()
```

[Разбор связанной реализации](symbols-0865.md#sym-864998)

<a id="sym-865034"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::~FDMXControlConsoleEditorToolkit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 41 · prototype

```
UE::DMX::Private::FDMXControlConsoleEditorToolkit::~FDMXControlConsoleEditorToolkit()
```

[Разбор связанной реализации](symbols-0865.md#sym-864999)

<a id="sym-865035"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitControlConsoleEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 50 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitControlConsoleEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXControlConsole * InControlConsole)
```

[Разбор связанной реализации](symbols-0865.md#sym-865000)

Комментарий исходника

```
Edits the specified control console object.

@param Mode The tool kit mode.
@param InitToolkitHost
@param ObjectToEdit The control console object to edit.
```

<a id="sym-865036"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 53 · function

```
UDMXControlConsole * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsole() const
```

AST · строки 53–53

```
53 Возвращает ControlConsole
```

<a id="sym-865037"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 56 · prototype

```
UDMXControlConsoleData * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleData() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865001)

Комментарий исходника

```
Returns the edited Control Console Data
```

<a id="sym-865038"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 59 · prototype

```
UDMXControlConsoleEditorData * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleEditorData() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865002)

Комментарий исходника

```
Returns the edited Control Console Editor Data
```

<a id="sym-865039"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 62 · prototype

```
UDMXControlConsoleEditorLayouts * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleLayouts() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865003)

Комментарий исходника

```
Returns the edited Control Console Layouts
```

<a id="sym-865040"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleCueStackModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 65 · function

```
TSharedPtr<FDMXControlConsoleCueStackModel> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleCueStackModel() const
```

AST · строки 65–65

```
65 Возвращает CueStackModel
```

<a id="sym-865041"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleEditorModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 68 · function

```
UDMXControlConsoleEditorModel * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetControlConsoleEditorModel() const
```

AST · строки 68–68

```
68 Возвращает EditorModel
```

<a id="sym-865042"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 71 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::RemoveAllSelectedElements()
```

[Разбор связанной реализации](symbols-0866.md#sym-865004)

Комментарий исходника

```
Removes all selected elements from DMX Control Console
```

<a id="sym-865043"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 74 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ClearAll()
```

[Разбор связанной реализации](symbols-0866.md#sym-865006)

Комментарий исходника

```
Clears the DMX Control Console and all its elements
```

<a id="sym-865044"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 77 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToDefault()
```

[Разбор связанной реализации](symbols-0866.md#sym-865007)

Комментарий исходника

```
Resets all the elements in the Control Console to their default values
```

<a id="sym-865045"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToZero

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 80 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ResetToZero()
```

[Разбор связанной реализации](symbols-0866.md#sym-865008)

Комментарий исходника

```
Resets all the elements in the Control Console to zero
```

<a id="sym-865046"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::Reload

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 83 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::Reload()
```

[Разбор связанной реализации](symbols-0866.md#sym-865009)

Комментарий исходника

```
Reloads the Control Console asset from the disk
```

<a id="sym-865047"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ShowCompactEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 86 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ShowCompactEditor()
```

[Разбор связанной реализации](symbols-0866.md#sym-865010)

Комментарий исходника

```
Closes this editor and presents the compact editor instead
```

<a id="sym-865048"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::RegisterTabSpawners

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 105 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0866.md#sym-865011)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-865049"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 106 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0866.md#sym-865012)

<a id="sym-865050"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetDefaultTabIcon

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 107 · prototype

```
const FSlateBrush * UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865013)

<a id="sym-865051"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetBaseToolkitName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 111 · prototype

```
FText UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865014)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-865052"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetToolkitFName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 112 · prototype

```
FName UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865015)

<a id="sym-865053"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetWorldCentricTabColorScale

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 113 · function

```
FLinearColor UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-865054"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetWorldCentricTabPrefix

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 114 · prototype

```
FString UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865016)

<a id="sym-865055"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 118 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0866.md#sym-865017)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-865056"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetReferencerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 119 · prototype

```
FString UE::DMX::Private::FDMXControlConsoleEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865018)

<a id="sym-865057"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitializeInternal

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 124 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitializeInternal(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const FGuid & MessageLogGuid)
```

[Разбор связанной реализации](symbols-0866.md#sym-865019)

Комментарий исходника

```
Internally initializes the toolkit
```

<a id="sym-865058"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateInternalViews

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 127 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateInternalViews()
```

[Разбор связанной реализации](symbols-0866.md#sym-865020)

Комментарий исходника

```
Generates all the views of the asset toolkit
```

<a id="sym-865059"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDMXLibraryView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 130 · prototype

```
TSharedRef<SDMXControlConsoleEditorDMXLibraryView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDMXLibraryView()
```

[Разбор связанной реализации](symbols-0866.md#sym-865021)

Комментарий исходника

```
Generates the DMX Library View for this Control Console instance
```

<a id="sym-865060"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateLayoutView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 133 · prototype

```
TSharedRef<SDMXControlConsoleEditorLayoutView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateLayoutView()
```

[Разбор связанной реализации](symbols-0866.md#sym-865022)

Комментарий исходника

```
Generates the Layout View for this Control Console instance
```

<a id="sym-865061"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDetailsView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 136 · prototype

```
TSharedRef<SDMXControlConsoleEditorDetailsView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateDetailsView()
```

[Разбор связанной реализации](symbols-0866.md#sym-865023)

Комментарий исходника

```
Generates the Details View for this Control Console instance
```

<a id="sym-865062"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateFiltersView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 139 · prototype

```
TSharedRef<SDMXControlConsoleEditorFiltersView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateFiltersView()
```

[Разбор связанной реализации](symbols-0866.md#sym-865024)

Комментарий исходника

```
Generates the Filters View for this Control Console instance
```

<a id="sym-865063"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateCueStackView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 142 · prototype

```
TSharedRef<SDMXControlConsoleEditorCueStackView> UE::DMX::Private::FDMXControlConsoleEditorToolkit::GenerateCueStackView()
```

[Разбор связанной реализации](symbols-0866.md#sym-865025)

Комментарий исходника

```
Generates the Cue Stack View for this Control Console instance
```

<a id="sym-865064"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DMXLibraryView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 145 · prototype

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DMXLibraryView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0866.md#sym-865026)

Комментарий исходника

```
Spawns the DMX Library View
```

<a id="sym-865065"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_LayoutView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 148 · prototype

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_LayoutView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0866.md#sym-865027)

Комментарий исходника

```
Spawns the Layout View
```

<a id="sym-865066"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DetailsView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 151 · prototype

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_DetailsView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0866.md#sym-865028)

Комментарий исходника

```
Spawns the Details View
```

<a id="sym-865067"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_FiltersView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 154 · prototype

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_FiltersView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0866.md#sym-865029)

Комментарий исходника

```
Spawns the Filters View
```

<a id="sym-865068"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_CueStackView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 157 · prototype

```
TSharedRef<SDockTab> UE::DMX::Private::FDMXControlConsoleEditorToolkit::SpawnTab_CueStackView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0866.md#sym-865030)

Комментарий исходника

```
Spawns the Cue Stack View
```

<a id="sym-865069"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::SetupCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 160 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0866.md#sym-865031)

Комментарий исходника

```
Setups the asset toolkit's commands
```

<a id="sym-865070"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::ExtendToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.h, строка 163 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0866.md#sym-865032)

Комментарий исходника

```
Extends the asset toolkit's toolbar
```

<a id="sym-865071"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::~SDMXControlConsoleCompactEditorView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 37 · function

```
UE::DMX::Private::SDMXControlConsoleCompactEditorView::~SDMXControlConsoleCompactEditorView()
```

AST · строки 37–44

```
39 Объявляет — UDMXControlConsoleData* ControlConsoleData = ControlConsole ? ControlConsole->GetControlConsoleData() : nullptr;
40 Если (ControlConsoleData && ControlConsoleData->IsSendingDMX() && bStopSendingDMXOnDestruct)
42   Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-865072"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 46 · function

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::Construct(const FArguments & InArgs)
```

AST · строки 46–146

```
48 Объявляет — UDMXControlConsoleCompactEditorModel* CompactEditorModel = GetMutableDefault<UDMXControlConsoleCompactEditorModel>();
49 Записывает в ControlConsole значение CompactEditorModel->LoadControlConsoleSynchronous()
50 Объявляет — const UDMXControlConsoleData* ControlConsoleData = ControlConsole ? ControlConsole->GetControlConsoleData() : nullptr;
52 Если (ControlConsole && ControlConsoleData)
54   Записывает в bStopSendingDMXOnDestruct значение !ControlConsoleData->IsSendingDMX()
56   Записывает в EditorModel значение NewObject<UDMXControlConsoleEditorModel>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
57   Вызывает EditorModel->Initialize(ControlConsole)
60   Вызывает SetupCommands()
62   Записывает в PlayMenuModel значение NewObject<UDMXControlConsoleEditorPlayMenuModel>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
63   Вызывает PlayMenuModel->Initialize(ControlConsole, CommandList.ToSharedRef())
65   Записывает в CueStackModel значение MakeShared<FDMXControlConsoleCueStackModel>(ControlConsole)
67   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Compact Editor toolbar section + SHorizontalBox::Slot() .FillWidth(1.0) [ CreateToolbar() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 20.f, 0.f)) [ SNew(SHorizontalBox) // Cue Stack toolbar section + SHorizontalBox::Slot() .AutoWidth() .Padding(20.f, 0.f) [ GenerateCueStackToolbarWidget() ] // Asset name label section + SHorizontalBox::Slot() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .Text(this, &SDMXControlConsoleCompactEditorView::GetAssetNameText) ] ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) // Layout View section + SSplitter::Slot() .Value(.8f) [ SNew(SDMXControlConsoleEditorLayoutView, EditorModel) ] // Cue Stack View section + SSplitter::Slot() .Value(.2f) [ SNew(SDMXControlConsoleEditorCueStackView, CueStackModel) .Visibility(this, &SDMXControlConsoleCompactEditorView::GetCueStackViewVisibility) ] ] ]
139 Иначе
141   Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-865073"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnKeyDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 148 · function

```
FReply UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 148–156

```
150 Если (CommandList->ProcessCommandBindings(InKeyEvent))
152   Возвращает FReply::Handled()
155 Возвращает FReply::Unhandled()
```

<a id="sym-865074"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 158 · function

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 158–163

```
160 Вызывает Collector.AddReferencedObject(ControlConsole)
161 Вызывает Collector.AddReferencedObject(EditorModel)
162 Вызывает Collector.AddReferencedObject(PlayMenuModel)
```

<a id="sym-865075"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetReferencerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 165 · function

```
FString UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::DMX::Private::SDMXControlConsoleCompactEditorView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает TEXT("UE::DMX::Private::SDMXControlConsoleCompactEditorView")
```

<a id="sym-865076"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::SetupCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 170 · function

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::SetupCommands()
```

AST · строки 170–184

```
172 Записывает в CommandList значение MakeShared<FUICommandList>()
174 Если (ensureMsgf(EditorModel, TEXT("Invalid Editor Model, cannot setup commands for Control Console Compact Editor")))
176   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
177   Объявляет — constexpr bool bSelectOnlyVisible = true;
178   Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().SelectAll, FExecuteAction::CreateSP(SelectionHandler, &FDMXControlConsoleEditorSelection::SelectAll, bSelectOnlyVisible) )
```

<a id="sym-865077"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::CreateToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 186 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleCompactEditorView::CreateToolbar()
```

AST · строки 186–202

```
189 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
190 Если (!ToolMenus->IsMenuRegistered(ToolbarMenuName))
192   Объявляет — UToolMenu* Toolbar = ToolMenus->RegisterMenu(ToolbarMenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
193   Вызывает Toolbar->AddDynamicSection("PopulateToolBar", FNewToolMenuDelegate::CreateStatic(&SDMXControlConsoleCompactEditorView::PopulateToolbar))
196 Объявляет — UDMXControlConsoleCompactEditorMenuContext* ContextObject = NewObject<UDMXControlConsoleCompactEditorMenuContext>();
197 Записывает в ContextObject->WeakCompactEditorView значение SharedThis(this)
199 Объявляет — const FToolMenuContext MenuContext(CommandList, TSharedPtr<FExtender>(), ContextObject);
200 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->GenerateMenu(ToolbarMenuName, MenuContext);
201 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarMenuName, MenuContext)
```

<a id="sym-865078"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GenerateCueStackToolbarWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 204 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleCompactEditorView::GenerateCueStackToolbarWidget()
```

AST · строки 204–251

```
206 Объявляет — const bool bInvalidCueStack = !CueStackModel.IsValid();
207 Если (bInvalidCueStack)
209   Возвращает SNullWidget::NullWidget
212 Объявляет — const TSharedRef<SWidget> CueStackToolbarWidget = SNew(SHorizontalBox) // Cue Stack Combo Box section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SDMXControlConsoleEditorCueStackComboBox, CueStackModel) ] // 'Show cue stack' Check Box section + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(CueStackCheckBox, SCheckBox) ] + SHorizontalBox::Slot() .Padding(4.f, 3.f, 0.f, 0.f) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ShowCueStackLabel", "Show Cue Stack")) .ToolTipText(LOCTEXT("ShowCueStackTooltip", "Shows the full cue stack menu")) ] ] ];
250 Возвращает CueStackToolbarWidget
```

<a id="sym-865079"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::PopulateToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 253 · function

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::PopulateToolbar(UToolMenu * InMenu)
```

AST · строки 253–319

```
255 Объявляет — UDMXControlConsoleCompactEditorMenuContext* ContextObject = InMenu ? InMenu->FindContext<UDMXControlConsoleCompactEditorMenuContext>() : nullptr;
256 Объявляет — TSharedPtr<SDMXControlConsoleCompactEditorView> CompactEditorView = ContextObject && ContextObject->WeakCompactEditorView.IsValid() ? ContextObject->WeakCompactEditorView.Pin() : nullptr;
257 Если (!CompactEditorView.IsValid())
259   Завершает вызов без значения
264 Объявляет — FToolMenuSection& AssetSection = InMenu->AddSection("Asset");
266 Объявляет — const FToolMenuEntry SaveEntry = FToolMenuEntry::InitToolBarButton( "Save", FUIAction(FExecuteAction::CreateSP(CompactEditorView.Get(), &SDMXControlConsoleCompactEditorView::OnSaveClicked)), FText::GetEmpty(), LOCTEXT("SaveTooltip", "Saves the control console"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset") );
273 Вызывает AssetSection.AddEntry(SaveEntry)
275 Объявляет — const FToolMenuEntry FindInContentBrowserEntry = FToolMenuEntry::InitToolBarButton( "FindInContentBrowser", FUIAction(FExecuteAction::CreateSP(CompactEditorView.Get(), &SDMXControlConsoleCompactEditorView::OnFindInContentBrowserClicked)), FText::GetEmpty(), LOCTEXT("FindInContentBrowserTooltip", "Finds this asset in the content browser"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "SystemWideCommands.FindInContentBrowser") );
282 Вызывает AssetSection.AddEntry(FindInContentBrowserEntry)
287 Если (UDMXControlConsoleEditorPlayMenuModel* ContextualPlayMenuModel = CompactEditorView->PlayMenuModel)
289   Вызывает ContextualPlayMenuModel->CreatePlayMenu(*InMenu)
295 Объявляет — FToolMenuSection& ShowFullEditorSection = InMenu->AddSection("ShowFullEditor");
297 Объявляет — const TSharedRef<SWidget> ShowFullEditorButton = SNew(SButton) .OnClicked(CompactEditorView.Get(), &SDMXControlConsoleCompactEditorView::OnShowFullEditorButtonClicked) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ShowFullWindowLabel", "Show Full Editor")) .ToolTipText(LOCTEXT("ShowFullWindowTooltip", "Shows the full control console editor")) ] ];
311 Объявляет — const FToolMenuEntry ShowFullEditorEntry = FToolMenuEntry::InitWidget( NAME_None, ShowFullEditorButton, FText::GetEmpty() );
317 Вызывает ShowFullEditorSection.AddEntry(ShowFullEditorEntry)
```

<a id="sym-865080"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnSaveClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 321 · function

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnSaveClicked()
```

AST · строки 321–331

```
323 Если (ControlConsole)
325   Объявляет — const TArray<UPackage*> PackagesToSave({ ControlConsole->GetOutermost() });
327   Объявляет — constexpr bool bCheckDirtyOnAssetSave = false;
328   Объявляет — constexpr bool bPromptToSave = false;
329   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirtyOnAssetSave, bPromptToSave)
```

<a id="sym-865081"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnFindInContentBrowserClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 333 · function

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnFindInContentBrowserClicked()
```

AST · строки 333–340

```
335 Если (ControlConsole)
337   Объявляет — const TArray<FAssetData> AssetsToFind({ FAssetData(ControlConsole) });
338   Вызывает GEditor->SyncBrowserToObjects(AssetsToFind)
```

<a id="sym-865082"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnShowFullEditorButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 342 · function

```
FReply UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnShowFullEditorButtonClicked()
```

AST · строки 342–357

```
344 Объявляет — const FDMXControlConsoleEditorModule& ControlConsoleEditorModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
345 Объявляет — const TSharedPtr<SDockTab> CompactEditorTab = ControlConsoleEditorModule.GetCompactEditorTab();
346 Объявляет — const bool bFloatingWindow = CompactEditorTab.IsValid() && CompactEditorTab->GetParentWindow().IsValid();
347 Если (bFloatingWindow)
350   Вызывает CompactEditorTab->RequestCloseTab()
353 Объявляет — UDMXControlConsoleCompactEditorModel* CompactEditorModel = GetMutableDefault<UDMXControlConsoleCompactEditorModel>();
354 Вызывает CompactEditorModel->RestoreFullEditor()
356 Возвращает FReply::Handled()
```

<a id="sym-865083"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetAssetNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 359 · function

```
FText UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetAssetNameText() const
```

AST · строки 359–372

```
361 Если (ControlConsole && ControlConsole->GetPackage())
363   Объявляет — FString AssetName = ControlConsole->GetName();
364   Если (ControlConsole->GetPackage() && ControlConsole->GetPackage()->IsDirty())
366     Обновляет AssetName операцией += с TEXT("*")
368   Возвращает FText::FromString(AssetName)
371 Возвращает FText::GetEmpty()
```

<a id="sym-865084"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetCueStackViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.cpp, строка 374 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetCueStackViewVisibility() const
```

AST · строки 374–378

```
376 Объявляет — const bool bIsVisible = CueStackCheckBox.IsValid() && CueStackCheckBox->IsChecked();
377 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865085"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 28 · function

```
UE::DMX::Private::SDMXControlConsoleCompactEditorView::SLATE_BEGIN_ARGS(SDMXControlConsoleCompactEditorView)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-865086"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::~SDMXControlConsoleCompactEditorView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 33 · prototype

```
SLATE_END_ARGS () UE::DMX::Private::SDMXControlConsoleCompactEditorView::~SDMXControlConsoleCompactEditorView()
```

Реализация для этой записи пока не установлена.

<a id="sym-865087"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 36 · prototype

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0866.md#sym-865072)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-865088"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnKeyDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 40 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865073)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865089"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 44 · prototype

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0866.md#sym-865074)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-865090"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetReferencerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 45 · prototype

```
FString UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865075)

<a id="sym-865091"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::SetupCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 50 · prototype

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::SetupCommands()
```

[Разбор связанной реализации](symbols-0866.md#sym-865076)

Комментарий исходника

```
Sets up commands for this widget
```

<a id="sym-865092"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::CreateToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleCompactEditorView::CreateToolbar()
```

[Разбор связанной реализации](symbols-0866.md#sym-865077)

Комментарий исходника

```
Creates a toolbar for this view
```

<a id="sym-865093"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GenerateCueStackToolbarWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleCompactEditorView::GenerateCueStackToolbarWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865078)

Комментарий исходника

```
Generates the toolbar widget for managing the Control Console cue stack
```

<a id="sym-865094"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::PopulateToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 59 · prototype

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::PopulateToolbar(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0866.md#sym-865079)

Комментарий исходника

```
Populates the toolbar. Useful as it may not be possible to populate at construction, e.g. on engine startup
```

<a id="sym-865095"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnSaveClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 62 · prototype

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnSaveClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865080)

Комментарий исходника

```
Called when the 'Save' button was clicked
```

<a id="sym-865096"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnFindInContentBrowserClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 65 · prototype

```
void UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnFindInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865081)

Комментарий исходника

```
Called when the 'Find In Content Browser' button was clicked
```

<a id="sym-865097"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnShowFullEditorButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 68 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleCompactEditorView::OnShowFullEditorButtonClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865082)

Комментарий исходника

```
Called when the 'Show Full Editor' button was clicked
```

<a id="sym-865098"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetAssetNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 71 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetAssetNameText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865083)

Комментарий исходника

```
Returns the name of the asset
```

<a id="sym-865099"></a>

## UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetCueStackViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleCompactEditorView.h, строка 74 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleCompactEditorView::GetCueStackViewVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865084)

Комментарий исходника

```
Gets the visibility state of the cue stack
```

<a id="sym-865100"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 25 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::Construct(const FArguments & InArgs,TSharedPtr<FDMXControlConsoleCueStackModel> InCueStackModel)
```

AST · строки 25–58

```
27 Если (!ensureMsgf(InCueStackModel.IsValid(), TEXT("Invalid control console cue stack model, can't constuct cue stack view correctly.")))
29   Завершает вызов без значения
32 Объявляет — const TSharedRef<FDMXControlConsoleCueStackModel> CueStackModel = InCueStackModel.ToSharedRef();
33 Записывает в WeakCueStackModel значение CueStackModel
35 Если (UDMXControlConsoleData* ControlConsoleData = WeakCueStackModel.Pin()->GetControlConsoleData())
37   Вызывает ControlConsoleData->GetOnDMXLibraryChanged().AddSP(this, &SDMXControlConsoleEditorCueStackView::OnDMXLibraryChanged)
40 Операция — ChildSlot [ SNew(SVerticalBox) // Cue Stack toolbar section + SVerticalBox::Slot() .AutoHeight() .Padding(8.f) [ GenerateCueListToolbar() ] // Cue List View section + SVerticalBox::Slot() [ SAssignNew(CueList, SDMXControlConsoleEditorCueList, CueStackModel) ] ]
```

<a id="sym-865101"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 60 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 60–86

```
62 Объявляет — const TArray<UClass*> MatchingContextClasses = { UDMXControlConsoleData::StaticClass(), UDMXControlConsoleCueStack::StaticClass() };
68 Объявляет — const bool bMatchesContext = Algo::AnyOf(TransactionObjectContexts, [this, MatchingContextClasses](const TPair<UObject*, FTransactionObjectEvent>& Pair) { bool bMatchesClasses = false; const UObject* Object = Pair.Key; if (IsValid(Object)) { const UClass* ObjectClass = Object->GetClass(); bMatchesClasses = Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); }); } return bMatchesClasses; });
85 Возвращает bMatchesContext
```

<a id="sym-865102"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext::__anon035c6bc70102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 70 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext::__anon035c6bc70102(const TPair<UObject*, FTransactionObjectEvent>& Pair)
```

Лямбда AST · строки 70–83

```
69 Захват лямбды — [this, MatchingContextClasses]
71 Объявляет — bool bMatchesClasses = false;
72 Объявляет — const UObject* Object = Pair.Key;
73 Если (IsValid(Object))
75   Объявляет — const UClass* ObjectClass = Object->GetClass();
76   Записывает в bMatchesClasses значение Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); })
82 Возвращает bMatchesClasses
```

<a id="sym-865103"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext::__anon035c6bc70102::__anon035c6bc70202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 77 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext::__anon035c6bc70102::__anon035c6bc70202(UClass* InClass)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [ObjectClass]
78 Возвращает IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass)
```

<a id="sym-865104"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 88 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostUndo(bool bSuccess)
```

AST · строки 88–94

```
90 Если (CueList.IsValid())
92   Вызывает CueList->RequestRefresh()
```

<a id="sym-865105"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 96 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostRedo(bool bSuccess)
```

AST · строки 96–102

```
98 Если (CueList.IsValid())
100   Вызывает CueList->RequestRefresh()
```

<a id="sym-865106"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 104 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbar()
```

AST · строки 104–206

```
106 Объявляет — const TSharedRef<SWidget> CueListToolbar = SNew(SHorizontalBox) // Add New Cue button section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDMXControlConsoleEditorCueStackView::OnAddNewCueClicked) .IsEnabled(this, &SDMXControlConsoleEditorCueStackView::IsAddNewCueButtonEnabled) .ContentPadding(FMargin(0.f, 4.f)) [ GenerateCueListToolbarButtonContent ( LOCTEXT("AddNewCueButton_Label", "Add New"), LOCTEXT("AddNewCueButton_ToolTip", "Add a new cue based on the current state of the  control console."), FAppStyle::Get().GetBrush("Icons.Plus"), FStyleColors::AccentGreen ) ] ] // Store Cue button section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDMXControlConsoleEditorCueStackView::OnStoreCueClicked) .IsEnabled(this, &SDMXControlConsoleEditorCueStackView::IsStoreCueButtonEnabled) .ContentPadding(FMargin(0.f, 4.f)) [ GenerateCueListToolbarButtonContent ( LOCTEXT("StoreCueButton_Label", "Store"), LOCTEXT("StoreCueButton_ToolTip", "Stores the current state of te console in the selected cue."), FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.StoreCue"), FStyleColors::White ) ] ] // Recall Cue button section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDMXControlConsoleEditorCueStackView::OnRecallCueClicked) .IsEnabled(this, &SDMXControlConsoleEditorCueStackView::IsRecallCueButtonEnabled) .ContentPadding(FMargin(0.f, 4.f)) [ GenerateCueListToolbarButtonContent ( LOCTEXT("RecallCueButton_Label", "Recall"), LOCTEXT("RecallCueButton_ToolTip", "Recalls the selected cue loding its data to the console."), FAppStyle::Get().GetBrush("Icons.SortUp"), FStyleColors::White ) ] ] // Clear Stack button section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDMXControlConsoleEditorCueStackView::OnClearCueStackClicked) .IsEnabled(this, &SDMXControlConsoleEditorCueStackView::IsClearAllCuesButtonEnabled) .ContentPadding(FMargin(0.f, 4.f)) [ GenerateCueListToolbarButtonContent ( LOCTEXT("ClearAllCuesButton_Label", "Clear"), LOCTEXT("ClearAllCuesButton_ToolTip", "Clear all the cues in the stack."), FAppStyle::Get().GetBrush("Icons.Delete"), FStyleColors::White ) ] ];
205 Возвращает CueListToolbar
```

<a id="sym-865107"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbarButtonContent

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 208 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbarButtonContent(const FText & Label,const FText & ToolTip,const FSlateBrush * IconBrush,const FSlateColor IconColor)
```

AST · строки 208–236

```
210 Объявляет — const TSharedRef<SWidget> CueListToolbarButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(IconColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Label) .ToolTipText(ToolTip) .TextStyle(FAppStyle::Get(), "SmallButtonText") ];
235 Возвращает CueListToolbarButtonContent
```

<a id="sym-865108"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsAddNewCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 238 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsAddNewCueButtonEnabled() const
```

AST · строки 238–242

```
240 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
241 Возвращает CueStackModel.IsValid() && CueStackModel->IsAddNewCueButtonEnabled()
```

<a id="sym-865109"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsStoreCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 244 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsStoreCueButtonEnabled() const
```

AST · строки 244–260

```
246 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
247 Если (!CueStackModel.IsValid() || !CueList.IsValid())
249   Возвращает false
252 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> SelectedCueItem = !CueList->GetSelectedCueItems().IsEmpty() ? CueList->GetSelectedCueItems()[0] : nullptr;
253 Если (!SelectedCueItem.IsValid())
255   Возвращает false
258 Объявляет — const FDMXControlConsoleCue& SelectedCue = SelectedCueItem->GetCue();
259 Возвращает CueStackModel->IsStoreCueButtonEnabled(SelectedCue)
```

<a id="sym-865110"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsRecallCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 262 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsRecallCueButtonEnabled() const
```

AST · строки 262–265

```
264 Возвращает CueList.IsValid() && !CueList->GetSelectedCueItems().IsEmpty()
```

<a id="sym-865111"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsClearAllCuesButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 267 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsClearAllCuesButtonEnabled() const
```

AST · строки 267–272

```
269 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
270 Объявляет — const UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
271 Возвращает ControlConsoleCueStack && !ControlConsoleCueStack->GetCuesArray().IsEmpty()
```

<a id="sym-865112"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnAddNewCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 274 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnAddNewCueClicked()
```

AST · строки 274–285

```
276 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
277 Если (CueStackModel.IsValid())
279   Вызывает CueStackModel->AddNewCue()
281   Возвращает FReply::Handled()
284 Возвращает FReply::Unhandled()
```

<a id="sym-865113"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnStoreCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 287 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnStoreCueClicked()
```

AST · строки 287–311

```
289 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
290 Если (!CueStackModel.IsValid() || !CueList.IsValid())
292   Возвращает FReply::Unhandled()
295 Объявляет — const TArray<TSharedPtr<FDMXControlConsoleEditorCueListItem>> SelectedItems = CueList->GetSelectedCueItems();
296 Если (SelectedItems.IsEmpty())
298   Возвращает FReply::Unhandled()
301 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> SelectedItem = SelectedItems[0];
302 Если (!SelectedItem.IsValid())
304   Возвращает FReply::Unhandled()
307 Объявляет — const FDMXControlConsoleCue& SelectedCue = SelectedItem->GetCue();
308 Вызывает CueStackModel->StoreCue(SelectedCue)
310 Возвращает FReply::Handled()
```

<a id="sym-865114"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnRecallCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 313 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnRecallCueClicked()
```

AST · строки 313–337

```
315 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
316 Если (!CueStackModel.IsValid() || !CueList.IsValid())
318   Возвращает FReply::Unhandled()
321 Объявляет — const TArray<TSharedPtr<FDMXControlConsoleEditorCueListItem>> SelectedItems = CueList->GetSelectedCueItems();
322 Если (SelectedItems.IsEmpty())
324   Возвращает FReply::Unhandled()
327 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> SelectedItem = SelectedItems[0];
328 Если (!SelectedItem.IsValid())
330   Возвращает FReply::Unhandled()
333 Объявляет — const FDMXControlConsoleCue& SelectedCue = SelectedItem->GetCue();
334 Вызывает CueStackModel->RecallCue(SelectedCue)
336 Возвращает FReply::Handled()
```

<a id="sym-865115"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnClearCueStackClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 339 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnClearCueStackClicked()
```

AST · строки 339–350

```
341 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
342 Если (CueStackModel.IsValid())
344   Вызывает CueStackModel->ClearCueStack()
346   Возвращает FReply::Handled()
349 Возвращает FReply::Unhandled()
```

<a id="sym-865116"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.cpp, строка 352 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnDMXLibraryChanged()
```

Передаёт управление OnClearCueStackClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает OnClearCueStackClicked()
```

<a id="sym-865117"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 24 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorCueStackView)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-865118"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 27 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865119"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 34 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865101)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-865120"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 35 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865104)

<a id="sym-865121"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 36 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865105)

<a id="sym-865122"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbar()
```

[Разбор связанной реализации](symbols-0866.md#sym-865106)

Комментарий исходника

```
Generates a toolbar for the Cue List this view displays
```

<a id="sym-865123"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbarButtonContent

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackView::GenerateCueListToolbarButtonContent(const FText & Label,const FText & ToolTip,const FSlateBrush * IconBrush,const FSlateColor IconColor)
```

[Разбор связанной реализации](symbols-0866.md#sym-865107)

Комментарий исходника

```
Generates the content of a Cue List toolbar button with the given parameters
```

<a id="sym-865124"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsAddNewCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 47 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsAddNewCueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865108)

Комментарий исходника

```
True if there's at least one fader group in the current control console
```

<a id="sym-865125"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsStoreCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 50 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsStoreCueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865109)

Комментарий исходника

```
True if there's at least one selected cue item
```

<a id="sym-865126"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsRecallCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 53 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsRecallCueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865110)

Комментарий исходника

```
True if there's at least one selected cue item
```

<a id="sym-865127"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsClearAllCuesButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 56 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackView::IsClearAllCuesButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865111)

Комментарий исходника

```
True if at least one cue exists in the current cue stack
```

<a id="sym-865128"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnAddNewCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 59 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnAddNewCueClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865112)

Комментарий исходника

```
Called when the add new cue button is clicked
```

<a id="sym-865129"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnStoreCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 62 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnStoreCueClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865113)

Комментарий исходника

```
Called when the store cue button is clicked
```

<a id="sym-865130"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnRecallCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 65 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnRecallCueClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865114)

Комментарий исходника

```
Called when the recall cue button is clicked
```

<a id="sym-865131"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnClearCueStackClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 68 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnClearCueStackClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865115)

Комментарий исходника

```
Called when the clear cue stack button is clicked
```

<a id="sym-865132"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorCueStackView.h, строка 71 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackView::OnDMXLibraryChanged()
```

[Разбор связанной реализации](symbols-0866.md#sym-865116)

Комментарий исходника

```
Called when the DMX Library has been changed
```

<a id="sym-865133"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 27 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 27–68

```
29 Вызывает checkf(InEditorModel, TEXT("Invalid control console editor model, can't constuct dmx library view correctly."))
30 Записывает в EditorModel значение InEditorModel
32 Объявляет — FDetailsViewArgs DetailsViewArgs;
33 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
34 Записывает в DetailsViewArgs.bAllowSearch значение false
35 Записывает в DetailsViewArgs.bHideSelectionTip значение true
36 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
38 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Записывает в ControlConsoleDataDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
41 Объявляет — const FOnGetDetailCustomizationInstance ControlConsoleCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXControlConsoleDataDetails::MakeInstance, EditorModel);
42 Вызывает ControlConsoleDataDetailsView->RegisterInstancedCustomPropertyLayout(UDMXControlConsoleData::StaticClass(), ControlConsoleCustomizationInstance)
43 Вызывает ControlConsoleDataDetailsView->OnFinishedChangingProperties().AddSP(this, &SDMXControlConsoleEditorDMXLibraryView::OnControlConsoleDataPropertyChanged)
45 Объявляет — UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
46 Если (ControlConsoleData)
48   Объявляет — constexpr bool bForceRefresh = true;
49   Вызывает ControlConsoleDataDetailsView->SetObject(ControlConsoleData, bForceRefresh)
50   Вызывает ControlConsoleData->GetOnDMXLibraryChanged().AddSP(this, &SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryChanged)
51   Вызывает ControlConsoleData->GetOnDMXLibraryReloaded().AddSP(this, &SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryReloaded)
54 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ControlConsoleDataDetailsView.ToSharedRef() ] + SVerticalBox::Slot() [ SAssignNew(FixturePatchVerticalBox, SDMXControlConsoleEditorFixturePatchVerticalBox, EditorModel.Get()) ] ]
```

<a id="sym-865134"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 70 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 70–99

```
72 Объявляет — const TArray<UClass*> MatchingContextClasses = { UDMXControlConsoleEditorModel::StaticClass(), UDMXControlConsoleData::StaticClass(), UDMXControlConsoleEditorLayouts::StaticClass(), UDMXControlConsoleEditorGlobalLayoutBase::StaticClass(), UDMXControlConsoleEditorGlobalLayoutRow::StaticClass() };
81 Объявляет — const bool bMatchesContext = Algo::AnyOf(TransactionObjectContexts, [this, MatchingContextClasses](const TPair<UObject*, FTransactionObjectEvent>& Pair) { bool bMatchesClasses = false; const UObject* Object = Pair.Key; if (IsValid(Object)) { const UClass* ObjectClass = Object->GetClass(); bMatchesClasses = Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); }); } return bMatchesClasses; });
98 Возвращает bMatchesContext
```

<a id="sym-865135"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext::__anoncbbfc1b20102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 83 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext::__anoncbbfc1b20102(const TPair<UObject*, FTransactionObjectEvent>& Pair)
```

Лямбда AST · строки 83–96

```
82 Захват лямбды — [this, MatchingContextClasses]
84 Объявляет — bool bMatchesClasses = false;
85 Объявляет — const UObject* Object = Pair.Key;
86 Если (IsValid(Object))
88   Объявляет — const UClass* ObjectClass = Object->GetClass();
89   Записывает в bMatchesClasses значение Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); })
95 Возвращает bMatchesClasses
```

<a id="sym-865136"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext::__anoncbbfc1b20102::__anoncbbfc1b20202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 90 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext::__anoncbbfc1b20102::__anoncbbfc1b20202(UClass* InClass)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [ObjectClass]
91 Возвращает IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass)
```

<a id="sym-865137"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 101 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostUndo(bool bSuccess)
```

Передаёт управление UpdateFixturePatchVerticalBox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UpdateFixturePatchVerticalBox()
```

<a id="sym-865138"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 106 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostRedo(bool bSuccess)
```

Передаёт управление UpdateFixturePatchVerticalBox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает UpdateFixturePatchVerticalBox()
```

<a id="sym-865139"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::UpdateFixturePatchVerticalBox

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 111 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::UpdateFixturePatchVerticalBox()
```

AST · строки 111–117

```
113 Если (FixturePatchVerticalBox.IsValid())
115   Вызывает FixturePatchVerticalBox->ForceRefresh()
```

<a id="sym-865140"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnControlConsoleDataPropertyChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 119 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnControlConsoleDataPropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 119–125

```
121 Если (PropertyChangedEvent.Property->NamePrivate == UDMXControlConsoleData::GetDMXLibraryPropertyName())
123   Вызывает UpdateFixturePatchVerticalBox()
```

<a id="sym-865141"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 127 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryChanged()
```

AST · строки 127–136

```
129 Если (EditorModel.IsValid())
131   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
132   Вызывает SelectionHandler->ClearSelection()
135 Вызывает UpdateFixturePatchVerticalBox()
```

<a id="sym-865142"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryReloaded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.cpp, строка 138 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryReloaded()
```

AST · строки 138–147

```
140 Если (EditorModel.IsValid())
142   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
143   Вызывает SelectionHandler->RemoveInvalidObjectsFromSelection()
146 Вызывает UpdateFixturePatchVerticalBox()
```

<a id="sym-865143"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 22 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorDMXLibraryView)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-865144"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 25 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865145"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 32 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865134)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-865146"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 33 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865137)

<a id="sym-865147"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 34 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865138)

<a id="sym-865148"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::UpdateFixturePatchVerticalBox

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 39 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::UpdateFixturePatchVerticalBox()
```

[Разбор связанной реализации](symbols-0866.md#sym-865139)

Комментарий исходника

```
Updates FixturePatchVerticalBox widget
```

<a id="sym-865149"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnControlConsoleDataPropertyChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 42 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnControlConsoleDataPropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865140)

Комментарий исходника

```
Called when a Property has changed in current Control Console Data
```

<a id="sym-865150"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 45 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryChanged()
```

[Разбор связанной реализации](symbols-0866.md#sym-865141)

Комментарий исходника

```
Called when the DMX Library in use has been changed
```

<a id="sym-865151"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryReloaded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDMXLibraryView.h, строка 48 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDMXLibraryView::OnDMXLibraryReloaded()
```

[Разбор связанной реализации](symbols-0866.md#sym-865142)

Комментарий исходника

```
Called when the DMX Library in use has been reloaded
```

<a id="sym-865152"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::~SDMXControlConsoleEditorDetailsView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 37 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::~SDMXControlConsoleEditorDetailsView()
```

AST · строки 37–40

```
39 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Unsubscribe(OnActiveTabChangedDelegateHandle)
```

<a id="sym-865153"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 42 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 42–133

```
44 Вызывает checkf(InEditorModel, TEXT("Invalid control console editor model, can't constuct details view correctly."))
45 Записывает в EditorModel значение InEditorModel
47 Записывает в OnActiveTabChangedDelegateHandle значение FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SDMXControlConsoleEditorDetailsView::OnActiveTabChanged))
49 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
50 Вызывает SelectionHandler->GetOnSelectionChanged().AddSP(this, &SDMXControlConsoleEditorDetailsView::RequestUpdateDetailsViews)
52 Объявляет — const TSharedRef<FDMXControlConsoleGlobalFilterModel> GlobalFilterModel = EditorModel->GetGlobalFilterModel();
53 Вызывает GlobalFilterModel->OnFilterChanged.AddSP(this, &SDMXControlConsoleEditorDetailsView::RequestUpdateDetailsViews)
55 Объявляет — FDetailsViewArgs DetailsViewArgs;
56 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
57 Записывает в DetailsViewArgs.bAllowSearch значение false
58 Записывает в DetailsViewArgs.bHideSelectionTip значение true
59 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
61 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
62 Записывает в FaderGroupControllersDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
63 Записывает в FaderGroupsDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
64 Записывает в ElementControllersDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
65 Записывает в FadersDetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
67 Объявляет — const FOnGetDetailCustomizationInstance FaderGroupControllersCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXControlConsoleFaderGroupControllerDetails::MakeInstance, EditorModel);
68 Вызывает FaderGroupControllersDetailsView->RegisterInstancedCustomPropertyLayout(UDMXControlConsoleFaderGroupController::StaticClass(), FaderGroupControllersCustomizationInstance)
70 Объявляет — const FOnGetDetailCustomizationInstance FaderGroupsCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXControlConsoleFaderGroupDetails::MakeInstance, EditorModel);
71 Вызывает FaderGroupsDetailsView->RegisterInstancedCustomPropertyLayout(UDMXControlConsoleFaderGroup::StaticClass(), FaderGroupsCustomizationInstance)
73 Объявляет — const FOnGetDetailCustomizationInstance ElementControllersCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXControlConsoleElementControllerDetails::MakeInstance, EditorModel);
74 Вызывает ElementControllersDetailsView->RegisterInstancedCustomPropertyLayout(UDMXControlConsoleElementController::StaticClass(), ElementControllersCustomizationInstance)
76 Объявляет — const FOnGetDetailCustomizationInstance FadersCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXControlConsoleFaderDetails::MakeInstance, EditorModel);
77 Вызывает FadersDetailsView->RegisterInstancedCustomPropertyLayout(UDMXControlConsoleFaderBase::StaticClass(), FadersCustomizationInstance)
79 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ElementControllersDetailsView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() [ FadersDetailsView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() [ FaderGroupControllersDetailsView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() [ FaderGroupsDetailsView.ToSharedRef() ] ] ]
132 Вызывает ForceUpdateDetailsViews()
```

<a id="sym-865154"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::RequestUpdateDetailsViews

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 135 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::RequestUpdateDetailsViews()
```

AST · строки 135–141

```
137 Если (!UpdateDetailsViewTimerHandle.IsValid())
139   Записывает в UpdateDetailsViewTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews))
```

<a id="sym-865155"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 143 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews()
```

AST · строки 143–200

```
145 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, can't update details view correctly.")))
147   Завершает вызов без значения
150 Вызывает UpdateDetailsViewTimerHandle.Invalidate()
152 Объявляет — constexpr bool bForceRefresh = true;
153 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
156 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllerObjects = SelectionHandler->GetSelectedFaderGroupControllers();
157 Вызывает SelectedFaderGroupControllerObjects.RemoveAll([](const TWeakObjectPtr<UObject>& SelectedFaderGroupControllerObject) { const UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectedFaderGroupControllerObject); return SelectedFaderGroupController && !SelectedFaderGroupController->IsMatchingFilter(); })
162 Вызывает FaderGroupControllersDetailsView->SetObjects(SelectedFaderGroupControllerObjects, bForceRefresh)
165 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> SelectedFaderGroups = SelectionHandler->GetSelectedFaderGroups();
166 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupObjects;
167 Вызывает Algo::TransformIf(SelectedFaderGroups, SelectedFaderGroupObjects, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid(); }, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.Get(); })
176 Вызывает FaderGroupsDetailsView->SetObjects(SelectedFaderGroupObjects, bForceRefresh)
179 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedElementControllerObjects = SelectionHandler->GetSelectedElementControllers();
180 Вызывает SelectedElementControllerObjects.RemoveAll([](const TWeakObjectPtr<UObject>& SelectedElementControllerObject) { const UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedElementControllerObject); return SelectedElementController && !SelectedElementController->IsMatchingFilter(); })
185 Вызывает ElementControllersDetailsView->SetObjects(SelectedElementControllerObjects, bForceRefresh)
188 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> SelectedElements = SelectionHandler->GetSelectedElements();
189 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedElementObjects;
190 Вызывает Algo::TransformIf(SelectedElements, SelectedElementObjects, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Element && IsValid(Cast<UDMXControlConsoleFaderBase>(Element.GetObject())); }, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Element.GetObject(); })
199 Вызывает FadersDetailsView->SetObjects(SelectedElementObjects, bForceRefresh)
```

<a id="sym-865156"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 158 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0102(const TWeakObjectPtr<UObject>& SelectedFaderGroupControllerObject)
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — []
159 Объявляет — const UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectedFaderGroupControllerObject);
160 Возвращает SelectedFaderGroupController && !SelectedFaderGroupController->IsMatchingFilter()
```

<a id="sym-865157"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 169 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0202(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — []
170 Возвращает FaderGroup.IsValid()
```

<a id="sym-865158"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 173 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0302(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — []
174 Возвращает FaderGroup.Get()
```

<a id="sym-865159"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 181 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0402(const TWeakObjectPtr<UObject>& SelectedElementControllerObject)
```

Лямбда AST · строки 181–184

```
180 Захват лямбды — []
182 Объявляет — const UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedElementControllerObject);
183 Возвращает SelectedElementController && !SelectedElementController->IsMatchingFilter()
```

<a id="sym-865160"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 192 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0502(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — []
193 Возвращает Element && IsValid(Cast<UDMXControlConsoleFaderBase>(Element.GetObject()))
```

<a id="sym-865161"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 196 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews::__anone49ada9a0602(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Возвращает Element.GetObject()
```

<a id="sym-865162"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::OnActiveTabChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 202 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 202–220

```
204 Если (!FadersDetailsView.IsValid())
206   Завершает вызов без значения
209 Если (IsWidgetInTab(PreviouslyActive, FadersDetailsView) && bThrottleDisabled)
211   Записывает в bThrottleDisabled значение false
212   Вызывает FSlateThrottleManager::Get().DisableThrottle(bThrottleDisabled)
215 Если (IsWidgetInTab(NewlyActivated, FadersDetailsView) && !bThrottleDisabled)
217   Записывает в bThrottleDisabled значение true
218   Вызывает FSlateThrottleManager::Get().DisableThrottle(bThrottleDisabled)
```

<a id="sym-865163"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::IsWidgetInTab

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.cpp, строка 222 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorDetailsView::IsWidgetInTab(TSharedPtr<SDockTab> InDockTab,TSharedPtr<SWidget> InWidget) const
```

AST · строки 222–245

```
224 Если (InDockTab.IsValid())
227   Объявляет — const TSharedRef<SWidget>& TabContent = InDockTab->GetContent();
229   Объявляет — TSharedPtr<SWidget> CurrentParent = InWidget;
231   Цикл с условием — while (CurrentParent.IsValid())
233     Если (CurrentParent == TabContent)
235       Возвращает true
237     Записывает в CurrentParent значение CurrentParent->GetParentWidget()
241   Возвращает false
244 Возвращает false
```

<a id="sym-865164"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 22 · function

```
UE::DMX::Private::SDMXControlConsoleEditorDetailsView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorDetailsView)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-865165"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::~SDMXControlConsoleEditorDetailsView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 28 · prototype

```
SLATE_END_ARGS () UE::DMX::Private::SDMXControlConsoleEditorDetailsView::~SDMXControlConsoleEditorDetailsView()
```

Комментарий исходника

```
Destructor
```

<a id="sym-865166"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 31 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0866.md#sym-865153)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-865167"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::RequestUpdateDetailsViews

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 35 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::RequestUpdateDetailsViews()
```

[Разбор связанной реализации](symbols-0866.md#sym-865154)

Комментарий исходника

```
Requests to update the Details Views on the next tick
```

<a id="sym-865168"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 38 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::ForceUpdateDetailsViews()
```

[Разбор связанной реализации](symbols-0866.md#sym-865155)

Комментарий исходника

```
Updates the Details Views
```

<a id="sym-865169"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::OnActiveTabChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 41 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorDetailsView::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-0866.md#sym-865162)

Комментарий исходника

```
Called when the active tab in the editor changes
```

<a id="sym-865170"></a>

## UE::DMX::Private::SDMXControlConsoleEditorDetailsView::IsWidgetInTab

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorDetailsView.h, строка 44 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorDetailsView::IsWidgetInTab(TSharedPtr<SDockTab> InDockTab,TSharedPtr<SWidget> InWidget) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865163)

Комментарий исходника

```
Searches this widget's parents to see if it's a child of InDockTab
```

<a id="sym-865171"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 48 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleElementControllerModel> & InElementControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 48–217

```
50 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, can't constuct element controller widget correctly.")))
52   Завершает вызов без значения
55 Если (!ensureMsgf(InElementControllerModel.IsValid(), TEXT("Invalid element controller model, cannot create element controller widget correctly.")))
57   Завершает вызов без значения
60 Записывает в EditorModel значение InEditorModel
61 Записывает в ElementControllerModel значение InElementControllerModel
63 Операция — ChildSlot [ SNew(SBox) .WidthOverride(80.f) .HeightOverride(TAttribute<FOptionalSize>::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::GetElementControllerHeightByViewMode)) .Padding(InArgs._Padding) [ SNew(SBorder) .BorderImage(this, &SDMXControlConsoleEditorElementControllerView::GetBorderImage) .Padding(0.f, 4.f) [ SNew(SVerticalBox) // Top section + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(0.f, 8.f) .AutoHeight() [ SNew(SHorizontalBox) // Element Controller Name + SHorizontalBox::Slot() .MaxWidth(50.f) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDMXControlConsoleEditorElementControllerView::GetElementControllerNameText) .ToolTipText(this, &SDMXControlConsoleEditorElementControllerView::GetElementControllerNameText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] // Middle section + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(SVerticalBox) // Element Controller Max Value + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(6.f, 2.f, 6.f, 4.f) .AutoHeight() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .IsReadOnly_Lambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->IsLocked(); }) .Justification(ETextJustify::Center) .MinDesiredWidth(20.f) .OnTextCommitted(this, &SDMXControlConsoleEditorElementControllerView::OnMaxValueTextCommitted) .Text(this, &SDMXControlConsoleEditorElementControllerView::GetMaxValueAsText) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility)) ] // Element Controller Spin Box + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(40.f) [ SNew(SOverlay) // Spin Box layer + SOverlay::Slot() [ SAssignNew(SpinBoxControllerWidget, SDMXControlConsoleEditorSpinBoxController, ElementControllerModel, EditorModel.Get()) ] // Lock Button layer + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBox) ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 4.f) .AutoHeight() [ GenerateLockButtonWidget() ] ] ] ] // Element Controller Value + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(6.f, 4.f) .AutoHeight() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .FocusedForegroundColor(FLinearColor::White) .ForegroundColor(FLinearColor::FromSRGBColor(FColor::FromHex("0088f7"))) .IsReadOnly_Lambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->IsLocked(); }) .Justification(ETextJustify::Center) .OnTextCommitted(this, &SDMXControlConsoleEditorElementControllerView::OnValueTextCommitted) .MinDesiredWidth(20.f) .Text(this, &SDMXControlConsoleEditorElementControllerView::GetValueAsText) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility)) ] // Physical Unit label + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(4.f) .AutoHeight() [ SNew(STextBlock) .Text(this, &SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitNameLabelText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitLabelVisibility)) ] // Element Controller Min Value + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(6.f, 2.f) .AutoHeight() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .IsReadOnly_Lambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->IsLocked(); }) .Justification(ETextJustify::Center) .MinDesiredWidth(20.f) .OnTextCommitted(this, &SDMXControlConsoleEditorElementControllerView::OnMinValueTextCommitted) .Text(this, &SDMXControlConsoleEditorElementControllerView::GetMinValueAsText) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility)) ] // Mute CheckBox section + SVerticalBox::Slot() .HAlign(HAlign_Center) .Padding(6.f, 10.f) .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &SDMXControlConsoleEditorElementControllerView::IsEnableChecked) .OnCheckStateChanged(this, &SDMXControlConsoleEditorElementControllerView::OnEnableToggleChanged) ] ] ] ] ]
```

<a id="sym-865172"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct::__anon59cca3220102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 111 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct::__anon59cca3220102()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->IsLocked()
```

<a id="sym-865173"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct::__anon59cca3220202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 167 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct::__anon59cca3220202()
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [this]
167 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->IsLocked()
```

<a id="sym-865174"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct::__anon59cca3220302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 195 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::Construct::__anon59cca3220302()
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [this]
195 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->IsLocked()
```

<a id="sym-865175"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 219 · function

```
UDMXControlConsoleElementController * UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementController() const
```

AST · строки 219–222

```
221 Возвращает ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr
```

<a id="sym-865176"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 224 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 224–279

```
226 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, cannot handle selection correctly.")))
228   Возвращает FReply::Unhandled()
231 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
233   Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
234   Если (!ElementController)
236     Возвращает FReply::Unhandled()
239   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
240   Если (MouseEvent.IsLeftShiftDown())
242     Вызывает SelectionHandler->Multiselect(ElementController)
244   Иначе
244     Если (MouseEvent.IsControlDown())
246       Если (IsSelected())
248         Вызывает SelectionHandler->RemoveFromSelection(ElementController)
250       Иначе
252         Вызывает SelectionHandler->AddToSelection(ElementController)
255     Иначе
257       Если (!IsSelected() || !SpinBoxControllerWidget->IsHovered())
259         Объявляет — constexpr bool bNotifySelectionChange = false;
260         Вызывает SelectionHandler->ClearSelection(bNotifySelectionChange)
261         Вызывает SelectionHandler->AddToSelection(ElementController)
265   Возвращает FReply::Handled()
268 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && ElementControllerModel.IsValid())
270   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
271   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, GenerateElementControllerContextMenuWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
275   Возвращает FReply::Handled()
278 Возвращает FReply::Unhandled()
```

<a id="sym-865177"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 281 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 281–306

```
283 Если (!ElementControllerModel.IsValid() || MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
285   Возвращает FReply::Unhandled()
288 Объявляет — const bool bSameOwnerControllersOnly = MouseEvent.GetModifierKeys().IsAltDown();
289 Объявляет — const TArray<UDMXControlConsoleElementController*> MatchingAttributeElementControllers = ElementControllerModel->GetMatchingAttributeElementControllers(bSameOwnerControllersOnly);
290 Объявляет — TArray<UObject*> ElementControllersToSelect;
291 Вызывает Algo::TransformIf(MatchingAttributeElementControllers, ElementControllersToSelect, [this](UDMXControlConsoleElementController* ElementController) { return ElementController && ElementController->IsActive(); }, [](UDMXControlConsoleElementController* ElementController) { return ElementController; })
302 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
303 Вызывает SelectionHandler->AddToSelection(ElementControllersToSelect)
305 Возвращает FReply::Handled()
```

<a id="sym-865178"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick::__anon59cca3220402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 293 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick::__anon59cca3220402(UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Возвращает ElementController && ElementController->IsActive()
```

<a id="sym-865179"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick::__anon59cca3220502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 297 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick::__anon59cca3220502(UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает ElementController
```

<a id="sym-865180"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateLockButtonWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 308 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateLockButtonWidget()
```

AST · строки 308–332

```
310 Объявляет — const TSharedRef<SWidget> MuteButtonWidget = SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinDesiredWidth(12.f) .MinDesiredHeight(12.f) .Padding(2.f) [ SAssignNew(LockButton, SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &SDMXControlConsoleEditorElementControllerView::OnLockClicked) .ToolTipText(LOCTEXT("FaderLockButtonToolTipText", "Locked")) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::GetLockButtonVisibility)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Lock")) .ColorAndOpacity(this, &SDMXControlConsoleEditorElementControllerView::GetLockButtonColor) ] ];
331 Возвращает MuteButtonWidget
```

<a id="sym-865181"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 334 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget()
```

AST · строки 334–458

```
336 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = true;
337 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
339 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("FaderOptionsCategory", "Options"))
341 Объявляет — constexpr bool bEnableController = true;
342 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("EnableLabel", "Enable"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Fader.Unmute"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::OnEnableElementController, bEnableController) ), NAME_None, EUserInterfaceActionType::Button )
355 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("DisableLabel", "Disable"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Fader.Mute"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::OnEnableElementController, !bEnableController) ), NAME_None, EUserInterfaceActionType::Button )
368 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("RemoveLabel", "Remove"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::OnRemoveElementController), FCanExecuteAction::CreateLambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->HasOnlyRawFaders(); }) ), NAME_None, EUserInterfaceActionType::Button )
385 Вызывает MenuBuilder.EndSection()
387 Вызывает MenuBuilder.BeginSection("Controls", LOCTEXT("FaderControlsCategory", "Controls"))
389 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ResetToDefaultLabel", "Reset to Default"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.ResetToDefault"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::OnResetElementController), FCanExecuteAction::CreateLambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->HasSingleElement(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->HasSingleElement(); }) ), NAME_None, EUserInterfaceActionType::Button )
411 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("LockLabel", "Lock"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Lock"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::OnLockElementController, true), FCanExecuteAction::CreateLambda([this]() { return ElementControllerModel.IsValid() && !ElementControllerModel->IsLocked(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return ElementControllerModel.IsValid() && !ElementControllerModel->IsLocked(); }) ), NAME_None, EUserInterfaceActionType::Button )
433 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("UnlockLabel", "Unlock"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlock"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorElementControllerView::OnLockElementController, false), FCanExecuteAction::CreateLambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->IsLocked(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return ElementControllerModel.IsValid() && ElementControllerModel->IsLocked(); }) ), NAME_None, EUserInterfaceActionType::Button )
455 Вызывает MenuBuilder.EndSection()
457 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-865182"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 377 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220602()
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [this]
378 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->HasOnlyRawFaders()
```

<a id="sym-865183"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 398 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220702()
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [this]
399 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->HasSingleElement()
```

<a id="sym-865184"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 403 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220802()
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [this]
404 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->HasSingleElement()
```

<a id="sym-865185"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 420 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220902()
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [this]
421 Возвращает ElementControllerModel.IsValid() && !ElementControllerModel->IsLocked()
```

<a id="sym-865186"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220a02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 425 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220a02()
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [this]
426 Возвращает ElementControllerModel.IsValid() && !ElementControllerModel->IsLocked()
```

<a id="sym-865187"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220b02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 442 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220b02()
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — [this]
443 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->IsLocked()
```

<a id="sym-865188"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220c02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 447 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget::__anon59cca3220c02()
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [this]
448 Возвращает ElementControllerModel.IsValid() && ElementControllerModel->IsLocked()
```

<a id="sym-865189"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 460 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsSelected() const
```

AST · строки 460–470

```
462 Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
463 Если (ElementController && EditorModel.IsValid())
465   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
466   Возвращает SelectionHandler->IsSelected(ElementController)
469 Возвращает false
```

<a id="sym-865190"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 472 · function

```
FString UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerName() const
```

AST · строки 472–476

```
474 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
475 Возвращает ElementController ? ElementController->GetUserName() : FString()
```

<a id="sym-865191"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 478 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerNameText() const
```

AST · строки 478–482

```
480 Объявляет — const FString ElementControllerName = ElementControllerModel.IsValid() ? ElementControllerModel->GetRelativeControllerName() : FString();
481 Возвращает FText::FromString(ElementControllerName)
```

<a id="sym-865192"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 484 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetValueAsText() const
```

AST · строки 484–523

```
486 Если (!ElementControllerModel.IsValid())
488   Возвращает FText::GetEmpty()
491 Если (!ElementControllerModel->HasUniformValue())
493   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
496 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel->GetElementController();
497 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
498 Если (!ElementController || !ControlConsoleEditorData)
500   Возвращает FText::GetEmpty()
503 Объявляет — float Value = 0.f;
504 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
505 Если (ValueType == EDMXControlConsoleEditorValueType::DMX)
507   Записывает в Value значение ElementControllerModel->GetRelativeValue()
508   Если (ElementControllerModel->HasUniformDataType())
510     Возвращает FText::FromString(FString::FromInt(Value))
513 Иначе
513   Если (ValueType == EDMXControlConsoleEditorValueType::Physical)
515     Записывает в Value значение ElementControllerModel->GetPhysicalValue()
517   Иначе
519     Записывает в Value значение ElementController->GetValue()
522 Возвращает FText::FromString(FString::SanitizeFloat(Value))
```

<a id="sym-865193"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnValueTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 525 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnValueTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 525–572

```
527 Если (CommitInfo != ETextCommit::OnEnter)
529   Завершает вызов без значения
532 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
533 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
534 Если (!ControlConsoleEditorData || !ElementController || NewText.IsEmpty() || !SpinBoxControllerWidget.IsValid())
536   Завершает вызов без значения
539 Объявляет — double NewValue = TNumericLimits<double>::Min();
540 Если (!LexTryParseString(NewValue, *NewText.ToString()))
542   Завершает вызов без значения
545 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = ElementControllerModel->GetFirstAvailableFader();
546 Если (!FirstFader)
548   Завершает вызов без значения
552 Объявляет — double ValueRange = 1.0;
553 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
554 Если (ValueType == EDMXControlConsoleEditorValueType::DMX && ElementControllerModel->HasUniformDataType())
556   Записывает в ValueRange значение FDMXConversions::GetSignalFormatMaxValue(FirstFader->GetDataType())
557   Обновляет NewValue операцией /= с ValueRange
559 Иначе
559   Если (ValueType == EDMXControlConsoleEditorValueType::Physical && ElementControllerModel->HasUniformPhysicalUnit())
561     Объявляет — const double PhysicalFrom = ElementControllerModel->GetPhysicalFrom();
562     Объявляет — const double PhysicalTo = ElementControllerModel->GetPhysicalTo();
564     Записывает в ValueRange значение PhysicalTo > PhysicalFrom ? PhysicalTo - PhysicalFrom : PhysicalFrom - PhysicalTo
565     Объявляет — const double RelativeValue = NewValue > PhysicalFrom ? NewValue - PhysicalFrom : PhysicalFrom - NewValue;
567     Записывает в NewValue значение FMath::IsNearlyZero(ValueRange) ? 0.0 : RelativeValue / ValueRange
570 Записывает в NewValue значение FMath::Clamp(NewValue, 0.f, 1.f)
571 Вызывает SpinBoxControllerWidget->CommitValue(NewValue)
```

<a id="sym-865194"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 574 · function

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValue() const
```

AST · строки 574–578

```
576 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
577 Возвращает ElementController ? ElementController->GetMinValue() : TOptional<float>()
```

<a id="sym-865195"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 580 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValueAsText() const
```

AST · строки 580–619

```
582 Если (!ElementControllerModel.IsValid())
584   Возвращает FText::GetEmpty()
587 Если (!ElementControllerModel->HasUniformMinValue())
589   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
592 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel->GetElementController();
593 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
594 Если (!ElementController || !ControlConsoleEditorData)
596   Возвращает FText::GetEmpty()
599 Объявляет — float MinValue = 0.f;
600 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
601 Если (ValueType == EDMXControlConsoleEditorValueType::DMX)
603   Записывает в MinValue значение ElementControllerModel->GetRelativeMinValue()
604   Если (ElementControllerModel->HasUniformDataType())
606     Возвращает FText::FromString(FString::FromInt(MinValue))
609 Иначе
609   Если (ValueType == EDMXControlConsoleEditorValueType::Physical)
611     Записывает в MinValue значение ElementControllerModel->GetPhysicalFrom()
613   Иначе
615     Записывает в MinValue значение ElementController->GetMinValue()
618 Возвращает FText::FromString(FString::SanitizeFloat(MinValue))
```

<a id="sym-865196"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMinValueTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 621 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMinValueTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 621–680

```
623 Если (CommitInfo != ETextCommit::OnEnter)
625   Завершает вызов без значения
628 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
629 Объявляет — UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
630 Если (!ControlConsoleEditorData || !ElementController || NewText.IsEmpty())
632   Завершает вызов без значения
635 Объявляет — double NewValue = TNumericLimits<double>::Min();
636 Если (!LexTryParseString(NewValue, *NewText.ToString()))
638   Завершает вызов без значения
641 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = ElementControllerModel->GetFirstAvailableFader();
642 Если (!FirstFader)
644   Завершает вызов без значения
648 Объявляет — double ValueRange = 1.0;
649 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
650 Если (ValueType == EDMXControlConsoleEditorValueType::DMX && ElementControllerModel->HasUniformDataType())
652   Записывает в ValueRange значение FDMXConversions::GetSignalFormatMaxValue(FirstFader->GetDataType())
653   Обновляет NewValue операцией /= с ValueRange
655 Иначе
655   Если (ValueType == EDMXControlConsoleEditorValueType::Physical && ElementControllerModel->HasUniformPhysicalUnit())
657     Объявляет — const double PhysicalFrom = ElementControllerModel->GetPhysicalFrom();
658     Объявляет — const double PhysicalTo = ElementControllerModel->GetPhysicalTo();
660     Записывает в ValueRange значение PhysicalTo > PhysicalFrom ? PhysicalTo - PhysicalFrom : PhysicalFrom - PhysicalTo
661     Объявляет — const double RelativeValue = NewValue > PhysicalFrom ? NewValue - PhysicalFrom : PhysicalFrom - NewValue;
663     Записывает в NewValue значение FMath::IsNearlyZero(ValueRange) ? 0.0 : RelativeValue / ValueRange
666 Объявляет — const FScopedTransaction ElementControllerMinValueEditedTransaction(LOCTEXT("ElementControllerMinValueEditedTransaction", "Edit Min Value"));
668 Перебор — for (UDMXControlConsoleFaderBase* Fader : ElementController->GetFaders())
670   Если (Fader)
672     Вызывает Fader->Modify()
676 Записывает в NewValue значение FMath::Clamp(NewValue, 0.f, 1.f)
677 Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetMinValuePropertyName()))
678 Вызывает ElementController->SetMinValue(NewValue)
679 Вызывает ElementController->PostEditChange()
```

<a id="sym-865197"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 682 · function

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValue() const
```

AST · строки 682–686

```
684 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
685 Возвращает ElementController ? ElementController->GetMaxValue() : TOptional<float>()
```

<a id="sym-865198"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 688 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValueAsText() const
```

AST · строки 688–727

```
690 Если (!ElementControllerModel.IsValid())
692   Возвращает FText::GetEmpty()
695 Если (!ElementControllerModel->HasUniformMaxValue())
697   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
700 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel->GetElementController();
701 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
702 Если (!ElementController || !ControlConsoleEditorData)
704   Возвращает FText::GetEmpty()
707 Объявляет — float MaxValue = 0.f;
708 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
709 Если (ValueType == EDMXControlConsoleEditorValueType::DMX)
711   Записывает в MaxValue значение ElementControllerModel->GetRelativeMaxValue()
712   Если (ElementControllerModel->HasUniformDataType())
714     Возвращает FText::FromString(FString::FromInt(MaxValue))
717 Иначе
717   Если (ValueType == EDMXControlConsoleEditorValueType::Physical)
719     Записывает в MaxValue значение ElementControllerModel->GetPhysicalTo()
721   Иначе
723     Записывает в MaxValue значение ElementController->GetMaxValue()
726 Возвращает FText::FromString(FString::SanitizeFloat(MaxValue))
```

<a id="sym-865199"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMaxValueTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 729 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMaxValueTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 729–789

```
731 Если (CommitInfo != ETextCommit::OnEnter)
733   Завершает вызов без значения
736 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
737 Объявляет — UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
738 Если (!ControlConsoleEditorData || !ElementController || NewText.IsEmpty())
740   Завершает вызов без значения
743 Объявляет — double NewValue = TNumericLimits<double>::Min();
744 Если (!LexTryParseString(NewValue, *NewText.ToString()))
746   Завершает вызов без значения
749 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = ElementControllerModel->GetFirstAvailableFader();
750 Если (!FirstFader)
752   Завершает вызов без значения
756 Объявляет — double ValueRange = 1.0;
757 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
758 Если (ValueType == EDMXControlConsoleEditorValueType::DMX && ElementControllerModel->HasUniformDataType())
760   Записывает в ValueRange значение FDMXConversions::GetSignalFormatMaxValue(FirstFader->GetDataType())
761   Обновляет NewValue операцией /= с ValueRange
763 Иначе
763   Если (ValueType == EDMXControlConsoleEditorValueType::Physical && ElementControllerModel->HasUniformPhysicalUnit())
765     Объявляет — const double PhysicalFrom = ElementControllerModel->GetPhysicalFrom();
766     Объявляет — const double PhysicalTo = ElementControllerModel->GetPhysicalTo();
768     Записывает в ValueRange значение PhysicalTo > PhysicalFrom ? PhysicalTo - PhysicalFrom : PhysicalFrom - PhysicalTo
769     Объявляет — const double RelativeValue = NewValue > PhysicalFrom ? NewValue - PhysicalFrom : PhysicalFrom - NewValue;
771     Записывает в NewValue значение FMath::IsNearlyZero(ValueRange) ? 0.0 : RelativeValue / ValueRange
774 Объявляет — const FScopedTransaction ElementControllerMinValueEditedTransaction(LOCTEXT("ElementControllerMinValueEditedTransaction", "Edit Min Value"));
777 Перебор — for (UDMXControlConsoleFaderBase* Fader : ElementController->GetFaders())
779   Если (Fader)
781     Вызывает Fader->Modify()
785 Записывает в NewValue значение FMath::Clamp(NewValue, 0.f, 1.f)
786 Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetMaxValuePropertyName()))
787 Вызывает ElementController->SetMaxValue(NewValue)
788 Вызывает ElementController->PostEditChange()
```

<a id="sym-865200"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitNameLabelText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 791 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitNameLabelText() const
```

AST · строки 791–801

```
793 Если (!ElementControllerModel.IsValid())
795   Возвращает FText::GetEmpty()
798 Объявляет — const EDMXGDTFPhysicalUnit PhysicalUnit = ElementControllerModel->GetPhysicalUnit();
799 Объявляет — const FName& PhysicalUnitNamelLabel = FDMXControlConsolePhysicalUnitToUnitNameLabel::GetNameLabel(PhysicalUnit);
800 Возвращает FText::FromName(PhysicalUnitNamelLabel)
```

<a id="sym-865201"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 803 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableElementController(bool bEnable) const
```

AST · строки 803–822

```
805 Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
806 Если (!ElementController)
808   Завершает вызов без значения
810 Объявляет — const FScopedTransaction EnableElementControllerOptionTransaction(LOCTEXT("EnableElementControllerOptionTransaction", "Edit Enable state"));
811 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = ElementController->GetElements();
812 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
814   Объявляет — UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
815   Если (Fader)
817     Вызывает Fader->PreEditChange(UDMXControlConsoleFaderBase::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderBase::GetIsEnabledPropertyName()))
818     Вызывает Fader->SetEnabled(bEnable)
819     Вызывает Fader->PostEditChange()
```

<a id="sym-865202"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnRemoveElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 824 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnRemoveElementController() const
```

AST · строки 824–846

```
826 Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
827 Если (!ElementController)
829   Завершает вызов без значения
832 Объявляет — const FScopedTransaction RemoveElementControllerOptionTransaction(LOCTEXT("RemoveElementControllerOptionTransaction", "Fader removed"));
834 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> Elements = ElementController->GetElements();
835 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
837   Если (Element)
839     Вызывает Element->Destroy()
843 Вызывает ElementController->PreEditChange(nullptr)
844 Вызывает ElementController->Destroy()
845 Вызывает ElementController->PostEditChange()
```

<a id="sym-865203"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnResetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 848 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnResetElementController() const
```

AST · строки 848–870

```
850 Объявляет — UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
851 Если (!ElementController)
853   Завершает вызов без значения
856 Объявляет — const FScopedTransaction ResetElementControllerOptionTransaction(LOCTEXT("ResetElementControllerOptionTransaction", "Fader reset to default"));
859 Перебор — for (UDMXControlConsoleFaderBase* Fader : ElementController->GetFaders())
861   Если (Fader)
863     Вызывает Fader->Modify()
867 Вызывает ElementController->PreEditChange(nullptr)
868 Вызывает ElementController->ResetToDefault()
869 Вызывает ElementController->PostEditChange()
```

<a id="sym-865204"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 872 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockElementController(bool bLock) const
```

AST · строки 872–882

```
874 Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
875 Если (ElementController)
877   Объявляет — const FScopedTransaction LockElementControllerOptionTransaction(LOCTEXT("LockElementControllerOptionTransaction", "Edit Fader lock state"));
878   Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetIsLockedPropertyName()))
879   Вызывает ElementController->SetLocked(bLock)
880   Вызывает ElementController->PostEditChange()
```

<a id="sym-865205"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 884 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockClicked()
```

AST · строки 884–916

```
886 Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
887 Если (!EditorModel.IsValid() || !ElementController)
889   Возвращает FReply::Unhandled()
892 Объявляет — const FScopedTransaction ElementControllerLockStateEditedtTransaction(LOCTEXT("ElementControllerLockStateEditedtTransaction", "Edit Lock state"));
893 Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetIsLockedPropertyName()))
894 Вызывает ElementController->SetLocked(!ElementController->IsLocked())
895 Вызывает ElementController->PostEditChange()
897 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
898 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedElementControllers = SelectionHandler->GetSelectedElementControllers();
899 Если (!SelectedElementControllers.IsEmpty() && SelectedElementControllers.Contains(ElementController))
901   Перебор — for (const TWeakObjectPtr<UObject>& SelectElementControllerObject : SelectedElementControllers)
903     Объявляет — UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectElementControllerObject);
904     Если (!SelectedElementController || !SelectedElementController->IsMatchingFilter())
906       Переходит к следующей итерации — continue;
909     Вызывает SelectedElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetIsLockedPropertyName()))
910     Вызывает SelectedElementController->SetLocked(ElementController->IsLocked())
911     Вызывает SelectedElementController->PostEditChange()
915 Возвращает FReply::Handled()
```

<a id="sym-865206"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableToggleChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 918 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableToggleChanged(ECheckBoxState CheckState)
```

AST · строки 918–967

```
920 Объявляет — UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
921 Если (!EditorModel.IsValid() || !ElementController)
923   Завершает вызов без значения
926 Объявляет — const FScopedTransaction SetEnabledTransaction(LOCTEXT("SetEnabledTransaction", "Edit Enable state"));
928 Объявляет — const bool bIsControllerEnabled = CheckState == ECheckBoxState::Checked;
929 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = ElementController->GetElements();
930 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
932   Объявляет — UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
933   Если (Fader)
935     Вызывает Fader->PreEditChange(UDMXControlConsoleFaderBase::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderBase::GetIsEnabledPropertyName()))
936     Вызывает Fader->SetEnabled(bIsControllerEnabled)
937     Вызывает Fader->PostEditChange()
942 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
943 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedElementControllers = SelectionHandler->GetSelectedElementControllers();
944 Если (SelectedElementControllers.Contains(ElementController))
946   Перебор — for (const TWeakObjectPtr<UObject>& SelectElementControllerObject : SelectedElementControllers)
948     Объявляет — UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectElementControllerObject);
949     Если (!SelectedElementController || !SelectedElementController->IsMatchingFilter())
951       Переходит к следующей итерации — continue;
954     Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& SelectedElements = SelectedElementController->GetElements();
955     Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& SelectedElement : SelectedElements)
957       Объявляет — UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(SelectedElement.GetObject());
958       Если (Fader)
960         Вызывает Fader->PreEditChange(UDMXControlConsoleFaderBase::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderBase::GetIsEnabledPropertyName()))
961         Вызывает Fader->SetEnabled(bIsControllerEnabled)
962         Вызывает Fader->PostEditChange()
```

<a id="sym-865207"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsEnableChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 969 · function

```
ECheckBoxState UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsEnableChecked() const
```

AST · строки 969–986

```
971 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
972 Если (!ElementController)
974   Возвращает ECheckBoxState::Undetermined
977 Объявляет — const UDMXControlConsoleFaderGroupController& OwnerFaderGroupController = ElementController->GetOwnerFaderGroupControllerChecked();
978 Объявляет — const ECheckBoxState FaderGroupControllerEnableState = OwnerFaderGroupController.GetEnabledState();
979 Объявляет — const ECheckBoxState ElementControllerEnableState = ElementController->GetEnabledState();
980 Если (FaderGroupControllerEnableState == ECheckBoxState::Checked || ElementControllerEnableState == ECheckBoxState::Unchecked)
982   Возвращает ElementControllerEnableState
985 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-865208"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerHeightByViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 988 · function

```
FOptionalSize UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerHeightByViewMode() const
```

AST · строки 988–1009

```
990 Объявляет — using namespace DMXControlConsoleEditorElementControllerView::Private;
991 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
992 Если (!ControlConsoleEditorData)
994   Возвращает CollapsedViewModeHeight
997 Если (ControlConsoleEditorData->GetFadersViewMode() == EDMXControlConsoleEditorViewMode::Collapsed)
999   Возвращает CollapsedViewModeHeight
1001 Иначе
1001   Если (ControlConsoleEditorData->GetValueType() == EDMXControlConsoleEditorValueType::Physical)
1003     Возвращает PhysicalValueTypeHeight
1005   Иначе
1007     Возвращает ExpandedViewModeHeight
```

<a id="sym-865209"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 1011 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonColor() const
```

AST · строки 1011–1019

```
1013 Если (LockButton.IsValid())
1015   Возвращает LockButton->IsHovered() ? FStyleColors::AccentWhite : FLinearColor(1.f, 1.f, 1.f, .4f)
1018 Возвращает FLinearColor::White
```

<a id="sym-865210"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 1021 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility() const
```

AST · строки 1021–1030

```
1023 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
1025 Объявляет — const bool bIsVisible = ControlConsoleEditorData && ControlConsoleEditorData->GetFadersViewMode() == EDMXControlConsoleEditorViewMode::Expanded;
1029 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865211"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 1032 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonVisibility() const
```

AST · строки 1032–1036

```
1034 Объявляет — const bool bIsVisible = ElementControllerModel.IsValid() && ElementControllerModel->IsLocked();
1035 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865212"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitLabelVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 1038 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitLabelVisibility() const
```

AST · строки 1038–1048

```
1040 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
1042 Объявляет — const bool bIsVisible = ControlConsoleEditorData && ControlConsoleEditorData->GetFadersViewMode() == EDMXControlConsoleEditorViewMode::Expanded && ControlConsoleEditorData->GetValueType() == EDMXControlConsoleEditorValueType::Physical;
1047 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865213"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.cpp, строка 1050 · function

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetBorderImage() const
```

AST · строки 1050–1079

```
1052 Если (!ElementControllerModel.IsValid())
1054   Возвращает nullptr
1057 Если (IsHovered())
1059   Если (IsSelected())
1061     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader_Highlighted")
1061     Операция — ;
1063   Иначе
1065     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader_Hovered")
1068 Иначе
1070   Если (IsSelected())
1072     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader_Selected")
1072     Операция — ;
1074   Иначе
1076     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader")
```

<a id="sym-865214"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 25 · function

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorElementControllerView)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-865215"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 28 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::SLATE_ARGUMENT(FMargin,Padding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-865216"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 36 · prototype

```
UDMXControlConsoleElementController * UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865175)

Комментарий исходника

```
Gets the element controller this view is based on
```

<a id="sym-865217"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 40 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865176)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865218"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 41 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865177)

<a id="sym-865219"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateLockButtonWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateLockButtonWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865180)

Комментарий исходника

```
Generates the lock button widget
```

<a id="sym-865220"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GenerateElementControllerContextMenuWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865181)

Комментарий исходника

```
Generates a context menu widget for element controller options
```

<a id="sym-865221"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 52 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsSelected() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865189)

Комментарий исходника

```
True if the element controller is selected
```

<a id="sym-865222"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 55 · prototype

```
FString UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerName() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865190)

Комментарий исходника

```
Gets the element controller name
```

<a id="sym-865223"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 58 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerNameText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865191)

Комментарий исходника

```
Gets the current element controller name as text
```

<a id="sym-865224"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 61 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865192)

Комментарий исходника

```
Returns the element controller value as text
```

<a id="sym-865225"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnValueTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 64 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnValueTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865193)

Комментарий исходника

```
Called when a new text on value editable text box is committed
```

<a id="sym-865226"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 67 · prototype

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValue() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865194)

Комментарий исходника

```
Gets the element controller minimum value
```

<a id="sym-865227"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 70 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMinValueAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865195)

Комментарий исходника

```
Returns the element controller minimum value as text
```

<a id="sym-865228"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMinValueTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 73 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMinValueTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865196)

Комментарий исходника

```
Called when a new text on minimum value editable text box is committed
```

<a id="sym-865229"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 76 · prototype

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValue() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865197)

Комментарий исходника

```
Gets the element controller maximum value
```

<a id="sym-865230"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 79 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetMaxValueAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865198)

Комментарий исходника

```
Returns the element controller maximum value as text
```

<a id="sym-865231"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMaxValueTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 82 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnMaxValueTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865199)

Комментарий исходника

```
Called when a new text on maximum value editable text box is committed
```

<a id="sym-865232"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitNameLabelText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 85 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitNameLabelText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865200)

Комментарий исходника

```
Returns the physical unit name label as text
```

<a id="sym-865233"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 88 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableElementController(bool bEnable) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865201)

Комментарий исходника

```
Called when the enable option is selected
```

<a id="sym-865234"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnRemoveElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 91 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnRemoveElementController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865202)

Комментарий исходника

```
Called when the remove option is selected
```

<a id="sym-865235"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnResetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 94 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnResetElementController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865203)

Комментарий исходника

```
Called when the reset option is selected
```

<a id="sym-865236"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 97 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockElementController(bool bLock) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865204)

Комментарий исходника

```
Called when the lock option is selected
```

<a id="sym-865237"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 100 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnLockClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865205)

Комментарий исходника

```
Called to lock/unlock this element controller
```

<a id="sym-865238"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsEnableChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 103 · prototype

```
ECheckBoxState UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::IsEnableChecked() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865207)

Комментарий исходника

```
Checks the current enable state of the element controller
```

<a id="sym-865239"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableToggleChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 106 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::OnEnableToggleChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-0866.md#sym-865206)

Комментарий исходника

```
Called to toggle the enable state of this element controller
```

<a id="sym-865240"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerHeightByViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 109 · prototype

```
FOptionalSize UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetElementControllerHeightByViewMode() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865208)

Комментарий исходника

```
Gets the height of the element controller according to the current view mode
```

<a id="sym-865241"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 112 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865209)

Комментарий исходника

```
Gets the correct text for the lock button
```

<a id="sym-865242"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 115 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetExpandedViewModeVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865210)

Комментарий исходника

```
Gets the visibility for the toolbar sections only visible in expanded view mode
```

<a id="sym-865243"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 118 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetLockButtonVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865211)

Комментарий исходника

```
Gets the visibility for the lock button
```

<a id="sym-865244"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitLabelVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 121 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetPhysicalUnitLabelVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865212)

Комментарий исходника

```
Gets the visibility for the physical unit label text
```

<a id="sym-865245"></a>

## UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorElementControllerView.h, строка 124 · prototype

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorElementControllerView::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865213)

Комментарий исходника

```
Changes the element controller background color on hover
```

<a id="sym-865246"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::SDMXControlConsoleEditorFaderGroupControllerView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 53 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::SDMXControlConsoleEditorFaderGroupControllerView()
```

AST · строки 53–55

```
54 Инициализирует — : ViewMode(EDMXControlConsoleEditorViewMode::Expanded)
55 Пустое тело функции.
```

<a id="sym-865247"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 57 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> & InFaderGroupControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 57–169

```
59 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, cannot create fader group controller view correctly.")))
61   Завершает вызов без значения
64 Если (!ensureMsgf(InFaderGroupControllerModel.IsValid(), TEXT("Invalid model, cannot create fader group controller view correctly.")))
66   Завершает вызов без значения
69 Записывает в EditorModel значение InEditorModel
70 Записывает в FaderGroupControllerModel значение InFaderGroupControllerModel
72 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerAdded)
73 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved)
75 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel->GetFaderGroupController();
76 Если (FaderGroupController)
78   Вызывает FaderGroupController->GetOnFaderGroupControllerExpanded().AddSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::UpdateExpansionState)
79   Вызывает FaderGroupController->GetOnControllerGrouped().AddSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerGrouped)
80   Вызывает FaderGroupController->GetOnFixturePatchChanged().AddSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerFixturePatchChanged)
83 Объявляет — UDMXControlConsoleEditorData* EditorData = EditorModel->GetControlConsoleEditorData();
84 Если (EditorData)
86   Вызывает EditorData->GetOnFaderGroupsViewModeChanged().AddSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnViewModeChanged)
89 Операция — ChildSlot [ SNew(SBorder) .BorderBackgroundColor(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderColor) .BorderImage(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderImage) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.01f, 0.01f, 0.01f, 1.f)) .BorderImage(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderImage) [ SNew(SBorder) .BorderImage(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBackgroundBorderImage) .Padding(6.f) [ SNew(SBox) .MinDesiredHeight(TAttribute<FOptionalSize>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewHeightByFadersViewMode)) [ SNew(SHorizontalBox) // Group Color Tag section +SHorizontalBox::Slot() .AutoWidth() .Padding(-2.f, -4.f, 2.f, -4.f) [ SNew(SImage) .DesiredSizeOverride(FVector2D(2.f)) .Image(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.FaderGroupTag")) .ColorAndOpacity(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderColor) .Visibility(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetGroupColorTagImageVisibility) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SNew(SVerticalBox) // Toolbar section + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoHeight() [ SAssignNew(FaderGroupControllerToolbar, SDMXControlConsoleEditorFaderGroupControllerToolbar, FaderGroupControllerModel, EditorModel.Get()) .OnExpanded(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnExpandArrowClicked) .IsExpandedViewModeEnabled(this, &SDMXControlConsoleEditorFaderGroupControllerView::IsCurrentViewMode, EDMXControlConsoleEditorViewMode::Expanded) ] // Core section + SVerticalBox::Slot() [ SNew(SHorizontalBox) // Fader Group Core section + SHorizontalBox::Slot() .Padding(20.f, 20.f, 8.f, 8.f) .MaxWidth(116.f) [ SNew(SDMXControlConsoleEditorFaderGroupControllerPanel, FaderGroupControllerModel) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetViewModeVisibility, EDMXControlConsoleEditorViewMode::Collapsed)) ] // Faders widget section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 2.f) .AutoWidth() [ GenerateElementControllersWidget() ] ] ] ] ] ] ] ]
168 Вызывает UpdateExpansionState()
```

<a id="sym-865248"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 171 · function

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupController() const
```

AST · строки 171–174

```
173 Возвращает FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr
```

<a id="sym-865249"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 176 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 176–219

```
178 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
180   Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
181   Если (!FaderGroupController || !EditorModel.IsValid())
183     Возвращает FReply::Handled()
185   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
187   Если (MouseEvent.IsLeftShiftDown())
189     Вызывает SelectionHandler->Multiselect(FaderGroupController)
191   Иначе
191     Если (MouseEvent.IsControlDown())
193       Если (IsSelected())
195         Вызывает SelectionHandler->RemoveFromSelection(FaderGroupController)
197       Иначе
199         Вызывает SelectionHandler->AddToSelection(FaderGroupController)
202     Иначе
204       Объявляет — constexpr bool bNotifySelectionChange = false;
205       Вызывает SelectionHandler->ClearSelection(bNotifySelectionChange)
206       Вызывает SelectionHandler->AddToSelection(FaderGroupController)
210 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && FaderGroupControllerToolbar.IsValid())
212   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
213   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, FaderGroupControllerToolbar->GenerateSettingsMenuWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
218 Возвращает FReply::Handled()
```

<a id="sym-865250"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 221 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 221–243

```
223 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
224 Если (!ensureMsgf(FaderGroupController, TEXT("Invalid fader group, cannot update fader group view state correctly.")))
226   Завершает вызов без значения
229 Объявляет — const TArray<UDMXControlConsoleElementController*>& ElementControllers = FaderGroupController->GetElementControllers();
230 Если (ElementControllers.Num() == ElementControllerWidgets.Num())
232   Завершает вызов без значения
235 Если (ElementControllers.Num() > ElementControllerWidgets.Num())
237   Вызывает OnElementControllerAdded()
239 Иначе
241   Вызывает OnElementControllerRemoved()
```

<a id="sym-865251"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GenerateElementControllersWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 245 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GenerateElementControllersWidget()
```

AST · строки 245–275

```
247 Объявляет — const TSharedRef<SWidget> ElementsWidget = SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllersHorizontalBoxVisibility)) //Add Faders Horizontal Box + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(ElementControllersHorizontalBox, SHorizontalBox) ] //Add Fader button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(20.f) .Padding(2.f, 4.f) .AutoWidth() [ SNew(SDMXControlConsoleEditorAddButton) .OnClicked(this, &SDMXControlConsoleEditorFaderGroupControllerView::OnAddElementControllerClicked) .ToolTipText(LOCTEXT("AddFaderButton_ToolTip", "Add a new Raw Fader.")) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetAddElementControllerButtonVisibility)) ];
274 Возвращает ElementsWidget
```

<a id="sym-865252"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 277 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsSelected() const
```

AST · строки 277–287

```
279 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
280 Если (!FaderGroupController || !EditorModel.IsValid())
282   Возвращает false
285 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
286 Возвращает SelectionHandler->IsSelected(FaderGroupController)
```

<a id="sym-865253"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetExpandArrowButton

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 289 · function

```
TSharedPtr<SDMXControlConsoleEditorExpandArrowButton> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetExpandArrowButton() const
```

AST · строки 289–292

```
291 Возвращает FaderGroupControllerToolbar.IsValid() ? FaderGroupControllerToolbar->GetExpandArrowButton() : nullptr
```

<a id="sym-865254"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 294 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerAdded()
```

AST · строки 294–324

```
296 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
297 Если (!FaderGroupController)
299   Завершает вызов без значения
302 Объявляет — const TArray<UDMXControlConsoleElementController*>& ElementControllers = FaderGroupController->GetElementControllers();
304 Объявляет — const float NumSteps = ElementControllers.Num();
305 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnElementControllerAddedSlowTask", "Updating Control Console..."));
306 Вызывает Task.MakeDialogDelayed(.5f)
308 Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
310   Вызывает Task.EnterProgressFrame()
312   Если (!ElementController)
314     Переходит к следующей итерации — continue;
317   Если (ContainsElementController(ElementController))
319     Переходит к следующей итерации — continue;
322   Вызывает AddElementController(ElementController)
```

<a id="sym-865255"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::AddElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 326 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::AddElementController(UDMXControlConsoleElementController * ElementController)
```

AST · строки 326–367

```
328 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, cannot add new fader correctly.")))
330   Завершает вызов без значения
333 Если (!ensureMsgf(ElementController, TEXT("Invalid element controller, cannot add new controller widget correctly.")))
335   Завершает вызов без значения
338 Если (!ElementControllersHorizontalBox.IsValid())
340   Завершает вызов без значения
343 Объявляет — const TSharedRef<FDMXControlConsoleElementControllerModel> ElementControllerModel = MakeShared<FDMXControlConsoleElementControllerModel>(ElementController, EditorModel);
344 Объявляет — TSharedPtr<SWidget> ElementControllerWidget = nullptr;
346 Если (Cast<UDMXControlConsoleMatrixCellController>(ElementController))
348   Вызывает SAssignNew(ElementControllerWidget, SDMXControlConsoleEditorMatrixCellControllerView, ElementControllerModel, EditorModel.Get()) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllerWidgetVisibility, ElementControllerModel.ToSharedPtr()))
351 Иначе
353   Вызывает SAssignNew(ElementControllerWidget, SDMXControlConsoleEditorElementControllerView, ElementControllerModel, EditorModel.Get()) .Padding(FMargin(4.f, 0.f)) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllerWidgetVisibility, ElementControllerModel.ToSharedPtr()))
358 Вызывает ElementControllerWidgets.Add(ElementControllerWidget)
360 Объявляет — const int32 Index = ElementController->GetIndex();
361 Операция — ElementControllersHorizontalBox->InsertSlot(Index) .HAlign(HAlign_Left) .AutoWidth() [ ElementControllerWidget.ToSharedRef() ]
```

<a id="sym-865256"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 369 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved()
```

AST · строки 369–412

```
371 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
372 Если (!FaderGroupController)
374   Завершает вызов без значения
377 Объявляет — const TArray<UDMXControlConsoleElementController*>& ElementControllers = FaderGroupController->GetElementControllers();
379 Объявляет — TArray<TWeakPtr<SWidget>> ElementControllerWidgetsToRemove;
380 Перебор — for (TWeakPtr<SWidget>& Widget : ElementControllerWidgets)
382   Объявляет — const UDMXControlConsoleElementController* ElementController = [Widget]() -> const UDMXControlConsoleElementController* { if (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorElementControllerView")) { const TSharedPtr<SDMXControlConsoleEditorElementControllerView> ElementControllerView = StaticCastSharedPtr<SDMXControlConsoleEditorElementControllerView>(Widget.Pin()); return ElementControllerView.IsValid() ? ElementControllerView->GetElementController() : nullptr; } else if (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorMatrixCellControllerView")) { const TSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView> MatrixCellWidget = StaticCastSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView>(Widget.Pin()); return MatrixCellWidget.IsValid() ? MatrixCellWidget->GetMatrixCellController() : nullptr; } return nullptr; }();
399   Если (ElementController && ElementControllers.Contains(ElementController))
401     Переходит к следующей итерации — continue;
404   Вызывает ElementControllersHorizontalBox->RemoveSlot(Widget.Pin().ToSharedRef())
405   Вызывает ElementControllerWidgetsToRemove.Add(Widget)
408 Вызывает ElementControllerWidgets.RemoveAll([&ElementControllerWidgetsToRemove](TWeakPtr<SWidget>& ElementControllerWidget) { return !ElementControllerWidget.IsValid() || ElementControllerWidgetsToRemove.Contains(ElementControllerWidget); })
```

<a id="sym-865257"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved::__anonfa8a0fc70102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 383 · function

```
const UDMXControlConsoleElementController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved::__anonfa8a0fc70102()
```

Лямбда AST · строки 383–396

```
382 Захват лямбды — [Widget]
384 Если (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorElementControllerView"))
386   Объявляет — const TSharedPtr<SDMXControlConsoleEditorElementControllerView> ElementControllerView = StaticCastSharedPtr<SDMXControlConsoleEditorElementControllerView>(Widget.Pin());
387   Возвращает ElementControllerView.IsValid() ? ElementControllerView->GetElementController() : nullptr
389 Иначе
389   Если (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorMatrixCellControllerView"))
391     Объявляет — const TSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView> MatrixCellWidget = StaticCastSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView>(Widget.Pin());
392     Возвращает MatrixCellWidget.IsValid() ? MatrixCellWidget->GetMatrixCellController() : nullptr
395 Возвращает nullptr
```

<a id="sym-865258"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved::__anonfa8a0fc70202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 409 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved::__anonfa8a0fc70202(TWeakPtr<SWidget>& ElementControllerWidget)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [&ElementControllerWidgetsToRemove]
410 Возвращает !ElementControllerWidget.IsValid() || ElementControllerWidgetsToRemove.Contains(ElementControllerWidget)
```

<a id="sym-865259"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 414 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController(const UDMXControlConsoleElementController * InElementController) const
```

AST · строки 414–443

```
416 Если (!IsValid(InElementController))
418   Возвращает false
421 Объявляет — const auto IsElementControllerInUseLambda = [InElementController](const TWeakPtr<SWidget>& Widget) { const UDMXControlConsoleElementController* ElementController = [Widget]() -> const UDMXControlConsoleElementController* { if (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorElementControllerView")) { const TSharedPtr<SDMXControlConsoleEditorElementControllerView> ElementControllerView = StaticCastSharedPtr<SDMXControlConsoleEditorElementControllerView>(Widget.Pin()); return ElementControllerView.IsValid() ? ElementControllerView->GetElementController() : nullptr; } else if (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorMatrixCellControllerView")) { const TSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView> MatrixCellWidget = StaticCastSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView>(Widget.Pin()); return MatrixCellWidget.IsValid() ? MatrixCellWidget->GetMatrixCellController() : nullptr; } return nullptr; }(); return ElementController && ElementController == InElementController; };
442 Возвращает Algo::FindByPredicate(ElementControllerWidgets, IsElementControllerInUseLambda) != nullptr
```

<a id="sym-865260"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController::__anonfa8a0fc70302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 422 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController::__anonfa8a0fc70302(const TWeakPtr<SWidget>& Widget)
```

Лямбда AST · строки 422–440

```
421 Захват лямбды — [InElementController]
423 Объявляет — const UDMXControlConsoleElementController* ElementController = [Widget]() -> const UDMXControlConsoleElementController* { if (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorElementControllerView")) { const TSharedPtr<SDMXControlConsoleEditorElementControllerView> ElementControllerView = StaticCastSharedPtr<SDMXControlConsoleEditorElementControllerView>(Widget.Pin()); return ElementControllerView.IsValid() ? ElementControllerView->GetElementController() : nullptr; } else if (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorMatrixCellControllerView")) { const TSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView> MatrixCellWidget = StaticCastSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView>(Widget.Pin()); return MatrixCellWidget.IsValid() ? MatrixCellWidget->GetMatrixCellController() : nullptr; } return nullptr; }();
439 Возвращает ElementController && ElementController == InElementController
```

<a id="sym-865261"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController::__anonfa8a0fc70302::__anonfa8a0fc70402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 424 · function

```
const UDMXControlConsoleElementController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController::__anonfa8a0fc70302::__anonfa8a0fc70402()
```

Лямбда AST · строки 424–437

```
423 Захват лямбды — [Widget]
425 Если (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorElementControllerView"))
427   Объявляет — const TSharedPtr<SDMXControlConsoleEditorElementControllerView> ElementControllerView = StaticCastSharedPtr<SDMXControlConsoleEditorElementControllerView>(Widget.Pin());
428   Возвращает ElementControllerView.IsValid() ? ElementControllerView->GetElementController() : nullptr
430 Иначе
430   Если (Widget.IsValid() && Widget.Pin()->GetTypeAsString() == TEXT("SDMXControlConsoleEditorMatrixCellControllerView"))
432     Объявляет — const TSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView> MatrixCellWidget = StaticCastSharedPtr<SDMXControlConsoleEditorMatrixCellControllerView>(Widget.Pin());
433     Возвращает MatrixCellWidget.IsValid() ? MatrixCellWidget->GetMatrixCellController() : nullptr
436 Возвращает nullptr
```

<a id="sym-865262"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::UpdateExpansionState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 445 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::UpdateExpansionState()
```

AST · строки 445–458

```
447 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
448 Если (FaderGroupController)
450   Объявляет — TSharedPtr<SDMXControlConsoleEditorExpandArrowButton> ExpandArrowButton = GetExpandArrowButton();
451   Если (ExpandArrowButton.IsValid())
454     Объявляет — const bool bIsExpanded = FaderGroupController->IsExpanded();
455     Вызывает ExpandArrowButton->SetExpandArrow(FaderGroupController->IsExpanded())
```

<a id="sym-865263"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnExpandArrowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 460 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnExpandArrowClicked(bool bExpand)
```

AST · строки 460–470

```
462 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
463 Если (FaderGroupController)
465   Записывает в ViewMode значение bExpand ? EDMXControlConsoleEditorViewMode::Expanded : EDMXControlConsoleEditorViewMode::Collapsed
467   Объявляет — constexpr bool bNotifyExpansionStateChange = false;
468   Вызывает FaderGroupController->SetIsExpanded(bExpand, bNotifyExpansionStateChange)
```

<a id="sym-865264"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerGrouped

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 472 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerGrouped()
```

AST · строки 472–476

```
474 Вызывает OnElementControllerAdded()
475 Вызывает OnElementControllerRemoved()
```

<a id="sym-865265"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 478 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerFixturePatchChanged()
```

AST · строки 478–482

```
480 Вызывает OnElementControllerAdded()
481 Вызывает OnElementControllerRemoved()
```

<a id="sym-865266"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnAddElementControllerClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 484 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnAddElementControllerClicked()
```

AST · строки 484–507

```
486 Если (!FaderGroupControllerModel.IsValid())
488   Возвращает FReply::Handled()
491 Объявляет — const FScopedTransaction FaderClickedTransaction(LOCTEXT("FaderClickedTransaction", "Add Fader"));
493 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel->GetFaderGroupController();
494 Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup();
495 Если (FaderGroupController && FaderGroup && !FaderGroup->HasFixturePatch())
497   Вызывает FaderGroup->PreEditChange(nullptr)
498   Объявляет — UDMXControlConsoleRawFader* RawFader = FaderGroup->AddRawFader();
499   Вызывает FaderGroup->PostEditChange()
501   Вызывает FaderGroupController->PreEditChange(nullptr)
502   Вызывает FaderGroupController->CreateElementController(RawFader)
503   Вызывает FaderGroupController->PostEditChange()
506 Возвращает FReply::Handled()
```

<a id="sym-865267"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnViewModeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 509 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnViewModeChanged()
```

AST · строки 509–536

```
511 Объявляет — const UDMXControlConsoleEditorData* EditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
512 Если (!EditorData)
514   Завершает вызов без значения
517 Записывает в ViewMode значение EditorData->GetFaderGroupsViewMode()
519 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
520 Если (!FaderGroupController)
522   Завершает вызов без значения
525 Выбор ветви — switch (ViewMode)
527   Ветка EDMXControlConsoleEditorViewMode::Collapsed
529     Вызывает FaderGroupController->SetIsExpanded(false)
530     Выходит из ближайшего цикла или switch — break;
532   Ветка EDMXControlConsoleEditorViewMode::Expanded
533     Вызывает FaderGroupController->SetIsExpanded(true)
534     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-865268"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsCurrentViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 538 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsCurrentViewMode(EDMXControlConsoleEditorViewMode InViewMode) const
```

Результат определяет оператор == для левого операнда ViewMode и правого операнда InViewMode.

AST · строки 538–541

```
540 Возвращает ViewMode == InViewMode
```

<a id="sym-865269"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewHeightByFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 543 · function

```
FOptionalSize UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewHeightByFadersViewMode() const
```

AST · строки 543–564

```
545 Объявляет — using namespace DMXControlConsoleEditorFaderGroupControllerView::Private;
546 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
547 Если (!ControlConsoleEditorData)
549   Возвращает CollapsedViewModeHeight
552 Если (ControlConsoleEditorData->GetFadersViewMode() == EDMXControlConsoleEditorViewMode::Collapsed)
554   Возвращает CollapsedViewModeHeight
556 Иначе
556   Если (ControlConsoleEditorData->GetValueType() == EDMXControlConsoleEditorValueType::Physical)
558     Возвращает PhysicalValueTypeHeight
560   Иначе
562     Возвращает ExpandedViewModeHeight
```

<a id="sym-865270"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 566 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderColor() const
```

AST · строки 566–575

```
568 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
569 Если (!FaderGroupController)
571   Возвращает FLinearColor::White
574 Возвращает FaderGroupController->GetEditorColor()
```

<a id="sym-865271"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 577 · function

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderImage() const
```

AST · строки 577–601

```
579 Если (IsHovered())
581   Если (IsSelected())
583     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.WhiteBrush")
585   Иначе
587     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.WhiteBrush_Tansparent")
590 Иначе
592   Если (IsSelected())
594     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.WhiteBrush")
596   Иначе
598     Возвращает FAppStyle::GetBrush("NoBorder")
```

<a id="sym-865272"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBackgroundBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 603 · function

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBackgroundBorderImage() const
```

AST · строки 603–627

```
605 Если (IsHovered())
607   Если (IsSelected())
609     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.FaderGroup_Highlighted")
611   Иначе
613     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.DefaultBrush")
616 Иначе
618   Если (IsSelected())
620     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.FaderGroup_Selected")
622   Иначе
624     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.DefaultBrush")
```

<a id="sym-865273"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetViewModeVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 629 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetViewModeVisibility(EDMXControlConsoleEditorViewMode InViewMode) const
```

AST · строки 629–632

```
631 Возвращает IsCurrentViewMode(InViewMode) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865274"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllerWidgetVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 634 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllerWidgetVisibility(TSharedPtr<FDMXControlConsoleElementControllerModel> ElementControllerModel) const
```

AST · строки 634–639

```
636 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
637 Объявляет — const bool bIsVisible = ElementController && ElementController->IsMatchingFilter();
638 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865275"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 641 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddButtonVisibility() const
```

AST · строки 641–649

```
643 Объявляет — const bool bIsVisible = FaderGroupControllerModel.IsValid() && FaderGroupControllerModel->CanAddFaderGroupController() && IsCurrentViewMode(EDMXControlConsoleEditorViewMode::Collapsed);
648 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865276"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddRowButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 651 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddRowButtonVisibility() const
```

AST · строки 651–660

```
653 Если (IsCurrentViewMode(EDMXControlConsoleEditorViewMode::Expanded))
655   Возвращает EVisibility::Collapsed
658 Объявляет — const bool bIsVisble = FaderGroupControllerModel.IsValid() && FaderGroupControllerModel->CanAddFaderGroupControllerOnNewRow();
659 Возвращает bIsVisble ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-865277"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllersHorizontalBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 662 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllersHorizontalBoxVisibility() const
```

AST · строки 662–670

```
664 Объявляет — const bool bIsVisible = GetExpandArrowButton().IsValid() && GetExpandArrowButton()->IsExpanded() && IsCurrentViewMode(EDMXControlConsoleEditorViewMode::Expanded);
669 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865278"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddElementControllerButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 672 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddElementControllerButtonVisibility() const
```

AST · строки 672–676

```
674 Объявляет — const bool bIsVisble = FaderGroupControllerModel.IsValid() && FaderGroupControllerModel->CanAddElementController();
675 Возвращает bIsVisble ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865279"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetGroupColorTagImageVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.cpp, строка 678 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetGroupColorTagImageVisibility() const
```

AST · строки 678–682

```
680 Объявляет — const bool bIsVisble = FaderGroupControllerModel.IsValid() && !FaderGroupControllerModel->HasSingleFaderGroup();
681 Возвращает bIsVisble ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-865280"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 29 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFaderGroupControllerView)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-865281"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::SDMXControlConsoleEditorFaderGroupControllerView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 35 · prototype

```
SLATE_END_ARGS () UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::SDMXControlConsoleEditorFaderGroupControllerView()
```

Комментарий исходника

```
Constructor
```

<a id="sym-865282"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 38 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> & InFaderGroupControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0866.md#sym-865247)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-865283"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 41 · prototype

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865248)

Комментарий исходника

```
Gets the Fader Group Controller this view is based on
```

<a id="sym-865284"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 44 · function

```
EDMXControlConsoleEditorViewMode UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetViewMode() const
```

AST · строки 44–44

```
44 Возвращает ViewMode
```

<a id="sym-865285"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 48 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865249)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865286"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 49 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0866.md#sym-865250)

<a id="sym-865287"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GenerateElementControllersWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GenerateElementControllersWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865251)

Комментарий исходника

```
Generates ElementControllersHorizontalBox widget
```

<a id="sym-865288"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 57 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsSelected() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865252)

Комментарий исходника

```
Gets wheter this Fader Group Controller is selected or not
```

<a id="sym-865289"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetExpandArrowButton

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 60 · prototype

```
TSharedPtr<SDMXControlConsoleEditorExpandArrowButton> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetExpandArrowButton() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865253)

Комментарий исходника

```
Gets a reference to the toolbar's ExpandArrow button
```

<a id="sym-865290"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 63 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerAdded()
```

[Разбор связанной реализации](symbols-0866.md#sym-865254)

Комментарий исходника

```
Should be called when an Element Controller was added to the Fader Group Controller this view displays
```

<a id="sym-865291"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::AddElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 66 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::AddElementController(UDMXControlConsoleElementController * ElementController)
```

[Разбор связанной реализации](symbols-0866.md#sym-865255)

Комментарий исходника

```
Adds an Element Controller slot widget
```

<a id="sym-865292"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 69 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnElementControllerRemoved()
```

[Разбор связанной реализации](symbols-0866.md#sym-865256)

Комментарий исходника

```
Should be called when an Element Controller was deleted from the Fader Group Controller this view displays
```

<a id="sym-865293"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 72 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::ContainsElementController(const UDMXControlConsoleElementController * InElementController) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865259)

Комментарий исходника

```
Checks if ElementControllers array contains a reference to the given Element Controller
```

<a id="sym-865294"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::UpdateExpansionState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 75 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::UpdateExpansionState()
```

[Разбор связанной реализации](symbols-0866.md#sym-865262)

Комментарий исходника

```
Updates this widget to the last saved expansion state from the model
```

<a id="sym-865295"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnExpandArrowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 78 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnExpandArrowClicked(bool bExpand)
```

[Разбор связанной реализации](symbols-0866.md#sym-865263)

Комментарий исходника

```
Called when the Expand Arrow button is clicked
```

<a id="sym-865296"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerGrouped

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 81 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerGrouped()
```

[Разбор связанной реализации](symbols-0866.md#sym-865264)

Комментарий исходника

```
Called when the Fader Group Controller gets grouped
```

<a id="sym-865297"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 84 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnFaderGroupControllerFixturePatchChanged()
```

[Разбор связанной реализации](symbols-0866.md#sym-865265)

Комментарий исходника

```
Called when the Fixture Patch of a Fader Group in the Controller has changed
```

<a id="sym-865298"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnAddElementControllerClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 87 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnAddElementControllerClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865266)

Комментарий исходника

```
Notifies this Fader Group Controller to add a new Element Controller
```

<a id="sym-865299"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnViewModeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 90 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::OnViewModeChanged()
```

[Разбор связанной реализации](symbols-0866.md#sym-865267)

Комментарий исходника

```
Called when Fader Groups view mode is changed
```

<a id="sym-865300"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsCurrentViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 93 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::IsCurrentViewMode(EDMXControlConsoleEditorViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865268)

Комментарий исходника

```
True if the given View Mode matches the current one
```

<a id="sym-865301"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewHeightByFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 96 · prototype

```
FOptionalSize UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewHeightByFadersViewMode() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865269)

Комментарий исходника

```
Gets the height of this view according to the current Faders View Mode
```

<a id="sym-865302"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 99 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865270)

Комментарий исходника

```
Gets the border color of this view
```

<a id="sym-865303"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 102 · prototype

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBorderImage() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865271)

Комментарий исходника

```
Changes the brush when this widget is hovered
```

<a id="sym-865304"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBackgroundBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 105 · prototype

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetFaderGroupControllerViewBackgroundBorderImage() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865272)

Комментарий исходника

```
Changes the background brush when this widget is hovered
```

<a id="sym-865305"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetViewModeVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 108 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetViewModeVisibility(EDMXControlConsoleEditorViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865273)

Комментарий исходника

```
Gets the visibility of this view according to the given View Mode
```

<a id="sym-865306"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllerWidgetVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 111 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllerWidgetVisibility(TSharedPtr<FDMXControlConsoleElementControllerModel> ElementControllerModel) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865274)

Комментарий исходника

```
Gets the visibility for each Element Controller widget in this view
```

<a id="sym-865307"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 114 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddButtonVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865275)

Комментарий исходника

```
Gets the visibility of the horizontal Add Button widget
```

<a id="sym-865308"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddRowButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 117 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddRowButtonVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865276)

Комментарий исходника

```
Gets the visibility of the vertical Add Button widget
```

<a id="sym-865309"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllersHorizontalBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 120 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetElementControllersHorizontalBoxVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865277)

Комментарий исходника

```
Gets the visibility of the ElementControllersHorizontalBox widget
```

<a id="sym-865310"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddElementControllerButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 123 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetAddElementControllerButtonVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865278)

Комментарий исходника

```
Gets the visibility of the add element controller button
```

<a id="sym-865311"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetGroupColorTagImageVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFaderGroupControllerView.h, строка 126 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerView::GetGroupColorTagImageVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865279)

Комментарий исходника

```
Gets the visibility of the group color tag image
```

<a id="sym-865312"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 26 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleEditorToolbar> EditorToolbar,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 26–205

```
28 Вызывает checkf(InEditorModel, TEXT("Invalid control console editor model, can't constuct filters view correctly."))
29 Записывает в EditorModel значение InEditorModel
30 Записывает в WeakToolbarPtr значение EditorToolbar
32 Если (UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData())
34   Вызывает ControlConsoleData->GetOnDMXLibraryChanged().AddSP(this, &SDMXControlConsoleEditorFiltersView::RequestRefresh)
35   Вызывает ControlConsoleData->GetOnDMXLibraryReloaded().AddSP(this, &SDMXControlConsoleEditorFiltersView::RequestRefresh)
38 Если (UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel->GetControlConsoleEditorData())
40   Вызывает ControlConsoleEditorData->GetOnUserFiltersChanged().AddSP(this, &SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons)
43 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) +SScrollBox::Slot() .AutoSize() .Padding(8.f) [ SNew(SVerticalBox) // User filters section + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SDMXControlConsoleEditorExpandArrowButton) .IsExpanded(true) .OnExpandClicked(this, &SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility, EDMXControlConsoleFilterCategory::User) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 2.f, 2.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("DMXEditorFiltersView_UserFilters", "User")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SAssignNew(UserFiltersBox, SWrapBox) .UseAllottedSize(true) .Orientation(EOrientation::Orient_Horizontal) .Visibility(EVisibility::Collapsed) .InnerSlotPadding(FVector2D(4.f, 4.f)) ] //Attribute Name filters section + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ SNew(SDMXControlConsoleEditorExpandArrowButton) .IsExpanded(true) .OnExpandClicked(this, &SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility, EDMXControlConsoleFilterCategory::AttributeName) ] + SHorizontalBox::Slot() .Padding(2.f, 2.f, 2.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DMXEditorFiltersView_AttributeNameFilters","Attribute Names")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SAssignNew(AttributeNameFiltersBox, SWrapBox) .UseAllottedSize(true) .Orientation(EOrientation::Orient_Horizontal) .Visibility(EVisibility::Collapsed) .InnerSlotPadding(FVector2D(4.f, 4.f)) ] //Universe ID filters section +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SDMXControlConsoleEditorExpandArrowButton) .IsExpanded(true) .OnExpandClicked(this, &SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility, EDMXControlConsoleFilterCategory::UniverseID) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 2.f, 2.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("DMXEditorFiltersView_UniverseIDFilters", "Universe ID")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SAssignNew(UniverseIDFiltersBox, SWrapBox) .UseAllottedSize(true) .Orientation(EOrientation::Orient_Horizontal) .Visibility(EVisibility::Collapsed) .InnerSlotPadding(FVector2D(4.f, 4.f)) ] // Fixture ID filters section +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SDMXControlConsoleEditorExpandArrowButton) .IsExpanded(true) .OnExpandClicked(this, &SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility, EDMXControlConsoleFilterCategory::FixtureID) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 2.f, 2.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("DMXEditorFiltersView_FixtureIDFilters", "FID")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SAssignNew(FixtureIDFiltersBox, SWrapBox) .UseAllottedSize(true) .Orientation(EOrientation::Orient_Horizontal) .Visibility(EVisibility::Collapsed) .InnerSlotPadding(FVector2D(4.f, 4.f)) ] ] ]
204 Вызывает UpdateFilterButtons()
```

<a id="sym-865313"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::RequestRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 207 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::RequestRefresh()
```

AST · строки 207–213

```
209 Если (!RefreshFiltersViewTimerHandle.IsValid())
211   Записывает в RefreshFiltersViewTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXControlConsoleEditorFiltersView::UpdateFilterButtons))
```

<a id="sym-865314"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 215 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFilterButtons()
```

AST · строки 215–225

```
217 Вызывает RefreshFiltersViewTimerHandle.Invalidate()
219 Вызывает FilterModels.Reset()
221 Вызывает UpdateUserFilterButtons()
222 Вызывает UpdateAttributeNameFilterButtons()
223 Вызывает UpdateUniverseIDFilterButtons()
224 Вызывает UpdateFixtureIDFilterButtons()
```

<a id="sym-865315"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 227 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons()
```

AST · строки 227–265

```
229 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
230 Если (!ControlConsoleEditorData || !UserFiltersBox.IsValid())
232   Завершает вызов без значения
236 Вызывает FilterModels.RemoveAll( [](const TSharedPtr<FDMXControlConsoleFilterModel>& UserFilterModel) { return UserFilterModel.IsValid() && UserFilterModel->IsUserFilter(); })
242 Вызывает UserFiltersBox->ClearChildren()
243 Объявляет — const TArray<FDMXControlConsoleEditorUserFilter>& UserFilters = ControlConsoleEditorData->GetUserFilters();
244 Перебор — for (const FDMXControlConsoleEditorUserFilter& UserFilter : UserFilters)
246   Объявляет — constexpr bool bIsUserFilter = true;
247   Объявляет — const TSharedRef<FDMXControlConsoleFilterModel> FilterModel = MakeShared<FDMXControlConsoleFilterModel>(EditorModel, UserFilter.FilterLabel, UserFilter.FilterString, UserFilter.FilterColor, bIsUserFilter);
248   Вызывает FilterModel->GetOnEnableStateChanged().BindSP(this, &SDMXControlConsoleEditorFiltersView::OnFilterStateChanged)
249   Вызывает FilterModels.Add(FilterModel)
251   Операция — UserFiltersBox->AddSlot() .FillLineWhenSizeLessThan(100.f) .Padding(2.f) [ SNew(SDMXControlConsoleEditorFilterButton, FilterModel) .OnDisableAllFilters(this, &SDMXControlConsoleEditorFiltersView::OnDisableAllFilters) ]
259   Объявляет — const bool bIsUserFilterEnabled = UserFilter.bIsEnabled;
260   Если (bIsUserFilterEnabled)
262     Вызывает FilterModel->SetIsEnabled(bIsUserFilterEnabled)
```

<a id="sym-865316"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons::__anon420ed08d0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 238 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons::__anon420ed08d0102(const TSharedPtr<FDMXControlConsoleFilterModel>& UserFilterModel)
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — []
239 Возвращает UserFilterModel.IsValid() && UserFilterModel->IsUserFilter()
```

<a id="sym-865317"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateAttributeNameFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 267 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateAttributeNameFilterButtons()
```

AST · строки 267–293

```
269 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
270 Если (!ControlConsoleEditorData || !AttributeNameFiltersBox.IsValid())
272   Завершает вызов без значения
275 Объявляет — const FLinearColor AttributeNameFiltersColor = FStyleColors::AccentRed.GetSpecifiedColor();
277 Вызывает AttributeNameFiltersBox->ClearChildren()
278 Объявляет — const TArray<FString>& AttributeNameFilters = ControlConsoleEditorData->GetAttributeNameFilters();
279 Перебор — for (const FString& AttributeNameFilter : AttributeNameFilters)
281   Объявляет — const TSharedRef<FDMXControlConsoleFilterModel> FilterModel = MakeShared<FDMXControlConsoleFilterModel>(EditorModel, AttributeNameFilter, AttributeNameFilter, AttributeNameFiltersColor);
282   Вызывает FilterModel->GetOnEnableStateChanged().BindSP(this, &SDMXControlConsoleEditorFiltersView::OnFilterStateChanged)
283   Вызывает FilterModels.Add(FilterModel)
285   Операция — AttributeNameFiltersBox->AddSlot() .FillLineWhenSizeLessThan(100.f) .Padding(2.f) [ SNew(SDMXControlConsoleEditorFilterButton, FilterModel) .OnDisableAllFilters(this, &SDMXControlConsoleEditorFiltersView::OnDisableAllFilters) ]
```

<a id="sym-865318"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUniverseIDFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 295 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUniverseIDFilterButtons()
```

AST · строки 295–321

```
297 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
298 Если (!ControlConsoleEditorData || !UniverseIDFiltersBox.IsValid())
300   Завершает вызов без значения
303 Объявляет — const FLinearColor UniverseIDFiltersColor = FStyleColors::AccentBlue.GetSpecifiedColor();
305 Вызывает UniverseIDFiltersBox->ClearChildren()
306 Объявляет — const TArray<FString>& UniverseIDFilters = ControlConsoleEditorData->GetUniverseIDFilters();
307 Перебор — for (const FString& UniverseIDFilter : UniverseIDFilters)
309   Объявляет — const TSharedRef<FDMXControlConsoleFilterModel> FilterModel = MakeShared<FDMXControlConsoleFilterModel>(EditorModel, UniverseIDFilter, UniverseIDFilter, UniverseIDFiltersColor);
310   Вызывает FilterModel->GetOnEnableStateChanged().BindSP(this, &SDMXControlConsoleEditorFiltersView::OnFilterStateChanged)
311   Вызывает FilterModels.Add(FilterModel)
313   Операция — UniverseIDFiltersBox->AddSlot() .FillLineWhenSizeLessThan(100.f) .Padding(2.f) [ SNew(SDMXControlConsoleEditorFilterButton, FilterModel) .OnDisableAllFilters(this, &SDMXControlConsoleEditorFiltersView::OnDisableAllFilters) ]
```

<a id="sym-865319"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFixtureIDFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 323 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFixtureIDFilterButtons()
```

AST · строки 323–349

```
325 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
326 Если (!ControlConsoleEditorData || !FixtureIDFiltersBox.IsValid())
328   Завершает вызов без значения
331 Объявляет — const FLinearColor FixtureIDFiltersColor = FStyleColors::AccentYellow.GetSpecifiedColor();
333 Вызывает FixtureIDFiltersBox->ClearChildren()
334 Объявляет — const TArray<FString>& FixtureIDFilters = ControlConsoleEditorData->GetFixtureIDFilters();
335 Перебор — for (const FString& FixtureIDFilter : FixtureIDFilters)
337   Объявляет — const TSharedRef<FDMXControlConsoleFilterModel> FilterModel = MakeShared<FDMXControlConsoleFilterModel>(EditorModel, FixtureIDFilter, FixtureIDFilter, FixtureIDFiltersColor);
338   Вызывает FilterModel->GetOnEnableStateChanged().BindSP(this, &SDMXControlConsoleEditorFiltersView::OnFilterStateChanged)
339   Вызывает FilterModels.Add(FilterModel)
341   Операция — FixtureIDFiltersBox->AddSlot() .FillLineWhenSizeLessThan(100.f) .Padding(2.f) [ SNew(SDMXControlConsoleEditorFilterButton, FilterModel) .OnDisableAllFilters(this, &SDMXControlConsoleEditorFiltersView::OnDisableAllFilters) ]
```

<a id="sym-865320"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnFilterStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 351 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnFilterStateChanged(TSharedPtr<FDMXControlConsoleFilterModel> FilterModel)
```

AST · строки 351–397

```
353 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolbar> Toolbar = WeakToolbarPtr.Pin();
354 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
355 Если (!FilterModel.IsValid() || !Toolbar || !ControlConsoleEditorData)
357   Завершает вызов без значения
360 Объявляет — const TSharedPtr<SFilterSearchBox>& FilterSearchBox = Toolbar->GetFilterSearchBox();
361 Если (!FilterSearchBox)
363   Завершает вызов без значения
367 Объявляет — const FString& FilterLabel = FilterModel->GetFilterLabel();
368 Объявляет — FDMXControlConsoleEditorUserFilter* UserFilter = ControlConsoleEditorData->FindUserFilter(FilterLabel);
369 Если (UserFilter)
371   Записывает в UserFilter->bIsEnabled значение FilterModel->IsEnabled()
375 Объявляет — FString NewSearchBoxString = FilterSearchBox->GetText().ToString();
377 Объявляет — const FString& FilterString = FilterModel->GetFilterString();
378 Если (FilterModel->IsEnabled() && NewSearchBoxString.IsEmpty())
380   Записывает в NewSearchBoxString значение FilterString
382 Иначе
382   Если (FilterModel->IsEnabled() && !NewSearchBoxString.Contains(FilterString))
384     Записывает в NewSearchBoxString значение FString::Format(TEXT("{0}, {1}"), { NewSearchBoxString, FilterString })
386   Иначе
386     Если (!FilterModel->IsEnabled() && NewSearchBoxString.Contains(FilterString))
388       Объявляет — const TArray<FString> StringsToReplace = { TEXT(", ") + FilterString, FilterString + TEXT(", "), FilterString };
389       Перебор — for (const FString& StringToReplace : StringsToReplace)
391         Записывает в NewSearchBoxString значение NewSearchBoxString.Replace(*StringToReplace, TEXT(""))
395 Вызывает FilterSearchBox->SetText(FText::FromString(NewSearchBoxString.ToLower()))
396 Вызывает FSlateApplication::Get().SetUserFocus(0, FilterSearchBox.ToSharedRef())
```

<a id="sym-865321"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnDisableAllFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 399 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnDisableAllFilters()
```

AST · строки 399–408

```
401 Перебор — for (const TSharedPtr<FDMXControlConsoleFilterModel>& FilterModel : FilterModels)
403   Если (FilterModel.IsValid())
405     Вызывает FilterModel->SetIsEnabled(false)
```

<a id="sym-865322"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.cpp, строка 410 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility(bool bIsNotVisible,EDMXControlConsoleFilterCategory FilterCategory)
```

AST · строки 410–444

```
412 Объявляет — const EVisibility NewVisibility = bIsNotVisible ? EVisibility::Collapsed : EVisibility::Visible;
414 Выбор ветви — switch (FilterCategory)
416   Ветка EDMXControlConsoleFilterCategory::User
417     Если (UserFiltersBox.IsValid())
419       Вызывает UserFiltersBox->SetVisibility(NewVisibility)
421     Выходит из ближайшего цикла или switch — break;
422   Ветка EDMXControlConsoleFilterCategory::AttributeName
423     Если (AttributeNameFiltersBox.IsValid())
425       Вызывает AttributeNameFiltersBox->SetVisibility(NewVisibility)
427     Выходит из ближайшего цикла или switch — break;
428   Ветка EDMXControlConsoleFilterCategory::UniverseID
429     Если (UniverseIDFiltersBox.IsValid())
431       Вызывает UniverseIDFiltersBox->SetVisibility(NewVisibility)
433     Выходит из ближайшего цикла или switch — break;
434   Ветка EDMXControlConsoleFilterCategory::FixtureID
435     Если (FixtureIDFiltersBox.IsValid())
437       Вызывает FixtureIDFiltersBox->SetVisibility(NewVisibility)
439     Выходит из ближайшего цикла или switch — break;
440   Ветка default
441     Вызывает checkf(0, TEXT("Undefined enum value"))
442     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-865323"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 31 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFiltersView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFiltersView)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-865324"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 34 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFiltersView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865325"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::RequestRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 41 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0866.md#sym-865313)

Комментарий исходника

```
Requests the refreshing of the filters view
```

<a id="sym-865326"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 44 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFilterButtons()
```

[Разбор связанной реализации](symbols-0866.md#sym-865314)

Комментарий исходника

```
Updates all the filter models based on the Control Console Editor Data
```

<a id="sym-865327"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 47 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUserFilterButtons()
```

[Разбор связанной реализации](symbols-0866.md#sym-865315)

Комментарий исходника

```
Updates the user filter models based on the Control Console Editor Data
```

<a id="sym-865328"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateAttributeNameFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 50 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateAttributeNameFilterButtons()
```

[Разбор связанной реализации](symbols-0866.md#sym-865317)

Комментарий исходника

```
Updates the attribute name filter models based on the Control Console Editor Data
```

<a id="sym-865329"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUniverseIDFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 53 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateUniverseIDFilterButtons()
```

[Разбор связанной реализации](symbols-0866.md#sym-865318)

Комментарий исходника

```
Updates the universe ID filter models based on the Control Console Editor Data
```

<a id="sym-865330"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFixtureIDFilterButtons

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 56 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::UpdateFixtureIDFilterButtons()
```

[Разбор связанной реализации](symbols-0866.md#sym-865319)

Комментарий исходника

```
Updates the fixture ID filter models based on the Control Console Editor Data
```

<a id="sym-865331"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnFilterStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 59 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnFilterStateChanged(TSharedPtr<FDMXControlConsoleFilterModel> FilterModel)
```

[Разбор связанной реализации](symbols-0866.md#sym-865320)

Комментарий исходника

```
Called whenever the state of a filter has changed
```

<a id="sym-865332"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnDisableAllFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 62 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnDisableAllFilters()
```

[Разбор связанной реализации](symbols-0866.md#sym-865321)

Комментарий исходника

```
Called to disable all filters
```

<a id="sym-865333"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorFiltersView.h, строка 65 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFiltersView::OnSetFiltersBoxVisibility(bool bIsNotVisible,EDMXControlConsoleFilterCategory FilterCategory)
```

[Разбор связанной реализации](symbols-0866.md#sym-865322)

Комментарий исходника

```
Sets the visibility of a filters box, depending on the given filter category
```

<a id="sym-865334"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 19 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Construct(const FArguments & InArgs,UDMXControlConsoleEditorGlobalLayoutRow * InLayoutRow,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 19–40

```
21 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, cannot create layout row view correctly.")))
23   Завершает вызов без значения
26 Если (!ensureMsgf(InLayoutRow, TEXT("Invalid layout row, cannot create layout row view correctly.")))
28   Завершает вызов без значения
31 Записывает в EditorModel значение InEditorModel
32 Записывает в LayoutRow значение InLayoutRow
34 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorLayoutRowView::Refresh)
36 Операция — ChildSlot [ SAssignNew(FaderGroupControllersHorizontalBox, SHorizontalBox) ]
```

<a id="sym-865335"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::FindFaderGroupControllerView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 42 · function

```
TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::FindFaderGroupControllerView(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

AST · строки 42–58

```
44 Если (FaderGroupController)
46   Объявляет — const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>* FaderGroupControllerViewPtr = Algo::FindByPredicate(FaderGroupControllerViews, [FaderGroupController](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& WeakFaderGroupControllerView) { return WeakFaderGroupControllerView.IsValid() && WeakFaderGroupControllerView.Pin()->GetFaderGroupController() == FaderGroupController; });
51   Если (FaderGroupControllerViewPtr)
53     Возвращает FaderGroupControllerViewPtr->Pin()
57 Возвращает nullptr
```

<a id="sym-865336"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::FindFaderGroupControllerView::__anon919786aa0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 47 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::FindFaderGroupControllerView::__anon919786aa0102(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& WeakFaderGroupControllerView)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [FaderGroupController]
48 Возвращает WeakFaderGroupControllerView.IsValid() && WeakFaderGroupControllerView.Pin()->GetFaderGroupController() == FaderGroupController
```

<a id="sym-865337"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 60 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 60–81

```
62 Если (!ensureMsgf(LayoutRow.IsValid(), TEXT("Invalid layout row, cannot update fader group row view state correctly.")))
64   Завершает вызов без значения
67 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = LayoutRow->GetFaderGroupControllers();
68 Если (FaderGroupControllers.Num() == FaderGroupControllerViews.Num())
70   Завершает вызов без значения
73 Если (FaderGroupControllers.Num() > FaderGroupControllerViews.Num())
75   Вызывает OnFaderGroupControllerAdded()
77 Иначе
79   Вызывает OnFaderGroupControllerRemoved()
```

<a id="sym-865338"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Refresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 83 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Refresh()
```

AST · строки 83–92

```
85 Если (FaderGroupControllersHorizontalBox.IsValid())
87   Вызывает FaderGroupControllersHorizontalBox->ClearChildren()
88   Вызывает FaderGroupControllerViews.Reset(FaderGroupControllerViews.Num())
89   Вызывает OnFaderGroupControllerAdded()
90   Вызывает OnFaderGroupControllerRemoved()
```

<a id="sym-865339"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 94 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerAdded()
```

AST · строки 94–116

```
96 Если (!LayoutRow.IsValid())
98   Завершает вызов без значения
101 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = LayoutRow->GetFaderGroupControllers();
103 Объявляет — const float NumSteps = FaderGroupControllers.Num();
104 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnFaderGroupControllerAddedSlowTask", "Updating Control Console..."));
105 Вызывает Task.MakeDialogDelayed(.5f)
107 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
109   Вызывает Task.EnterProgressFrame()
111   Если (FaderGroupController && !ContainsFaderGroupController(FaderGroupController))
113     Вызывает AddFaderGroupController(FaderGroupController)
```

<a id="sym-865340"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::AddFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 118 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::AddFaderGroupController(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 118–165

```
120 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, cannot add new fader group controller view correctly.")))
122   Завершает вызов без значения
125 Если (!ensureMsgf(FaderGroupController, TEXT("Invalid fader group controller, cannot add new fader group controller view correctly.")))
127   Завершает вызов без значения
130 Если (!LayoutRow.IsValid() || !FaderGroupControllersHorizontalBox.IsValid())
132   Завершает вызов без значения
135 Объявляет — const TSharedRef<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = MakeShared<FDMXControlConsoleFaderGroupControllerModel>(FaderGroupController, EditorModel);
136 Объявляет — const TSharedRef<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerWidget = SNew(SDMXControlConsoleEditorFaderGroupControllerView, FaderGroupControllerModel, EditorModel.Get()) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorLayoutRowView::GetFaderGroupControllerViewVisibility, FaderGroupControllerModel));
140 Объявляет — const int32 Index = LayoutRow->GetIndex(FaderGroupController);
141 Если (FaderGroupControllerViews.IsValidIndex(Index))
143   Вызывает FaderGroupControllerViews.Insert(FaderGroupControllerWidget, Index)
145   Операция — FaderGroupControllersHorizontalBox->InsertSlot(Index) .AutoWidth() .HAlign(HAlign_Left) .Padding(8.f, 0.f) [ FaderGroupControllerWidget ]
153 Иначе
155   Вызывает FaderGroupControllerViews.Add(FaderGroupControllerWidget)
157   Операция — FaderGroupControllersHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .Padding(8.f, 0.f) [ FaderGroupControllerWidget ]
```

<a id="sym-865341"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 167 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerRemoved()
```

AST · строки 167–196

```
169 Если (!LayoutRow.IsValid())
171   Завершает вызов без значения
174 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = LayoutRow->GetFaderGroupControllers();
176 Объявляет — TArray<TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>> FaderGroupControllerViewsToRemove;
177 Перебор — for (const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView : FaderGroupControllerViews)
179   Если (!FaderGroupControllerView.IsValid())
181     Переходит к следующей итерации — continue;
184   Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerView.Pin()->GetFaderGroupController();
185   Если (!FaderGroupController || !FaderGroupControllers.Contains(FaderGroupController))
187     Вызывает FaderGroupControllersHorizontalBox->RemoveSlot(FaderGroupControllerView.Pin().ToSharedRef())
188     Вызывает FaderGroupControllerViewsToRemove.Add(FaderGroupControllerView)
192 Вызывает FaderGroupControllerViews.RemoveAll([&FaderGroupControllerViewsToRemove](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView) { return !FaderGroupControllerView.IsValid() || FaderGroupControllerViewsToRemove.Contains(FaderGroupControllerView); })
```

<a id="sym-865342"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerRemoved::__anon919786aa0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 193 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerRemoved::__anon919786aa0202(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&FaderGroupControllerViewsToRemove]
194 Возвращает !FaderGroupControllerView.IsValid() || FaderGroupControllerViewsToRemove.Contains(FaderGroupControllerView)
```

<a id="sym-865343"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::ContainsFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 198 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::ContainsFaderGroupController(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 198–218

```
200 Если (!FaderGroupController)
202   Возвращает false
205 Объявляет — const bool bContainsFaderGroupController = Algo::FindByPredicate(FaderGroupControllerViews, [FaderGroupController](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView) { if (FaderGroupControllerView.IsValid()) { const UDMXControlConsoleFaderGroupController* OtherFaderGroupController = FaderGroupControllerView.Pin()->GetFaderGroupController(); return OtherFaderGroupController == FaderGroupController; } return false; }) != nullptr;
217 Возвращает bContainsFaderGroupController
```

<a id="sym-865344"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::ContainsFaderGroupController::__anon919786aa0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 207 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::ContainsFaderGroupController::__anon919786aa0302(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView)
```

Лямбда AST · строки 207–215

```
206 Захват лямбды — [FaderGroupController]
208 Если (FaderGroupControllerView.IsValid())
210   Объявляет — const UDMXControlConsoleFaderGroupController* OtherFaderGroupController = FaderGroupControllerView.Pin()->GetFaderGroupController();
211   Возвращает OtherFaderGroupController == FaderGroupController
214 Возвращает false
```

<a id="sym-865345"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::GetFaderGroupControllerViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.cpp, строка 220 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::GetFaderGroupControllerViewVisibility(TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel) const
```

AST · строки 220–229

```
222 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr;
223 Объявляет — const bool bIsVisible = FaderGroupController && FaderGroupController->IsActive() && FaderGroupController->IsMatchingFilter();
228 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865346"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 24 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorLayoutRowView)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-865347"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 27 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865348"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::GetLayoutRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 33 · function

```
UDMXControlConsoleEditorGlobalLayoutRow * UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::GetLayoutRow() const
```

Возвращает результат LayoutRow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает LayoutRow.Get()
```

<a id="sym-865349"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::FindFaderGroupControllerView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 36 · prototype

```
TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::FindFaderGroupControllerView(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865335)

Комментарий исходника

```
Finds the matching Fader Group Controller view by the given Fader Group Controller, if valid
```

<a id="sym-865350"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 40 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0866.md#sym-865337)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865351"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Refresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 45 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::Refresh()
```

[Разбор связанной реализации](symbols-0866.md#sym-865338)

Комментарий исходника

```
Refreshes layout row
```

<a id="sym-865352"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 48 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerAdded()
```

[Разбор связанной реализации](symbols-0866.md#sym-865339)

Комментарий исходника

```
Should be called when a Fader Group Controller was added to the Layout Row this view displays
```

<a id="sym-865353"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::AddFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 51 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::AddFaderGroupController(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0866.md#sym-865340)

Комментарий исходника

```
Adds a Fader Group Controller slot widget
```

<a id="sym-865354"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 54 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::OnFaderGroupControllerRemoved()
```

[Разбор связанной реализации](symbols-0866.md#sym-865341)

Комментарий исходника

```
Should be called when a Fader Group Controller was deleted from the Layout Row this view displays
```

<a id="sym-865355"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::ContainsFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 57 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::ContainsFaderGroupController(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0866.md#sym-865343)

Комментарий исходника

```
Checks if the FaderGroupControllerViews array contains a reference to the given Fader Group Controller
```

<a id="sym-865356"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::GetFaderGroupControllerViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutRowView.h, строка 60 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorLayoutRowView::GetFaderGroupControllerViewVisibility(TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865345)

Комментарий исходника

```
Gets visibility for each Fader Group Controller view in this row
```

<a id="sym-865357"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 27 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 27–55

```
29 Вызывает checkf(InEditorModel, TEXT("Invalid control console editor model, can't constuct layout view correctly."))
30 Записывает в EditorModel значение InEditorModel
32 Если (UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts())
34   Вызывает ControlConsoleLayouts->GetOnActiveLayoutChanged().AddSP(this, &SDMXControlConsoleEditorLayoutView::OnActiveLayoutChanged)
35   Вызывает ControlConsoleLayouts->GetOnLayoutModeChanged().AddSP(this, &SDMXControlConsoleEditorLayoutView::UpdateLayout)
38 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.DefaultBrush")) .Padding(10.f) [ SAssignNew(LayoutBox, SHorizontalBox) ] ]
48 Вызывает UpdateLayout()
50 Объявляет — const TSharedRef<SWidget> SharedThis = AsShared();
51 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([SharedThis]() { FSlateApplication::Get().SetKeyboardFocus(SharedThis); }))
```

<a id="sym-865358"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Construct::__anonb9d54cd20102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 52 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Construct::__anonb9d54cd20102()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [SharedThis]
53 Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis)
```

<a id="sym-865359"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 57 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 57–65

```
59 Если (!ensureMsgf(Layout.IsValid(), TEXT("Invalid layout, can't update control console state correctly.")))
61   Завершает вызов без значения
64 Вызывает Layout->RequestRefresh()
```

<a id="sym-865360"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 67 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 67–76

```
69 Если (EditorModel.IsValid())
71   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
72   Вызывает SelectionHandler->ClearSelection()
75 Возвращает FReply::Handled()
```

<a id="sym-865361"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 78 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 78–107

```
80 Объявляет — const TArray<UClass*> MatchingContextClasses = { UDMXControlConsoleEditorModel::StaticClass(), UDMXControlConsoleData::StaticClass(), UDMXControlConsoleEditorLayouts::StaticClass(), UDMXControlConsoleEditorGlobalLayoutBase::StaticClass(), UDMXControlConsoleEditorGlobalLayoutRow::StaticClass() };
89 Объявляет — const bool bMatchesContext = Algo::AnyOf(TransactionObjectContexts, [this, MatchingContextClasses](const TPair<UObject*, FTransactionObjectEvent>& Pair) { bool bMatchesClasses = false; const UObject* Object = Pair.Key; if (IsValid(Object)) { const UClass* ObjectClass = Object->GetClass(); bMatchesClasses = Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); }); } return bMatchesClasses; });
106 Возвращает bMatchesContext
```

<a id="sym-865362"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext::__anonb9d54cd20202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 91 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext::__anonb9d54cd20202(const TPair<UObject*, FTransactionObjectEvent>& Pair)
```

Лямбда AST · строки 91–104

```
90 Захват лямбды — [this, MatchingContextClasses]
92 Объявляет — bool bMatchesClasses = false;
93 Объявляет — const UObject* Object = Pair.Key;
94 Если (IsValid(Object))
96   Объявляет — const UClass* ObjectClass = Object->GetClass();
97   Записывает в bMatchesClasses значение Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); })
103 Возвращает bMatchesClasses
```

<a id="sym-865363"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext::__anonb9d54cd20202::__anonb9d54cd20302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 98 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext::__anonb9d54cd20202::__anonb9d54cd20302(UClass* InClass)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [ObjectClass]
99 Возвращает IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass)
```

<a id="sym-865364"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 109 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostUndo(bool bSuccess)
```

AST · строки 109–116

```
111 Вызывает UpdateLayout()
112 Если (EditorModel.IsValid())
114   Вызывает EditorModel->RequestUpdateEditorModel()
```

<a id="sym-865365"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 118 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostRedo(bool bSuccess)
```

AST · строки 118–125

```
120 Вызывает UpdateLayout()
121 Если (EditorModel.IsValid())
123   Вызывает EditorModel->RequestUpdateEditorModel()
```

<a id="sym-865366"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::UpdateLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 127 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::UpdateLayout()
```

AST · строки 127–185

```
129 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, can't update layout view correctly.")))
131   Завершает вызов без значения
134 Объявляет — const UDMXControlConsoleEditorLayouts* EditorConsoleLayouts = EditorModel->GetControlConsoleLayouts();
135 Если (!EditorConsoleLayouts || !LayoutBox.IsValid())
137   Завершает вызов без значения
140 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = EditorConsoleLayouts->GetActiveLayout();
141 Если (!ActiveLayout)
143   Завершает вызов без значения
146 Объявляет — const EDMXControlConsoleLayoutMode LayoutMode = ActiveLayout->GetLayoutMode();
147 Объявляет — TSharedPtr<SDMXControlConsoleEditorLayout> NewLayoutWidget;
148 Выбор ветви — switch (LayoutMode)
150   Ветка EDMXControlConsoleLayoutMode::Horizontal
152     Записывает в NewLayoutWidget значение SNew(SDMXControlConsoleEditorHorizontalLayout, ActiveLayout, EditorModel.Get())
153     Выходит из ближайшего цикла или switch — break;
155   Ветка EDMXControlConsoleLayoutMode::Vertical
157     Записывает в NewLayoutWidget значение SNew(SDMXControlConsoleEditorVerticalLayout, ActiveLayout, EditorModel.Get())
158     Выходит из ближайшего цикла или switch — break;
160   Ветка EDMXControlConsoleLayoutMode::Grid
162     Записывает в NewLayoutWidget значение SNew(SDMXControlConsoleEditorGridLayout, ActiveLayout, EditorModel.Get())
163     Выходит из ближайшего цикла или switch — break;
165   Ветка default
166     Записывает в NewLayoutWidget значение SNew(SDMXControlConsoleEditorGridLayout, ActiveLayout, EditorModel.Get())
167     Выходит из ближайшего цикла или switch — break;
170 Если (!ensureMsgf(NewLayoutWidget.IsValid(), TEXT("Invalid layout widget, cannot update layout correctly.")))
172   Завершает вызов без значения
175 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* CurrentLayout = Layout.IsValid() ? Layout->GetEditorLayout() : nullptr;
176 Если (ActiveLayout != CurrentLayout || !IsCurrentLayoutWidgetType(NewLayoutWidget->GetType()))
178   Записывает в Layout значение NewLayoutWidget
179   Вызывает LayoutBox->ClearChildren()
180   Операция — LayoutBox->AddSlot() [ Layout.ToSharedRef() ]
```

<a id="sym-865367"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::IsCurrentLayoutWidgetType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 187 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutView::IsCurrentLayoutWidgetType(const FName & InWidgetTypeName) const
```

AST · строки 187–196

```
189 Если (Layout.IsValid())
191   Объявляет — const FName& WidgetTypeName = Layout->GetType();
192   Возвращает WidgetTypeName == InWidgetTypeName
195 Возвращает false
```

<a id="sym-865368"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.cpp, строка 198 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnActiveLayoutChanged(const UDMXControlConsoleEditorGlobalLayoutBase * ActiveLayout)
```

AST · строки 198–204

```
200 Если (ActiveLayout)
202   Вызывает UpdateLayout()
```

<a id="sym-865369"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 23 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorLayoutView)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-865370"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 26 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865371"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 33 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-865372"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 34 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865360)

<a id="sym-865373"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 35 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0866.md#sym-865359)

<a id="sym-865374"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 39 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutView::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865361)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-865375"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 40 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865364)

<a id="sym-865376"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 41 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865365)

<a id="sym-865377"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::UpdateLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 46 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::UpdateLayout()
```

[Разбор связанной реализации](symbols-0866.md#sym-865366)

Комментарий исходника

```
Updates Control Console layout, according to current layout mode
```

<a id="sym-865378"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::IsCurrentLayoutWidgetType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 49 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutView::IsCurrentLayoutWidgetType(const FName & InWidgetTypeName) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865367)

Комментарий исходника

```
True if the current layout widget's type name matches the given one
```

<a id="sym-865379"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorLayoutView.h, строка 52 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutView::OnActiveLayoutChanged(const UDMXControlConsoleEditorGlobalLayoutBase * ActiveLayout)
```

[Разбор связанной реализации](symbols-0866.md#sym-865368)

Комментарий исходника

```
Called when the current Active Layout has changed
```

<a id="sym-865380"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 41 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleElementControllerModel> & InElementControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 41–121

```
43 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, can't constuct matrix cell controller view correctly.")))
45   Завершает вызов без значения
48 Если (!ensureMsgf(InElementControllerModel.IsValid(), TEXT("Invalid element controller model, cannot create matrix cell controller view correctly.")))
50   Завершает вызов без значения
53 Записывает в EditorModel значение InEditorModel
54 Записывает в MatrixCellControllerModel значение InElementControllerModel
56 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorMatrixCellControllerView::OnEditorModelUpdated)
58 Операция — ChildSlot [ SNew(SHorizontalBox) // Matrix Cell section + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(TAttribute<FOptionalSize>::CreateSP(this, &SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellControllerHeightByFadersViewMode)) [ SNew(SBorder) .BorderImage(this, &SDMXControlConsoleEditorMatrixCellControllerView::GetBorderImage) [ SNew(SVerticalBox) // Matrix Cell Label + SVerticalBox::Slot() .Padding(0.f, 1.f, 0.f, 0.f) .AutoHeight() [ SNew(SBox) .HeightOverride(8.f) .Padding(1.f) [ SNew(SImage) .Image(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.FaderGroupTag")) .ColorAndOpacity(this, &SDMXControlConsoleEditorMatrixCellControllerView::GetLabelBorderColor) ] ] // Matrix Cell Expand button + SVerticalBox::Slot() .Padding(0.f, 4.f, 0.f, 0.f) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellLabelText) .Justification(ETextJustify::Center) ] // Matrix Cell Text Label + SVerticalBox::Slot() .Padding(0.f, 2.f, 0.f, 0.f) .AutoHeight() [ SAssignNew(ExpandArrowButton, SDMXControlConsoleEditorExpandArrowButton) .ToolTipText(LOCTEXT("MatrixCellExpandArrowButton_Tooltip", "Switch expansion state of the cell")) ] ] ] ] // Matrix Cell Faders section + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() [ SAssignNew(CellAttributeControllersHorizontalBox, SHorizontalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllersHorizontalBoxVisibility)) ] ]
```

<a id="sym-865381"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 123 · function

```
UDMXControlConsoleMatrixCellController * UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellController() const
```

AST · строки 123–127

```
125 Объявляет — UDMXControlConsoleElementController* ElementController = MatrixCellControllerModel.IsValid() ? MatrixCellControllerModel->GetElementController() : nullptr;
126 Возвращает Cast<UDMXControlConsoleMatrixCellController>(ElementController)
```

<a id="sym-865382"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCell

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 129 · function

```
UDMXControlConsoleFixturePatchMatrixCell * UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCell() const
```

AST · строки 129–132

```
131 Возвращает MatrixCellControllerModel.IsValid() ? MatrixCellControllerModel->GetMatrixCellElement() : nullptr
```

<a id="sym-865383"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 134 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 134–153

```
136 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
138   Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = GetMatrixCell();
139   Если (!MatrixCell)
141     Возвращает FReply::Unhandled()
144   Если (ExpandArrowButton.IsValid())
146     Вызывает ExpandArrowButton->ToggleExpandArrow()
149   Возвращает FReply::Handled()
152 Возвращает FReply::Unhandled()
```

<a id="sym-865384"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 155 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 155–177

```
157 Объявляет — const UDMXControlConsoleMatrixCellController* MatrixCellController = GetMatrixCellController();
158 Если (!ensureMsgf(MatrixCellController, TEXT("Invalid matrix cell controller, cannot update matrix cell controller view state correctly.")))
160   Завершает вызов без значения
163 Объявляет — const TArray<UDMXControlConsoleCellAttributeController*>& CellAttributeControllers = MatrixCellController->GetCellAttributeControllers();
164 Если (CellAttributeControllers.Num() == CellAttributeControllerViews.Num())
166   Завершает вызов без значения
169 Если (CellAttributeControllers.Num() > CellAttributeControllerViews.Num())
171   Вызывает OnCellAttributeControllerAdded()
173 Иначе
175   Вызывает OnCellAttributeControllerRemoved()
```

<a id="sym-865385"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 179 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerAdded()
```

AST · строки 179–209

```
181 Объявляет — const UDMXControlConsoleMatrixCellController* MatrixCellController = GetMatrixCellController();
182 Если (!ensureMsgf(MatrixCellController, TEXT("Invalid matrix cell controller, cannot add element contorller view correctly.")))
184   Завершает вызов без значения
187 Объявляет — const TArray<UDMXControlConsoleCellAttributeController*>& CellAttributeControllers = MatrixCellController->GetCellAttributeControllers();
189 Объявляет — const float NumSteps = CellAttributeControllers.Num();
190 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnCellAttributeControllerAddedSlowTask", "Updating Control Console..."));
191 Вызывает Task.MakeDialogDelayed(.5f)
193 Перебор — for (UDMXControlConsoleCellAttributeController* CellAttributeController : CellAttributeControllers)
195   Вызывает Task.EnterProgressFrame()
197   Если (!CellAttributeController)
199     Переходит к следующей итерации — continue;
202   Если (ContainsCellAttributeController(CellAttributeController))
204     Переходит к следующей итерации — continue;
207   Вызывает AddCellAttributeController(CellAttributeController)
```

<a id="sym-865386"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::AddCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 211 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::AddCellAttributeController(UDMXControlConsoleCellAttributeController * CellAttributeController)
```

AST · строки 211–243

```
213 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, cannot add element controller view correctly.")))
215   Завершает вызов без значения
218 Если (!ensureMsgf(CellAttributeController, TEXT("Invalid cell attribute controller, cannot add element controller view correctly.")))
220   Завершает вызов без значения
223 Если (!CellAttributeControllersHorizontalBox.IsValid())
225   Завершает вызов без значения
228 Объявляет — const TSharedRef<FDMXControlConsoleElementControllerModel> NewElementControllerModel = MakeShared<FDMXControlConsoleElementControllerModel>(CellAttributeController, EditorModel);
229 Объявляет — const TSharedRef<SDMXControlConsoleEditorElementControllerView> ElementControllerView = SNew(SDMXControlConsoleEditorElementControllerView, NewElementControllerModel, EditorModel.Get()) .Padding(FMargin(2.f, 0.f)) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllerWidgetVisibility, NewElementControllerModel.ToSharedPtr()));
234 Вызывает CellAttributeControllerViews.Add(ElementControllerView)
236 Объявляет — const int32 Index = CellAttributeController->GetIndex();
237 Операция — CellAttributeControllersHorizontalBox->InsertSlot(Index) .AutoWidth() .HAlign(HAlign_Left) [ ElementControllerView ]
```

<a id="sym-865387"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 245 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerRemoved()
```

AST · строки 245–275

```
247 Объявляет — const UDMXControlConsoleMatrixCellController* MatrixCellController = GetMatrixCellController();
248 Если (!ensureMsgf(MatrixCellController, TEXT("Invalid matrix cell controller, cannot remove the controller view correctly.")))
250   Завершает вызов без значения
253 Объявляет — const TArray<UDMXControlConsoleCellAttributeController*>& CellAttributeControllers = MatrixCellController->GetCellAttributeControllers();
255 Объявляет — TArray<TWeakPtr<SDMXControlConsoleEditorElementControllerView>> CellAttributeControllerViewsToRemove;
256 Перебор — for (TWeakPtr<SDMXControlConsoleEditorElementControllerView>& CellAttributeControllerView : CellAttributeControllerViews)
258   Если (!CellAttributeControllerView.IsValid())
260     Переходит к следующей итерации — continue;
263   Объявляет — const UDMXControlConsoleElementController* CellAttributeController = CellAttributeControllerView.Pin()->GetElementController();
264   Если (!CellAttributeController || !CellAttributeControllers.Contains(CellAttributeController))
266     Вызывает CellAttributeControllersHorizontalBox->RemoveSlot(CellAttributeControllerView.Pin().ToSharedRef())
267     Вызывает CellAttributeControllerViewsToRemove.Add(CellAttributeControllerView)
271 Вызывает CellAttributeControllerViews.RemoveAll([&CellAttributeControllerViewsToRemove](const TWeakPtr<SDMXControlConsoleEditorElementControllerView>& CellAttributeControllerView) { return !CellAttributeControllerView.IsValid() || CellAttributeControllerViewsToRemove.Contains(CellAttributeControllerView); })
```

<a id="sym-865388"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerRemoved::__anon1f55f28d0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 272 · function

```
UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerRemoved::__anon1f55f28d0102(const TWeakPtr<SDMXControlConsoleEditorElementControllerView>& CellAttributeControllerView)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [&CellAttributeControllerViewsToRemove]
273 Возвращает !CellAttributeControllerView.IsValid() || CellAttributeControllerViewsToRemove.Contains(CellAttributeControllerView)
```

<a id="sym-865389"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::ContainsCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 277 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::ContainsCellAttributeController(UDMXControlConsoleCellAttributeController * InCellAttributeController)
```

AST · строки 277–296

```
279 Объявляет — auto IsCellAttributeControllerInUseLambda = [InCellAttributeController](const TWeakPtr<SDMXControlConsoleEditorElementControllerView>& CellAttributeControllerView) { if (!CellAttributeControllerView.IsValid()) { return false; } const UDMXControlConsoleElementController* CellAttributeController = CellAttributeControllerView.Pin()->GetElementController(); if (!CellAttributeController) { return false; } return CellAttributeController == InCellAttributeController; };
295 Возвращает CellAttributeControllerViews.ContainsByPredicate(IsCellAttributeControllerInUseLambda)
```

<a id="sym-865390"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::ContainsCellAttributeController::__anon1f55f28d0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 280 · function

```
UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::ContainsCellAttributeController::__anon1f55f28d0202(const TWeakPtr<SDMXControlConsoleEditorElementControllerView>& CellAttributeControllerView)
```

Лямбда AST · строки 280–293

```
279 Захват лямбды — [InCellAttributeController]
281 Если (!CellAttributeControllerView.IsValid())
283   Возвращает false
286 Объявляет — const UDMXControlConsoleElementController* CellAttributeController = CellAttributeControllerView.Pin()->GetElementController();
287 Если (!CellAttributeController)
289   Возвращает false
292 Возвращает CellAttributeController == InCellAttributeController
```

<a id="sym-865391"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::IsAnyCellAttributeControllerSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 298 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::IsAnyCellAttributeControllerSelected() const
```

AST · строки 298–317

```
300 Объявляет — const UDMXControlConsoleMatrixCellController* MatrixCellController = GetMatrixCellController();
301 Если (!EditorModel.IsValid() || !MatrixCellController)
303   Возвращает false
306 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
307 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedElementControllers = SelectionHandler->GetSelectedElementControllers();
309 Объявляет — const TArray<UDMXControlConsoleCellAttributeController*>& CellAttributeControllers = MatrixCellController->GetCellAttributeControllers();
310 Объявляет — const bool bIsAnyCellAttributeControllerSelected = Algo::AnyOf(CellAttributeControllers, [SelectedElementControllers](UDMXControlConsoleCellAttributeController* CellAttributeController) { return CellAttributeController && SelectedElementControllers.Contains(CellAttributeController); });
316 Возвращает bIsAnyCellAttributeControllerSelected
```

<a id="sym-865392"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::IsAnyCellAttributeControllerSelected::__anon1f55f28d0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 312 · function

```
UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::IsAnyCellAttributeControllerSelected::__anon1f55f28d0302(UDMXControlConsoleCellAttributeController* CellAttributeController)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [SelectedElementControllers]
313 Возвращает CellAttributeController && SelectedElementControllers.Contains(CellAttributeController)
```

<a id="sym-865393"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnEditorModelUpdated

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 319 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnEditorModelUpdated()
```

AST · строки 319–327

```
321 Объявляет — const UDMXControlConsoleMatrixCellController* MatrixCellController = GetMatrixCellController();
322 Если (MatrixCellController)
324   Вызывает OnCellAttributeControllerAdded()
325   Вызывает OnCellAttributeControllerRemoved()
```

<a id="sym-865394"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellControllerHeightByFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 329 · function

```
FOptionalSize UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellControllerHeightByFadersViewMode() const
```

AST · строки 329–350

```
331 Объявляет — using namespace DMXControlConsoleEditorMatrixCellControllerView::Private;
332 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
333 Если (!ControlConsoleEditorData)
335   Возвращает CollapsedViewModeHeight
338 Если (ControlConsoleEditorData->GetFadersViewMode() == EDMXControlConsoleEditorViewMode::Collapsed)
340   Возвращает CollapsedViewModeHeight
342 Иначе
342   Если (ControlConsoleEditorData->GetValueType() == EDMXControlConsoleEditorValueType::Physical)
344     Возвращает PhysicalValueTypeHeight
346   Иначе
348     Возвращает ExpandedViewModeHeight
```

<a id="sym-865395"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellLabelText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 352 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellLabelText() const
```

AST · строки 352–361

```
354 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = GetMatrixCell();
355 Если (MatrixCell)
357   Возвращает FText::FromString(FString::FromInt(MatrixCell->GetCellID()))
360 Возвращает FText::GetEmpty()
```

<a id="sym-865396"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetLabelBorderColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 363 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetLabelBorderColor() const
```

AST · строки 363–373

```
365 Объявляет — const UDMXControlConsoleMatrixCellController* MatrixCellController = GetMatrixCellController();
366 Если (MatrixCellController)
368   Объявляет — const UDMXControlConsoleFaderGroupController& FaderGroupController = MatrixCellController->GetOwnerFaderGroupControllerChecked();
369   Возвращает FaderGroupController.GetEditorColor()
372 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-865397"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllerWidgetVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 375 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllerWidgetVisibility(TSharedPtr<FDMXControlConsoleElementControllerModel> ControllerModel) const
```

AST · строки 375–380

```
377 Объявляет — const UDMXControlConsoleElementController* ElementController = ControllerModel.IsValid() ? ControllerModel->GetElementController() : nullptr;
378 Объявляет — const bool bIsVisible = ElementController && ElementController->IsMatchingFilter();
379 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865398"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllersHorizontalBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 382 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllersHorizontalBoxVisibility() const
```

AST · строки 382–386

```
384 Объявляет — const bool bIsVisible = ExpandArrowButton.IsValid() && ExpandArrowButton->IsExpanded();
385 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865399"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.cpp, строка 388 · function

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetBorderImage() const
```

AST · строки 388–418

```
390 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = GetMatrixCell();
391 Если (!MatrixCell)
393   Возвращает nullptr
396 Если (IsHovered())
398   Если (IsAnyCellAttributeControllerSelected())
400     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader_Highlighted")
400     Операция — ;
402   Иначе
404     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader_Hovered")
404     Операция — ;
407 Иначе
409   Если (IsAnyCellAttributeControllerSelected())
411     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader_Selected")
411     Операция — ;
413   Иначе
415     Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.Fader")
```

<a id="sym-865400"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 27 · function

```
UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorMatrixCellControllerView)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-865401"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 30 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865402"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 36 · prototype

```
UDMXControlConsoleMatrixCellController * UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865381)

Комментарий исходника

```
Gets the Matrix Cell Controller this widget is based on
```

<a id="sym-865403"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCell

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 39 · prototype

```
UDMXControlConsoleFixturePatchMatrixCell * UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCell() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865382)

Комментарий исходника

```
Gets a reference to the Matrix Cell showed by this widget
```

<a id="sym-865404"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetExpandArrowButton

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 42 · function

```
TSharedPtr<SDMXControlConsoleEditorExpandArrowButton> & UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetExpandArrowButton()
```

Границы Ctags · строки 42–42

```
42 Возвращает ExpandArrowButton
```

<a id="sym-865405"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 46 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865383)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865406"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 47 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0866.md#sym-865384)

<a id="sym-865407"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 52 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerAdded()
```

[Разбор связанной реализации](symbols-0866.md#sym-865385)

Комментарий исходника

```
Should be called when a Cell Attribute Controller was added to the Matrix Cell Controller this widget displays
```

<a id="sym-865408"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::AddCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 55 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::AddCellAttributeController(UDMXControlConsoleCellAttributeController * CellAttributeController)
```

[Разбор связанной реализации](symbols-0866.md#sym-865386)

Комментарий исходника

```
Adds a Cell Attribute Controller slot widget
```

<a id="sym-865409"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 58 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnCellAttributeControllerRemoved()
```

[Разбор связанной реализации](symbols-0866.md#sym-865387)

Комментарий исходника

```
Should be called when a Cell Attribute Controller was deleted from the Matrix Cell Controller this widget displays
```

<a id="sym-865410"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::ContainsCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 61 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::ContainsCellAttributeController(UDMXControlConsoleCellAttributeController * CellAttributeController)
```

[Разбор связанной реализации](symbols-0866.md#sym-865389)

Комментарий исходника

```
Checks if the Cell Attribute Controllers array contains a reference to the given Cell Attribute Controller
```

<a id="sym-865411"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::IsAnyCellAttributeControllerSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 64 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::IsAnyCellAttributeControllerSelected() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865391)

Комментарий исходника

```
Returns true if any of the Cell Attribute Controllers in the Matrix Cell Controller is selected
```

<a id="sym-865412"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnEditorModelUpdated

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 67 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::OnEditorModelUpdated()
```

[Разбор связанной реализации](symbols-0866.md#sym-865393)

Комментарий исходника

```
Called when the editor model is updated
```

<a id="sym-865413"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellControllerHeightByFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 70 · prototype

```
FOptionalSize UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellControllerHeightByFadersViewMode() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865394)

Комментарий исходника

```
Gets the height of the Matrix Cell Controller according to the current Faders View Mode
```

<a id="sym-865414"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellLabelText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 73 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetMatrixCellLabelText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865395)

Комментарий исходника

```
Gets the Matrix Cell ID as text
```

<a id="sym-865415"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetLabelBorderColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 76 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetLabelBorderColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865396)

Комментарий исходника

```
Gets the label background color
```

<a id="sym-865416"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllerWidgetVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 79 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllerWidgetVisibility(TSharedPtr<FDMXControlConsoleElementControllerModel> ControllerModel) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865397)

Комментарий исходника

```
Gets the visibility for each Cell Attribute Controller widget in this view
```

<a id="sym-865417"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllersHorizontalBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 82 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetCellAttributeControllersHorizontalBoxVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865398)

Комментарий исходника

```
Gets the visibility of the CellAttributeControllersHorizontalBox widget
```

<a id="sym-865418"></a>

## UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Views/SDMXControlConsoleEditorMatrixCellControllerView.h, строка 85 · prototype

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorMatrixCellControllerView::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865399)

Комментарий исходника

```
Gets the widget border brush
```

<a id="sym-865419"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 22 · function

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 22–51

```
24 Записывает в EditorModel значение InEditorModel
26 Вызывает RegisterCommands()
27 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
29 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddEmptyButtonMainSection", "Add Empty"))
31 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().AddEmptyGroupRight, NAME_None, LOCTEXT("AddEmptyRightButtonLabel", "To the right") )
38 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().AddEmptyGroupNextRow, NAME_None, LOCTEXT("AddEmptyNextRowButtonLabel", "To next row") )
45 Вызывает MenuBuilder.EndSection()
47 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-865420"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 53 · function

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::RegisterCommands()
```

AST · строки 53–70

```
55 Записывает в CommandList значение MakeShared<FUICommandList>()
57 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().AddEmptyGroupRight, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyToTheRight), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyToTheRight) )
64 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().AddEmptyGroupNextRow, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyOnNewRow), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyOnNewRow) )
```

<a id="sym-865421"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 72 · function

```
bool SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyToTheRight() const
```

AST · строки 72–106

```
74 Если (!EditorModel.IsValid())
76   Возвращает false
79 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
80 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
81 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
82 Если (!ControlConsoleData || !ActiveLayout)
84   Возвращает false
88 Если (!ControlConsoleData->FilterString.IsEmpty())
90   Возвращает false
94 Объявляет — const EDMXControlConsoleLayoutMode LayoutMode = ActiveLayout->GetLayoutMode();
95 Выбор ветви — switch (LayoutMode)
97   Ветка EDMXControlConsoleLayoutMode::Horizontal
98     Возвращает true
99   Ветка EDMXControlConsoleLayoutMode::Vertical
100     Возвращает false
101   Ветка EDMXControlConsoleLayoutMode::Grid
102     Возвращает !ActiveLayout->GetAllFaderGroupControllers().IsEmpty()
103   Ветка default
104     Возвращает false
```

<a id="sym-865422"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 108 · function

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyToTheRight()
```

AST · строки 108–159

```
110 Если (!EditorModel.IsValid())
112   Завершает вызов без значения
115 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
116 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
117 Если (!ActiveLayout)
119   Завершает вызов без значения
122 Объявляет — const FScopedTransaction AddEmptyToTheRightTransaction(LOCTEXT("AddEmptyToTheRightTransaction", "Add Fader Group"));
125 Вызывает ActiveLayout->PreEditChange(nullptr)
126 Если (ActiveLayout->GetLayoutRows().IsEmpty())
128   Вызывает ActiveLayout->AddNewRowToLayout()
131 Объявляет — int32 RowIndex = ActiveLayout->GetLayoutRows().Num() - 1;
132 Объявляет — int32 ColumnIndex = INDEX_NONE;
134 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
135 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
136 Если (!SelectedFaderGroupControllersObjects.IsEmpty())
138   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController(true);
139   Записывает в RowIndex значение ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController)
140   Записывает в ColumnIndex значение ActiveLayout->GetFaderGroupControllerColumnIndex(SelectedFaderGroupController)
143 Если (ColumnIndex != INDEX_NONE)
145   Операция — ColumnIndex++
148 Объявляет — UDMXControlConsoleFaderGroup* NewFaderGroup = AddEmptyFaderGroup();
149 Объявляет — const FString NewFaderGroupName = NewFaderGroup ? NewFaderGroup->GetFaderGroupName() : TEXT("");
151 Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(NewFaderGroup, NewFaderGroupName, RowIndex, ColumnIndex);
152 Если (NewController)
154   Вызывает NewController->Modify()
155   Вызывает NewController->SetIsActive(true)
156   Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
158 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865423"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 161 · function

```
bool SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyOnNewRow() const
```

AST · строки 161–179

```
163 Если (!EditorModel.IsValid())
165   Возвращает false
168 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
169 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
170 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
171 Если (!ControlConsoleData || !ActiveLayout)
173   Возвращает false
177 Объявляет — const EDMXControlConsoleLayoutMode LayoutMode = ActiveLayout->GetLayoutMode();
178 Возвращает ControlConsoleData->FilterString.IsEmpty() && LayoutMode != EDMXControlConsoleLayoutMode::Horizontal
```

<a id="sym-865424"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 181 · function

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyOnNewRow()
```

AST · строки 181–236

```
183 Если (!EditorModel.IsValid())
185   Завершает вызов без значения
188 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
189 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
190 Если (!ActiveLayout)
192   Завершает вызов без значения
196 Если (ActiveLayout->GetLayoutMode() == EDMXControlConsoleLayoutMode::Vertical)
198   Вызывает AddEmptyToTheRight()
199   Завершает вызов без значения
202 Объявляет — int32 NewRowIndex = INDEX_NONE;
204 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
205 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
206 Если (SelectedFaderGroupControllersObjects.IsEmpty())
208   Записывает в NewRowIndex значение ActiveLayout->GetLayoutRows().Num()
210 Иначе
212   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController(true);
213   Записывает в NewRowIndex значение ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController) + 1
216 Объявляет — const FScopedTransaction AddEmptyToNewtRowTransaction(LOCTEXT("AddEmptyToNewRowTransaction", "Add Fader Group"));
218 Вызывает ActiveLayout->PreEditChange(nullptr)
219 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* NewLayoutRow = ActiveLayout->AddNewRowToLayout(NewRowIndex);
220 Если (NewLayoutRow)
222   Объявляет — UDMXControlConsoleFaderGroup* NewFaderGroup = AddEmptyFaderGroup();
223   Объявляет — const FString NewFaderGroupName = NewFaderGroup ? NewFaderGroup->GetFaderGroupName() : TEXT("");
225   Вызывает NewLayoutRow->PreEditChange(nullptr)
226   Объявляет — UDMXControlConsoleFaderGroupController* NewController = NewLayoutRow->CreateFaderGroupController(NewFaderGroup, NewFaderGroupName);
227   Если (NewController)
229     Вызывает NewController->Modify()
230     Вызывает NewController->SetIsActive(true)
231     Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
233   Вызывает NewLayoutRow->PostEditChange()
235 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865425"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 238 · function

```
UDMXControlConsoleFaderGroup * SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyFaderGroup() const
```

AST · строки 238–277

```
240 Объявляет — UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
241 Если (!ControlConsoleData)
243   Возвращает nullptr
246 Объявляет — const TArray<UDMXControlConsoleFaderGroupRow*>& FaderGroupRows = ControlConsoleData->GetFaderGroupRows();
247 Объявляет — UDMXControlConsoleFaderGroupRow* FaderGroupRow = !FaderGroupRows.IsEmpty() ? FaderGroupRows.Last() : nullptr;
248 Объявляет — bool bHasOnlyUnpatchedFaderGroups = false;
251 Если (FaderGroupRow)
253   Объявляет — const TArray<UDMXControlConsoleFaderGroup*>& FaderGroups = FaderGroupRow->GetFaderGroups();
254   Записывает в bHasOnlyUnpatchedFaderGroups значение Algo::AllOf(FaderGroups, [](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && !FaderGroup->HasFixturePatch(); })
262 Объявляет — UDMXControlConsoleFaderGroup* NewFaderGroup = nullptr;
263 Если (!bHasOnlyUnpatchedFaderGroups)
265   Вызывает ControlConsoleData->Modify()
266   Записывает в FaderGroupRow значение ControlConsoleData->AddFaderGroupRow(ControlConsoleData->GetFaderGroupRows().Num())
267   Записывает в NewFaderGroup значение FaderGroupRow && !FaderGroupRow->GetFaderGroups().IsEmpty() ? FaderGroupRow->GetFaderGroups()[0] : nullptr
270 Если (FaderGroupRow && !NewFaderGroup)
272   Вызывает FaderGroupRow->Modify()
273   Записывает в NewFaderGroup значение FaderGroupRow->AddFaderGroup(FaderGroupRow->GetFaderGroups().Num())
276 Возвращает NewFaderGroup
```

<a id="sym-865426"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyFaderGroup::__anon45f025570102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.cpp, строка 256 · function

```
SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyFaderGroup::__anon45f025570102(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — []
257 Возвращает FaderGroup && !FaderGroup->HasFixturePatch()
```

<a id="sym-865427"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 17 · function

```
SDMXControlConsoleAddEmptyFaderGroupMenu::SLATE_BEGIN_ARGS(SDMXControlConsoleAddEmptyFaderGroupMenu)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-865428"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 20 · prototype

```
SDMXControlConsoleAddEmptyFaderGroupMenu::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865429"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 27 · prototype

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::RegisterCommands()
```

[Разбор связанной реализации](symbols-0866.md#sym-865420)

Комментарий исходника

```
Registers commands for the menu
```

<a id="sym-865430"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 30 · prototype

```
bool SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyToTheRight() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865421)

Комментарий исходника

```
Returns true if the 'add empty to right' option is avialable
```

<a id="sym-865431"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 33 · prototype

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyToTheRight()
```

[Разбор связанной реализации](symbols-0866.md#sym-865422)

Комментарий исходника

```
Adds an empty fader group to the right
```

<a id="sym-865432"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 36 · prototype

```
bool SDMXControlConsoleAddEmptyFaderGroupMenu::CanAddEmptyOnNewRow() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865423)

Комментарий исходника

```
Returns true if the 'add empty on a new row' option is avialable
```

<a id="sym-865433"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 39 · prototype

```
void SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyOnNewRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865424)

Комментарий исходника

```
Adds an empty fader group on a new row
```

<a id="sym-865434"></a>

## SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddEmptyFaderGroupMenu.h, строка 42 · prototype

```
UDMXControlConsoleFaderGroup * SDMXControlConsoleAddEmptyFaderGroupMenu::AddEmptyFaderGroup() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865425)

Комментарий исходника

```
Adds an empty fader group to the Control Console
```

<a id="sym-865435"></a>

## SDMXControlConsoleAddFixturePatchMenu::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 22 · function

```
void SDMXControlConsoleAddFixturePatchMenu::Construct(const FArguments & InArgs,TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> InFixturePatches,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 22–77

```
24 Записывает в EditorModel значение InEditorModel
25 Записывает в FixturePatches значение InFixturePatches
27 Вызывает RegisterCommands()
28 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
30 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddPatchButtonMainSection", "Add Patch"))
32 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().AddPatchRight, NAME_None, LOCTEXT("AddPatchRightButtonLabel", "To the right") )
39 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().AddPatchNextRow, NAME_None, LOCTEXT("AddPatchNextRowButtonLabel", "To next row") )
46 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().AddPatchToSelection, NAME_None, LOCTEXT("AddPatchToSelectionButtonLabel", "To selection") )
53 Вызывает MenuBuilder.EndSection()
55 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("GroupPatchButtonMainSection", "Group Patch"))
57 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().GroupPatchRight, NAME_None, LOCTEXT("GroupPatchRightButtonLabel", "Group to the right") )
64 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().GroupPatchNextRow, NAME_None, LOCTEXT("GroupPatchNextRowButtonLabel", "Group to next row") )
71 Вызывает MenuBuilder.EndSection()
73 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-865436"></a>

## SDMXControlConsoleAddFixturePatchMenu::SetFixturePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 79 · function

```
void SDMXControlConsoleAddFixturePatchMenu::SetFixturePatches(TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> InFixturePatches)
```

Выполняет присваивание FixturePatches из InFixturePatches. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в FixturePatches значение InFixturePatches
```

<a id="sym-865437"></a>

## SDMXControlConsoleAddFixturePatchMenu::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 84 · function

```
void SDMXControlConsoleAddFixturePatchMenu::RegisterCommands()
```

AST · строки 84–122

```
86 Записывает в CommandList значение MakeShared<FUICommandList>()
88 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().AddPatchRight, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::AddPatchesToTheRight), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesToTheRight) )
95 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().AddPatchNextRow, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::AddPatchesOnNewRow), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesOnNewRow) )
102 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().AddPatchToSelection, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::SetPatchOnFaderGroup), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::CanSetPatchOnFaderGroup) )
109 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().GroupPatchRight, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::GroupPatchesToTheRight), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesToTheRight) )
116 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().GroupPatchNextRow, FExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::GroupPatchesOnNewRow), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesOnNewRow) )
```

<a id="sym-865438"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 124 · function

```
bool SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesToTheRight() const
```

AST · строки 124–158

```
126 Если (!EditorModel.IsValid() || FixturePatches.IsEmpty())
128   Возвращает false
131 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
132 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
133 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
134 Если (!ControlConsoleData || !ActiveLayout)
136   Возвращает false
140 Если (!ControlConsoleData->FilterString.IsEmpty())
142   Возвращает false
146 Объявляет — const EDMXControlConsoleLayoutMode LayoutMode = ActiveLayout->GetLayoutMode();
147 Выбор ветви — switch (LayoutMode)
149   Ветка EDMXControlConsoleLayoutMode::Horizontal
150     Возвращает true
151   Ветка EDMXControlConsoleLayoutMode::Vertical
152     Возвращает false
153   Ветка EDMXControlConsoleLayoutMode::Grid
154     Возвращает !ActiveLayout->GetAllFaderGroupControllers().IsEmpty()
155   Ветка default
156     Возвращает false
```

<a id="sym-865439"></a>

## SDMXControlConsoleAddFixturePatchMenu::AddPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 160 · function

```
void SDMXControlConsoleAddFixturePatchMenu::AddPatchesToTheRight()
```

AST · строки 160–230

```
162 Если (!EditorModel.IsValid())
164   Завершает вызов без значения
167 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
168 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
169 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
170 Если (!ControlConsoleData || !ActiveLayout)
172   Завершает вызов без значения
175 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> SelectedFaderGroups = GetFaderGroupsFromFixturePatches();
176 Если (SelectedFaderGroups.IsEmpty())
178   Завершает вызов без значения
181 Объявляет — const FScopedTransaction AddToLastRowTransaction(LOCTEXT("AddToLastRowTransaction", "Add Fader Group"));
184 Вызывает ActiveLayout->PreEditChange(nullptr)
185 Если (ActiveLayout->GetLayoutRows().IsEmpty())
187   Вызывает ActiveLayout->AddNewRowToLayout()
190 Объявляет — int32 RowIndex = ActiveLayout->GetLayoutRows().Num() - 1;
191 Объявляет — int32 ColumnIndex = INDEX_NONE;
193 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
194 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
195 Если (!SelectedFaderGroupControllersObjects.IsEmpty())
197   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController(true);
198   Записывает в RowIndex значение ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController)
199   Записывает в ColumnIndex значение ActiveLayout->GetFaderGroupControllerColumnIndex(SelectedFaderGroupController)
202 Объявляет — const float NumSteps = SelectedFaderGroups.Num();
203 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("AddPatchesToTheRightSlowTask", "Updating Control Console..."));
204 Вызывает Task.MakeDialogDelayed(.2f)
207 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : SelectedFaderGroups)
209   Вызывает Task.EnterProgressFrame()
211   Если (!FaderGroup)
213     Переходит к следующей итерации — continue;
216   Если (ColumnIndex != INDEX_NONE)
218     Операция — ColumnIndex++
221   Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(FaderGroup, FaderGroup->GetFaderGroupName(), RowIndex, ColumnIndex);
222   Если (NewController)
224     Вызывает NewController->Modify()
225     Вызывает NewController->SetIsActive(true)
226     Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
229 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865440"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 232 · function

```
bool SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesOnNewRow() const
```

AST · строки 232–250

```
234 Если (!EditorModel.IsValid() || FixturePatches.IsEmpty())
236   Возвращает false
239 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
240 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
241 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
242 Если (!ControlConsoleData || !ActiveLayout)
244   Возвращает false
248 Объявляет — const EDMXControlConsoleLayoutMode LayoutMode = ActiveLayout->GetLayoutMode();
249 Возвращает ControlConsoleData->FilterString.IsEmpty() && LayoutMode != EDMXControlConsoleLayoutMode::Horizontal
```

<a id="sym-865441"></a>

## SDMXControlConsoleAddFixturePatchMenu::AddPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 252 · function

```
void SDMXControlConsoleAddFixturePatchMenu::AddPatchesOnNewRow()
```

AST · строки 252–325

```
254 Если (!EditorModel.IsValid())
256   Завершает вызов без значения
259 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
260 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
261 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
262 Если (!ControlConsoleData || !ActiveLayout)
264   Завершает вызов без значения
268 Если (ActiveLayout->GetLayoutMode() == EDMXControlConsoleLayoutMode::Vertical)
270   Вызывает AddPatchesToTheRight()
271   Завершает вызов без значения
274 Объявляет — int32 NewRowIndex = INDEX_NONE;
276 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
277 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
278 Если (SelectedFaderGroupControllersObjects.IsEmpty())
280   Записывает в NewRowIndex значение ActiveLayout->GetLayoutRows().Num()
282 Иначе
284   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController(true);
285   Если (!SelectedFaderGroupController)
287     Завершает вызов без значения
290   Записывает в NewRowIndex значение ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController) + 1
293 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> SelectedFaderGroups = GetFaderGroupsFromFixturePatches();
294 Если (SelectedFaderGroups.IsEmpty())
296   Завершает вызов без значения
300 Объявляет — const FScopedTransaction AddToNewtRowTransaction(LOCTEXT("AddToNewRowTransaction", "Add Fader Group"));
301 Вызывает ActiveLayout->PreEditChange(nullptr)
302 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* NewLayoutRow = ActiveLayout->AddNewRowToLayout(NewRowIndex);
303 Если (NewLayoutRow)
305   Объявляет — const float NumSteps = SelectedFaderGroups.Num();
306   Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("AddPatchesOnNewRowSlowTask", "Updating Control Console..."));
307   Вызывает Task.MakeDialogDelayed(.2f)
309   Вызывает NewLayoutRow->PreEditChange(nullptr)
310   Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : SelectedFaderGroups)
312     Вызывает Task.EnterProgressFrame()
314     Объявляет — UDMXControlConsoleFaderGroupController* NewController = NewLayoutRow->CreateFaderGroupController(FaderGroup, FaderGroup->GetFaderGroupName());
315     Если (NewController)
317       Вызывает NewController->Modify()
318       Вызывает NewController->SetIsActive(true)
319       Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
322   Вызывает NewLayoutRow->PostEditChange()
324 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865442"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanSetPatchOnFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 327 · function

```
bool SDMXControlConsoleAddFixturePatchMenu::CanSetPatchOnFaderGroup() const
```

AST · строки 327–343

```
329 Если (!EditorModel.IsValid() || FixturePatches.IsEmpty())
331   Возвращает false
334 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
335 Если (!ControlConsoleData)
337   Возвращает false
341 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
342 Возвращает ControlConsoleData->FilterString.IsEmpty() && !SelectionHandler->GetSelectedFaderGroupControllers().IsEmpty()
```

<a id="sym-865443"></a>

## SDMXControlConsoleAddFixturePatchMenu::SetPatchOnFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 345 · function

```
void SDMXControlConsoleAddFixturePatchMenu::SetPatchOnFaderGroup()
```

AST · строки 345–447

```
347 Если (!EditorModel.IsValid())
349   Завершает вызов без значения
352 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
353 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
354 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
355 Если (!ControlConsoleData || !ActiveLayout)
357   Завершает вызов без значения
360 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
361 Объявляет — const UDMXControlConsoleFaderGroupController* FirstSelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController();
362 Если (!FirstSelectedFaderGroupController)
364   Завершает вызов без значения
367 Объявляет — const int32 RowIndex = ActiveLayout->GetFaderGroupControllerRowIndex(FirstSelectedFaderGroupController);
369 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> SelectedFaderGroups = GetFaderGroupsFromFixturePatches();
370 Если (SelectedFaderGroups.IsEmpty())
372   Завершает вызов без значения
376 Объявляет — const FScopedTransaction ReplaceSelectedFaderGroupTransaction(LOCTEXT("ReplaceSelectedFaderGroupTransaction", "Replace Fader Group"));
377 Вызывает ActiveLayout->PreEditChange(nullptr)
379 Объявляет — const float NumSteps = SelectedFaderGroups.Num();
380 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("SetPatchOnFaderGroupSlowTask", "Updating Control Console..."));
381 Вызывает Task.MakeDialogDelayed(.2f)
383 Объявляет — TArray<UObject*> FaderGroupControllersToSelect;
384 Объявляет — int32 ColumnIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(FirstSelectedFaderGroupController);
385 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : SelectedFaderGroups)
387   Вызывает Task.EnterProgressFrame()
389   Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(FaderGroup, FaderGroup->GetFaderGroupName(), RowIndex, ColumnIndex);
390   Если (NewController)
392     Вызывает NewController->Modify()
393     Вызывает NewController->SetIsActive(true)
394     Вызывает NewController->SetIsExpanded(FirstSelectedFaderGroupController->IsExpanded())
396     Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
399   Вызывает FaderGroupControllersToSelect.Add(NewController)
401   Операция — ColumnIndex++
405 Объявляет — TArray<UObject*> FaderGroupControllersToUnselect;
406 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
407 Перебор — for (const TWeakObjectPtr<UObject> SelectedFaderGroupControllerObject : SelectedFaderGroupControllersObjects)
409   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectedFaderGroupControllerObject.Get());
410   Если (!SelectedFaderGroupController)
412     Переходит к следующей итерации — continue;
415   Вызывает FaderGroupControllersToUnselect.Add(SelectedFaderGroupController)
416   Если (SelectedFaderGroupController->HasFixturePatch())
418     Переходит к следующей итерации — continue;
422   Вызывает SelectedFaderGroupController->Modify()
423   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = SelectedFaderGroupController->GetFaderGroups();
424   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
426     Если (FaderGroup.IsValid())
428       Вызывает SelectedFaderGroupController->UnPossess(FaderGroup.Get())
430       Вызывает FaderGroup->Modify()
431       Вызывает FaderGroup->Destroy()
435   Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(SelectedFaderGroupController)
436   Вызывает SelectedFaderGroupController->Destroy()
439 Вызывает ActiveLayout->ClearEmptyLayoutRows()
440 Вызывает ActiveLayout->PostEditChange()
442 Объявляет — constexpr bool bNotifySelectionChange = false;
443 Вызывает SelectionHandler->AddToSelection(FaderGroupControllersToSelect, bNotifySelectionChange)
444 Вызывает SelectionHandler->RemoveFromSelection(FaderGroupControllersToUnselect)
446 Вызывает EditorModel->RequestUpdateEditorModel()
```

<a id="sym-865444"></a>

## SDMXControlConsoleAddFixturePatchMenu::GroupPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 449 · function

```
void SDMXControlConsoleAddFixturePatchMenu::GroupPatchesToTheRight()
```

AST · строки 449–512

```
451 Если (!EditorModel.IsValid())
453   Завершает вызов без значения
456 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
457 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
458 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
459 Если (!ControlConsoleData || !ActiveLayout)
461   Завершает вызов без значения
464 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroupsToGroup = GetFaderGroupsFromFixturePatches();
465 Если (FaderGroupsToGroup.IsEmpty())
467   Завершает вызов без значения
470 Объявляет — const FScopedTransaction GroupToLastRowTransaction(LOCTEXT("GroupToLastRowTransaction", "Add Fader Group"));
473 Вызывает ActiveLayout->PreEditChange(nullptr)
474 Если (ActiveLayout->GetLayoutRows().IsEmpty())
476   Вызывает ActiveLayout->AddNewRowToLayout()
479 Объявляет — int32 RowIndex = ActiveLayout->GetLayoutRows().Num() - 1;
480 Объявляет — int32 ColumnIndex = INDEX_NONE;
482 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
483 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
484 Если (!SelectedFaderGroupControllersObjects.IsEmpty())
486   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController(true);
487   Записывает в RowIndex значение ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController)
488   Записывает в ColumnIndex значение ActiveLayout->GetFaderGroupControllerColumnIndex(SelectedFaderGroupController)
491 Если (ColumnIndex != INDEX_NONE)
493   Операция — ColumnIndex++
497 Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(FaderGroupsToGroup, FString(), RowIndex, ColumnIndex);
498 Если (NewController)
500   Вызывает NewController->PreEditChange(nullptr)
502   Объявляет — const FString UserName = NewController->GenerateUserNameByFaderGroupsNames();
503   Вызывает NewController->SetUserName(UserName)
504   Вызывает NewController->Group()
505   Вызывает NewController->SetIsActive(true)
507   Вызывает NewController->PostEditChange()
509   Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
511 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865445"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 514 · function

```
bool SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesToTheRight() const
```

AST · строки 514–517

```
516 Возвращает CanAddPatchesToTheRight() && FixturePatches.Num() > 1
```

<a id="sym-865446"></a>

## SDMXControlConsoleAddFixturePatchMenu::GroupPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 519 · function

```
void SDMXControlConsoleAddFixturePatchMenu::GroupPatchesOnNewRow()
```

AST · строки 519–590

```
521 Если (!EditorModel.IsValid())
523   Завершает вызов без значения
526 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
527 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
528 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
529 Если (!ControlConsoleData || !ActiveLayout)
531   Завершает вызов без значения
535 Если (ActiveLayout->GetLayoutMode() == EDMXControlConsoleLayoutMode::Vertical)
537   Вызывает GroupPatchesToTheRight()
538   Завершает вызов без значения
541 Объявляет — int32 NewRowIndex = INDEX_NONE;
543 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
544 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllersObjects = SelectionHandler->GetSelectedFaderGroupControllers();
545 Если (SelectedFaderGroupControllersObjects.IsEmpty())
547   Записывает в NewRowIndex значение ActiveLayout->GetLayoutRows().Num()
549 Иначе
551   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController(true);
552   Если (!SelectedFaderGroupController)
554     Завершает вызов без значения
557   Записывает в NewRowIndex значение ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController) + 1
560 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroupsToGroup = GetFaderGroupsFromFixturePatches();
561 Если (FaderGroupsToGroup.IsEmpty())
563   Завершает вызов без значения
567 Объявляет — const FScopedTransaction GroupToNewtRowTransaction(LOCTEXT("GroupToNewRowTransaction", "Add Fader Group"));
568 Вызывает ActiveLayout->PreEditChange(nullptr)
569 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* NewLayoutRow = ActiveLayout->AddNewRowToLayout(NewRowIndex);
570 Если (NewLayoutRow)
572   Вызывает NewLayoutRow->PreEditChange(nullptr)
573   Объявляет — UDMXControlConsoleFaderGroupController* NewController = NewLayoutRow->CreateFaderGroupController(FaderGroupsToGroup);
574   Если (NewController)
576     Вызывает NewController->PreEditChange(nullptr)
578     Объявляет — const FString UserName = NewController->GenerateUserNameByFaderGroupsNames();
579     Вызывает NewController->SetUserName(UserName)
580     Вызывает NewController->Group()
581     Вызывает NewController->SetIsActive(true)
583     Вызывает NewController->PostEditChange()
585     Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
587   Вызывает NewLayoutRow->PostEditChange()
589 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865447"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 592 · function

```
bool SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesOnNewRow() const
```

AST · строки 592–595

```
594 Возвращает CanAddPatchesOnNewRow() && FixturePatches.Num() > 1
```

<a id="sym-865448"></a>

## SDMXControlConsoleAddFixturePatchMenu::GetFaderGroupsFromFixturePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.cpp, строка 597 · function

```
TArray<UDMXControlConsoleFaderGroup * > SDMXControlConsoleAddFixturePatchMenu::GetFaderGroupsFromFixturePatches()
```

AST · строки 597–636

```
599 Объявляет — TArray<UDMXControlConsoleFaderGroup*> FaderGroupsToGroup;
600 Если (!EditorModel.IsValid())
602   Возвращает FaderGroupsToGroup
605 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
606 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
607 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
608 Если (!ControlConsoleData || !ActiveLayout)
610   Возвращает FaderGroupsToGroup
613 Перебор — for (const TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch : FixturePatches)
615   Объявляет — UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
616   Если (!FixturePatch)
618     Переходит к следующей итерации — continue;
621   Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = ControlConsoleData->FindFaderGroupByFixturePatch(FixturePatch);
622   Если (!FaderGroup)
624     Переходит к следующей итерации — continue;
627   Если (ActiveLayout->ContainsFaderGroup(FaderGroup))
629     Переходит к следующей итерации — continue;
632   Вызывает FaderGroupsToGroup.Add(FaderGroup)
635 Возвращает FaderGroupsToGroup
```

<a id="sym-865449"></a>

## SDMXControlConsoleAddFixturePatchMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 21 · function

```
SDMXControlConsoleAddFixturePatchMenu::SLATE_BEGIN_ARGS(SDMXControlConsoleAddFixturePatchMenu)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-865450"></a>

## SDMXControlConsoleAddFixturePatchMenu::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 24 · prototype

```
SDMXControlConsoleAddFixturePatchMenu::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865451"></a>

## SDMXControlConsoleAddFixturePatchMenu::SetFixturePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 30 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::SetFixturePatches(TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> FixturePatches)
```

[Разбор связанной реализации](symbols-0866.md#sym-865436)

Комментарий исходника

```
Sets the fixture patches which can be added from this widget
```

<a id="sym-865452"></a>

## SDMXControlConsoleAddFixturePatchMenu::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 34 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::RegisterCommands()
```

[Разбор связанной реализации](symbols-0866.md#sym-865437)

Комментарий исходника

```
Registers commands for the menu
```

<a id="sym-865453"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 37 · prototype

```
bool SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesToTheRight() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865438)

Комментарий исходника

```
Returns true if the 'add patches to right' option is avialable
```

<a id="sym-865454"></a>

## SDMXControlConsoleAddFixturePatchMenu::AddPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 40 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::AddPatchesToTheRight()
```

[Разбор связанной реализации](symbols-0866.md#sym-865439)

Комментарий исходника

```
Adds patches as fixture groups to the right
```

<a id="sym-865455"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 43 · prototype

```
bool SDMXControlConsoleAddFixturePatchMenu::CanAddPatchesOnNewRow() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865440)

Комментарий исходника

```
Returns true if the 'add patches on a new row' option is avialable
```

<a id="sym-865456"></a>

## SDMXControlConsoleAddFixturePatchMenu::AddPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 46 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::AddPatchesOnNewRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865441)

Комментарий исходника

```
Adds patches as fixture groups on a new row
```

<a id="sym-865457"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanSetPatchOnFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 49 · prototype

```
bool SDMXControlConsoleAddFixturePatchMenu::CanSetPatchOnFaderGroup() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865442)

Комментарий исходника

```
Returns true if the 'set patch on fader group' option is avialable
```

<a id="sym-865458"></a>

## SDMXControlConsoleAddFixturePatchMenu::SetPatchOnFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 52 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::SetPatchOnFaderGroup()
```

[Разбор связанной реализации](symbols-0866.md#sym-865443)

Комментарий исходника

```
Sets the fixture patch on the selected fader group
```

<a id="sym-865459"></a>

## SDMXControlConsoleAddFixturePatchMenu::GroupPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 55 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::GroupPatchesToTheRight()
```

[Разбор связанной реализации](symbols-0866.md#sym-865444)

Комментарий исходника

```
Groups patches in a fader group controller to the right
```

<a id="sym-865460"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesToTheRight

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 58 · prototype

```
bool SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesToTheRight() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865445)

Комментарий исходника

```
Returns true if the 'group patches to right' option is avialable
```

<a id="sym-865461"></a>

## SDMXControlConsoleAddFixturePatchMenu::GroupPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 61 · prototype

```
void SDMXControlConsoleAddFixturePatchMenu::GroupPatchesOnNewRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865446)

Комментарий исходника

```
Groups patches in a fader group controller on a new row
```

<a id="sym-865462"></a>

## SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 64 · prototype

```
bool SDMXControlConsoleAddFixturePatchMenu::CanGroupPatchesOnNewRow() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865447)

Комментарий исходника

```
Returns true if the 'group patches on a new row' option is avialable
```

<a id="sym-865463"></a>

## SDMXControlConsoleAddFixturePatchMenu::GetFaderGroupsFromFixturePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleAddFixturePatchMenu.h, строка 67 · prototype

```
TArray<UDMXControlConsoleFaderGroup * > SDMXControlConsoleAddFixturePatchMenu::GetFaderGroupsFromFixturePatches()
```

[Разбор связанной реализации](symbols-0866.md#sym-865448)

Комментарий исходника

```
Gets all available fader groups according to the current selected fixture patches
```

<a id="sym-865464"></a>

## SDMXControlConsoleEditorAddButton::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorAddButton.cpp, строка 17 · function

```
void SDMXControlConsoleEditorAddButton::Construct(const FArguments & InArgs)
```

AST · строки 17–37

```
19 Записывает в OnClicked значение InArgs._OnClicked
21 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ClickMethod(EButtonClickMethod::MouseDown) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .OnClicked(OnClicked) .Visibility(InArgs._Visibility) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(this, &SDMXControlConsoleEditorAddButton::GetButtonColor) ] ]
```

<a id="sym-865465"></a>

## SDMXControlConsoleEditorAddButton::GetButtonColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorAddButton.cpp, строка 39 · function

```
FSlateColor SDMXControlConsoleEditorAddButton::GetButtonColor() const
```

AST · строки 39–49

```
41 Если (IsHovered())
43   Возвращает UE::Private::DMXControlConsoleEditorAddButton::HoveringColor
45 Иначе
47   Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-865466"></a>

## SDMXControlConsoleEditorAddButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorAddButton.h, строка 17 · function

```
SDMXControlConsoleEditorAddButton::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorAddButton)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-865467"></a>

## SDMXControlConsoleEditorAddButton::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorAddButton.h, строка 20 · prototype

```
SDMXControlConsoleEditorAddButton::SLATE_EVENT(FOnClicked,OnClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when this widget's button is clicked
```

<a id="sym-865468"></a>

## SDMXControlConsoleEditorAddButton::GetButtonColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorAddButton.h, строка 29 · prototype

```
FSlateColor SDMXControlConsoleEditorAddButton::GetButtonColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865465)

Комментарий исходника

```
Manages this widget's button color, according to its hovering state
```

<a id="sym-865469"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::FDMXControlConsoleEditorCueListItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 22 · function

```
UE::DMX::Private::FDMXControlConsoleEditorCueListItem::FDMXControlConsoleEditorCueListItem(const FDMXControlConsoleCue & InCue)
```

AST · строки 22–24

```
23 Инициализирует — : Cue(InCue)
24 Пустое тело функции.
```

<a id="sym-865470"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 26 · function

```
FText UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueNameText() const
```

Возвращает результат FText::FromString с аргументами Cue.CueLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FText::FromString(Cue.CueLabel)
```

<a id="sym-865471"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 31 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueName(const FString & CueLabel)
```

Выполняет присваивание Cue.CueLabel из CueLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в Cue.CueLabel значение CueLabel
```

<a id="sym-865472"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 36 · function

```
FSlateColor UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueColor() const
```

AST · строки 36–39

```
38 Возвращает Cue.CueColor
```

<a id="sym-865473"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 41 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueColor(const FLinearColor CueColor)
```

Выполняет присваивание Cue.CueColor из CueColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в Cue.CueColor значение CueColor
```

<a id="sym-865474"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::New

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 46 · function

```
TSharedRef<FDMXControlConsoleEditorCueListDragDropOp> UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::New(TWeakPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

AST · строки 46–52

```
48 Объявляет — TSharedRef<FDMXControlConsoleEditorCueListDragDropOp> Operation = MakeShared<FDMXControlConsoleEditorCueListDragDropOp>();
49 Записывает в Operation->CueItem значение InItem
50 Вызывает Operation->Construct()
51 Возвращает Operation
```

<a id="sym-865475"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 54 · function

```
TSharedPtr<SWidget> UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::GetDefaultDecorator() const
```

AST · строки 54–68

```
56 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> CueItemPtr = CueItem.Pin();
57 Если (!CueItemPtr.IsValid())
59   Возвращает FDecoratedDragDropOp::GetDefaultDecorator()
62 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock) .Text(CueItemPtr->GetCueNameText()) ]
```

<a id="sym-865476"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 70 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::Construct(const FArguments & InArgs,TSharedPtr<FDMXControlConsoleCueStackModel> InCueStackModel)
```

AST · строки 70–104

```
72 Если (!ensureMsgf(InCueStackModel.IsValid(), TEXT("Invalid control console cue stack model, can't constuct cue list correctly.")))
74   Завершает вызов без значения
77 Записывает в WeakCueStackModel значение InCueStackModel
79 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = WeakCueStackModel.Pin()->GetControlConsoleEditorData();
80 Если (ControlConsoleEditorData)
82   Записывает в LastSelectedCue значение ControlConsoleEditorData->LoadedCue
85 Объявляет — const UDMXControlConsoleData* ControlConsoleData = WeakCueStackModel.Pin()->GetControlConsoleData();
86 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = ControlConsoleData ? ControlConsoleData->GetCueStack() : nullptr;
87 Если (ControlConsoleCueStack)
89   Вызывает ControlConsoleCueStack->GetOnCueStackChanged().AddSP(this, &SDMXControlConsoleEditorCueList::UpdateCueListItems)
92 Операция — ChildSlot [ SAssignNew(CueListView, SListView<TSharedPtr<FDMXControlConsoleEditorCueListItem>>) .HeaderRow(GenerateHeaderRow()) .ListItemsSource(&CueListItems) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SDMXControlConsoleEditorCueList::OnGenerateRow) .OnSelectionChanged(this, &SDMXControlConsoleEditorCueList::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SDMXControlConsoleEditorCueList::OnRowDoubleClicked) ]
103 Вызывает UpdateCueListItems()
```

<a id="sym-865477"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::GetSelectedCueItems

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 106 · function

```
TArray<TSharedPtr<FDMXControlConsoleEditorCueListItem>> UE::DMX::Private::SDMXControlConsoleEditorCueList::GetSelectedCueItems() const
```

AST · строки 106–115

```
108 Объявляет — TArray<TSharedPtr<FDMXControlConsoleEditorCueListItem>> SelectedItems;
109 Если (CueListView.IsValid())
111   Записывает в SelectedItems значение CueListView->GetSelectedItems()
114 Возвращает SelectedItems
```

<a id="sym-865478"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::RequestRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 117 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::RequestRefresh()
```

Передаёт управление UpdateCueListItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает UpdateCueListItems()
```

<a id="sym-865479"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::UpdateCueListItems

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 122 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::UpdateCueListItems()
```

AST · строки 122–152

```
124 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
125 Объявляет — const UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
126 Если (!ControlConsoleCueStack || !CueListView.IsValid())
128   Завершает вызов без значения
131 Вызывает CueListItems.Reset()
133 Объявляет — TSharedPtr< FDMXControlConsoleEditorCueListItem> LastLoadedCueListItem;
134 Объявляет — const TArray<FDMXControlConsoleCue>& CuesArray = ControlConsoleCueStack->GetCuesArray();
135 Перебор — for (const FDMXControlConsoleCue& Cue : CuesArray)
137   Объявляет — const TSharedRef<FDMXControlConsoleEditorCueListItem> CueListItem = MakeShared<FDMXControlConsoleEditorCueListItem>(Cue);
138   Если (Cue == LastSelectedCue)
140     Записывает в LastLoadedCueListItem значение CueListItem
143   Вызывает CueListItems.Add(CueListItem)
146 Вызывает CueListView->RebuildList()
147 Если (LastLoadedCueListItem.IsValid())
149   Объявляет — constexpr bool bSelectItem = true;
150   Вызывает CueListView->SetItemSelection(LastLoadedCueListItem, bSelectItem)
```

<a id="sym-865480"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 154 · function

```
TSharedRef<SHeaderRow> UE::DMX::Private::SDMXControlConsoleEditorCueList::GenerateHeaderRow()
```

AST · строки 154–197

```
156 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow);
158 Вызывает HeaderRow->AddColumn ( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXControlConsoleEditorCueListColumnIDs::Color) .DefaultLabel(FText()) .FixedWidth(16.f) )
166 Вызывает HeaderRow->AddColumn ( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXControlConsoleEditorCueListColumnIDs::State) .DefaultLabel(FText()) .FixedWidth(16.f) )
174 Вызывает HeaderRow->AddColumn ( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXControlConsoleEditorCueListColumnIDs::Name) .FillWidth(0.25f) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("NameColumnLabel", "Name")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
188 Вызывает HeaderRow->AddColumn ( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXControlConsoleEditorCueListColumnIDs::Options) .DefaultLabel(FText()) .FixedWidth(102.f) )
196 Возвращает HeaderRow
```

<a id="sym-865481"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 199 · function

```
TSharedRef<ITableRow> UE::DMX::Private::SDMXControlConsoleEditorCueList::OnGenerateRow(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 199–209

```
201 Возвращает SNew(SDMXControlConsoleEditorCueListRow, OwnerTable, InItem.ToSharedRef(), WeakCueStackModel.Pin()) .OnEditCueItemColor(this, &SDMXControlConsoleEditorCueList::OnEditCueItemColor) .OnRenameCueItem(this, &SDMXControlConsoleEditorCueList::OnRenameCueItem) .OnMoveCueItem(this, &SDMXControlConsoleEditorCueList::OnMoveCueItem) .OnDeleteCueItem(this, &SDMXControlConsoleEditorCueList::OnDeleteCueItem) .OnDragDetected(this, &SDMXControlConsoleEditorCueList::OnRowDragDetected) .OnCanAcceptDrop(this, &SDMXControlConsoleEditorCueList::OnRowCanAcceptDrop) .OnAcceptDrop(this, &SDMXControlConsoleEditorCueList::OnRowAcceptDrop)
```

<a id="sym-865482"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 211 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnSelectionChanged(const TSharedPtr<FDMXControlConsoleEditorCueListItem> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 211–231

```
213 Если (NewSelection.IsValid())
215   Записывает в LastSelectedCue значение NewSelection->GetCue()
218 Если (SelectInfo != ESelectInfo::OnNavigation || !NewSelection.IsValid())
220   Завершает вызов без значения
223 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
224 Если (!CueStackModel.IsValid())
226   Завершает вызов без значения
229 Объявляет — const FDMXControlConsoleCue& SelectedCue = NewSelection->GetCue();
230 Вызывает CueStackModel->RecallCue(SelectedCue)
```

<a id="sym-865483"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDoubleClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 233 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDoubleClicked(const TSharedPtr<FDMXControlConsoleEditorCueListItem> ItemClicked)
```

AST · строки 233–239

```
235 Если (ItemClicked.IsValid())
237   Вызывает OnSelectionChanged(ItemClicked, ESelectInfo::OnNavigation)
```

<a id="sym-865484"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDragDetected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 241 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 241–262

```
243 Если (!CueListView.IsValid())
245   Возвращает FReply::Unhandled()
248 Объявляет — const TArray<TSharedPtr<FDMXControlConsoleEditorCueListItem>> SelectedCueItems = CueListView->GetSelectedItems();
249 Если (SelectedCueItems.Num() != 1)
251   Возвращает FReply::Unhandled()
254 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
256   Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> DraggedItem = SelectedCueItems[0];
257   Объявляет — const TSharedRef<FDMXControlConsoleEditorCueListDragDropOp> DragDropOp = FDMXControlConsoleEditorCueListDragDropOp::New(DraggedItem);
258   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
261 Возвращает FReply::Unhandled()
```

<a id="sym-865485"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowCanAcceptDrop

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 264 · function

```
TOptional<EItemDropZone> UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDMXControlConsoleEditorCueListItem> TargetItem)
```

AST · строки 264–275

```
266 Объявляет — TOptional<EItemDropZone> ItemDropZone;
268 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDMXControlConsoleEditorCueListDragDropOp>();
269 Если (DragDropOp.IsValid())
271   Записывает в ItemDropZone значение DropZone == EItemDropZone::BelowItem ? DropZone : EItemDropZone::AboveItem
274 Возвращает ItemDropZone
```

<a id="sym-865486"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowAcceptDrop

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 277 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDMXControlConsoleEditorCueListItem> TargetItem)
```

AST · строки 277–319

```
279 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
280 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
281 Если (!ControlConsoleCueStack || !TargetItem.IsValid() || DropZone == EItemDropZone::OntoItem)
283   Возвращает FReply::Unhandled()
286 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FDMXControlConsoleEditorCueListDragDropOp>();
287 Если (!DragDropOp.IsValid())
289   Возвращает FReply::Unhandled()
292 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> DraggedItem = DragDropOp->CueItem.Pin();
293 Если (!DraggedItem.IsValid())
295   Возвращает FReply::Unhandled()
298 Объявляет — const FDMXControlConsoleCue& DraggedCue = DraggedItem->GetCue();
299 Объявляет — const FDMXControlConsoleCue& TargetCue = TargetItem->GetCue();
301 Объявляет — const int32 DraggedCueIndex = ControlConsoleCueStack->GetCuesArray().IndexOfByKey(DraggedCue);
302 Объявляет — const int32 TargetCueIndex = ControlConsoleCueStack->GetCuesArray().IndexOfByKey(TargetCue);
303 Объявляет — int32 NewDraggedCueIndex = TargetCueIndex;
304 Если (DraggedCueIndex > TargetCueIndex && DropZone == EItemDropZone::BelowItem)
306   Операция — NewDraggedCueIndex++
308 Иначе
308   Если (DraggedCueIndex < TargetCueIndex && DropZone == EItemDropZone::AboveItem)
310     Операция — NewDraggedCueIndex--
313 Объявляет — const FScopedTransaction AcceptCueDropTransaction(LOCTEXT("AcceptCueDropTransaction", "Move Cue"));
314 Вызывает ControlConsoleCueStack->PreEditChange(nullptr)
315 Вызывает ControlConsoleCueStack->MoveCueToIndex(DraggedCue, NewDraggedCueIndex)
316 Вызывает ControlConsoleCueStack->PostEditChange()
318 Возвращает FReply::Handled()
```

<a id="sym-865487"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnEditCueItemColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 321 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnEditCueItemColor(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

AST · строки 321–339

```
323 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
324 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
325 Если (!InItem.IsValid() || !ControlConsoleCueStack)
327   Завершает вызов без значения
330 Объявляет — const FGuid CueID = InItem->GetCue().CueID;
331 Если (FDMXControlConsoleCue* Cue = ControlConsoleCueStack->FindCue(CueID))
333   Объявляет — const FScopedTransaction EditCueColorTransaction(LOCTEXT("EditCueColorTransaction", "Edit Cue color"));
334   Вызывает ControlConsoleCueStack->Modify()
335   Записывает в Cue->CueColor значение InItem->GetCue().CueColor
337   Вызывает UpdateCueListItems()
```

<a id="sym-865488"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRenameCueItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 341 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRenameCueItem(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

AST · строки 341–359

```
343 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
344 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
345 Если (!InItem.IsValid() || !ControlConsoleCueStack)
347   Завершает вызов без значения
350 Объявляет — const FGuid CueID = InItem->GetCue().CueID;
351 Если (FDMXControlConsoleCue* Cue = ControlConsoleCueStack->FindCue(CueID))
353   Объявляет — const FScopedTransaction RenameCueTransaction(LOCTEXT("RenameCueTransaction", "Rename Cue"));
354   Вызывает ControlConsoleCueStack->Modify()
355   Записывает в Cue->CueLabel значение InItem->GetCue().CueLabel
357   Вызывает UpdateCueListItems()
```

<a id="sym-865489"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnMoveCueItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 361 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnMoveCueItem(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem,EItemDropZone DropZone)
```

AST · строки 361–390

```
363 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
364 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
365 Если (!InItem.IsValid() || !ControlConsoleCueStack)
367   Завершает вызов без значения
370 Объявляет — const FDMXControlConsoleCue& Cue = InItem->GetCue();
371 Объявляет — const int32 CueIndex = ControlConsoleCueStack->GetCuesArray().IndexOfByKey(Cue);
372 Объявляет — int32 NewCueIndex = CueIndex;
373 Если (DropZone == EItemDropZone::AboveItem)
375   Операция — NewCueIndex--
377 Иначе
377   Если (DropZone == EItemDropZone::BelowItem)
379     Операция — NewCueIndex++
381   Иначе
383     Завершает вызов без значения
386 Объявляет — const FScopedTransaction MoveCueTransaction(LOCTEXT("MoveCueTransaction", "Move Cue"));
387 Вызывает ControlConsoleCueStack->PreEditChange(nullptr)
388 Вызывает ControlConsoleCueStack->MoveCueToIndex(Cue, NewCueIndex)
389 Вызывает ControlConsoleCueStack->PostEditChange()
```

<a id="sym-865490"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnDeleteCueItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.cpp, строка 392 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnDeleteCueItem(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

AST · строки 392–407

```
394 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
395 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
396 Если (!InItem.IsValid() || !ControlConsoleCueStack)
398   Завершает вызов без значения
401 Объявляет — const FDMXControlConsoleCue& CueToDelete = InItem->GetCue();
403 Объявляет — const FScopedTransaction DeleteCueTransaction(LOCTEXT("DeleteCueTransaction", "Delete Cue"));
404 Вызывает ControlConsoleCueStack->PreEditChange(nullptr)
405 Вызывает ControlConsoleCueStack->RemoveCue(CueToDelete)
406 Вызывает ControlConsoleCueStack->PostEditChange()
```

<a id="sym-865491"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::FDMXControlConsoleEditorCueListItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 37 · prototype

```
UE::DMX::Private::FDMXControlConsoleEditorCueListItem::FDMXControlConsoleEditorCueListItem(const FDMXControlConsoleCue & InCue)
```

[Разбор связанной реализации](symbols-0866.md#sym-865469)

Комментарий исходника

```
Constructor
```

<a id="sym-865492"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 40 · function

```
FDMXControlConsoleCue UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCue() const
```

AST · строки 40–40

```
40 Возвращает Cue
```

<a id="sym-865493"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 43 · prototype

```
FText UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueNameText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865470)

Комментарий исходника

```
Returns the name label of the cue this item uses, as text
```

<a id="sym-865494"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 46 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueName(const FString & CueLabel)
```

[Разбор связанной реализации](symbols-0866.md#sym-865471)

Комментарий исходника

```
Sets the name label of the cue this item uses
```

<a id="sym-865495"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 49 · prototype

```
FSlateColor UE::DMX::Private::FDMXControlConsoleEditorCueListItem::GetCueColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865472)

Комментарий исходника

```
Returns the color of the cue this item uses
```

<a id="sym-865496"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 52 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorCueListItem::SetCueColor(const FLinearColor CueColor)
```

[Разбор связанной реализации](symbols-0866.md#sym-865473)

Комментарий исходника

```
Sets the color of the cue this item uses
```

<a id="sym-865497"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 63 · prototype

```
UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDMXControlConsoleEditorCueListDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-865498"></a>

## UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 69 · prototype

```
TSharedPtr<SWidget> UE::DMX::Private::FDMXControlConsoleEditorCueListDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865475)

Комментарий исходника

```
~ Begin FDecoratedDragDropOp interface
```

<a id="sym-865499"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 81 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueList::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorCueList)
```

AST · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-865500"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 84 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorCueList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865501"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::GetSelectedCueItems

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 90 · prototype

```
TArray<TSharedPtr<FDMXControlConsoleEditorCueListItem>> UE::DMX::Private::SDMXControlConsoleEditorCueList::GetSelectedCueItems() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865477)

Комментарий исходника

```
Gets the array of current selected cue items
```

<a id="sym-865502"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::RequestRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 93 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::RequestRefresh()
```

[Разбор связанной реализации](symbols-0866.md#sym-865478)

Комментарий исходника

```
Requests the refresh of the list
```

<a id="sym-865503"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::UpdateCueListItems

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 97 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::UpdateCueListItems()
```

[Разбор связанной реализации](symbols-0866.md#sym-865479)

Комментарий исходника

```
Updates the array of Cue List Items
```

<a id="sym-865504"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 100 · prototype

```
TSharedRef<SHeaderRow> UE::DMX::Private::SDMXControlConsoleEditorCueList::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865480)

Комментарий исходника

```
Called to generate the header row of the list
```

<a id="sym-865505"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 103 · prototype

```
TSharedRef<ITableRow> UE::DMX::Private::SDMXControlConsoleEditorCueList::OnGenerateRow(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0866.md#sym-865481)

Комментарий исходника

```
Called to generate a row in the list
```

<a id="sym-865506"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 106 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnSelectionChanged(const TSharedPtr<FDMXControlConsoleEditorCueListItem> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865482)

Комментарий исходника

```
Called when selection in the list changed
```

<a id="sym-865507"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDoubleClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 109 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDoubleClicked(const TSharedPtr<FDMXControlConsoleEditorCueListItem> ItemClicked)
```

[Разбор связанной реализации](symbols-0866.md#sym-865483)

Комментарий исходника

```
Called when a row was double clicked
```

<a id="sym-865508"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDragDetected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 112 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865484)

Комментарий исходника

```
Called when a row in the list was dragged
```

<a id="sym-865509"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowCanAcceptDrop

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 115 · prototype

```
TOptional<EItemDropZone> UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDMXControlConsoleEditorCueListItem> TargetItem)
```

[Разбор связанной реализации](symbols-0866.md#sym-865485)

Комментарий исходника

```
Called when the row drop operation needs to be accepted
```

<a id="sym-865510"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowAcceptDrop

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 118 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FDMXControlConsoleEditorCueListItem> TargetItem)
```

[Разбор связанной реализации](symbols-0866.md#sym-865486)

Комментарий исходника

```
Called when the row drop operation is accepted
```

<a id="sym-865511"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnEditCueItemColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 121 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnEditCueItemColor(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

[Разбор связанной реализации](symbols-0866.md#sym-865487)

Комментарий исходника

```
Called when the color of an item in the list is changed
```

<a id="sym-865512"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRenameCueItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 124 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnRenameCueItem(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

[Разбор связанной реализации](symbols-0866.md#sym-865488)

Комментарий исходника

```
Called when the name label of an item in the list is changed
```

<a id="sym-865513"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnMoveCueItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 127 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnMoveCueItem(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-0866.md#sym-865489)

Комментарий исходника

```
Called when an item in the list is deleted
```

<a id="sym-865514"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueList::OnDeleteCueItem

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueList.h, строка 130 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueList::OnDeleteCueItem(TSharedPtr<FDMXControlConsoleEditorCueListItem> InItem)
```

[Разбор связанной реализации](symbols-0866.md#sym-865490)

Комментарий исходника

```
Called when an item in the list is deleted
```

<a id="sym-865515"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 26 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedRef<FDMXControlConsoleEditorCueListItem> & InItem,TSharedPtr<FDMXControlConsoleCueStackModel> InCueStackModel)
```

AST · строки 26–49

```
28 Если (!InCueStackModel.IsValid())
30   Завершает вызов без значения
33 Записывает в WeakCueStackModel значение InCueStackModel
34 Записывает в Item значение InItem
36 Записывает в OnEditCueItemColorDelegate значение InArgs._OnEditCueItemColor
37 Записывает в OnRenameCueItemDelegate значение InArgs._OnRenameCueItem
38 Записывает в OnMoveCueItemDelegate значение InArgs._OnMoveCueItem
39 Записывает в OnDeleteCueItemDelegate значение InArgs._OnDeleteCueItem
41 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXControlConsoleEditorCueListItem>>::Construct( FSuperRowType::FArguments() .OnDragDetected(InArgs._OnDragDetected) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .IsEnabled(InArgs._IsEnabled) .Style(&FDMXEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("FixturePatchList.Row")), InOwnerTable)
```

<a id="sym-865516"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 51–71

```
53 Если (ColumnName == FDMXControlConsoleEditorCueListColumnIDs::Color)
55   Возвращает GenerateCueColorRow()
57 Иначе
57   Если (ColumnName == FDMXControlConsoleEditorCueListColumnIDs::State)
59     Возвращает GenerateCueStateRow()
61   Иначе
61     Если (ColumnName == FDMXControlConsoleEditorCueListColumnIDs::Name)
63       Возвращает GenerateCueNameRow()
65     Иначе
65       Если (ColumnName == FDMXControlConsoleEditorCueListColumnIDs::Options)
67         Возвращает GenerateCueOptionsRow()
70 Возвращает SNullWidget::NullWidget
```

<a id="sym-865517"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueColorRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 73 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueColorRow()
```

AST · строки 73–86

```
75 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .Padding(5.f, 2.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity(Item.Get(), &FDMXControlConsoleEditorCueListItem::GetCueColor) .OnMouseButtonDown(this, &SDMXControlConsoleEditorCueListRow::OnCueColorMouseButtonClick) ]
```

<a id="sym-865518"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueStateRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 88 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueStateRow()
```

AST · строки 88–106

```
90 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .Padding(5.f, 2.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SBox) .Visibility(this, &SDMXControlConsoleEditorCueListRow::GetRecalledCueTagVisibility) .WidthOverride(2.f) .Padding(0.f, 10.f) [ SNew(SImage) .Image(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.WhiteBrush")) .ColorAndOpacity(FLinearColor::White) ] ]
```

<a id="sym-865519"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueNameRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 108 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueNameRow()
```

AST · строки 108–123

```
110 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(CueLabelEditableTextBlock, SInlineEditableTextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SDMXControlConsoleEditorCueListRow::GetCueNameAsText) .ColorAndOpacity(FLinearColor::White) .OnTextCommitted(this, &SDMXControlConsoleEditorCueListRow::OnCueNameTextCommitted) ]
```

<a id="sym-865520"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueOptionsRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 125 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueOptionsRow()
```

AST · строки 125–176

```
127 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ GenerateRowOptionButtonWidget ( FAppStyle::Get().GetBrush("Icons.Edit"), FOnClicked::CreateSP(this, &SDMXControlConsoleEditorCueListRow::OnRenameItemClicked) ) ] + SHorizontalBox::Slot() .AutoWidth() [ GenerateRowOptionButtonWidget ( FAppStyle::Get().GetBrush("Icons.ChevronUp"), FOnClicked::CreateSP(this, &SDMXControlConsoleEditorCueListRow::OnMoveItemClicked, EItemDropZone::AboveItem) ) ] + SHorizontalBox::Slot() .AutoWidth() [ GenerateRowOptionButtonWidget ( FAppStyle::Get().GetBrush("Icons.ChevronDown"), FOnClicked::CreateSP(this, &SDMXControlConsoleEditorCueListRow::OnMoveItemClicked, EItemDropZone::BelowItem) ) ] + SHorizontalBox::Slot() .AutoWidth() [ GenerateRowOptionButtonWidget ( FAppStyle::Get().GetBrush("Icons.X"), FOnClicked::CreateSP(this, &SDMXControlConsoleEditorCueListRow::OnDeleteItemClicked) ) ] ]
```

<a id="sym-865521"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateRowOptionButtonWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 178 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateRowOptionButtonWidget(const FSlateBrush * IconBrush,FOnClicked OnClicked)
```

AST · строки 178–197

```
180 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.f) .HeightOverride(22.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(OnClicked) .ContentPadding(0.f) [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-865522"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueColorMouseButtonClick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 199 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueColorMouseButtonClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 199–226

```
201 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton || !Item.IsValid())
203   Возвращает FReply::Unhandled()
206 Объявляет — const FLinearColor InitialColor = Item->GetCueColor().GetSpecifiedColor();
208 Объявляет — FColorPickerArgs PickerArgs;
210 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
211 Записывает в PickerArgs.bUseAlpha значение true
212 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
213 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SDMXControlConsoleEditorCueListRow::OnSetCueColorFromColorPicker)
214 Записывает в PickerArgs.InitialColor значение InitialColor
215 Записывает в PickerArgs.ParentWidget значение AsShared()
216 Объявляет — FWidgetPath ParentWidgetPath;
217 Если (FSlateApplication::Get().FindPathToWidget(AsShared(), ParentWidgetPath))
219   Записывает в PickerArgs.bOpenAsMenu значение FSlateApplication::Get().FindMenuInWidgetPath(ParentWidgetPath).IsValid()
223 Вызывает OpenColorPicker(PickerArgs)
225 Возвращает FReply::Handled()
```

<a id="sym-865523"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnSetCueColorFromColorPicker

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 228 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnSetCueColorFromColorPicker(FLinearColor NewColor)
```

AST · строки 228–235

```
230 Если (Item.IsValid())
232   Вызывает Item->SetCueColor(NewColor)
233   Вызывает OnEditCueItemColorDelegate.ExecuteIfBound(Item)
```

<a id="sym-865524"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetCueNameAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 237 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetCueNameAsText() const
```

AST · строки 237–257

```
239 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
240 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleEditorData() : nullptr;
241 Объявляет — const UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
242 Если (!ControlConsoleEditorData || !ControlConsoleCueStack || !Item.IsValid())
244   Возвращает FText::GetEmpty()
247 Объявляет — const FDMXControlConsoleCue& Cue = Item->GetCue();
248 Объявляет — FString CueName = Item->GetCueNameText().ToString();
251 Если (ControlConsoleCueStack->CanStore() && ControlConsoleEditorData->LoadedCue == Cue)
253   Обновляет CueName операцией += с TEXT("  [edited]")
256 Возвращает FText::FromString(CueName)
```

<a id="sym-865525"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueNameTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 259 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueNameTextCommitted(const FText & NewName,ETextCommit::Type InCommit)
```

AST · строки 259–266

```
261 Если (Item.IsValid())
263   Вызывает Item->SetCueName(NewName.ToString())
264   Вызывает OnRenameCueItemDelegate.ExecuteIfBound(Item)
```

<a id="sym-865526"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnEnterCueLabelTextBlockEditMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 268 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnEnterCueLabelTextBlockEditMode()
```

AST · строки 268–276

```
270 Вызывает EnterCueLabelTextBlockEditModeTimerHandle.Invalidate()
272 Если (CueLabelEditableTextBlock.IsValid())
274   Вызывает CueLabelEditableTextBlock->EnterEditingMode()
```

<a id="sym-865527"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnRenameItemClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 278 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnRenameItemClicked()
```

AST · строки 278–286

```
280 Если (!EnterCueLabelTextBlockEditModeTimerHandle.IsValid())
282   Записывает в EnterCueLabelTextBlockEditModeTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXControlConsoleEditorCueListRow::OnEnterCueLabelTextBlockEditMode))
285 Возвращает FReply::Handled()
```

<a id="sym-865528"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnMoveItemClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 288 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnMoveItemClicked(EItemDropZone DropZone)
```

AST · строки 288–296

```
290 Если (Item.IsValid())
292   Вызывает OnMoveCueItemDelegate.ExecuteIfBound(Item, DropZone)
295 Возвращает FReply::Handled()
```

<a id="sym-865529"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnDeleteItemClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 298 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnDeleteItemClicked()
```

AST · строки 298–306

```
300 Если (Item.IsValid())
302   Вызывает OnDeleteCueItemDelegate.ExecuteIfBound(Item)
305 Возвращает FReply::Handled()
```

<a id="sym-865530"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetRecalledCueTagVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.cpp, строка 308 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetRecalledCueTagVisibility() const
```

AST · строки 308–320

```
310 Объявляет — bool bIsVisible = false;
312 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
313 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleEditorData() : nullptr;
314 Если (ControlConsoleEditorData && Item.IsValid())
316   Записывает в bIsVisible значение ControlConsoleEditorData->LoadedCue == Item->GetCue()
319 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-865531"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 27 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueListRow::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorCueListRow)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-865532"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 31 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorCueListRow::SLATE_EVENT(FDMXControleConsolEditorCueListItemDelegate,OnEditCueItemColor)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Executed when the color of a cue list item is edited
```

<a id="sym-865533"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 58 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0866.md#sym-865516)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-865534"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueColorRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 63 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueColorRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865517)

Комментарий исходника

```
Generates the row that displays the color of the Cue
```

<a id="sym-865535"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueStateRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 66 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueStateRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865518)

Комментарий исходника

```
Generates the row that displays the recall state of the Cue
```

<a id="sym-865536"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueNameRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 69 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueNameRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865519)

Комментарий исходника

```
Generates the row that displays the name label of the Cue
```

<a id="sym-865537"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueOptionsRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 72 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateCueOptionsRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865520)

Комментарий исходника

```
Generates the row that displays the edit options for the Cue
```

<a id="sym-865538"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateRowOptionButtonWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 75 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GenerateRowOptionButtonWidget(const FSlateBrush * IconBrush,FOnClicked OnClicked)
```

[Разбор связанной реализации](symbols-0866.md#sym-865521)

Комментарий исходника

```
Generates a row option button with the given parameters
```

<a id="sym-865539"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueColorMouseButtonClick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 78 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueColorMouseButtonClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865522)

Комментарий исходника

```
Called when the color section of this row is clicked
```

<a id="sym-865540"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnSetCueColorFromColorPicker

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 81 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnSetCueColorFromColorPicker(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0866.md#sym-865523)

Комментарий исходника

```
Called when the color picker value is committed
```

<a id="sym-865541"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetCueNameAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 84 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetCueNameAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865524)

Комментарий исходника

```
Gets the current cue name as text
```

<a id="sym-865542"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueNameTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 87 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnCueNameTextCommitted(const FText & NewName,ETextCommit::Type InCommit)
```

[Разбор связанной реализации](symbols-0866.md#sym-865525)

Комментарий исходника

```
Called when the text in the cue name text box is committed
```

<a id="sym-865543"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnEnterCueLabelTextBlockEditMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 90 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnEnterCueLabelTextBlockEditMode()
```

[Разбор связанной реализации](symbols-0866.md#sym-865526)

Комментарий исходника

```
Called to enter the edit mode of the cue label text block
```

<a id="sym-865544"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnRenameItemClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 93 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnRenameItemClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865527)

Комментарий исходника

```
Called when the rename button is clicked
```

<a id="sym-865545"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnMoveItemClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 96 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnMoveItemClicked(EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-0866.md#sym-865528)

Комментарий исходника

```
Called when the move button is clicked
```

<a id="sym-865546"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnDeleteItemClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 99 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueListRow::OnDeleteItemClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865529)

Комментарий исходника

```
Called when the delete button is clicked
```

<a id="sym-865547"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetRecalledCueTagVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueListRow.h, строка 102 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorCueListRow::GetRecalledCueTagVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865530)

Комментарий исходника

```
Gets the visibility of the recalled cue tag
```

<a id="sym-865548"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 28 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::Construct(const FArguments & InArgs,TSharedPtr<FDMXControlConsoleCueStackModel> InCueStackModel)
```

AST · строки 28–122

```
30 Если (!ensureMsgf(InCueStackModel.IsValid(), TEXT("Invalid control console cue stack model, cannot create layout toolbar correctly.")))
32   Завершает вызов без значения
35 Записывает в WeakCueStackModel значение InCueStackModel
37 Объявляет — const UDMXControlConsoleData* ControlConsoleData = InCueStackModel->GetControlConsoleData();
38 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = ControlConsoleData ? ControlConsoleData->GetCueStack() : nullptr;
39 Если (ControlConsoleCueStack)
41   Вызывает ControlConsoleCueStack->GetOnCueStackChanged().AddSP(this, &SDMXControlConsoleEditorCueStackComboBox::UpdateCueStackComboBoxSource)
44 Операция — ChildSlot [ SNew(SHorizontalBox) // Cue stack combo box section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SAssignNew(CueStackComboBox, SComboBox<TSharedPtr<FDMXControlConsoleEditorCueListItem>>) .OnGenerateWidget(this, &SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxOptionWidget) .OptionsSource(&ComboBoxSource) .OnSelectionChanged(this, &SDMXControlConsoleEditorCueStackComboBox::OnCueStackComboBoxSelectionChanged) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("ComboBox"))) .ItemStyle(&FDMXControlConsoleEditorStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("DMXControlConsole.FaderGroupToolbar"))) [ GenerateComboBoxContentWidget() ] ] // Add new cue button section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .WidthOverride(28.f) .HeightOverride(22.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDMXControlConsoleEditorCueStackComboBox::OnAddNewCueClicked) .IsEnabled(this, &SDMXControlConsoleEditorCueStackComboBox::IsAddNewCueButtonEnabled) .ToolTipText(LOCTEXT("CueStackComboBoxAddNewCueButton_ToolTip", "Add New Cue")) .ContentPadding(FMargin(-10.f, 0.f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] ] ] // Store cue button section + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .WidthOverride(28.f) .HeightOverride(22.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SDMXControlConsoleEditorCueStackComboBox::OnStoreCueClicked) .IsEnabled(this, &SDMXControlConsoleEditorCueStackComboBox::IsStoreCueButtonEnabled) .ToolTipText(LOCTEXT("CueStackComboBoxStoreCueButton_ToolTip", "Store Cue")) .ContentPadding(FMargin(-10.f, 0.f)) [ SNew(SImage) .Image(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.StoreCue")) .ColorAndOpacity(FStyleColors::White) ] ] ] ]
121 Вызывает UpdateCueStackComboBoxSource()
```

<a id="sym-865549"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 124 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 124–150

```
126 Объявляет — const TArray<UClass*> MatchingContextClasses = { UDMXControlConsoleData::StaticClass(), UDMXControlConsoleCueStack::StaticClass() };
132 Объявляет — const bool bMatchesContext = Algo::AnyOf(TransactionObjectContexts, [this, MatchingContextClasses](const TPair<UObject*, FTransactionObjectEvent>& Pair) { bool bMatchesClasses = false; const UObject* Object = Pair.Key; if (IsValid(Object)) { const UClass* ObjectClass = Object->GetClass(); bMatchesClasses = Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); }); } return bMatchesClasses; });
149 Возвращает bMatchesContext
```

<a id="sym-865550"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext::__anon94406ace0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 134 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext::__anon94406ace0102(const TPair<UObject*, FTransactionObjectEvent>& Pair)
```

Лямбда AST · строки 134–147

```
133 Захват лямбды — [this, MatchingContextClasses]
135 Объявляет — bool bMatchesClasses = false;
136 Объявляет — const UObject* Object = Pair.Key;
137 Если (IsValid(Object))
139   Объявляет — const UClass* ObjectClass = Object->GetClass();
140   Записывает в bMatchesClasses значение Algo::AnyOf(MatchingContextClasses, [ObjectClass](UClass* InClass) { return IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass); })
146 Возвращает bMatchesClasses
```

<a id="sym-865551"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext::__anon94406ace0102::__anon94406ace0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 141 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext::__anon94406ace0102::__anon94406ace0202(UClass* InClass)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [ObjectClass]
142 Возвращает IsValid(ObjectClass) && ObjectClass->IsChildOf(InClass)
```

<a id="sym-865552"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 152 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostUndo(bool bSuccess)
```

Передаёт управление UpdateCueStackComboBoxSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает UpdateCueStackComboBoxSource()
```

<a id="sym-865553"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 157 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostRedo(bool bSuccess)
```

Передаёт управление UpdateCueStackComboBoxSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UpdateCueStackComboBoxSource()
```

<a id="sym-865554"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxContentWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 162 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxContentWidget()
```

AST · строки 162–199

```
164 Объявляет — const TSharedRef<SWidget> ComboBoxContentWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinDesiredWidth(4.f) .MinDesiredHeight(14.f) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity(this, &SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueColor) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(70.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueNameAsText) ] ];
198 Возвращает ComboBoxContentWidget
```

<a id="sym-865555"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxOptionWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 201 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxOptionWidget(const TSharedPtr<FDMXControlConsoleEditorCueListItem> CueItem)
```

AST · строки 201–245

```
203 Если (!CueItem.IsValid())
205   Возвращает SNullWidget::NullWidget
208 Объявляет — const FSlateColor CueColor = CueItem->GetCueColor();
209 Объявляет — const FText CueNameAsText = CueItem->GetCueNameText();
211 Объявляет — const TSharedRef<SWidget> ComboBoxOptionWidget = SNew(SHorizontalBox) // Row color tag + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinDesiredWidth(4.f) .MinDesiredHeight(14.f) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity(CueColor) ] ] // Row name label + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(140.f) .Padding(6.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(CueNameAsText) .ToolTipText(CueNameAsText) ];
244 Возвращает ComboBoxOptionWidget
```

<a id="sym-865556"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::UpdateCueStackComboBoxSource

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 247 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::UpdateCueStackComboBoxSource()
```

AST · строки 247–277

```
249 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
250 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleEditorData() : nullptr;
251 Объявляет — const UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
252 Если (!ControlConsoleEditorData || !ControlConsoleCueStack || !CueStackComboBox.IsValid())
254   Завершает вызов без значения
257 Вызывает ComboBoxSource.Reset()
259 Объявляет — TSharedPtr<FDMXControlConsoleEditorCueListItem> LastLoadedCueItem;
260 Объявляет — const TArray<FDMXControlConsoleCue>& CuesArray = ControlConsoleCueStack->GetCuesArray();
261 Перебор — for (const FDMXControlConsoleCue& Cue : CuesArray)
263   Объявляет — const TSharedRef<FDMXControlConsoleEditorCueListItem> CueListItem = MakeShared<FDMXControlConsoleEditorCueListItem>(Cue);
264   Если (Cue == ControlConsoleEditorData->LoadedCue)
266     Записывает в LastLoadedCueItem значение CueListItem
269   Вызывает ComboBoxSource.Add(CueListItem)
272 Вызывает CueStackComboBox->RefreshOptions()
273 Если (LastLoadedCueItem.IsValid())
275   Вызывает CueStackComboBox->SetSelectedItem(LastLoadedCueItem)
```

<a id="sym-865557"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnCueStackComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 279 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnCueStackComboBoxSelectionChanged(const TSharedPtr<FDMXControlConsoleEditorCueListItem> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 279–292

```
281 Если (!NewSelection.IsValid() || (SelectInfo != ESelectInfo::OnMouseClick && SelectInfo != ESelectInfo::OnKeyPress))
283   Завершает вызов без значения
286 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
287 Если (CueStackModel.IsValid())
289   Объявляет — const FDMXControlConsoleCue& SelectedCue = NewSelection->GetCue();
290   Вызывает CueStackModel->RecallCue(SelectedCue)
```

<a id="sym-865558"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsAddNewCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 294 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsAddNewCueButtonEnabled() const
```

AST · строки 294–297

```
296 Возвращает WeakCueStackModel.IsValid() && WeakCueStackModel.Pin()->IsAddNewCueButtonEnabled()
```

<a id="sym-865559"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsStoreCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 299 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsStoreCueButtonEnabled() const
```

AST · строки 299–310

```
301 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
302 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> SelectedCueItem = CueStackComboBox.IsValid() ? CueStackComboBox->GetSelectedItem() : nullptr;
303 Если (!CueStackModel.IsValid() || !SelectedCueItem.IsValid())
305   Возвращает false
308 Объявляет — const FDMXControlConsoleCue& SelectedCue = SelectedCueItem->GetCue();
309 Возвращает CueStackModel->IsStoreCueButtonEnabled(SelectedCue)
```

<a id="sym-865560"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnAddNewCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 312 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnAddNewCueClicked()
```

AST · строки 312–323

```
314 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
315 Если (CueStackModel.IsValid())
317   Вызывает CueStackModel->AddNewCue()
319   Возвращает FReply::Handled()
322 Возвращает FReply::Unhandled()
```

<a id="sym-865561"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnStoreCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 325 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnStoreCueClicked()
```

AST · строки 325–343

```
327 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
328 Если (!CueStackModel.IsValid() || !CueStackComboBox.IsValid())
330   Возвращает FReply::Unhandled()
333 Объявляет — const TSharedPtr<FDMXControlConsoleEditorCueListItem> SelectedItem = CueStackComboBox->GetSelectedItem();
334 Если (!SelectedItem.IsValid())
336   Возвращает FReply::Unhandled()
339 Объявляет — const FDMXControlConsoleCue& SelectedCue = SelectedItem->GetCue();
340 Вызывает CueStackModel->StoreCue(SelectedCue)
342 Возвращает FReply::Handled()
```

<a id="sym-865562"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 345 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueColor() const
```

AST · строки 345–356

```
347 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
348 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleEditorData() : nullptr;
349 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
350 Объявляет — const bool bHasValidCueData = ControlConsoleEditorData && ControlConsoleCueStack && ControlConsoleCueStack->FindCue(ControlConsoleEditorData->LoadedCue.CueID);
355 Возвращает bHasValidCueData ? ControlConsoleEditorData->LoadedCue.CueColor : FLinearColor::White
```

<a id="sym-865563"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueNameAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.cpp, строка 358 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueNameAsText() const
```

AST · строки 358–382

```
360 Объявляет — const TSharedPtr<FDMXControlConsoleCueStackModel> CueStackModel = WeakCueStackModel.Pin();
361 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleEditorData() : nullptr;
362 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = CueStackModel.IsValid() ? CueStackModel->GetControlConsoleCueStack() : nullptr;
363 Объявляет — const bool bHasValidCueData = ControlConsoleEditorData && ControlConsoleCueStack && ControlConsoleCueStack->FindCue(ControlConsoleEditorData->LoadedCue.CueID);
368 Если (!bHasValidCueData)
370   Возвращает LOCTEXT("NoValidCueText", "No Cue")
373 Объявляет — FString LastRecalledCueName = ControlConsoleEditorData->LoadedCue.CueLabel;
376 Если (ControlConsoleCueStack->CanStore())
378   Обновляет LastRecalledCueName операцией += с TEXT("  [edited]")
381 Возвращает FText::FromString(LastRecalledCueName)
```

<a id="sym-865564"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 23 · function

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorCueStackComboBox)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-865565"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 26 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865566"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 33 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865549)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-865567"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 34 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865552)

<a id="sym-865568"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 35 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0866.md#sym-865553)

<a id="sym-865569"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxContentWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 40 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxContentWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865554)

Комментарий исходника

```
Generates the content widget for the cue stack combo box
```

<a id="sym-865570"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxOptionWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GenerateComboBoxOptionWidget(const TSharedPtr<FDMXControlConsoleEditorCueListItem> CueItem)
```

[Разбор связанной реализации](symbols-0866.md#sym-865555)

Комментарий исходника

```
Generates a widget for each element in the cue stack combo box
```

<a id="sym-865571"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::UpdateCueStackComboBoxSource

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 46 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::UpdateCueStackComboBoxSource()
```

[Разбор связанной реализации](symbols-0866.md#sym-865556)

Комментарий исходника

```
Updates the array of combo box source items
```

<a id="sym-865572"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnCueStackComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 49 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnCueStackComboBoxSelectionChanged(const TSharedPtr<FDMXControlConsoleEditorCueListItem> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865557)

Комментарий исходника

```
Called when selection in the combo box changed
```

<a id="sym-865573"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsAddNewCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 52 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsAddNewCueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865558)

Комментарий исходника

```
True if there's at least one fader group in the current control console
```

<a id="sym-865574"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsStoreCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 55 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::IsStoreCueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865559)

Комментарий исходника

```
True if there's at least one selected cue item
```

<a id="sym-865575"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnAddNewCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 58 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnAddNewCueClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865560)

Комментарий исходника

```
Called when the add new cue button is clicked
```

<a id="sym-865576"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnStoreCueClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 61 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::OnStoreCueClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865561)

Комментарий исходника

```
Called when the store cue button is clicked
```

<a id="sym-865577"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 64 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865562)

Комментарий исходника

```
Gets the color of the loaded cue, if valid
```

<a id="sym-865578"></a>

## UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueNameAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorCueStackComboBox.h, строка 67 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorCueStackComboBox::GetLoadedCueNameAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865563)

Комментарий исходника

```
Gets the name label of the loaded cue as text, if valid
```

<a id="sym-865579"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.cpp, строка 15 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::Construct(const FArguments & InArgs)
```

AST · строки 15–40

```
17 Записывает в bIsExpanded значение InArgs._IsExpanded
18 Записывает в OnExpandClicked значение InArgs._OnExpandClicked
20 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ClickMethod(EButtonClickMethod::MouseDown) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(InArgs._ToolTipText) .OnClicked(this, &SDMXControlConsoleEditorExpandArrowButton::OnExpandArrowClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &SDMXControlConsoleEditorExpandArrowButton::GetExpandArrowImage) ] ]
39 Вызывает SetExpandArrow(bIsExpanded)
```

<a id="sym-865580"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SetExpandArrow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.cpp, строка 42 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SetExpandArrow(bool bExpand)
```

AST · строки 42–46

```
44 Записывает в bIsExpanded значение bExpand
45 Вызывает OnExpandClicked.ExecuteIfBound(bIsExpanded)
```

<a id="sym-865581"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::ToggleExpandArrow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.cpp, строка 48 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::ToggleExpandArrow()
```

AST · строки 48–52

```
50 Записывает в bIsExpanded значение !bIsExpanded
51 Вызывает OnExpandClicked.ExecuteIfBound(bIsExpanded)
```

<a id="sym-865582"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::OnExpandArrowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.cpp, строка 54 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::OnExpandArrowClicked()
```

AST · строки 54–59

```
56 Вызывает ToggleExpandArrow()
58 Возвращает FReply::Handled()
```

<a id="sym-865583"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::GetExpandArrowImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.cpp, строка 61 · function

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::GetExpandArrowImage() const
```

AST · строки 61–85

```
63 Если (IsExpanded())
65   Если (IsHovered())
67     Возвращает FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")
69   Иначе
71     Возвращает FAppStyle::GetBrush("TreeArrow_Collapsed")
74 Иначе
76   Если (IsHovered())
78     Возвращает FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")
80   Иначе
82     Возвращает FAppStyle::GetBrush("TreeArrow_Expanded")
```

<a id="sym-865584"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 22 · function

```
UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorExpandArrowButton)
```

AST · строки 22–24

```
23 Инициализирует — : _IsExpanded(true)
24 Пустое тело функции.
```

<a id="sym-865585"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 26 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SLATE_ARGUMENT(bool,IsExpanded)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
True if the button is in expand state
```

<a id="sym-865586"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SetExpandArrow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 37 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::SetExpandArrow(bool bExpand)
```

[Разбор связанной реализации](symbols-0866.md#sym-865580)

Комментарий исходника

```
Sets expand state of the button
```

<a id="sym-865587"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::ToggleExpandArrow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 40 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::ToggleExpandArrow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865581)

Комментарий исходника

```
Toggles the expand state of the button
```

<a id="sym-865588"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::IsExpanded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 43 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::IsExpanded() const
```

AST · строки 43–43

```
43 Возвращает bIsExpanded
```

<a id="sym-865589"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::OnExpandArrowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 47 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::OnExpandArrowClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865582)

Комментарий исходника

```
Called when this widget's button is clicked
```

<a id="sym-865590"></a>

## UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::GetExpandArrowImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorExpandArrowButton.h, строка 50 · prototype

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorExpandArrowButton::GetExpandArrowImage() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865583)

Комментарий исходника

```
Gets brush for the Expander Arrow Button
```

<a id="sym-865591"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 31 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::Construct(const FArguments & InArgs,const TWeakPtr<FDMXControlConsoleFaderGroupControllerModel> & InFaderGroupControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 31–119

```
33 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, cannot create fader group toolbar correctly.")))
35   Завершает вызов без значения
38 Если (!ensureMsgf(InFaderGroupControllerModel.IsValid(), TEXT("Invalid fader group controller model, cannot create fader group controller toolbar correctly.")))
40   Завершает вызов без значения
43 Записывает в EditorModel значение InEditorModel
44 Записывает в WeakFaderGroupControllerModel значение InFaderGroupControllerModel
46 Вызывает UpdateComboBoxSource()
48 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(120.f) [ SNew(SHorizontalBox) // Combo Box section + SHorizontalBox::Slot() .MaxWidth(120.f) .AutoWidth() [ SAssignNew(FixturePatchesComboBox, SComboBox<TSharedPtr<FDMXEntityFixturePatchRef>>) .OptionsSource(&ComboBoxSource) .OnGenerateWidget(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GenerateFixturePatchesComboBoxWidget) .OnComboBoxOpening(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::UpdateComboBoxSource) .OnSelectionChanged(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxSelectionChanged) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("ComboBox"))) .ItemStyle(&FDMXControlConsoleEditorStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("DMXControlConsole.FaderGroupToolbar"))) .ToolTipText(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerFixturePatchNameText) .Visibility(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GetComboBoxVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("Icons.FixturePatch")) .ColorAndOpacity(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerEditorColor) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 0.f) .AutoWidth() [ SNew(SBox) .WidthOverride(56.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerFixturePatchNameText) ] ] ] ] // Fader Group Controller user name text box section + SHorizontalBox::Slot() .MaxWidth(120.f) .AutoWidth() [ SNew(SBox) .MinDesiredHeight(26.f) [ SNew(SEditableTextBox) .SelectAllTextWhenFocused(true) .Justification(ETextJustify::Center) .MinDesiredWidth(120.f) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerUserNameText) .IsReadOnly(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::IsUserNameTextBoxReadOnly) .OnTextCommitted(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxTextCommitted) .Visibility(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::GetUserNameTextBoxVisibility) ] ] ] ]
```

<a id="sym-865592"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 121 · function

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupController() const
```

AST · строки 121–125

```
123 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
124 Возвращает FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr
```

<a id="sym-865593"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GenerateFixturePatchesComboBoxWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 127 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GenerateFixturePatchesComboBoxWidget(const TSharedPtr<FDMXEntityFixturePatchRef> FixturePatchRef)
```

AST · строки 127–175

```
129 Если (FixturePatchRef.IsValid())
131   Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef->GetFixturePatch();
132   Объявляет — const FLinearColor EditorTagColor = IsValid(FixturePatch) ? FixturePatch->EditorColor : FLinearColor::White;
133   Объявляет — const FString FixturePatchName = IsValid(FixturePatch) ? FixturePatch->Name : TEXT("Undefined");
135   Объявляет — const TSharedRef<SWidget> ComboBoxWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinDesiredWidth(4.f) .MinDesiredHeight(14.f) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity(EditorTagColor) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(140.f) .Padding(6.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(FixturePatchName)) .ToolTipText(FText::FromString(FixturePatchName)) ];
166   Если (FixturePatch)
168     Вызывает ComboBoxWidget->SetEnabled(TAttribute<bool>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable, FixturePatch))
171   Возвращает ComboBoxWidget
174 Возвращает SNullWidget::NullWidget
```

<a id="sym-865594"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 177 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable(const UDMXEntityFixturePatch * InFixturePatch) const
```

AST · строки 177–211

```
179 Если (!InFixturePatch)
181   Возвращает false
184 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
185 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
186 Если (!ActiveLayout)
188   Возвращает false
191 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
193 Объявляет — const auto IsFixturePatchInUseLambda = [InFixturePatch](const UDMXControlConsoleFaderGroupController* FaderGroupController) { if (!FaderGroupController || !FaderGroupController->IsActive()) { return false; } const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups(); const bool bIsFixturePatchInUse = Algo::AnyOf(FaderGroups, [InFixturePatch](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == InFixturePatch; }); return bIsFixturePatchInUse; };
210 Возвращает !Algo::AnyOf(AllFaderGroupControllers, IsFixturePatchInUseLambda)
```

<a id="sym-865595"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable::__anon30ec144e0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 194 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable::__anon30ec144e0102(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 194–208

```
193 Захват лямбды — [InFixturePatch]
195 Если (!FaderGroupController || !FaderGroupController->IsActive())
197   Возвращает false
200 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
201 Объявляет — const bool bIsFixturePatchInUse = Algo::AnyOf(FaderGroups, [InFixturePatch](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == InFixturePatch; });
207 Возвращает bIsFixturePatchInUse
```

<a id="sym-865596"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable::__anon30ec144e0102::__anon30ec144e0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 203 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable::__anon30ec144e0102::__anon30ec144e0202(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [InFixturePatch]
204 Возвращает FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == InFixturePatch
```

<a id="sym-865597"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::UpdateComboBoxSource

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 213 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::UpdateComboBoxSource()
```

AST · строки 213–239

```
215 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
216 Записывает в DMXLibrary значение ControlConsoleData ? ControlConsoleData->GetDMXLibrary() : nullptr
218 Вызывает ComboBoxSource.Reset(ComboBoxSource.Num())
219 Вызывает ComboBoxSource.Add(MakeShared<FDMXEntityFixturePatchRef>())
221 Если (DMXLibrary.IsValid())
223   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInLibrary = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
224   Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatchesInLibrary)
226     Если (FixturePatch && IsFixturePatchStillAvailable(FixturePatch))
228       Объявляет — const TSharedRef<FDMXEntityFixturePatchRef> FixturePatchRef = MakeShared<FDMXEntityFixturePatchRef>();
229       Вызывает FixturePatchRef->SetEntity(FixturePatch)
230       Вызывает ComboBoxSource.Add(FixturePatchRef)
235 Если (FixturePatchesComboBox.IsValid())
237   Вызывает FixturePatchesComboBox->RefreshOptions()
```

<a id="sym-865598"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 241 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxSelectionChanged(const TSharedPtr<FDMXEntityFixturePatchRef> FixturePatchRef,ESelectInfo::Type SelectInfo)
```

AST · строки 241–321

```
243 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
244 Если (!FaderGroupControllerModel.IsValid() || !FaderGroupControllerModel->HasSingleFaderGroup())
246   Завершает вызов без значения
249 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel->GetFaderGroupController();
250 Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup();
251 Если (!FaderGroupController || !FaderGroup || !EditorModel.IsValid())
253   Завершает вызов без значения
256 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
257 Вызывает SelectionHandler->ClearElementControllersSelection(FaderGroupController)
259 Объявляет — UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
260 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
261 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
262 Если (!ControlConsoleData || !ActiveLayout)
264   Завершает вызов без значения
267 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr;
268 Объявляет — UDMXControlConsoleFaderGroup* FaderGroupToAdd = nullptr;
270 Объявляет — const FScopedTransaction GenerateFaderGroupControllerFromComboBoxSelectionTransaction(LOCTEXT("GenerateFaderGroupControllerFromComboBoxSelectionTransaction", "Replace Fader Group"));
271 Если (FixturePatch)
274   Записывает в FaderGroupToAdd значение ControlConsoleData->FindFaderGroupByFixturePatch(FixturePatch)
276 Иначе
276   Если (ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked())
279     Объявляет — UDMXControlConsoleFaderGroupRow& OwnerRow = FaderGroup->GetOwnerFaderGroupRowChecked();
280     Вызывает OwnerRow.PreEditChange(nullptr)
281     Записывает в FaderGroupToAdd значение OwnerRow.AddFaderGroup(FaderGroup->GetIndex())
282     Вызывает OwnerRow.PostEditChange()
285 Если (FaderGroupToAdd)
287   Объявляет — const int32 RowIndex = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupController);
288   Объявляет — const int32 ColumnIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupController);
291   Вызывает ActiveLayout->PreEditChange(nullptr)
292   Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(FaderGroupToAdd, FaderGroupToAdd->GetFaderGroupName(), RowIndex, ColumnIndex);
293   Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
294   Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(FaderGroupController)
295   Вызывает ActiveLayout->PostEditChange()
296   Если (NewController)
298     Вызывает NewController->Modify()
299     Вызывает NewController->SetIsActive(true)
300     Вызывает NewController->SetIsExpanded(FaderGroupController->IsExpanded())
303   Вызывает FaderGroupController->Modify()
304   Вызывает FaderGroupController->SetIsActive(false)
305   Если (!FaderGroupController->HasFixturePatch())
307     Вызывает FaderGroup->Modify()
308     Вызывает FaderGroup->Destroy()
309     Вызывает FaderGroupController->Destroy()
312   Если (SelectionHandler->IsSelected(FaderGroupController))
314     Объявляет — constexpr bool bNotifySelectionChange = false;
315     Вызывает SelectionHandler->AddToSelection(NewController, bNotifySelectionChange)
316     Вызывает SelectionHandler->RemoveFromSelection(FaderGroupController)
320 Вызывает EditorModel->RequestUpdateEditorModel()
```

<a id="sym-865599"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 323 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxTextCommitted(const FText & NewName,ETextCommit::Type InCommit)
```

AST · строки 323–338

```
325 Если (NewName.IsEmpty())
327   Завершает вызов без значения
330 Если (UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController())
332   Объявляет — const FScopedTransaction RenameFaderGroupTransaction(LOCTEXT("RenameFaderGroupTransaction", "Rename Fader Group"));
334   Объявляет — const FString& NewNameAsString = NewName.ToString();
335   Вызывает FaderGroupController->Modify()
336   Вызывает FaderGroupController->SetUserName(NewNameAsString)
```

<a id="sym-865600"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 340 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerEditorColor() const
```

AST · строки 340–348

```
342 Если (const UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController())
344   Возвращает FaderGroupController->GetEditorColor()
347 Возвращает FLinearColor::White
```

<a id="sym-865601"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerFixturePatchNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 350 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerFixturePatchNameText() const
```

AST · строки 350–371

```
352 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
353 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr;
354 Если (!FaderGroupController)
356   Возвращает LOCTEXT("UndefinedFixturePatchNameText", "Undefined")
359 Если (!FaderGroupController->HasFixturePatch())
361   Возвращает LOCTEXT("UndefinedFixturePatchNameText", "Undefined")
364 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup();
365 Если (!FaderGroup)
367   Возвращает LOCTEXT("UndefinedFixturePatchNameText", "Undefined")
370 Возвращает FText::FromString(FaderGroup->GetFixturePatch()->Name)
```

<a id="sym-865602"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerUserNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 373 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerUserNameText() const
```

AST · строки 373–396

```
375 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
376 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
377 Если (!ActiveLayout)
379   Возвращает LOCTEXT("UndefinedUserNameText", "Undefined")
382 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
383 Если (!FaderGroupController)
385   Возвращает LOCTEXT("UndefinedUserNameText", "Undefined")
388 Если (ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
390   Возвращает LOCTEXT("GroupUserNameText", "Group")
392 Иначе
394   Возвращает FText::FromString(FaderGroupController->GetUserName())
```

<a id="sym-865603"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsUserNameTextBoxReadOnly

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 398 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsUserNameTextBoxReadOnly() const
```

AST · строки 398–403

```
400 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
401 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
402 Возвращает ActiveLayout && ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked()
```

<a id="sym-865604"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetUserNameTextBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 405 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetUserNameTextBoxVisibility() const
```

AST · строки 405–410

```
407 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
408 Объявляет — const bool bIsVisible = FaderGroupControllerModel.IsValid() && !FaderGroupControllerModel->HasSingleFaderGroup();
409 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865605"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetComboBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.cpp, строка 412 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetComboBoxVisibility() const
```

AST · строки 412–417

```
414 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
415 Объявляет — const bool bIsVisible = FaderGroupControllerModel.IsValid() && FaderGroupControllerModel->HasSingleFaderGroup();
416 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865606"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 25 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFaderGroupControllerComboBox)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-865607"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 28 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865608"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 35 · prototype

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865592)

Комментарий исходника

```
Gets reference to the Fader Group Controller
```

<a id="sym-865609"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GenerateFixturePatchesComboBoxWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GenerateFixturePatchesComboBoxWidget(const TSharedPtr<FDMXEntityFixturePatchRef> FixturePatchRef)
```

[Разбор связанной реализации](symbols-0866.md#sym-865593)

Комментарий исходника

```
Generates a widget for each element in the Fixture Patches Combo Box
```

<a id="sym-865610"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 41 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsFixturePatchStillAvailable(const UDMXEntityFixturePatch * InFixturePatch) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865594)

Комментарий исходника

```
True if the given Fixture Patch is not used by any other Fader Group Controller
```

<a id="sym-865611"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::UpdateComboBoxSource

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 44 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::UpdateComboBoxSource()
```

[Разбор связанной реализации](symbols-0866.md#sym-865597)

Комментарий исходника

```
Updates the ComboBoxSource array according to the current DMX Library
```

<a id="sym-865612"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 47 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxSelectionChanged(const TSharedPtr<FDMXEntityFixturePatchRef> FixturePatchRef,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865598)

Комментарий исходника

```
Called when a FixturePatchesComboBox element is selected
```

<a id="sym-865613"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 50 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::OnComboBoxTextCommitted(const FText & NewName,ETextCommit::Type InCommit)
```

[Разбор связанной реализации](symbols-0866.md#sym-865599)

Комментарий исходника

```
Called when the text in the combo box text box is committed
```

<a id="sym-865614"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 53 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerEditorColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865600)

Комментарий исходника

```
Gets the Fader Group Controller's editor color
```

<a id="sym-865615"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerFixturePatchNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 56 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerFixturePatchNameText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865601)

Комментарий исходника

```
Gets the Fader Group Controller's fixture patch name as text, if valid
```

<a id="sym-865616"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerUserNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 59 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetFaderGroupControllerUserNameText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865602)

Комментарий исходника

```
Gets the Fader Group Controller user name as text
```

<a id="sym-865617"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsUserNameTextBoxReadOnly

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 62 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::IsUserNameTextBoxReadOnly() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865603)

Комментарий исходника

```
True if the Fader Group Controller user name text box should be read only
```

<a id="sym-865618"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetUserNameTextBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 65 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetUserNameTextBoxVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865604)

Комментарий исходника

```
Gets the visibility for the Fader Group Controller user name text box
```

<a id="sym-865619"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetComboBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerComboBox.h, строка 68 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerComboBox::GetComboBoxVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865605)

Комментарий исходника

```
Gets the visibility for the combo box image
```

<a id="sym-865620"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 20 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::Construct(const FArguments & InArgs,const TWeakPtr<FDMXControlConsoleFaderGroupControllerModel> & InFaderGroupControllerModel)
```

AST · строки 20–156

```
22 Если (!ensureMsgf(InFaderGroupControllerModel.IsValid(), TEXT("Invalid fader group controller model, cannot create fader group controller panel correctly.")))
24   Завершает вызов без значения
27 Записывает в WeakFaderGroupControllerModel значение InFaderGroupControllerModel
29 Операция — ChildSlot [ SNew(SVerticalBox) // Fader Group Name section + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(2.f, 0.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("FaderGroupName_Label", "Name")) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(0.f, 1.f) .AutoHeight() [ SAssignNew(FaderGroupControllerNameTextBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &SDMXControlConsoleEditorFaderGroupControllerPanel::OnFaderGroupControllerNameCommitted) .Text(this, &SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerNameText) .MinDesiredWidth(40.f) ] ] // Fader Group Fixture ID section + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f, 10.f, 0.f, 0.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("FaderGroupFID_Label", "FID")) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(0.f, 1.f) .AutoHeight() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .IsReadOnly(true) .BackgroundColor(FLinearColor(.06f, .06f, .06f, .2f)) .Justification(ETextJustify::Center) .Text(this, &SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerFIDText) .MinDesiredWidth(40.f) ] ] // Universe ID section + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f, 10.f, 0.f, 0.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("FaderGroupUniverse_Label", "Uni")) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(0.f, 1.f) .AutoHeight() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .IsReadOnly(true) .BackgroundColor(FLinearColor(.06f, .06f, .06f, .2f)) .Justification(ETextJustify::Center) .Text(this, &SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerUniverseText) .MinDesiredWidth(40.f) ] ] // Fader Group Address Range section + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f, 10.f, 0.f, 0.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("FaderGroupAddress_Label", "Addr")) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(0.f, 1.f) .AutoHeight() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .IsReadOnly(true) .BackgroundColor(FLinearColor(.06f, .06f, .06f, .2f)) .Justification(ETextJustify::Center) .Text(this, &SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerAddressText) .MinDesiredWidth(40.f) ] ] ]
```

<a id="sym-865621"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 158 · function

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::GetFaderGroupController() const
```

AST · строки 158–162

```
160 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
161 Возвращает FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr
```

<a id="sym-865622"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 164 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerNameText() const
```

AST · строки 164–168

```
166 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
167 Возвращает IsValid(FaderGroupController) ? FText::FromString(FaderGroupController->GetUserName()) : FText::GetEmpty()
```

<a id="sym-865623"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerFIDText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 170 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerFIDText() const
```

AST · строки 170–189

```
172 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
173 Если (!FaderGroupControllerModel.IsValid())
175   Возвращает LOCTEXT("FIDNone", "None")
178 Если (!FaderGroupControllerModel->HasSingleFaderGroup())
180   Возвращает LOCTEXT("FIDMany", "Many")
183 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup();
184 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup ? FaderGroup->GetFixturePatch() : nullptr;
186 Возвращает FixturePatch ? FText::FromString(FString::FromInt(FixturePatch->GetFixtureID())) : LOCTEXT("FIDNone", "None")
```

<a id="sym-865624"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerUniverseText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 191 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerUniverseText() const
```

AST · строки 191–230

```
193 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
194 Если (!FaderGroupControllerModel.IsValid())
196   Возвращает LOCTEXT("UniverseIDNone", "None")
199 Если (!FaderGroupControllerModel->HasSingleFaderGroup())
201   Возвращает LOCTEXT("UniverseIDMany", "Many")
204 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup();
205 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup ? FaderGroup->GetFixturePatch() : nullptr;
206 Если (FixturePatch)
208   Объявляет — const int32 UniverseID = FixturePatch->GetUniverseID();
209   Возвращает FText::FromString(FString::FromInt(UniverseID))
211 Иначе
211   Если (FaderGroup && !FaderGroup->GetElements().IsEmpty())
213     Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> SortedElements = FaderGroup->GetElements(true);
215     Объявляет — const int32 StartingUniverse = SortedElements[0]->GetUniverseID();
216     Объявляет — const int32 EndingUniverse = SortedElements.Last()->GetUniverseID();
217     Объявляет — const FString StartingUniverseString = FString::FromInt(StartingUniverse);
218     Объявляет — const FString EndingUniverseString = FString::FromInt(EndingUniverse);
219     Если (StartingUniverse == EndingUniverse)
221       Возвращает FText::FromString(StartingUniverseString)
223     Иначе
225       Возвращает LOCTEXT("UniverseIDMany", "Many")
229 Возвращает LOCTEXT("UniverseIDNone", "None")
```

<a id="sym-865625"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerAddressText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 232 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerAddressText() const
```

AST · строки 232–270

```
234 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
235 Если (!FaderGroupControllerModel.IsValid())
237   Возвращает LOCTEXT("AddressNone", "None")
240 Если (!FaderGroupControllerModel->HasSingleFaderGroup())
242   Возвращает LOCTEXT("AddressMany", "Many")
245 Объявляет — int32 StartingAddress = -1;
246 Объявляет — int32 EndingAddress = -1;
248 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup();
249 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup ? FaderGroup->GetFixturePatch() : nullptr;
250 Если (FixturePatch)
252   Записывает в StartingAddress значение FixturePatch->GetStartingChannel()
253   Записывает в EndingAddress значение FixturePatch->GetEndingChannel()
255 Иначе
255   Если (FaderGroup && !FaderGroup->GetElements().IsEmpty())
257     Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> SortedElements = FaderGroup->GetElements(true);
258     Записывает в StartingAddress значение SortedElements[0]->GetStartingAddress()
259     Записывает в EndingAddress значение SortedElements.Last()->GetEndingAddress()
262 Объявляет — const FString StartingAddressString = StartingAddress >= 0 ? FString::FromInt(StartingAddress) : FString();
263 Объявляет — const FString EndingAddressString = EndingAddress >= 0 ? FString::FromInt(EndingAddress) : FString();
264 Если (!StartingAddressString.IsEmpty() && !EndingAddressString.IsEmpty())
266   Возвращает FText::FromString(FString::Format(TEXT("{0}-{1}"), { StartingAddressString, EndingAddressString }))
269 Возвращает LOCTEXT("AddressNone", "None")
```

<a id="sym-865626"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnFaderGroupControllerNameCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.cpp, строка 272 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnFaderGroupControllerNameCommitted(const FText & NewName,ETextCommit::Type InCommit)
```

AST · строки 272–284

```
274 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
275 Если (FaderGroupController && FaderGroupControllerNameTextBox.IsValid())
277   Объявляет — const FScopedTransaction FaderGroupControllerNameTransaction(LOCTEXT("FaderGroupControllerNameTransaction", "Edit Fader Group Name"));
278   Вызывает FaderGroupController->PreEditChange(UDMXControlConsoleFaderGroupController::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroupController::GetUserNamePropertyName()))
279   Вызывает FaderGroupController->SetUserName(NewName.ToString())
280   Вызывает FaderGroupController->PostEditChange()
282   Вызывает FaderGroupControllerNameTextBox->SetText(FText::FromString(FaderGroupController->GetUserName()))
```

<a id="sym-865627"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 20 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFaderGroupControllerPanel)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-865628"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 23 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865629"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 30 · prototype

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::GetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865621)

Комментарий исходника

```
Gets reference to the Fader Group Controller
```

<a id="sym-865630"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerNameText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 33 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerNameText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865622)

Комментарий исходника

```
Gets current FaderGroupControllerName
```

<a id="sym-865631"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerFIDText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 36 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerFIDText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865623)

Комментарий исходника

```
Gets current FID as text, if valid
```

<a id="sym-865632"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerUniverseText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 39 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerUniverseText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865624)

Комментарий исходника

```
Gets current Universe ID range as text
```

<a id="sym-865633"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerAddressText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 42 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnGetFaderGroupControllerAddressText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865625)

Комментарий исходника

```
Gets current Address range as text
```

<a id="sym-865634"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnFaderGroupControllerNameCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerPanel.h, строка 45 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerPanel::OnFaderGroupControllerNameCommitted(const FText & NewName,ETextCommit::Type InCommit)
```

[Разбор связанной реализации](symbols-0866.md#sym-865626)

Комментарий исходника

```
Called when the Fader Group Controller name changes
```

<a id="sym-865635"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.cpp, строка 17 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::Construct(const FArguments & InArgs,const TWeakPtr<FDMXControlConsoleFaderGroupControllerModel> & InFaderGroupControllerModel)
```

AST · строки 17–105

```
19 Если (!ensureMsgf(InFaderGroupControllerModel.IsValid(), TEXT("Invalid fader group controller model, cannot create fader group controller tag correctly.")))
21   Завершает вызов без значения
24 Записывает в WeakFaderGroupControllerModel значение InFaderGroupControllerModel
26 Объявляет — constexpr float SlotWidth = 8.f;
27 Объявляет — constexpr float SingleSlotHeight = 24.f;
28 Объявляет — constexpr float OddSlotHeight = 6.f;
29 Объявляет — constexpr float EvenSlotHeight = 3.f;
31 Объявляет — const TSharedRef<SWidget> OddTagSlotImage = SNew(SImage) .Image(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.FaderGroupTag")) .ColorAndOpacity(this, &SDMXControlConsoleEditorFaderGroupControllerTag::GetFaderGroupControllerEditorColor);
36 Объявляет — const TSharedRef<SWidget> EvenTagSlotImage = SNew(SImage) .Image(FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.DefaultBrush"));
40 Объявляет — const auto CreateTagSlotLambda = [](float Width, float Height, TSharedRef<SWidget> SlotImage) { return SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinDesiredWidth(Width) .MinDesiredHeight(Height) [ SlotImage ]; };
53 Операция — ChildSlot [ SNew(SHorizontalBox) // Single Tag Slot + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerTag::GetSingleSlotTagVisibility)) + SVerticalBox::Slot() .AutoHeight() [ CreateTagSlotLambda(SlotWidth, SingleSlotHeight, OddTagSlotImage) ] ] // Multiple Tag Slot + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerTag::GetMultiSlotTagVisibility)) + SVerticalBox::Slot() .AutoHeight() [ CreateTagSlotLambda(SlotWidth, OddSlotHeight, OddTagSlotImage) ] + SVerticalBox::Slot() .AutoHeight() [ CreateTagSlotLambda(SlotWidth, EvenSlotHeight, EvenTagSlotImage) ] + SVerticalBox::Slot() .AutoHeight() [ CreateTagSlotLambda(SlotWidth, OddSlotHeight, OddTagSlotImage) ] + SVerticalBox::Slot() .AutoHeight() [ CreateTagSlotLambda(SlotWidth, EvenSlotHeight, EvenTagSlotImage) ] + SVerticalBox::Slot() .AutoHeight() [ CreateTagSlotLambda(SlotWidth, OddSlotHeight, OddTagSlotImage) ] ] ]
```

<a id="sym-865636"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::Construct::__anon6a1fe3710102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.cpp, строка 41 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::Construct::__anon6a1fe3710102(float Width, float Height, TSharedRef<SWidget> SlotImage)
```

Лямбда AST · строки 41–51

```
40 Захват лямбды — []
42 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinDesiredWidth(Width) .MinDesiredHeight(Height) [ SlotImage ]
```

<a id="sym-865637"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetFaderGroupControllerEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.cpp, строка 107 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetFaderGroupControllerEditorColor() const
```

AST · строки 107–117

```
109 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
110 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr;
111 Если (FaderGroupController)
113   Возвращает FaderGroupController->GetEditorColor()
116 Возвращает FLinearColor::White
```

<a id="sym-865638"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetSingleSlotTagVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.cpp, строка 119 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetSingleSlotTagVisibility() const
```

AST · строки 119–124

```
121 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
122 Объявляет — const bool bIsVisible = FaderGroupControllerModel.IsValid() && FaderGroupControllerModel->HasSingleFaderGroup();
123 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865639"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetMultiSlotTagVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.cpp, строка 126 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetMultiSlotTagVisibility() const
```

AST · строки 126–131

```
128 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
129 Объявляет — const bool bIsVisible = FaderGroupControllerModel.IsValid() && !FaderGroupControllerModel->HasSingleFaderGroup();
130 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865640"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.h, строка 19 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFaderGroupControllerTag)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-865641"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.h, строка 22 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865642"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetFaderGroupControllerEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.h, строка 29 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetFaderGroupControllerEditorColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865637)

Комментарий исходника

```
Gets the fader group controller's editor color
```

<a id="sym-865643"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetSingleSlotTagVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.h, строка 32 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetSingleSlotTagVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865638)

Комментарий исходника

```
Gets the visibility state for the single slot tag
```

<a id="sym-865644"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetMultiSlotTagVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerTag.h, строка 35 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerTag::GetMultiSlotTagVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865639)

Комментарий исходника

```
Gets the visibility state for the multiple slot tag
```

<a id="sym-865645"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 41 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::Construct(const FArguments & InArgs,const TWeakPtr<FDMXControlConsoleFaderGroupControllerModel> & InFaderGroupControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 41–161

```
43 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, cannot create fader group controller toolbar correctly.")))
45   Завершает вызов без значения
48 Если (!ensureMsgf(InFaderGroupControllerModel.IsValid(), TEXT("Invalid fader group controller model, cannot create fader group controller toolbar correctly.")))
50   Завершает вызов без значения
53 Записывает в EditorModel значение InEditorModel
54 Записывает в WeakFaderGroupControllerModel значение InFaderGroupControllerModel
56 Записывает в IsExpandedViewModeEnabledDelegate значение InArgs._IsExpandedViewModeEnabled
58 Операция — ChildSlot [ SNew(SHorizontalBox) // Fader Group tag section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f, 4.f, 0.f) .AutoWidth() [ SNew(SDMXControlConsoleEditorFaderGroupControllerTag, WeakFaderGroupControllerModel.Pin()) ] // Fixture Patch ComboBox section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .MaxWidth(120.f) .Padding(4.f, 8.f) .AutoWidth() [ SAssignNew(ControllerComboBox, SDMXControlConsoleEditorFaderGroupControllerComboBox, WeakFaderGroupControllerModel.Pin(), EditorModel.Get()) ] // Expand Arrow button section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .MaxWidth(20.f) .AutoWidth() [ SAssignNew(ExpandArrowButton, SDMXControlConsoleEditorExpandArrowButton) .OnExpandClicked(InArgs._OnExpanded) .ToolTipText(LOCTEXT("FaderGroupExpandArrowButton_Tooltip", "Switch between Collapsed/Expanded view mode")) ] // Info Combo button section + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 8.f, 0.f, 8.f) [ SNew(SComboButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ContentPadding(2.f) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateFaderGroupControllerInfoMenuWidget) .ToolTipText(LOCTEXT("InfoButtonToolTipText", "Info")) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandedViewModeVisibility)) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Info")) ] ] //Searchbox section + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .MaxWidth(250.f) .Padding(4.f, 8.f) [ SNew(SBox) .VAlign(VAlign_Center) .WidthOverride(150.f) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::GetSearchBoxVisibility)) [ SAssignNew(ToolbarSearchBox, SFilterSearchBox) .DelayChangeNotificationsWhileTyping(true) .ShowSearchHistory(true) .OnTextChanged(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSearchTextChanged) .HintText(LOCTEXT("SearchBarHintText", "Search")) .ToolTipText(LOCTEXT("SearchBarTooltip", "Searches for Fader Name, Attributes, Fixture ID, Universe or Patch. Examples:\n\n* FaderName\n* Dimmer\n* Pan, Tilt\n* 1\n* 1.\n* 1.1\n* Universe 1\n* Uni 1-3\n* Uni 1, 3\n* Uni 1, 4-5'.")) ] ] //Settings section + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(4.f, 8.f) [ SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget) .HasDownArrow(true) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandedViewModeVisibility)) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ]
160 Вызывает RestoreFaderGroupControllerFilter()
```

<a id="sym-865646"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 163 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget()
```

AST · строки 163–310

```
165 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = true;
166 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
168 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("FaderGroupViewOptionsCategory", "Options"))
170 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("InfoLabel", "Info"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Info"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGetInfoPanel) ), NAME_None, EUserInterfaceActionType::Button )
183 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SelectAllLabel", "Select All"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSelectAllElementControllers) ), NAME_None, EUserInterfaceActionType::Button )
196 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("DuplicateLabel", "Duplicate"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnDuplicateFaderGroupController), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanDuplicateFaderGroupController), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanDuplicateFaderGroupController) ), NAME_None, EUserInterfaceActionType::Button )
212 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("RemoveLabel", "Remove"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnRemoveFaderGroupController), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanRemoveFaderGroupController) ), NAME_None, EUserInterfaceActionType::Button )
226 Вызывает MenuBuilder.EndSection()
228 Вызывает MenuBuilder.BeginSection("Controls", LOCTEXT("FaderGroupViewControlsCategory", "Controls"))
230 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("GroupLabel", "Group"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Group"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers) ), NAME_None, EUserInterfaceActionType::Button )
246 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("UngroupLabel", "Ungroup"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Ungroup"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnUngroupFaderGroupControllers), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers) ), NAME_None, EUserInterfaceActionType::Button )
262 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ResetToDefaultLabel", "Reset To Default"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.ResetToDefault"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnResetFaderGroupController) ), NAME_None, EUserInterfaceActionType::Button )
275 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("LockLabel", "Lock"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Lock"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnLockFaderGroupController, true), FCanExecuteAction::CreateLambda([this]() { return GetFaderGroupController() && !GetFaderGroupController()->IsLocked(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return GetFaderGroupController() && !GetFaderGroupController()->IsLocked(); }) ), NAME_None, EUserInterfaceActionType::Button )
291 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("UnlockLabel", "Unlock"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlock"), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFaderGroupControllerToolbar::OnLockFaderGroupController, false), FCanExecuteAction::CreateLambda([this]() { return GetFaderGroupController() && GetFaderGroupController()->IsLocked(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return GetFaderGroupController() && GetFaderGroupController()->IsLocked(); }) ), NAME_None, EUserInterfaceActionType::Button )
307 Вызывает MenuBuilder.EndSection()
309 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-865647"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 283 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880102()
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Возвращает GetFaderGroupController() && !GetFaderGroupController()->IsLocked()
```

<a id="sym-865648"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 285 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880202()
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [this]
285 Возвращает GetFaderGroupController() && !GetFaderGroupController()->IsLocked()
```

<a id="sym-865649"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 299 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880302()
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [this]
299 Возвращает GetFaderGroupController() && GetFaderGroupController()->IsLocked()
```

<a id="sym-865650"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 301 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget::__anon1a06ba880402()
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает GetFaderGroupController() && GetFaderGroupController()->IsLocked()
```

<a id="sym-865651"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 312 · function

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetFaderGroupController() const
```

AST · строки 312–316

```
314 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
315 Возвращает FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr
```

<a id="sym-865652"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateFaderGroupControllerInfoMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 318 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateFaderGroupControllerInfoMenuWidget()
```

AST · строки 318–344

```
320 Если (WeakFaderGroupControllerModel.IsValid())
322   Объявляет — constexpr bool bShouldCloseWindowAfterClosing = false;
323   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
325   Вызывает MenuBuilder.BeginSection("Info", LOCTEXT("FaderGroupInfoMenuCategory", "Info"))
327   Объявляет — const TSharedRef<SWidget> FaderGroupInfoPanel = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.f) .MaxWidth(116.f) [ SNew(SDMXControlConsoleEditorFaderGroupControllerPanel, WeakFaderGroupControllerModel.Pin()) ];
336   Вызывает MenuBuilder.AddWidget(FaderGroupInfoPanel, FText::GetEmpty())
338   Вызывает MenuBuilder.EndSection()
340   Возвращает MenuBuilder.MakeWidget()
343 Возвращает SNullWidget::NullWidget
```

<a id="sym-865653"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::RestoreFaderGroupControllerFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 346 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::RestoreFaderGroupControllerFilter()
```

AST · строки 346–360

```
348 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
349 Если (!FaderGroupControllerModel.IsValid())
351   Завершает вызов без значения
354 Если (const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel->GetFirstAvailableFaderGroup())
356   Объявляет — const FString& FilterString = FaderGroup->FilterString;
357   Объявляет — const FText FilterText = FText::FromString(FilterString);
358   Вызывает ToolbarSearchBox->SetText(FilterText)
```

<a id="sym-865654"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 362 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 362–414

```
364 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
365 Объявляет — const UDMXControlConsoleEditorData* EditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
366 Если (!FaderGroupControllerModel.IsValid() || !EditorData)
368   Завершает вызов без значения
371 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel->GetFaderGroupController();
372 Если (!FaderGroupController)
374   Завершает вызов без значения
377 Объявляет — const TSharedRef<FDMXControlConsoleGlobalFilterModel> GlobalFilterModel = EditorModel->GetGlobalFilterModel();
378 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
379 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
381   Если (FaderGroup.IsValid())
383     Вызывает GlobalFilterModel->SetFaderGroupFilter(FaderGroup.Get(), SearchText.ToString())
387 Если (!SearchText.IsEmpty() && EditorData->GetAutoSelectFilteredElements())
389   Объявляет — TArray<UObject*> ElementControllersToSelect;
390   Объявляет — TArray<UObject*> ElementControllersToUnselect;
391   Объявляет — const TArray<UDMXControlConsoleElementController*> AllElementControllers = FaderGroupController->GetAllElementControllers();
392   Перебор — for (UDMXControlConsoleElementController* ElementController : AllElementControllers)
394     Если (!ElementController)
396       Переходит к следующей итерации — continue;
399     Если (ElementController->IsMatchingFilter())
401       Вызывает ElementControllersToSelect.Add(ElementController)
403     Иначе
405       Вызывает ElementControllersToUnselect.Add(ElementController)
409   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
410   Объявляет — constexpr bool bNotifySelection = false;
411   Вызывает SelectionHandler->AddToSelection(ElementControllersToSelect, bNotifySelection)
412   Вызывает SelectionHandler->RemoveFromSelection(ElementControllersToUnselect)
```

<a id="sym-865655"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGetInfoPanel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 416 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGetInfoPanel()
```

AST · строки 416–424

```
418 Объявляет — FWidgetPath WidgetPath;
419 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked(AsShared(), WidgetPath)
421 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, GenerateFaderGroupControllerInfoMenuWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-865656"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSelectAllElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 426 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSelectAllElementControllers() const
```

AST · строки 426–435

```
428 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
429 Если (EditorModel.IsValid() && FaderGroupController)
431   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
432   Объявляет — constexpr bool bNotifySelectionChange = true;
433   Вызывает SelectionHandler->AddAllElementControllersFromFaderGroupControllerToSelection(FaderGroupController, bNotifySelectionChange)
```

<a id="sym-865657"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnDuplicateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 437 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnDuplicateFaderGroupController() const
```

AST · строки 437–488

```
439 Если (!EditorModel.IsValid())
441   Завершает вызов без значения
444 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
445 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
446 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
447 Если (!ActiveLayout || !FaderGroupController || !ActiveLayout->ContainsFaderGroupController(FaderGroupController))
449   Завершает вызов без значения
452 Объявляет — const FScopedTransaction DuplicateFaderGroupControllerOptionTransaction(LOCTEXT("DuplicateFaderGroupControllerOptionTransaction", "Fader Group duplicated"));
453 Объявляет — TArray<UDMXControlConsoleFaderGroup*> DuplicatedFaderGroups;
454 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
455 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
457   Если (FaderGroup.IsValid())
459     Вызывает FaderGroup->PreEditChange(nullptr)
460     Объявляет — UDMXControlConsoleFaderGroup* DuplicatedFaderGroup = FaderGroup->Duplicate();
461     Вызывает FaderGroup->PostEditChange()
463     Вызывает DuplicatedFaderGroups.Add(DuplicatedFaderGroup)
467 Если (DuplicatedFaderGroups.IsEmpty())
469   Завершает вызов без значения
472 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow& OwnerLayoutRow = FaderGroupController->GetOwnerLayoutRowChecked();
473 Объявляет — const int32 Index = OwnerLayoutRow.GetIndex(FaderGroupController);
474 Объявляет — const FString DuplicatedUserName = FaderGroupController->GetUserName() + TEXT("_Duplicated");
476 Вызывает OwnerLayoutRow.PreEditChange(nullptr)
477 Объявляет — UDMXControlConsoleFaderGroupController* DuplicatedController = OwnerLayoutRow.CreateFaderGroupController(DuplicatedFaderGroups, DuplicatedUserName, Index + 1);
478 Вызывает OwnerLayoutRow.PostEditChange()
479 Если (DuplicatedController)
481   Вызывает DuplicatedController->Modify()
482   Вызывает DuplicatedController->SetIsActive(true)
484   Вызывает ActiveLayout->PreEditChange(nullptr)
485   Вызывает ActiveLayout->AddToActiveFaderGroupControllers(FaderGroupController)
486   Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865658"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanDuplicateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 490 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanDuplicateFaderGroupController() const
```

AST · строки 490–494

```
492 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
493 Возвращает FaderGroupController && !FaderGroupController->HasFixturePatch()
```

<a id="sym-865659"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnRemoveFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 496 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnRemoveFaderGroupController() const
```

AST · строки 496–535

```
498 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
499 Если (!EditorModel.IsValid() || !FaderGroupController)
501   Завершает вызов без значения
504 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
505 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
506 Если (!ControlConsoleLayouts || !ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
508   Завершает вызов без значения
511 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
512 Вызывает SelectionHandler->RemoveFromSelection(FaderGroupController)
514 Объявляет — const FScopedTransaction RemoveFaderGroupControllerOptionTransaction(LOCTEXT("RemoveFaderGroupControllerOptionTransaction", "Remove Fader Group"));
517 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
518 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
520   Если (FaderGroup.IsValid() && !FaderGroup->HasFixturePatch())
522     Вызывает FaderGroup->Modify()
523     Вызывает FaderGroup->Destroy()
527 Вызывает FaderGroupController->PreEditChange(nullptr)
528 Вызывает FaderGroupController->Destroy()
529 Вызывает FaderGroupController->PostEditChange()
531 Вызывает ActiveLayout->PreEditChange(nullptr)
532 Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(FaderGroupController)
533 Вызывает ActiveLayout->ClearEmptyLayoutRows()
534 Вызывает ActiveLayout->PostEditChange()
```

<a id="sym-865660"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanRemoveFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 537 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanRemoveFaderGroupController() const
```

AST · строки 537–553

```
539 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
540 Если (!EditorModel.IsValid() || !FaderGroupController)
542   Возвращает false
545 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
546 Если (!ControlConsoleLayouts)
548   Возвращает false
551 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
552 Возвращает IsValid(ActiveLayout) && ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked()
```

<a id="sym-865661"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 555 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers() const
```

AST · строки 555–629

```
557 Если (!EditorModel.IsValid())
559   Завершает вызов без значения
562 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
563 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
564 Если (!ActiveLayout)
566   Завершает вызов без значения
569 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
570 Объявляет — UDMXControlConsoleFaderGroupController* FirstSelectedFaderGroupController = SelectionHandler->GetFirstSelectedFaderGroupController();
571 Если (!FirstSelectedFaderGroupController)
573   Завершает вызов без значения
576 Объявляет — const FScopedTransaction GroupFaderGroupControllersOptionTransaction(LOCTEXT("GroupFaderGroupControllersOptionTransaction", "Group Fader Groups"));
578 Объявляет — TArray<UObject*> FaderGroupControllersToUnselect;
579 Объявляет — TArray<UDMXControlConsoleFaderGroup*> FaderGroupsToGroup;
580 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllers = SelectionHandler->GetSelectedFaderGroupControllers();
581 Перебор — for (const TWeakObjectPtr<UObject> SelectFaderGroupControllerObject : SelectedFaderGroupControllers)
583   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectFaderGroupControllerObject);
584   Если (!SelectedFaderGroupController || SelectedFaderGroupController == FirstSelectedFaderGroupController)
586     Переходит к следующей итерации — continue;
590   Если (SelectedFaderGroupController->HasFixturePatch())
592     Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = SelectedFaderGroupController->GetFaderGroups();
593     Объявляет — TArray<UDMXControlConsoleFaderGroup*> Result;
594     Вызывает Algo::TransformIf(FaderGroups, Result, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid(); }, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.Get(); })
604     Вызывает FaderGroupsToGroup.Append(Result)
605     Вызывает FaderGroupControllersToUnselect.Add(SelectedFaderGroupController)
607     Вызывает ActiveLayout->PreEditChange(nullptr)
608     Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(SelectedFaderGroupController)
609     Вызывает ActiveLayout->PostEditChange()
611     Вызывает SelectedFaderGroupController->PreEditChange(nullptr)
612     Вызывает SelectedFaderGroupController->Destroy()
613     Вызывает SelectedFaderGroupController->PostEditChange()
618 Вызывает FirstSelectedFaderGroupController->PreEditChange(nullptr)
620 Вызывает FirstSelectedFaderGroupController->Possess(FaderGroupsToGroup)
621 Объявляет — const FString UserName = FirstSelectedFaderGroupController->GenerateUserNameByFaderGroupsNames();
622 Вызывает FirstSelectedFaderGroupController->SetUserName(UserName)
623 Вызывает FirstSelectedFaderGroupController->Group()
625 Вызывает FirstSelectedFaderGroupController->PostEditChange()
627 Вызывает SelectionHandler->RemoveFromSelection(FaderGroupControllersToUnselect)
628 Вызывает EditorModel->RequestUpdateEditorModel()
```

<a id="sym-865662"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers::__anon1a06ba880502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 596 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers::__anon1a06ba880502(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — []
597 Возвращает FaderGroup.IsValid()
```

<a id="sym-865663"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers::__anon1a06ba880602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 600 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers::__anon1a06ba880602(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — []
601 Возвращает FaderGroup.Get()
```

<a id="sym-865664"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnUngroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 631 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnUngroupFaderGroupControllers() const
```

AST · строки 631–707

```
633 Если (!EditorModel.IsValid())
635   Завершает вызов без значения
638 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
639 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
640 Если (!ActiveLayout)
642   Завершает вызов без значения
645 Объявляет — const FScopedTransaction UngroupFaderGroupControllersOptionTransaction(LOCTEXT("UngroupFaderGroupControllersOptionTransaction", "Ungroup Fader Groups"));
647 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
648 Объявляет — TArray<UObject*> FaderGroupControllersToSelect;
649 Объявляет — TArray<UObject*> FaderGroupControllersToUnselect;
650 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedFaderGroupControllers = SelectionHandler->GetSelectedFaderGroupControllers();
652 Объявляет — const float NumSteps = SelectedFaderGroupControllers.Num();
653 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnUngroupControllersSlowTask", "Updating Control Console..."));
654 Вызывает Task.MakeDialogDelayed(.5f)
656 Перебор — for (const TWeakObjectPtr<UObject> SelectFaderGroupControllerObject : SelectedFaderGroupControllers)
658   Вызывает Task.EnterProgressFrame()
660   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectFaderGroupControllerObject);
661   Если (!SelectedFaderGroupController || SelectedFaderGroupController->GetFaderGroups().Num() <= 1)
663     Переходит к следующей итерации — continue;
667   Объявляет — UDMXControlConsoleEditorGlobalLayoutRow& OwnerLayoutRow = SelectedFaderGroupController->GetOwnerLayoutRowChecked();
668   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FaderGroups = SelectedFaderGroupController->GetFaderGroups();
669   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
671     Если (!FaderGroup.IsValid())
673       Переходит к следующей итерации — continue;
676     Вызывает SelectedFaderGroupController->PreEditChange(nullptr)
677     Вызывает SelectedFaderGroupController->UnPossess(FaderGroup.Get())
679     Объявляет — int32 ColumIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(SelectedFaderGroupController);
680     Вызывает OwnerLayoutRow.PreEditChange(nullptr)
681     Объявляет — UDMXControlConsoleFaderGroupController* NewController = OwnerLayoutRow.CreateFaderGroupController(FaderGroup.Get(), FaderGroup->GetFaderGroupName(), ColumIndex);
682     Вызывает OwnerLayoutRow.PostEditChange()
683     Если (NewController)
685       Операция — ColumIndex++
686       Вызывает NewController->Modify()
687       Вызывает NewController->SetIsExpanded(SelectedFaderGroupController->IsExpanded())
688       Вызывает NewController->SetIsActive(true)
690       Вызывает ActiveLayout->PreEditChange(nullptr)
691       Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
692       Вызывает ActiveLayout->PostEditChange()
694       Вызывает FaderGroupControllersToSelect.Add(NewController)
698   Вызывает SelectedFaderGroupController->Destroy()
699   Вызывает SelectedFaderGroupController->PostEditChange()
701   Вызывает FaderGroupControllersToUnselect.Add(SelectedFaderGroupController)
704 Объявляет — constexpr bool bNotifySelectionChange = false;
705 Вызывает SelectionHandler->RemoveFromSelection(FaderGroupControllersToUnselect, bNotifySelectionChange)
706 Вызывает SelectionHandler->AddToSelection(FaderGroupControllersToSelect)
```

<a id="sym-865665"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 709 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers() const
```

AST · строки 709–739

```
711 Если (!EditorModel.IsValid())
713   Возвращает false
716 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
717 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
718 Если (!ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
720   Возвращает false
723 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
724 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedFaderGroupControllers = SelectionHandler->GetSelectedFaderGroupControllers();
725 Если (SelectedFaderGroupControllers.Num() <= 1)
727   Возвращает false
731 Объявляет — const bool bAreAllControllersPatched = Algo::AllOf(SelectedFaderGroupControllers, [](const TWeakObjectPtr<UObject>& FaderGroupControllerObject) { const UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObject); return FaderGroupController && FaderGroupController->HasFixturePatch(); });
738 Возвращает bAreAllControllersPatched
```

<a id="sym-865666"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers::__anon1a06ba880702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 733 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers::__anon1a06ba880702(const TWeakObjectPtr<UObject>& FaderGroupControllerObject)
```

Лямбда AST · строки 733–736

```
732 Захват лямбды — []
734 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObject);
735 Возвращает FaderGroupController && FaderGroupController->HasFixturePatch()
```

<a id="sym-865667"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 741 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers() const
```

AST · строки 741–766

```
743 Если (!EditorModel.IsValid())
745   Возвращает false
748 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
749 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
750 Если (!ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
752   Возвращает false
756 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
757 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedFaderGroupControllers = SelectionHandler->GetSelectedFaderGroupControllers();
758 Объявляет — const bool bHasAnySelectedControllerMultipleFaderGroups = Algo::AnyOf(SelectedFaderGroupControllers, [](const TWeakObjectPtr<UObject>& FaderGroupControllerObject) { const UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObject); return FaderGroupController && FaderGroupController->GetFaderGroups().Num() > 1; });
765 Возвращает bHasAnySelectedControllerMultipleFaderGroups
```

<a id="sym-865668"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers::__anon1a06ba880802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 760 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers::__anon1a06ba880802(const TWeakObjectPtr<UObject>& FaderGroupControllerObject)
```

Лямбда AST · строки 760–763

```
759 Захват лямбды — []
761 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObject);
762 Возвращает FaderGroupController && FaderGroupController->GetFaderGroups().Num() > 1
```

<a id="sym-865669"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnResetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 768 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnResetFaderGroupController() const
```

AST · строки 768–798

```
770 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = GetFaderGroupController();
771 Если (!FaderGroupController)
773   Завершает вызов без значения
776 Объявляет — const FScopedTransaction ResetFaderGroupControllerOptionTransaction(LOCTEXT("ResetFaderGroupControllerOptionTransaction", "Fader Group reset to default"));
777 Объявляет — const TArray<UDMXControlConsoleElementController*>& ElementControllers = FaderGroupController->GetElementControllers();
778 Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
780   Если (!ElementController)
782     Переходит к следующей итерации — continue;
786   Перебор — for (UDMXControlConsoleFaderBase* Fader : ElementController->GetFaders())
788     Если (Fader)
790       Вызывает Fader->Modify()
794   Вызывает ElementController->PreEditChange(nullptr)
795   Вызывает ElementController->ResetToDefault()
796   Вызывает ElementController->PostEditChange()
```

<a id="sym-865670"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnLockFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 800 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnLockFaderGroupController(bool bLock) const
```

AST · строки 800–813

```
802 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
803 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFaderGroupController() : nullptr;
804 Если (!FaderGroupController)
806   Завершает вызов без значения
809 Объявляет — const FScopedTransaction LockFaderGroupControllerOptionTransaction(LOCTEXT("LockFaderGroupControllerOptionTransaction", "Edit Fader Group lock state"));
810 Вызывает FaderGroupController->PreEditChange(UDMXControlConsoleFaderGroupController::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroupController::GetIsLockedPropertyName()))
811 Вызывает FaderGroupController->SetLocked(bLock)
812 Вызывает FaderGroupController->PostEditChange()
```

<a id="sym-865671"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandedViewModeVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 815 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandedViewModeVisibility() const
```

AST · строки 815–822

```
817 Объявляет — const bool bIsVisible = IsExpandedViewModeEnabledDelegate.IsBound() && IsExpandedViewModeEnabledDelegate.Execute();
821 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865672"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetSearchBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.cpp, строка 824 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetSearchBoxVisibility() const
```

AST · строки 824–847

```
827 Если (!IsExpandedViewModeEnabledDelegate.IsBound() || !IsExpandedViewModeEnabledDelegate.Execute())
829   Возвращает EVisibility::Collapsed
833 Объявляет — const TSharedPtr<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = WeakFaderGroupControllerModel.Pin();
834 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupControllerModel.IsValid() ? FaderGroupControllerModel->GetFirstAvailableFaderGroup() : nullptr;
835 Если (FaderGroup && !FaderGroup->FilterString.IsEmpty())
837   Возвращает EVisibility::Visible
841 Объявляет — constexpr int32 ElementControllersNumLimit = 3;
842 Объявляет — const bool bIsVisible = FaderGroupControllerModel.IsValid() && FaderGroupControllerModel->GetMatchingFilterElementControllersOnly().Num() > ElementControllersNumLimit;
846 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865673"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 23 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::DECLARE_DELEGATE_RetVal(bool,FDMXFaderGroupControllerToolbarRetValDelegate)
```

Границы Ctags · строки 23–26

```
26 Пустое тело функции.
```

<a id="sym-865674"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 28 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::SLATE_EVENT(FDMXControleConsolEditorExpandArrowButtonDelegate,OnExpanded)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Executed when the Fader Group Controller View is expanded
```

<a id="sym-865675"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateSettingsMenuWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865646)

Комментарий исходника

```
Generates the Fader Group Controller settings menu widget content
```

<a id="sym-865676"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandArrowButton

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 42 · function

```
TSharedPtr<SDMXControlConsoleEditorExpandArrowButton> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandArrowButton() const
```

AST · строки 42–42

```
42 Возвращает ExpandArrowButton
```

<a id="sym-865677"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 46 · prototype

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865651)

Комментарий исходника

```
Gets reference to the Fader Group Controller
```

<a id="sym-865678"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateFaderGroupControllerInfoMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GenerateFaderGroupControllerInfoMenuWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865652)

Комментарий исходника

```
Generates a menu widget for the Fader Group Controller info panel
```

<a id="sym-865679"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::RestoreFaderGroupControllerFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 52 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::RestoreFaderGroupControllerFilter()
```

[Разбор связанной реализации](symbols-0866.md#sym-865653)

Комментарий исходника

```
Restores the search filter text from the Fader Group Controller
```

<a id="sym-865680"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 55 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0866.md#sym-865654)

Комментарий исходника

```
Called when the search text changed
```

<a id="sym-865681"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGetInfoPanel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 58 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGetInfoPanel()
```

[Разбор связанной реализации](symbols-0866.md#sym-865655)

Комментарий исходника

```
Called to generate the Fader Group Controller Info Panel
```

<a id="sym-865682"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSelectAllElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 61 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnSelectAllElementControllers() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865656)

Комментарий исходника

```
Called to select all Element Controllers in the Fader Group Controller
```

<a id="sym-865683"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnDuplicateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 64 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnDuplicateFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865657)

Комментарий исходника

```
Called when the duplicate option is selected
```

<a id="sym-865684"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanDuplicateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 67 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanDuplicateFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865658)

Комментарий исходника

```
Gets wheter the duplicate option is allowed or not
```

<a id="sym-865685"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnRemoveFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 70 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnRemoveFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865659)

Комментарий исходника

```
Called when the remove option is selected
```

<a id="sym-865686"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanRemoveFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 73 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanRemoveFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865660)

Комментарий исходника

```
Gets wheter the remove option is allowed or not
```

<a id="sym-865687"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 76 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnGroupFaderGroupControllers() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865661)

Комментарий исходника

```
Called when the group option is selected
```

<a id="sym-865688"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnUngroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 79 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnUngroupFaderGroupControllers() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865664)

Комментарий исходника

```
Called when the ungroup option is selected
```

<a id="sym-865689"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 82 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanGroupFaderGroupControllers() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865665)

Комментарий исходника

```
Gets wheter the selected Fader Group Controllers can be grouped or not
```

<a id="sym-865690"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 85 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::CanUngroupFaderGroupControllers() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865667)

Комментарий исходника

```
Gets wheter the selected Fader Group Controllers can be ungrouped or not
```

<a id="sym-865691"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnResetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 88 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnResetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865669)

Комментарий исходника

```
Called when the reset option is selected
```

<a id="sym-865692"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnLockFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 91 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::OnLockFaderGroupController(bool bLock) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865670)

Комментарий исходника

```
Called when the lock option is selected
```

<a id="sym-865693"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandedViewModeVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 94 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetExpandedViewModeVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865671)

Комментарий исходника

```
Gets the visibility for the toolbar sections visible only in expanded view mode
```

<a id="sym-865694"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetSearchBoxVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFaderGroupControllerToolbar.h, строка 97 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFaderGroupControllerToolbar::GetSearchBoxVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865672)

Комментарий исходника

```
Gets the visibility for the toolbar serch box
```

<a id="sym-865695"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 22 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleFilterModel> & InFilterModel)
```

AST · строки 22–66

```
24 Записывает в WeakFilterModel значение InFilterModel
26 Записывает в OnDisableAllFiltersDelegate значение InArgs._OnDisableAllFilters
28 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(120.f) [ SNew(SBorder) .Padding(1.0f) .BorderImage(FAppStyle::Get().GetBrush("FilterBar.FilterBackground")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity(this, &SDMXControlConsoleEditorFilterButton::GetFilterButtonColor) .IsEnabled(this, &SDMXControlConsoleEditorFilterButton::IsEnabled) ] + SHorizontalBox::Slot() .Padding(FMargin(4.f, 1.f, 4.f, 1.f)) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(this, &SDMXControlConsoleEditorFilterButton::GetFilterStringAsText) .OnClicked(this, &SDMXControlConsoleEditorFilterButton::OnFilterButtonClicked) [ SNew(STextBlock) .Text(this, &SDMXControlConsoleEditorFilterButton::GetFilterLabelAsText) .IsEnabled(this, &SDMXControlConsoleEditorFilterButton::IsEnabled) ] ] ] ] ]
```

<a id="sym-865696"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 68 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 68–79

```
70 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
72   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
73   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, GenerateFilterButtonMenuWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
78 Возвращает FReply::Handled()
```

<a id="sym-865697"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GenerateFilterButtonMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 81 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GenerateFilterButtonMenuWidget()
```

AST · строки 81–155

```
83 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = true;
84 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
86 Вызывает MenuBuilder.BeginSection("FilterOptions", LOCTEXT("FilterContextHeading", "Filter Options"))
89 Объявляет — const auto EnableStateMenuEntryLambda = [this, &MenuBuilder](const FText& Label, const FText& ToolTip, bool bEnable) { MenuBuilder.AddMenuEntry ( Label, ToolTip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFilterButton::SetIsFilterEnabled, bEnable)) ); };
100 Объявляет — bool bEnableState = true;
101 Вызывает EnableStateMenuEntryLambda ( FText::Format(LOCTEXT("EnableFilter", "Enable: {0}"), GetFilterLabelAsText()), LOCTEXT("EnableFilterTooltip", "Enable this filter from the list."), bEnableState )
108 Записывает в bEnableState значение false
109 Вызывает EnableStateMenuEntryLambda ( FText::Format(LOCTEXT("DisableFilter", "Disable: {0}"), GetFilterLabelAsText()), LOCTEXT("DisableFilterTooltip", "Disable this filter from the list."), bEnableState )
117 Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("RemoveFilter", "Remove: {0}"), GetFilterLabelAsText()), LOCTEXT("RemoveFilterTooltip", "Remove this filter from the list."), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFilterButton::OnRemoveFilter), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFilterButton::IsUserFilter), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDMXControlConsoleEditorFilterButton::IsUserFilter) ) )
131 Вызывает MenuBuilder.EndSection()
133 Вызывает MenuBuilder.BeginSection("BulkFilterOptions", LOCTEXT("BulkFilterContextHeading", "Bulk Filter Options"))
136 Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("DisableAllButThisFilter", "Disable All But This: {0}"), GetFilterLabelAsText()), LOCTEXT("DisableAllButThisFilterTooltip", "Disable all filter from the list but this."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFilterButton::OnDisableAllFiltersButThis)) )
145 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("DisableAllFilters", "Disable All Filters"), LOCTEXT("DisableAllFiltersTooltip", "Disable all filters from the list."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFilterButton::OnDisableAllFilters)) )
154 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-865698"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GenerateFilterButtonMenuWidget::__anon1d5603e40102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 90 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GenerateFilterButtonMenuWidget::__anon1d5603e40102(const FText& Label, const FText& ToolTip, bool bEnable)
```

Лямбда AST · строки 90–98

```
89 Захват лямбды — [this, &MenuBuilder]
91 Вызывает MenuBuilder.AddMenuEntry ( Label, ToolTip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDMXControlConsoleEditorFilterButton::SetIsFilterEnabled, bEnable)) )
```

<a id="sym-865699"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 157 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsUserFilter() const
```

AST · строки 157–160

```
159 Возвращает WeakFilterModel.IsValid() && WeakFilterModel.Pin()->IsUserFilter()
```

<a id="sym-865700"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsFilterEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 162 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsFilterEnabled() const
```

AST · строки 162–165

```
164 Возвращает WeakFilterModel.IsValid() && WeakFilterModel.Pin()->IsEnabled()
```

<a id="sym-865701"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SetIsFilterEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 167 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SetIsFilterEnabled(bool bEnable)
```

AST · строки 167–173

```
169 Если (WeakFilterModel.IsValid())
171   Вызывает WeakFilterModel.Pin()->SetIsEnabled(bEnable)
```

<a id="sym-865702"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterLabelAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 175 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterLabelAsText() const
```

AST · строки 175–178

```
177 Возвращает WeakFilterModel.IsValid() ? FText::FromString(WeakFilterModel.Pin()->GetFilterLabel()) : FText::GetEmpty()
```

<a id="sym-865703"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterStringAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 180 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterStringAsText() const
```

AST · строки 180–183

```
182 Возвращает WeakFilterModel.IsValid() ? FText::FromString(WeakFilterModel.Pin()->GetFilterString()) : FText::GetEmpty()
```

<a id="sym-865704"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnFilterButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 185 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnFilterButtonClicked()
```

AST · строки 185–194

```
187 Если (WeakFilterModel.IsValid())
189   Объявляет — const bool bIsFilterEnabled = IsFilterEnabled();
190   Вызывает WeakFilterModel.Pin()->SetIsEnabled(!bIsFilterEnabled)
193 Возвращает FReply::Handled()
```

<a id="sym-865705"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnRemoveFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 196 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnRemoveFilter() const
```

AST · строки 196–202

```
198 Если (WeakFilterModel.IsValid())
200   Вызывает WeakFilterModel.Pin()->RemoveFilter()
```

<a id="sym-865706"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFiltersButThis

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 204 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFiltersButThis()
```

AST · строки 204–211

```
206 Если (WeakFilterModel.IsValid())
208   Вызывает OnDisableAllFilters()
209   Вызывает SetIsFilterEnabled(true)
```

<a id="sym-865707"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 213 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFilters() const
```

Передаёт управление OnDisableAllFiltersDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает OnDisableAllFiltersDelegate.ExecuteIfBound()
```

<a id="sym-865708"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterButtonColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.cpp, строка 218 · function

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterButtonColor() const
```

AST · строки 218–225

```
220 Объявляет — const TSharedPtr<FDMXControlConsoleFilterModel> FilterModel = WeakFilterModel.Pin();
221 Возвращает FilterModel.IsValid() && FilterModel->IsEnabled() ? FilterModel->GetFilterColor() : FAppStyle::Get().GetSlateColor("Colors.Recessed")
```

<a id="sym-865709"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 20 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFilterButton)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-865710"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 24 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SLATE_EVENT(FSimpleDelegate,OnDisableAllFilters)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the disable all filters action is performed
```

<a id="sym-865711"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 33 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865696)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865712"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GenerateFilterButtonMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GenerateFilterButtonMenuWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865697)

Комментарий исходника

```
Generates a context menu widget for filter options
```

<a id="sym-865713"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 41 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsUserFilter() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865699)

Комментарий исходника

```
True if the filter displayed by this button is a user filter
```

<a id="sym-865714"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsFilterEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 44 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFilterButton::IsFilterEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865700)

Комментарий исходника

```
True if the filter displayed by this button is enabled
```

<a id="sym-865715"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SetIsFilterEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 47 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::SetIsFilterEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0866.md#sym-865701)

Комментарий исходника

```
Sets the enable state of the filter displayed by this button
```

<a id="sym-865716"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterLabelAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 50 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterLabelAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865702)

Комментарий исходника

```
Gets the label name of the filter displayed by this button as a text
```

<a id="sym-865717"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterStringAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 53 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterStringAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865703)

Комментарий исходника

```
Gets the string associated to the filter displayed by this button as a text
```

<a id="sym-865718"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnFilterButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 56 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnFilterButtonClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865704)

Комментарий исходника

```
Called when this widget's button is clicked
```

<a id="sym-865719"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnRemoveFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 59 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnRemoveFilter() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865705)

Комментарий исходника

```
Called when the remove filter option is selected
```

<a id="sym-865720"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFiltersButThis

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 62 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFiltersButThis()
```

[Разбор связанной реализации](symbols-0866.md#sym-865706)

Комментарий исходника

```
Called when the disable all filters but this option is selected
```

<a id="sym-865721"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 65 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFilterButton::OnDisableAllFilters() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865707)

Комментарий исходника

```
Called when the disable all filters option is selected
```

<a id="sym-865722"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterButtonColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFilterButton.h, строка 68 · prototype

```
FSlateColor UE::DMX::Private::SDMXControlConsoleEditorFilterButton::GetFilterButtonColor() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865708)

Комментарий исходника

```
Gets the editor color of the filter displayed by this button depending on its current state
```

<a id="sym-865723"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 33 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 33–62

```
35 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, can't constuct fixture patch vertical box widget correctly.")))
37   Завершает вызов без значения
40 Записывает в EditorModel значение InEditorModel
42 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
43 Объявляет — UDMXLibrary* DMXLibrary = ControlConsoleData ? ControlConsoleData->GetDMXLibrary() : nullptr;
45 Операция — ChildSlot .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GenerateFixturePatchListToolbar() ] + SVerticalBox::Slot() [ SAssignNew(FixturePatchList, SDMXControlConsoleFixturePatchList, EditorModel.Get()) .DMXLibrary(DMXLibrary) ] ]
```

<a id="sym-865724"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::ForceRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 64 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::ForceRefresh()
```

AST · строки 64–72

```
66 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
67 Если (ControlConsoleData && FixturePatchList.IsValid())
69   Объявляет — UDMXLibrary* NewLibrary = ControlConsoleData->GetDMXLibrary();
70   Вызывает FixturePatchList->SetDMXLibrary(NewLibrary)
```

<a id="sym-865725"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GenerateFixturePatchListToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 74 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GenerateFixturePatchListToolbar()
```

AST · строки 74–182

```
76 Объявляет — const auto GenerateAddButtonContentLambda = [](const FText& AddButtonText, const FText& AddButtonToolTip) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FStyleColors::AccentGreen) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(AddButtonText) .ToolTipText(AddButtonToolTip) .TextStyle(FAppStyle::Get(), "SmallButtonText") ]; };
104 Объявляет — const TSharedRef<SWidget> FixturePatchListToolbar = SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::GetFixturePatchListToolbarVisibility)) // Add All Patches Button + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(160.f) .HAlign(HAlign_Left) .Padding(8.f, 0.f, 4.f, 8.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddPatchesButtonEnabled) .OnClicked(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::OnAddAllPatchesClicked) [ GenerateAddButtonContentLambda ( LOCTEXT("AddAllFixturePatchesFromList", "Add All Patches"), LOCTEXT("AddAllFixturePatchesFromList_ToolTip", "Add all Fixture Patches from the list.") ) ] ] // Add Patch Button + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(160.f) .HAlign(HAlign_Left) .Padding(4.f, 0.f, 8.f, 8.f) [ SNew(SComboButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(true) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddPatchesButtonEnabled) .OnGetMenuContent(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu) .ButtonContent() [ GenerateAddButtonContentLambda ( LOCTEXT("AddFixturePatchFromList", "Add Patch"), LOCTEXT("AddFixturePatchFromList_ToolTip", "Add a Fixture Patch from the list.") ) ] ] // Add Empty Button + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(160.f) .HAlign(HAlign_Left) .Padding(4.f, 0.f, 8.f, 8.f) [ SNew(SComboButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(true) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddEmptyButtonEnabled) .OnGetMenuContent(this, &SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddEmptyMenu) .ButtonContent() [ GenerateAddButtonContentLambda ( LOCTEXT("AddEmptyFaderGroup", "Add Empty"), LOCTEXT("AddEmptyFaderGroup_ToolTip", "Add an Empty fader group to the Control Console.") ) ] ];
181 Возвращает FixturePatchListToolbar
```

<a id="sym-865726"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GenerateFixturePatchListToolbar::__anonfca1821c0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 77 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GenerateFixturePatchListToolbar::__anonfca1821c0102(const FText& AddButtonText, const FText& AddButtonToolTip)
```

Лямбда AST · строки 77–102

```
76 Захват лямбды — []
78 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FStyleColors::AccentGreen) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(AddButtonText) .ToolTipText(AddButtonToolTip) .TextStyle(FAppStyle::Get(), "SmallButtonText") ]
```

<a id="sym-865727"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 184 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu()
```

AST · строки 184–212

```
186 Если (!EditorModel.IsValid())
188   Возвращает SNullWidget::NullWidget
192 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
193 Если (!ControlConsoleLayouts)
195   Возвращает SNullWidget::NullWidget
198 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
199 Если (ActiveLayout && ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked())
201   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> WeakFixturePatches;
202   Объявляет — TArray<UDMXEntityFixturePatch*> SelectedFixturePatches = FixturePatchList->GetSelectedFixturePatches();
203   Вызывает Algo::Transform(SelectedFixturePatches, WeakFixturePatches, [](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch; })
208   Возвращает SNew(SDMXControlConsoleAddFixturePatchMenu, WeakFixturePatches, EditorModel.Get())
211 Возвращает SNullWidget::NullWidget
```

<a id="sym-865728"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu::__anonfca1821c0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 204 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu::__anonfca1821c0202(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — []
205 Возвращает FixturePatch
```

<a id="sym-865729"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddEmptyMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 214 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddEmptyMenu()
```

AST · строки 214–230

```
216 Если (!EditorModel.IsValid())
218   Возвращает SNullWidget::NullWidget
222 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
223 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
224 Если (!ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
226   Возвращает SNullWidget::NullWidget
229 Возвращает SNew(SDMXControlConsoleAddEmptyFaderGroupMenu, EditorModel.Get())
```

<a id="sym-865730"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::OnAddAllPatchesClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 232 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::OnAddAllPatchesClicked()
```

AST · строки 232–299

```
234 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
235 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
236 Если (!ControlConsoleData || !ControlConsoleLayouts)
238   Возвращает FReply::Handled()
241 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
242 Если (!ActiveLayout)
244   Возвращает FReply::Handled()
247 Объявляет — const FScopedTransaction AddAllPatchesTransaction(LOCTEXT("AddAllPatchesTransaction", "Add All Patches"));
248 Вызывает ActiveLayout->PreEditChange(nullptr)
250 Объявляет — const TArray<UDMXControlConsoleFaderGroupRow*>& FaderGroupRows = ControlConsoleData->GetFaderGroupRows();
252 Объявляет — const float NumSteps = FaderGroupRows.Num();
253 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("AddAllPatchesSlowTask", "Updating Control Console..."));
254 Вызывает Task.MakeDialogDelayed(.5f)
256 Перебор — for (const UDMXControlConsoleFaderGroupRow* FaderGroupRow : FaderGroupRows)
258   Вызывает Task.EnterProgressFrame()
260   Если (!FaderGroupRow)
262     Переходит к следующей итерации — continue;
265   Объявляет — const TArray<UDMXControlConsoleFaderGroup*>& FaderGroups = FaderGroupRow->GetFaderGroups();
266   Если (FaderGroups.IsEmpty())
268     Переходит к следующей итерации — continue;
271   Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = ActiveLayout->AddNewRowToLayout();
272   Если (!LayoutRow)
274     Переходит к следующей итерации — continue;
278   Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
280     Если (!FaderGroup || ActiveLayout->ContainsFaderGroup(FaderGroup))
282       Переходит к следующей итерации — continue;
285     Вызывает LayoutRow->Modify()
286     Объявляет — UDMXControlConsoleFaderGroupController* NewController = LayoutRow->CreateFaderGroupController(FaderGroup, FaderGroup->GetFaderGroupName());
287     Если (NewController)
289       Вызывает NewController->Modify()
290       Вызывает NewController->SetIsActive(true)
291       Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
296 Вызывает ActiveLayout->PostEditChange()
298 Возвращает FReply::Handled()
```

<a id="sym-865731"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddPatchesButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 301 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddPatchesButtonEnabled() const
```

AST · строки 301–305

```
303 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
304 Возвращает ControlConsoleData && ControlConsoleData->GetDMXLibrary() && ControlConsoleData->FilterString.IsEmpty()
```

<a id="sym-865732"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddEmptyButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 307 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddEmptyButtonEnabled() const
```

AST · строки 307–311

```
309 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
310 Возвращает ControlConsoleData && ControlConsoleData->FilterString.IsEmpty()
```

<a id="sym-865733"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GetFixturePatchListToolbarVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.cpp, строка 313 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GetFixturePatchListToolbarVisibility() const
```

AST · строки 313–324

```
315 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
316 Если (ControlConsoleLayouts)
318   Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
319   Объявляет — const bool bIsVisible = IsValid(ActiveLayout) && ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked();
320   Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
323 Возвращает EVisibility::Collapsed
```

<a id="sym-865734"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 20 · function

```
UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorFixturePatchVerticalBox)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-865735"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 23 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865736"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::ForceRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 29 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::ForceRefresh()
```

[Разбор связанной реализации](symbols-0866.md#sym-865724)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-865737"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 33 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FReply::Handled()
```

<a id="sym-865738"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GenerateFixturePatchListToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GenerateFixturePatchListToolbar()
```

[Разбор связанной реализации](symbols-0866.md#sym-865725)

Комментарий исходника

```
Generates a toolbar for the FixturePatchList widget
```

<a id="sym-865739"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddPatchMenu()
```

[Разбор связанной реализации](symbols-0866.md#sym-865727)

Комментарий исходника

```
Creates a menu for the Add Patch combo button
```

<a id="sym-865740"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddEmptyMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::CreateAddEmptyMenu()
```

[Разбор связанной реализации](symbols-0866.md#sym-865729)

Комментарий исходника

```
Creates a menu for the Add Empty combo button
```

<a id="sym-865741"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::OnAddAllPatchesClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 47 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::OnAddAllPatchesClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865730)

Комментарий исходника

```
Called on Add All Patches button clicked to generate Fader Group Controllers form a Library
```

<a id="sym-865742"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddPatchesButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 50 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddPatchesButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865731)

Комментарий исходника

```
Returns true if the 'Add Patch' buttons are enabled
```

<a id="sym-865743"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddEmptyButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 53 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::IsAddEmptyButtonEnabled() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865732)

Комментарий исходника

```
Returns true if the 'Add Empty' button is enabled
```

<a id="sym-865744"></a>

## UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GetFixturePatchListToolbarVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorFixturePatchVerticalBox.h, строка 56 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorFixturePatchVerticalBox::GetFixturePatchListToolbarVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865733)

Комментарий исходника

```
Gets the visibility for the FixturePatchList toolbar
```

<a id="sym-865745"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 26 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 26–82

```
28 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, can't constuct layout picker correctly.")))
30   Завершает вызов без значения
33 Записывает в EditorModel значение InEditorModel
35 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 8.f, 0.f, 4.f) .AutoHeight() [ GenerateLayoutCheckBoxWidget() ] + SVerticalBox::Slot() .Padding(0.f, 4.f, 0.f, 8.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ GenerateDefaultLayoutPickerWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ GenerateUserLayoutPickerWidget() ] ] ]
66 Вызывает UpdateComboBoxSource()
69 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
70 Если (!ControlConsoleLayouts)
72   Завершает вызов без значения
75 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
76 Если (ActiveLayout && ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked())
78   Вызывает UserLayoutsComboBox->SetSelectedItem(ActiveLayout)
79   Записывает в LastSelectedItem значение ActiveLayout
80   Записывает в LayoutNameText значение FText::FromString(ActiveLayout->LayoutName)
```

<a id="sym-865746"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 84 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget()
```

AST · строки 84–146

```
86 Объявляет — const TSharedRef<SWidget> LayoutCheckBoxWidget = SNew(SHorizontalBox) // Default Layout Mode + SHorizontalBox::Slot() .Padding(2.f, 2.f, 4.f, 2.f) .AutoWidth() [ SNew(SHorizontalBox) // Checkbox section + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .OnCheckStateChanged(this, &SDMXControlConsoleEditorLayoutPicker::OnDefaultLayoutCheckBoxStateChanged) .IsChecked_Lambda([this]() { return IsDefaultLayoutActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] // Text label section + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("DefaultLayoutModeLabel", "Auto")) ] ] // User Layout Mode + SHorizontalBox::Slot() .Padding(4.f, 2.f) .AutoWidth() [ SNew(SHorizontalBox) // Checkbox section + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .OnCheckStateChanged(this, &SDMXControlConsoleEditorLayoutPicker::OnUserLayoutCheckBoxStateChanged) .IsChecked_Lambda([this]() { return IsDefaultLayoutActive() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) ] // Text label section + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("UserLayoutModeLabel", "Custom")) ] ];
145 Возвращает LayoutCheckBoxWidget
```

<a id="sym-865747"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget::__anon2238a11e0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 103 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget::__anon2238a11e0102()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this]
103 Возвращает IsDefaultLayoutActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-865748"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget::__anon2238a11e0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 131 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget::__anon2238a11e0202()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Возвращает IsDefaultLayoutActive() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-865749"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateDefaultLayoutPickerWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 148 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateDefaultLayoutPickerWidget()
```

AST · строки 148–177

```
150 Объявляет — const TSharedRef<SWidget> DefaultLayoutPickerWidget = SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorLayoutPicker::GetDefaultLayoutVisibility)) // Auto-Group Checkbox section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SDMXControlConsoleEditorLayoutPicker::IsAutoGroupCheckBoxChecked) .OnCheckStateChanged(this, &SDMXControlConsoleEditorLayoutPicker::OnAutoGroupCheckBoxStateChanged) ] // Auto-Group Label section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("DefaultLayoutAutoGroupCheckBoxLabel", "Auto-Group Patches")) ];
176 Возвращает DefaultLayoutPickerWidget
```

<a id="sym-865750"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutPickerWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 179 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutPickerWidget()
```

AST · строки 179–268

```
181 Объявляет — const TSharedRef<SWidget> UserLayoutPickerWidget = SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorLayoutPicker::GetUserLayoutVisibility)) // Layouts ComboBox section + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SAssignNew(UserLayoutsComboBox, SComboBox<TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutBase>>) .OptionsSource(&ComboBoxSource) .OnGenerateWidget(this, &SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget) .OnComboBoxOpening(this, &SDMXControlConsoleEditorLayoutPicker::UpdateComboBoxSource) .OnSelectionChanged(this, &SDMXControlConsoleEditorLayoutPicker::OnComboBoxSelectionChanged) .ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>(TEXT("ComboBox"))) .ItemStyle(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("TableView.Row"))) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(80.f) .Padding(4.f, 0.f) .AutoWidth() [ SAssignNew(LayoutNameEditableBox, SEditableTextBox) .SelectAllTextWhenFocused(true) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { return LayoutNameText; }) .OverflowPolicy(ETextOverflowPolicy::Clip) .OnTextChanged(this, &SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextChanged) .OnTextCommitted(this, &SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextCommitted) ] ] ] // Add Layout button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("SimpleButton"))) .ToolTipText(LOCTEXT("LayoutPickerAddNewButton_ToolTip", "Add New")) .OnClicked(this, &SDMXControlConsoleEditorLayoutPicker::OnAddLayoutClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] ] // Rename Layout button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("SimpleButton"))) .ToolTipText(LOCTEXT("LayoutPickerRenameButton_ToolTip", "Rename")) .OnClicked(this, &SDMXControlConsoleEditorLayoutPicker::OnRenameLayoutClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] // Delete Layout button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("SimpleButton"))) .ToolTipText(LOCTEXT("LayoutPickerDeleteButton_ToolTip","Delete")) .OnClicked(this, &SDMXControlConsoleEditorLayoutPicker::OnDeleteLayoutClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ];
267 Возвращает UserLayoutPickerWidget
```

<a id="sym-865751"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutPickerWidget::__anon2238a11e0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 211 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutPickerWidget::__anon2238a11e0302()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [this]
211 Возвращает LayoutNameText
```

<a id="sym-865752"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 270 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget(const TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutBase> InLayout)
```

AST · строки 270–293

```
272 Если (InLayout.IsValid())
274   Объявляет — const TSharedRef<SWidget> ComboBoxWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(80.f) .Padding(6.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([InLayout](){ return InLayout.IsValid() ? FText::FromString(InLayout->LayoutName) : FText::GetEmpty(); }) ];
289   Возвращает ComboBoxWidget
292 Возвращает SNullWidget::NullWidget
```

<a id="sym-865753"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget::__anon2238a11e0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 286 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget::__anon2238a11e0402()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [InLayout]
286 Возвращает InLayout.IsValid() ? FText::FromString(InLayout->LayoutName) : FText::GetEmpty()
```

<a id="sym-865754"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsDefaultLayoutActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 295 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsDefaultLayoutActive() const
```

AST · строки 295–300

```
297 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
298 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
299 Возвращает ActiveLayout && ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked()
```

<a id="sym-865755"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDefaultLayoutCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 302 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDefaultLayoutCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 302–321

```
304 Если (!EditorModel.IsValid())
306   Завершает вызов без значения
309 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
310 Если (ControlConsoleLayouts)
312   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
313   Вызывает SelectionHandler->ClearSelection()
315   Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* DefaultLayout = &ControlConsoleLayouts->GetDefaultLayoutChecked();
317   Объявляет — const FScopedTransaction SetActiveDefaultLayoutTransaction(LOCTEXT("SetActiveDefaultLayoutTransaction", "Change Layout"));
318   Вызывает ControlConsoleLayouts->Modify()
319   Вызывает ControlConsoleLayouts->SetActiveLayout(DefaultLayout)
```

<a id="sym-865756"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnUserLayoutCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 323 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnUserLayoutCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 323–370

```
325 Если (!EditorModel.IsValid())
327   Завершает вызов без значения
330 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
331 Если (!ControlConsoleLayouts)
333   Завершает вызов без значения
336 Объявляет — const FScopedTransaction SetActiveUserLayoutTransaction(LOCTEXT("SetActiveUserLayoutTransaction", "Change Layout"));
337 Вызывает ControlConsoleLayouts->Modify()
339 Если (LastSelectedItem.IsValid())
341   Вызывает ControlConsoleLayouts->SetActiveLayout(LastSelectedItem.Get())
342   Записывает в LayoutNameText значение FText::FromString(LastSelectedItem->LayoutName)
344 Иначе
346   Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutBase*>& UserLayouts = ControlConsoleLayouts->GetUserLayouts();
347   Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* NewSelectedLayout = nullptr;
348   Если (UserLayouts.IsEmpty())
350     Записывает в NewSelectedLayout значение ControlConsoleLayouts->AddUserLayout("")
352   Иначе
354     Записывает в NewSelectedLayout значение UserLayouts.Last()
357   Если (NewSelectedLayout)
359     Вызывает ControlConsoleLayouts->SetActiveLayout(NewSelectedLayout)
361     Вызывает UpdateComboBoxSource()
362     Вызывает UserLayoutsComboBox->SetSelectedItem(NewSelectedLayout)
363     Записывает в LastSelectedItem значение NewSelectedLayout
364     Записывает в LayoutNameText значение FText::FromString(NewSelectedLayout->LayoutName)
368 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
369 Вызывает SelectionHandler->ClearSelection()
```

<a id="sym-865757"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::UpdateComboBoxSource

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 372 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::UpdateComboBoxSource()
```

AST · строки 372–388

```
374 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
375 Если (!ControlConsoleLayouts)
377   Завершает вызов без значения
380 Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutBase*>& UserLayouts = ControlConsoleLayouts->GetUserLayouts();
381 Вызывает ComboBoxSource.Reset(UserLayouts.Num())
382 Вызывает ComboBoxSource.Append(UserLayouts)
384 Если (UserLayoutsComboBox.IsValid())
386   Вызывает UserLayoutsComboBox->RefreshOptions()
```

<a id="sym-865758"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsAutoGroupCheckBoxChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 390 · function

```
ECheckBoxState UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsAutoGroupCheckBoxChecked() const
```

AST · строки 390–395

```
392 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
393 Объявляет — const bool bAutoGroupActivePatches = ControlConsoleEditorData && ControlConsoleEditorData->GetAutoGroupActivePatches();
394 Возвращает bAutoGroupActivePatches ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-865759"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAutoGroupCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 397 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAutoGroupCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 397–405

```
399 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
400 Если (ControlConsoleEditorData)
402   Вызывает ControlConsoleEditorData->Modify()
403   Вызывает ControlConsoleEditorData->ToggleAutoGroupActivePatches()
```

<a id="sym-865760"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 407 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnComboBoxSelectionChanged(const TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutBase> InLayout,ESelectInfo::Type SelectInfo)
```

AST · строки 407–435

```
409 Если (SelectInfo == ESelectInfo::Direct)
411   Завершает вызов без значения
414 Если (!InLayout.IsValid() || !EditorModel.IsValid() || !UserLayoutsComboBox.IsValid())
416   Завершает вызов без значения
419 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
420 Если (!ControlConsoleLayouts)
422   Завершает вызов без значения
425 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
426 Вызывает SelectionHandler->ClearSelection()
428 Объявляет — const FScopedTransaction UserLayoutSelectionChangedTransaction(LOCTEXT("UserLayoutSelectionChangedTransaction", "Change Layout"));
429 Вызывает ControlConsoleLayouts->Modify()
430 Вызывает ControlConsoleLayouts->SetActiveLayout(InLayout.Get())
432 Вызывает UserLayoutsComboBox->SetSelectedItem(InLayout)
433 Записывает в LastSelectedItem значение InLayout
434 Записывает в LayoutNameText значение FText::FromString(InLayout->LayoutName)
```

<a id="sym-865761"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 437 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextChanged(const FText & NewText)
```

Выполняет присваивание LayoutNameText из NewText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 437–440

```
439 Записывает в LayoutNameText значение NewText
```

<a id="sym-865762"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 442 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 442–449

```
444 Если (CommitInfo == ETextCommit::OnEnter && !LayoutNameText.IsEmpty())
446   Объявляет — const FString& NewLayoutName = LayoutNameText.ToString();
447   Вызывает OnRenameLayout(NewLayoutName)
```

<a id="sym-865763"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 451 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayout(const FString & NewName)
```

AST · строки 451–462

```
453 Если (LastSelectedItem.IsValid())
455   Объявляет — const FScopedTransaction LayoutNameEditedTransaction(LOCTEXT("LayoutNameEditedTransaction", "Edit Layout Name"));
456   Вызывает LastSelectedItem->PreEditChange(UDMXControlConsoleEditorGlobalLayoutBase::StaticClass()->FindPropertyByName(UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutNamePropertyName()))
457   Записывает в LastSelectedItem->LayoutName значение NewName
458   Вызывает LastSelectedItem->PostEditChange()
460   Записывает в LayoutNameText значение FText::FromString(LastSelectedItem->LayoutName)
```

<a id="sym-865764"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAddLayoutClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 464 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAddLayoutClicked()
```

AST · строки 464–492

```
466 Если (!EditorModel.IsValid())
468   Возвращает FReply::Handled()
471 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
472 Если (ControlConsoleLayouts)
474   Объявляет — const FString& NewLayoutName = LayoutNameText.ToString();
476   Объявляет — const FScopedTransaction AddUserLayoutTransaction(LOCTEXT("AddUserLayoutTransaction", "Add New Layout"));
477   Вызывает ControlConsoleLayouts->PreEditChange(nullptr)
478   Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* NewUserLayout = ControlConsoleLayouts->AddUserLayout(NewLayoutName);
479   Вызывает ControlConsoleLayouts->SetActiveLayout(NewUserLayout)
480   Вызывает ControlConsoleLayouts->PostEditChange()
482   Вызывает UpdateComboBoxSource()
483   Вызывает UserLayoutsComboBox->SetSelectedItem(NewUserLayout)
484   Записывает в LastSelectedItem значение NewUserLayout
485   Записывает в LayoutNameText значение FText::FromString(LastSelectedItem->LayoutName)
487   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
488   Вызывает SelectionHandler->ClearSelection()
491 Возвращает FReply::Handled()
```

<a id="sym-865765"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayoutClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 494 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayoutClicked()
```

AST · строки 494–502

```
496 Если (LayoutNameEditableBox.IsValid())
498   Вызывает FSlateApplication::Get().SetUserFocus(0, LayoutNameEditableBox)
501 Возвращает FReply::Handled()
```

<a id="sym-865766"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDeleteLayoutClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 504 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDeleteLayoutClicked()
```

AST · строки 504–563

```
506 Если (!EditorModel.IsValid())
508   Возвращает FReply::Handled()
511 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
512 Если (!ControlConsoleLayouts)
514   Возвращает FReply::Handled()
517 Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutBase*> UserLayouts = ControlConsoleLayouts->GetUserLayouts();
518 Если (LastSelectedItem.IsValid() && UserLayouts.Contains(LastSelectedItem))
520   Объявляет — const int32 LayoutIndex = UserLayouts.IndexOfByKey(LastSelectedItem);
522   Объявляет — const FScopedTransaction DeleteUserLayoutTransaction(LOCTEXT("DeleteUserLayoutTransaction", "Delete Layout"));
523   Вызывает ControlConsoleLayouts->Modify()
524   Вызывает ControlConsoleLayouts->DeleteUserLayout(LastSelectedItem.Get())
526   Объявляет — int32 LayoutIndexToSelect = INDEX_NONE;
527   Если (LayoutIndex > 0)
529     Записывает в LayoutIndexToSelect значение LayoutIndex - 1
531   Иначе
531     Если (LayoutIndex == 0 && UserLayouts.Num() > 1)
533       Записывает в LayoutIndexToSelect значение LayoutIndex + 1
536   Если (LayoutIndexToSelect != INDEX_NONE && UserLayouts.IsValidIndex(LayoutIndexToSelect))
539     Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* LayoutToSelect = UserLayouts[LayoutIndexToSelect];
540     Вызывает ControlConsoleLayouts->SetActiveLayout(LayoutToSelect)
542     Вызывает UpdateComboBoxSource()
543     Вызывает UserLayoutsComboBox->SetSelectedItem(LayoutToSelect)
544     Записывает в LastSelectedItem значение LayoutToSelect
545     Записывает в LayoutNameText значение FText::FromString(LastSelectedItem->LayoutName)
547   Иначе
550     Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* DefaultLayout = &ControlConsoleLayouts->GetDefaultLayoutChecked();
551     Вызывает ControlConsoleLayouts->SetActiveLayout(DefaultLayout)
553     Вызывает UserLayoutsComboBox->ClearSelection()
554     Записывает в LastSelectedItem значение nullptr
555     Записывает в LayoutNameText значение FText::GetEmpty()
558   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
559   Вызывает SelectionHandler->ClearSelection()
562 Возвращает FReply::Handled()
```

<a id="sym-865767"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetDefaultLayoutVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 565 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetDefaultLayoutVisibility() const
```

AST · строки 565–568

```
567 Возвращает IsDefaultLayoutActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865768"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetUserLayoutVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.cpp, строка 570 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetUserLayoutVisibility() const
```

AST · строки 570–574

```
573 Возвращает !IsDefaultLayoutActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-865769"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 21 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorLayoutPicker)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-865770"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 24 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865771"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateLayoutCheckBoxWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865746)

Комментарий исходника

```
Generates a widget for selecting layouts
```

<a id="sym-865772"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateDefaultLayoutPickerWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 34 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateDefaultLayoutPickerWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865749)

Комментарий исходника

```
Generates a widget for Default Layout options
```

<a id="sym-865773"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutPickerWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutPickerWidget()
```

[Разбор связанной реализации](symbols-0866.md#sym-865750)

Комментарий исходника

```
Generates a widget for User Layout options
```

<a id="sym-865774"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 40 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GenerateUserLayoutComboBoxWidget(const TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutBase> InLayout)
```

[Разбор связанной реализации](symbols-0866.md#sym-865752)

Комментарий исходника

```
Generates a widget for each element in the UserLayoutsComboBox
```

<a id="sym-865775"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsDefaultLayoutActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 43 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsDefaultLayoutActive() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865754)

Комментарий исходника

```
True if the active layout is the default layout
```

<a id="sym-865776"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDefaultLayoutCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 46 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDefaultLayoutCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0866.md#sym-865755)

Комментарий исходника

```
Called when the Default Layout checkbox state has changed
```

<a id="sym-865777"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnUserLayoutCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 49 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnUserLayoutCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0866.md#sym-865756)

Комментарий исходника

```
Called when the UserLayout checkbox state has changed
```

<a id="sym-865778"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::UpdateComboBoxSource

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 52 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::UpdateComboBoxSource()
```

[Разбор связанной реализации](symbols-0866.md#sym-865757)

Комментарий исходника

```
Updates the ComboBoxSource array according to the current Control Console Layouts
```

<a id="sym-865779"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsAutoGroupCheckBoxChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 55 · prototype

```
ECheckBoxState UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::IsAutoGroupCheckBoxChecked() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865758)

Комментарий исходника

```
Gets the check box state of the auto-group check box
```

<a id="sym-865780"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAutoGroupCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 58 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAutoGroupCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0866.md#sym-865759)

Комментарий исходника

```
Called when the auto-group checkbox state has changed
```

<a id="sym-865781"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnComboBoxSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 61 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnComboBoxSelectionChanged(const TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutBase> InLayout,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865760)

Комментарий исходника

```
Called when a UserLayoutsComboBox element is selected
```

<a id="sym-865782"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 64 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0866.md#sym-865761)

Комментарий исходника

```
Called when the LayoutNameEditableBox text changes
```

<a id="sym-865783"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 67 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnLayoutNameTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865762)

Комментарий исходника

```
Called when a new text on the LayoutNameEditableBox editable text box is committed
```

<a id="sym-865784"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 70 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayout(const FString & NewName)
```

[Разбор связанной реализации](symbols-0866.md#sym-865763)

Комментарий исходника

```
Called to rename the active layout
```

<a id="sym-865785"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAddLayoutClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 73 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnAddLayoutClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865764)

Комментарий исходника

```
Called when the add layout button is clicked
```

<a id="sym-865786"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayoutClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 76 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnRenameLayoutClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865765)

Комментарий исходника

```
Called when the rename layout button is clicked
```

<a id="sym-865787"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDeleteLayoutClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 79 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::OnDeleteLayoutClicked()
```

[Разбор связанной реализации](symbols-0866.md#sym-865766)

Комментарий исходника

```
Called when the delete layout button is clicked
```

<a id="sym-865788"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetDefaultLayoutVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 82 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetDefaultLayoutVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865767)

Комментарий исходника

```
Gets the visibility for the Default Layout option widgets
```

<a id="sym-865789"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetUserLayoutVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorLayoutPicker.h, строка 85 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorLayoutPicker::GetUserLayoutVisibility() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865768)

Комментарий исходника

```
Gets the visibility for the User Layout option widgets
```

<a id="sym-865790"></a>

## SDMXControlConsoleEditorPortSelector::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.cpp, строка 17 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXControlConsoleEditorPortSelector::Construct(const FArguments & InArgs)
```

AST · строки 17–86

```
19 Записывает в OnPortsSelected значение InArgs._OnPortsSelected
21 Операция — ChildSlot [ SNew(SHorizontalBox) // Monitor All Ports Checkbox + SHorizontalBox::Slot() .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("MonitorAllLabel", "Send Raw Data to All Ports")) ] + SHorizontalBox::Slot() .Padding(4.f, 0.f, 0.f, 0.f) .AutoWidth() [ SAssignNew(SendToAllPortsCheckBox, SCheckBox) .OnCheckStateChanged(this, &SDMXControlConsoleEditorPortSelector::OnSendToAllPortsCheckBoxChanged) .IsChecked(InArgs._bSendToAllPorts) ] ] // Port Selector + SHorizontalBox::Slot() .Padding(FMargin(20.f, 0.f, 0.f, 0.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(PortSelectorWrapper, SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(20.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("PortLabel", "Port")) ] ] + SHorizontalBox::Slot() .Padding(4.f, 0.f, 0.f, 0.f) .AutoWidth() [ SAssignNew(PortSelector, SDMXPortSelector) .Mode(EDMXPortSelectorMode::SelectFromAvailableOutputs) .InitialSelection(InArgs._InitiallySelectedGuid) .OnPortSelected(this, &SDMXControlConsoleEditorPortSelector::HandlePortSelected) ] ] ]
85 Вызывает UpdateSelectedPorts()
```

<a id="sym-865791"></a>

## SDMXControlConsoleEditorPortSelector::IsSendToAllPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.cpp, строка 89 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SDMXControlConsoleEditorPortSelector::IsSendToAllPorts() const
```

AST · строки 89–94

```
91 Вызывает check(SendToAllPortsCheckBox.IsValid())
93 Возвращает SendToAllPortsCheckBox->GetCheckedState() == ECheckBoxState::Checked
```

<a id="sym-865792"></a>

## SDMXControlConsoleEditorPortSelector::GetSelectedPortGuid

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.cpp, строка 96 · function

```
FGuid SDMXControlConsoleEditorPortSelector::GetSelectedPortGuid() const
```

AST · строки 96–106

```
98 Вызывает check(PortSelector.IsValid())
100 Если (FDMXOutputPortSharedPtr SelectedOutputPort = PortSelector->GetSelectedOutputPort())
102   Возвращает SelectedOutputPort->GetPortGuid()
105 Возвращает FGuid()
```

<a id="sym-865793"></a>

## SDMXControlConsoleEditorPortSelector::UpdateSelectedPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.cpp, строка 108 · function

```
void SDMXControlConsoleEditorPortSelector::UpdateSelectedPorts()
```

AST · строки 108–138

```
110 Вызывает check(SendToAllPortsCheckBox.IsValid())
111 Вызывает check(PortSelector.IsValid())
112 Вызывает check(PortSelectorWrapper.IsValid())
114 Вызывает SelectedOutputPorts.Reset()
116 Если (IsSendToAllPorts())
118   Вызывает PortSelectorWrapper->SetVisibility(EVisibility::Collapsed)
119   Записывает в SelectedOutputPorts значение FDMXPortManager::Get().GetOutputPorts()
121 Иначе
123   Вызывает PortSelectorWrapper->SetVisibility(EVisibility::Visible)
125   Если (FDMXOutputPortSharedPtr SharedOutputPort = PortSelector->GetSelectedOutputPort())
127     Если (SharedOutputPort.IsValid())
129       Вызывает SelectedOutputPorts.Add(SharedOutputPort.ToSharedRef())
133   Если (SelectedOutputPorts.Num() == 0 && FDMXPortManager::Get().GetOutputPorts().Num() > 0)
135     Вызывает PortSelector->SelectPort(FDMXPortManager::Get().GetOutputPorts()[0]->GetPortGuid())
```

<a id="sym-865794"></a>

## SDMXControlConsoleEditorPortSelector::OnSendToAllPortsCheckBoxChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.cpp, строка 140 · function

```
void SDMXControlConsoleEditorPortSelector::OnSendToAllPortsCheckBoxChanged(const ECheckBoxState NewCheckState)
```

AST · строки 140–144

```
142 Вызывает UpdateSelectedPorts()
143 Вызывает OnPortsSelected.ExecuteIfBound()
```

<a id="sym-865795"></a>

## SDMXControlConsoleEditorPortSelector::HandlePortSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.cpp, строка 146 · function

```
void SDMXControlConsoleEditorPortSelector::HandlePortSelected()
```

AST · строки 146–150

```
148 Вызывает UpdateSelectedPorts()
149 Вызывает OnPortsSelected.ExecuteIfBound()
```

<a id="sym-865796"></a>

## SDMXControlConsoleEditorPortSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 20 · function

```
SDMXControlConsoleEditorPortSelector::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorPortSelector)
```

AST · строки 20–23

```
21 Инициализирует — : _bSendToAllPorts(true) , _InitiallySelectedGuid(FGuid())
23 Пустое тело функции.
```

<a id="sym-865797"></a>

## SDMXControlConsoleEditorPortSelector::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 25 · prototype

```
SDMXControlConsoleEditorPortSelector::SLATE_ARGUMENT(bool,bSendToAllPorts)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-865798"></a>

## SDMXControlConsoleEditorPortSelector::IsSendToAllPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 37 · prototype

```
bool SDMXControlConsoleEditorPortSelector::IsSendToAllPorts() const
```

Комментарий исходника

```
Returns true if the Sent To All Ports CheckBox is checked
```

<a id="sym-865799"></a>

## SDMXControlConsoleEditorPortSelector::GetSelectedPortGuid

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 40 · prototype

```
FGuid SDMXControlConsoleEditorPortSelector::GetSelectedPortGuid() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865792)

Комментарий исходника

```
Returns the Guid of the selected port
```

<a id="sym-865800"></a>

## SDMXControlConsoleEditorPortSelector::GetSelectedOutputPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 42 · function

```
const TArray<FDMXOutputPortSharedRef> & SDMXControlConsoleEditorPortSelector::GetSelectedOutputPorts() const
```

Границы Ctags · строки 42–42

```
42 Возвращает SelectedOutputPorts
```

<a id="sym-865801"></a>

## SDMXControlConsoleEditorPortSelector::UpdateSelectedPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 46 · prototype

```
void SDMXControlConsoleEditorPortSelector::UpdateSelectedPorts()
```

[Разбор связанной реализации](symbols-0866.md#sym-865793)

Комментарий исходника

```
Updates the selected ports
```

<a id="sym-865802"></a>

## SDMXControlConsoleEditorPortSelector::OnSendToAllPortsCheckBoxChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 49 · prototype

```
void SDMXControlConsoleEditorPortSelector::OnSendToAllPortsCheckBoxChanged(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0866.md#sym-865794)

Комментарий исходника

```
Called when the Monitor All Ports Check Box state changed
```

<a id="sym-865803"></a>

## SDMXControlConsoleEditorPortSelector::HandlePortSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorPortSelector.h, строка 52 · prototype

```
void SDMXControlConsoleEditorPortSelector::HandlePortSelected()
```

[Разбор связанной реализации](symbols-0866.md#sym-865795)

Комментарий исходника

```
Called when a port was selected in the Port Selector
```

<a id="sym-865804"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 24 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::Construct(const FArguments & InArgs,const TSharedPtr<FDMXControlConsoleElementControllerModel> & InElementControllerModel,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 24–64

```
26 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, can't constuct element controller widget correctly.")))
28   Завершает вызов без значения
31 Если (!ensureMsgf(InElementControllerModel.IsValid(), TEXT("Invalid element controller model, cannot create element controller widget correctly.")))
33   Завершает вызов без значения
36 Записывает в EditorModel значение InEditorModel
37 Записывает в ElementControllerModel значение InElementControllerModel
39 Объявляет — const FSpinBoxStyle& SpinBoxStyle = ElementControllerModel->HasSingleElement() ? FDMXControlConsoleEditorStyle::Get().GetWidgetStyle<FSpinBoxStyle>("DMXControlConsole.SingleFader") : FDMXControlConsoleEditorStyle::Get().GetWidgetStyle<FSpinBoxStyle>("DMXControlConsole.MultiFader");
43 Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SDMXControlConsoleEditorSpinBoxController::GetSpinBoxBorderImage) [ SAssignNew(ElementControllerSpinBox, SDMXControlConsoleEditorSpinBoxVertical<float>) .Value(this, &SDMXControlConsoleEditorSpinBoxController::GetValue) .ValueText(this, &SDMXControlConsoleEditorSpinBoxController::GetValueAsText) .MinValue(this, &SDMXControlConsoleEditorSpinBoxController::GetMinValue) .MaxValue(this, &SDMXControlConsoleEditorSpinBoxController::GetMaxValue) .MinSliderValue(this, &SDMXControlConsoleEditorSpinBoxController::GetMinValue) .MaxSliderValue(this, &SDMXControlConsoleEditorSpinBoxController::GetMaxValue) .OnBeginSliderMovement(this, &SDMXControlConsoleEditorSpinBoxController::OnBeginValueChange) .OnValueChanged(this, &SDMXControlConsoleEditorSpinBoxController::HandleValueChanged) .OnValueCommitted(this, &SDMXControlConsoleEditorSpinBoxController::OnValueCommitted) .IsActive(this, &SDMXControlConsoleEditorSpinBoxController::IsElementControllerSpinBoxActive) .Style(&SpinBoxStyle) .ToolTipText(this, &SDMXControlConsoleEditorSpinBoxController::GetToolTipText) .MinDesiredWidth(40.0f) ] ]
```

<a id="sym-865805"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 66 · function

```
UDMXControlConsoleElementController * UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetElementController() const
```

AST · строки 66–69

```
68 Возвращает ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr
```

<a id="sym-865806"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::CommitValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 71 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::CommitValue(float NewValue)
```

AST · строки 71–79

```
73 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
74 Если (ElementController)
76   Записывает в PreCommittedValue значение ElementController->GetValue()
77   Вызывает OnValueCommitted(NewValue, ETextCommit::Default)
```

<a id="sym-865807"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 81 · function

```
FReply UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 81–132

```
83 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, cannot handle selection correctly.")))
85   Возвращает FReply::Unhandled()
88 Если (!ensureMsgf(ElementControllerSpinBox.IsValid(), TEXT("Invalid fader widget, cannot handle selection correctly.")))
90   Возвращает FReply::Unhandled()
93 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
95   Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
96   Если (!ElementController)
98     Возвращает FReply::Unhandled()
101   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
102   Если (MouseEvent.IsLeftShiftDown())
104     Вызывает SelectionHandler->Multiselect(ElementController)
106   Иначе
106     Если (MouseEvent.IsControlDown())
108       Если (IsSelected())
110         Вызывает SelectionHandler->RemoveFromSelection(ElementController)
112       Иначе
114         Вызывает SelectionHandler->AddToSelection(ElementController)
117     Иначе
119       Если (!IsSelected() || !ElementControllerSpinBox->IsHovered())
121         Объявляет — constexpr bool bNotifySelectionChange = false;
122         Вызывает SelectionHandler->ClearSelection(bNotifySelectionChange)
123         Вызывает SelectionHandler->AddToSelection(ElementController)
127   Возвращает FReply::Handled() .PreventThrottling()
131 Возвращает FReply::Unhandled()
```

<a id="sym-865808"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 134 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsSelected() const
```

AST · строки 134–144

```
136 Объявляет — UDMXControlConsoleElementController* ElementController = GetElementController();
137 Если (ElementController && EditorModel.IsValid())
139   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
140   Возвращает SelectionHandler->IsSelected(ElementController)
143 Возвращает false
```

<a id="sym-865809"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 146 · function

```
float UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValue() const
```

AST · строки 146–157

```
148 Если (!ElementControllerModel.IsValid() || (ElementControllerModel->HasUniformDataType() && !ElementControllerModel->HasUniformValue()))
152   Возвращает 1.f
155 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel->GetElementController();
156 Возвращает ElementController ? ElementController->GetValue() : 1.f
```

<a id="sym-865810"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 159 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValueAsText() const
```

AST · строки 159–198

```
161 Если (!ElementControllerModel.IsValid())
163   Возвращает FText::GetEmpty()
166 Если (ElementControllerModel->HasUniformDataType() && !ElementControllerModel->HasUniformValue())
168   Возвращает FText::Format(LOCTEXT("MultipleValues", "Multiple{0}Values"), FText::FromString(LINE_TERMINATOR))
171 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel->GetElementController();
172 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
173 Если (!ElementController || !ControlConsoleEditorData)
175   Возвращает FText::GetEmpty()
178 Объявляет — float Value = 0.f;
179 Объявляет — const EDMXControlConsoleEditorValueType ValueType = ControlConsoleEditorData->GetValueType();
180 Если (ValueType == EDMXControlConsoleEditorValueType::DMX)
182   Записывает в Value значение ElementControllerModel->GetRelativeValue()
183   Если (ElementControllerModel->HasUniformDataType())
185     Возвращает FText::FromString(FString::FromInt(Value))
188 Иначе
188   Если (ValueType == EDMXControlConsoleEditorValueType::Physical)
190     Записывает в Value значение ElementControllerModel->GetPhysicalValue()
192   Иначе
194     Записывает в Value значение ElementController->GetValue()
197 Возвращает FText::FromString(FString::SanitizeFloat(Value, 2).Left(4))
```

<a id="sym-865811"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 200 · function

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMinValue() const
```

AST · строки 200–204

```
202 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
203 Возвращает ElementController ? ElementController->GetMinValue() : TOptional<float>()
```

<a id="sym-865812"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 206 · function

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMaxValue() const
```

AST · строки 206–210

```
208 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
209 Возвращает ElementController ? ElementController->GetMaxValue() : TOptional<float>()
```

<a id="sym-865813"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::HandleValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 212 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::HandleValueChanged(float NewValue)
```

AST · строки 212–271

```
214 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
215 Если (!ensureMsgf(ElementController, TEXT("Invalid element controller, cannot set element controller value correctly.")))
217   Завершает вызов без значения
220 Если (!ensureMsgf(ElementControllerSpinBox.IsValid(), TEXT("Invalid element controller widget, cannot set element contorller value correctly.")))
222   Завершает вызов без значения
225 Объявляет — const UDMXControlConsoleEditorData* EditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
226 Если (!ensureMsgf(EditorData, TEXT("Invalid control console editor data, cannot set element controller value correctly.")))
228   Завершает вызов без значения
231 Объявляет — const EDMXControlConsoleEditorControlMode ControlMode = EditorData->GetControlMode();
232 Объявляет — const float Range = ElementController->GetMaxValue() - ElementController->GetMinValue();
233 Объявляет — const float FaderSpinBoxValue = ElementControllerSpinBox->GetValue();
235 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
236 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedElementControllers = SelectionHandler->GetSelectedElementControllers();
237 Перебор — for (const TWeakObjectPtr<UObject>& SelectedElementControllerObject : SelectedElementControllers)
239   Объявляет — UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedElementControllerObject);
240   Если (!SelectedElementController || !SelectedElementController->IsMatchingFilter() || SelectedElementController->IsLocked())
244     Переходит к следующей итерации — continue;
247   Объявляет — const float SelectedElementControllerRange = SelectedElementController->GetMaxValue() - SelectedElementController->GetMinValue();
248   Объявляет — float SelectedElementControllerPercentage = 0.f;
249   Объявляет — float SelectedElementControllerValue = 0.f;
251   Если (ControlMode == EDMXControlConsoleEditorControlMode::Relative)
254     Записывает в SelectedElementControllerPercentage значение (NewValue - FaderSpinBoxValue) / Range
255     Записывает в SelectedElementControllerValue значение FMath::Clamp(SelectedElementController->GetValue() + SelectedElementControllerRange * SelectedElementControllerPercentage, 0.f, 1.f)
258   Иначе
258     Если (ControlMode == EDMXControlConsoleEditorControlMode::Absolute)
261       Записывает в SelectedElementControllerPercentage значение (NewValue - ElementController->GetMinValue()) / Range
262       Записывает в SelectedElementControllerValue значение SelectedElementController->GetMinValue() + SelectedElementControllerRange * SelectedElementControllerPercentage
264     Иначе
266       Вызывает checkf(0, TEXT("Undefined enum value"))
269   Вызывает SelectedElementController->SetValue(SelectedElementControllerValue)
```

<a id="sym-865814"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnBeginValueChange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 273 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnBeginValueChange()
```

AST · строки 273–282

```
275 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
276 Если (!ensureMsgf(ElementController, TEXT("Invalid element controller, cannot set element controller value correctly.")))
278   Завершает вызов без значения
281 Записывает в PreCommittedValue значение ElementController->GetValue()
```

<a id="sym-865815"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnValueCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 284 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 284–380

```
286 Объявляет — UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
287 Если (!ensureMsgf(ElementController, TEXT("Invalid element controller, cannot set element controller value correctly.")))
289   Завершает вызов без значения
292 Если (!ensureMsgf(ElementControllerSpinBox.IsValid(), TEXT("Invalid element controller widget, cannot set element controller value correctly.")))
294   Завершает вызов без значения
297 Объявляет — const UDMXControlConsoleEditorData* EditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
298 Если (!ensureMsgf(EditorData, TEXT("Invalid control console editor data, cannot set element controller value correctly.")))
300   Завершает вызов без значения
303 Объявляет — const FScopedTransaction FaderValueCommittedTransaction(LOCTEXT("FaderValueCommittedTransaction", "Edit Fader Value"));
305 Объявляет — const float Range = ElementController->GetMaxValue() - ElementController->GetMinValue();
306 Объявляет — const float ElementcontrollerSpinBoxValue = ElementControllerSpinBox->GetValue();
307 Объявляет — float PreCommittedPercentage = 0.f;
308 Объявляет — float Percentage = 0.f;
310 Объявляет — const EDMXControlConsoleEditorControlMode ControlMode = EditorData->GetControlMode();
311 Если (ControlMode == EDMXControlConsoleEditorControlMode::Relative)
314   Записывает в PreCommittedPercentage значение (PreCommittedValue - ElementcontrollerSpinBoxValue) / Range
315   Записывает в Percentage значение (NewValue - ElementcontrollerSpinBoxValue) / Range
317 Иначе
317   Если (ControlMode == EDMXControlConsoleEditorControlMode::Absolute)
320     Записывает в PreCommittedPercentage значение (PreCommittedValue - ElementController->GetMinValue()) / Range
321     Записывает в Percentage значение (NewValue - ElementController->GetMinValue()) / Range
323   Иначе
325     Вызывает checkf(0, TEXT("Undefined enum value"))
328 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
329 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedElementControllers = SelectionHandler->GetSelectedElementControllers();
330 Если (SelectedElementControllers.IsEmpty())
332   Вызывает SelectedElementControllers.Add(ElementController)
335 Перебор — for (const TWeakObjectPtr<UObject>& SelectedElementControllerObject : SelectedElementControllers)
337   Объявляет — UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedElementControllerObject);
338   Если (!SelectedElementController || !SelectedElementController->IsMatchingFilter() || SelectedElementController->IsLocked())
342     Переходит к следующей итерации — continue;
345   Объявляет — const float SelectedElementControllerRange = SelectedElementController->GetMaxValue() - SelectedElementController->GetMinValue();
346   Объявляет — float SelectedElementControllerPreCommittedValue = 0.f;
347   Объявляет — float SelectedElementControllerValue = 0.f;
349   Если (ControlMode == EDMXControlConsoleEditorControlMode::Relative)
351     Записывает в SelectedElementControllerPreCommittedValue значение FMath::Clamp(SelectedElementController->GetValue() + SelectedElementControllerRange * PreCommittedPercentage, 0.f, 1.f)
352     Записывает в SelectedElementControllerValue значение FMath::Clamp(SelectedElementController->GetValue() + SelectedElementControllerRange * Percentage, 0.f, 1.f)
354   Иначе
354     Если (ControlMode == EDMXControlConsoleEditorControlMode::Absolute)
356       Записывает в SelectedElementControllerPreCommittedValue значение SelectedElementController->GetMinValue() + SelectedElementControllerRange * PreCommittedPercentage
357       Записывает в SelectedElementControllerValue значение SelectedElementController->GetMinValue() + SelectedElementControllerRange * Percentage
359     Иначе
361       Вызывает checkf(0, TEXT("Undefined enum value"))
365   Вызывает SelectedElementController->SetValue(SelectedElementControllerPreCommittedValue)
368   Перебор — for (UDMXControlConsoleFaderBase* Fader : SelectedElementController->GetFaders())
370     Если (Fader)
372       Вызывает Fader->Modify()
376   Вызывает SelectedElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetValuePropertyName()))
377   Вызывает SelectedElementController->SetValue(SelectedElementControllerValue)
378   Вызывает SelectedElementController->PostEditChange()
```

<a id="sym-865816"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsElementControllerSpinBoxActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 382 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsElementControllerSpinBoxActive() const
```

AST · строки 382–387

```
384 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
385 Объявляет — const bool bIsControllerEnabled = ElementController && ElementController->GetEnabledState() == ECheckBoxState::Checked;
386 Возвращает bIsControllerEnabled
```

<a id="sym-865817"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetToolTipText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 389 · function

```
FText UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetToolTipText() const
```

AST · строки 389–402

```
391 Объявляет — const UDMXControlConsoleElementController* ElementController = GetElementController();
392 Если (ElementController)
394   Объявляет — const FString& ElementControllerName = ElementController->GetUserName();
395   Объявляет — const FString ElementControllerValueAsString = FString::SanitizeFloat(ElementController->GetValue());
396   Объявляет — const FString ElementControllerMaxValueAsString = FString::SanitizeFloat(ElementController->GetMaxValue());
397   Объявляет — const FString ToolTipString = FString::Format(TEXT("{0}{1}/{2}"), { ElementControllerName + LINE_TERMINATOR, ElementControllerValueAsString, ElementControllerMaxValueAsString });
398   Возвращает FText::FromString(ToolTipString)
401 Возвращает FText::GetEmpty()
```

<a id="sym-865818"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetSpinBoxBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.cpp, строка 404 · function

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetSpinBoxBorderImage() const
```

AST · строки 404–429

```
406 Объявляет — const UDMXControlConsoleElementController* ElementController = ElementControllerModel.IsValid() ? ElementControllerModel->GetElementController() : nullptr;
407 Если (!ElementController)
409   Возвращает nullptr
412 Объявляет — const bool bIsControllerEnabled = ElementController->GetEnabledState() == ECheckBoxState::Checked;
413 Если (ElementControllerModel->IsLocked() || !bIsControllerEnabled)
415   Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.DefaultBrush")
418 Если (IsHovered() || IsSelected())
420   Возвращает ElementControllerModel->HasSingleElement() ? FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.SpinBoxBorder_SingleHovered") : FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.SpinBoxBorder_MultiHovered")
425 Иначе
427   Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.Rounded.SpinBoxBorder")
```

<a id="sym-865819"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 22 · function

```
UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorSpinBoxController)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-865820"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 25 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-865821"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 31 · prototype

```
UDMXControlConsoleElementController * UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetElementController() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865805)

Комментарий исходника

```
Gets the element controller this widget is based on
```

<a id="sym-865822"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::CommitValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 34 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-0866.md#sym-865806)

Комментарий исходника

```
Manually commits the given value
```

<a id="sym-865823"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 38 · prototype

```
FReply UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865807)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-865824"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 43 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsSelected() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865808)

Комментарий исходника

```
True if the element controller is selected
```

<a id="sym-865825"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 46 · prototype

```
float UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValue() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865809)

Комментарий исходника

```
Gets the element controller value
```

<a id="sym-865826"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 49 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865810)

Комментарий исходника

```
Returns the element controller value as text
```

<a id="sym-865827"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 52 · prototype

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMinValue() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865811)

Комментарий исходника

```
Gets the element controller minimum value
```

<a id="sym-865828"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 55 · prototype

```
TOptional<float> UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetMaxValue() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865812)

Комментарий исходника

```
Gets the element controller maximum value
```

<a id="sym-865829"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::HandleValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 58 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::HandleValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0866.md#sym-865813)

Комментарий исходника

```
Handles when the user changes the element controller value
```

<a id="sym-865830"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnBeginValueChange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 61 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnBeginValueChange()
```

[Разбор связанной реализации](symbols-0866.md#sym-865814)

Комментарий исходника

```
Called before the element controller value starts to change
```

<a id="sym-865831"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnValueCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 64 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::OnValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0866.md#sym-865815)

Комментарий исходника

```
Called when a new element controller value is committed
```

<a id="sym-865832"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsElementControllerSpinBoxActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 67 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::IsElementControllerSpinBoxActive() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865816)

Комментарий исходника

```
Gets wheter the ElementControllerSpinBox widget should be active or not
```

<a id="sym-865833"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetToolTipText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 70 · prototype

```
FText UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865817)

Комментарий исходника

```
Returns the element controller parameters as tooltip text
```

<a id="sym-865834"></a>

## UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetSpinBoxBorderImage

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxController.h, строка 73 · prototype

```
const FSlateBrush * UE::DMX::Private::SDMXControlConsoleEditorSpinBoxController::GetSpinBoxBorderImage() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865818)

Комментарий исходника

```
Changes the spin box background color on hover
```

<a id="sym-865835"></a>

## UE::DMX::Private::SpinBoxVertComputeExponentSliderFraction

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.cpp, строка 8 · function

```
float UE::DMX::Private::SpinBoxVertComputeExponentSliderFraction(float FractionFilled,float StartFractionFilled,float SliderExponent)
```

AST · строки 8–23

```
10 Если (FractionFilled <= StartFractionFilled)
12   Объявляет — float DeltaFraction = (StartFractionFilled - FractionFilled) / StartFractionFilled;
13   Объявляет — float LeftFractionFilled = 1.0f - FMath::Pow(1.0f - DeltaFraction, SliderExponent);
14   Записывает в FractionFilled значение StartFractionFilled - (StartFractionFilled * LeftFractionFilled)
16 Иначе
18   Объявляет — float DeltaFraction = (FractionFilled - StartFractionFilled) / (1.0f - StartFractionFilled);
19   Объявляет — float RightFractionFilled = 1.0f - FMath::Pow(1.0f - DeltaFraction, SliderExponent);
20   Записывает в FractionFilled значение StartFractionFilled + (1.0f - StartFractionFilled) * RightFractionFilled
22 Возвращает FractionFilled
```

<a id="sym-865836"></a>

## UE::DMX::Private::SpinBoxVertComputeExponentSliderFraction

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 51 · prototype

```
float UE::DMX::Private::SpinBoxVertComputeExponentSliderFraction(float FractionFilled,float StartFractionFilled,float SliderExponent)
```

[Разбор связанной реализации](symbols-0866.md#sym-865835)

<a id="sym-865837"></a>

## SDMXControlConsoleEditorSpinBoxVertical::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 67 · prototype

```
SDMXControlConsoleEditorSpinBoxVertical::DECLARE_DELEGATE_OneParam(FOnValueChanged,NumericType)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-865838"></a>

## SDMXControlConsoleEditorSpinBoxVertical::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 70 · prototype

```
SDMXControlConsoleEditorSpinBoxVertical::DECLARE_DELEGATE_TwoParams(FOnValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-865839"></a>

## SDMXControlConsoleEditorSpinBoxVertical::DECLARE_DELEGATE_FourParams

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 73 · prototype

```
SDMXControlConsoleEditorSpinBoxVertical::DECLARE_DELEGATE_FourParams(FOnDynamicSliderMinMaxValueChanged,NumericType,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDynamicSliderMinMaxValueChanged,NumericType,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-865840"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 75 · function

```
SDMXControlConsoleEditorSpinBoxVertical::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorSpinBoxVertical<NumericType>)
```

AST · строки 75–94

```
76 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) , _Value(0) , _MinValue(0) , _MaxValue(10) , _Delta(0) , _ShiftMultiplier(10.f) , _CtrlMultiplier(0.1f) , _IsActive(true) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _SliderExponent(1) , _Font( FCoreStyle::Get().GetFontStyle( TEXT( "NormalFont" ) ) ) , _ContentPadding( FMargin( 2.0f, 1.0f) ) , _OnValueChanged() , _OnValueCommitted() , _ClearKeyboardFocusOnCommit( false ) , _SelectAllTextOnCommit( true ) , _MinDesiredWidth(0.0f)
94 Пустое тело функции.
```

<a id="sym-865841"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 97 · function

```
SDMXControlConsoleEditorSpinBoxVertical::SLATE_STYLE_ARGUMENT(FSpinBoxStyle,Style)
```

Границы Ctags · строки 97–268

```
168 Вызывает check(InArgs._Style)
170 Записывает в Style значение InArgs._Style
172 Вызывает SetForegroundColor(InArgs._Style->ForegroundColor)
173 Записывает в Interface значение InArgs._TypeInterface.IsValid() ? InArgs._TypeInterface : MakeShared<TDefaultNumericTypeInterface<NumericType>>()
175 Записывает в ValueAttribute значение InArgs._Value
176 Записывает в OnValueChanged значение InArgs._OnValueChanged
177 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
178 Записывает в OnBeginSliderMovement значение InArgs._OnBeginSliderMovement
179 Записывает в OnEndSliderMovement значение InArgs._OnEndSliderMovement
180 Записывает в MinDesiredWidth значение InArgs._MinDesiredWidth
182 Записывает в MinValue значение InArgs._MinValue
183 Записывает в MaxValue значение InArgs._MaxValue
184 Записывает в MinSliderValue значение (InArgs._MinSliderValue.Get().IsSet()) ? InArgs._MinSliderValue : MinValue
185 Записывает в MaxSliderValue значение (InArgs._MaxSliderValue.Get().IsSet()) ? InArgs._MaxSliderValue : MaxValue
187 Записывает в IsActive значение InArgs._IsActive
188 Записывает в SupportDynamicSliderMaxValue значение InArgs._SupportDynamicSliderMaxValue
189 Записывает в SupportDynamicSliderMinValue значение InArgs._SupportDynamicSliderMinValue
190 Записывает в ValueText значение InArgs._ValueText
192 Записывает в OnDynamicSliderMaxValueChanged значение InArgs._OnDynamicSliderMaxValueChanged
193 Записывает в OnDynamicSliderMinValueChanged значение InArgs._OnDynamicSliderMinValueChanged
196 Объявляет — NumericType CurrentMaxValue = GetMaxValue();
197 Объявляет — NumericType CurrentMinValue = GetMinValue();
199 Если (SupportDynamicSliderMaxValue.Get() && ValueAttribute.Get() > GetMaxSliderValue())
201   Вызывает ApplySliderMaxValueChanged(ValueAttribute.Get() - GetMaxSliderValue(), true)
203 Иначе
203   Если (SupportDynamicSliderMinValue.Get() && ValueAttribute.Get() < GetMinSliderValue())
205     Вызывает ApplySliderMinValueChanged(ValueAttribute.Get() - GetMinSliderValue(), true)
208 Вызывает UpdateIsSpinRangeUnlimited()
210 Записывает в SliderExponent значение InArgs._SliderExponent
212 Записывает в SliderExponentNeutralValue значение InArgs._SliderExponentNeutralValue
214 Записывает в DistanceDragged значение 0.0f
215 Записывает в PreDragValue значение 0
217 Записывает в Delta значение InArgs._Delta
218 Записывает в ShiftMultiplier значение InArgs._ShiftMultiplier
219 Записывает в CtrlMultiplier значение InArgs._CtrlMultiplier
220 Записывает в LinearDeltaSensitivity значение InArgs._LinearDeltaSensitivity
222 Записывает в BackgroundHoveredBrush значение &InArgs._Style->HoveredBackgroundBrush
223 Записывает в BackgroundBrush значение &InArgs._Style->BackgroundBrush
224 Записывает в ActiveFillBrush значение &InArgs._Style->ActiveFillBrush
225 Записывает в InactiveFillBrush значение &InArgs._Style->InactiveFillBrush
226 Объявляет — const FMargin& TextMargin = InArgs._Style->TextPadding;
228 Записывает в bDragging значение false
229 Записывает в PointerDraggingSliderIndex значение INDEX_NONE
231 Записывает в CachedExternalValue значение ValueAttribute.Get()
232 Записывает в InternalValue значение ValueAttribute.Get()
234 Записывает в bIsTextChanging значение false
236 Операция — this->ChildSlot .Padding( InArgs._ContentPadding ) [ SNew(SBox) .HeightOverride(150) .WidthOverride(25) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 70, 0, 70 ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(TextBlock, STextBlock) .Font(InArgs._Font) .ColorAndOpacity(FSlateColor(FColor::FromHex("d5d6d8"))) .Text(this, &SDMXControlConsoleEditorSpinBoxVertical<NumericType>::GetValueAsText) .MinDesiredWidth(this, &SDMXControlConsoleEditorSpinBoxVertical<NumericType>::GetTextMinDesiredWidth) .Justification(InArgs._Justification) ] ] ] ]
```

<a id="sym-865842"></a>

## SDMXControlConsoleEditorSpinBoxVertical::OnPaint

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 270 · function

```
int32 SDMXControlConsoleEditorSpinBoxVertical::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 270–338

```
272 Объявляет — const bool bActiveFeedback = IsActive.Get() && (IsEnabled() || bDragging);
274 Объявляет — const FSlateBrush* BackgroundImage = bActiveFeedback ? BackgroundHoveredBrush : BackgroundBrush;
278 Объявляет — const FSlateBrush* FillImage = bActiveFeedback ? ActiveFillBrush : InactiveFillBrush;
282 Объявляет — const int32 BackgroundLayer = LayerId;
284 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
285 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
287 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, BackgroundLayer, AllottedGeometry.ToPaintGeometry(), BackgroundImage, DrawEffects, BackgroundImage->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
296 Объявляет — const int32 FilledLayer = BackgroundLayer + 1;
299 Если (!bUnlimitedSpinRange)
301   Объявляет — NumericType Value = ValueAttribute.Get();
302   Объявляет — NumericType CurrentDelta = Delta.Get();
303   Если (CurrentDelta != NumericType())
305     Записывает в Value значение FMath::GridSnap(Value, CurrentDelta)
308   Объявляет — float FractionFilled = Fraction((double)Value, (double)GetMinSliderValue(), (double)GetMaxSliderValue());
309   Объявляет — const float CachedSliderExponent = SliderExponent.Get();
310   Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.f))
312     Если (SliderExponentNeutralValue.IsSet() && SliderExponentNeutralValue.Get() > GetMinSliderValue() && SliderExponentNeutralValue.Get() < GetMaxSliderValue())
315       Объявляет — float StartFractionFilled = Fraction((double)SliderExponentNeutralValue.Get(), (double)GetMinSliderValue(), (double)GetMaxSliderValue());
317       Объявляет — using namespace UE::DMX::Private;
318       Записывает в FractionFilled значение SpinBoxVertComputeExponentSliderFraction(FractionFilled, StartFractionFilled, CachedSliderExponent)
320     Иначе
322       Записывает в FractionFilled значение 1.0f - FMath::Pow(1.0f - FractionFilled, CachedSliderExponent)
325   Объявляет — const FVector2D FillSize(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y * FractionFilled);
327   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, FilledLayer, AllottedGeometry.ToPaintGeometry(FillSize, FSlateLayoutTransform(AllottedGeometry.GetLocalSize() - FillSize)), FillImage, DrawEffects, FillImage->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
337 Возвращает FMath::Max(FilledLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, FilledLayer, InWidgetStyle, bEnabled))
```

<a id="sym-865843"></a>

## SDMXControlConsoleEditorSpinBoxVertical::CommitWithMultiplier

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 340 · function

```
const bool SDMXControlConsoleEditorSpinBoxVertical::CommitWithMultiplier(const FPointerEvent & MouseEvent)
```

AST · строки 340–343

```
342 Возвращает MouseEvent.IsShiftDown() || MouseEvent.IsControlDown()
```

<a id="sym-865844"></a>

## SDMXControlConsoleEditorSpinBoxVertical::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 352 · function

```
FReply SDMXControlConsoleEditorSpinBoxVertical::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 352–368

```
354 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && PointerDraggingSliderIndex == INDEX_NONE )
356   Записывает в DistanceDragged значение 0
357   Записывает в InternalValue значение ValueAttribute.Get()
358   Записывает в PreDragValue значение InternalValue
359   Записывает в PointerDraggingSliderIndex значение MouseEvent.GetPointerIndex()
360   Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition().IntPoint()
364 Возвращает FReply::Unhandled() .CaptureMouse(SharedThis(this)) .UseHighPrecisionMouseMovement(SharedThis(this)) .SetUserFocus(SharedThis(this), EFocusCause::Mouse)
```

<a id="sym-865845"></a>

## SDMXControlConsoleEditorSpinBoxVertical::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 377 · function

```
FReply SDMXControlConsoleEditorSpinBoxVertical::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 377–415

```
379 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && PointerDraggingSliderIndex == MouseEvent.GetPointerIndex() )
381   Если (!this->HasMouseCapture())
384     Записывает в bDragging значение false
385     Записывает в PointerDraggingSliderIndex значение INDEX_NONE
387     Возвращает FReply::Unhandled()
390   Если ( bDragging )
392     Объявляет — NumericType CurrentDelta = Delta.Get();
393     Если (CurrentDelta != 0 && !CommitWithMultiplier(MouseEvent))
395       Записывает в InternalValue значение Snap(InternalValue, CurrentDelta)
398     Вызывает NotifyValueCommitted()
401   Записывает в bDragging значение false
402   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
404   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
406   Если ( !MouseEvent.IsTouchEvent() )
408     Вызывает Reply.SetMousePos(CachedMousePosition)
411   Возвращает Reply
414 Возвращает FReply::Unhandled()
```

<a id="sym-865846"></a>

## SDMXControlConsoleEditorSpinBoxVertical::ApplySliderMaxValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 417 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::ApplySliderMaxValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfHigher)
```

AST · строки 417–442

```
419 Вызывает check(SupportDynamicSliderMaxValue.Get())
421 Объявляет — NumericType NewMaxSliderValue = TNumericLimits<NumericType>::Min();
423 Если (MaxSliderValue.IsSet() && MaxSliderValue.Get().IsSet())
425   Записывает в NewMaxSliderValue значение GetMaxSliderValue()
427   Если ((NewMaxSliderValue + SliderDeltaToAdd > GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
429     Обновляет NewMaxSliderValue операцией += с SliderDeltaToAdd
431     Если (!MaxSliderValue.IsBound())
433       Вызывает SetMaxSliderValue(NewMaxSliderValue)
438 Если (OnDynamicSliderMaxValueChanged.IsBound())
440   Вызывает OnDynamicSliderMaxValueChanged.Execute(NewMaxSliderValue, TWeakPtr<SWidget>(AsShared()), true, UpdateOnlyIfHigher)
```

<a id="sym-865847"></a>

## SDMXControlConsoleEditorSpinBoxVertical::ApplySliderMinValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 444 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::ApplySliderMinValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfLower)
```

AST · строки 444–469

```
446 Вызывает check(SupportDynamicSliderMaxValue.Get())
448 Объявляет — NumericType NewMinSliderValue = TNumericLimits<NumericType>::Min();
450 Если (MinSliderValue.IsSet() && MinSliderValue.Get().IsSet())
452   Записывает в NewMinSliderValue значение GetMinSliderValue()
454   Если ((NewMinSliderValue + SliderDeltaToAdd < GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
456     Обновляет NewMinSliderValue операцией += с SliderDeltaToAdd
458     Если (!MinSliderValue.IsBound())
460       Вызывает SetMinSliderValue(NewMinSliderValue)
465 Если (OnDynamicSliderMinValueChanged.IsBound())
467   Вызывает OnDynamicSliderMinValueChanged.Execute(NewMinSliderValue, TWeakPtr<SWidget>(AsShared()), true, UpdateOnlyIfLower)
```

<a id="sym-865848"></a>

## SDMXControlConsoleEditorSpinBoxVertical::OnMouseMove

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 478 · function

```
FReply SDMXControlConsoleEditorSpinBoxVertical::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 478–625

```
480 Если ( PointerDraggingSliderIndex == MouseEvent.GetPointerIndex() )
482   Если (!this->HasMouseCapture())
485     Записывает в bDragging значение false
486     Записывает в PointerDraggingSliderIndex значение INDEX_NONE
488     Возвращает FReply::Unhandled()
491   Если (!bDragging)
493     Обновляет DistanceDragged операцией += с FMath::Abs(MouseEvent.GetCursorDelta().Y)
494     Если ( DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance() )
496       Записывает в bDragging значение true
497       Вызывает OnBeginSliderMovement.ExecuteIfBound()
501     Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition().IntPoint()
503   Иначе
505     Объявляет — double NewValue = 0;
510     Объявляет — const float MinSliderWidth = 100.f;
511     Объявляет — float SliderWidthInSlateUnits = FMath::Max(MyGeometry.GetDrawSize().X, MinSliderWidth);
513     Если (MouseEvent.IsAltDown())
515       Объявляет — float DeltaToAdd = MouseEvent.GetCursorDelta().Y / SliderWidthInSlateUnits;
517       Если (SupportDynamicSliderMaxValue.Get() && InternalValue == GetMaxSliderValue())
519         Объявляет — constexpr bool bUpdateOnlyIfHigher = false;
520         Вызывает ApplySliderMaxValueChanged(DeltaToAdd, bUpdateOnlyIfHigher)
522       Иначе
522         Если (SupportDynamicSliderMinValue.Get() && InternalValue == GetMinSliderValue())
524           Объявляет — constexpr bool bUpdateOnlyIfLower = false;
525           Вызывает ApplySliderMinValueChanged(DeltaToAdd, bUpdateOnlyIfLower)
529     Объявляет — ECommitMethod CommitMethod = CommittedViaSpin;
531     Объявляет — const bool bIsSmallStep = (GetMaxSliderValue() - GetMinSliderValue()) <= 10.0;
532     Объявляет — double Step = bIsSmallStep ? 0.1 : 1.0;
534     Если (MouseEvent.IsControlDown())
536       Обновляет Step операцией *= с CtrlMultiplier.Get()
537       Записывает в CommitMethod значение CommittedViaSpinMultiplier
539     Иначе
539       Если (MouseEvent.IsShiftDown())
541         Обновляет Step операцией *= с ShiftMultiplier.Get()
542         Записывает в CommitMethod значение CommittedViaSpinMultiplier
546     Если ( !bUnlimitedSpinRange)
548       Объявляет — bool HasValidExponentNeutralValue = SliderExponentNeutralValue.IsSet() && SliderExponentNeutralValue.Get() > GetMinSliderValue() && SliderExponentNeutralValue.Get() < GetMaxSliderValue();
550       Объявляет — const float CachedSliderExponent = SliderExponent.Get();
552       Объявляет — float FractionFilled = Fraction(InternalValue, GetMinSliderValue(), GetMaxSliderValue());
554       Если (CachedSliderExponent != 1)
556         Если (HasValidExponentNeutralValue)
559           Объявляет — float StartFractionFilled = Fraction(SliderExponentNeutralValue.Get(), GetMinSliderValue(), GetMaxSliderValue());
561           Объявляет — using namespace UE::DMX::Private;
562           Записывает в FractionFilled значение SpinBoxVertComputeExponentSliderFraction(FractionFilled, StartFractionFilled, CachedSliderExponent)
564         Иначе
566           Записывает в FractionFilled значение 1.0f - FMath::Pow( 1.0f - FractionFilled, CachedSliderExponent)
569       Обновляет FractionFilled операцией *= с SliderWidthInSlateUnits
572       Обновляет FractionFilled операцией -= с MouseEvent.GetCursorDelta().Y * Step
575       Записывает в FractionFilled значение FMath::Clamp(FractionFilled, 0.0f, SliderWidthInSlateUnits)
578       Объявляет — float Percent = FMath::Clamp(FractionFilled / SliderWidthInSlateUnits, 0.0f, 1.0f);
579       Если (CachedSliderExponent != 1)
582         Если (HasValidExponentNeutralValue)
585           Объявляет — float StartFractionFilled = Fraction(SliderExponentNeutralValue.Get(), GetMinSliderValue(), GetMaxSliderValue());
587           Объявляет — using namespace UE::DMX::Private;
588           Записывает в Percent значение SpinBoxVertComputeExponentSliderFraction(Percent, StartFractionFilled, 1.0/CachedSliderExponent)
590         Иначе
592           Записывает в Percent значение 1.0f - FMath::Pow(1.0f - Percent, 1.0f / CachedSliderExponent)
598       Записывает в NewValue значение FMath::LerpStable<double>(GetMinSliderValue(), GetMaxSliderValue(), Percent)
600     Иначе
603       Объявляет — const float Sign = (MouseEvent.GetCursorDelta().Y > 0) ? 1.f : -1.f;
605       Если (LinearDeltaSensitivity.IsSet() && Delta.IsSet() && Delta.Get() > 0)
607         Объявляет — const float MouseDelta = FMath::Abs(MouseEvent.GetCursorDelta().Y / LinearDeltaSensitivity.Get());
608         Записывает в NewValue значение InternalValue + (Sign * MouseDelta * FMath::Pow(Delta.Get(), SliderExponent.Get())) * Step
610       Иначе
612         Объявляет — const float MouseDelta = FMath::Abs(MouseEvent.GetCursorDelta().Y / SliderWidthInSlateUnits);
613         Объявляет — const double CurrentValue = FMath::Clamp<double>(FMath::Abs(InternalValue),1.0,TNumericLimits<NumericType>::Max());
614         Записывает в NewValue значение InternalValue + (Sign * MouseDelta * FMath::Pow(CurrentValue, static_cast<double>(SliderExponent.Get()))) * Step
618     Вызывает CommitValue( NewValue, CommitMethod, ETextCommit::OnEnter )
621   Возвращает FReply::Handled()
624 Возвращает FReply::Unhandled()
```

<a id="sym-865849"></a>

## SDMXControlConsoleEditorSpinBoxVertical::OnCursorQuery

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 627 · function

```
FCursorReply SDMXControlConsoleEditorSpinBoxVertical::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 627–632

```
629 Возвращает bDragging ? FCursorReply::Cursor( EMouseCursor::None ) : FCursorReply::Cursor( EMouseCursor::ResizeUpDown )
```

<a id="sym-865850"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 634 · function

```
bool SDMXControlConsoleEditorSpinBoxVertical::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 634–638

```
637 Возвращает true
```

<a id="sym-865851"></a>

## SDMXControlConsoleEditorSpinBoxVertical::OnKeyDown

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 640 · function

```
FReply SDMXControlConsoleEditorSpinBoxVertical::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 640–668

```
642 Объявляет — const FKey Key = InKeyEvent.GetKey();
643 Если ( Key == EKeys::Escape && HasMouseCapture())
645   Записывает в bDragging значение false
646   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
648   Записывает в InternalValue значение PreDragValue
649   Вызывает NotifyValueCommitted()
650   Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(CachedMousePosition)
652 Иначе
652   Если ( Key == EKeys::Up || Key == EKeys::Right )
654     Записывает в InternalValue значение ValueAttribute.Get()
655     Вызывает CommitValue( InternalValue + Delta.Get(), CommittedViaArrowKey, ETextCommit::OnEnter )
656     Возвращает FReply::Handled()
658   Иначе
658     Если ( Key == EKeys::Down || Key == EKeys::Left )
660       Записывает в InternalValue значение ValueAttribute.Get()
661       Вызывает CommitValue( InternalValue - Delta.Get(), CommittedViaArrowKey, ETextCommit::OnEnter )
662       Возвращает FReply::Handled()
664     Иначе
666       Возвращает FReply::Unhandled()
```

<a id="sym-865852"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetValueAttribute

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 671 · function

```
TAttribute<NumericType> SDMXControlConsoleEditorSpinBoxVertical::GetValueAttribute() const
```

AST · строки 671–671

```
671 Возвращает ValueAttribute
```

<a id="sym-865853"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 674 · function

```
float SDMXControlConsoleEditorSpinBoxVertical::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–674

```
674 Возвращает ValueAttribute.Get()
```

<a id="sym-865854"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 675 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetValue(const TAttribute<NumericType> & InValueAttribute)
```

AST · строки 675–679

```
677 Записывает в ValueAttribute значение InValueAttribute
678 Вызывает CommitValue(InValueAttribute.Get(), ECommitMethod::CommittedViaTypeIn, ETextCommit::Default)
```

<a id="sym-865855"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 682 · function

```
NumericType SDMXControlConsoleEditorSpinBoxVertical::GetMinValue() const
```

AST · строки 682–682

```
682 Возвращает MinValue.Get().Get(TNumericLimits<NumericType>::Lowest())
```

<a id="sym-865856"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 683 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetMinValue(const TAttribute<TOptional<NumericType>> & InMinValue)
```

AST · строки 683–687

```
685 Записывает в MinValue значение InMinValue
686 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-865857"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 690 · function

```
NumericType SDMXControlConsoleEditorSpinBoxVertical::GetMaxValue() const
```

AST · строки 690–690

```
690 Возвращает MaxValue.Get().Get(TNumericLimits<NumericType>::Max())
```

<a id="sym-865858"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 691 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetMaxValue(const TAttribute<TOptional<NumericType>> & InMaxValue)
```

AST · строки 691–695

```
693 Записывает в MaxValue значение InMaxValue
694 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-865859"></a>

## SDMXControlConsoleEditorSpinBoxVertical::IsMinSliderValueBound

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 698 · function

```
bool SDMXControlConsoleEditorSpinBoxVertical::IsMinSliderValueBound() const
```

Возвращает результат MinSliderValue.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–698

```
698 Возвращает MinSliderValue.IsBound()
```

<a id="sym-865860"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetMinSliderValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 700 · function

```
NumericType SDMXControlConsoleEditorSpinBoxVertical::GetMinSliderValue() const
```

AST · строки 700–700

```
700 Возвращает MinSliderValue.Get().Get(TNumericLimits<NumericType>::Lowest())
```

<a id="sym-865861"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetMinSliderValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 701 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetMinSliderValue(const TAttribute<TOptional<NumericType>> & InMinSliderValue)
```

AST · строки 701–705

```
703 Записывает в MinSliderValue значение (InMinSliderValue.Get().IsSet()) ? InMinSliderValue : MinValue
704 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-865862"></a>

## SDMXControlConsoleEditorSpinBoxVertical::IsMaxSliderValueBound

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 708 · function

```
bool SDMXControlConsoleEditorSpinBoxVertical::IsMaxSliderValueBound() const
```

Возвращает результат MaxSliderValue.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–708

```
708 Возвращает MaxSliderValue.IsBound()
```

<a id="sym-865863"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetMaxSliderValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 710 · function

```
NumericType SDMXControlConsoleEditorSpinBoxVertical::GetMaxSliderValue() const
```

AST · строки 710–710

```
710 Возвращает MaxSliderValue.Get().Get(TNumericLimits<NumericType>::Max())
```

<a id="sym-865864"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetMaxSliderValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 711 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetMaxSliderValue(const TAttribute<TOptional<NumericType>> & InMaxSliderValue)
```

AST · строки 711–715

```
713 Записывает в MaxSliderValue значение (InMaxSliderValue.Get().IsSet()) ? InMaxSliderValue : MaxValue
713 Операция — ;
714 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-865865"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetDelta

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 718 · function

```
NumericType SDMXControlConsoleEditorSpinBoxVertical::GetDelta() const
```

Возвращает результат Delta.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–718

```
718 Возвращает Delta.Get()
```

<a id="sym-865866"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetDelta

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 719 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetDelta(NumericType InDelta)
```

Передаёт управление Delta.Set с аргументами  InDelta . Сам вызов записан как отдельная инструкция.

AST · строки 719–719

```
719 Вызывает Delta.Set( InDelta )
```

<a id="sym-865867"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetSliderExponent

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 722 · function

```
float SDMXControlConsoleEditorSpinBoxVertical::GetSliderExponent() const
```

Возвращает результат SliderExponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–722

```
722 Возвращает SliderExponent.Get()
```

<a id="sym-865868"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetSliderExponent

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 723 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetSliderExponent(const TAttribute<float> & InSliderExponent)
```

Выполняет присваивание SliderExponent из InSliderExponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 723–723

```
723 Записывает в SliderExponent значение InSliderExponent
```

<a id="sym-865869"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetMinDesiredWidth

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 726 · function

```
float SDMXControlConsoleEditorSpinBoxVertical::GetMinDesiredWidth() const
```

Возвращает результат SliderExponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает SliderExponent.Get()
```

<a id="sym-865870"></a>

## SDMXControlConsoleEditorSpinBoxVertical::SetMinDesiredWidth

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 727 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::SetMinDesiredWidth(const TAttribute<float> & InMinDesiredWidth)
```

Выполняет присваивание MinDesiredWidth из InMinDesiredWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 727–727

```
727 Записывает в MinDesiredWidth значение InMinDesiredWidth
```

<a id="sym-865871"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetValueAsString

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 731 · function

```
FString SDMXControlConsoleEditorSpinBoxVertical::GetValueAsString() const
```

AST · строки 731–734

```
733 Возвращает Interface->ToString(ValueAttribute.Get())
```

<a id="sym-865872"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetValueAsText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 737 · function

```
FText SDMXControlConsoleEditorSpinBoxVertical::GetValueAsText() const
```

AST · строки 737–740

```
739 Возвращает ValueText.IsSet() ? ValueText.Get() : FText::FromString(GetValueAsString())
```

<a id="sym-865873"></a>

## SDMXControlConsoleEditorSpinBoxVertical::TextField_OnTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 747 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::TextField_OnTextChanged(const FText & NewText)
```

AST · строки 747–766

```
749 Если (!bIsTextChanging)
751   Объявляет — TGuardValue<bool> TextChangedGuard(bIsTextChanging, true);
754   Объявляет — FString Data = NewText.ToString();
755   Объявляет — int32 NumValidChars = Data.Len();
757   Цикл — for (int32 Index = 0; Index < Data.Len(); ++Index)
759     Если (!Interface->IsCharacterValid(Data[Index]))
761       Записывает в NumValidChars значение Index
762       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-865874"></a>

## SDMXControlConsoleEditorSpinBoxVertical::CommitValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 784 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::CommitValue(double NewValue,ECommitMethod CommitMethod,ETextCommit::Type OriginalCommitInfo)
```

AST · строки 784–849

```
786 Если ( CommitMethod == CommittedViaSpin || CommitMethod == CommittedViaArrowKey )
788   Записывает в NewValue значение FMath::Clamp<double>( NewValue, GetMinSliderValue(), GetMaxSliderValue() )
791 Записывает в NewValue значение FMath::Clamp<double>( NewValue, GetMinValue(), GetMaxValue() )
793 Если ( !ValueAttribute.IsBound() )
795   Вызывает ValueAttribute.Set( RoundIfIntegerValue( NewValue ) )
798 Объявляет — auto CurrentValue = ValueAttribute.Get();
801 Если (CommitMethod == CommittedViaSpin)
804   Если (CurrentValue != CachedExternalValue)
806     Записывает в NewValue значение CurrentValue
811 Записывает в InternalValue значение NewValue
814 Если ( CommitMethod == CommittedViaSpin || CommitMethod == CommittedViaArrowKey )
816   Объявляет — NumericType CurrentDelta = Delta.Get();
817   Если ( CurrentDelta != 0 )
819     Записывает в NewValue значение Snap(NewValue, CurrentDelta)
824 Если (SupportDynamicSliderMaxValue.Get() && ValueAttribute.Get() > GetMaxSliderValue())
826   Вызывает ApplySliderMaxValueChanged(ValueAttribute.Get() - GetMaxSliderValue(), true)
828 Иначе
828   Если (SupportDynamicSliderMinValue.Get() && ValueAttribute.Get() < GetMinSliderValue())
830     Вызывает ApplySliderMinValueChanged(ValueAttribute.Get() - GetMinSliderValue(), true)
833 Если ( CommitMethod == CommittedViaTypeIn || CommitMethod == CommittedViaArrowKey )
835   Вызывает OnValueCommitted.ExecuteIfBound( RoundIfIntegerValue( NewValue ), OriginalCommitInfo )
838 Вызывает OnValueChanged.ExecuteIfBound( RoundIfIntegerValue( NewValue ) )
841 Записывает в CachedExternalValue значение ValueAttribute.Get()
844 Если ( !this->HasMouseCapture() )
846   Записывает в bDragging значение false
847   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
```

<a id="sym-865875"></a>

## SDMXControlConsoleEditorSpinBoxVertical::NotifyValueCommitted

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 851 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::NotifyValueCommitted() const
```

AST · строки 851–858

```
855 Объявляет — const auto CurrentValue = RoundIfIntegerValue( InternalValue );
856 Вызывает OnValueCommitted.ExecuteIfBound( CurrentValue, ETextCommit::OnEnter )
857 Вызывает OnEndSliderMovement.ExecuteIfBound( CurrentValue )
```

<a id="sym-865876"></a>

## SDMXControlConsoleEditorSpinBoxVertical::Fraction

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 861 · function

```
float SDMXControlConsoleEditorSpinBoxVertical::Fraction(double InValue,NumericType InMinValue,NumericType InMaxValue)
```

AST · строки 861–868

```
863 Объявляет — const double HalfMax = InMaxValue*0.5;
864 Объявляет — const double HalfMin = InMinValue*0.5;
865 Объявляет — const double HalfVal = InValue*0.5;
867 Возвращает (float)FMath::Clamp((HalfVal - HalfMin)/(HalfMax - HalfMin), 0.0, 1.0)
```

<a id="sym-865877"></a>

## SDMXControlConsoleEditorSpinBoxVertical::Snap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 871 · function

```
double SDMXControlConsoleEditorSpinBoxVertical::Snap(double InValue,double InGrid)
```

AST · строки 871–875

```
873 Объявляет — double Result = FMath::GridSnap(InValue, InGrid);
874 Возвращает FMath::Clamp<double>(Result, TNumericLimits<NumericType>::Lowest(), TNumericLimits<NumericType>::Max())
```

<a id="sym-865878"></a>

## SDMXControlConsoleEditorSpinBoxVertical::UpdateIsSpinRangeUnlimited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 890 · function

```
void SDMXControlConsoleEditorSpinBoxVertical::UpdateIsSpinRangeUnlimited()
```

AST · строки 890–893

```
892 Записывает в bUnlimitedSpinRange значение !((MinValue.Get().IsSet() && MaxValue.Get().IsSet()) || (MinSliderValue.Get().IsSet() && MaxSliderValue.Get().IsSet()))
```

<a id="sym-865879"></a>

## SDMXControlConsoleEditorSpinBoxVertical::GetTextMinDesiredWidth

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 922 · function

```
float SDMXControlConsoleEditorSpinBoxVertical::GetTextMinDesiredWidth() const
```

AST · строки 922–925

```
924 Возвращает FMath::Max(0.0f, MinDesiredWidth.Get() - Style->ArrowsImage.ImageSize.X)
```

<a id="sym-865880"></a>

## SDMXControlConsoleEditorSpinBoxVertical::IsCharacterValid

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 928 · function

```
bool SDMXControlConsoleEditorSpinBoxVertical::IsCharacterValid(TCHAR InChar) const
```

Возвращает результат Interface->IsCharacterValid с аргументами InChar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает Interface->IsCharacterValid(InChar)
```

<a id="sym-865881"></a>

## SDMXControlConsoleEditorSpinBoxVertical::RoundIfIntegerValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleEditorSpinBoxVertical.h, строка 934 · function

```
NumericType SDMXControlConsoleEditorSpinBoxVertical::RoundIfIntegerValue(double ValueToRound) const
```

AST · строки 934–939

```
936 Возвращает TIsIntegral<NumericType>::Value ? (NumericType)FMath::FloorToDouble( ValueToRound + 0.5 ) : (NumericType)ValueToRound
```

<a id="sym-865882"></a>

## UE::DMX::Private::Internal::IsFixturePatchExcludedInDefaultLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 39 · function

```
bool UE::DMX::Private::Internal::IsFixturePatchExcludedInDefaultLayout(const UDMXEntityFixturePatch * FixturePatch,EDMXReadOnlyFixturePatchListShowMode ShowMode,const UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 39–63

```
41 Объявляет — const UDMXControlConsoleData* ControlConsoleData = InEditorModel ? InEditorModel->GetControlConsoleData() : nullptr;
42 Если (!ControlConsoleData)
44   Возвращает false
47 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = ControlConsoleData->FindFaderGroupByFixturePatch(FixturePatch);
48 Если (!FaderGroup)
50   Возвращает false
53 Объявляет — const bool bEnabled = FaderGroup->IsEnabled();
54 Выбор ветви — switch (ShowMode)
56   Ветка EDMXReadOnlyFixturePatchListShowMode::Active
57     Возвращает bEnabled
58   Ветка EDMXReadOnlyFixturePatchListShowMode::Inactive
59     Возвращает !bEnabled
60   Ветка default
61     Возвращает false
```

<a id="sym-865883"></a>

## UE::DMX::Private::Internal::IsFixturePatchExcludedInUserLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 66 · function

```
bool UE::DMX::Private::Internal::IsFixturePatchExcludedInUserLayout(const UDMXEntityFixturePatch * FixturePatch,EDMXReadOnlyFixturePatchListShowMode ShowMode,const UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 66–92

```
68 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = InEditorModel ? InEditorModel->GetControlConsoleLayouts() : nullptr;
69 Если (!ControlConsoleLayouts)
71   Возвращает false
74 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
75 Если (!ActiveLayout)
77   Возвращает false
80 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = ActiveLayout->FindFaderGroupControllerByFixturePatch(FixturePatch);
81 Объявляет — const bool bIsAddedToUserLayout = IsValid(FaderGroupController);
83 Выбор ветви — switch (ShowMode)
85   Ветка EDMXReadOnlyFixturePatchListShowMode::Active
86     Возвращает !bIsAddedToUserLayout
87   Ветка EDMXReadOnlyFixturePatchListShowMode::Inactive
88     Возвращает bIsAddedToUserLayout
89   Ветка default
90     Возвращает false
```

<a id="sym-865884"></a>

## UE::DMX::Private::Internal::IsDefaultLayoutActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 95 · function

```
bool UE::DMX::Private::Internal::IsDefaultLayoutActive(const UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 95–105

```
97 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = InEditorModel ? InEditorModel->GetControlConsoleLayouts() : nullptr;
98 Если (ControlConsoleLayouts)
100   Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
101   Возвращает ActiveLayout && ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked()
104 Возвращает false
```

<a id="sym-865885"></a>

## UE::DMX::Private::Internal::FindFixturePatchesToExclude

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 108 · function

```
TArray<UDMXEntityFixturePatch * > UE::DMX::Private::Internal::FindFixturePatchesToExclude(const TArray<UDMXEntityFixturePatch * > AllFixturePatches,EDMXReadOnlyFixturePatchListShowMode ShowMode,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 108–134

```
110 Объявляет — TArray<UDMXEntityFixturePatch*> Result;
112 Объявляет — const UDMXControlConsoleEditorModel* EditorModel = InWeakEditorModel.Get();
113 Если (EditorModel)
115   Вызывает Algo::CopyIf(AllFixturePatches, Result, [ShowMode, EditorModel](const UDMXEntityFixturePatch* FixturePatch) { if (!FixturePatch) { return false; } if (IsDefaultLayoutActive(EditorModel)) { return Internal::IsFixturePatchExcludedInDefaultLayout(FixturePatch, ShowMode, EditorModel); } else { return Internal::IsFixturePatchExcludedInUserLayout(FixturePatch, ShowMode, EditorModel); } })
133 Возвращает Result
```

<a id="sym-865886"></a>

## UE::DMX::Private::Internal::FindFixturePatchesToExclude::__anon1cf9f68e0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 116 · function

```
UE::DMX::Private::Internal::FindFixturePatchesToExclude::__anon1cf9f68e0102(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 116–130

```
115 Захват лямбды — [ShowMode, EditorModel]
117 Если (!FixturePatch)
119   Возвращает false
122 Если (IsDefaultLayoutActive(EditorModel))
124   Возвращает Internal::IsFixturePatchExcludedInDefaultLayout(FixturePatch, ShowMode, EditorModel)
126 Иначе
128   Возвращает Internal::IsFixturePatchExcludedInUserLayout(FixturePatch, ShowMode, EditorModel)
```

<a id="sym-865887"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::~SDMXControlConsoleFixturePatchList

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 139 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::~SDMXControlConsoleFixturePatchList()
```

AST · строки 139–148

```
141 Объявляет — const FName MenuName = GetHeaderRowFilterMenuName();
143 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
144 Если (ToolMenus->IsMenuRegistered(MenuName))
146   Вызывает ToolMenus->RemoveMenu(MenuName)
```

<a id="sym-865888"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 150 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 150–193

```
152 Если (!ensureMsgf(InEditorModel, TEXT("Invalid control console editor model, can't constuct fixture patch list correctly.")))
154   Завершает вызов без значения
157 Записывает в EditorModel значение InEditorModel
158 Записывает в EditorModelUniqueID значение EditorModel->GetUniqueID()
161 Объявляет — const FName MenuName = GetHeaderRowFilterMenuName();
162 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName))
164   Объявляет — const FToolMenuInsert SectionInsertLocation("ShowColumnSection", EToolMenuInsertType::Before);
166   Вызывает Menu->AddDynamicSection ( "FilterActiveAndInactivePatches", FNewToolMenuDelegate::CreateSP(this, &SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu), SectionInsertLocation )
174 Объявляет — FDMXReadOnlyFixturePatchListDescriptor ListDescriptor;
175 Объявляет — UDMXControlConsoleEditorData* EditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
176 Если (EditorData)
178   Записывает в ListDescriptor значение EditorData->FixturePatchListDescriptor
181 Вызывает SDMXReadOnlyFixturePatchList::Construct(SDMXReadOnlyFixturePatchList::FArguments() .ListDescriptor(ListDescriptor) .DMXLibrary(InArgs._DMXLibrary) .OnContextMenuOpening(this, &SDMXControlConsoleFixturePatchList::OnContextMenuOpening) .OnRowClicked(this, &SDMXControlConsoleFixturePatchList::OnRowClicked) .OnRowDoubleClicked(this, &SDMXControlConsoleFixturePatchList::OnRowDoubleClicked) .OnRowSelectionChanged(this, &SDMXControlConsoleFixturePatchList::OnSelectionChanged))
189 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleFixturePatchList::RequestRefresh)
191 Вызывает RegisterCommands()
192 Вызывает ForceRefresh()
```

<a id="sym-865889"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetHeaderRowFilterMenuName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 195 · function

```
FName UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetHeaderRowFilterMenuName() const
```

AST · строки 195–203

```
198 Объявляет — const FString DefaultFilterMenuNameAsString = TEXT("DMXEditor.ControlConsoleFixturePatchList.HeaderRowFilterMenu");
199 Объявляет — const FString EditorModelUniqueIDAsString = FString::FromInt(EditorModelUniqueID);
201 Объявляет — const FName FilterMenuName = *(DefaultFilterMenuNameAsString + EditorModelUniqueIDAsString);
202 Возвращает FilterMenuName
```

<a id="sym-865890"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ForceRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 205 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::ForceRefresh()
```

AST · строки 205–254

```
207 Если (!EditorModel.IsValid())
209   Завершает вызов без значения
212 Объявляет — using namespace UE::DMX::Private::Internal;
213 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesToExclude = FindFixturePatchesToExclude(GetFixturePatchesInDMXLibrary(), ShowMode, EditorModel);
215 Вызывает SetExcludedFixturePatches(FixturePatchesToExclude)
216 Вызывает SDMXReadOnlyFixturePatchList::ForceRefresh()
218 Вызывает AdoptSelectionFromData()
220 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
221 Если (!SelectionHandler->GetOnSelectionChanged().IsBoundToObject(this))
223   Вызывает SelectionHandler->GetOnSelectionChanged().AddSP(this, &SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged)
227 Объявляет — UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
228 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel->GetControlConsoleEditorData();
229 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
230 Если (!ControlConsoleData || !ControlConsoleEditorData || !ControlConsoleLayouts)
232   Завершает вызов без значения
235 Если (!ControlConsoleData->GetOnFaderGroupAdded().IsBoundToObject(this))
237   Вызывает ControlConsoleData->GetOnFaderGroupAdded().AddSP(this, &SDMXControlConsoleFixturePatchList::OnFaderGroupAddedOrRemoved)
240 Если (!ControlConsoleData->GetOnFaderGroupRemoved().IsBoundToObject(this))
242   Вызывает ControlConsoleData->GetOnFaderGroupRemoved().AddSP(this, &SDMXControlConsoleFixturePatchList::OnFaderGroupAddedOrRemoved)
245 Если (!ControlConsoleEditorData->GetOnAutoGroupStateChanged().IsBoundToObject(this))
247   Вызывает ControlConsoleEditorData->GetOnAutoGroupStateChanged().AddSP(this, &SDMXControlConsoleFixturePatchList::OnAutoGroupStateChanged)
250 Если (!ControlConsoleLayouts->GetOnActiveLayoutChanged().IsBoundToObject(this))
252   Вызывает ControlConsoleLayouts->GetOnActiveLayoutChanged().AddSP(this, &SDMXControlConsoleFixturePatchList::OnActiveLayoutChanged)
```

<a id="sym-865891"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 256 · function

```
TSharedRef<SHeaderRow> UE::DMX::Private::SDMXControlConsoleFixturePatchList::GenerateHeaderRow()
```

AST · строки 256–287

```
258 Объявляет — const TSharedRef<SHeaderRow> HeaderRow = SDMXReadOnlyFixturePatchList::GenerateHeaderRow();
261 Объявляет — constexpr int32 FixtureGroupEnabledColumnIndex = 1;
262 Вызывает HeaderRow->InsertColumn(SHeaderRow::FColumn::FArguments() .ColumnId(FDMXControlConsoleReadOnlyFixturePatchListCollumnIDs::FaderGroupEnabled) .DefaultLabel(FText()) .FixedWidth(32.f) .HeaderContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SCheckBox) .IsChecked(this, &SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState) .OnCheckStateChanged(this, &SDMXControlConsoleFixturePatchList::OnGlobalFaderGroupsEnabledCheckBoxStateChanged) ] ] ], FixtureGroupEnabledColumnIndex)
286 Возвращает HeaderRow
```

<a id="sym-865892"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 289 · function

```
TSharedRef<ITableRow> UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGenerateRow(TSharedPtr<FDMXReadOnlyFixturePatchListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 289–294

```
291 Возвращает SNew(SDMXControlConsoleFixturePatchListRow, OwnerTable, InItem.ToSharedRef(), EditorModel) .OnFaderGroupMutedChanged(this, &SDMXControlConsoleFixturePatchList::RequestRefresh)
```

<a id="sym-865893"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ToggleColumnShowState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 296 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::ToggleColumnShowState(const FName ColumnID)
```

AST · строки 296–307

```
298 Вызывает SDMXReadOnlyFixturePatchList::ToggleColumnShowState(ColumnID)
300 Объявляет — UDMXControlConsoleEditorData* EditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
301 Если (EditorData)
303   Объявляет — const FDMXReadOnlyFixturePatchListDescriptor ListDescriptor = MakeListDescriptor();
304   Вызывает EditorData->Modify()
305   Записывает в EditorData->FixturePatchListDescriptor значение ListDescriptor
```

<a id="sym-865894"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 309 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu(UToolMenu * InMenu)
```

AST · строки 309–350

```
311 Объявляет — FToolMenuSection& Section = InMenu->AddSection(NAME_None, LOCTEXT("FixturePatchListShowPatchFilterSection", "Filter"));
313 Объявляет — auto AddMenuEntryLambda = [this, &Section](const FName& Name, const FText& Label, const FText& ToolTip, const EDMXReadOnlyFixturePatchListShowMode InShowMode) { Section.AddMenuEntry( Name, Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleFixturePatchList::SetShowMode, InShowMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXControlConsoleFixturePatchList::IsUsingShowMode, InShowMode) ), EUserInterfaceActionType::RadioButton ); };
330 Вызывает AddMenuEntryLambda( "ShowAllPatches", LOCTEXT("FixturePatchAllPatchesFilter_Label", "All Patches"), LOCTEXT("FixturePatchAllPatchesFilter", "Show all the Fixture Patches in the list"), EDMXReadOnlyFixturePatchListShowMode::All )
337 Вызывает AddMenuEntryLambda( "ShowActivePatches", LOCTEXT("FixturePatchActivePatchesFilter_Label", "Only Active"), LOCTEXT("FixturePatchActivePatchesFilter", "Show only active Fixture Patches in the list"), EDMXReadOnlyFixturePatchListShowMode::Active )
344 Вызывает AddMenuEntryLambda( "ShowInactivePatches", LOCTEXT("FixturePatchInactivePatchesFilter_Label", "Only Inactive"), LOCTEXT("FixturePatchInactivePatchesFilter", "Show only inactive Fixture Patches in the list"), EDMXReadOnlyFixturePatchListShowMode::Inactive )
```

<a id="sym-865895"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu::__anon1cf9f68e0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 314 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu::__anon1cf9f68e0202(const FName& Name, const FText& Label, const FText& ToolTip, const EDMXReadOnlyFixturePatchListShowMode InShowMode)
```

Лямбда AST · строки 314–328

```
313 Захват лямбды — [this, &Section]
315 Вызывает Section.AddMenuEntry( Name, Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXControlConsoleFixturePatchList::SetShowMode, InShowMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXControlConsoleFixturePatchList::IsUsingShowMode, InShowMode) ), EUserInterfaceActionType::RadioButton )
```

<a id="sym-865896"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 352 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::RegisterCommands()
```

AST · строки 352–372

```
354 Записывает в CommandList значение MakeShared<FUICommandList>()
356 Объявляет — const auto MapEnableActionLambda = [this](TSharedPtr<FUICommandInfo> CommandInfo, bool bEnable, bool bOnlyActive) { CommandList->MapAction ( CommandInfo, FExecuteAction::CreateSP(this, &SDMXControlConsoleFixturePatchList::OnEnableAllFaderGroups, bEnable, bOnlyActive), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled, !bEnable, bOnlyActive), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled, !bEnable, bOnlyActive) ); };
368 Вызывает MapEnableActionLambda(FDMXControlConsoleEditorCommands::Get().Enable, true, true)
369 Вызывает MapEnableActionLambda(FDMXControlConsoleEditorCommands::Get().EnableAll, true, false)
370 Вызывает MapEnableActionLambda(FDMXControlConsoleEditorCommands::Get().Disable, false, true)
371 Вызывает MapEnableActionLambda(FDMXControlConsoleEditorCommands::Get().DisableAll, false, false)
```

<a id="sym-865897"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::RegisterCommands::__anon1cf9f68e0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 357 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::RegisterCommands::__anon1cf9f68e0302(TSharedPtr<FUICommandInfo> CommandInfo, bool bEnable, bool bOnlyActive)
```

Лямбда AST · строки 357–366

```
356 Захват лямбды — [this]
358 Вызывает CommandList->MapAction ( CommandInfo, FExecuteAction::CreateSP(this, &SDMXControlConsoleFixturePatchList::OnEnableAllFaderGroups, bEnable, bOnlyActive), FCanExecuteAction::CreateSP(this, &SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled, !bEnable, bOnlyActive), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled, !bEnable, bOnlyActive) )
```

<a id="sym-865898"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::AdoptSelectionFromData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 374 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::AdoptSelectionFromData()
```

AST · строки 374–426

```
376 Если (!EditorModel.IsValid())
378   Завершает вызов без значения
381 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
382 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
383 Если (!ControlConsoleData || !ControlConsoleLayouts)
385   Завершает вызов без значения
389 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
390 Если (!ActiveLayout || ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked())
392   Завершает вызов без значения
395 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>>& AllListItems = GetListItems();
396 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
397 Перебор — for (const UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
399   Если (!FaderGroupController || !FaderGroupController->HasFixturePatch())
401     Переходит к следующей итерации — continue;
404   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
405   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
407     Если (!FaderGroup.IsValid())
409       Переходит к следующей итерации — continue;
412     Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
413     Объявляет — const TSharedPtr<FDMXReadOnlyFixturePatchListItem>* ItemPtr = Algo::FindByPredicate(AllListItems, [FixturePatch](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && FixturePatch == Item->GetFixturePatch(); });
419     Если (ItemPtr)
421       Объявляет — const bool bIsSelected = FaderGroupController->IsActive();
422       Вызывает SetItemSelection(*ItemPtr, bIsSelected, ESelectInfo::Direct)
```

<a id="sym-865899"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::AdoptSelectionFromData::__anon1cf9f68e0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 415 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::AdoptSelectionFromData::__anon1cf9f68e0402(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [FixturePatch]
416 Возвращает Item.IsValid() && FixturePatch == Item->GetFixturePatch()
```

<a id="sym-865900"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnFaderGroupAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 428 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnFaderGroupAddedOrRemoved(const UDMXControlConsoleFaderGroup * FaderGroup)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает RequestRefresh()
```

<a id="sym-865901"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnAutoGroupStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 433 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnAutoGroupStateChanged()
```

AST · строки 433–452

```
435 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SelectedFixturePatches = GetSelectedItems();
436 Объявляет — const TSharedPtr<FDMXReadOnlyFixturePatchListItem> NewSelection = !SelectedFixturePatches.IsEmpty() ? SelectedFixturePatches[0] : nullptr;
437 Вызывает OnSelectionChanged(NewSelection, ESelectInfo::OnMouseClick)
440 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel.IsValid() ? EditorModel->GetControlConsoleEditorData() : nullptr;
441 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
442 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
443 Если (EditorModel.IsValid() && ActiveLayout && ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked() && ControlConsoleEditorData && !ControlConsoleEditorData->GetAutoGroupActivePatches())
448   Вызывает ActiveLayout->SortLayoutByUniverseID()
450   Вызывает EditorModel->RequestUpdateEditorModel()
```

<a id="sym-865902"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 454 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnActiveLayoutChanged(const UDMXControlConsoleEditorGlobalLayoutBase * ActiveLayout)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает RequestRefresh()
```

<a id="sym-865903"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 459 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged()
```

AST · строки 459–495

```
461 Если (!EditorModel.IsValid())
463   Завершает вызов без значения
467 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
468 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
469 Если (!ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
471   Завершает вызов без значения
475 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
476 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> SelectedFaderGroups = SelectionHandler->GetSelectedFaderGroups();
478 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> AllListItems = GetListItems();
479 Перебор — for (const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ListItem : AllListItems)
481   Если (!ListItem.IsValid())
483     Переходит к следующей итерации — continue;
486   Объявляет — const UDMXEntityFixturePatch* FixturePatch = ListItem->GetFixturePatch();
487   Объявляет — const bool bIsItemSelected = Algo::FindByPredicate(SelectedFaderGroups, [FixturePatch](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == FixturePatch; }) != nullptr;
493   Вызывает SetItemSelection(ListItem, bIsItemSelected, ESelectInfo::Direct)
```

<a id="sym-865904"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged::__anon1cf9f68e0502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 489 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged::__anon1cf9f68e0502(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [FixturePatch]
490 Возвращает FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == FixturePatch
```

<a id="sym-865905"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnContextMenuOpening

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 497 · function

```
TSharedPtr<SWidget> UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnContextMenuOpening()
```

AST · строки 497–565

```
499 Вызывает ensureMsgf(CommandList.IsValid(), TEXT("Invalid command list in SDMXControlConsoleFixturePatchList. Commands should have been registered on Construction."))
500 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
502 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("EnableFaderGroupContextMenu", "Enable"))
504 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().Enable, NAME_None, LOCTEXT("EnableContextMenu_Label", "Only Active"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Fader.Unmute") )
513 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().EnableAll, NAME_None, LOCTEXT("EnableAllContextMenu_Label", "All"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Fader.Unmute") )
522 Вызывает MenuBuilder.EndSection()
524 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DisableFaderGroupContextMenu", "Disable"))
526 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().Disable, NAME_None, LOCTEXT("DisableContextMenu_Label", "Only Active"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Fader.Mute") )
535 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().DisableAll, NAME_None, LOCTEXT("DisableAllContextMenu_Label", "All"), FText::GetEmpty(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Fader.Mute") )
544 Вызывает MenuBuilder.EndSection()
547 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
548 Если (EditorModel.IsValid() && ControlConsoleLayouts)
550   Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
551   Если (ActiveLayout && ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked())
553     Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> WeakFixturePatches;
554     Объявляет — const TArray<UDMXEntityFixturePatch*> SelectedFixturePatches = GetSelectedFixturePatches();
555     Вызывает Algo::Transform(SelectedFixturePatches, WeakFixturePatches, [](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch; })
560     Вызывает MenuBuilder.AddWidget(SNew(SDMXControlConsoleAddFixturePatchMenu, WeakFixturePatches, EditorModel.Get()), FText::GetEmpty())
564 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-865906"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnContextMenuOpening::__anon1cf9f68e0602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 556 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnContextMenuOpening::__anon1cf9f68e0602(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — []
557 Возвращает FixturePatch
```

<a id="sym-865907"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 567 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 567–653

```
569 Если (!EditorModel.IsValid() || SelectInfo == ESelectInfo::Direct)
571   Завершает вызов без значения
575 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = EditorModel->GetControlConsoleEditorData();
576 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
577 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
578 Если (!ControlConsoleEditorData || !ActiveLayout || ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked())
580   Завершает вызов без значения
583 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SelectedFixturePatches = GetSelectedItems();
586 Объявляет — const bool bAutoGroupActivePatches = ControlConsoleEditorData->GetAutoGroupActivePatches();
587 Если (bAutoGroupActivePatches)
589   Если (SelectedFixturePatches.Num() == 1 && NewSelection.IsValid())
591     Вызывает HandleAutoGroupSinglePatchSelection()
593   Иначе
593     Если (SelectedFixturePatches.Num() > 1)
595       Вызывает HandleAutoGroupMultiPatchSelection()
598 Иначе
600   Вызывает HandleAutoGroupSinglePatchSelection()
603 Объявляет — TArray<UObject*> FaderGroupControllersToAddToSelection;
604 Объявляет — TArray<UObject*> FaderGroupControllersToRemoveFromSelection;
605 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
606 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
607 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
609   Если (!FaderGroupController || !FaderGroupController->HasFixturePatch())
611     Переходит к следующей итерации — continue;
615   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
616   Объявляет — const bool bIsAnyFixturePatchSelected = Algo::AnyOf(FaderGroups, [SelectedFixturePatches](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch(); return SelectedFixturePatches.ContainsByPredicate( [FixturePatch](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && Item->GetFixturePatch() == FixturePatch; }); });
628   Вызывает FaderGroupController->SetIsActive(bIsAnyFixturePatchSelected)
629   Если (bIsAnyFixturePatchSelected)
631     Вызывает ActiveLayout->AddToActiveFaderGroupControllers(FaderGroupController)
633     Объявляет — const UDMXControlConsoleEditorData* EditorData = EditorModel->GetControlConsoleEditorData();
634     Объявляет — const bool bAutoSelect = EditorData && EditorData->GetAutoSelectActivePatches();
635     Если (bAutoSelect)
637       Объявляет — const TArray<UDMXControlConsoleElementController*> AllElementControllers = FaderGroupController->GetAllElementControllers();
638       Вызывает FaderGroupControllersToAddToSelection.Append(AllElementControllers)
641   Иначе
643     Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(FaderGroupController)
644     Вызывает FaderGroupControllersToRemoveFromSelection.Add(FaderGroupController)
648 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
649 Объявляет — constexpr bool bNotifySelectionChange = false;
650 Вызывает SelectionHandler->AddToSelection(FaderGroupControllersToAddToSelection, bNotifySelectionChange)
651 Вызывает SelectionHandler->RemoveFromSelection(FaderGroupControllersToRemoveFromSelection, bNotifySelectionChange)
652 Вызывает SelectionHandler->RemoveInvalidObjectsFromSelection()
```

<a id="sym-865908"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged::__anon1cf9f68e0702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 618 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged::__anon1cf9f68e0702(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 618–625

```
617 Захват лямбды — [SelectedFixturePatches]
619 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
620 Возвращает SelectedFixturePatches.ContainsByPredicate( [FixturePatch](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && Item->GetFixturePatch() == FixturePatch; })
```

<a id="sym-865909"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged::__anon1cf9f68e0702::__anon1cf9f68e0802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 622 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged::__anon1cf9f68e0702::__anon1cf9f68e0802(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [FixturePatch]
623 Возвращает Item.IsValid() && Item->GetFixturePatch() == FixturePatch
```

<a id="sym-865910"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupSinglePatchSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 655 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupSinglePatchSelection() const
```

AST · строки 655–729

```
657 Если (!EditorModel.IsValid())
659   Завершает вызов без значения
662 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
663 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
664 Если (!ActiveLayout)
666   Завершает вызов без значения
669 Объявляет — TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
670 Объявляет — TArray<UObject*> FaderGroupControllersToSelect;
673 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
675 Объявляет — const float NumSteps = FaderGroupControllers.Num();
676 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("HandleAutoGroupSinglePatchSelectionSlowTask", "Updating Control Console..."));
677 Вызывает Task.MakeDialogDelayed(.5f)
679 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
681   Вызывает Task.EnterProgressFrame()
683   Если (!FaderGroupController || !FaderGroupController->HasFixturePatch())
685     Переходит к следующей итерации — continue;
688   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FaderGroups = FaderGroupController->GetFaderGroups();
689   Если (FaderGroups.Num() <= 1)
691     Переходит к следующей итерации — continue;
694   Объявляет — const bool bIsControllerSelected = SelectionHandler->IsSelected(FaderGroupController);
696   Объявляет — const int32 RowIndex = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupController);
697   Объявляет — int32 ColumIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupController);
698   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
700     Если (!FaderGroup.IsValid())
702       Переходит к следующей итерации — continue;
705     Вызывает FaderGroupController->UnPossess(FaderGroup.Get())
707     Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(FaderGroup.Get(), FaderGroup->GetFaderGroupName(), RowIndex, ColumIndex);
708     Если (NewController)
710       Вызывает NewController->SetIsActive(FaderGroupController->IsActive())
711       Вызывает NewController->SetIsExpanded(FaderGroupController->IsExpanded())
714     Если (bIsControllerSelected)
716       Вызывает FaderGroupControllersToSelect.Add(NewController)
719     Операция — ColumIndex++
722   Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(FaderGroupController)
723   Вызывает FaderGroupController->Destroy()
726 Вызывает SelectionHandler->AddToSelection(FaderGroupControllersToSelect)
728 Вызывает ActiveLayout->ClearEmptyLayoutRows()
```

<a id="sym-865911"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 731 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection() const
```

AST · строки 731–868

```
733 Если (!EditorModel.IsValid())
735   Завершает вызов без значения
738 Объявляет — UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
739 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
740 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
741 Если (!ControlConsoleData || !ActiveLayout)
743   Завершает вызов без значения
746 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SelectedFixturePatches = GetSelectedItems();
747 Если (SelectedFixturePatches.IsEmpty())
749   Завершает вызов без значения
752 Объявляет — TArray<UDMXControlConsoleFaderGroup*> FaderGroupsToGroup;
753 Объявляет — UDMXControlConsoleFaderGroupController* FirstSelectedFaderGroupController = nullptr;
754 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
755 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
757   Если (!FaderGroupController || !FaderGroupController->HasFixturePatch())
759     Переходит к следующей итерации — continue;
763   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FaderGroups = FaderGroupController->GetFaderGroups();
764   Объявляет — const bool bIsAnyFixturePatchSelected = Algo::AnyOf(FaderGroups, [SelectedFixturePatches](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch(); return SelectedFixturePatches.ContainsByPredicate([FixturePatch](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && Item->GetFixturePatch() == FixturePatch; }); });
774   Если (bIsAnyFixturePatchSelected)
777     Если (FirstSelectedFaderGroupController)
780       Объявляет — TArray<UDMXControlConsoleFaderGroup*> Result;
781       Вызывает Algo::TransformIf(FaderGroups, Result, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid(); }, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.Get(); })
791       Вызывает FaderGroupsToGroup.Append(Result)
793       Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(FaderGroupController)
794       Вызывает FaderGroupController->Destroy()
796     Иначе
798       Записывает в FirstSelectedFaderGroupController значение FaderGroupController
800       Объявляет — const int32 RowIndex = ActiveLayout->GetFaderGroupControllerRowIndex(FirstSelectedFaderGroupController);
801       Объявляет — int32 ColumIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(FirstSelectedFaderGroupController);
804       Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
806         Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup.IsValid() ? FaderGroup->GetFixturePatch() : nullptr;
807         Если (!FixturePatch)
809           Переходит к следующей итерации — continue;
812         Объявляет — const bool bIsFixturePatchSelected = Algo::FindByPredicate(SelectedFixturePatches, [FixturePatch](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ListItem) { return ListItem.IsValid() && ListItem->GetFixturePatch() == FixturePatch; }) != nullptr;
818         Если (!bIsFixturePatchSelected)
820           Вызывает FirstSelectedFaderGroupController->UnPossess(FaderGroup.Get())
821           Вызывает ActiveLayout->AddToLayout(FaderGroup.Get(), FaderGroup->GetFaderGroupName(), RowIndex, ColumIndex)
823           Операция — ColumIndex++
827       Вызывает FirstSelectedFaderGroupController->Group()
830   Иначе
833     Если (FaderGroups.Num() <= 1)
835       Переходит к следующей итерации — continue;
838     Объявляет — const int32 RowIndex = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupController);
839     Объявляет — int32 ColumIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupController);
840     Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
842       Если (!FaderGroup.IsValid())
844         Переходит к следующей итерации — continue;
847       Вызывает FaderGroupController->UnPossess(FaderGroup.Get())
848       Вызывает ActiveLayout->AddToLayout(FaderGroup.Get(), FaderGroup->GetFaderGroupName(), RowIndex, ColumIndex)
850       Операция — ColumIndex++
853     Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(FaderGroupController)
854     Вызывает FaderGroupController->Destroy()
859 Если (FirstSelectedFaderGroupController && !FaderGroupsToGroup.IsEmpty())
861   Вызывает FirstSelectedFaderGroupController->Possess(FaderGroupsToGroup)
862   Объявляет — const FString& UserName = FirstSelectedFaderGroupController->GenerateUserNameByFaderGroupsNames();
863   Вызывает FirstSelectedFaderGroupController->SetUserName(UserName)
864   Вызывает FirstSelectedFaderGroupController->Group()
867 Вызывает ActiveLayout->ClearEmptyLayoutRows()
```

<a id="sym-865912"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 766 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0902(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 766–772

```
765 Захват лямбды — [SelectedFixturePatches]
767 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
768 Возвращает SelectedFixturePatches.ContainsByPredicate([FixturePatch](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && Item->GetFixturePatch() == FixturePatch; })
```

<a id="sym-865913"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0902::__anon1cf9f68e0a02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 769 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0902::__anon1cf9f68e0a02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 769–771

```
768 Захват лямбды — [FixturePatch]
770 Возвращает Item.IsValid() && Item->GetFixturePatch() == FixturePatch
```

<a id="sym-865914"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0b02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 783 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0b02(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 783–785

```
782 Захват лямбды — []
784 Возвращает FaderGroup.IsValid()
```

<a id="sym-865915"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0c02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 787 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0c02(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 787–789

```
786 Захват лямбды — []
788 Возвращает FaderGroup.Get()
```

<a id="sym-865916"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0d02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 814 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection::__anon1cf9f68e0d02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ListItem)
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [FixturePatch]
815 Возвращает ListItem.IsValid() && ListItem->GetFixturePatch() == FixturePatch
```

<a id="sym-865917"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 870 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowClicked(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> ClickedItem)
```

AST · строки 870–895

```
872 Если (!EditorModel.IsValid() || !ClickedItem.IsValid())
874   Завершает вызов без значения
877 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
878 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
879 Если (!ActiveLayout)
881   Завершает вызов без значения
884 Объявляет — const UDMXEntityFixturePatch* FixturePatch = ClickedItem->GetFixturePatch();
885 Если (!FixturePatch)
887   Завершает вызов без значения
890 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = ActiveLayout->FindFaderGroupControllerByFixturePatch(FixturePatch);
891 Если (FaderGroupController && FaderGroupController->IsActive())
893   Вызывает EditorModel->ScrollIntoView(FaderGroupController)
```

<a id="sym-865918"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowDoubleClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 897 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowDoubleClicked(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> ClickedItem)
```

AST · строки 897–922

```
899 Если (!EditorModel.IsValid() || !ClickedItem.IsValid())
901   Завершает вызов без значения
904 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
905 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
906 Если (!ActiveLayout)
908   Завершает вызов без значения
911 Объявляет — const UDMXEntityFixturePatch* FixturePatch = ClickedItem->GetFixturePatch();
912 Если (!FixturePatch)
914   Завершает вызов без значения
917 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = ActiveLayout->FindFaderGroupControllerByFixturePatch(FixturePatch);
918 Если (FaderGroupController && FaderGroupController->IsActive())
920   Вызывает FaderGroupController->SetIsExpanded(true)
```

<a id="sym-865919"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnEnableAllFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 924 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnEnableAllFaderGroups(bool bEnable,bool bOnlyActive) const
```

AST · строки 924–948

```
926 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
927 Если (!ControlConsoleData)
929   Завершает вызов без значения
932 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = ControlConsoleData->GetAllFaderGroups();
933 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
935   Если (!FaderGroup)
937     Переходит к следующей итерации — continue;
940   Объявляет — const UDMXControlConsoleFaderGroupController* Controller = Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController());
941   Если (bOnlyActive && Controller && !Controller->IsActive())
943     Переходит к следующей итерации — continue;
946   Вызывает FaderGroup->SetEnabled(bEnable)
```

<a id="sym-865920"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 950 · function

```
bool UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled(bool bEnable,bool bOnlyActive) const
```

AST · строки 950–975

```
952 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
953 Если (!ControlConsoleData)
955   Возвращает false
958 Объявляет — TArray<UDMXControlConsoleFaderGroup*> FaderGroups = ControlConsoleData->GetAllFaderGroups();
959 Если (bOnlyActive)
961   Вызывает FaderGroups.RemoveAll([](const UDMXControlConsoleFaderGroup* FaderGroup) { const UDMXControlConsoleFaderGroupController* Controller = FaderGroup ? Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController()) : nullptr; return Controller && !Controller->IsActive(); })
968 Объявляет — const bool bIsAnyFaderGroupEnabled = Algo::AnyOf(FaderGroups, [bEnable](UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && FaderGroup->IsEnabled() == bEnable; });
974 Возвращает bIsAnyFaderGroupEnabled
```

<a id="sym-865921"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled::__anon1cf9f68e0e02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 962 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled::__anon1cf9f68e0e02(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 962–965

```
961 Захват лямбды — []
963 Объявляет — const UDMXControlConsoleFaderGroupController* Controller = FaderGroup ? Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController()) : nullptr;
964 Возвращает Controller && !Controller->IsActive()
```

<a id="sym-865922"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled::__anon1cf9f68e0f02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 970 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled::__anon1cf9f68e0f02(UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 970–972

```
969 Захват лямбды — [bEnable]
971 Возвращает FaderGroup && FaderGroup->IsEnabled() == bEnable
```

<a id="sym-865923"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 977 · function

```
ECheckBoxState UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState() const
```

AST · строки 977–1010

```
979 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
980 Если (ControlConsoleData)
983   Объявляет — TArray<UDMXControlConsoleFaderGroup*> PatchedFaderGroups = ControlConsoleData->GetAllFaderGroups();
984   Вызывает PatchedFaderGroups.RemoveAll([](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && !FaderGroup->HasFixturePatch(); })
989   Объявляет — const bool bAreAllFaderGroupsEnabled = Algo::AllOf(PatchedFaderGroups, [](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && FaderGroup->IsEnabled(); });
995   Если (bAreAllFaderGroupsEnabled)
997     Возвращает ECheckBoxState::Checked
1000   Объявляет — const bool bIsAnyFaderGroupEnabled = Algo::AnyOf(PatchedFaderGroups, [](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && FaderGroup->IsEnabled(); });
1006   Возвращает bIsAnyFaderGroupEnabled ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked
1009 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-865924"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState::__anon1cf9f68e1002

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 985 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState::__anon1cf9f68e1002(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 985–987

```
984 Захват лямбды — []
986 Возвращает FaderGroup && !FaderGroup->HasFixturePatch()
```

<a id="sym-865925"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState::__anon1cf9f68e1102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 991 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState::__anon1cf9f68e1102(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 991–993

```
990 Захват лямбды — []
992 Возвращает FaderGroup && FaderGroup->IsEnabled()
```

<a id="sym-865926"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState::__anon1cf9f68e1202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 1002 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState::__anon1cf9f68e1202(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 1002–1004

```
1001 Захват лямбды — []
1003 Возвращает FaderGroup && FaderGroup->IsEnabled()
```

<a id="sym-865927"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGlobalFaderGroupsEnabledCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 1012 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGlobalFaderGroupsEnabledCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 1012–1029

```
1014 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr;
1015 Если (!ControlConsoleData)
1017   Завершает вызов без значения
1020 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = ControlConsoleData->GetAllFaderGroups();
1021 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
1023   Если (FaderGroup && FaderGroup->HasFixturePatch())
1025     Объявляет — const bool bIsEnabled = CheckBoxState == ECheckBoxState::Checked;
1026     Вызывает FaderGroup->SetEnabled(bIsEnabled)
```

<a id="sym-865928"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::SetShowMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 1031 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::SetShowMode(EDMXReadOnlyFixturePatchListShowMode NewShowMode)
```

AST · строки 1031–1035

```
1033 Записывает в ShowMode значение NewShowMode
1034 Вызывает RequestRefresh()
```

<a id="sym-865929"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsUsingShowMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.cpp, строка 1037 · function

```
bool UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsUsingShowMode(EDMXReadOnlyFixturePatchListShowMode InShowMode) const
```

Результат определяет оператор == для левого операнда ShowMode и правого операнда InShowMode.

AST · строки 1037–1040

```
1039 Возвращает ShowMode == InShowMode
```

<a id="sym-865930"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 31 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::SLATE_BEGIN_ARGS(SDMXControlConsoleFixturePatchList)
```

AST · строки 31–33

```
32 Инициализирует — : _DMXLibrary(nullptr)
33 Пустое тело функции.
```

<a id="sym-865931"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 36 · prototype

```
UE::DMX::Private::SDMXControlConsoleFixturePatchList::SLATE_ARGUMENT(UDMXLibrary *,DMXLibrary)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The DMX Library displayed in the list
```

<a id="sym-865932"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 44 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::Construct(const FArguments & InArgs,UDMXControlConsoleEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0866.md#sym-865888)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-865933"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetHeaderRowFilterMenuName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 48 · prototype

```
FName UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetHeaderRowFilterMenuName() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865889)

Комментарий исходника

```
~ Begin SDMXReadOnlyFixturePatchList interface
```

<a id="sym-865934"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ForceRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 49 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::ForceRefresh()
```

[Разбор связанной реализации](symbols-0866.md#sym-865890)

<a id="sym-865935"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 50 · prototype

```
TSharedRef<SHeaderRow> UE::DMX::Private::SDMXControlConsoleFixturePatchList::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865891)

<a id="sym-865936"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 51 · prototype

```
TSharedRef<ITableRow> UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGenerateRow(TSharedPtr<FDMXReadOnlyFixturePatchListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0866.md#sym-865892)

<a id="sym-865937"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ToggleColumnShowState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 52 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::ToggleColumnShowState(const FName ColumnID)
```

[Разбор связанной реализации](symbols-0866.md#sym-865893)

<a id="sym-865938"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 57 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::ExtendHeaderRowFilterMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0866.md#sym-865894)

Комментарий исходника

```
Extends the header row filter menu
```

<a id="sym-865939"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 60 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::RegisterCommands()
```

[Разбор связанной реализации](symbols-0866.md#sym-865896)

Комментарий исходника

```
Registers commands for this widget
```

<a id="sym-865940"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::AdoptSelectionFromData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 63 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::AdoptSelectionFromData()
```

[Разбор связанной реализации](symbols-0866.md#sym-865898)

Комментарий исходника

```
Adopts selection from data
```

<a id="sym-865941"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnFaderGroupAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 66 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnFaderGroupAddedOrRemoved(const UDMXControlConsoleFaderGroup * FaderGroup)
```

[Разбор связанной реализации](symbols-0866.md#sym-865900)

Комментарий исходника

```
Called when a fader group was added or removed from the console
```

<a id="sym-865942"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnAutoGroupStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 69 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnAutoGroupStateChanged()
```

[Разбор связанной реализации](symbols-0866.md#sym-865901)

Комментарий исходника

```
Called when the auto-group option state has changed
```

<a id="sym-865943"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 72 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnActiveLayoutChanged(const UDMXControlConsoleEditorGlobalLayoutBase * ActiveLayout)
```

[Разбор связанной реализации](symbols-0866.md#sym-865902)

Комментарий исходника

```
Called when the current active layout has changed
```

<a id="sym-865944"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 75 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnLayoutViewSelectionChanged()
```

[Разбор связанной реализации](symbols-0866.md#sym-865903)

Комментарий исходника

```
Called when selection in the layout view of the console has changed
```

<a id="sym-865945"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnContextMenuOpening

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 78 · prototype

```
TSharedPtr<SWidget> UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0866.md#sym-865905)

Комментарий исходника

```
Called when the context menu is opening
```

<a id="sym-865946"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 81 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnSelectionChanged(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0866.md#sym-865907)

Комментарий исходника

```
Called when selection in the list changed
```

<a id="sym-865947"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupSinglePatchSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 84 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupSinglePatchSelection() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865910)

Комментарий исходника

```
Handles selection change when auto-grouping and a single fixture patch is selected
```

<a id="sym-865948"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 87 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::HandleAutoGroupMultiPatchSelection() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865911)

Комментарий исходника

```
Handles selection change when auto-grouping and multiple fixture patches are selected
```

<a id="sym-865949"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 90 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowClicked(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> ItemClicked)
```

[Разбор связанной реализации](symbols-0866.md#sym-865917)

Комментарий исходника

```
Called when a row was clicked
```

<a id="sym-865950"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowDoubleClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 93 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnRowDoubleClicked(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> ItemClicked)
```

[Разбор связанной реализации](symbols-0866.md#sym-865918)

Комментарий исходника

```
Called when a row was double clicked
```

<a id="sym-865951"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnEnableAllFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 96 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnEnableAllFaderGroups(bool bEnable,bool bOnlyActive) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865919)

Комментарий исходника

```
Called to enable/disable all Fader Groups in the current Control Console
```

<a id="sym-865952"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 99 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsAnyFaderGroupEnabled(bool bEnable,bool bOnlyActive) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865920)

Комментарий исходника

```
Gets wheter any Fader Group is enabled/disabled
```

<a id="sym-865953"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 102 · prototype

```
ECheckBoxState UE::DMX::Private::SDMXControlConsoleFixturePatchList::GetGlobalFaderGroupsEnabledCheckBoxState() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865923)

Комментарий исходника

```
Called to get wheter the whole list is checked or not
```

<a id="sym-865954"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGlobalFaderGroupsEnabledCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 105 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::OnGlobalFaderGroupsEnabledCheckBoxStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0866.md#sym-865927)

Комментарий исходника

```
Called when the global fader groups enabled checkbox state changed
```

<a id="sym-865955"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::SetShowMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 108 · prototype

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchList::SetShowMode(EDMXReadOnlyFixturePatchListShowMode NewShowMode)
```

[Разбор связанной реализации](symbols-0866.md#sym-865928)

Комментарий исходника

```
Sets the show mode to be used
```

<a id="sym-865956"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsUsingShowMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchList.h, строка 111 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleFixturePatchList::IsUsingShowMode(EDMXReadOnlyFixturePatchListShowMode InShowMode) const
```

[Разбор связанной реализации](symbols-0866.md#sym-865929)

Комментарий исходника

```
Returns true if the current show mode matches the specified one
```

<a id="sym-865957"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.cpp, строка 18 · function

```
void UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedRef<FDMXReadOnlyFixturePatchListItem> & InItem,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 18–36

```
20 Если (!InWeakEditorModel.IsValid())
22   Завершает вызов без значения
25 Записывает в WeakEditorModel значение InWeakEditorModel
26 Записывает в OnFaderGroupMutedChanged значение InArgs._OnFaderGroupMutedChanged
28 Записывает в RowModel значение MakeShared<FDMXControlConsoleFixturePatchListRowModel>(InItem->GetFixturePatch(), WeakEditorModel)
30 Вызывает SetEnabled(TAttribute<bool>::CreateSP(RowModel.Get(), &FDMXControlConsoleFixturePatchListRowModel::IsRowEnabled))
32 Вызывает SDMXReadOnlyFixturePatchListRow::Construct( SDMXReadOnlyFixturePatchListRow::FArguments(), InOwnerTable, InItem)
```

<a id="sym-865958"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 38–47

```
40 Если (ColumnName == FDMXControlConsoleReadOnlyFixturePatchListCollumnIDs::FaderGroupEnabled)
43   Возвращает GenerateCheckBoxRow()
46 Возвращает SDMXReadOnlyFixturePatchListRow::GenerateWidgetForColumn(ColumnName)
```

<a id="sym-865959"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.cpp, строка 49 · function

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow()
```

AST · строки 49–76

```
51 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return RowModel->GetFaderGroupEnabledState(); }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { const bool bEnabled = InCheckBoxState == ECheckBoxState::Checked; RowModel->SetFaderGroupEnabled(bEnabled); OnFaderGroupMutedChanged.ExecuteIfBound(); }) ] ]
```

<a id="sym-865960"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow::__anon9d16b5060102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.cpp, строка 64 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow::__anon9d16b5060102()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this]
65 Возвращает RowModel->GetFaderGroupEnabledState()
```

<a id="sym-865961"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow::__anon9d16b5060202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.cpp, строка 68 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow::__anon9d16b5060202(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [this]
69 Объявляет — const bool bEnabled = InCheckBoxState == ECheckBoxState::Checked;
70 Вызывает RowModel->SetFaderGroupEnabled(bEnabled)
72 Вызывает OnFaderGroupMutedChanged.ExecuteIfBound()
```

<a id="sym-865962"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.h, строка 20 · function

```
UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::SLATE_BEGIN_ARGS(SDMXControlConsoleFixturePatchListRow)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-865963"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.h, строка 23 · prototype

```
UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::SLATE_EVENT(FSimpleDelegate,OnFaderGroupMutedChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate broadcast when the fader group muted state changed
```

<a id="sym-865964"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0866.md#sym-865958)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-865965"></a>

## UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Widgets/SDMXControlConsoleFixturePatchListRow.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::SDMXControlConsoleFixturePatchListRow::GenerateCheckBoxRow()
```

[Разбор связанной реализации](symbols-0866.md#sym-865959)

Комментарий исходника

```
Generates the row that displays the check box for Fixture Patch active state
```

<a id="sym-865966"></a>

## IDMXControlConsoleEditorModule::Get

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Public/IDMXControlConsoleEditorModule.h, строка 17 · function

```
IDMXControlConsoleEditorModule & IDMXControlConsoleEditorModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::Get().GetModuleChecked<IDMXControlConsoleEditorModule>("DMXControlConsoleEditor")
```

<a id="sym-865967"></a>

## IDMXControlConsoleEditorModule::GetControlConsoleCategory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Public/IDMXControlConsoleEditorModule.h, строка 23 · prototype

```
FAssetCategoryPath IDMXControlConsoleEditorModule::GetControlConsoleCategory() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-865968"></a>

## FDMXDisplayClusterModule::StartupModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterModule.cpp, строка 10 · function

```
void FDMXDisplayClusterModule::StartupModule()
```

AST · строки 10–13

```
12 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().AddRaw(this, &FDMXDisplayClusterModule::CreateDMXDisplayClusterReplicator)
```

<a id="sym-865969"></a>

## FDMXDisplayClusterModule::CreateDMXDisplayClusterReplicator

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterModule.cpp, строка 15 · function

```
void FDMXDisplayClusterModule::CreateDMXDisplayClusterReplicator()
```

AST · строки 15–25

```
18 Если (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
20   Если (IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
22     Записывает в DMXDisplayClusterReplicator значение MakeShared<FDMXDisplayClusterReplicator>()
```

<a id="sym-865970"></a>

## FDMXDisplayClusterModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterModule.cpp, строка 27 · function

```
void FDMXDisplayClusterModule::ShutdownModule()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-865971"></a>

## FDMXDisplayClusterModule::StartupModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterModule.h, строка 16 · prototype

```
void FDMXDisplayClusterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0866.md#sym-865968)

<a id="sym-865972"></a>

## FDMXDisplayClusterModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterModule.h, строка 17 · prototype

```
void FDMXDisplayClusterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0866.md#sym-865970)

<a id="sym-865973"></a>

## FDMXDisplayClusterModule::CreateDMXDisplayClusterReplicator

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterModule.h, строка 21 · prototype

```
void FDMXDisplayClusterModule::CreateDMXDisplayClusterReplicator()
```

[Разбор связанной реализации](symbols-0866.md#sym-865969)

Комментарий исходника

```
Setup the DisplayCluster replicator
```

<a id="sym-865974"></a>

## __anon6b5f13fc0111::FDMXDisplayClusterPacket::FDMXDisplayClusterPacket

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 31 · function

```
__anon6b5f13fc0111::FDMXDisplayClusterPacket::FDMXDisplayClusterPacket()
```

AST · строки 31–33

```
32 Инициализирует — : Signal(MakeShared<FDMXSignal, ESPMode::ThreadSafe>())
33 Пустое тело функции.
```

<a id="sym-865975"></a>

## __anon6b5f13fc0111::FDMXDisplayClusterPacket::FDMXDisplayClusterPacket

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 35 · function

```
__anon6b5f13fc0111::FDMXDisplayClusterPacket::FDMXDisplayClusterPacket(const FDMXSignalSharedPtr & InSignal,int32 InPortIndex)
```

AST · строки 35–38

```
36 Инициализирует — : Signal(InSignal) , PortIndex(InPortIndex)
38 Пустое тело функции.
```

<a id="sym-865976"></a>

## __anon6b5f13fc0111::FDMXDisplayClusterPacket::Serialize

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 40 · function

```
void __anon6b5f13fc0111::FDMXDisplayClusterPacket::Serialize(FArchive & Ar)
```

AST · строки 40–45

```
42 Вызывает Signal->Serialize(Ar)
44 Операция — Ar << PortIndex
```

<a id="sym-865977"></a>

## FDMXDisplayClusterReplicator::FDMXDisplayClusterReplicator

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 55 · function

```
FDMXDisplayClusterReplicator::FDMXDisplayClusterReplicator()
```

AST · строки 55–117

```
56 Инициализирует — : bClusterEventEmitter(false) , TickType(ETickableTickType::Never)
61 Вызывает check(IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
63 Если (IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
65   Объявляет — const bool bForcePrimary = FParse::Param(FCommandLine::Get(), TEXT("dc_dmx_primary"));
66   Объявляет — const bool bForceSecondary = FParse::Param(FCommandLine::Get(), TEXT("dc_dmx_secondary"));
68   Если (!ensureMsgf(!(bForcePrimary && bForceSecondary), TEXT("Ambigous command line for the DMX display cluster plugin. An instance cannot be 'dc_dmx_primary' and 'dc_dmx_secondary' at the same time.")))
70     Завершает вызов без значения
74   Записывает в BinaryListener значение FOnClusterEventBinaryListener::CreateRaw(this, &FDMXDisplayClusterReplicator::OnClusterEventReceived)
75   Вызывает ClusterManager->AddClusterEventBinaryListener(BinaryListener)
78   Записывает в CachedInputPorts значение FDMXPortManager::Get().GetInputPorts()
80   Записывает в bClusterEventEmitter значение [ClusterManager, bForcePrimary, bForceSecondary]() { const bool bAutoMode = !bForcePrimary && !bForceSecondary; if (bAutoMode) { return ClusterManager->IsPrimary(); } return bForcePrimary; }()
92   Если (bClusterEventEmitter)
94     Записывает в TickType значение ETickableTickType::Always
97     Перебор — for (const FDMXInputPortSharedRef& InputPort : CachedInputPorts)
100       Вызывает InputPort->SetUseDefaultQueue(false)
102       Объявляет — TSharedPtr<FDMXRawListener> RawListener = MakeShared<FDMXRawListener>(InputPort);
103       Вызывает RawListener->Start()
106       Вызывает RawListeners.Add(RawListener)
109   Иначе
111     Записывает в TickType значение ETickableTickType::Never
114     Вызывает FDMXPortManager::Get().SuspendProtocols()
```

<a id="sym-865978"></a>

## FDMXDisplayClusterReplicator::FDMXDisplayClusterReplicator::__anon6b5f13fc0202

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 81 · function

```
FDMXDisplayClusterReplicator::FDMXDisplayClusterReplicator::__anon6b5f13fc0202()
```

Лямбда AST · строки 81–90

```
80 Захват лямбды — [ClusterManager, bForcePrimary, bForceSecondary]
82 Объявляет — const bool bAutoMode = !bForcePrimary && !bForceSecondary;
84 Если (bAutoMode)
86   Возвращает ClusterManager->IsPrimary()
89 Возвращает bForcePrimary
```

<a id="sym-865979"></a>

## FDMXDisplayClusterReplicator::~FDMXDisplayClusterReplicator

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 119 · function

```
FDMXDisplayClusterReplicator::~FDMXDisplayClusterReplicator()
```

AST · строки 119–135

```
122 Перебор — for (const TSharedPtr<FDMXRawListener>& RawListener : RawListeners)
124   Вызывает RawListener->Stop()
128 Если (IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
130   Если (BinaryListener.IsBound())
132     Вызывает ClusterManager->RemoveClusterEventBinaryListener(BinaryListener)
```

<a id="sym-865980"></a>

## FDMXDisplayClusterReplicator::OnClusterEventReceived

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 137 · function

```
void FDMXDisplayClusterReplicator::OnClusterEventReceived(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 137–151

```
139 Если (Event.EventId == DMXnDisplayReplicationEventID)
141   Объявляет — FMemoryReader Reader(Event.EventData);
143   Объявляет — FDMXDisplayClusterPacket DMXDisplayClusterPacket;
144   Вызывает DMXDisplayClusterPacket.Serialize(Reader)
146   Если (ensureMsgf(CachedInputPorts.IsValidIndex(DMXDisplayClusterPacket.PortIndex), TEXT("FDMXDisplayClusterReplicator: Input Ports specified in project settings are not identical across the nDipslay cluster. DMX replication failed.")))
148     Вызывает CachedInputPorts[DMXDisplayClusterPacket.PortIndex]->GameThreadInjectDMXSignal(DMXDisplayClusterPacket.Signal.ToSharedRef())
```

<a id="sym-865981"></a>

## FDMXDisplayClusterReplicator::Tick

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 153 · function

```
void FDMXDisplayClusterReplicator::Tick(float DeltaTime)
```

AST · строки 153–193

```
155 Вызывает check(bClusterEventEmitter)
157 Если (IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
159   Цикл — for (int32 PortIndex = 0; PortIndex < CachedInputPorts.Num(); PortIndex++)
161     Вызывает checkf(RawListeners.IsValidIndex(PortIndex), TEXT("The implementation relies on raw listeners corresponding to the ports array"))
164     Объявляет — TSharedPtr<FDMXRawListener>& RawListener = RawListeners[PortIndex];
166     Вызывает ExternUniverseToSignalForReplicationMap.Reset()
168     Объявляет — FDMXSignalSharedPtr Signal;
169     Объявляет — int32 DummyLocalUniverseID;
170     Цикл с условием — while (RawListener->DequeueSignal(this, Signal, DummyLocalUniverseID))
172       Записывает в ExternUniverseToSignalForReplicationMap.FindOrAdd(Signal->ExternUniverseID) значение Signal
176     Перебор — for (const TTuple<int32, FDMXSignalSharedPtr>& ExternUniverseToSignalPair : ExternUniverseToSignalForReplicationMap)
178       Объявляет — FDMXDisplayClusterPacket DMXDisplayClusterPacket(ExternUniverseToSignalPair.Value, PortIndex);
180       Объявляет — FArrayWriter ArrayWriter;
181       Вызывает DMXDisplayClusterPacket.Serialize(ArrayWriter)
183       Объявляет — FDisplayClusterClusterEventBinary ClusterEvent;
184       Записывает в ClusterEvent.bIsSystemEvent значение true
185       Записывает в ClusterEvent.bShouldDiscardOnRepeat значение false
186       Записывает в ClusterEvent.EventId значение DMXnDisplayReplicationEventID
187       Записывает в ClusterEvent.EventData значение MoveTemp(ArrayWriter)
188       Объявляет — constexpr bool bEmitFromPrimaryOnly = false;
189       Вызывает ClusterManager->EmitClusterEventBinary(ClusterEvent, bEmitFromPrimaryOnly)
```

<a id="sym-865982"></a>

## FDMXDisplayClusterReplicator::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 195 · function

```
ETickableTickType FDMXDisplayClusterReplicator::GetTickableTickType() const
```

AST · строки 195–198

```
197 Возвращает TickType
```

<a id="sym-865983"></a>

## FDMXDisplayClusterReplicator::GetStatId

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.cpp, строка 200 · function

```
TStatId FDMXDisplayClusterReplicator::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDMXDisplayClusterReplicator, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDMXDisplayClusterReplicator, STATGROUP_Tickables)
```

<a id="sym-865984"></a>

## FDMXDisplayClusterReplicator::FDMXDisplayClusterReplicator

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 20 · prototype

```
FDMXDisplayClusterReplicator::FDMXDisplayClusterReplicator()
```

[Разбор связанной реализации](symbols-0866.md#sym-865977)

<a id="sym-865985"></a>

## FDMXDisplayClusterReplicator::~FDMXDisplayClusterReplicator

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 22 · prototype

```
FDMXDisplayClusterReplicator::~FDMXDisplayClusterReplicator()
```

[Разбор связанной реализации](symbols-0866.md#sym-865979)

<a id="sym-865986"></a>

## FDMXDisplayClusterReplicator::OnClusterEventReceived

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 26 · prototype

```
void FDMXDisplayClusterReplicator::OnClusterEventReceived(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0866.md#sym-865980)

Комментарий исходника

```
Called whena cluster event was received
```

<a id="sym-865987"></a>

## FDMXDisplayClusterReplicator::Tick

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 29 · prototype

```
void FDMXDisplayClusterReplicator::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0866.md#sym-865981)

Комментарий исходника

```
~Begin FTickableGameObject interface
```

<a id="sym-865988"></a>

## FDMXDisplayClusterReplicator::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 30 · function

```
bool FDMXDisplayClusterReplicator::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-865989"></a>

## FDMXDisplayClusterReplicator::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 31 · prototype

```
ETickableTickType FDMXDisplayClusterReplicator::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865982)

<a id="sym-865990"></a>

## FDMXDisplayClusterReplicator::GetStatId

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/Private/DMXDisplayClusterReplicator.h, строка 32 · prototype

```
TStatId FDMXDisplayClusterReplicator::GetStatId() const
```

[Разбор связанной реализации](symbols-0866.md#sym-865983)

<a id="sym-865991"></a>

## FDMXDisplayClusterLightCardActorData::Apply

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 48 · function

```
void FDMXDisplayClusterLightCardActorData::Apply(ADisplayClusterLightCardActor * Actor)
```

AST · строки 48–251

```
50 Если (!Actor || Actor->IsProxy())
52   Завершает вызов без значения
56 Если (!bDMXInput.IsSet() || !bDMXInput.GetValue())
58   Завершает вызов без значения
61 Объявляет — bool bNeedsUpdateLightCardTransform = false;
62 Объявляет — bool bNeedsUpdateLightCardMaterialInstance = false;
63 Объявляет — bool bNeedsUpdatePolygonTexture = false;
65 Если (DistanceFromCenter.IsSet() && Actor->DistanceFromCenter != DistanceFromCenter)
67   Записывает в Actor->DistanceFromCenter значение DistanceFromCenter.GetValue()
68   Записывает в bNeedsUpdateLightCardTransform значение true
71 Если (Actor->bIsUVLightCard && Longitude.IsSet() && Latitude.IsSet() && (Actor->UVCoordinates.X != Longitude.GetValue() || Actor->UVCoordinates.Y != Latitude.GetValue()))
76   Записывает в Actor->UVCoordinates значение FVector2D(Longitude.GetValue(), Latitude.GetValue())
77   Записывает в bNeedsUpdateLightCardTransform значение true
79 Иначе
82   Если (Longitude.IsSet() && Actor->Longitude != Longitude)
84     Записывает в Actor->Longitude значение Longitude.GetValue()
85     Записывает в bNeedsUpdateLightCardTransform значение true
88   Если (Latitude.IsSet() && Actor->Latitude != Latitude)
90     Записывает в Actor->Latitude значение Latitude.GetValue()
91     Записывает в bNeedsUpdateLightCardTransform значение true
95 Если (Spin.IsSet() && Actor->Spin != Spin)
97   Записывает в Actor->Spin значение Spin.GetValue()
98   Записывает в bNeedsUpdateLightCardTransform значение true
101 Если (Yaw.IsSet() && Actor->Yaw != Yaw)
103   Записывает в Actor->Yaw значение Yaw.GetValue()
104   Записывает в bNeedsUpdateLightCardTransform значение true
107 Если (Pitch.IsSet() && Actor->Pitch != Pitch)
109   Записывает в Actor->Pitch значение Pitch.GetValue()
110   Записывает в bNeedsUpdateLightCardTransform значение true
113 Если (ScaleX.IsSet() && Actor->Scale.X != ScaleX)
115   Записывает в Actor->Scale.X значение ScaleX.GetValue()
116   Записывает в bNeedsUpdateLightCardTransform значение true
119 Если (ScaleY.IsSet() && Actor->Scale.Y != ScaleY)
121   Записывает в Actor->Scale.Y значение ScaleY.GetValue()
122   Записывает в bNeedsUpdateLightCardTransform значение true
125 Если (Mask.IsSet() && Actor->Mask != Mask)
127   Записывает в Actor->Mask значение Mask.GetValue()
128   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
131 Если (ColorR.IsSet() && Actor->Color.R != ColorR)
133   Записывает в Actor->Color.R значение ColorR.GetValue()
134   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
137 Если (ColorG.IsSet() && Actor->Color.G != ColorG)
139   Записывает в Actor->Color.G значение ColorG.GetValue()
140   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
143 Если (ColorB.IsSet() && Actor->Color.B != ColorB)
145   Записывает в Actor->Color.B значение ColorB.GetValue()
146   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
149 Если (ColorA.IsSet() && Actor->Color.A != ColorA)
151   Записывает в Actor->Color.A значение ColorA.GetValue()
152   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
155 Если (Temperature.IsSet() && Actor->Temperature != Temperature)
157   Записывает в Actor->Temperature значение Temperature.GetValue()
158   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
161 Если (Tint.IsSet() && Actor->Tint != Tint)
163   Записывает в Actor->Tint значение Tint.GetValue()
164   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
167 Если (Exposure.IsSet() && Actor->Exposure != Exposure)
169   Записывает в Actor->Exposure значение Exposure.GetValue()
170   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
173 Если (Gain.IsSet() && Actor->Gain != Gain)
175   Записывает в Actor->Gain значение Gain.GetValue()
176   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
179 Если (Opacity.IsSet() && Actor->Opacity != Opacity)
181   Записывает в Actor->Opacity значение Opacity.GetValue()
182   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
185 Если (Feathering.IsSet() && Actor->Feathering != Feathering)
187   Записывает в Actor->Feathering значение Feathering.GetValue()
188   Записывает в bNeedsUpdatePolygonTexture значение true
189   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
192 Если (bAlphaGradientEnable.IsSet() && Actor->AlphaGradient.bEnableAlphaGradient != bAlphaGradientEnable)
194   Записывает в Actor->AlphaGradient.bEnableAlphaGradient значение bAlphaGradientEnable.GetValue()
195   Записывает в bNeedsUpdateLightCardMaterialInstance значение true
199 Если (IsAlphaGradientEnabled())
201   Если (StartingAlpha.IsSet() && Actor->AlphaGradient.StartingAlpha != StartingAlpha)
203     Записывает в Actor->AlphaGradient.StartingAlpha значение StartingAlpha.GetValue()
204     Записывает в bNeedsUpdateLightCardMaterialInstance значение true
207   Если (EndingAlpha.IsSet() && Actor->AlphaGradient.EndingAlpha != EndingAlpha)
209     Записывает в Actor->AlphaGradient.EndingAlpha значение EndingAlpha.GetValue()
210     Записывает в bNeedsUpdateLightCardMaterialInstance значение true
213   Если (GradientAngle.IsSet() && Actor->AlphaGradient.Angle != GradientAngle)
215     Записывает в Actor->AlphaGradient.Angle значение GradientAngle.GetValue()
216     Записывает в bNeedsUpdateLightCardMaterialInstance значение true
221 Если (bNeedsUpdateLightCardTransform)
223   Вызывает Actor->UpdateStageActorTransform()
226   Если (Actor->bAlwaysFlushToWall)
228     Вызывает Actor->MakeFlushToWall()
232 Если (bNeedsUpdateLightCardMaterialInstance)
234   Вызывает Actor->UpdateLightCardMaterialInstance()
237 Если (bNeedsUpdatePolygonTexture)
239   Вызывает Actor->UpdatePolygonTexture()
242 Ветка препроцессора — #if WITH_EDITOR
243   Если (bNeedsUpdateLightCardTransform || bNeedsUpdateLightCardMaterialInstance || bNeedsUpdatePolygonTexture)
247     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
248     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Actor, EmptyPropertyChangedEvent)
```

<a id="sym-865992"></a>

## FDMXDisplayClusterLightCardActorData::SetDMXInput

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 253 · function

```
void FDMXDisplayClusterLightCardActorData::SetDMXInput(uint8 ShouldInputDMXValue)
```

AST · строки 253–256

```
255 Записывает в bDMXInput значение ShouldInputDMXValue > DMX_MAX_VALUE / 2
```

<a id="sym-865993"></a>

## FDMXDisplayClusterLightCardActorData::SetDistanceFromCenter

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 258 · function

```
void FDMXDisplayClusterLightCardActorData::SetDistanceFromCenter(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 258–261

```
260 Записывает в DistanceFromCenter значение FMath::Lerp(ValueRanges.MinDistanceFromCenter, ValueRanges.MaxDistanceFromCenter, NormalizedValue)
```

<a id="sym-865994"></a>

## FDMXDisplayClusterLightCardActorData::SetLongitude

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 263 · function

```
void FDMXDisplayClusterLightCardActorData::SetLongitude(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges,bool bIsUVLightCard)
```

AST · строки 263–273

```
265 Если (bIsUVLightCard)
267   Записывает в Longitude значение FMath::Lerp(ValueRanges.MinLongitudeU, ValueRanges.MaxLongitudeU, NormalizedValue)
269 Иначе
271   Записывает в Longitude значение FMath::Lerp(ValueRanges.MinLongitude, ValueRanges.MaxLongitude, NormalizedValue)
```

<a id="sym-865995"></a>

## FDMXDisplayClusterLightCardActorData::SetLatitude

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 275 · function

```
void FDMXDisplayClusterLightCardActorData::SetLatitude(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges,bool bIsUVLightCard)
```

AST · строки 275–285

```
277 Если (bIsUVLightCard)
279   Записывает в Latitude значение FMath::Lerp(ValueRanges.MinLatitudeV, ValueRanges.MaxLatitudeV, NormalizedValue)
281 Иначе
283   Записывает в Latitude значение FMath::Lerp(ValueRanges.MinLatitude, ValueRanges.MaxLatitude, NormalizedValue)
```

<a id="sym-865996"></a>

## FDMXDisplayClusterLightCardActorData::SetSpin

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 287 · function

```
void FDMXDisplayClusterLightCardActorData::SetSpin(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 287–290

```
289 Записывает в Spin значение FMath::Lerp(ValueRanges.MinSpin, ValueRanges.MaxSpin, NormalizedValue)
```

<a id="sym-865997"></a>

## FDMXDisplayClusterLightCardActorData::SetPitch

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 292 · function

```
void FDMXDisplayClusterLightCardActorData::SetPitch(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 292–295

```
294 Записывает в Pitch значение FMath::Lerp(ValueRanges.MinPitch, ValueRanges.MaxPitch, NormalizedValue)
```

<a id="sym-865998"></a>

## FDMXDisplayClusterLightCardActorData::SetYaw

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 297 · function

```
void FDMXDisplayClusterLightCardActorData::SetYaw(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 297–300

```
299 Записывает в Yaw значение FMath::Lerp(ValueRanges.MinYaw, ValueRanges.MaxYaw, NormalizedValue)
```

<a id="sym-865999"></a>

## FDMXDisplayClusterLightCardActorData::SetScaleX

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 302 · function

```
void FDMXDisplayClusterLightCardActorData::SetScaleX(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 302–305

```
304 Записывает в ScaleX значение FMath::Lerp(ValueRanges.MinScale.X, ValueRanges.MaxScale.X, NormalizedValue)
```

<a id="sym-866000"></a>

## FDMXDisplayClusterLightCardActorData::SetScaleY

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 307 · function

```
void FDMXDisplayClusterLightCardActorData::SetScaleY(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 307–310

```
309 Записывает в ScaleY значение FMath::Lerp(ValueRanges.MinScale.Y, ValueRanges.MaxScale.Y, NormalizedValue)
```

