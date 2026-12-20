# Записи 1148001–1149000

[По модулям](README.md) · [Предыдущий том](symbols-1148.md) · [Следующий том](symbols-1150.md)

<a id="sym-1148001"></a>

## FLevelModel::OnAssetRenamed

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 51 · function

```
void FLevelModel::OnAssetRenamed(const FAssetData & AssetData,const FString & OldObjectPath)
```

AST · строки 51–60

```
53 Объявляет — const FString CurrentPackage = GetLongPackageName().ToString();
55 Если (FPackageName::ObjectPathToPackageName(OldObjectPath) == CurrentPackage)
57   Вызывает UpdateAsset(AssetData)
58   Вызывает UpdateDisplayName()
```

<a id="sym-1148002"></a>

## FLevelModel::SetLevelSelectionFlag

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 62 · function

```
void FLevelModel::SetLevelSelectionFlag(bool bSelectedFlag)
```

Выполняет присваивание bSelected из bSelectedFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в bSelected значение bSelectedFlag
```

<a id="sym-1148003"></a>

## FLevelModel::GetLevelSelectionFlag

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 67 · function

```
bool FLevelModel::GetLevelSelectionFlag() const
```

AST · строки 67–70

```
69 Возвращает bSelected
```

<a id="sym-1148004"></a>

## FLevelModel::SetLevelExpansionFlag

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 72 · function

```
void FLevelModel::SetLevelExpansionFlag(bool bExpandedFlag)
```

Выполняет присваивание bExpanded из bExpandedFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bExpanded значение bExpandedFlag
```

<a id="sym-1148005"></a>

## FLevelModel::GetLevelExpansionFlag

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 77 · function

```
bool FLevelModel::GetLevelExpansionFlag() const
```

AST · строки 77–80

```
79 Возвращает bExpanded
```

<a id="sym-1148006"></a>

## FLevelModel::SetLevelFilteredOutFlag

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 82 · function

```
void FLevelModel::SetLevelFilteredOutFlag(bool bFiltredOutFlag)
```

Выполняет присваивание bFilteredOut из bFiltredOutFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bFilteredOut значение bFiltredOutFlag
```

<a id="sym-1148007"></a>

## FLevelModel::GetLevelFilteredOutFlag

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 87 · function

```
bool FLevelModel::GetLevelFilteredOutFlag() const
```

AST · строки 87–90

```
89 Возвращает bFilteredOut
```

<a id="sym-1148008"></a>

## FLevelModel::GetDisplayName

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 92 · function

```
FString FLevelModel::GetDisplayName() const
```

AST · строки 92–95

```
94 Возвращает DisplayName
```

<a id="sym-1148009"></a>

## FLevelModel::GetPackageFileName

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 97 · function

```
FString FLevelModel::GetPackageFileName() const
```

AST · строки 97–108

```
99 Объявляет — const FName LocalPackageName = GetLongPackageName();
100 Если (LocalPackageName != NAME_None)
102   Возвращает FPackageName::LongPackageNameToFilename(LocalPackageName.ToString(), FPackageName::GetMapPackageExtension())
104 Иначе
106   Возвращает FString()
```

<a id="sym-1148010"></a>

## FLevelModel::Accept

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 110 · function

```
void FLevelModel::Accept(FLevelModelVisitor & Vistor)
```

AST · строки 110–118

```
112 Вызывает Vistor.Visit(*this)
114 Цикл — for (auto It = AllChildren.CreateIterator(); It; ++It)
116   Вызывает (*It)->Accept(Vistor)
```

<a id="sym-1148011"></a>

## FLevelModel::Update

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 120 · function

```
void FLevelModel::Update()
```

AST · строки 120–124

```
122 Вызывает UpdateLevelActorsCount()
123 Вызывает BroadcastChangedEvent()
```

<a id="sym-1148012"></a>

## FLevelModel::UpdateVisuals

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 126 · function

```
void FLevelModel::UpdateVisuals()
```

Передаёт управление BroadcastChangedEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает BroadcastChangedEvent()
```

<a id="sym-1148013"></a>

## FLevelModel::IsSimulating

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 131 · function

```
bool FLevelModel::IsSimulating() const
```

Возвращает результат LevelCollectionModel.IsSimulating без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает LevelCollectionModel.IsSimulating()
```

<a id="sym-1148014"></a>

## FLevelModel::IsCurrent

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 136 · function

```
bool FLevelModel::IsCurrent() const
```

AST · строки 136–144

```
138 Если (GetLevelObject())
140   Возвращает GetLevelObject()->IsCurrentLevel()
143 Возвращает false
```

<a id="sym-1148015"></a>

## FLevelModel::IsPersistent

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 146 · function

```
bool FLevelModel::IsPersistent() const
```

AST · строки 146–149

```
148 Возвращает LevelCollectionModel.GetWorld()->PersistentLevel == GetLevelObject()
```

<a id="sym-1148016"></a>

## FLevelModel::IsEditable

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 151 · function

```
bool FLevelModel::IsEditable() const
```

AST · строки 151–154

```
153 Возвращает (IsLoaded() == true && IsLocked() == false)
```

<a id="sym-1148017"></a>

## FLevelModel::IsDirty

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 156 · function

```
bool FLevelModel::IsDirty() const
```

AST · строки 156–164

```
158 Если (GetLevelObject())
160   Возвращает GetLevelObject()->GetOutermost()->IsDirty()
163 Возвращает false
```

<a id="sym-1148018"></a>

## FLevelModel::IsLightingScenario

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 166 · function

```
bool FLevelModel::IsLightingScenario() const
```

AST · строки 166–174

```
168 Если (GetLevelObject())
170   Возвращает GetLevelObject()->bIsLightingScenario
173 Возвращает false
```

<a id="sym-1148019"></a>

## FLevelModel::SetIsLightingScenario

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 176 · function

```
void FLevelModel::SetIsLightingScenario(bool bNew)
```

AST · строки 176–182

```
178 Если (GetLevelObject())
180   Вызывает GetLevelObject()->SetLightingScenario(bNew)
```

<a id="sym-1148020"></a>

## FLevelModel::IsLoaded

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 184 · function

```
bool FLevelModel::IsLoaded() const
```

AST · строки 184–187

```
186 Возвращает (LevelCollectionModel.IsSimulating() ? SimulationStatus.bLoaded : (GetLevelObject() != NULL))
```

<a id="sym-1148021"></a>

## FLevelModel::IsLoading

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 189 · function

```
bool FLevelModel::IsLoading() const
```

AST · строки 189–192

```
191 Возвращает (LevelCollectionModel.IsSimulating() ? SimulationStatus.bLoading : bLoadingLevel)
```

<a id="sym-1148022"></a>

## FLevelModel::IsVisibleInEditor

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 194 · function

```
bool FLevelModel::IsVisibleInEditor() const
```

AST · строки 194–216

```
196 Если (LevelCollectionModel.IsSimulating())
198   Возвращает SimulationStatus.bVisible
200 Иначе
202   Объявляет — ULevel* Level = GetLevelObject();
203   Если (Level)
205     Если (ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(Level))
207       Возвращает StreamingLevel->ShouldBeVisible()
209     Иначе
211       Возвращает FLevelUtils::IsLevelVisible(Level)
214   Возвращает false
```

<a id="sym-1148023"></a>

## FLevelModel::IsVisibleInGame

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 218 · function

```
bool FLevelModel::IsVisibleInGame() const
```

AST · строки 218–234

```
220 Объявляет — ULevel* Level = GetLevelObject();
221 Если (!Level)
223   Возвращает false
227 Если (Level->IsPersistentLevel())
229   Возвращает true
232 Объявляет — ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(Level);
233 Возвращает StreamingLevel && StreamingLevel->GetShouldBeVisibleFlag()
```

<a id="sym-1148024"></a>

## FLevelModel::IsLocked

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 236 · function

```
bool FLevelModel::IsLocked() const
```

AST · строки 236–245

```
238 Объявляет — ULevel* Level = GetLevelObject();
239 Если (Level)
241   Возвращает FLevelUtils::IsLevelLocked(Level)
244 Возвращает false
```

<a id="sym-1148025"></a>

## FLevelModel::IsFileReadOnly

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 247 · function

```
bool FLevelModel::IsFileReadOnly() const
```

AST · строки 247–261

```
249 Если (HasValidPackage())
251   Объявляет — FName PackageName = GetLongPackageName();
253   Объявляет — FString PackageFileName;
254   Если (FPackageName::DoesPackageExist(PackageName.ToString(), &PackageFileName))
256     Возвращает IFileManager::Get().IsReadOnly(*PackageFileName)
260 Возвращает false
```

<a id="sym-1148026"></a>

## FLevelModel::IsUserManaged

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 263 · function

```
bool FLevelModel::IsUserManaged() const
```

AST · строки 263–275

```
265 Объявляет — ULevel* Level = GetLevelObject();
266 Если (Level)
268   Если (ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(Level))
270     Возвращает StreamingLevel->IsUserManaged()
274 Возвращает true
```

<a id="sym-1148027"></a>

## FLevelModel::LoadLevel

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 277 · function

```
void FLevelModel::LoadLevel()
```

AST · строки 277–280

```
278 Пустое тело функции.
```

<a id="sym-1148028"></a>

## FLevelModel::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 282 · function

```
void FLevelModel::SetVisibleInEditor(bool bVisible)
```

AST · строки 282–287

```
284 Объявляет — TArray<FLevelModel*> LevelModels({ this });
285 Объявляет — TArray<bool> bAreVisible({ bVisible });
286 Вызывает FLevelModel::SetVisibleInEditor(LevelModels, bAreVisible)
```

<a id="sym-1148029"></a>

## FLevelModel::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 289 · function

```
void FLevelModel::SetVisibleInEditor(TArray<FLevelModel * > & LevelModels,const TArray<bool> & bAreVisible)
```

AST · строки 289–337

```
292 Если (LevelModels.Num() == 0 || LevelModels.Num() != bAreVisible.Num())
294   Завершает вызов без значения
297 Объявляет — TArray<ULevel*> Levels;
298 Объявляет — TArray<bool> bAreVisibleCleaned;
299 Объявляет — TArray<bool> bOldAreDirty;
300 Цикл — for (int32 LevelModelIdx = 0; LevelModelIdx < LevelModels.Num(); ++LevelModelIdx)
302   Объявляет — FLevelModel* LevelModel = LevelModels[LevelModelIdx];
304   Если (LevelModel->IsVisibleInEditor() == bAreVisible[LevelModelIdx])
306     Переходит к следующей итерации — continue;
309   Вызывает Levels.Add(LevelModel->GetLevelObject())
310   Вызывает bAreVisibleCleaned.Add(bAreVisible[LevelModelIdx])
311   Вызывает bOldAreDirty.Add(LevelModel->IsDirty())
314 Если (Levels.Num() == 0)
316   Завершает вызов без значения
319 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleVisibility", "Toggle Level Visibility"));
322 Вызывает EditorLevelUtils::SetLevelsVisibility(Levels, bAreVisibleCleaned, false)
325 Цикл — for (int32 LevelModelIdx = 0; LevelModelIdx < Levels.Num(); ++LevelModelIdx)
327   Если (!bOldAreDirty[LevelModelIdx])
330     Объявляет — ULevel* Level = Levels[LevelModelIdx];
331     Если (Level)
333       Вызывает Level->GetOutermost()->SetDirtyFlag(false)
```

<a id="sym-1148030"></a>

## FLevelModel::SetVisibleInGame

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 339 · function

```
void FLevelModel::SetVisibleInGame(TArray<FLevelModel * > & LevelModels,const TArray<bool> & bAreVisible)
```

AST · строки 339–362

```
341 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleGameVisibility", "Toggle Game Visibility"));
342 Объявляет — bool bMadeChange = false;
344 Цикл — for (int32 i = 0; i < LevelModels.Num(); ++i)
346   Объявляет — ULevel* Level = LevelModels[i]->GetLevelObject();
347   Объявляет — ULevelStreaming* LevelStreaming = FLevelUtils::FindStreamingLevel(Level);
348   Объявляет — const bool bShouldBeVisible = bAreVisible[i];
349   Если (LevelStreaming && LevelStreaming->GetShouldBeVisibleFlag() != bShouldBeVisible)
351     Записывает в bMadeChange значение true
352     Вызывает Level->Modify()
353     Вызывает LevelStreaming->Modify()
354     Вызывает LevelStreaming->SetShouldBeVisible(bShouldBeVisible)
358 Если (!bMadeChange)
360   Вызывает Transaction.Cancel()
```

<a id="sym-1148031"></a>

## FLevelModel::SetLocked

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 364 · function

```
void FLevelModel::SetLocked(bool bLocked)
```

AST · строки 364–419

```
366 Если (LevelCollectionModel.IsReadOnly())
368   Завершает вызов без значения
371 Объявляет — ULevel* Level = GetLevelObject();
373 Если (Level == NULL)
375   Завершает вызов без значения
379 Если (bLocked == IsLocked())
381   Завершает вызов без значения
385 Если (bLocked)
387   Вызывает DeselectAllSurfaces()
389   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
390   Объявляет — TSharedPtr<ILevelEditor> Editor = LevelEditorModule.GetFirstLevelEditor();
391   Объявляет — UTypedElementSelectionSet* SelectionSet = Editor->GetMutableElementSelectionSet();
392   Объявляет — TArray<FTypedElementHandle> LevelElementHandles;
394   Вызывает LevelElementHandles.Reserve(Level->Actors.Num())
397   Вызывает SelectionSet->ForEachSelectedElement<ITypedElementWorldInterface>( [Level, &LevelElementHandles](const TTypedElement<ITypedElementWorldInterface>& Element) { if (Element.GetOwnerLevel() == Level) { LevelElementHandles.Add(Element); } return true; })
408   Вызывает SelectionSet->DeselectElements(LevelElementHandles, FTypedElementSelectionOptions())
411   Вызывает GEditor->NoteSelectionChange()
418 Вызывает FLevelUtils::ToggleLevelLock(Level)
```

<a id="sym-1148032"></a>

## FLevelModel::SetLocked::__anon4b75e01a0102

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 399 · function

```
FLevelModel::SetLocked::__anon4b75e01a0102(const TTypedElement<ITypedElementWorldInterface>& Element)
```

Лямбда AST · строки 399–405

```
398 Захват лямбды — [Level, &LevelElementHandles]
400 Если (Element.GetOwnerLevel() == Level)
402   Вызывает LevelElementHandles.Add(Element)
404 Возвращает true
```

<a id="sym-1148033"></a>

## FLevelModel::MakeLevelCurrent

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 421 · function

```
void FLevelModel::MakeLevelCurrent()
```

AST · строки 421–480

```
423 Если (LevelCollectionModel.IsReadOnly())
425   Завершает вызов без значения
428 Если (!IsLoaded())
431   Объявляет — FLevelModelList LevelsList;
431   Вызывает LevelsList.Add(this->AsShared())
432   Вызывает LevelCollectionModel.LoadLevels(LevelsList)
435 Объявляет — ULevel* Level = GetLevelObject();
436 Если (Level == NULL)
438   Завершает вызов без значения
442 Если (!FLevelUtils::IsLevelLocked(Level))
445   Если (LevelCollectionModel.GetWorld()->SetCurrentLevel(Level))
447     Вызывает FEditorDelegates::NewCurrentLevel.Broadcast()
450     Объявляет — bool bDeselectedSomething = false;
451     Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
453       Объявляет — AActor* Actor = static_cast<AActor*>(*It);
454       Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
456       Объявляет — ABrush* Brush = Cast< ABrush >( Actor );
457       Если (Brush && FActorEditorUtils::IsABuilderBrush(Brush))
459         Вызывает GEditor->SelectActor(Actor, /*bInSelected=*/ false, /*bNotify=*/ false)
460         Записывает в bDeselectedSomething значение true
465     Если (bDeselectedSomething)
467       Вызывает GEditor->NoteSelectionChange()
472   Вызывает LevelCollectionModel.ShowLevelsInEditor({ AsShared() })
474 Иначе
476   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_OperationDisallowedOnLockedLevelMakeLevelCurrent", "MakeLevelCurrent: The requested operation could not be completed because the level is locked."))
479 Вызывает Update()
```

<a id="sym-1148034"></a>

## FLevelModel::HitTest2D

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 482 · function

```
bool FLevelModel::HitTest2D(const FVector2D & Point) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 482–485

```
484 Возвращает false
```

<a id="sym-1148035"></a>

## FLevelModel::GetLevelPosition2D

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 487 · function

```
FVector2D FLevelModel::GetLevelPosition2D() const
```

AST · строки 487–490

```
489 Возвращает FVector2D::ZeroVector
```

<a id="sym-1148036"></a>

## FLevelModel::GetLevelSize2D

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 492 · function

```
FVector2D FLevelModel::GetLevelSize2D() const
```

AST · строки 492–495

```
494 Возвращает FVector2D::ZeroVector
```

<a id="sym-1148037"></a>

## FLevelModel::GetLevelBounds

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 497 · function

```
FBox FLevelModel::GetLevelBounds() const
```

Возвращает результат FBox с аргументами ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает FBox(ForceInit)
```

<a id="sym-1148038"></a>

## FLevelModel::GetLevelTranslationDelta

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 502 · function

```
FVector2D FLevelModel::GetLevelTranslationDelta() const
```

AST · строки 502–505

```
504 Возвращает LevelTranslationDelta
```

<a id="sym-1148039"></a>

## FLevelModel::SetLevelTranslationDelta

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 507 · function

```
void FLevelModel::SetLevelTranslationDelta(FVector2D InAbsoluteDelta)
```

AST · строки 507–515

```
509 Записывает в LevelTranslationDelta значение InAbsoluteDelta
511 Цикл — for (auto It = AllChildren.CreateIterator(); It; ++It)
513   Вызывает (*It)->SetLevelTranslationDelta(InAbsoluteDelta)
```

<a id="sym-1148040"></a>

## FLevelModel::GetLevelColor

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 517 · function

```
FLinearColor FLevelModel::GetLevelColor() const
```

AST · строки 517–522

```
521 Возвращает FLinearColor::White
```

<a id="sym-1148041"></a>

## FLevelModel::SetLevelColor

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 524 · function

```
void FLevelModel::SetLevelColor(FLinearColor InColor)
```

AST · строки 524–528

```
525 Пустое тело функции.
```

<a id="sym-1148042"></a>

## FLevelModel::IsVisibleInCompositionView

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 530 · function

```
bool FLevelModel::IsVisibleInCompositionView() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 530–533

```
532 Возвращает false
```

<a id="sym-1148043"></a>

## FLevelModel::HasKismet

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 535 · function

```
bool FLevelModel::HasKismet() const
```

AST · строки 535–538

```
537 Возвращает (GetLevelObject() != NULL)
```

<a id="sym-1148044"></a>

## FLevelModel::OpenKismet

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 540 · function

```
void FLevelModel::OpenKismet()
```

AST · строки 540–563

```
542 Если (LevelCollectionModel.IsReadOnly())
544   Завершает вызов без значения
547 Объявляет — ULevel* Level = GetLevelObject();
549 Если (Level == NULL)
551   Завершает вызов без значения
554 Объявляет — ULevelScriptBlueprint* LevelScriptBlueprint = Level->GetLevelScriptBlueprint();
555 Если (LevelScriptBlueprint)
557   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LevelScriptBlueprint)
559 Иначе
561   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "UnableToCreateLevelScript", "Unable to find or create a level blueprint for this level.") )
```

<a id="sym-1148045"></a>

## FLevelModel::AttachTo

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 565 · function

```
bool FLevelModel::AttachTo(TSharedPtr<FLevelModel> InParent)
```

AST · строки 565–593

```
567 Если (LevelCollectionModel.IsReadOnly() || !IsLoaded() || IsPersistent() || InParent.IsValid() == false || InParent.Get() == this || HasDescendant(InParent))
574   Возвращает false
577 Объявляет — TSharedPtr<FLevelModel> CurrentParent = GetParent();
578 Если (CurrentParent.IsValid())
580   Вызывает CurrentParent->RemoveChild(this->AsShared())
583 Записывает в Parent значение InParent
585 Записывает в CurrentParent значение GetParent()
586 Если (CurrentParent.IsValid())
588   Вызывает CurrentParent->AddChild(this->AsShared())
591 Вызывает OnParentChanged()
592 Возвращает true
```

<a id="sym-1148046"></a>

## FLevelModel::OnFilterChanged

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 595 · function

```
void FLevelModel::OnFilterChanged()
```

AST · строки 595–609

```
597 Вызывает FilteredChildren.Empty()
599 Перебор — for (const auto& LevelModel : AllChildren)
601   Вызывает LevelModel->OnFilterChanged()
604   Если (LevelModel->GetChildren().Num() > 0 || LevelCollectionModel.PassesAllFilters(*LevelModel))
606     Вызывает FilteredChildren.Add(LevelModel)
```

<a id="sym-1148047"></a>

## FLevelModel::GetChildren

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 611 · function

```
const FLevelModelList & FLevelModel::GetChildren() const
```

Границы Ctags · строки 611–614

```
613 Возвращает FilteredChildren
```

<a id="sym-1148048"></a>

## FLevelModel::GetParent

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 616 · function

```
TSharedPtr<FLevelModel> FLevelModel::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает Parent.Pin()
```

<a id="sym-1148049"></a>

## FLevelModel::SetParent

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 621 · function

```
void FLevelModel::SetParent(TSharedPtr<FLevelModel> InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 621–624

```
623 Записывает в Parent значение InParent
```

<a id="sym-1148050"></a>

## FLevelModel::RemoveAllChildren

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 626 · function

```
void FLevelModel::RemoveAllChildren()
```

AST · строки 626–630

```
628 Вызывает FilteredChildren.Empty()
629 Вызывает AllChildren.Empty()
```

<a id="sym-1148051"></a>

## FLevelModel::RemoveChild

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 632 · function

```
void FLevelModel::RemoveChild(TSharedPtr<FLevelModel> InChild)
```

AST · строки 632–636

```
634 Вызывает FilteredChildren.Remove(InChild)
635 Вызывает AllChildren.Remove(InChild)
```

<a id="sym-1148052"></a>

## FLevelModel::AddChild

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 638 · function

```
void FLevelModel::AddChild(TSharedPtr<FLevelModel> InChild)
```

AST · строки 638–646

```
640 Вызывает AllChildren.AddUnique(InChild)
642 Если (LevelCollectionModel.PassesAllFilters(*InChild))
644   Вызывает FilteredChildren.Add(InChild)
```

<a id="sym-1148053"></a>

## FLevelModel::HasAncestor

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 648 · function

```
bool FLevelModel::HasAncestor(const TSharedPtr<FLevelModel> & InLevel) const
```

AST · строки 648–662

```
650 Объявляет — TSharedPtr<FLevelModel> ParentModel = GetParent();
651 Цикл с условием — while (ParentModel.IsValid())
653   Если (ParentModel == InLevel)
655     Возвращает true
658   Записывает в ParentModel значение ParentModel->GetParent()
661 Возвращает false
```

<a id="sym-1148054"></a>

## FLevelModel::HasDescendant

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 664 · function

```
bool FLevelModel::HasDescendant(const TSharedPtr<FLevelModel> & InLevel) const
```

AST · строки 664–680

```
666 Если (AllChildren.Find(InLevel) != INDEX_NONE)
668   Возвращает true
671 Цикл — for (auto It = AllChildren.CreateConstIterator(); It; ++It)
673   Если ((*It)->HasDescendant(InLevel))
675     Возвращает true
679 Возвращает false
```

<a id="sym-1148055"></a>

## FLevelModel::OnDrop

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 682 · function

```
void FLevelModel::OnDrop(const TSharedPtr<FLevelDragDropOp> & Op)
```

AST · строки 682–684

```
683 Пустое тело функции.
```

<a id="sym-1148056"></a>

## FLevelModel::IsGoodToDrop

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 686 · function

```
bool FLevelModel::IsGoodToDrop(const TSharedPtr<FLevelDragDropOp> & Op) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 686–689

```
688 Возвращает false
```

<a id="sym-1148057"></a>

## FLevelModel::OnLevelAddedToWorld

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 691 · function

```
void FLevelModel::OnLevelAddedToWorld(ULevel * InLevel)
```

Передаёт управление UpdateLevelActorsCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 691–694

```
693 Вызывает UpdateLevelActorsCount()
```

<a id="sym-1148058"></a>

## FLevelModel::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 696 · function

```
void FLevelModel::OnLevelRemovedFromWorld()
```

Передаёт управление UpdateLevelActorsCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает UpdateLevelActorsCount()
```

<a id="sym-1148059"></a>

## FLevelModel::BroadcastChangedEvent

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 701 · function

```
void FLevelModel::BroadcastChangedEvent()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 701–704

```
703 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1148060"></a>

## FLevelModel::UpdateSimulationStatus

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 706 · function

```
void FLevelModel::UpdateSimulationStatus(ULevelStreaming * StreamingLevel)
```

AST · строки 706–736

```
708 Записывает в SimulationStatus значение FSimulationLevelStatus()
711 Если (IsPersistent())
713   Записывает в SimulationStatus.bLoaded значение true
714   Записывает в SimulationStatus.bVisible значение true
715   Завершает вызов без значения
718 Если (StreamingLevel == nullptr)
720   Завершает вызов без значения
723 Если (StreamingLevel->GetLoadedLevel())
725   Записывает в SimulationStatus.bLoaded значение true
727   Если (StreamingLevel->GetLoadedLevel()->bIsVisible)
729     Записывает в SimulationStatus.bVisible значение true
732 Иначе
732   Если (StreamingLevel->HasLoadRequestPending())
734     Записывает в SimulationStatus.bLoading значение true
```

<a id="sym-1148061"></a>

## FLevelModel::DeselectAllSurfaces

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 738 · function

```
void FLevelModel::DeselectAllSurfaces()
```

AST · строки 738–757

```
740 Объявляет — ULevel* Level = GetLevelObject();
742 Если (Level == NULL)
744   Завершает вызов без значения
747 Объявляет — UModel* Model = Level->Model;
748 Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < Model->Surfs.Num(); ++SurfaceIndex)
750   Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
751   Если (Surf.PolyFlags & PF_Selected)
753     Вызывает Model->ModifySurf(SurfaceIndex, false)
754     Обновляет Surf.PolyFlags операцией &= с ~PF_Selected
```

<a id="sym-1148062"></a>

## FLevelModel::DeselectAllActors

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 759 · function

```
void FLevelModel::DeselectAllActors()
```

AST · строки 759–780

```
761 Объявляет — ULevel* Level = GetLevelObject();
763 Если (Level == NULL)
765   Завершает вызов без значения
768 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
769 Вызывает SelectedActors->Modify()
772 Цикл — for (auto It = Level->Actors.CreateIterator(); It; ++It)
774   Объявляет — AActor* CurActor = (*It);
775   Если (CurActor)
777     Вызывает GEditor->SelectActor(CurActor, false, false)
```

<a id="sym-1148063"></a>

## FLevelModel::SelectActors

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 782 · function

```
void FLevelModel::SelectActors(bool bSelect,bool bNotify,bool bSelectEvenIfHidden,const TSharedPtr<ActorFilter> & Filter)
```

AST · строки 782–832

```
785 Если (LevelCollectionModel.IsReadOnly())
787   Завершает вызов без значения
790 Объявляет — ULevel* Level = GetLevelObject();
792 Если (Level == NULL || IsLocked())
794   Завершает вызов без значения
797 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
798 Объявляет — bool bChangesOccurred = false;
801 Цикл — for (auto It = Level->Actors.CreateIterator(); It; ++It)
803   Объявляет — AActor* Actor = (*It);
804   Если (Actor)
806     Если (Filter.IsValid() && !Filter->PassesFilter(Actor))
808       Переходит к следующей итерации — continue;
812     Объявляет — const bool bIsWorldSettings = Actor->IsA(AWorldSettings::StaticClass());
813     Объявляет — const bool bIsBuilderBrush = (Actor->IsA(ABrush::StaticClass()) && FActorEditorUtils::IsABuilderBrush(Actor));
814     Если (bIsWorldSettings || bIsBuilderBrush)
816       Переходит к следующей итерации — continue;
819     Объявляет — bool bNotifyForActor = false;
820     Вызывает GEditor->GetSelectedActors()->Modify()
821     Вызывает GEditor->SelectActor(Actor, bSelect, bNotifyForActor, bSelectEvenIfHidden)
822     Записывает в bChangesOccurred значение true
826 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
828 Если (bNotify)
830   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1148064"></a>

## FLevelModel::ConvertLevelToExternalActors

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 834 · function

```
void FLevelModel::ConvertLevelToExternalActors(bool bUseExternal)
```

AST · строки 834–843

```
836 Объявляет — ULevel* Level = GetLevelObject();
837 Если (Level == nullptr || IsLocked() || !IsUserManaged())
839   Завершает вызов без значения
841 Вызывает Level->Modify()
842 Вызывает Level->ConvertAllActorsToPackaging(bUseExternal)
```

<a id="sym-1148065"></a>

## FLevelModel::CanConvertLevelToExternalActors

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 845 · function

```
bool FLevelModel::CanConvertLevelToExternalActors(bool bToExternal)
```

AST · строки 845–863

```
847 Объявляет — ULevel* Level = GetLevelObject();
848 Если (Level == nullptr || IsLocked() || !IsUserManaged())
850   Возвращает false
853 Объявляет — UPackage* LevelPackage = Level->GetOutermost();
854 Если (Level->IsUsingExternalActors() == bToExternal || LevelPackage == GetTransientPackage() || LevelPackage->HasAnyFlags(RF_Transient) || Level->HasAnyFlags(RF_Transient) || !FPackageName::IsValidLongPackageName(LevelPackage->GetName()))
860   Возвращает false
862 Возвращает true
```

<a id="sym-1148066"></a>

## FLevelModel::UpdateLevelActorsCount

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 865 · function

```
void FLevelModel::UpdateLevelActorsCount()
```

AST · строки 865–891

```
867 Записывает в LevelActorsCount значение 0
868 Объявляет — ULevel* Level = GetLevelObject();
870 Если (Level)
874   Записывает в LevelActorsCount значение Level->Actors.Num()-2
877   Объявляет — int32 NumDeletedActors = 0;
878   Цикл — for (int32 ActorIdx = 0; ActorIdx < Level->Actors.Num(); ++ActorIdx)
880     Если (!Level->Actors[ActorIdx])
882       Операция — ++NumDeletedActors
887   Обновляет LevelActorsCount операцией -= с NumDeletedActors
890 Вызывает UpdateDisplayName()
```

<a id="sym-1148067"></a>

## FLevelModel::UpdateDisplayName

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 893 · function

```
void FLevelModel::UpdateDisplayName()
```

AST · строки 893–922

```
895 Если (IsPersistent())
897   Записывает в DisplayName значение LOCTEXT("PersistentTag", "Persistent Level").ToString()
899 Иначе
901   Записывает в DisplayName значение GetLongPackageName().ToString()
902   Если (!LevelCollectionModel.GetDisplayPathsState())
904     Записывает в DisplayName значение FPackageName::GetShortName(DisplayName)
908 Если (HasValidPackage())
911   Если (LevelCollectionModel.GetDisplayActorsCountState() && IsLoaded())
913     Обновляет DisplayName операцией += с TEXT(" (")
914     Вызывает DisplayName.AppendInt(LevelActorsCount)
915     Обновляет DisplayName операцией += с TEXT(")")
918 Иначе
920   Обновляет DisplayName операцией += с LOCTEXT("MissingLevelErrorText", " [Missing Level] ").ToString()
```

<a id="sym-1148068"></a>

## FLevelModel::GetLightmassSizeString

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 924 · function

```
FString FLevelModel::GetLightmassSizeString() const
```

AST · строки 924–939

```
926 Объявляет — FString MemorySizeString;
927 Объявляет — ULevel* Level = GetLevelObject();
938 Возвращает MemorySizeString
```

<a id="sym-1148069"></a>

## FLevelModel::GetFileSizeString

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 941 · function

```
FString FLevelModel::GetFileSizeString() const
```

AST · строки 941–956

```
943 Объявляет — FString MemorySizeString;
944 Объявляет — ULevel* Level = GetLevelObject();
955 Возвращает MemorySizeString
```

<a id="sym-1148070"></a>

## FLevelModel::GetStreamingClass

Source/Editor/WorldBrowser/Private/LevelModel.cpp, строка 958 · function

```
UClass * FLevelModel::GetStreamingClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 958–961

```
960 Возвращает nullptr
```

<a id="sym-1148071"></a>

## FLevelModelVisitor::~FLevelModelVisitor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 25 · prototype

```
FLevelModelVisitor::~FLevelModelVisitor()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1148072"></a>

## FLevelModelVisitor::Visit

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 26 · prototype

```
void FLevelModelVisitor::Visit(FLevelModel & Item)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1148073"></a>

## FLevelModel::DECLARE_EVENT

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 38 · prototype

```
FLevelModel::DECLARE_EVENT(FLevelModel,FSimpleEvent)
```

Явное объявление · строки 38–38

```
Объявляет событие. Аргументы объявления — (FLevelModel,FSimpleEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1148074"></a>

## FLevelModel::FLevelModel

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 41 · prototype

```
UE_API FLevelModel::FLevelModel(FLevelCollectionModel & InLevelCollectionModel)
```

[Разбор связанной реализации](symbols-1148.md#sym-1147999)

<a id="sym-1148075"></a>

## FLevelModel::~FLevelModel

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 43 · prototype

```
UE_API FLevelModel::~FLevelModel()
```

[Разбор связанной реализации](symbols-1148.md#sym-1148000)

<a id="sym-1148076"></a>

## FLevelModel::Accept

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 46 · prototype

```
UE_API void FLevelModel::Accept(FLevelModelVisitor & Vistor)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148010)

Комментарий исходника

```
Traverses level model hierarchy
```

<a id="sym-1148077"></a>

## FLevelModel::SetLevelSelectionFlag

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 49 · prototype

```
UE_API void FLevelModel::SetLevelSelectionFlag(bool bExpanded)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148002)

Комментарий исходника

```
Sets level selection flag
```

<a id="sym-1148078"></a>

## FLevelModel::GetLevelSelectionFlag

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 52 · prototype

```
UE_API bool FLevelModel::GetLevelSelectionFlag() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148003)

Комментарий исходника

```
@return Level selection flag
```

<a id="sym-1148079"></a>

## FLevelModel::SetLevelExpansionFlag

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 55 · prototype

```
UE_API void FLevelModel::SetLevelExpansionFlag(bool bExpanded)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148004)

Комментарий исходника

```
Sets level child hierarchy expansion flag
```

<a id="sym-1148080"></a>

## FLevelModel::GetLevelExpansionFlag

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 58 · prototype

```
UE_API bool FLevelModel::GetLevelExpansionFlag() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148005)

Комментарий исходника

```
@return Level child hierarchy expansion flag
```

<a id="sym-1148081"></a>

## FLevelModel::SetLevelFilteredOutFlag

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 61 · prototype

```
UE_API void FLevelModel::SetLevelFilteredOutFlag(bool bFiltredOut)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148006)

Комментарий исходника

```
Sets level filtered out flag
```

<a id="sym-1148082"></a>

## FLevelModel::GetLevelFilteredOutFlag

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 64 · prototype

```
UE_API bool FLevelModel::GetLevelFilteredOutFlag() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148007)

Комментарий исходника

```
@return Whether this level model was filtered out
```

<a id="sym-1148083"></a>

## FLevelModel::GetDisplayName

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 67 · prototype

```
UE_API FString FLevelModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148008)

Комментарий исходника

```
@return	Level display name
```

<a id="sym-1148084"></a>

## FLevelModel::GetPackageFileName

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 70 · prototype

```
UE_API FString FLevelModel::GetPackageFileName() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148009)

Комментарий исходника

```
@return	Level package file name
```

<a id="sym-1148085"></a>

## FLevelModel::HasValidPackage

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 73 · function

```
bool FLevelModel::HasValidPackage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-1148086"></a>

## FLevelModel::GetNodeObject

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 76 · prototype

```
UObject * FLevelModel::GetNodeObject()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1148087"></a>

## FLevelModel::GetLevelObject

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 79 · prototype

```
ULevel * FLevelModel::GetLevelObject() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1148088"></a>

## FLevelModel::GetAssetName

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 82 · prototype

```
FName FLevelModel::GetAssetName() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1148089"></a>

## FLevelModel::GetLongPackageName

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 85 · prototype

```
FName FLevelModel::GetLongPackageName() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1148090"></a>

## FLevelModel::UpdateAsset

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 88 · prototype

```
void FLevelModel::UpdateAsset(const FAssetData & AssetData)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1148091"></a>

## FLevelModel::Update

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 91 · prototype

```
UE_API void FLevelModel::Update()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148011)

Комментарий исходника

```
Refreshes cached data
```

<a id="sym-1148092"></a>

## FLevelModel::UpdateVisuals

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 94 · prototype

```
UE_API void FLevelModel::UpdateVisuals()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148012)

Комментарий исходника

```
Refreshes visual information
```

<a id="sym-1148093"></a>

## FLevelModel::IsSimulating

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 97 · prototype

```
UE_API bool FLevelModel::IsSimulating() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148013)

Комментарий исходника

```
@return	Whether level is in PIE/SIE mode
```

<a id="sym-1148094"></a>

## FLevelModel::IsCurrent

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 100 · prototype

```
UE_API bool FLevelModel::IsCurrent() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148014)

Комментарий исходника

```
@return Whether level is CurrentLevel
```

<a id="sym-1148095"></a>

## FLevelModel::IsPersistent

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 103 · prototype

```
UE_API bool FLevelModel::IsPersistent() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148015)

Комментарий исходника

```
@return Whether level is PersistentLevel
```

<a id="sym-1148096"></a>

## FLevelModel::IsEditable

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 106 · prototype

```
UE_API bool FLevelModel::IsEditable() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148016)

Комментарий исходника

```
@return Whether level is editable
```

<a id="sym-1148097"></a>

## FLevelModel::IsDirty

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 109 · prototype

```
UE_API bool FLevelModel::IsDirty() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148017)

Комментарий исходника

```
@return Whether level is dirty
```

<a id="sym-1148098"></a>

## FLevelModel::IsLightingScenario

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 112 · prototype

```
UE_API bool FLevelModel::IsLightingScenario() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148018)

Комментарий исходника

```
@return Whether level is a lighting scenario
```

<a id="sym-1148099"></a>

## FLevelModel::SetIsLightingScenario

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 114 · prototype

```
UE_API void FLevelModel::SetIsLightingScenario(bool bNew)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148019)

<a id="sym-1148100"></a>

## FLevelModel::IsLoaded

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 117 · prototype

```
UE_API bool FLevelModel::IsLoaded() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148020)

Комментарий исходника

```
@return Whether level has loaded content
```

<a id="sym-1148101"></a>

## FLevelModel::IsLoading

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 120 · prototype

```
UE_API bool FLevelModel::IsLoading() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148021)

Комментарий исходника

```
@return Whether level is in process of loading content
```

<a id="sym-1148102"></a>

## FLevelModel::IsVisibleInEditor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 123 · prototype

```
UE_API bool FLevelModel::IsVisibleInEditor() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148022)

Комментарий исходника

```
@return Whether level is visible in editor worlds
```

<a id="sym-1148103"></a>

## FLevelModel::IsVisibleInGame

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 126 · prototype

```
UE_API bool FLevelModel::IsVisibleInGame() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148023)

Комментарий исходника

```
@return Whether level is visible in game worlds
```

<a id="sym-1148104"></a>

## FLevelModel::IsLocked

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 129 · prototype

```
UE_API bool FLevelModel::IsLocked() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148024)

Комментарий исходника

```
@return Whether level is locked
```

<a id="sym-1148105"></a>

## FLevelModel::IsFileReadOnly

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 132 · prototype

```
UE_API bool FLevelModel::IsFileReadOnly() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148025)

Комментарий исходника

```
@return Whether level package file is read only
```

<a id="sym-1148106"></a>

## FLevelModel::IsUserManaged

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 135 · prototype

```
UE_API bool FLevelModel::IsUserManaged() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148026)

Комментарий исходника

```
@return Whether this level can be add/removed/unloaded by user
```

<a id="sym-1148107"></a>

## FLevelModel::IsTransient

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 138 · function

```
bool FLevelModel::IsTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1148108"></a>

## FLevelModel::LoadLevel

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 141 · prototype

```
UE_API void FLevelModel::LoadLevel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148027)

Комментарий исходника

```
Loads level into editor
```

<a id="sym-1148109"></a>

## FLevelModel::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 144 · prototype

```
UE_API void FLevelModel::SetVisibleInEditor(bool bVisible)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148028)

Комментарий исходника

```
Sets the Level's visibility
```

<a id="sym-1148110"></a>

## FLevelModel::SetVisibleInEditor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 147 · prototype

```
UE_API void FLevelModel::SetVisibleInEditor(TArray<FLevelModel * > & LevelModels,const TArray<bool> & bAreVisible)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148029)

Комментарий исходника

```
Static function analog to the non-static SetVisible but applied to an TArray of FLevelModel elements
```

<a id="sym-1148111"></a>

## FLevelModel::SetVisibleInGame

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 149 · prototype

```
UE_API void FLevelModel::SetVisibleInGame(TArray<FLevelModel * > & LevelModels,const TArray<bool> & bAreVisible)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148030)

<a id="sym-1148112"></a>

## FLevelModel::SetLocked

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 152 · prototype

```
UE_API void FLevelModel::SetLocked(bool bLocked)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148031)

Комментарий исходника

```
Sets the Level's locked/unlocked state
```

<a id="sym-1148113"></a>

## FLevelModel::MakeLevelCurrent

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 155 · prototype

```
UE_API void FLevelModel::MakeLevelCurrent()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148033)

Комментарий исходника

```
Sets Level as current in the world
```

<a id="sym-1148114"></a>

## FLevelModel::HitTest2D

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 158 · prototype

```
UE_API bool FLevelModel::HitTest2D(const FVector2D & Point) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148034)

Комментарий исходника

```
@return Whether specified point is hovering level
```

<a id="sym-1148115"></a>

## FLevelModel::GetLevelPosition2D

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 161 · prototype

```
UE_API FVector2D FLevelModel::GetLevelPosition2D() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148035)

Комментарий исходника

```
@return Level top left corner position
```

<a id="sym-1148116"></a>

## FLevelModel::GetLevelSize2D

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 164 · prototype

```
UE_API FVector2D FLevelModel::GetLevelSize2D() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148036)

Комментарий исходника

```
@return XY size of level
```

<a id="sym-1148117"></a>

## FLevelModel::GetLevelBounds

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 167 · prototype

```
UE_API FBox FLevelModel::GetLevelBounds() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148037)

Комментарий исходника

```
@return Level bounding box
```

<a id="sym-1148118"></a>

## FLevelModel::GetLevelTranslationDelta

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 170 · prototype

```
UE_API FVector2D FLevelModel::GetLevelTranslationDelta() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148038)

Комментарий исходника

```
@return level translation delta, when user moving level item
```

<a id="sym-1148119"></a>

## FLevelModel::SetLevelTranslationDelta

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 173 · prototype

```
UE_API void FLevelModel::SetLevelTranslationDelta(FVector2D InAbsoluteDelta)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148039)

Комментарий исходника

```
Sets new translation delta to this model and all descendants
```

<a id="sym-1148120"></a>

## FLevelModel::GetLevelColor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 176 · prototype

```
UE_API FLinearColor FLevelModel::GetLevelColor() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148040)

Комментарий исходника

```
@return level color, used for visualization. (Show -> Advanced -> Level Coloration)
```

<a id="sym-1148121"></a>

## FLevelModel::SetLevelColor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 179 · prototype

```
UE_API void FLevelModel::SetLevelColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148041)

Комментарий исходника

```
Sets level color, used for visualization. (Show -> Advanced -> Level Coloration)
```

<a id="sym-1148122"></a>

## FLevelModel::IsVisibleInCompositionView

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 182 · prototype

```
UE_API bool FLevelModel::IsVisibleInCompositionView() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148042)

Комментарий исходника

```
Whether level should be drawn in world composition view
```

<a id="sym-1148123"></a>

## FLevelModel::HasKismet

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 185 · prototype

```
UE_API bool FLevelModel::HasKismet() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148043)

Комментарий исходника

```
@return Whether level has associated blueprint script
```

<a id="sym-1148124"></a>

## FLevelModel::OpenKismet

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 188 · prototype

```
UE_API void FLevelModel::OpenKismet()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148044)

Комментарий исходника

```
Opens level associated blueprint script
```

<a id="sym-1148125"></a>

## FLevelModel::AttachTo

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 194 · prototype

```
UE_API bool FLevelModel::AttachTo(TSharedPtr<FLevelModel> InParent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148045)

Комментарий исходника

```
Sets parent for this item
@return false in case attaching has failed
```

<a id="sym-1148126"></a>

## FLevelModel::OnFilterChanged

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 197 · prototype

```
UE_API void FLevelModel::OnFilterChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148046)

Комментарий исходника

```
Notifies level model that filters has been changed
```

<a id="sym-1148127"></a>

## FLevelModel::GetChildren

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 200 · prototype

```
UE_API const FLevelModelList & FLevelModel::GetChildren() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148047)

Комментарий исходника

```
@return Level child hierarchy
```

<a id="sym-1148128"></a>

## FLevelModel::GetParent

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 203 · prototype

```
UE_API TSharedPtr<FLevelModel> FLevelModel::GetParent() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148048)

Комментарий исходника

```
@return Parent level model
```

<a id="sym-1148129"></a>

## FLevelModel::SetParent

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 206 · prototype

```
UE_API void FLevelModel::SetParent(TSharedPtr<FLevelModel>)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148049)

Комментарий исходника

```
Sets link to a parent model
```

<a id="sym-1148130"></a>

## FLevelModel::RemoveAllChildren

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 209 · prototype

```
UE_API void FLevelModel::RemoveAllChildren()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148050)

Комментарий исходника

```
Removes all entries from children list
```

<a id="sym-1148131"></a>

## FLevelModel::RemoveChild

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 212 · prototype

```
UE_API void FLevelModel::RemoveChild(TSharedPtr<FLevelModel> InChild)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148051)

Комментарий исходника

```
Removes specific child
```

<a id="sym-1148132"></a>

## FLevelModel::AddChild

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 215 · prototype

```
UE_API void FLevelModel::AddChild(TSharedPtr<FLevelModel> InChild)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148052)

Комментарий исходника

```
Adds new entry to a children list
```

<a id="sym-1148133"></a>

## FLevelModel::HasAncestor

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 218 · prototype

```
UE_API bool FLevelModel::HasAncestor(const TSharedPtr<FLevelModel> & InLevel) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148053)

Комментарий исходника

```
@return Whether this model has in ancestors specified level model
```

<a id="sym-1148134"></a>

## FLevelModel::HasDescendant

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 221 · prototype

```
UE_API bool FLevelModel::HasDescendant(const TSharedPtr<FLevelModel> & InLevel) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148054)

Комментарий исходника

```
@return Whether this model has in descendants specified level model
```

<a id="sym-1148135"></a>

## FLevelModel::GetFolderPath

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 224 · function

```
FName FLevelModel::GetFolderPath() const
```

AST · строки 224–224

```
224 Возвращает NAME_None
```

<a id="sym-1148136"></a>

## FLevelModel::SetFolderPath

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 227 · function

```
void FLevelModel::SetFolderPath(const FName & InFolderPath)
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1148137"></a>

## FLevelModel::HasFolderSupport

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 230 · function

```
bool FLevelModel::HasFolderSupport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1148138"></a>

## FLevelModel::OnDrop

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 233 · prototype

```
UE_API void FLevelModel::OnDrop(const TSharedPtr<FLevelDragDropOp> & Op)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148055)

Комментарий исходника

```
@return Handles drop operation
```

<a id="sym-1148139"></a>

## FLevelModel::IsGoodToDrop

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 236 · prototype

```
UE_API bool FLevelModel::IsGoodToDrop(const TSharedPtr<FLevelDragDropOp> & Op) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148056)

Комментарий исходника

```
@return Whether it's possible to drop onto this level
```

<a id="sym-1148140"></a>

## FLevelModel::OnLevelAddedToWorld

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 239 · prototype

```
UE_API void FLevelModel::OnLevelAddedToWorld(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148057)

Комментарий исходника

```
Notification when level was added(shown) to world
```

<a id="sym-1148141"></a>

## FLevelModel::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 242 · prototype

```
UE_API void FLevelModel::OnLevelRemovedFromWorld()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148058)

Комментарий исходника

```
Notification when level was removed(hidden) from world
```

<a id="sym-1148142"></a>

## FLevelModel::OnParentChanged

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 245 · function

```
void FLevelModel::OnParentChanged()
```

Границы Ctags · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1148143"></a>

## FLevelModel::BroadcastLevelChanged

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 248 · prototype

```
UE_API void FLevelModel::BroadcastLevelChanged()
```

Комментарий исходника

```
Event when level model has been changed
```

<a id="sym-1148144"></a>

## FLevelModel::UpdateSimulationStatus

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 261 · prototype

```
UE_API void FLevelModel::UpdateSimulationStatus(ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148060)

Комментарий исходника

```
Updates this level simulation status
```

<a id="sym-1148145"></a>

## FLevelModel::BroadcastChangedEvent

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 265 · prototype

```
UE_API void FLevelModel::BroadcastChangedEvent()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148059)

<a id="sym-1148146"></a>

## FLevelModel::DeselectAllActors

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 268 · prototype

```
UE_API void FLevelModel::DeselectAllActors()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148062)

Комментарий исходника

```
Deselects all Actors in this level
```

<a id="sym-1148147"></a>

## FLevelModel::DeselectAllSurfaces

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 271 · prototype

```
UE_API void FLevelModel::DeselectAllSurfaces()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148061)

Комментарий исходника

```
Deselects all BSP surfaces in this level
```

<a id="sym-1148148"></a>

## FLevelModel::SelectActors

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 281 · prototype

```
UE_API void FLevelModel::SelectActors(bool bSelect,bool bNotify,bool bSelectEvenIfHidden,const TSharedPtr<ActorFilter> & Filter=TSharedPtr<ActorFilter> (NULL))
```

[Разбор связанной реализации](symbols-1149.md#sym-1148063)

Комментарий исходника

```
Selects in the Editor all the Actors assigned to the Level, based on the specified conditions.

@param	bSelect					if true actors will be selected; If false, actors will be deselected
@param	bNotify					if true the editor will be notified of the selection change; If false, the editor will not
@param	bSelectEvenIfHidden		if true actors that are hidden will be selected; If false, they will be skipped
@param	Filter					Only actors which pass the filters restrictions will be selected
```

<a id="sym-1148149"></a>

## FLevelModel::ConvertLevelToExternalActors

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 288 · prototype

```
UE_API void FLevelModel::ConvertLevelToExternalActors(bool bUseExternal)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148064)

Комментарий исходника

```
Set the level to use external actors and convert its actors to external packaging or vice versa
@param bUseExternal Convert to external if `bUseExternal` is true, convert to internal otherwise
```

<a id="sym-1148150"></a>

## FLevelModel::CanConvertLevelToExternalActors

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 295 · prototype

```
UE_API bool FLevelModel::CanConvertLevelToExternalActors(bool bToExternal)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148065)

Комментарий исходника

```
Return if the level can be converted to the specified external packaging mode.
@param bToExternal The packaging mode we want to convert to. (i.e true: external, false: internal)
@return true if we can convert the level to the `bToExternal` packaging mode.
```

<a id="sym-1148151"></a>

## FLevelModel::UpdateLevelActorsCount

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 298 · prototype

```
UE_API void FLevelModel::UpdateLevelActorsCount()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148066)

Комментарий исходника

```
Updates cached value of level actors count
```

<a id="sym-1148152"></a>

## FLevelModel::UpdateDisplayName

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 301 · prototype

```
UE_API void FLevelModel::UpdateDisplayName()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148067)

Комментарий исходника

```
Updates cached value of level display name
```

<a id="sym-1148153"></a>

## FLevelModel::GetLightmassSizeString

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 304 · prototype

```
UE_API FString FLevelModel::GetLightmassSizeString() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148068)

Комментарий исходника

```
@return the Level's Lightmass Size as a FString
```

<a id="sym-1148154"></a>

## FLevelModel::GetFileSizeString

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 307 · prototype

```
UE_API FString FLevelModel::GetFileSizeString() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148069)

Комментарий исходника

```
@return the Level's File Size as a FString
```

<a id="sym-1148155"></a>

## FLevelModel::GetStreamingClass

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 310 · prototype

```
UE_API UClass * FLevelModel::GetStreamingClass() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148070)

Комментарий исходника

```
@return Class used for streaming this level
```

<a id="sym-1148156"></a>

## FLevelModel::OnAssetRenamed

Source/Editor/WorldBrowser/Private/LevelModel.h, строка 314 · prototype

```
UE_API void FLevelModel::OnAssetRenamed(const FAssetData & AssetData,const FString & OldObjectPath)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148001)

Комментарий исходника

```
Called when the map asset is renamed
```

<a id="sym-1148157"></a>

## SLevelsTreeWidget::Construct

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.cpp, строка 17 · function

```
void SLevelsTreeWidget::Construct(const FArguments & InArgs,const TSharedPtr<FLevelCollectionModel> & InWorldModel,const TSharedPtr<SWorldHierarchyImpl> & InHierarchy)
```

AST · строки 17–23

```
19 Вызывает STreeView<TSharedPtr<WorldHierarchy::IWorldTreeItem>>::Construct(InArgs)
21 Записывает в WorldModel значение InWorldModel
22 Записывает в Hierarchy значение InHierarchy
```

<a id="sym-1148158"></a>

## SLevelsTreeWidget::OnDragOver

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.cpp, строка 25 · function

```
FReply SLevelsTreeWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 25–62

```
27 Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<WorldHierarchy::FWorldBrowserDragDropOp>();
29 Если (HierarchyOp.IsValid())
32   Объявляет — FLevelModelList Models = WorldModel->GetRootLevelList();
33   Вызывает check(Models.Num() > 0)
34   Объявляет — FText LevelName = FText::FromString(Models[0]->GetDisplayName());
36   Объявляет — FText ToolTipText = FText::Format(LOCTEXT("OnDragHierarchyItemsOver_Invalid", "Cannot attach selected items to {0}"), LevelName);
37   Объявляет — const FSlateBrush* ToolTipIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
39   Если (CanAttachAllItemsToRoot(HierarchyOp->GetDraggedItems()))
41     Записывает в ToolTipText значение FText::Format(LOCTEXT("OnDragHierarchyItemsOver_Success", "Attach selected items to {0}"), LevelName)
42     Записывает в ToolTipIcon значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
45   Вызывает HierarchyOp->SetToolTip(ToolTipText, ToolTipIcon)
47   Возвращает FReply::Handled()
49 Иначе
51   Объявляет — TArray<FAssetData> AssetList;
52   Если (GetWorldAssetsFromDrag(DragDropEvent, AssetList) && DragDropEvent.GetOperation()->IsOfType<FAssetDragDropOp>())
54     Объявляет — TSharedPtr< FAssetDragDropOp > AssetOp = DragDropEvent.GetOperationAs< FAssetDragDropOp >();
55     Вызывает AssetOp->SetToolTip(LOCTEXT("OnDragWorldAssetsOverFolder", "Add Level(s)"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
57     Возвращает FReply::Handled()
61 Возвращает FReply::Unhandled()
```

<a id="sym-1148159"></a>

## SLevelsTreeWidget::OnDragLeave

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.cpp, строка 64 · function

```
void SLevelsTreeWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 64–77

```
66 Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<WorldHierarchy::FWorldBrowserDragDropOp>();
67 Объявляет — TSharedPtr< FAssetDragDropOp > AssetOp = DragDropEvent.GetOperationAs< FAssetDragDropOp >();
69 Если (AssetOp.IsValid())
71   Вызывает AssetOp->ResetToDefaultToolTip()
73 Иначе
73   Если (HierarchyOp.IsValid())
75     Вызывает HierarchyOp->ResetToDefaultToolTip()
```

<a id="sym-1148160"></a>

## SLevelsTreeWidget::OnDrop

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.cpp, строка 79 · function

```
FReply SLevelsTreeWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 79–106

```
81 Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<WorldHierarchy::FWorldBrowserDragDropOp>();
83 Если (HierarchyOp.IsValid())
85   Объявляет — TSharedPtr<SWorldHierarchyImpl> HierarchyPtr = Hierarchy.Pin();
87   Если (HierarchyPtr.IsValid() && CanAttachAllItemsToRoot(HierarchyOp->GetDraggedItems()))
90     Вызывает HierarchyPtr->MoveDroppedItems(HierarchyOp->GetDraggedItems(), NAME_None)
91     Возвращает FReply::Handled()
94 Иначе
94   Если (WorldModel.IsValid())
97     Объявляет — TArray<FAssetData> AssetList;
98     Если (GetWorldAssetsFromDrag(DragDropEvent, AssetList))
100       Вызывает WorldModel->AddExistingLevelsFromAssetData(AssetList)
101       Возвращает FReply::Handled()
105 Возвращает FReply::Unhandled()
```

<a id="sym-1148161"></a>

## SLevelsTreeWidget::GetWorldAssetsFromDrag

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.cpp, строка 108 · function

```
bool SLevelsTreeWidget::GetWorldAssetsFromDrag(const FDragDropEvent & DragDropEvent,TArray<FAssetData> & OutWorldAssetList)
```

AST · строки 108–120

```
110 Объявляет — TArray<FAssetData> AssetList = AssetUtil::ExtractAssetDataFromDrag(DragDropEvent);
111 Перебор — for (const auto& AssetData : AssetList)
113   Если (AssetData.AssetClassPath == UWorld::StaticClass()->GetClassPathName())
115     Вызывает OutWorldAssetList.Add(AssetData)
119 Возвращает OutWorldAssetList.Num() > 0
```

<a id="sym-1148162"></a>

## SLevelsTreeWidget::CanAttachAllItemsToRoot

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.cpp, строка 122 · function

```
bool SLevelsTreeWidget::CanAttachAllItemsToRoot(const TArray<WorldHierarchy::FWorldTreeItemPtr> & Items) const
```

AST · строки 122–137

```
124 Объявляет — bool bCanAttach = Items.Num() > 0;
126 Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : Items)
128   Записывает в bCanAttach значение Item->CanChangeParents()
130   Если (!bCanAttach)
132     Выходит из ближайшего цикла или switch — break;
136 Возвращает bCanAttach
```

<a id="sym-1148163"></a>

## SLevelsTreeWidget::Construct

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.h, строка 24 · prototype

```
void SLevelsTreeWidget::Construct(const FArguments & InArgs,const TSharedPtr<FLevelCollectionModel> & InWorldModel,const TSharedPtr<SWorldHierarchyImpl> & InHierachy)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148157)

<a id="sym-1148164"></a>

## SLevelsTreeWidget::OnDragOver

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.h, строка 26 · prototype

```
FReply SLevelsTreeWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148158)

<a id="sym-1148165"></a>

## SLevelsTreeWidget::OnDragLeave

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.h, строка 28 · prototype

```
void SLevelsTreeWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148159)

<a id="sym-1148166"></a>

## SLevelsTreeWidget::OnDrop

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.h, строка 30 · prototype

```
FReply SLevelsTreeWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148160)

<a id="sym-1148167"></a>

## SLevelsTreeWidget::GetWorldAssetsFromDrag

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.h, строка 34 · prototype

```
bool SLevelsTreeWidget::GetWorldAssetsFromDrag(const FDragDropEvent & DragDropEvent,TArray<FAssetData> & OutWorldAssetList)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148161)

Комментарий исходника

```
Finds any world assets that are contained in the drag drop event and returns them in the supplied array. Returns true if a world asset was found
```

<a id="sym-1148168"></a>

## SLevelsTreeWidget::CanAttachAllItemsToRoot

Source/Editor/WorldBrowser/Private/SLevelsTreeWidget.h, строка 37 · prototype

```
bool SLevelsTreeWidget::CanAttachAllItemsToRoot(const TArray<WorldHierarchy::FWorldTreeItemPtr> & Items) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148162)

Комментарий исходника

```
Checks to see if all selected items can be moved.
```

<a id="sym-1148169"></a>

## SPropertyEditorLevelPackage::Construct

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 45 · function

```
void SPropertyEditorLevelPackage::Construct(const FArguments & InArgs,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 45–75

```
47 Записывает в PropertyHandle значение InPropertyHandle
48 Записывает в RootPath значение InArgs._RootPath
49 Записывает в bSortAlphabetically значение InArgs._SortAlphabetically
50 Записывает в OnShouldFilterPackage значение InArgs._OnShouldFilterPackage
53 Записывает в SearchBoxLevelPackageFilter значение MakeShareable( new LevelPackageTextFilter(LevelPackageTextFilter::FItemToStringArray::CreateSP(this, &SPropertyEditorLevelPackage::TransformPackageItemToString)) )
56 Вызывает SearchBoxLevelPackageFilter->OnChanged().AddSP(this, &SPropertyEditorLevelPackage::OnTextFilterChanged)
59 Операция — ChildSlot [ SAssignNew(PropertyMainWidget, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .OnGetMenuContent( this, &SPropertyEditorLevelPackage::GetMenuContent ) .ContentPadding(2.0f) .ButtonContent() [ // Show the name of the asset or actor SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SPropertyEditorLevelPackage::GetDisplayPackageName) ] ]
```

<a id="sym-1148170"></a>

## SPropertyEditorLevelPackage::GetDisplayPackageName

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 77 · function

```
FText SPropertyEditorLevelPackage::GetDisplayPackageName() const
```

AST · строки 77–98

```
79 Объявляет — FName PropertyValue;
80 Если (PropertyHandle->GetValue(PropertyValue) == FPropertyAccess::MultipleValues)
82   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
84 Иначе
86   Если (PropertyValue != NAME_None)
88     Объявляет — FString LongPackageName = PropertyValue.ToString();
89     Если (LongPackageName.StartsWith(RootPath))
91       Вызывает LongPackageName.RightChopInline(RootPath.Len()-1, EAllowShrinking::No)
92       Возвращает FText::FromString(LongPackageName)
97 Возвращает FText::FromName(PropertyValue)
```

<a id="sym-1148171"></a>

## SPropertyEditorLevelPackage::GetPropertyValue

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 100 · function

```
FString SPropertyEditorLevelPackage::GetPropertyValue() const
```

AST · строки 100–109

```
102 Объявляет — FName PropertyValue;
102 Вызывает PropertyHandle->GetValue(PropertyValue)
103 Если (PropertyValue != NAME_None)
105   Возвращает PropertyValue.ToString()
108 Возвращает FString()
```

<a id="sym-1148172"></a>

## SPropertyEditorLevelPackage::OnSelectionChanged

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 111 · function

```
void SPropertyEditorLevelPackage::OnSelectionChanged(const TSharedPtr<FLevelPackageItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 111–123

```
113 Если (Item.IsValid())
115   Если (GetPropertyValue() == Item->LongPackageName)
117     Завершает вызов без значения
120   Вызывает PropertyHandle->SetValue(FName(*Item->LongPackageName))
121   Вызывает PropertyMainWidget->SetIsOpen(false)
```

<a id="sym-1148173"></a>

## SPropertyEditorLevelPackage::GetMenuContent

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 125 · function

```
TSharedRef<SWidget> SPropertyEditorLevelPackage::GetMenuContent()
```

AST · строки 125–129

```
127 Вызывает PopulatePackages()
128 Возвращает MakePickerWidget()
```

<a id="sym-1148174"></a>

## SPropertyEditorLevelPackage::MakePickerWidget

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 131 · function

```
TSharedRef<SWidget> SPropertyEditorLevelPackage::MakePickerWidget()
```

AST · строки 131–174

```
133 Объявляет — TSharedPtr<SLevelPackageListView> PikerListView;
134 Объявляет — TSharedRef<SWidget> PikerWidget = SNew(SBox) .WidthOverride(300) .HeightOverride(300) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( SSearchBox ) .ToolTipText(LOCTEXT("LevelPackage_FilterTooltip", "Type here to search levels")) .HintText(LOCTEXT( "LevelPackage_FilterHint", "Search Levels" )) .OnTextChanged(SearchBoxLevelPackageFilter.Get(), &LevelPackageTextFilter::SetRawFilterText) ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(PikerListView, SListView<TSharedPtr<FLevelPackageItem>>) .ListItemsSource(&FilteredLevelPackages) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SPropertyEditorLevelPackage::MakeListRowWidget) .OnSelectionChanged(this, &SPropertyEditorLevelPackage::OnSelectionChanged) ] ];
163 Объявляет — TSharedPtr<FLevelPackageItem> CurrentItem = FindPackageItem(GetPropertyValue());
164 Если (CurrentItem.IsValid())
166   Вызывает PikerListView->SetSelection(CurrentItem)
167   Вызывает PikerListView->RequestScrollIntoView(CurrentItem)
171 Записывает в PickerListWidget значение PikerListView
173 Возвращает PikerWidget
```

<a id="sym-1148175"></a>

## SPropertyEditorLevelPackage::MakeListRowWidget

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 176 · function

```
TSharedRef<ITableRow> SPropertyEditorLevelPackage::MakeListRowWidget(TSharedPtr<FLevelPackageItem> InPackageItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 176–191

```
179 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(SBorder) .Padding(5) .BorderImage(FAppStyle::GetBrush("NoBrush")) [ SNew(STextBlock) .ToolTipText(FText::FromString(InPackageItem->LongPackageName)) .Text(FText::FromString(InPackageItem->DisplayName)) ] ]
```

<a id="sym-1148176"></a>

## SPropertyEditorLevelPackage::OnTextFilterChanged

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 193 · function

```
void SPropertyEditorLevelPackage::OnTextFilterChanged()
```

AST · строки 193–203

```
195 Вызывает PopulateFilteredPackages()
198 Объявляет — auto Picker = PickerListWidget.Pin();
199 Если (Picker.IsValid())
201   Вызывает Picker->RequestListRefresh()
```

<a id="sym-1148177"></a>

## SPropertyEditorLevelPackage::PackageNameToItem

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 205 · function

```
FLevelPackageItem SPropertyEditorLevelPackage::PackageNameToItem(const FString & PackageName) const
```

AST · строки 205–215

```
207 Объявляет — FLevelPackageItem Item;
209 Записывает в Item.LongPackageName значение PackageName
212 Записывает в Item.DisplayName значение FPackageName::GetShortName(Item.LongPackageName)
214 Возвращает Item
```

<a id="sym-1148178"></a>

## SPropertyEditorLevelPackage::FindPackageItem

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 217 · function

```
TSharedPtr<FLevelPackageItem> SPropertyEditorLevelPackage::FindPackageItem(const FString & PackageName)
```

AST · строки 217–228

```
219 Цикл — for (auto It = LevelPackages.CreateConstIterator(); It; ++It)
221   Если ((*It)->LongPackageName == PackageName)
223     Возвращает (*It)
227 Возвращает TSharedPtr<FLevelPackageItem>()
```

<a id="sym-1148179"></a>

## SPropertyEditorLevelPackage::PopulatePackages

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 230 · function

```
void SPropertyEditorLevelPackage::PopulatePackages()
```

AST · строки 230–264

```
232 Операция — struct FWorldRootVisitor : public IPlatformFile::FDirectoryVisitor { const SPropertyEditorLevelPackage& Owner; TArray<TSharedPtr<FLevelPackageItem>>& Output; FWorldRootVisitor(const SPropertyEditorLevelPackage& InOwner, TArray<TSharedPtr<FLevelPackageItem>>& InOutput) : Owner(InOwner) , Output(InOutput) {} virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { FString FullPath = FilenameOrDirectory; // for all packages if (!bIsDirectory && FPaths::GetExtension(FullPath, true) == FPackageName::GetMapPackageExtension()) { FLevelPackageItem Item = Owner.PackageNameToItem(FPackageName::FilenameToLongPackageName(FilenameOrDirectory)); Output.Add(MakeShareable(new FLevelPackageItem(Item))); } return true; } }
258 Вызывает LevelPackages.Empty()
259 Объявляет — FWorldRootVisitor Visitor(*this, LevelPackages);
260 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectoryRecursively(*FPackageName::LongPackageNameToFilename(RootPath), Visitor)
263 Вызывает PopulateFilteredPackages()
```

<a id="sym-1148180"></a>

## SPropertyEditorLevelPackage::PopulatePackages::FWorldRootVisitor::FWorldRootVisitor

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 238 · function

```
SPropertyEditorLevelPackage::PopulatePackages::FWorldRootVisitor::FWorldRootVisitor(const SPropertyEditorLevelPackage & InOwner,TArray<TSharedPtr<FLevelPackageItem>> & InOutput)
```

AST · строки 238–241

```
239 Инициализирует — : Owner(InOwner) , Output(InOutput)
241 Пустое тело функции.
```

<a id="sym-1148181"></a>

## SPropertyEditorLevelPackage::PopulatePackages::FWorldRootVisitor::Visit

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 243 · function

```
bool SPropertyEditorLevelPackage::PopulatePackages::FWorldRootVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 243–255

```
245 Объявляет — FString FullPath = FilenameOrDirectory;
248 Если (!bIsDirectory && FPaths::GetExtension(FullPath, true) == FPackageName::GetMapPackageExtension())
250   Объявляет — FLevelPackageItem Item = Owner.PackageNameToItem(FPackageName::FilenameToLongPackageName(FilenameOrDirectory));
251   Вызывает Output.Add(MakeShareable(new FLevelPackageItem(Item)))
254 Возвращает true
```

<a id="sym-1148182"></a>

## SPropertyEditorLevelPackage::PopulateFilteredPackages

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 266 · function

```
void SPropertyEditorLevelPackage::PopulateFilteredPackages()
```

AST · строки 266–294

```
268 Вызывает FilteredLevelPackages.Empty(LevelPackages.Num())
270 Цикл — for (auto It = LevelPackages.CreateConstIterator(); It; ++It)
272   Если (!OnShouldFilterPackage.IsBound() || !OnShouldFilterPackage.Execute((*It)->LongPackageName))
274     Если (SearchBoxLevelPackageFilter->PassesFilter((*It)))
276       Вызывает FilteredLevelPackages.Add((*It))
282 Если (bSortAlphabetically)
284   Операция — struct FSortPredicate { bool operator()(const TSharedPtr<FLevelPackageItem>& A, const TSharedPtr<FLevelPackageItem>& B) const { return A->DisplayName < B->DisplayName; } }
292   Вызывает FilteredLevelPackages.Sort(FSortPredicate())
```

<a id="sym-1148183"></a>

## SPropertyEditorLevelPackage::PopulateFilteredPackages::FSortPredicate::operator ()

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 286 · function

```
bool SPropertyEditorLevelPackage::PopulateFilteredPackages::FSortPredicate::operator ()(const TSharedPtr<FLevelPackageItem> & A,const TSharedPtr<FLevelPackageItem> & B) const
```

Результат определяет оператор < для левого операнда A->DisplayName и правого операнда B->DisplayName.

AST · строки 286–289

```
288 Возвращает A->DisplayName < B->DisplayName
```

<a id="sym-1148184"></a>

## SPropertyEditorLevelPackage::TransformPackageItemToString

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.cpp, строка 296 · function

```
void SPropertyEditorLevelPackage::TransformPackageItemToString(const TSharedPtr<FLevelPackageItem> & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 296–302

```
298 Если (Item.IsValid())
300   Вызывает OutSearchStrings.Add(Item->DisplayName)
```

<a id="sym-1148185"></a>

## SPropertyEditorLevelPackage::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 43 · prototype

```
SPropertyEditorLevelPackage::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterPackage,const FString &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterPackage,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1148186"></a>

## SPropertyEditorLevelPackage::DECLARE_DELEGATE_OneParam

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 44 · prototype

```
SPropertyEditorLevelPackage::DECLARE_DELEGATE_OneParam(FOnPackagePicked,const FString &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPackagePicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1148187"></a>

## SPropertyEditorLevelPackage::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 47 · function

```
SPropertyEditorLevelPackage::SLATE_BEGIN_ARGS(SPropertyEditorLevelPackage)
```

AST · строки 47–50

```
48 Инициализирует — : _RootPath(FPackageName::FilenameToLongPackageName(FPaths::ProjectContentDir())) , _SortAlphabetically(false)
50 Пустое тело функции.
```

<a id="sym-1148188"></a>

## SPropertyEditorLevelPackage::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 52 · prototype

```
SPropertyEditorLevelPackage::SLATE_ARGUMENT(FString,RootPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Root folder path for gathering level packages
```

<a id="sym-1148189"></a>

## SPropertyEditorLevelPackage::PackageNameToItem

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 62 · prototype

```
FLevelPackageItem SPropertyEditorLevelPackage::PackageNameToItem(const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148177)

Комментарий исходника

```
@return FLevelPackageItem initialized from a given PackageName
```

<a id="sym-1148190"></a>

## SPropertyEditorLevelPackage::GetDisplayPackageName

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 66 · prototype

```
FText SPropertyEditorLevelPackage::GetDisplayPackageName() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148170)

Комментарий исходника

```
@return Display text for a property value
```

<a id="sym-1148191"></a>

## SPropertyEditorLevelPackage::GetMenuContent

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 69 · prototype

```
TSharedRef<SWidget> SPropertyEditorLevelPackage::GetMenuContent()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148173)

Комментарий исходника

```
@return Picker widget with content to display combo box drop menu
```

<a id="sym-1148192"></a>

## SPropertyEditorLevelPackage::MakePickerWidget

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 72 · prototype

```
TSharedRef<SWidget> SPropertyEditorLevelPackage::MakePickerWidget()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148174)

Комментарий исходника

```
Creates picker widget
```

<a id="sym-1148193"></a>

## SPropertyEditorLevelPackage::MakeListRowWidget

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 75 · prototype

```
TSharedRef<ITableRow> SPropertyEditorLevelPackage::MakeListRowWidget(TSharedPtr<FLevelPackageItem> InPackageName,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148175)

Комментарий исходника

```
Creates a row for a piker widget
```

<a id="sym-1148194"></a>

## SPropertyEditorLevelPackage::OnSelectionChanged

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 78 · prototype

```
void SPropertyEditorLevelPackage::OnSelectionChanged(const TSharedPtr<FLevelPackageItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148172)

Комментарий исходника

```
Handles on OnSelectionChanged event from a picker widget
```

<a id="sym-1148195"></a>

## SPropertyEditorLevelPackage::PopulatePackages

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 81 · prototype

```
void SPropertyEditorLevelPackage::PopulatePackages()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148179)

Комментарий исходника

```
Populates internal array with levels packages found on disk under RootPath
```

<a id="sym-1148196"></a>

## SPropertyEditorLevelPackage::PopulateFilteredPackages

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 84 · prototype

```
void SPropertyEditorLevelPackage::PopulateFilteredPackages()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148182)

Комментарий исходника

```
Populates internal array with packages previously found on disk according to current filter settings
```

<a id="sym-1148197"></a>

## SPropertyEditorLevelPackage::TransformPackageItemToString

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 87 · prototype

```
void SPropertyEditorLevelPackage::TransformPackageItemToString(const TSharedPtr<FLevelPackageItem> & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148184)

Комментарий исходника

```
Transforms FLevelPackageItem to a search terms for a text filter
```

<a id="sym-1148198"></a>

## SPropertyEditorLevelPackage::OnTextFilterChanged

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 90 · prototype

```
void SPropertyEditorLevelPackage::OnTextFilterChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148176)

Комментарий исходника

```
Handles text filter changes
```

<a id="sym-1148199"></a>

## SPropertyEditorLevelPackage::FindPackageItem

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 93 · prototype

```
TSharedPtr<FLevelPackageItem> SPropertyEditorLevelPackage::FindPackageItem(const FString & PackageName)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148178)

Комментарий исходника

```
Handles text filter changes
```

<a id="sym-1148200"></a>

## SPropertyEditorLevelPackage::GetPropertyValue

Source/Editor/WorldBrowser/Private/SPropertyEditorLevelPackage.h, строка 96 · prototype

```
FString SPropertyEditorLevelPackage::GetPropertyValue() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148171)

Комментарий исходника

```
@return Current property value as a string
```

<a id="sym-1148201"></a>

## SWorldDetails::SWorldDetails

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 19 · function

```
SWorldDetails::SWorldDetails()
```

AST · строки 19–22

```
20 Инициализирует — : bUpdatingSelection(false)
21 Пустое тело функции.
```

<a id="sym-1148202"></a>

## SWorldDetails::~SWorldDetails

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 24 · function

```
SWorldDetails::~SWorldDetails()
```

AST · строки 24–32

```
26 Вызывает GLevelEditorModeTools().DeactivateMode(FBuiltinEditorModes::EM_StreamingLevel)
28 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
29 Вызывает WorldBrowserModule.OnBrowseWorld.RemoveAll(this)
31 Вызывает OnBrowseWorld(nullptr)
```

<a id="sym-1148203"></a>

## SWorldDetails::Construct

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 34 · function

```
void SWorldDetails::Construct(const FArguments & InArgs)
```

AST · строки 34–40

```
36 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
37 Вызывает WorldBrowserModule.OnBrowseWorld.AddSP(this, &SWorldDetails::OnBrowseWorld)
39 Вызывает OnBrowseWorld(InArgs._InWorld)
```

<a id="sym-1148204"></a>

## SWorldDetails::OnBrowseWorld

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 42 · function

```
void SWorldDetails::OnBrowseWorld(UWorld * InWorld)
```

AST · строки 42–158

```
45 Операция — ChildSlot [ SNullWidget::NullWidget ]
50 Если (WorldModel.IsValid())
52   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
53   Вызывает WorldModel->UnregisterDetailsCustomization(PropertyModule, DetailsView)
54   Вызывает WorldModel->SelectionChanged.RemoveAll(this)
55   Вызывает WorldModel->CollectionChanged.RemoveAll(this)
58 Записывает в WorldModel значение nullptr
61 Если (InWorld)
63   Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
64   Записывает в WorldModel значение WorldBrowserModule.SharedWorldModel(InWorld)
66   Вызывает WorldModel->SelectionChanged.AddSP(this, &SWorldDetails::OnSelectionChanged)
67   Вызывает WorldModel->CollectionChanged.AddSP(this, &SWorldDetails::OnCollectionChanged)
69   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
70   Объявляет — FDetailsViewArgs Args;
71   Записывает в Args.bAllowSearch значение false
72   Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
73   Записывает в Args.bHideSelectionTip значение true
75   Записывает в DetailsView значение PropertyModule.CreateDetailView(Args)
76   Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(8.f)) [ SAssignNew(VerticalBox, SVerticalBox) // Inspect level box +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Inspect level:"))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.f, 0.f, 0.f, 0.f) [ SAssignNew(SubLevelsComboBox, SComboBox<TSharedPtr<FLevelModel>>) .OptionsSource(&WorldModel->GetFilteredLevels()) .OnSelectionChanged(this, &SWorldDetails::OnSetInspectedLevel) .OnGenerateWidget(this, &SWorldDetails::HandleInspectedLevelComboBoxGenerateWidget) .Content() [ SNew(STextBlock) .Text(this, &SWorldDetails::GetInspectedLevelText) ] ] // Button to summon levels hierarchy tab +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SSimpleButton) .OnClicked(this, &SWorldDetails::OnSummonHierarchy) .ToolTipText(LOCTEXT("SummonHierarchyToolTipText", "Summons levels hierarchy")) .Icon(FAppStyle::Get().GetBrush("WorldBrowser.HierarchyButtonBrush")) ] // Button to summon world composition tab +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SSimpleButton) .Visibility(this, &SWorldDetails::GetCompositionButtonVisibility) .OnClicked(this, &SWorldDetails::OnSummonComposition) .ToolTipText(LOCTEXT("SummonCompositionToolTipText", "Summons world composition")) .Icon(FAppStyle::Get().GetBrush("WorldBrowser.CompositionButtonBrush")) ] ] // Level details +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0,4,0,0) [ DetailsView.ToSharedRef() ] ] ]
153   Вызывает WorldModel->RegisterDetailsCustomization(PropertyModule, DetailsView)
156   Вызывает OnSelectionChanged()
```

<a id="sym-1148205"></a>

## SWorldDetails::OnSelectionChanged

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 160 · function

```
void SWorldDetails::OnSelectionChanged()
```

AST · строки 160–195

```
162 Записывает в bUpdatingSelection значение true
164 Объявляет — auto SelectedLevels = WorldModel->GetSelectedLevels();
165 Объявляет — TArray<UObject*> TileProperties;
167 Цикл — for (auto It = SelectedLevels.CreateIterator(); It; ++It)
169   Объявляет — UObject* PropertiesObject = (*It)->GetNodeObject();
170   Если (PropertiesObject)
172     Вызывает TileProperties.Add(PropertiesObject)
176 Вызывает DetailsView->SetObjects(TileProperties, true)
178 Если (VerticalBoxBorder.IsValid())
180   Вызывает VerticalBox->RemoveSlot(VerticalBoxBorder->AsShared())
181   Вызывает VerticalBoxBorder.Reset()
184 Если (SelectedLevels.Num() == 0 || SelectedLevels.Num() > 1)
187   Вызывает SubLevelsComboBox->ClearSelection()
189 Иначе
191   Вызывает SubLevelsComboBox->SetSelectedItem(SelectedLevels[0])
194 Записывает в bUpdatingSelection значение false
```

<a id="sym-1148206"></a>

## SWorldDetails::OnCollectionChanged

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 197 · function

```
void SWorldDetails::OnCollectionChanged()
```

AST · строки 197–200

```
198 Пустое тело функции.
```

<a id="sym-1148207"></a>

## SWorldDetails::OnSetInspectedLevel

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 202 · function

```
void SWorldDetails::OnSetInspectedLevel(TSharedPtr<FLevelModel> InLevelModel,ESelectInfo::Type SelectInfo)
```

AST · строки 202–209

```
204 Если (!bUpdatingSelection && InLevelModel.IsValid())
206   Объявляет — FLevelModelList SelectedLevels;
206   Вызывает SelectedLevels.Add(InLevelModel)
207   Вызывает WorldModel->SetSelectedLevels(SelectedLevels)
```

<a id="sym-1148208"></a>

## SWorldDetails::HandleInspectedLevelComboBoxGenerateWidget

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 211 · function

```
TSharedRef<SWidget> SWorldDetails::HandleInspectedLevelComboBoxGenerateWidget(TSharedPtr<FLevelModel> InLevelModel) const
```

AST · строки 211–218

```
213 Возвращает SNew(SBox) .Padding(4) [ SNew(STextBlock).Text(FText::FromString(InLevelModel->GetDisplayName())) ]
```

<a id="sym-1148209"></a>

## SWorldDetails::GetInspectedLevelText

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 220 · function

```
FText SWorldDetails::GetInspectedLevelText() const
```

AST · строки 220–234

```
222 Объявляет — const FLevelModelList& SelectedLevels = WorldModel->GetSelectedLevels();
224 Если (SelectedLevels.Num() > 1)
226   Возвращает LOCTEXT("MultipleInspectedLevelText", "Multiple Values")
228 Иначе
228   Если (SelectedLevels.Num() == 1)
230     Возвращает FText::FromString(SelectedLevels[0]->GetDisplayName())
233 Возвращает LOCTEXT("EmptyInspectedLevelText", "None")
```

<a id="sym-1148210"></a>

## SWorldDetails::OnSummonHierarchy

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 236 · function

```
FReply SWorldDetails::OnSummonHierarchy()
```

AST · строки 236–241

```
238 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
239 Вызывает LevelEditorModule.SummonWorldBrowserHierarchy()
240 Возвращает FReply::Handled()
```

<a id="sym-1148211"></a>

## SWorldDetails::GetCompositionButtonVisibility

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 243 · function

```
EVisibility SWorldDetails::GetCompositionButtonVisibility() const
```

AST · строки 243–246

```
245 Возвращает WorldModel->IsTileWorld() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1148212"></a>

## SWorldDetails::OnSummonComposition

Source/Editor/WorldBrowser/Private/SWorldDetails.cpp, строка 248 · function

```
FReply SWorldDetails::OnSummonComposition()
```

AST · строки 248–253

```
250 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
251 Вызывает LevelEditorModule.SummonWorldBrowserComposition()
252 Возвращает FReply::Handled()
```

<a id="sym-1148213"></a>

## SWorldDetails::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 24 · function

```
SWorldDetails::SLATE_BEGIN_ARGS(SWorldDetails)
```

AST · строки 24–26

```
25 Инициализирует — :_InWorld(nullptr)
26 Пустое тело функции.
```

<a id="sym-1148214"></a>

## SWorldDetails::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 27 · prototype

```
SWorldDetails::SLATE_ARGUMENT(UWorld *,InWorld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1148215"></a>

## SWorldDetails::SWorldDetails

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 31 · prototype

```
SWorldDetails::SWorldDetails()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148201)

<a id="sym-1148216"></a>

## SWorldDetails::~SWorldDetails

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 32 · prototype

```
SWorldDetails::~SWorldDetails()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148202)

<a id="sym-1148217"></a>

## SWorldDetails::OnBrowseWorld

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 36 · prototype

```
void SWorldDetails::OnBrowseWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148204)

<a id="sym-1148218"></a>

## SWorldDetails::OnSelectionChanged

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 39 · prototype

```
void SWorldDetails::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148205)

Комментарий исходника

```
Handles selection changes in data source
```

<a id="sym-1148219"></a>

## SWorldDetails::OnCollectionChanged

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 42 · prototype

```
void SWorldDetails::OnCollectionChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148206)

Комментарий исходника

```
Handles levels collection changes in data source
```

<a id="sym-1148220"></a>

## SWorldDetails::OnSetInspectedLevel

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 45 · prototype

```
void SWorldDetails::OnSetInspectedLevel(TSharedPtr<FLevelModel> InLevelModel,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148207)

<a id="sym-1148221"></a>

## SWorldDetails::HandleInspectedLevelComboBoxGenerateWidget

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 46 · prototype

```
TSharedRef<SWidget> SWorldDetails::HandleInspectedLevelComboBoxGenerateWidget(TSharedPtr<FLevelModel> InLevelModel) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148208)

<a id="sym-1148222"></a>

## SWorldDetails::GetInspectedLevelText

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 47 · prototype

```
FText SWorldDetails::GetInspectedLevelText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148209)

<a id="sym-1148223"></a>

## SWorldDetails::OnSummonHierarchy

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 50 · prototype

```
FReply SWorldDetails::OnSummonHierarchy()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148210)

<a id="sym-1148224"></a>

## SWorldDetails::GetCompositionButtonVisibility

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 53 · prototype

```
EVisibility SWorldDetails::GetCompositionButtonVisibility() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148211)

<a id="sym-1148225"></a>

## SWorldDetails::OnSummonComposition

Source/Editor/WorldBrowser/Private/SWorldDetails.h, строка 54 · prototype

```
FReply SWorldDetails::OnSummonComposition()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148212)

<a id="sym-1148226"></a>

## SWorldHierarchy::SWorldHierarchy

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 35 · function

```
SWorldHierarchy::SWorldHierarchy()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1148227"></a>

## SWorldHierarchy::~SWorldHierarchy

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 39 · function

```
SWorldHierarchy::~SWorldHierarchy()
```

AST · строки 39–43

```
41 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
42 Вызывает WorldBrowserModule.OnBrowseWorld.RemoveAll(this)
```

<a id="sym-1148228"></a>

## SWorldHierarchy::Construct

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 45 · function

```
void SWorldHierarchy::Construct(const FArguments & InArgs)
```

AST · строки 45–51

```
47 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
48 Вызывает WorldBrowserModule.OnBrowseWorld.AddSP(this, &SWorldHierarchy::OnBrowseWorld)
50 Вызывает OnBrowseWorld(InArgs._InWorld)
```

<a id="sym-1148229"></a>

## SWorldHierarchy::IsColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 53 · function

```
bool SWorldHierarchy::IsColumnVisible(FName Column) const
```

AST · строки 53–59

```
55 Объявляет — const TSharedPtr<SWorldHierarchyImpl> WidgetPin = WeakWorldHierarchyImpl.Pin();
56 Возвращает WidgetPin ? WidgetPin->IsColumnVisible(Column) : SWorldHierarchyImpl::IsVisibleInConfig(Column)
```

<a id="sym-1148230"></a>

## SWorldHierarchy::SetColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 61 · function

```
void SWorldHierarchy::SetColumnVisible(FName Column,bool bVisible)
```

AST · строки 61–72

```
63 Если (const TSharedPtr<SWorldHierarchyImpl> WidgetPin = WeakWorldHierarchyImpl.Pin())
65   Вызывает WidgetPin->SetColumnVisible(Column, bVisible)
67 Иначе
70   Вызывает SWorldHierarchyImpl::SetWillBeVisibleInConfigTransient(Column, bVisible)
```

<a id="sym-1148231"></a>

## SWorldHierarchy::OnBrowseWorld

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 74 · function

```
void SWorldHierarchy::OnBrowseWorld(UWorld * InWorld)
```

AST · строки 74–175

```
77 Операция — ChildSlot [ SNullWidget::NullWidget ]
81 Записывает в WorldModel значение nullptr
84 Если (InWorld)
86   Если (UWorld::IsPartitionedWorld(InWorld))
88     Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FeatureDisabledWithWorldPartition", "This feature is disabled when World Partition is enabled.")) ] ]
100   Иначе
103     Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
104     Записывает в WorldModel значение WorldBrowserModule.SharedWorldModel(InWorld)
106     Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Toolbar +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(8.f, 0.f, 0.f, 0.f) [ // Levels menu SNew( SSimpleComboButton ) .OnGetMenuContent(this, &SWorldHierarchy::GetFileButtonContent) .Icon(FAppStyle::Get().GetBrush("WorldBrowser.LevelsMenuBrush")) .Text(LOCTEXT("LevelsButton", "Levels")) .HasDownArrow(true) ] // Button to summon level details tab +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SSimpleButton) .OnClicked(this, &SWorldHierarchy::OnSummonDetails) .ToolTipText(LOCTEXT("SummonDetailsToolTipText", "Summons level details")) .Icon(FAppStyle::Get().GetBrush("WorldBrowser.DetailsButtonBrush")) ] // Button to summon world composition tab +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SSimpleButton) .Visibility(this, &SWorldHierarchy::GetCompositionButtonVisibility) .OnClicked(this, &SWorldHierarchy::OnSummonComposition) .ToolTipText(LOCTEXT("SummonCompositionToolTipText", "Summons world composition")) .Icon(this, &SWorldHierarchy::GetSummonCompositionBrush) ] ] // Hierarchy +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 4.f, 0.f ,0.f) [ SAssignNew(WeakWorldHierarchyImpl, SWorldHierarchyImpl) .InWorldModel(WorldModel) ] ] ]
```

<a id="sym-1148232"></a>

## SWorldHierarchy::OnSummonDetails

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 177 · function

```
FReply SWorldHierarchy::OnSummonDetails()
```

AST · строки 177–182

```
179 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
180 Вызывает LevelEditorModule.SummonWorldBrowserDetails()
181 Возвращает FReply::Handled()
```

<a id="sym-1148233"></a>

## SWorldHierarchy::GetCompositionButtonVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 184 · function

```
EVisibility SWorldHierarchy::GetCompositionButtonVisibility() const
```

AST · строки 184–187

```
186 Возвращает WorldModel->IsTileWorld() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1148234"></a>

## SWorldHierarchy::OnSummonComposition

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 189 · function

```
FReply SWorldHierarchy::OnSummonComposition()
```

AST · строки 189–194

```
191 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
192 Вызывает LevelEditorModule.SummonWorldBrowserComposition()
193 Возвращает FReply::Handled()
```

<a id="sym-1148235"></a>

## SWorldHierarchy::GetSummonCompositionBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 196 · function

```
const FSlateBrush * SWorldHierarchy::GetSummonCompositionBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "WorldBrowser.CompositionButtonBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает FAppStyle::GetBrush("WorldBrowser.CompositionButtonBrush")
```

<a id="sym-1148236"></a>

## SWorldHierarchy::GetFileButtonContent

Source/Editor/WorldBrowser/Private/SWorldHierarchy.cpp, строка 201 · function

```
TSharedRef<SWidget> SWorldHierarchy::GetFileButtonContent()
```

AST · строки 201–209

```
203 Объявляет — FMenuBuilder MenuBuilder(true, WorldModel->GetCommandList());
206 Вызывает WorldModel->CustomizeFileMainMenu(MenuBuilder)
208 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1148237"></a>

## SWorldHierarchy::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 21 · function

```
SWorldHierarchy::SLATE_BEGIN_ARGS(SWorldHierarchy)
```

AST · строки 21–23

```
22 Инициализирует — :_InWorld(nullptr)
23 Пустое тело функции.
```

<a id="sym-1148238"></a>

## SWorldHierarchy::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 24 · prototype

```
SWorldHierarchy::SLATE_ARGUMENT(UWorld *,InWorld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1148239"></a>

## SWorldHierarchy::SWorldHierarchy

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 28 · prototype

```
SWorldHierarchy::SWorldHierarchy()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148226)

<a id="sym-1148240"></a>

## SWorldHierarchy::~SWorldHierarchy

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 29 · prototype

```
SWorldHierarchy::~SWorldHierarchy()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148227)

<a id="sym-1148241"></a>

## SWorldHierarchy::GetWidget

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 32 · function

```
TSharedRef<SWidget> SWorldHierarchy::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает SharedThis(this)
```

<a id="sym-1148242"></a>

## SWorldHierarchy::IsColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 33 · prototype

```
bool SWorldHierarchy::IsColumnVisible(FName Column) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148229)

<a id="sym-1148243"></a>

## SWorldHierarchy::SetColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 34 · prototype

```
void SWorldHierarchy::SetColumnVisible(FName Column,bool bVisible)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148230)

<a id="sym-1148244"></a>

## SWorldHierarchy::OnBrowseWorld

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 38 · prototype

```
void SWorldHierarchy::OnBrowseWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148231)

<a id="sym-1148245"></a>

## SWorldHierarchy::OnSummonDetails

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 41 · prototype

```
FReply SWorldHierarchy::OnSummonDetails()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148232)

<a id="sym-1148246"></a>

## SWorldHierarchy::GetCompositionButtonVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 43 · prototype

```
EVisibility SWorldHierarchy::GetCompositionButtonVisibility() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148233)

<a id="sym-1148247"></a>

## SWorldHierarchy::OnSummonComposition

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 44 · prototype

```
FReply SWorldHierarchy::OnSummonComposition()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148234)

<a id="sym-1148248"></a>

## SWorldHierarchy::GetSummonCompositionBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 45 · prototype

```
const FSlateBrush * SWorldHierarchy::GetSummonCompositionBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148235)

<a id="sym-1148249"></a>

## SWorldHierarchy::GetFileButtonContent

Source/Editor/WorldBrowser/Private/SWorldHierarchy.h, строка 48 · prototype

```
TSharedRef<SWidget> SWorldHierarchy::GetFileButtonContent()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148236)

<a id="sym-1148250"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldHierarchy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1148251"></a>

## SWorldHierarchyImpl::SWorldHierarchyImpl

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 38 · function

```
SWorldHierarchyImpl::SWorldHierarchyImpl()
```

AST · строки 38–47

```
39 Инициализирует — : bUpdatingSelection(false) , bIsReentrant(false) , bFullRefresh(true) , bNeedsRefresh(true) , bRebuildFolders(false) , bSortDirty(false) , bFoldersOnlyMode(false)
46 Пустое тело функции.
```

<a id="sym-1148252"></a>

## SWorldHierarchyImpl::~SWorldHierarchyImpl

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 49 · function

```
SWorldHierarchyImpl::~SWorldHierarchyImpl()
```

AST · строки 49–72

```
51 Вызывает GEditor->UnregisterForUndo(this)
53 Вызывает WorldModel->SelectionChanged.RemoveAll(this)
54 Вызывает WorldModel->HierarchyChanged.RemoveAll(this)
55 Вызывает WorldModel->CollectionChanged.RemoveAll(this)
56 Вызывает WorldModel->PreLevelsUnloaded.RemoveAll(this)
58 Если (SearchBoxLevelFilter.IsValid())
60   Вызывает WorldModel->RemoveFilter(SearchBoxLevelFilter.ToSharedRef())
63 Если (FLevelFolders::IsAvailable())
65   Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
66   Вызывает LevelFolders.OnFolderCreate.RemoveAll(this)
67   Вызывает LevelFolders.OnFolderMove.RemoveAll(this)
68   Вызывает LevelFolders.OnFolderDelete.RemoveAll(this)
71 Вызывает FEditorDelegates::PostSaveWorldWithContext.RemoveAll(this)
```

<a id="sym-1148253"></a>

## SWorldHierarchyImpl::Construct

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 74 · function

```
void SWorldHierarchyImpl::Construct(const FArguments & InArgs)
```

AST · строки 74–247

```
76 Записывает в WorldModel значение InArgs._InWorldModel
77 Вызывает check(WorldModel.IsValid())
79 Вызывает WorldModel->SelectionChanged.AddSP(this, &SWorldHierarchyImpl::OnUpdateSelection)
80 Вызывает WorldModel->HierarchyChanged.AddSP(this, &SWorldHierarchyImpl::RebuildFoldersAndFullRefresh)
81 Вызывает WorldModel->CollectionChanged.AddSP(this, &SWorldHierarchyImpl::RebuildFoldersAndFullRefresh)
82 Вызывает WorldModel->PreLevelsUnloaded.AddSP(this, &SWorldHierarchyImpl::OnBroadcastLevelsUnloaded)
84 Записывает в bFoldersOnlyMode значение InArgs._ShowFoldersOnly
85 Записывает в ExcludedFolders значение InArgs._InExcludedFolders
86 Записывает в OnItemPicked значение InArgs._OnItemPickedDelegate
88 Если (!bFoldersOnlyMode)
90   Записывает в SearchBoxLevelFilter значение MakeShareable(new LevelTextFilter( LevelTextFilter::FItemToStringArray::CreateSP(this, &SWorldHierarchyImpl::TransformLevelToString) ))
95 Записывает в SearchBoxHierarchyFilter значение MakeShareable(new HierarchyFilter( HierarchyFilter::FItemToStringArray::CreateSP(this, &SWorldHierarchyImpl::TransformItemToString) ))
101 Если (SearchBoxLevelFilter.IsValid())
103   Вызывает SearchBoxLevelFilter->OnChanged().AddSP(this, &SWorldHierarchyImpl::FullRefresh)
105 Вызывает SearchBoxHierarchyFilter->OnChanged().AddSP(this, &SWorldHierarchyImpl::FullRefresh)
107 Объявляет — FOnContextMenuOpening ContextMenuEvent;
108 Если (!bFoldersOnlyMode)
110   Записывает в ContextMenuEvent значение FOnContextMenuOpening::CreateSP(this, &SWorldHierarchyImpl::ConstructLevelContextMenu)
113 Объявляет — TSharedRef<SWidget> CreateNewFolderButton = SNullWidget::NullWidget;
114 Если (!bFoldersOnlyMode)
116   Записывает в CreateNewFolderButton значение SNew(SSimpleButton) .ToolTipText(LOCTEXT("CreateFolderTooltip", "Create a new folder containing the current selection")) .OnClicked(this, &SWorldHierarchyImpl::OnCreateFolderClicked) .Visibility(WorldModel->HasFolderSupport() ? EVisibility::Visible : EVisibility::Collapsed) .Icon(FAppStyle::Get().GetBrush("WorldBrowser.NewFolderIcon"))
124 Операция — ChildSlot .Padding(8.f, 0.f, 8.f, 0.f) [ SNew(SVerticalBox) // Hierarchy Toolbar +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Filter box + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .ToolTipText(LOCTEXT("FilterSearchToolTip", "Type here to search Levels")) .HintText(LOCTEXT("FilterSearchHint", "Search Levels")) .OnTextChanged(this, &SWorldHierarchyImpl::SetFilterText) ] // Create New Folder icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ CreateNewFolderButton ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SSimpleComboButton) .OnGetMenuContent( this, &SWorldHierarchyImpl::GetViewButtonContent ) .Icon(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] // Empty Label +SVerticalBox::Slot() .HAlign(HAlign_Center) [ SNew(STextBlock) .Visibility(this, &SWorldHierarchyImpl::GetEmptyLabelVisibility) .Text(LOCTEXT("EmptyLabel", "Empty")) .ColorAndOpacity(FLinearColor(0.4f, 1.0f, 0.4f)) ] // Hierarchy +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(0.f, 4.f, 0.f, 0.f)) [ SAssignNew(TreeWidget, SLevelsTreeWidget, WorldModel, SharedThis(this)) .TreeItemsSource(&RootTreeItems) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SWorldHierarchyImpl::GenerateTreeRow) .OnGetChildren(this, &SWorldHierarchyImpl::GetChildrenForTree) .OnSelectionChanged(this, &SWorldHierarchyImpl::OnSelectionChanged) .OnExpansionChanged(this, &SWorldHierarchyImpl::OnExpansionChanged) .OnMouseButtonDoubleClick(this, &SWorldHierarchyImpl::OnTreeViewMouseButtonDoubleClick) .OnContextMenuOpening(ContextMenuEvent) .OnItemScrolledIntoView(this, &SWorldHierarchyImpl::OnTreeItemScrolledIntoView) .HeaderRow(CreateHeaderRow()) ] ] // Separator +SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 1) [ SNew(SSeparator) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) ] // View options +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) // Asset count +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(8.f) [ SNew( STextBlock ) .Text( this, &SWorldHierarchyImpl::GetFilterStatusText ) .ColorAndOpacity( this, &SWorldHierarchyImpl::GetFilterStatusTextColor ) ] ] ]
226 Если (FLevelFolders::IsAvailable())
228   Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
229   Вызывает LevelFolders.OnFolderCreate.AddSP(this, &SWorldHierarchyImpl::OnBroadcastFolderCreate)
230   Вызывает LevelFolders.OnFolderMove.AddSP(this, &SWorldHierarchyImpl::OnBroadcastFolderMove)
231   Вызывает LevelFolders.OnFolderDelete.AddSP(this, &SWorldHierarchyImpl::OnBroadcastFolderDelete)
233   Если (!bFoldersOnlyMode)
235     Вызывает FEditorDelegates::PostSaveWorldWithContext.AddSP(this, &SWorldHierarchyImpl::OnWorldSaved)
239 Если (SearchBoxLevelFilter.IsValid())
241   Вызывает WorldModel->AddFilter(SearchBoxLevelFilter.ToSharedRef())
244 Вызывает OnUpdateSelection()
246 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1148254"></a>

## SWorldHierarchyImpl::Tick

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 249 · function

```
void SWorldHierarchyImpl::Tick(const FGeometry & AllotedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 249–271

```
251 Вызывает SCompoundWidget::Tick(AllotedGeometry, InCurrentTime, InDeltaTime)
253 Если (bNeedsRefresh)
255   Если (!bIsReentrant)
257     Вызывает Populate()
261 Если (bSortDirty)
263   Вызывает SortItems(RootTreeItems)
264   Перебор — for (const auto& Pair : TreeItemMap)
266     Записывает в Pair.Value->Flags.bChildrenRequiresSort значение true
269   Записывает в bSortDirty значение false
```

<a id="sym-1148255"></a>

## SWorldHierarchyImpl::OnWorldSaved

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 273 · function

```
void SWorldHierarchyImpl::OnWorldSaved(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 273–282

```
275 Если (FLevelFolders::IsAvailable())
277   Перебор — for (TSharedPtr<FLevelModel> RootLevel : WorldModel->GetRootLevelList())
279     Вызывает FLevelFolders::Get().SaveLevel(RootLevel.ToSharedRef())
```

<a id="sym-1148256"></a>

## SWorldHierarchyImpl::RefreshView

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 284 · function

```
void SWorldHierarchyImpl::RefreshView()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в bNeedsRefresh значение true
```

<a id="sym-1148257"></a>

## SWorldHierarchyImpl::CreateHeaderRow

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 289 · function

```
TSharedRef<SHeaderRow> SWorldHierarchyImpl::CreateHeaderRow()
```

AST · строки 289–426

```
291 Объявляет — using namespace UE::WorldHierarchy;
292 Объявляет — constexpr float IconWidth = 24.f;
294 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SAssignNew(HeaderRowWidget, SHeaderRow) .CanSelectGeneratedColumn(true) // Lets the user choose which columns should be shown .OnHiddenColumnsListChanged(this, &SWorldHierarchyImpl::SaveColumnVisibilitiesIntoConfig) /** Level visibility column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_EditorVisibility) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.Visibility.DefaultLabel", "Visibility")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Level.VisibleIcon16x")) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("Column.Visibility.Tooltip", "Toggles the editor visibility")) ] /** Level game visibility column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_GameVisibility) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.GameVisibility.DefaultLabel", "Game Visibility")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .Image(WorldBrowser::FWorldBrowserStyle::Get().GetBrush( "WorldBrowser.VisibleInGame" )) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("Column.GameVisibility.Tooltip", "Toggles the visibility in games")) ] /** LevelName label column */ + SHeaderRow::Column( HierarchyColumns::ColumnID_LevelLabel ) .FillWidth(1.f) .DefaultLabel(LOCTEXT("Column.Level.DefaultLabel", "Level")) .ShouldGenerateWidget(true) // This column cannot be toggled off by the user .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Column.Level.Label", "Level")) .ToolTipText(LOCTEXT("Column.Level.Tooltip", "Level")) ] /** Lighting Scenario column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_LightingScenario) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.LightingScenario.DefaultLabel", "Lighting Scenario")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Level.LightingScenarioIconSolid16x")) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("Column.LightingScenario.Tooltip", "Lighting Scenario")) ] /** Level lock column */ +SHeaderRow::Column(HierarchyColumns::ColumnID_Lock) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.LevelLock.DefaultLabel", "Lock")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Lock")) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("Column.LevelLock.Tooltip", "Lock")) ] /** Level kismet column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_Kismet) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.Kismet.DefaultLabel", "Open Blueprint")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Blueprints")) .ToolTipText(LOCTEXT("Column.Kismet.Tooltip", "Open the level blueprint for this Level")) ] /** Level SCC status column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_SCCStatus) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.SCC.DefaultLabel", "Revision Control")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon")) .ToolTipText(LOCTEXT("Column.SCC.Tooltip", "Status in Revision Control")) ] /** Level save column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_Save) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.Save.DefaultLabel", "Save")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.SaveModified")) .ToolTipText(LOCTEXT("Column.Save.Tooltip", "Save this Level")) ] /** Level color column */ + SHeaderRow::Column(HierarchyColumns::ColumnID_Color) .Visibility(bFoldersOnlyMode ? EVisibility::Collapsed : EVisibility::Visible) .DefaultLabel(LOCTEXT("Column.Color.DefaultLabel", "Color")) .FixedWidth(IconWidth) .HeaderContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor(FColor::White)) .Image(FAppStyle::Get().GetBrush("Level.ColorIcon")) .ToolTipText(LOCTEXT("Column.Color.Tooltip", "Color used for visualization of Level")) ];
414 Вызывает UWorldBrowserConfig::Initialize()
415 Объявляет — UWorldBrowserConfig* Config = UWorldBrowserConfig::Get();
416 Перебор — for (const TPair<FName, bool>& VisibilityPair : Config->ColumnConfig.ColumnVisibilities)
418   Объявляет — const FName ColumnId = VisibilityPair.Key;
419   Если (!IsRequiredColumn(ColumnId))
421     Вызывает SetColumnVisible(ColumnId, VisibilityPair.Value)
425 Возвращает HeaderRow
```

<a id="sym-1148258"></a>

## SWorldHierarchyImpl::SaveColumnVisibilitiesIntoConfig

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 428 · function

```
void SWorldHierarchyImpl::SaveColumnVisibilitiesIntoConfig()
```

AST · строки 428–450

```
430 Если (bIsProgrammaticallyChangingColumnVisibility)
432   Завершает вызов без значения
435 Вызывает UWorldBrowserConfig::Initialize()
436 Объявляет — UWorldBrowserConfig* Config = UWorldBrowserConfig::Get();
438 Объявляет — TMap<FName, bool>& Visibilities = Config->ColumnConfig.ColumnVisibilities;
439 Вызывает Visibilities.Empty()
440 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowWidget->GetColumns())
442   Объявляет — const FName ColumnId = Column.ColumnId;
443   Если (!IsRequiredColumn(ColumnId))
445     Вызывает Visibilities.Add(ColumnId, IsColumnVisible(ColumnId))
449 Вызывает Config->SaveEditorConfig()
```

<a id="sym-1148259"></a>

## SWorldHierarchyImpl::IsRequiredColumn

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 452 · function

```
bool SWorldHierarchyImpl::IsRequiredColumn(FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда UE::WorldHierarchy::HierarchyColumns::ColumnID_LevelLabel.

AST · строки 452–455

```
454 Возвращает ColumnId == UE::WorldHierarchy::HierarchyColumns::ColumnID_LevelLabel
```

<a id="sym-1148260"></a>

## SWorldHierarchyImpl::IsKnownColumn

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 457 · function

```
bool SWorldHierarchyImpl::IsKnownColumn(FName ColumnId)
```

AST · строки 457–469

```
459 Объявляет — using namespace UE::WorldHierarchy;
460 Возвращает ColumnId == HierarchyColumns::ColumnID_EditorVisibility || ColumnId == HierarchyColumns::ColumnID_GameVisibility || ColumnId == HierarchyColumns::ColumnID_LevelLabel || ColumnId == HierarchyColumns::ColumnID_LightingScenario || ColumnId == HierarchyColumns::ColumnID_Lock || ColumnId == HierarchyColumns::ColumnID_SCCStatus || ColumnId == HierarchyColumns::ColumnID_Save || ColumnId == HierarchyColumns::ColumnID_Color || ColumnId == HierarchyColumns::ColumnID_Kismet
```

<a id="sym-1148261"></a>

## SWorldHierarchyImpl::GenerateTreeRow

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 471 · function

```
TSharedRef<ITableRow> SWorldHierarchyImpl::GenerateTreeRow(WorldHierarchy::FWorldTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 471–483

```
473 Вызывает check(Item.IsValid())
475 Возвращает SNew(SWorldHierarchyItem, OwnerTable) .InWorldModel(WorldModel) .InHierarchy(SharedThis(this)) .InItemModel(Item) .IsItemExpanded(Item->Flags.bExpanded) .HighlightText(this, &SWorldHierarchyImpl::GetSearchBoxText) .FoldersOnlyMode(bFoldersOnlyMode)
```

<a id="sym-1148262"></a>

## SWorldHierarchyImpl::GetChildrenForTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 485 · function

```
void SWorldHierarchyImpl::GetChildrenForTree(WorldHierarchy::FWorldTreeItemPtr Item,TArray<WorldHierarchy::FWorldTreeItemPtr> & OutChildren)
```

AST · строки 485–506

```
487 Записывает в OutChildren значение Item->GetChildren()
489 Если (Item->Flags.bChildrenRequiresSort)
491   Если (OutChildren.Num() > 0)
493     Вызывает SortItems(OutChildren)
496     Вызывает Item->RemoveAllChildren()
498     Перебор — for (WorldHierarchy::FWorldTreeItemPtr Child : OutChildren)
500       Вызывает Item->AddChild(Child.ToSharedRef())
504   Записывает в Item->Flags.bChildrenRequiresSort значение false
```

<a id="sym-1148263"></a>

## SWorldHierarchyImpl::PassesFilter

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 508 · function

```
bool SWorldHierarchyImpl::PassesFilter(const WorldHierarchy::IWorldTreeItem & Item)
```

AST · строки 508–545

```
510 Объявляет — bool bPassesFilter = true;
512 Объявляет — WorldHierarchy::FFolderTreeItem* Folder = Item.GetAsFolderTreeItem();
514 Если (bFoldersOnlyMode && Folder == nullptr)
517   Записывает в bPassesFilter значение false
519 Иначе
521   Записывает в bPassesFilter значение SearchBoxHierarchyFilter->PassesFilter(Item)
524 Если (bPassesFilter && ExcludedFolders.Num() > 0)
526   Если (Folder != nullptr)
528     Объявляет — FName CheckPath = Folder->GetFullPath();
531     Цикл с условием — while (!CheckPath.IsNone())
533       Если (ExcludedFolders.Contains(CheckPath))
535         Записывает в bPassesFilter значение false
536         Выходит из ближайшего цикла или switch — break;
539       Записывает в CheckPath значение WorldHierarchy::GetParentPath(CheckPath)
544 Возвращает bPassesFilter
```

<a id="sym-1148264"></a>

## SWorldHierarchyImpl::ConstructLevelContextMenu

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 547 · function

```
TSharedPtr<SWidget> SWorldHierarchyImpl::ConstructLevelContextMenu() const
```

AST · строки 547–630

```
549 Объявляет — TSharedRef<SWidget> MenuWidget = SNullWidget::NullWidget;
551 Если (!WorldModel->IsReadOnly())
553   Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
554   Объявляет — static const FName MenuName = "WorldBrowser.WorldHierarchy.LevelContextMenu";
555   Если (!ToolMenus->IsMenuRegistered(MenuName))
557     Вызывает ToolMenus->RegisterMenu(MenuName)
560   Объявляет — FToolMenuContext Context(WorldModel->GetCommandList(), TSharedPtr<FExtender>());
561   Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
563   Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> SelectedItems = GetSelectedTreeItems();
565   Если (SelectedItems.Num() == 1)
568     Вызывает SelectedItems[0]->GenerateContextMenu(Menu, *this)
570   Иначе
570     Если (SelectedItems.Num() == 0)
573       Вызывает RootTreeItems[0]->GenerateContextMenu(Menu, *this)
576   Вызывает Menu->AddDynamicSection("HierarchyDynamicSection", FNewToolMenuDelegateLegacy::CreateLambda([this](FMenuBuilder& MenuBuilder, UToolMenu* Menu) { const bool bIsGameVisibilityColumnVisible = IsColumnVisible(UE::WorldHierarchy::HierarchyColumns::ColumnID_GameVisibility); WorldModel->BuildHierarchyMenu( MenuBuilder, bIsGameVisibilityColumnVisible ? EBuildHierarchyMenuFlags::ShowGameVisibility : EBuildHierarchyMenuFlags::None ); }))
586   Если (WorldModel->HasFolderSupport())
588     Объявляет — bool bOnlyFoldersSelected = SelectedItems.Num() > 0;
589     Объявляет — bool bAllSelectedItemsCanMove = SelectedItems.Num() > 0;
591     Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : SelectedItems)
593       Обновляет bOnlyFoldersSelected операцией &= с Item->GetAsFolderTreeItem() != nullptr
594       Обновляет bAllSelectedItemsCanMove операцией &= с Item->CanChangeParents()
596       Если (!bOnlyFoldersSelected && !bAllSelectedItemsCanMove)
599         Выходит из ближайшего цикла или switch — break;
603     Если (bAllSelectedItemsCanMove && FLevelFolders::IsAvailable())
605       Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
606       Вызывает Section.AddSubMenu( "MoveSelectionTo", LOCTEXT("MoveSelectionTo", "Move To"), LOCTEXT("MoveSelectionTo_Tooltip", "Move selection to another folder"), FNewMenuDelegate::CreateSP(const_cast<SWorldHierarchyImpl*>(this), &SWorldHierarchyImpl::FillFoldersSubmenu) )
614     Если (bOnlyFoldersSelected)
616       Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
617       Вызывает Section.AddSubMenu( "SelectSubmenu", LOCTEXT("SelectSubmenu", "Select"), LOCTEXT("SelectSubmenu_Tooltip", "Select child items of the current selection"), FNewMenuDelegate::CreateSP(const_cast<SWorldHierarchyImpl*>(this), &SWorldHierarchyImpl::FillSelectionSubmenu) )
626   Записывает в MenuWidget значение ToolMenus->GenerateWidget(Menu)
629 Возвращает MenuWidget
```

<a id="sym-1148265"></a>

## SWorldHierarchyImpl::ConstructLevelContextMenu::__anonb072c15d0102

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 577 · function

```
SWorldHierarchyImpl::ConstructLevelContextMenu::__anonb072c15d0102(FMenuBuilder& MenuBuilder, UToolMenu* Menu)
```

Лямбда AST · строки 577–583

```
576 Захват лямбды — [this]
578 Объявляет — const bool bIsGameVisibilityColumnVisible = IsColumnVisible(UE::WorldHierarchy::HierarchyColumns::ColumnID_GameVisibility);
579 Вызывает WorldModel->BuildHierarchyMenu( MenuBuilder, bIsGameVisibilityColumnVisible ? EBuildHierarchyMenuFlags::ShowGameVisibility : EBuildHierarchyMenuFlags::None )
```

<a id="sym-1148266"></a>

## SWorldHierarchyImpl::FillFoldersSubmenu

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 632 · function

```
void SWorldHierarchyImpl::FillFoldersSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 632–649

```
634 Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> SelectedItems = GetSelectedTreeItems();
635 Вызывает check(SelectedItems.Num() > 0)
638 Объявляет — TSharedPtr<FLevelModel> RootItem = SelectedItems[0]->GetRootItem();
639 Объявляет — FName RootPath = NAME_None;
641 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewFolder", "Create New Folder"), LOCTEXT("CreateNewFolder_Tooltip", "Move the selection to a new folder"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.NewFolderIcon"), FExecuteAction::CreateSP(this, &SWorldHierarchyImpl::CreateFolder, RootItem, RootPath, /*bMoveSelected*/ true) )
648 Вызывает AddMoveToFolderOutliner(MenuBuilder, SelectedItems, RootItem.ToSharedRef())
```

<a id="sym-1148267"></a>

## SWorldHierarchyImpl::AddMoveToFolderOutliner

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 651 · function

```
void SWorldHierarchyImpl::AddMoveToFolderOutliner(FMenuBuilder & MenuBuilder,const TArray<WorldHierarchy::FWorldTreeItemPtr> & SelectedItems,TSharedRef<FLevelModel> RootItem)
```

AST · строки 651–688

```
653 Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
655 Если (LevelFolders.GetFolderProperties(RootItem).Num() > 0)
657   Объявляет — TSet<FName> ExcludedFolderPaths;
660   Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : SelectedItems)
662     Если (WorldHierarchy::FFolderTreeItem* Folder = Item->GetAsFolderTreeItem())
664       Вызывает ExcludedFolderPaths.Add(Folder->GetFullPath())
669   Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::LoadModuleChecked<FWorldBrowserModule>("WorldBrowser");
670   Объявляет — TSharedPtr<FLevelCollectionModel> WorldModelCopy = WorldBrowserModule.SharedWorldModel(WorldModel->GetWorld());
672   Объявляет — TSharedRef<SWidget> MiniHierarchy = SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400.0f) [ SNew(SWorldHierarchyImpl) .InWorldModel(WorldModelCopy) .ShowFoldersOnly(true) .InExcludedFolders(ExcludedFolderPaths) .OnItemPickedDelegate(FOnWorldHierarchyItemPicked::CreateSP(this, &SWorldHierarchyImpl::MoveSelectionTo)) ];
684   Вызывает MenuBuilder.BeginSection(FName(), LOCTEXT("ExistingFolders", "Existing:"))
685   Вызывает MenuBuilder.AddWidget(MiniHierarchy, FText::GetEmpty(), false)
686   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1148268"></a>

## SWorldHierarchyImpl::MoveSelectionTo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 690 · function

```
void SWorldHierarchyImpl::MoveSelectionTo(WorldHierarchy::FWorldTreeItemRef Item)
```

AST · строки 690–705

```
692 Вызывает FSlateApplication::Get().DismissAllMenus()
694 Объявляет — TSharedPtr<FLevelModel> RootLevel = Item->GetRootItem();
695 Объявляет — FName Path = NAME_None;
697 Если (WorldHierarchy::FFolderTreeItem* Folder = Item->GetAsFolderTreeItem())
699   Записывает в Path значение Folder->GetFullPath()
702 Вызывает MoveItemsTo(RootLevel, Path)
704 Вызывает RefreshView()
```

<a id="sym-1148269"></a>

## SWorldHierarchyImpl::FillSelectionSubmenu

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 707 · function

```
void SWorldHierarchyImpl::FillSelectionSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 707–724

```
709 Объявляет — const bool bSelectAllDescendants = true;
711 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectImmediateChildren", "Immediate Children"), LOCTEXT("SelectImmediateChildren_Tooltip", "Select all immediate children of the selected folders"), FSlateIcon(), FExecuteAction::CreateSP(this, &SWorldHierarchyImpl::SelectFolderDescendants, !bSelectAllDescendants) )
718 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectAllDescendants", "All Descendants"), LOCTEXT("SelectAllDescendants_Tooltip", "Selects all descendants of the selected folders"), FSlateIcon(), FExecuteAction::CreateSP(this, &SWorldHierarchyImpl::SelectFolderDescendants, bSelectAllDescendants) )
```

<a id="sym-1148270"></a>

## SWorldHierarchyImpl::SelectFolderDescendants

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 726 · function

```
void SWorldHierarchyImpl::SelectFolderDescendants(bool bSelectAllDescendants)
```

AST · строки 726–752

```
728 Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> OldSelection = GetSelectedTreeItems();
729 Объявляет — FLevelModelList SelectedLevels;
731 Вызывает TreeWidget->ClearSelection()
733 Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : OldSelection)
735   Перебор — for (WorldHierarchy::FWorldTreeItemPtr Child : Item->GetChildren())
737     Если (bSelectAllDescendants)
739       Вызывает SelectedLevels.Append(Child->GetLevelModels())
741     Иначе
743       Вызывает SelectedLevels.Append(Child->GetModel())
748 Если (SelectedLevels.Num() > 0)
750   Вызывает WorldModel->SetSelectedLevels(SelectedLevels)
```

<a id="sym-1148271"></a>

## SWorldHierarchyImpl::MoveDroppedItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 754 · function

```
void SWorldHierarchyImpl::MoveDroppedItems(const TArray<WorldHierarchy::FWorldTreeItemPtr> & DraggedItems,FName FolderPath)
```

AST · строки 754–772

```
756 Если (DraggedItems.Num() > 0)
759   Вызывает TreeWidget->ClearSelection()
761   Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : DraggedItems)
763     Вызывает TreeWidget->SetItemSelection(Item, true)
767   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ItemsMoved", "Move World Hierarchy Items"));
768   Вызывает MoveItemsTo(DraggedItems[0]->GetRootItem(), FolderPath)
770   Вызывает RefreshView()
```

<a id="sym-1148272"></a>

## SWorldHierarchyImpl::AddDroppedLevelsToFolder

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 774 · function

```
void SWorldHierarchyImpl::AddDroppedLevelsToFolder(const TArray<FAssetData> & WorldAssetList,FName FolderPath)
```

AST · строки 774–798

```
776 Если (WorldAssetList.Num() > 0)
779   Объявляет — TSet<FName> ExistingLevels;
780   Перебор — for (TSharedPtr<FLevelModel> Level : WorldModel->GetAllLevels())
782     Вызывает ExistingLevels.Add(Level->GetLongPackageName())
785   Вызывает WorldModel->AddExistingLevelsFromAssetData(WorldAssetList)
788   Перебор — for (TSharedPtr<FLevelModel> Level : WorldModel->GetAllLevels())
790     Если (!ExistingLevels.Contains(Level->GetLongPackageName()))
792       Вызывает Level->SetFolderPath(FolderPath)
796   Вызывает RefreshView()
```

<a id="sym-1148273"></a>

## SWorldHierarchyImpl::IsColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 800 · function

```
bool SWorldHierarchyImpl::IsColumnVisible(FName ColumnId) const
```

Возвращает результат HeaderRowWidget->IsColumnVisible с аргументами ColumnId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает HeaderRowWidget->IsColumnVisible(ColumnId)
```

<a id="sym-1148274"></a>

## SWorldHierarchyImpl::SetColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 805 · function

```
void SWorldHierarchyImpl::SetColumnVisible(FName ColumnId,bool bVisible)
```

AST · строки 805–812

```
807 Если (IsKnownColumn(ColumnId))
809   Объявляет — TGuardValue Guard(bIsProgrammaticallyChangingColumnVisibility, true);
810   Вызывает HeaderRowWidget->SetShowGeneratedColumn(ColumnId, bVisible)
```

<a id="sym-1148275"></a>

## SWorldHierarchyImpl::IsVisibleInConfig

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 814 · function

```
bool SWorldHierarchyImpl::IsVisibleInConfig(FName ColumnId)
```

AST · строки 814–820

```
816 Вызывает UWorldBrowserConfig::Initialize()
817 Объявляет — UWorldBrowserConfig* Config = UWorldBrowserConfig::Get();
818 Объявляет — const bool* bIsVisible = Config->ColumnConfig.ColumnVisibilities.Find(ColumnId);
819 Возвращает IsRequiredColumn(ColumnId) || !bIsVisible || *bIsVisible
```

<a id="sym-1148276"></a>

## SWorldHierarchyImpl::SetWillBeVisibleInConfigTransient

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 822 · function

```
void SWorldHierarchyImpl::SetWillBeVisibleInConfigTransient(FName ColumnId,bool bIsVisible)
```

AST · строки 822–830

```
824 Если (!IsRequiredColumn(ColumnId) && IsKnownColumn(ColumnId))
826   Вызывает UWorldBrowserConfig::Initialize()
827   Объявляет — UWorldBrowserConfig* Config = UWorldBrowserConfig::Get();
828   Вызывает Config->ColumnConfig.ColumnVisibilities.Add(ColumnId, bIsVisible)
```

<a id="sym-1148277"></a>

## SWorldHierarchyImpl::OnTreeItemScrolledIntoView

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 832 · function

```
void SWorldHierarchyImpl::OnTreeItemScrolledIntoView(WorldHierarchy::FWorldTreeItemPtr Item,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 832–839

```
834 Если (Item == ItemPendingRename)
836   Записывает в ItemPendingRename значение nullptr
837   Вызывает Item->RenameRequestEvent.ExecuteIfBound()
```

<a id="sym-1148278"></a>

## SWorldHierarchyImpl::OnExpansionChanged

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 841 · function

```
void SWorldHierarchyImpl::OnExpansionChanged(WorldHierarchy::FWorldTreeItemPtr Item,bool bIsItemExpanded)
```

AST · строки 841–855

```
843 Вызывает Item->SetExpansion(bIsItemExpanded)
845 Объявляет — WorldHierarchy::FFolderTreeItem* Folder = Item->GetAsFolderTreeItem();
846 Если (FLevelFolders::IsAvailable() && Folder != nullptr)
848   Если (FLevelFolderProps* Props = FLevelFolders::Get().GetFolderProperties(Item->GetRootItem().ToSharedRef(), Folder->GetFullPath()))
850     Записывает в Props->bExpanded значение Item->Flags.bExpanded
854 Вызывает RefreshView()
```

<a id="sym-1148279"></a>

## SWorldHierarchyImpl::OnSelectionChanged

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 857 · function

```
void SWorldHierarchyImpl::OnSelectionChanged(const WorldHierarchy::FWorldTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 857–892

```
859 Если (bUpdatingSelection)
861   Завершает вызов без значения
864 Записывает в bUpdatingSelection значение true
866 Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> SelectedItems = GetSelectedTreeItems();
867 Объявляет — FLevelModelList SelectedLevels;
869 Перебор — for (const WorldHierarchy::FWorldTreeItemPtr& TreeItem : SelectedItems)
872   Если (TreeItem->GetAsFolderTreeItem() != nullptr)
874     Вызывает SelectedLevels.Append(TreeItem->GetLevelModels())
876   Иначе
878     Вызывает SelectedLevels.Append(TreeItem->GetModel())
882 Если (!bFoldersOnlyMode)
884   Вызывает WorldModel->SetSelectedLevels(SelectedLevels)
886 Записывает в bUpdatingSelection значение false
888 Если (TreeWidget->GetNumItemsSelected() > 0)
890   Вызывает OnItemPicked.ExecuteIfBound(GetSelectedTreeItems()[0].ToSharedRef())
```

<a id="sym-1148280"></a>

## SWorldHierarchyImpl::OnUpdateSelection

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 894 · function

```
void SWorldHierarchyImpl::OnUpdateSelection()
```

AST · строки 894–931

```
896 Если (bUpdatingSelection)
898   Завершает вызов без значения
901 Записывает в bUpdatingSelection значение true
903 Вызывает ItemsSelectedAfterRefresh.Empty()
904 Объявляет — const FLevelModelList& SelectedItems = WorldModel->GetSelectedLevels();
905 Вызывает TreeWidget->ClearSelection()
908 Если (SelectedItems.Num() > 0)
910   Цикл — for (auto It = TreeItemMap.CreateConstIterator(); It; ++It)
912     Объявляет — WorldHierarchy::FWorldTreeItemPtr TreeItemPtr = It->Value;
913     Если (TreeItemPtr.IsValid())
915       Цикл — for (auto SelectedItemIt = SelectedItems.CreateConstIterator(); SelectedItemIt; ++SelectedItemIt)
917         Если (TreeItemPtr->HasModel(*SelectedItemIt))
919           Вызывает ItemsSelectedAfterRefresh.Add(It->Key)
920           Выходит из ближайшего цикла или switch — break;
928 Вызывает RefreshView()
930 Записывает в bUpdatingSelection значение false
```

<a id="sym-1148281"></a>

## SWorldHierarchyImpl::OnTreeViewMouseButtonDoubleClick

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 933 · function

```
void SWorldHierarchyImpl::OnTreeViewMouseButtonDoubleClick(WorldHierarchy::FWorldTreeItemPtr Item)
```

AST · строки 933–944

```
935 Если (Item->CanBeCurrent())
937   Вызывает Item->MakeCurrent()
939 Иначе
941   Вызывает Item->SetExpansion(!Item->Flags.bExpanded)
942   Вызывает TreeWidget->SetItemExpansion(Item, Item->Flags.bExpanded)
```

<a id="sym-1148282"></a>

## SWorldHierarchyImpl::OnKeyDown

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 946 · function

```
FReply SWorldHierarchyImpl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 946–977

```
948 Если (WorldModel->GetCommandList()->ProcessCommandBindings(InKeyEvent))
950   Возвращает FReply::Handled()
952 Иначе
952   Если ( InKeyEvent.GetKey() == EKeys::F2 )
955     Если (TreeWidget->GetNumItemsSelected() == 1)
957       Объявляет — WorldHierarchy::FWorldTreeItemPtr ItemToRename = GetSelectedTreeItems()[0];
959       Если (ItemToRename->GetAsFolderTreeItem() != nullptr)
961         Записывает в ItemPendingRename значение ItemToRename
962         Вызывает ScrollItemIntoView(ItemToRename)
964         Возвращает FReply::Handled()
968   Иначе
968     Если ( InKeyEvent.GetKey() == EKeys::Platform_Delete )
971       Объявляет — const bool bTransactional = true;
972       Вызывает DeleteFolders(GetSelectedTreeItems(), bTransactional)
976 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1148283"></a>

## SWorldHierarchyImpl::OnBroadcastLevelsUnloaded

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 979 · function

```
void SWorldHierarchyImpl::OnBroadcastLevelsUnloaded()
```

AST · строки 979–984

```
982 Объявляет — const bool bTransactional = false;
983 Вызывает DeleteFolders(GetSelectedTreeItems(), bTransactional)
```

<a id="sym-1148284"></a>

## SWorldHierarchyImpl::InitiateRename

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 986 · function

```
void SWorldHierarchyImpl::InitiateRename(WorldHierarchy::FWorldTreeItemRef InItem)
```

AST · строки 986–994

```
989 Если (InItem->GetAsFolderTreeItem() != nullptr)
991   Записывает в ItemPendingRename значение InItem
992   Вызывает ScrollItemIntoView(InItem)
```

<a id="sym-1148285"></a>

## SWorldHierarchyImpl::EmptyTreeItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 996 · function

```
void SWorldHierarchyImpl::EmptyTreeItems()
```

AST · строки 996–1010

```
998 Перебор — for (auto& Pair : TreeItemMap)
1000   Вызывает Pair.Value->RemoveAllChildren()
1003 Вызывает PendingOperations.Empty()
1004 Вызывает TreeItemMap.Reset()
1005 Вызывает PendingTreeItemMap.Reset()
1007 Вызывает RootTreeItems.Empty()
1008 Вызывает NewItemActions.Empty()
1009 Вызывает ItemPendingRename.Reset()
```

<a id="sym-1148286"></a>

## SWorldHierarchyImpl::RepopulateEntireTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1012 · function

```
void SWorldHierarchyImpl::RepopulateEntireTree()
```

AST · строки 1012–1040

```
1014 Вызывает EmptyTreeItems()
1016 Перебор — for (const TSharedPtr<FLevelModel>& Level : WorldModel->GetFilteredLevels())
1018   Если (Level.IsValid())
1020     Вызывает ConstructItemFor<WorldHierarchy::FLevelModelTreeItem>(Level.ToSharedRef())
1024 Если (FLevelFolders::IsAvailable() && WorldModel->HasFolderSupport())
1026   Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
1029   Перебор — for (TSharedPtr<FLevelModel> RootLevel : WorldModel->GetRootLevelList())
1031     Перебор — for (const auto& Pair : LevelFolders.GetFolderProperties(RootLevel.ToSharedRef()))
1033       Если (!TreeItemMap.Contains(Pair.Key))
1035         Вызывает ConstructItemFor<WorldHierarchy::FFolderTreeItem>(Pair.Key)
```

<a id="sym-1148287"></a>

## SWorldHierarchyImpl::GetParentsExpansionState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1042 · function

```
TMap<WorldHierarchy::FWorldTreeItemID,bool> SWorldHierarchyImpl::GetParentsExpansionState() const
```

AST · строки 1042–1055

```
1044 Объявляет — TMap<WorldHierarchy::FWorldTreeItemID, bool> ExpansionStates;
1046 Перебор — for (const auto& Pair : TreeItemMap)
1048   Если (Pair.Value->GetChildren().Num() > 0)
1050     Вызывает ExpansionStates.Add(Pair.Key, Pair.Value->Flags.bExpanded)
1054 Возвращает ExpansionStates
```

<a id="sym-1148288"></a>

## SWorldHierarchyImpl::SetParentsExpansionState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1057 · function

```
void SWorldHierarchyImpl::SetParentsExpansionState(const TMap<WorldHierarchy::FWorldTreeItemID,bool> & ExpansionInfo)
```

AST · строки 1057–1070

```
1059 Перебор — for (const auto& Pair : TreeItemMap)
1061   Объявляет — auto& Item = Pair.Value;
1062   Если (Item->GetChildren().Num() > 0)
1064     Объявляет — const bool* bExpandedPtr = ExpansionInfo.Find(Pair.Key);
1065     Объявляет — bool bExpanded = bExpandedPtr != nullptr ? *bExpandedPtr : Item->Flags.bExpanded;
1067     Вызывает TreeWidget->SetItemExpansion(Item, bExpanded)
```

<a id="sym-1148289"></a>

## SWorldHierarchyImpl::OnBroadcastFolderCreate

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1072 · function

```
void SWorldHierarchyImpl::OnBroadcastFolderCreate(TSharedPtr<FLevelModel> LevelModel,FName NewPath)
```

AST · строки 1072–1078

```
1074 Если (!TreeItemMap.Contains(NewPath))
1076   Вызывает ConstructItemFor<WorldHierarchy::FFolderTreeItem>(NewPath)
```

<a id="sym-1148290"></a>

## SWorldHierarchyImpl::OnBroadcastFolderDelete

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1080 · function

```
void SWorldHierarchyImpl::OnBroadcastFolderDelete(TSharedPtr<FLevelModel> LevelModel,FName Path)
```

AST · строки 1080–1089

```
1082 Объявляет — WorldHierarchy::FWorldTreeItemPtr* Folder = TreeItemMap.Find(Path);
1084 Если (Folder != nullptr)
1086   Вызывает PendingOperations.Emplace(WorldHierarchy::FPendingWorldTreeOperation::Removed, Folder->ToSharedRef())
1087   Вызывает RefreshView()
```

<a id="sym-1148291"></a>

## SWorldHierarchyImpl::OnBroadcastFolderMove

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1091 · function

```
void SWorldHierarchyImpl::OnBroadcastFolderMove(TSharedPtr<FLevelModel> LevelModel,FName OldPath,FName NewPath)
```

AST · строки 1091–1124

```
1093 Объявляет — WorldHierarchy::FWorldTreeItemPtr Folder = TreeItemMap.FindRef(OldPath);
1095 Если (Folder.IsValid())
1098   Вызывает TreeItemMap.Remove(Folder->GetID())
1101   Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> AllSelectedItems = GetSelectedTreeItems();
1105   Объявляет — WorldHierarchy::FFolderTreeItem* FolderItem = Folder->GetAsFolderTreeItem();
1106   Вызывает FolderItem->SetNewPath(NewPath)
1109   Перебор — for (WorldHierarchy::FWorldTreeItemPtr Child : Folder->GetChildren())
1113     Если (!AllSelectedItems.Contains(Child) && Child->GetAsLevelModelTreeItem() != nullptr)
1115       Вызывает Child->SetParentPath(NewPath)
1119   Вызывает TreeItemMap.Add(Folder->GetID(), Folder)
1121   Вызывает PendingOperations.Emplace(WorldHierarchy::FPendingWorldTreeOperation::Moved, Folder.ToSharedRef())
1122   Вызывает RefreshView()
```

<a id="sym-1148292"></a>

## SWorldHierarchyImpl::FullRefresh

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1126 · function

```
void SWorldHierarchyImpl::FullRefresh()
```

AST · строки 1126–1130

```
1128 Записывает в bFullRefresh значение true
1129 Вызывает RefreshView()
```

<a id="sym-1148293"></a>

## SWorldHierarchyImpl::RebuildFoldersAndFullRefresh

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1132 · function

```
void SWorldHierarchyImpl::RebuildFoldersAndFullRefresh()
```

AST · строки 1132–1136

```
1134 Записывает в bRebuildFolders значение true
1135 Вызывает FullRefresh()
```

<a id="sym-1148294"></a>

## SWorldHierarchyImpl::RequestSort

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1138 · function

```
void SWorldHierarchyImpl::RequestSort()
```

Выполняет присваивание bSortDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1138–1141

```
1140 Записывает в bSortDirty значение true
```

<a id="sym-1148295"></a>

## SWorldHierarchyImpl::Populate

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1143 · function

```
void SWorldHierarchyImpl::Populate()
```

AST · строки 1143–1246

```
1145 Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
1147 Объявляет — bool bMadeSignificantChanges = false;
1149 Объявляет — const TMap<WorldHierarchy::FWorldTreeItemID, bool> ExpansionStateInfo = GetParentsExpansionState();
1151 Если (bRebuildFolders)
1153   Если (FLevelFolders::IsAvailable())
1155     Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
1157     Перебор — for (TSharedPtr<FLevelModel> LevelModel : WorldModel->GetRootLevelList())
1159       Вызывает LevelFolders.RebuildFolderList(LevelModel.ToSharedRef())
1163   Записывает в bRebuildFolders значение false
1166 Если (bFullRefresh)
1168   Вызывает RepopulateEntireTree()
1170   Записывает в bFullRefresh значение false
1171   Записывает в bMadeSignificantChanges значение true
1174 Если (PendingOperations.Num() > 0)
1176   Объявляет — const int32 End = FMath::Min(PendingOperations.Num(), MaxPendingOperations);
1177   Цикл — for (int32 Index = 0; Index < End; ++Index)
1179     Объявляет — const WorldHierarchy::FPendingWorldTreeOperation& PendingOp = PendingOperations[Index];
1180     Выбор ветви — switch (PendingOp.Operation)
1182       Ветка WorldHierarchy::FPendingWorldTreeOperation::Added
1183         Записывает в bMadeSignificantChanges значение AddItemToTree(PendingOp.Item)
1184         Выходит из ближайшего цикла или switch — break;
1186       Ветка WorldHierarchy::FPendingWorldTreeOperation::Moved
1187         Записывает в bMadeSignificantChanges значение true
1188         Вызывает OnItemMoved(PendingOp.Item)
1189         Выходит из ближайшего цикла или switch — break;
1191       Ветка WorldHierarchy::FPendingWorldTreeOperation::Removed
1192         Записывает в bMadeSignificantChanges значение true
1193         Вызывает RemoveItemFromTree(PendingOp.Item)
1194         Выходит из ближайшего цикла или switch — break;
1196       Ветка default
1197         Вызывает check(false)
1198         Выходит из ближайшего цикла или switch — break;
1202   Вызывает PendingOperations.RemoveAt(0, End)
1205 Вызывает SetParentsExpansionState(ExpansionStateInfo)
1207 Если (ItemsSelectedAfterRefresh.Num() > 0)
1209   Объявляет — bool bScrolledIntoView = false;
1210   Перебор — for (const WorldHierarchy::FWorldTreeItemID& ID : ItemsSelectedAfterRefresh)
1212     Если (TreeItemMap.Contains(ID))
1214       Объявляет — WorldHierarchy::FWorldTreeItemPtr Item = TreeItemMap[ID];
1216       Цикл — for (WorldHierarchy::FWorldTreeItemPtr ItemParent = Item->GetParent(); ItemParent.IsValid(); ItemParent = ItemParent->GetParent())
1218         Вызывает TreeWidget->SetItemExpansion(ItemParent, true)
1221       Вызывает TreeWidget->SetItemSelection(Item, true)
1223       Если (!bScrolledIntoView)
1225         Записывает в bScrolledIntoView значение true
1226         Вызывает TreeWidget->RequestScrollIntoView(Item)
1231   Вызывает ItemsSelectedAfterRefresh.Empty()
1234 Если (bMadeSignificantChanges)
1236   Вызывает RequestSort()
1239 Вызывает TreeWidget->RequestTreeRefresh()
1241 Если (PendingOperations.Num() == 0)
1243   Вызывает NewItemActions.Empty()
1244   Записывает в bNeedsRefresh значение false
```

<a id="sym-1148296"></a>

## SWorldHierarchyImpl::AddItemToTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1248 · function

```
bool SWorldHierarchyImpl::AddItemToTree(WorldHierarchy::FWorldTreeItemRef InItem)
```

AST · строки 1248–1293

```
1250 Объявляет — const WorldHierarchy::FWorldTreeItemID ItemID = InItem->GetID();
1252 Объявляет — bool bItemAdded = false;
1254 Вызывает PendingTreeItemMap.Remove(ItemID)
1255 Если (!TreeItemMap.Find(ItemID))
1259   Объявляет — bool bFilteredOut = !PassesFilter(*InItem);
1261   Записывает в InItem->Flags.bFilteredOut значение bFilteredOut
1263   Если (!bFilteredOut)
1265     Вызывает AddUnfilteredItemToTree(InItem)
1266     Записывает в bItemAdded значение true
1268     Если (WorldHierarchy::ENewItemAction* ActionPtr = NewItemActions.Find(ItemID))
1270       Объявляет — WorldHierarchy::ENewItemAction Actions = *ActionPtr;
1272       Если ((Actions & WorldHierarchy::ENewItemAction::Select) != WorldHierarchy::ENewItemAction::None)
1274         Вызывает TreeWidget->ClearSelection()
1275         Вызывает TreeWidget->SetItemSelection(InItem, true)
1278       Если ((Actions & WorldHierarchy::ENewItemAction::Rename) != WorldHierarchy::ENewItemAction::None)
1280         Записывает в ItemPendingRename значение InItem
1283       Объявляет — WorldHierarchy::ENewItemAction ScrollIntoView = WorldHierarchy::ENewItemAction::ScrollIntoView | WorldHierarchy::ENewItemAction::Rename;
1284       Если ((Actions & ScrollIntoView) != WorldHierarchy::ENewItemAction::None)
1286         Вызывает ScrollItemIntoView(InItem)
1292 Возвращает bItemAdded
```

<a id="sym-1148297"></a>

## SWorldHierarchyImpl::AddUnfilteredItemToTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1295 · function

```
void SWorldHierarchyImpl::AddUnfilteredItemToTree(WorldHierarchy::FWorldTreeItemRef InItem)
```

AST · строки 1295–1336

```
1297 Объявляет — WorldHierarchy::FWorldTreeItemPtr Parent = EnsureParentForItem(InItem);
1298 Объявляет — const WorldHierarchy::FWorldTreeItemID ItemID = InItem->GetID();
1300 Если (TreeItemMap.Contains(ItemID))
1302   Вызывает UE_LOGF(LogWorldHierarchy, Error, "(%d | %ls) already exists in the World Hierarchy. Dumping map...", GetTypeHash(ItemID), *InItem->GetDisplayString())
1304   Перебор — for (const auto& Entry : TreeItemMap)
1306     Вызывает UE_LOGF(LogWorldHierarchy, Log, "(%d | %ls)", GetTypeHash(Entry.Key), *Entry.Value->GetDisplayString())
1310   Вызывает check(false)
1313 Вызывает TreeItemMap.Add(ItemID, InItem)
1315 Если (Parent.IsValid())
1317   Вызывает Parent->AddChild(InItem)
1319 Иначе
1321   Вызывает RootTreeItems.Add(InItem)
1324 Если (FLevelFolders::IsAvailable())
1326   Объявляет — WorldHierarchy::FFolderTreeItem* Folder = InItem->GetAsFolderTreeItem();
1328   Если (Folder != nullptr)
1330     Если (const FLevelFolderProps* Props = FLevelFolders::Get().GetFolderProperties(InItem->GetRootItem().ToSharedRef(), Folder->GetFullPath()))
1332       Вызывает InItem->SetExpansion(Props->bExpanded)
```

<a id="sym-1148298"></a>

## SWorldHierarchyImpl::RemoveItemFromTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1338 · function

```
void SWorldHierarchyImpl::RemoveItemFromTree(WorldHierarchy::FWorldTreeItemRef InItem)
```

AST · строки 1338–1356

```
1340 Если (TreeItemMap.Contains(InItem->GetID()))
1342   Объявляет — WorldHierarchy::FWorldTreeItemPtr Parent = InItem->GetParent();
1344   Если (Parent.IsValid())
1346     Вызывает Parent->RemoveChild(InItem)
1347     Вызывает OnChildRemovedFromParent(Parent.ToSharedRef())
1349   Иначе
1351     Вызывает RootTreeItems.Remove(InItem)
1354   Вызывает TreeItemMap.Remove(InItem->GetID())
```

<a id="sym-1148299"></a>

## SWorldHierarchyImpl::OnItemMoved

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1358 · function

```
void SWorldHierarchyImpl::OnItemMoved(WorldHierarchy::FWorldTreeItemRef InItem)
```

AST · строки 1358–1391

```
1361 Если (!InItem->Flags.bFilteredOut && !PassesFilter(*InItem))
1363   Вызывает RemoveItemFromTree(InItem)
1365 Иначе
1367   Объявляет — WorldHierarchy::FWorldTreeItemPtr Parent = InItem->GetParent();
1369   Если (Parent.IsValid())
1371     Вызывает Parent->RemoveChild(InItem)
1372     Вызывает OnChildRemovedFromParent(Parent.ToSharedRef())
1374   Иначе
1376     Вызывает RootTreeItems.Remove(InItem)
1379   Записывает в Parent значение EnsureParentForItem(InItem)
1380   Если (Parent.IsValid())
1382     Вызывает Parent->AddChild(InItem)
1383     Вызывает Parent->SetExpansion(true)
1384     Вызывает TreeWidget->SetItemExpansion(Parent, true)
1386   Иначе
1388     Вызывает RootTreeItems.Add(InItem)
```

<a id="sym-1148300"></a>

## SWorldHierarchyImpl::ScrollItemIntoView

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1393 · function

```
void SWorldHierarchyImpl::ScrollItemIntoView(WorldHierarchy::FWorldTreeItemPtr Item)
```

AST · строки 1393–1404

```
1395 Объявляет — WorldHierarchy::FWorldTreeItemPtr Parent = Item->GetParent();
1397 Цикл с условием — while (Parent.IsValid())
1399   Вызывает TreeWidget->SetItemExpansion(Parent, true)
1400   Записывает в Parent значение Parent->GetParent()
1403 Вызывает TreeWidget->RequestScrollIntoView(Item)
```

<a id="sym-1148301"></a>

## SWorldHierarchyImpl::OnChildRemovedFromParent

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1406 · function

```
void SWorldHierarchyImpl::OnChildRemovedFromParent(WorldHierarchy::FWorldTreeItemRef InParent)
```

AST · строки 1406–1413

```
1408 Если (InParent->Flags.bFilteredOut && InParent->GetChildren().Num() == 0)
1411   Вызывает RemoveItemFromTree(InParent)
```

<a id="sym-1148302"></a>

## SWorldHierarchyImpl::EnsureParentForItem

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1415 · function

```
WorldHierarchy::FWorldTreeItemPtr SWorldHierarchyImpl::EnsureParentForItem(WorldHierarchy::FWorldTreeItemRef Item)
```

AST · строки 1415–1435

```
1417 Объявляет — WorldHierarchy::FWorldTreeItemID ParentID = Item->GetParentID();
1418 Объявляет — WorldHierarchy::FWorldTreeItemPtr ParentPtr;
1420 Если (TreeItemMap.Contains(ParentID))
1422   Записывает в ParentPtr значение TreeItemMap[ParentID]
1424 Иначе
1426   Записывает в ParentPtr значение Item->CreateParent()
1427   Если (ParentPtr.IsValid())
1429     Вызывает AddUnfilteredItemToTree(ParentPtr.ToSharedRef())
1434 Возвращает ParentPtr
```

<a id="sym-1148303"></a>

## SWorldHierarchyImpl::IsTreeItemExpanded

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1437 · function

```
bool SWorldHierarchyImpl::IsTreeItemExpanded(WorldHierarchy::FWorldTreeItemPtr Item) const
```

AST · строки 1437–1440

```
1439 Возвращает Item->Flags.bExpanded
```

<a id="sym-1148304"></a>

## SWorldHierarchyImpl::SortItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1442 · function

```
void SWorldHierarchyImpl::SortItems(TArray<WorldHierarchy::FWorldTreeItemPtr> & Items)
```

AST · строки 1442–1458

```
1444 Если (Items.Num() > 1)
1446   Вызывает Items.Sort([](WorldHierarchy::FWorldTreeItemPtr Item1, WorldHierarchy::FWorldTreeItemPtr Item2) { const int32 Priority1 = Item1->GetSortPriority(); const int32 Priority2 = Item2->GetSortPriority(); if (Priority1 == Priority2) { return Item1->GetDisplayString() < Item2->GetDisplayString(); } return Priority1 > Priority2; })
```

<a id="sym-1148305"></a>

## SWorldHierarchyImpl::SortItems::__anonb072c15d0202

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1446 · function

```
SWorldHierarchyImpl::SortItems::__anonb072c15d0202(WorldHierarchy::FWorldTreeItemPtr Item1, WorldHierarchy::FWorldTreeItemPtr Item2)
```

Лямбда AST · строки 1446–1456

```
1446 Захват лямбды — []
1447 Объявляет — const int32 Priority1 = Item1->GetSortPriority();
1448 Объявляет — const int32 Priority2 = Item2->GetSortPriority();
1450 Если (Priority1 == Priority2)
1452   Возвращает Item1->GetDisplayString() < Item2->GetDisplayString()
1455 Возвращает Priority1 > Priority2
```

<a id="sym-1148306"></a>

## SWorldHierarchyImpl::TransformLevelToString

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1460 · function

```
void SWorldHierarchyImpl::TransformLevelToString(const FLevelModel * Level,TArray<FString> & OutSearchStrings) const
```

AST · строки 1460–1466

```
1462 Если (Level != nullptr && Level->HasValidPackage())
1464   Вызывает OutSearchStrings.Add(FPackageName::GetShortName(Level->GetLongPackageName()))
```

<a id="sym-1148307"></a>

## SWorldHierarchyImpl::TransformItemToString

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1468 · function

```
void SWorldHierarchyImpl::TransformItemToString(const WorldHierarchy::IWorldTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 1468–1471

```
1470 Вызывает OutSearchStrings.Add(Item.GetDisplayString())
```

<a id="sym-1148308"></a>

## SWorldHierarchyImpl::SetFilterText

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1473 · function

```
void SWorldHierarchyImpl::SetFilterText(const FText & InFilterText)
```

AST · строки 1473–1481

```
1476 Если (SearchBoxLevelFilter.IsValid())
1478   Вызывает SearchBoxLevelFilter->SetRawFilterText(InFilterText)
1480 Вызывает SearchBoxHierarchyFilter->SetRawFilterText(InFilterText)
```

<a id="sym-1148309"></a>

## SWorldHierarchyImpl::GetSearchBoxText

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1483 · function

```
FText SWorldHierarchyImpl::GetSearchBoxText() const
```

Возвращает результат SearchBoxHierarchyFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1486

```
1485 Возвращает SearchBoxHierarchyFilter->GetRawFilterText()
```

<a id="sym-1148310"></a>

## SWorldHierarchyImpl::GetFilterStatusText

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1488 · function

```
FText SWorldHierarchyImpl::GetFilterStatusText() const
```

AST · строки 1488–1517

```
1490 Объявляет — const int32 SelectedLevelsCount = WorldModel->GetSelectedLevels().Num();
1491 Объявляет — const int32 TotalLevelsCount = WorldModel->GetAllLevels().Num();
1492 Объявляет — const int32 FilteredLevelsCount = WorldModel->GetFilteredLevels().Num();
1494 Если (!WorldModel->IsFilterActive())
1496   Если (SelectedLevelsCount == 0)
1498     Возвращает FText::Format(LOCTEXT("ShowingAllLevelsFmt", "{0} levels"), FText::AsNumber(TotalLevelsCount))
1500   Иначе
1502     Возвращает FText::Format(LOCTEXT("ShowingAllLevelsSelectedFmt", "{0} levels ({1} selected)"), FText::AsNumber(TotalLevelsCount), FText::AsNumber(SelectedLevelsCount))
1505 Иначе
1505   Если (WorldModel->IsFilterActive() && FilteredLevelsCount == 0)
1507     Возвращает FText::Format(LOCTEXT("ShowingNoLevelsFmt", "No matching levels ({0} total)"), FText::AsNumber(TotalLevelsCount))
1509   Иначе
1509     Если (SelectedLevelsCount != 0)
1511       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeLevelsSelectedFmt", "Showing {0} of {1} levels ({2} selected)"), FText::AsNumber(FilteredLevelsCount), FText::AsNumber(TotalLevelsCount), FText::AsNumber(SelectedLevelsCount))
1513     Иначе
1515       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeLevelsFmt", "Showing {0} of {1} levels"), FText::AsNumber(FilteredLevelsCount), FText::AsNumber(TotalLevelsCount))
```

<a id="sym-1148311"></a>

## SWorldHierarchyImpl::OnCreateFolderClicked

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1519 · function

```
FReply SWorldHierarchyImpl::OnCreateFolderClicked()
```

AST · строки 1519–1527

```
1522 Объявляет — TSharedPtr<FLevelModel> PersistentLevel = WorldModel->GetRootLevelList()[0];
1524 Вызывает CreateFolder(PersistentLevel)
1526 Возвращает FReply::Handled()
```

<a id="sym-1148312"></a>

## SWorldHierarchyImpl::GetEmptyLabelVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1529 · function

```
EVisibility SWorldHierarchyImpl::GetEmptyLabelVisibility() const
```

AST · строки 1529–1532

```
1531 Возвращает ( !bFoldersOnlyMode || RootTreeItems.Num() > 0 ) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1148313"></a>

## SWorldHierarchyImpl::CreateFolder

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1534 · function

```
void SWorldHierarchyImpl::CreateFolder(TSharedPtr<FLevelModel> InModel,FName ParentPath,const bool bMoveSelected)
```

AST · строки 1534–1591

```
1536 Если (FLevelFolders::IsAvailable())
1538   Объявляет — TSharedPtr<FLevelModel> PersistentLevelModel = InModel;
1539   Если (!InModel.IsValid())
1542     Записывает в PersistentLevelModel значение WorldModel->GetRootLevelList()[0]
1545   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
1547   Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
1548   Объявляет — FName NewFolderName = ParentPath;
1551   Если (NewFolderName.IsNone())
1554     Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> SelectedItems = GetSelectedTreeItems();
1556     Объявляет — TSet<FName> SharedAncestorPaths = SelectedItems.Num() > 0 ? SelectedItems[0]->GetAncestorPaths() : TSet<FName>();
1558     Цикл — for (int32 Index = 1; Index < SelectedItems.Num(); ++Index)
1560       Записывает в SharedAncestorPaths значение SharedAncestorPaths.Intersect(SelectedItems[Index]->GetAncestorPaths())
1562       Если (SharedAncestorPaths.Num() == 0)
1565         Выходит из ближайшего цикла или switch — break;
1570     Перебор — for (FName Ancestor : SharedAncestorPaths)
1572       Если (Ancestor.ToString().Len() > NewFolderName.ToString().Len())
1574         Записывает в NewFolderName значение Ancestor
1579   Записывает в NewFolderName значение LevelFolders.GetDefaultFolderName(PersistentLevelModel.ToSharedRef(), NewFolderName)
1581   Если (bMoveSelected)
1583     Вызывает MoveItemsTo(PersistentLevelModel, NewFolderName)
1585   Иначе
1585     Если (FLevelFolders::IsAvailable())
1587       Вызывает LevelFolders.CreateFolder(PersistentLevelModel.ToSharedRef(), NewFolderName)
1588       Вызывает NewItemActions.Add(NewFolderName, WorldHierarchy::ENewItemAction::Select | WorldHierarchy::ENewItemAction::Rename)
```

<a id="sym-1148314"></a>

## SWorldHierarchyImpl::MoveItemsTo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1593 · function

```
void SWorldHierarchyImpl::MoveItemsTo(TSharedPtr<FLevelModel> InModel,FName InPath)
```

AST · строки 1593–1636

```
1595 Если (FLevelFolders::IsAvailable())
1597   Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
1600   Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> PreviouslySelectedItems = GetSelectedTreeItems();
1601   Объявляет — TArray<WorldHierarchy::FFolderTreeItem*> SelectedFolders;
1603   Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : PreviouslySelectedItems)
1605     Если (WorldHierarchy::FFolderTreeItem* Folder = Item->GetAsFolderTreeItem())
1607       Вызывает SelectedFolders.Add(Folder)
1612   Вызывает LevelFolders.CreateFolderContainingSelectedLevels(WorldModel.ToSharedRef(), InModel.ToSharedRef(), InPath)
1615   Перебор — for (TSharedPtr<FLevelModel> SelectedLevel : WorldModel->GetSelectedLevels())
1617     Объявляет — WorldHierarchy::FWorldTreeItemID LevelID(SelectedLevel->GetLevelObject());
1619     Если (TreeItemMap.Contains(LevelID))
1621       Вызывает PendingOperations.Emplace(WorldHierarchy::FPendingWorldTreeOperation::Moved, TreeItemMap[LevelID].ToSharedRef())
1626   Перебор — for (WorldHierarchy::FFolderTreeItem* Folder : SelectedFolders)
1628     Объявляет — FName OldPath = Folder->GetFullPath();
1629     Объявляет — FName NewPath = FName(*(InPath.ToString() / Folder->GetLeafName().ToString()));
1631     Вызывает LevelFolders.RenameFolder(Folder->GetRootItem().ToSharedRef(), OldPath, NewPath)
1634   Вызывает NewItemActions.Add(InPath, WorldHierarchy::ENewItemAction::Select | WorldHierarchy::ENewItemAction::Rename)
```

<a id="sym-1148315"></a>

## SWorldHierarchyImpl::DeleteFolders

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1638 · function

```
void SWorldHierarchyImpl::DeleteFolders(TArray<WorldHierarchy::FWorldTreeItemPtr> SelectedItems,bool bTransactional)
```

AST · строки 1638–1701

```
1640 Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> FolderItems;
1641 Объявляет — TSet<FName> DeletedPaths;
1643 Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : SelectedItems)
1646   Если (WorldHierarchy::FFolderTreeItem* Folder = Item->GetAsFolderTreeItem())
1648     Вызывает FolderItems.Add(Item)
1649     Вызывает DeletedPaths.Add(Folder->GetFullPath())
1653 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteFolderTransaction", "Delete Folder"));
1654 Объявляет — FLevelFolders& LevelFolders = FLevelFolders::Get();
1657 Перебор — for (WorldHierarchy::FWorldTreeItemPtr Item : FolderItems)
1659   Объявляет — TSharedRef<FLevelModel> LevelModel = Item->GetRootItem().ToSharedRef();
1662   Объявляет — FName ItemPath = Item->GetAsFolderTreeItem()->GetFullPath();
1664   Объявляет — FName ParentPath = ItemPath;
1665   Тело цикла — do
1667     Записывает в ParentPath значение WorldHierarchy::GetParentPath(ParentPath)
1665   Условие продолжения — (DeletedPaths.Contains(ParentPath) && !ParentPath.IsNone())
1670   Объявляет — TArray<WorldHierarchy::FWorldTreeItemPtr> Children = Item->GetChildren();
1671   Перебор — for (WorldHierarchy::FWorldTreeItemPtr Child : Children)
1673     Если (!SelectedItems.Contains(Child))
1675       Если (WorldHierarchy::FFolderTreeItem* ChildFolder = Child->GetAsFolderTreeItem())
1677         Объявляет — FName NewChildPath = ChildFolder->GetLeafName();
1678         Если (!ParentPath.IsNone())
1680           Записывает в NewChildPath значение FName(*(ParentPath.ToString() / NewChildPath.ToString()))
1683         Вызывает LevelFolders.RenameFolder(LevelModel, ChildFolder->GetFullPath(), NewChildPath)
1685       Иначе
1687         Вызывает Child->SetParentPath(ParentPath)
1688         Вызывает OnItemMoved(Child.ToSharedRef())
1694   Вызывает LevelFolders.DeleteFolder(LevelModel, ItemPath)
1697 Если (!bTransactional || FolderItems.Num() == 0)
1699   Вызывает Transaction.Cancel()
```

<a id="sym-1148316"></a>

## SWorldHierarchyImpl::GetFilterStatusTextColor

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1703 · function

```
FSlateColor SWorldHierarchyImpl::GetFilterStatusTextColor() const
```

AST · строки 1703–1720

```
1705 Если (!WorldModel->IsFilterActive())
1708   Возвращает FLinearColor(1.0f, 1.0f, 1.0f)
1710 Иначе
1710   Если (WorldModel->GetFilteredLevels().Num() == 0)
1713     Возвращает FLinearColor(1.0f, 0.4f, 0.4f)
1715   Иначе
1718     Возвращает FLinearColor(0.4f, 1.0f, 0.4f)
```

<a id="sym-1148317"></a>

## SWorldHierarchyImpl::GetViewButtonContent

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1722 · function

```
TSharedRef<SWidget> SWorldHierarchyImpl::GetViewButtonContent()
```

AST · строки 1722–1754

```
1724 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1726 Вызывает MenuBuilder.BeginSection("SubLevelsViewMenu", LOCTEXT("ShowHeading", "Show"))
1728 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ToggleDisplayPaths", "Display Paths"), LOCTEXT("ToggleDisplayPaths_Tooltip", "If enabled, displays the path for each level"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SWorldHierarchyImpl::ToggleDisplayPaths_Executed), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SWorldHierarchyImpl::GetDisplayPathsState)), NAME_None, EUserInterfaceActionType::ToggleButton )
1739 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ToggleDisplayActorsCount", "Display Actors Count"), LOCTEXT("ToggleDisplayActorsCount_Tooltip", "If enabled, displays actors count for each level"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SWorldHierarchyImpl::ToggleDisplayActorsCount_Executed), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SWorldHierarchyImpl::GetDisplayActorsCountState)), NAME_None, EUserInterfaceActionType::ToggleButton )
1751 Вызывает MenuBuilder.EndSection()
1753 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1148318"></a>

## SWorldHierarchyImpl::GetDisplayPathsState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1756 · function

```
bool SWorldHierarchyImpl::GetDisplayPathsState() const
```

Возвращает результат WorldModel->GetDisplayPathsState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1756–1759

```
1758 Возвращает WorldModel->GetDisplayPathsState()
```

<a id="sym-1148319"></a>

## SWorldHierarchyImpl::ToggleDisplayActorsCount_Executed

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1761 · function

```
void SWorldHierarchyImpl::ToggleDisplayActorsCount_Executed()
```

AST · строки 1761–1764

```
1763 Вызывает WorldModel->SetDisplayActorsCountState(!WorldModel->GetDisplayActorsCountState())
```

<a id="sym-1148320"></a>

## SWorldHierarchyImpl::GetDisplayActorsCountState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1766 · function

```
bool SWorldHierarchyImpl::GetDisplayActorsCountState() const
```

Возвращает результат WorldModel->GetDisplayActorsCountState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1766–1769

```
1768 Возвращает WorldModel->GetDisplayActorsCountState()
```

<a id="sym-1148321"></a>

## SWorldHierarchyImpl::PostUndo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.cpp, строка 1771 · function

```
void SWorldHierarchyImpl::PostUndo(bool bSuccess)
```

AST · строки 1771–1777

```
1773 Если (!bIsReentrant)
1775   Вызывает FullRefresh()
```

<a id="sym-1148322"></a>

## WorldHierarchy::FPendingWorldTreeOperation::FPendingWorldTreeOperation

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 30 · function

```
WorldHierarchy::FPendingWorldTreeOperation::FPendingWorldTreeOperation(EType InOp,FWorldTreeItemRef InItem)
```

AST · строки 30–30

```
30 Инициализирует — : Operation(InOp), Item(InItem)
30 Пустое тело функции.
```

<a id="sym-1148323"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 51 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWorldHierarchyItemPicked,WorldHierarchy::FWorldTreeItemRef)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWorldHierarchyItemPicked,WorldHierarchy::FWorldTreeItemRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1148324"></a>

## SWorldHierarchyImpl::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 58 · function

```
SWorldHierarchyImpl::SLATE_BEGIN_ARGS(SWorldHierarchyImpl)
```

AST · строки 58–60

```
59 Инициализирует — : _ShowFoldersOnly(false)
60 Пустое тело функции.
```

<a id="sym-1148325"></a>

## SWorldHierarchyImpl::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 62 · prototype

```
SWorldHierarchyImpl::SLATE_ARGUMENT(TSharedPtr<FLevelCollectionModel>,InWorldModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The world represented by this hierarchy
```

<a id="sym-1148326"></a>

## SWorldHierarchyImpl::~SWorldHierarchyImpl

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 72 · prototype

```
SWorldHierarchyImpl::~SWorldHierarchyImpl()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148252)

<a id="sym-1148327"></a>

## SWorldHierarchyImpl::Construct

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 74 · prototype

```
void SWorldHierarchyImpl::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148253)

<a id="sym-1148328"></a>

## SWorldHierarchyImpl::RefreshView

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 77 · prototype

```
void SWorldHierarchyImpl::RefreshView()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148256)

Комментарий исходника

```
Regenerates current items
```

<a id="sym-1148329"></a>

## SWorldHierarchyImpl::Tick

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 79 · prototype

```
void SWorldHierarchyImpl::Tick(const FGeometry & AllotedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148254)

<a id="sym-1148330"></a>

## SWorldHierarchyImpl::CreateFolder

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 82 · prototype

```
void SWorldHierarchyImpl::CreateFolder(TSharedPtr<FLevelModel> InModel,FName ParentPath=NAME_None,const bool bMoveSelected=true)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148313)

Комментарий исходника

```
Creates a new folder for the hierarchy. If ParentPath is defined, the folder will be created relative to that path.
```

<a id="sym-1148331"></a>

## SWorldHierarchyImpl::MoveItemsTo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 85 · prototype

```
void SWorldHierarchyImpl::MoveItemsTo(TSharedPtr<FLevelModel> InModel,FName Path)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148314)

Комментарий исходника

```
Moves the current selection to the specified path
```

<a id="sym-1148332"></a>

## SWorldHierarchyImpl::InitiateRename

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 88 · prototype

```
void SWorldHierarchyImpl::InitiateRename(WorldHierarchy::FWorldTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148284)

Комментарий исходника

```
Initiates a rename of the selected item
```

<a id="sym-1148333"></a>

## SWorldHierarchyImpl::DeleteFolders

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 91 · prototype

```
void SWorldHierarchyImpl::DeleteFolders(TArray<WorldHierarchy::FWorldTreeItemPtr> SelectedItems,bool bTransactional=true)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148315)

Комментарий исходника

```
Deletes the folders contained in the selection from the hierarchy tree.
```

<a id="sym-1148334"></a>

## SWorldHierarchyImpl::MoveDroppedItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 94 · prototype

```
void SWorldHierarchyImpl::MoveDroppedItems(const TArray<WorldHierarchy::FWorldTreeItemPtr> & DraggedItems,FName FolderPath)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148271)

Комментарий исходника

```
Moves selected items from a drag and drop operation
```

<a id="sym-1148335"></a>

## SWorldHierarchyImpl::AddDroppedLevelsToFolder

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 97 · prototype

```
void SWorldHierarchyImpl::AddDroppedLevelsToFolder(const TArray<FAssetData> & WorldAssetList,FName FolderPath)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148272)

Комментарий исходника

```
Adds the specified levels to the hierarchy under the specified folder path
```

<a id="sym-1148336"></a>

## SWorldHierarchyImpl::GetSelectedTreeItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 100 · function

```
TArray<WorldHierarchy::FWorldTreeItemPtr> SWorldHierarchyImpl::GetSelectedTreeItems() const
```

Возвращает результат TreeWidget->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает TreeWidget->GetSelectedItems()
```

<a id="sym-1148337"></a>

## SWorldHierarchyImpl::IsColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 106 · prototype

```
bool SWorldHierarchyImpl::IsColumnVisible(FName ColumnId) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148273)

Комментарий исходника

```
@see WorldHierarchyColumns.h for named columns.
@return Whether Column is visible in the UI.
```

<a id="sym-1148338"></a>

## SWorldHierarchyImpl::SetColumnVisible

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 111 · prototype

```
void SWorldHierarchyImpl::SetColumnVisible(FName ColumnId,bool bVisible)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148274)

Комментарий исходника

```
Sets whether Column is visible in the UI.
@see WorldHierarchyColumns.h for named columns.
```

<a id="sym-1148339"></a>

## SWorldHierarchyImpl::IsVisibleInConfig

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 114 · prototype

```
bool SWorldHierarchyImpl::IsVisibleInConfig(FName ColumnId)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148275)

Комментарий исходника

```
@return Whether the column will be visible according to the config.
```

<a id="sym-1148340"></a>

## SWorldHierarchyImpl::SetWillBeVisibleInConfigTransient

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 116 · prototype

```
void SWorldHierarchyImpl::SetWillBeVisibleInConfigTransient(FName ColumnId,bool bIsVisible)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148276)

Комментарий исходника

```
Sets whether the next widget created from now will have ColumnId visible but does not save it into the config.
```

<a id="sym-1148341"></a>

## SWorldHierarchyImpl::PostUndo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 120 · prototype

```
void SWorldHierarchyImpl::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148321)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-1148342"></a>

## SWorldHierarchyImpl::PostRedo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 121 · function

```
void SWorldHierarchyImpl::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает PostUndo(bSuccess)
```

<a id="sym-1148343"></a>

## SWorldHierarchyImpl::CreateHeaderRow

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 128 · prototype

```
TSharedRef<SHeaderRow> SWorldHierarchyImpl::CreateHeaderRow()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148257)

Комментарий исходника

```
Creates the header row for the level hierarchy.
```

<a id="sym-1148344"></a>

## SWorldHierarchyImpl::SaveColumnVisibilitiesIntoConfig

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 131 · prototype

```
void SWorldHierarchyImpl::SaveColumnVisibilitiesIntoConfig()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148258)

Комментарий исходника

```
Invokes when the column visibility changes.
```

<a id="sym-1148345"></a>

## SWorldHierarchyImpl::IsRequiredColumn

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 134 · prototype

```
bool SWorldHierarchyImpl::IsRequiredColumn(FName ColumnId)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148259)

Комментарий исходника

```
@return Whether the given column is always shown.
```

<a id="sym-1148346"></a>

## SWorldHierarchyImpl::IsKnownColumn

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 137 · prototype

```
bool SWorldHierarchyImpl::IsKnownColumn(FName ColumnId)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148260)

Комментарий исходника

```
@return Whether the column is used by this UI
```

<a id="sym-1148347"></a>

## SWorldHierarchyImpl::GenerateTreeRow

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 140 · prototype

```
TSharedRef<ITableRow> SWorldHierarchyImpl::GenerateTreeRow(WorldHierarchy::FWorldTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148261)

Комментарий исходника

```
Creates an item for the tree view
```

<a id="sym-1148348"></a>

## SWorldHierarchyImpl::GetChildrenForTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 143 · prototype

```
void SWorldHierarchyImpl::GetChildrenForTree(WorldHierarchy::FWorldTreeItemPtr Item,TArray<WorldHierarchy::FWorldTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148262)

Комментарий исходника

```
Handler for returning a list of children associated with a particular tree node
```

<a id="sym-1148349"></a>

## SWorldHierarchyImpl::ConstructLevelContextMenu

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 146 · prototype

```
TSharedPtr<SWidget> SWorldHierarchyImpl::ConstructLevelContextMenu() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148264)

Комментарий исходника

```
@return the SWidget containing the context menu
```

<a id="sym-1148350"></a>

## SWorldHierarchyImpl::FillFoldersSubmenu

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 149 · prototype

```
void SWorldHierarchyImpl::FillFoldersSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148266)

Комментарий исходника

```
Builds the submenu for moving items to other folders in the hierarchy
```

<a id="sym-1148351"></a>

## SWorldHierarchyImpl::AddMoveToFolderOutliner

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 152 · prototype

```
void SWorldHierarchyImpl::AddMoveToFolderOutliner(FMenuBuilder & MenuBuilder,const TArray<WorldHierarchy::FWorldTreeItemPtr> & CachedSelectedItems,TSharedRef<FLevelModel> RootLevel)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148267)

Комментарий исходника

```
Builds the list of valid folders that an item can be moved to
```

<a id="sym-1148352"></a>

## SWorldHierarchyImpl::FillSelectionSubmenu

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 155 · prototype

```
void SWorldHierarchyImpl::FillSelectionSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148269)

Комментарий исходника

```
Builds the menu that allows for children of a folder to be selected from the context menu
```

<a id="sym-1148353"></a>

## SWorldHierarchyImpl::SelectFolderDescendants

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 158 · prototype

```
void SWorldHierarchyImpl::SelectFolderDescendants(bool bSelectAllDescendants)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148270)

Комментарий исходника

```
Selects the level descendants of the currently selected folders. If bSelectAllDescendants is true, all descendants will be selected instead of immediate children
```

<a id="sym-1148354"></a>

## SWorldHierarchyImpl::OnTreeItemScrolledIntoView

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 161 · prototype

```
void SWorldHierarchyImpl::OnTreeItemScrolledIntoView(WorldHierarchy::FWorldTreeItemPtr Item,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148277)

Комментарий исходника

```
Called after a tree item has been scrolled into view. This initiates a pending rename.
```

<a id="sym-1148355"></a>

## SWorldHierarchyImpl::OnExpansionChanged

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 164 · prototype

```
void SWorldHierarchyImpl::OnExpansionChanged(WorldHierarchy::FWorldTreeItemPtr Item,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148278)

Комментарий исходника

```
Called by TreeView widget whenever tree item expanded or collapsed
```

<a id="sym-1148356"></a>

## SWorldHierarchyImpl::OnSelectionChanged

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 167 · prototype

```
void SWorldHierarchyImpl::OnSelectionChanged(const WorldHierarchy::FWorldTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148279)

Комментарий исходника

```
Called by TreeView widget whenever selection is changed
```

<a id="sym-1148357"></a>

## SWorldHierarchyImpl::OnUpdateSelection

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 170 · prototype

```
void SWorldHierarchyImpl::OnUpdateSelection()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148280)

Комментарий исходника

```
Handles selection changes in data source
```

<a id="sym-1148358"></a>

## SWorldHierarchyImpl::OnTreeViewMouseButtonDoubleClick

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 177 · prototype

```
void SWorldHierarchyImpl::OnTreeViewMouseButtonDoubleClick(WorldHierarchy::FWorldTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148281)

Комментарий исходника

```
Called by STreeView when the user double-clicks on an item 

@param	Item	The item that was double clicked
```

<a id="sym-1148359"></a>

## SWorldHierarchyImpl::SupportsKeyboardFocus

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 184 · function

```
bool SWorldHierarchyImpl::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–187

```
186 Возвращает true
```

<a id="sym-1148360"></a>

## SWorldHierarchyImpl::OnKeyDown

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 197 · prototype

```
FReply SWorldHierarchyImpl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148282)

Комментарий исходника

```
Called after a key is pressed when this widget has focus

@param MyGeometry The Geometry of the widget receiving the event
@param  InKeyEvent  Key event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1148361"></a>

## SWorldHierarchyImpl::ConstructItemFor

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 201 · function

```
void SWorldHierarchyImpl::ConstructItemFor(const DataType & Data)
```

AST · строки 201–215

```
203 Объявляет — const TreeItemType Temporary(Data);
204 Объявляет — bool bPassesFilter = PassesFilter(Temporary);
206 Если (bPassesFilter)
208   Объявляет — WorldHierarchy::FWorldTreeItemRef NewItem = MakeShareable(new TreeItemType(Data));
209   Записывает в NewItem->WorldModel значение WorldModel
211   Вызывает PendingOperations.Emplace(WorldHierarchy::FPendingWorldTreeOperation::Added, NewItem)
212   Вызывает PendingTreeItemMap.Add(NewItem->GetID(), NewItem)
213   Вызывает RefreshView()
```

<a id="sym-1148362"></a>

## SWorldHierarchyImpl::Populate

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 218 · prototype

```
void SWorldHierarchyImpl::Populate()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148295)

Комментарий исходника

```
Applies incremental changes to the tree, or completely repopulates it
```

<a id="sym-1148363"></a>

## SWorldHierarchyImpl::EmptyTreeItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 221 · prototype

```
void SWorldHierarchyImpl::EmptyTreeItems()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148285)

Комментарий исходника

```
Empties all items within the tree
```

<a id="sym-1148364"></a>

## SWorldHierarchyImpl::RepopulateEntireTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 224 · prototype

```
void SWorldHierarchyImpl::RepopulateEntireTree()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148286)

Комментарий исходника

```
Fully rebuilds the tree, including folders
```

<a id="sym-1148365"></a>

## SWorldHierarchyImpl::AddItemToTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 227 · prototype

```
bool SWorldHierarchyImpl::AddItemToTree(WorldHierarchy::FWorldTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148296)

Комментарий исходника

```
Adds a new item to the tree if it passes the current filter
```

<a id="sym-1148366"></a>

## SWorldHierarchyImpl::RemoveItemFromTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 230 · prototype

```
void SWorldHierarchyImpl::RemoveItemFromTree(WorldHierarchy::FWorldTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148298)

Комментарий исходника

```
Removes a single item from the tree. This does not delete it
```

<a id="sym-1148367"></a>

## SWorldHierarchyImpl::OnItemMoved

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 233 · prototype

```
void SWorldHierarchyImpl::OnItemMoved(WorldHierarchy::FWorldTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148299)

Комментарий исходника

```
Handles moving an item to ensure that its parent now exists in the hierarchy regardless of filter, or potentially hides the previous parent
```

<a id="sym-1148368"></a>

## SWorldHierarchyImpl::AddUnfilteredItemToTree

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 236 · prototype

```
void SWorldHierarchyImpl::AddUnfilteredItemToTree(WorldHierarchy::FWorldTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148297)

Комментарий исходника

```
Adds a new item to the tree, ignoring the current filter
```

<a id="sym-1148369"></a>

## SWorldHierarchyImpl::OnChildRemovedFromParent

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 239 · prototype

```
void SWorldHierarchyImpl::OnChildRemovedFromParent(WorldHierarchy::FWorldTreeItemRef InParent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148301)

Комментарий исходника

```
Called when a child is removed from the parent. This can potentially filter the parent out of the current view
```

<a id="sym-1148370"></a>

## SWorldHierarchyImpl::EnsureParentForItem

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 242 · prototype

```
WorldHierarchy::FWorldTreeItemPtr SWorldHierarchyImpl::EnsureParentForItem(WorldHierarchy::FWorldTreeItemRef Item)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148302)

Комментарий исходника

```
Ensures that the item's parent exists and is placed in the hierarchy tree
```

<a id="sym-1148371"></a>

## SWorldHierarchyImpl::GetParentsExpansionState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 245 · prototype

```
TMap<WorldHierarchy::FWorldTreeItemID,bool> SWorldHierarchyImpl::GetParentsExpansionState() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148287)

Комментарий исходника

```
Gets the expansion state of all parent items. Call this before repopulating the tree
```

<a id="sym-1148372"></a>

## SWorldHierarchyImpl::SetParentsExpansionState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 248 · prototype

```
void SWorldHierarchyImpl::SetParentsExpansionState(const TMap<WorldHierarchy::FWorldTreeItemID,bool> & ExpansionInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148288)

Комментарий исходника

```
Sets the expansion state of all parent items based on the cached expansion info
```

<a id="sym-1148373"></a>

## SWorldHierarchyImpl::FullRefresh

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 251 · prototype

```
void SWorldHierarchyImpl::FullRefresh()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148292)

Комментарий исходника

```
Causes the tree to be fully rebuilt
```

<a id="sym-1148374"></a>

## SWorldHierarchyImpl::RebuildFoldersAndFullRefresh

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 254 · prototype

```
void SWorldHierarchyImpl::RebuildFoldersAndFullRefresh()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148293)

Комментарий исходника

```
Rebuilds the folder list for the hierarchy, and forces a full refresh
```

<a id="sym-1148375"></a>

## SWorldHierarchyImpl::ScrollItemIntoView

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 257 · prototype

```
void SWorldHierarchyImpl::ScrollItemIntoView(WorldHierarchy::FWorldTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148300)

Комментарий исходника

```
Scrolls the specified item into view
```

<a id="sym-1148376"></a>

## SWorldHierarchyImpl::OnBroadcastFolderCreate

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 260 · prototype

```
void SWorldHierarchyImpl::OnBroadcastFolderCreate(TSharedPtr<FLevelModel> LevelModel,FName NewPath)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148289)

Комментарий исходника

```
Called when a folder is created
```

<a id="sym-1148377"></a>

## SWorldHierarchyImpl::OnBroadcastFolderMove

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 263 · prototype

```
void SWorldHierarchyImpl::OnBroadcastFolderMove(TSharedPtr<FLevelModel> LevelModel,FName OldPath,FName NewPath)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148291)

Комментарий исходника

```
Called when a folder is moved
```

<a id="sym-1148378"></a>

## SWorldHierarchyImpl::OnBroadcastFolderDelete

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 266 · prototype

```
void SWorldHierarchyImpl::OnBroadcastFolderDelete(TSharedPtr<FLevelModel> LevelModel,FName Path)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148290)

Комментарий исходника

```
Called when a folder is deleted
```

<a id="sym-1148379"></a>

## SWorldHierarchyImpl::OnBroadcastLevelsUnloaded

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 269 · prototype

```
void SWorldHierarchyImpl::OnBroadcastLevelsUnloaded()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148283)

Комментарий исходника

```
Called when levels have been unloaded
```

<a id="sym-1148380"></a>

## SWorldHierarchyImpl::OnCreateFolderClicked

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 272 · prototype

```
FReply SWorldHierarchyImpl::OnCreateFolderClicked()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148311)

Комментарий исходника

```
Called when the Create Folder button has been clicked
```

<a id="sym-1148381"></a>

## SWorldHierarchyImpl::RequestSort

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 275 · prototype

```
void SWorldHierarchyImpl::RequestSort()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148294)

Комментарий исходника

```
Requests that items are sorted in the hierarchy view
```

<a id="sym-1148382"></a>

## SWorldHierarchyImpl::SortItems

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 278 · prototype

```
void SWorldHierarchyImpl::SortItems(TArray<WorldHierarchy::FWorldTreeItemPtr> & Items)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148304)

Комментарий исходника

```
Sorts the selected items
```

<a id="sym-1148383"></a>

## SWorldHierarchyImpl::MoveSelectionTo

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 281 · prototype

```
void SWorldHierarchyImpl::MoveSelectionTo(WorldHierarchy::FWorldTreeItemRef Item)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148268)

Комментарий исходника

```
Moves the selected items to the given item
```

<a id="sym-1148384"></a>

## SWorldHierarchyImpl::PassesFilter

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 284 · prototype

```
bool SWorldHierarchyImpl::PassesFilter(const WorldHierarchy::IWorldTreeItem & Item)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148263)

Комментарий исходника

```
Returns true if the item would pass the current filter
```

<a id="sym-1148385"></a>

## SWorldHierarchyImpl::GetEmptyLabelVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 287 · prototype

```
EVisibility SWorldHierarchyImpl::GetEmptyLabelVisibility() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148312)

Комментарий исходника

```
Gets the visibility of the empty label
```

<a id="sym-1148386"></a>

## SWorldHierarchyImpl::IsTreeItemExpanded

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 291 · prototype

```
bool SWorldHierarchyImpl::IsTreeItemExpanded(WorldHierarchy::FWorldTreeItemPtr Item) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148303)

Комментарий исходника

```
@returns Whether specified item should be expanded
```

<a id="sym-1148387"></a>

## SWorldHierarchyImpl::TransformLevelToString

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 294 · prototype

```
void SWorldHierarchyImpl::TransformLevelToString(const FLevelModel * Level,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148306)

Комментарий исходника

```
Appends the Level's name to the OutSearchStrings array if the Level is valid
```

<a id="sym-1148388"></a>

## SWorldHierarchyImpl::TransformItemToString

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 297 · prototype

```
void SWorldHierarchyImpl::TransformItemToString(const WorldHierarchy::IWorldTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148307)

Комментарий исходника

```
Appends the levels contained in Item to the OutSearchStrings array
```

<a id="sym-1148389"></a>

## SWorldHierarchyImpl::GetSearchBoxText

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 300 · prototype

```
FText SWorldHierarchyImpl::GetSearchBoxText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148309)

Комментарий исходника

```
@return Text entered in search box
```

<a id="sym-1148390"></a>

## SWorldHierarchyImpl::GetFilterStatusText

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 303 · prototype

```
FText SWorldHierarchyImpl::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148310)

Комментарий исходника

```
@return	Returns the filter status text
```

<a id="sym-1148391"></a>

## SWorldHierarchyImpl::SetFilterText

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 305 · prototype

```
void SWorldHierarchyImpl::SetFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148308)

<a id="sym-1148392"></a>

## SWorldHierarchyImpl::GetFilterStatusTextColor

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 308 · prototype

```
FSlateColor SWorldHierarchyImpl::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148316)

Комментарий исходника

```
@return Returns color for the filter status text message, based on success of search filter
```

<a id="sym-1148393"></a>

## SWorldHierarchyImpl::GetViewButtonContent

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 311 · prototype

```
TSharedRef<SWidget> SWorldHierarchyImpl::GetViewButtonContent()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148317)

Комментарий исходника

```
@return the content for the view button
```

<a id="sym-1148394"></a>

## SWorldHierarchyImpl::ToggleDisplayPaths_Executed

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 314 · function

```
void SWorldHierarchyImpl::ToggleDisplayPaths_Executed()
```

AST · строки 314–317

```
316 Вызывает WorldModel->SetDisplayPathsState(!WorldModel->GetDisplayPathsState())
```

<a id="sym-1148395"></a>

## SWorldHierarchyImpl::GetDisplayPathsState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 320 · prototype

```
bool SWorldHierarchyImpl::GetDisplayPathsState() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148318)

Комментарий исходника

```
Gets the state of the 'display paths' enabled/disabled
```

<a id="sym-1148396"></a>

## SWorldHierarchyImpl::ToggleDisplayActorsCount_Executed

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 323 · prototype

```
void SWorldHierarchyImpl::ToggleDisplayActorsCount_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148319)

Комментарий исходника

```
Toggles state of 'display actors count'
```

<a id="sym-1148397"></a>

## SWorldHierarchyImpl::GetDisplayActorsCountState

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 326 · prototype

```
bool SWorldHierarchyImpl::GetDisplayActorsCountState() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148320)

Комментарий исходника

```
Gets the state of the 'display actors count' enabled/disabled
```

<a id="sym-1148398"></a>

## SWorldHierarchyImpl::OnWorldSaved

Source/Editor/WorldBrowser/Private/SWorldHierarchyImpl.h, строка 329 · prototype

```
void SWorldHierarchyImpl::OnWorldSaved(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148255)

Комментарий исходника

```
Callback for when the world is saved
```

<a id="sym-1148399"></a>

## SWorldHierarchyItem::Construct

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 35 · function

```
void SWorldHierarchyItem::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView)
```

AST · строки 35–53

```
37 Записывает в WorldModel значение InArgs._InWorldModel
38 Записывает в WorldTreeItem значение InArgs._InItemModel
39 Записывает в Hierarchy значение InArgs._InHierarchy
40 Записывает в IsItemExpanded значение InArgs._IsItemExpanded
41 Записывает в HighlightText значение InArgs._HighlightText
42 Записывает в bFoldersOnlyMode значение InArgs._FoldersOnlyMode
44 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments();
46 Если (!bFoldersOnlyMode)
49   Вызывает Args.OnDragDetected(this, &SWorldHierarchyItem::OnItemDragDetected)
52 Вызывает SMultiColumnTableRow<WorldHierarchy::FWorldTreeItemPtr>::Construct(Args, OwnerTableView)
```

<a id="sym-1148400"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 56 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SWorldHierarchyItem::GenerateWidgetForColumn(const FName & ColumnID)
```

AST · строки 56–287

```
58 Объявляет — using namespace UE::WorldHierarchy;
59 Объявляет — TSharedPtr< SWidget > TableRowContent = SNullWidget::NullWidget;
61 Если (ColumnID == HierarchyColumns::ColumnID_LevelLabel)
63   Объявляет — TSharedPtr<SWidget> TextWidget;
65   Если (!bFoldersOnlyMode && WorldTreeItem->GetAsFolderTreeItem() != nullptr)
68     Объявляет — TSharedRef<SInlineEditableTextBlock> InlineText = SNew(SInlineEditableTextBlock) .Font(this, &SWorldHierarchyItem::GetDisplayNameFont) .Text(this, &SWorldHierarchyItem::GetDisplayNameText) .ColorAndOpacity(this, &SWorldHierarchyItem::GetDisplayNameColorAndOpacity) .HighlightText(HighlightText) .ToolTipText(this, &SWorldHierarchyItem::GetDisplayNameTooltip) .OnTextCommitted(this, &SWorldHierarchyItem::OnLabelCommitted) .OnVerifyTextChanged(this, &SWorldHierarchyItem::OnVerifyItemLabelChanged) ;
78     Записывает в TextWidget значение StaticCastSharedRef<SWidget>(InlineText)
80     Вызывает WorldTreeItem->RenameRequestEvent.BindSP(InlineText, &SInlineEditableTextBlock::EnterEditingMode)
82   Иначе
84     Записывает в TextWidget значение SNew(STextBlock) .Font(this, &SWorldHierarchyItem::GetDisplayNameFont) .Text(this, &SWorldHierarchyItem::GetDisplayNameText) .ColorAndOpacity(this, &SWorldHierarchyItem::GetDisplayNameColorAndOpacity) .HighlightText(HighlightText) .ToolTipText(this, &SWorldHierarchyItem::GetDisplayNameTooltip)
93   Записывает в TableRowContent значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(WorldTreeItem->GetHierarchyItemBrushWidth()) [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetLevelIconBrush) .ColorAndOpacity(FStyleColors::AccentFolder) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) [ TextWidget.ToSharedRef() ]
124 Иначе
124   Если (!bFoldersOnlyMode)
128     Если (ColumnID == HierarchyColumns::ColumnID_LightingScenario)
130       Записывает в TableRowContent значение SAssignNew(LightingScenarioButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SWorldHierarchyItem::IsLightingScenarioEnabled) .OnClicked(this, &SWorldHierarchyItem::OnToggleLightingScenario) .ToolTipText(this, &SWorldHierarchyItem::GetLightingScenarioToolTip) .Visibility(this, &SWorldHierarchyItem::GetLightingScenarioVisibility) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor_Lambda([this]() { return IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle(); }) .Content() [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetLightingScenarioBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
149     Иначе
149       Если (ColumnID == HierarchyColumns::ColumnID_Lock)
151         Записывает в TableRowContent значение SAssignNew(LockButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SWorldHierarchyItem::IsLockEnabled) .OnClicked(this, &SWorldHierarchyItem::OnToggleLock) .ToolTipText(this, &SWorldHierarchyItem::GetLevelLockToolTip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor_Lambda([this]() { return IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle(); }) .Content() [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetLevelLockBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
169       Иначе
169         Если (ColumnID == HierarchyColumns::ColumnID_EditorVisibility)
171           Записывает в TableRowContent значение SAssignNew(EditorVisibilityButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SWorldHierarchyItem::IsEditorVisibilityEnabled) .OnClicked(this, &SWorldHierarchyItem::OnToggleEditorVisibility) .ToolTipText(this, &SWorldHierarchyItem::GetEditorVisibilityToolTip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor_Lambda([this]() { return IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle(); }) .Content() [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetLevelVisibilityBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
189         Иначе
189           Если (ColumnID == HierarchyColumns::ColumnID_GameVisibility)
191             Записывает в TableRowContent значение SAssignNew(GameVisibilityButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SWorldHierarchyItem::IsGameVisibilityEnabled) .OnClicked(this, &SWorldHierarchyItem::OnToggleGameVisibility) .ToolTipText(this, &SWorldHierarchyItem::GetGameVisibilityToolTip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor_Lambda([this]() { return IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle(); }) .Content() [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetGameVisibilityBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
209           Иначе
209             Если (ColumnID == HierarchyColumns::ColumnID_Color)
211               Записывает в TableRowContent значение SAssignNew(ColorButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(true) .OnClicked(this, &SWorldHierarchyItem::OnChangeColor) .ToolTipText(LOCTEXT("LevelColorButtonToolTip", "Change Level Color")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SWorldHierarchyItem::GetColorButtonVisibility) .Content() [ SNew(SImage) .ColorAndOpacity(this, &SWorldHierarchyItem::GetDrawColor) .Image(FAppStyle::Get().GetBrush("Level.ColorIcon")) ]
229             Иначе
229               Если (ColumnID == HierarchyColumns::ColumnID_Kismet)
231                 Записывает в TableRowContent значение SAssignNew(KismetButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SWorldHierarchyItem::IsKismetEnabled) .OnClicked(this, &SWorldHierarchyItem::OnOpenKismet) .ToolTipText(this, &SWorldHierarchyItem::GetKismetToolTip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor_Lambda([this]() { return IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle(); }) .Content() [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetLevelKismetBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
249               Иначе
249                 Если (ColumnID == HierarchyColumns::ColumnID_SCCStatus)
251                   Записывает в TableRowContent значение SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetSCCStateImage) .ToolTipText(this, &SWorldHierarchyItem::GetSCCStateTooltip) ]
264                 Иначе
264                   Если (ColumnID == HierarchyColumns::ColumnID_Save)
266                     Записывает в TableRowContent значение SAssignNew(SaveButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(this, &SWorldHierarchyItem::IsSaveEnabled) .OnClicked(this, &SWorldHierarchyItem::OnSave) .ToolTipText(this, &SWorldHierarchyItem::GetSaveToolTip) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor_Lambda([this]() { return IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle(); }) .Content() [ SNew(SImage) .Image(this, &SWorldHierarchyItem::GetLevelSaveBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
286 Возвращает TableRowContent.ToSharedRef()
```

<a id="sym-1148401"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0102

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 140 · function

```
SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0102()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Возвращает IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle()
```

<a id="sym-1148402"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0202

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 160 · function

```
SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0202()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [this]
160 Возвращает IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle()
```

<a id="sym-1148403"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0302

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 180 · function

```
SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0302()
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [this]
180 Возвращает IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle()
```

<a id="sym-1148404"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0402

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 200 · function

```
SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0402()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Возвращает IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle()
```

<a id="sym-1148405"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0502

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 240 · function

```
SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0502()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [this]
240 Возвращает IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle()
```

<a id="sym-1148406"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0602

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 275 · function

```
SWorldHierarchyItem::GenerateWidgetForColumn::__anonb1b3c43a0602()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [this]
275 Возвращает IsSelected() ? FSlateColor::UseForeground() : FSlateColor::UseStyle()
```

<a id="sym-1148407"></a>

## SWorldHierarchyItem::GetDisplayNameText

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 290 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SWorldHierarchyItem::GetDisplayNameText() const
```

AST · строки 290–299

```
292 Объявляет — FFormatNamedArguments Args;
293 Вызывает Args.Add(TEXT("DisplayText"), FText::FromString(WorldTreeItem->GetDisplayString()))
294 Вызывает Args.Add(TEXT("DirtyFlag"), WorldTreeItem->IsDirty() ? FText::FromString(" *") : FText::GetEmpty())
295 Вызывает Args.Add(TEXT("Transient"), (WorldTreeItem->IsTransient() ? LOCTEXT("WorldItem_Transient", " (Transient)") : FText::GetEmpty()))
296 Вызывает Args.Add(TEXT("ReadOnly"), (WorldTreeItem->IsReadOnly() ? LOCTEXT("WorldItem_ReadOnly", " (Read-Only)") : FText::GetEmpty()))
298 Возвращает FText::Format(LOCTEXT("WorldItem", "{DisplayText}{DirtyFlag}{Transient}{ReadOnly}"), Args)
```

<a id="sym-1148408"></a>

## SWorldHierarchyItem::OnLabelCommitted

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 301 · function

```
void SWorldHierarchyItem::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 301–323

```
303 Объявляет — WorldHierarchy::FFolderTreeItem* Folder = WorldTreeItem.IsValid() ? WorldTreeItem->GetAsFolderTreeItem() : nullptr;
305 Если (Folder != nullptr && !InLabel.ToString().Equals(Folder->GetLeafName().ToString(), ESearchCase::CaseSensitive))
308   Объявляет — FName OldPath = Folder->GetFullPath();
309   Объявляет — FName NewPath = WorldHierarchy::GetParentPath(OldPath);
310   Если (NewPath.IsNone())
312     Записывает в NewPath значение FName(*InLabel.ToString())
314   Иначе
316     Записывает в NewPath значение FName(*(NewPath.ToString() / InLabel.ToString()))
319   Вызывает FLevelFolders::Get().RenameFolder(Folder->GetRootItem().ToSharedRef(), OldPath, NewPath)
```

<a id="sym-1148409"></a>

## SWorldHierarchyItem::OnVerifyItemLabelChanged

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 325 · function

```
bool SWorldHierarchyItem::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 325–380

```
327 Объявляет — WorldHierarchy::FFolderTreeItem* Folder = WorldTreeItem.IsValid() ? WorldTreeItem->GetAsFolderTreeItem() : nullptr;
329 Если (Folder == nullptr)
331   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_TreeItemDeleted", "Folder no longer exists")
332   Возвращает false
335 Объявляет — FText TrimmedLabel = FText::TrimPrecedingAndTrailing(InLabel);
337 Если (TrimmedLabel.IsEmpty())
339   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_LeftBlank", "Folder names cannot be left blank")
340   Возвращает false
343 Объявляет — FString LabelString = TrimmedLabel.ToString();
344 Если (LabelString.Len() >= NAME_SIZE)
346   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFailed_TooLong", "Names must be less than {0} characters long"), NAME_SIZE)
347   Возвращает false
350 Если (Folder->GetLeafName().ToString() == LabelString)
352   Возвращает true
355 Объявляет — int32 Dummy = 0;
356 Если (LabelString.FindChar('/', Dummy) || LabelString.FindChar('\\', Dummy))
358   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_InvalidChar", "Folder names cannot contain / or \\")
359   Возвращает false
363 Объявляет — FName NewPath = WorldHierarchy::GetParentPath(Folder->GetFullPath());
364 Если (NewPath.IsNone())
366   Записывает в NewPath значение FName(*LabelString)
368 Иначе
370   Записывает в NewPath значение FName(*(NewPath.ToString() / LabelString))
373 Если (FLevelFolders::Get().GetFolderProperties(Folder->GetRootItem().ToSharedRef(), NewPath))
375   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_AlreadyExists", "A folder with this name already exists at this level")
376   Возвращает false
379 Возвращает true
```

<a id="sym-1148410"></a>

## SWorldHierarchyItem::GetDisplayNameTooltip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 382 · function

```
FText SWorldHierarchyItem::GetDisplayNameTooltip() const
```

Возвращает результат WorldTreeItem->GetToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает WorldTreeItem->GetToolTipText()
```

<a id="sym-1148411"></a>

## SWorldHierarchyItem::IsSaveEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 387 · function

```
bool SWorldHierarchyItem::IsSaveEnabled() const
```

Возвращает результат WorldTreeItem->CanSave без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает WorldTreeItem->CanSave()
```

<a id="sym-1148412"></a>

## SWorldHierarchyItem::IsLightingScenarioEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 392 · function

```
bool SWorldHierarchyItem::IsLightingScenarioEnabled() const
```

Возвращает результат WorldTreeItem->HasLightingControls без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает WorldTreeItem->HasLightingControls()
```

<a id="sym-1148413"></a>

## SWorldHierarchyItem::IsLockEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 397 · function

```
bool SWorldHierarchyItem::IsLockEnabled() const
```

Возвращает результат WorldTreeItem->HasLockControls без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает WorldTreeItem->HasLockControls()
```

<a id="sym-1148414"></a>

## SWorldHierarchyItem::IsEditorVisibilityEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 402 · function

```
bool SWorldHierarchyItem::IsEditorVisibilityEnabled() const
```

Возвращает результат WorldTreeItem->HasEditorVisibilityControls без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает WorldTreeItem->HasEditorVisibilityControls()
```

<a id="sym-1148415"></a>

## SWorldHierarchyItem::IsGameVisibilityEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 407 · function

```
bool SWorldHierarchyItem::IsGameVisibilityEnabled() const
```

Возвращает результат WorldTreeItem->HasGameVisibilityControls без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает WorldTreeItem->HasGameVisibilityControls()
```

<a id="sym-1148416"></a>

## SWorldHierarchyItem::IsKismetEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 412 · function

```
bool SWorldHierarchyItem::IsKismetEnabled() const
```

Возвращает результат WorldTreeItem->HasKismet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает WorldTreeItem->HasKismet()
```

<a id="sym-1148417"></a>

## SWorldHierarchyItem::GetDrawColor

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 417 · function

```
FSlateColor SWorldHierarchyItem::GetDrawColor() const
```

Возвращает результат WorldTreeItem->GetDrawColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает WorldTreeItem->GetDrawColor()
```

<a id="sym-1148418"></a>

## SWorldHierarchyItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 422 · function

```
FReply SWorldHierarchyItem::OnToggleEditorVisibility()
```

AST · строки 422–440

```
424 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Alt))
426   Если (WorldTreeItem->IsVisibleInEditor())
428     Вызывает WorldTreeItem->OnShowInEditorAllButSelected()
430   Иначе
432     Вызывает WorldTreeItem->OnShowInEditorOnlySelected()
435 Иначе
437   Вызывает WorldTreeItem->OnToggleEditorVisibility()
439 Возвращает FReply::Handled()
```

<a id="sym-1148419"></a>

## SWorldHierarchyItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 442 · function

```
FReply SWorldHierarchyItem::OnToggleGameVisibility()
```

AST · строки 442–460

```
444 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Alt))
446   Если (WorldTreeItem->IsVisibleInEditor())
448     Вызывает WorldTreeItem->OnShowInGameAllButSelected()
450   Иначе
452     Вызывает WorldTreeItem->OnShowInGameOnlySelected()
455 Иначе
457   Вызывает WorldTreeItem->OnToggleGameVisibility()
459 Возвращает FReply::Handled()
```

<a id="sym-1148420"></a>

## SWorldHierarchyItem::OnToggleLightingScenario

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 462 · function

```
FReply SWorldHierarchyItem::OnToggleLightingScenario()
```

AST · строки 462–466

```
464 Вызывает WorldTreeItem->OnToggleLightingScenario()
465 Возвращает FReply::Handled()
```

<a id="sym-1148421"></a>

## SWorldHierarchyItem::OnToggleLock

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 468 · function

```
FReply SWorldHierarchyItem::OnToggleLock()
```

AST · строки 468–487

```
470 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Alt))
472   Если (WorldTreeItem->IsLocked())
474     Вызывает WorldTreeItem->OnLockAllButSelected()
476   Иначе
478     Вызывает WorldTreeItem->OnLockOnlySelected()
481 Иначе
483   Вызывает WorldTreeItem->OnToggleLock()
486 Возвращает FReply::Handled()
```

<a id="sym-1148422"></a>

## SWorldHierarchyItem::OnSave

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 489 · function

```
FReply SWorldHierarchyItem::OnSave()
```

AST · строки 489–493

```
491 Вызывает WorldTreeItem->OnSave()
492 Возвращает FReply::Handled()
```

<a id="sym-1148423"></a>

## SWorldHierarchyItem::OnOpenKismet

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 495 · function

```
FReply SWorldHierarchyItem::OnOpenKismet()
```

AST · строки 495–499

```
497 Вызывает WorldTreeItem->OnOpenKismet()
498 Возвращает FReply::Handled()
```

<a id="sym-1148424"></a>

## SWorldHierarchyItem::OnSetColorFromColorPicker

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 501 · function

```
void SWorldHierarchyItem::OnSetColorFromColorPicker(FLinearColor NewColor)
```

Передаёт управление WorldTreeItem->SetDrawColor с аргументами NewColor. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает WorldTreeItem->SetDrawColor(NewColor)
```

<a id="sym-1148425"></a>

## SWorldHierarchyItem::OnColorPickerCancelled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 506 · function

```
void SWorldHierarchyItem::OnColorPickerCancelled(FLinearColor OriginalColor)
```

Передаёт управление WorldTreeItem->SetDrawColor с аргументами OriginalColor. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает WorldTreeItem->SetDrawColor(OriginalColor)
```

<a id="sym-1148426"></a>

## SWorldHierarchyItem::OnColorPickerInteractiveBegin

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 511 · function

```
void SWorldHierarchyItem::OnColorPickerInteractiveBegin()
```

AST · строки 511–514

```
513 Вызывает GEditor->BeginTransaction(LOCTEXT("EditLevelDragColor", "Edit Level Draw Color"))
```

<a id="sym-1148427"></a>

## SWorldHierarchyItem::OnColorPickerInteractiveEnd

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 516 · function

```
void SWorldHierarchyItem::OnColorPickerInteractiveEnd()
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает GEditor->EndTransaction()
```

<a id="sym-1148428"></a>

## SWorldHierarchyItem::OnChangeColor

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 521 · function

```
FReply SWorldHierarchyItem::OnChangeColor()
```

AST · строки 521–540

```
523 Если (WorldTreeItem->HasColorButtonControls())
525   Объявляет — FColorPickerArgs PickerArgs;
526   Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
527   Записывает в PickerArgs.InitialColor значение WorldTreeItem->GetDrawColor()
528   Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
529   Записывает в PickerArgs.bOnlyRefreshOnOk значение false
530   Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SWorldHierarchyItem::OnSetColorFromColorPicker)
531   Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SWorldHierarchyItem::OnColorPickerCancelled)
532   Записывает в PickerArgs.OnInteractivePickBegin значение FSimpleDelegate::CreateSP(this, &SWorldHierarchyItem::OnColorPickerInteractiveBegin)
533   Записывает в PickerArgs.OnInteractivePickEnd значение FSimpleDelegate::CreateSP(this, &SWorldHierarchyItem::OnColorPickerInteractiveEnd)
534   Записывает в PickerArgs.ParentWidget значение AsShared()
536   Вызывает OpenColorPicker(PickerArgs)
539 Возвращает FReply::Handled()
```

<a id="sym-1148429"></a>

## SWorldHierarchyItem::GetLightingScenarioVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 542 · function

```
EVisibility SWorldHierarchyItem::GetLightingScenarioVisibility() const
```

AST · строки 542–550

```
544 Объявляет — EVisibility Result = EVisibility::Hidden;
545 Если (WorldTreeItem->HasLightingControls() && WorldTreeItem->GetModel().Num() > 0)
547   Записывает в Result значение EVisibility::Visible
549 Возвращает Result
```

<a id="sym-1148430"></a>

## SWorldHierarchyItem::GetColorButtonVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 552 · function

```
EVisibility SWorldHierarchyItem::GetColorButtonVisibility() const
```

AST · строки 552–560

```
554 Объявляет — EVisibility Result = EVisibility::Hidden;
555 Если (WorldTreeItem->HasColorButtonControls())
557   Записывает в Result значение EVisibility::Visible
559 Возвращает Result
```

<a id="sym-1148431"></a>

## SWorldHierarchyItem::GetEditorVisibilityToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 562 · function

```
FText SWorldHierarchyItem::GetEditorVisibilityToolTip() const
```

Возвращает результат WorldTreeItem->GetEditorVisibilityToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает WorldTreeItem->GetEditorVisibilityToolTipText()
```

<a id="sym-1148432"></a>

## SWorldHierarchyItem::GetGameVisibilityToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 567 · function

```
FText SWorldHierarchyItem::GetGameVisibilityToolTip() const
```

Возвращает результат WorldTreeItem->GetGameVisibilityToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает WorldTreeItem->GetGameVisibilityToolTipText()
```

<a id="sym-1148433"></a>

## SWorldHierarchyItem::GetSaveToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 572 · function

```
FText SWorldHierarchyItem::GetSaveToolTip() const
```

Возвращает результат WorldTreeItem->GetSaveToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает WorldTreeItem->GetSaveToolTipText()
```

<a id="sym-1148434"></a>

## SWorldHierarchyItem::GetKismetToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 577 · function

```
FText SWorldHierarchyItem::GetKismetToolTip() const
```

AST · строки 577–585

```
579 Объявляет — FText KismetToolTip;
580 Если (WorldTreeItem->HasKismet())
582   Записывает в KismetToolTip значение LOCTEXT("KismetButtonToolTip", "Open Level Blueprint")
584 Возвращает KismetToolTip
```

<a id="sym-1148435"></a>

## SWorldHierarchyItem::OnMouseButtonDown

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 587 · function

```
FReply SWorldHierarchyItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 587–604

```
589 Если (Event.GetEffectingButton() == EKeys::LeftMouseButton)
591   Объявляет — FReply Reply = SMultiColumnTableRow<WorldHierarchy::FWorldTreeItemPtr>::OnMouseButtonDown(MyGeometry, Event);
593   Если (!bFoldersOnlyMode)
596     Возвращает Reply.DetectDrag( SharedThis(this), EKeys::LeftMouseButton )
599   Вызывает Reply.PreventThrottling()
600   Возвращает Reply
603 Возвращает FReply::Handled()
```

<a id="sym-1148436"></a>

## SWorldHierarchyItem::OnItemDragDetected

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 606 · function

```
FReply SWorldHierarchyItem::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 606–623

```
608 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
610   Объявляет — TSharedPtr<SWorldHierarchyImpl> HierarchyImpl = Hierarchy.Pin();
612   Если (HierarchyImpl.IsValid())
614     Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = WorldHierarchy::CreateDragDropOperation(HierarchyImpl->GetSelectedTreeItems());
615     Если (DragDropOp.IsValid())
617       Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
622 Возвращает FReply::Unhandled()
```

<a id="sym-1148437"></a>

## SWorldHierarchyItem::OnDrop

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 625 · function

```
FReply SWorldHierarchyItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 625–639

```
627 Объявляет — WorldHierarchy::FValidationInfo ValidationInfo = WorldTreeItem->ValidateDrop(DragDropEvent);
629 Если (Hierarchy.Pin().IsValid())
631   Если (ValidationInfo.bValid)
633     Вызывает WorldTreeItem->OnDrop(DragDropEvent, Hierarchy.Pin().ToSharedRef())
635   Возвращает FReply::Handled()
638 Возвращает FReply::Unhandled()
```

<a id="sym-1148438"></a>

## SWorldHierarchyItem::OnDragEnter

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 641 · function

```
void SWorldHierarchyItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 641–662

```
643 Объявляет — WorldHierarchy::FValidationInfo ValidationInfo = WorldTreeItem->ValidateDrop(DragDropEvent);
645 Объявляет — FName IconName = ValidationInfo.bValid ? TEXT("Graph.ConnectorFeedback.OK") : TEXT("Graph.ConnectorFeedback.Error");
646 Объявляет — const FSlateBrush* Icon = FAppStyle::Get().GetBrush(IconName);
648 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
649 Если (Operation.IsValid())
651   Если (Operation->IsOfType<WorldHierarchy::FWorldBrowserDragDropOp>())
653     Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<WorldHierarchy::FWorldBrowserDragDropOp>();
654     Вызывает HierarchyOp->SetToolTip(ValidationInfo.ValidationText, Icon)
656   Иначе
656     Если (Operation->IsOfType<FAssetDragDropOp>() && !ValidationInfo.ValidationText.IsEmpty())
658       Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
659       Вызывает AssetOp->SetToolTip(ValidationInfo.ValidationText, Icon)
```

<a id="sym-1148439"></a>

## SWorldHierarchyItem::OnDragLeave

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 664 · function

```
void SWorldHierarchyItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 664–680

```
666 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
667 Если (Operation.IsValid())
669   Если (Operation->IsOfType<WorldHierarchy::FWorldBrowserDragDropOp>())
671     Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<WorldHierarchy::FWorldBrowserDragDropOp>();
672     Вызывает HierarchyOp->ResetToDefaultToolTip()
674   Иначе
674     Если (Operation->IsOfType<FAssetDragDropOp>())
676       Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
677       Вызывает AssetOp->ResetToDefaultToolTip()
```

<a id="sym-1148440"></a>

## SWorldHierarchyItem::GetDisplayNameFont

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 682 · function

```
FSlateFontInfo SWorldHierarchyItem::GetDisplayNameFont() const
```

AST · строки 682–692

```
684 Если (WorldTreeItem->IsCurrent())
686   Возвращает FAppStyle::Get().GetFontStyle("WorldBrowser.LabelFontBold")
688 Иначе
690   Возвращает FAppStyle::Get().GetFontStyle("WorldBrowser.LabelFont")
```

<a id="sym-1148441"></a>

## SWorldHierarchyItem::GetDisplayNameColorAndOpacity

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 694 · function

```
FSlateColor SWorldHierarchyItem::GetDisplayNameColorAndOpacity() const
```

AST · строки 694–720

```
697 Если (!WorldTreeItem->HasValidPackage())
699   Возвращает FLinearColor(1.0f, 0.0f, 0.0f)
704 Если (WorldTreeItem->Flags.bFilteredOut)
706   Возвращает FLinearColor(0.30f, 0.30f, 0.30f)
709 Если (!WorldTreeItem->IsLoaded())
711   Возвращает FSlateColor::UseSubduedForeground()
714 Если (WorldTreeItem->IsCurrent())
716   Возвращает WorldTreeItem->GetLevelSelectionFlag() ? FSlateColor::UseForeground() : FLinearColor(0.12f, 0.56f, 1.0f)
719 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1148442"></a>

## SWorldHierarchyItem::GetLevelIconBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 722 · function

```
const FSlateBrush * SWorldHierarchyItem::GetLevelIconBrush() const
```

Возвращает результат WorldTreeItem->GetHierarchyItemBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает WorldTreeItem->GetHierarchyItemBrush()
```

<a id="sym-1148443"></a>

## SWorldHierarchyItem::GetLevelVisibilityBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 727 · function

```
const FSlateBrush * SWorldHierarchyItem::GetLevelVisibilityBrush() const
```

AST · строки 727–748

```
729 Если (WorldTreeItem->HasEditorVisibilityControls())
731   Если (WorldTreeItem->IsVisibleInEditor())
733     Возвращает EditorVisibilityButton->IsHovered() ? FAppStyle::Get().GetBrush( "Level.VisibleHighlightIcon16x" ) : FAppStyle::Get().GetBrush( "Level.VisibleIcon16x" )
737   Иначе
739     Возвращает EditorVisibilityButton->IsHovered() ? FAppStyle::Get().GetBrush( "Level.NotVisibleHighlightIcon16x" ) : FAppStyle::Get().GetBrush( "Level.NotVisibleIcon16x" )
744 Иначе
746   Возвращает FAppStyle::Get().GetBrush( "Level.EmptyIcon16x" )
```

<a id="sym-1148444"></a>

## SWorldHierarchyItem::GetGameVisibilityBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 750 · function

```
const FSlateBrush * SWorldHierarchyItem::GetGameVisibilityBrush() const
```

AST · строки 750–755

```
752 Возвращает WorldTreeItem->IsVisibleInGame() ? WorldBrowser::FWorldBrowserStyle::Get().GetBrush( "WorldBrowser.VisibleInGame" ) : WorldBrowser::FWorldBrowserStyle::Get().GetBrush( "WorldBrowser.HiddenInGame" )
```

<a id="sym-1148445"></a>

## SWorldHierarchyItem::GetLightingScenarioBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 757 · function

```
const FSlateBrush * SWorldHierarchyItem::GetLightingScenarioBrush() const
```

AST · строки 757–767

```
759 Если (WorldTreeItem->IsLightingScenario())
761   Возвращает FAppStyle::Get().GetBrush( "Level.LightingScenarioIconSolid16x" )
763 Иначе
765   Возвращает FAppStyle::Get().GetBrush( "Level.LightingScenarioNotIconSolid16x" )
```

<a id="sym-1148446"></a>

## SWorldHierarchyItem::GetLightingScenarioToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 769 · function

```
FText SWorldHierarchyItem::GetLightingScenarioToolTip() const
```

Возвращает результат LOCTEXT с аргументами "LightingScenarioButtonToolTip", "Toggle Lighting Scenario". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает LOCTEXT("LightingScenarioButtonToolTip", "Toggle Lighting Scenario")
```

<a id="sym-1148447"></a>

## SWorldHierarchyItem::GetLevelLockBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 774 · function

```
const FSlateBrush * SWorldHierarchyItem::GetLevelLockBrush() const
```

AST · строки 774–792

```
776 Если (!WorldTreeItem->HasLockControls())
779   Возвращает FStyleDefaults::GetNoBrush()
781 Иначе
783   Если (WorldTreeItem->IsLocked())
785     Возвращает FAppStyle::Get().GetBrush("Icons.Lock")
787   Иначе
789     Возвращает FAppStyle::Get().GetBrush("Icons.Unlock")
```

<a id="sym-1148448"></a>

## SWorldHierarchyItem::GetLevelLockToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 794 · function

```
FText SWorldHierarchyItem::GetLevelLockToolTip() const
```

Возвращает результат WorldTreeItem->GetLockToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает WorldTreeItem->GetLockToolTipText()
```

<a id="sym-1148449"></a>

## SWorldHierarchyItem::GetSCCStateTooltip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 799 · function

```
FText SWorldHierarchyItem::GetSCCStateTooltip() const
```

AST · строки 799–812

```
801 Объявляет — FString PackageName = WorldTreeItem->GetPackageFileName();
802 Если (!PackageName.IsEmpty())
804   Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(PackageName, EStateCacheUsage::Use);
805   Если (SourceControlState.IsValid())
807     Возвращает SourceControlState->GetDisplayTooltip()
811 Возвращает FText::GetEmpty()
```

<a id="sym-1148450"></a>

## SWorldHierarchyItem::GetSCCStateImage

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 814 · function

```
const FSlateBrush * SWorldHierarchyItem::GetSCCStateImage() const
```

AST · строки 814–827

```
816 Объявляет — FString PackageName = WorldTreeItem->GetPackageFileName();
817 Если (!PackageName.IsEmpty())
819   Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(PackageName, EStateCacheUsage::Use);
820   Если (SourceControlState.IsValid())
822     Возвращает SourceControlState->GetIcon().GetIcon()
826 Возвращает NULL
```

<a id="sym-1148451"></a>

## SWorldHierarchyItem::GetLevelSaveBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 829 · function

```
const FSlateBrush * SWorldHierarchyItem::GetLevelSaveBrush() const
```

AST · строки 829–839

```
831 Если (WorldTreeItem->IsDirty())
833   Возвращает FAppStyle::Get().GetBrush("Icons.SaveModified")
835 Иначе
837   Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1148452"></a>

## SWorldHierarchyItem::GetLevelKismetBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.cpp, строка 841 · function

```
const FSlateBrush * SWorldHierarchyItem::GetLevelKismetBrush() const
```

AST · строки 841–858

```
843 Если (WorldTreeItem->IsLoaded())
845   Если (WorldTreeItem->HasKismet())
847     Возвращает FAppStyle::Get().GetBrush("Icons.Blueprints")
849   Иначе
851     Возвращает FStyleDefaults::GetNoBrush()
854 Иначе
856   Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1148453"></a>

## SWorldHierarchyItem::DECLARE_DELEGATE_TwoParams

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 28 · prototype

```
SWorldHierarchyItem::DECLARE_DELEGATE_TwoParams(FOnNameChanged,const WorldHierarchy::FWorldTreeItemPtr &,const FVector2D &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNameChanged,const WorldHierarchy::FWorldTreeItemPtr &,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1148454"></a>

## SWorldHierarchyItem::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 30 · function

```
SWorldHierarchyItem::SLATE_BEGIN_ARGS(SWorldHierarchyItem)
```

AST · строки 30–33

```
31 Инициализирует — : _IsItemExpanded( false ) , _FoldersOnlyMode( false )
33 Пустое тело функции.
```

<a id="sym-1148455"></a>

## SWorldHierarchyItem::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 35 · prototype

```
SWorldHierarchyItem::SLATE_ARGUMENT(TSharedPtr<FLevelCollectionModel>,InWorldModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Data for the world
```

<a id="sym-1148456"></a>

## SWorldHierarchyItem::GenerateWidgetForColumn

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 57 · prototype

```
TSharedRef<SWidget> SWorldHierarchyItem::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1148457"></a>

## SWorldHierarchyItem::OnItemDragDetected

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 59 · prototype

```
FReply SWorldHierarchyItem::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148436)

<a id="sym-1148458"></a>

## SWorldHierarchyItem::OnDrop

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 60 · prototype

```
FReply SWorldHierarchyItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148437)

<a id="sym-1148459"></a>

## SWorldHierarchyItem::OnDragEnter

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 61 · prototype

```
void SWorldHierarchyItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148438)

<a id="sym-1148460"></a>

## SWorldHierarchyItem::OnDragOver

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 62 · function

```
FReply SWorldHierarchyItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FReply::Handled()
```

<a id="sym-1148461"></a>

## SWorldHierarchyItem::OnDragLeave

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 63 · prototype

```
void SWorldHierarchyItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148439)

<a id="sym-1148462"></a>

## SWorldHierarchyItem::OnMouseButtonDown

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 66 · prototype

```
FReply SWorldHierarchyItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148435)

<a id="sym-1148463"></a>

## SWorldHierarchyItem::IsSaveEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 70 · prototype

```
bool SWorldHierarchyItem::IsSaveEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148411)

Комментарий исходника

```
Operations buttons enabled/disabled state
```

<a id="sym-1148464"></a>

## SWorldHierarchyItem::IsLightingScenarioEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 71 · prototype

```
bool SWorldHierarchyItem::IsLightingScenarioEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148412)

<a id="sym-1148465"></a>

## SWorldHierarchyItem::IsLockEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 72 · prototype

```
bool SWorldHierarchyItem::IsLockEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148413)

<a id="sym-1148466"></a>

## SWorldHierarchyItem::IsEditorVisibilityEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 73 · prototype

```
bool SWorldHierarchyItem::IsEditorVisibilityEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148414)

<a id="sym-1148467"></a>

## SWorldHierarchyItem::IsGameVisibilityEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 74 · prototype

```
bool SWorldHierarchyItem::IsGameVisibilityEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148415)

<a id="sym-1148468"></a>

## SWorldHierarchyItem::IsKismetEnabled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 75 · prototype

```
bool SWorldHierarchyItem::IsKismetEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148416)

<a id="sym-1148469"></a>

## SWorldHierarchyItem::GetDrawColor

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 78 · prototype

```
FSlateColor SWorldHierarchyItem::GetDrawColor() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148417)

Комментарий исходника

```
Get DrawColor for the level
```

<a id="sym-1148470"></a>

## SWorldHierarchyItem::OnToggleEditorVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 85 · prototype

```
FReply SWorldHierarchyItem::OnToggleEditorVisibility()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148418)

Комментарий исходника

```
Called when the user clicks on the visibility icon for a Level's item widget

@return	A reply that indicated whether this event was handled.
```

<a id="sym-1148471"></a>

## SWorldHierarchyItem::OnToggleGameVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 86 · prototype

```
FReply SWorldHierarchyItem::OnToggleGameVisibility()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148419)

<a id="sym-1148472"></a>

## SWorldHierarchyItem::OnToggleLightingScenario

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 88 · prototype

```
FReply SWorldHierarchyItem::OnToggleLightingScenario()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148420)

<a id="sym-1148473"></a>

## SWorldHierarchyItem::OnToggleLock

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 95 · prototype

```
FReply SWorldHierarchyItem::OnToggleLock()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148421)

Комментарий исходника

```
Called when the user clicks on the lock icon for a Level's item widget

@return	A reply that indicated whether this event was handled.
```

<a id="sym-1148474"></a>

## SWorldHierarchyItem::OnSave

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 102 · prototype

```
FReply SWorldHierarchyItem::OnSave()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148422)

Комментарий исходника

```
Called when the user clicks on the save icon for a Level's item widget

@return	A reply that indicated whether this event was handled.
```

<a id="sym-1148475"></a>

## SWorldHierarchyItem::OnOpenKismet

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 109 · prototype

```
FReply SWorldHierarchyItem::OnOpenKismet()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148423)

Комментарий исходника

```
Called when the user clicks on the kismet icon for a Level's item widget

@return	A reply that indicated whether this event was handled.
```

<a id="sym-1148476"></a>

## SWorldHierarchyItem::OnChangeColor

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 116 · prototype

```
FReply SWorldHierarchyItem::OnChangeColor()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148428)

Комментарий исходника

```
Called when the user clicks on the color icon for a Level's item widget

@return	A reply that indicated whether this event was handled.
```

<a id="sym-1148477"></a>

## SWorldHierarchyItem::OnSetColorFromColorPicker

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 119 · prototype

```
void SWorldHierarchyItem::OnSetColorFromColorPicker(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148424)

Комментарий исходника

```
Callback invoked from the color picker
```

<a id="sym-1148478"></a>

## SWorldHierarchyItem::OnColorPickerCancelled

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 120 · prototype

```
void SWorldHierarchyItem::OnColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148425)

<a id="sym-1148479"></a>

## SWorldHierarchyItem::OnColorPickerInteractiveBegin

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 121 · prototype

```
void SWorldHierarchyItem::OnColorPickerInteractiveBegin()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148426)

<a id="sym-1148480"></a>

## SWorldHierarchyItem::OnColorPickerInteractiveEnd

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 122 · prototype

```
void SWorldHierarchyItem::OnColorPickerInteractiveEnd()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148427)

<a id="sym-1148481"></a>

## SWorldHierarchyItem::GetLightingScenarioVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 125 · prototype

```
EVisibility SWorldHierarchyItem::GetLightingScenarioVisibility() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148429)

Комментарий исходника

```
Whether the lighting scenario button should be visible
```

<a id="sym-1148482"></a>

## SWorldHierarchyItem::GetColorButtonVisibility

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 128 · prototype

```
EVisibility SWorldHierarchyItem::GetColorButtonVisibility() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148430)

Комментарий исходника

```
Whether color button should be visible, depends on whether sub-level is loaded
```

<a id="sym-1148483"></a>

## SWorldHierarchyItem::GetEditorVisibilityToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 131 · prototype

```
FText SWorldHierarchyItem::GetEditorVisibilityToolTip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148431)

Комментарий исходника

```
Gets the tooltip for the editor visibility toggle
```

<a id="sym-1148484"></a>

## SWorldHierarchyItem::GetGameVisibilityToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 134 · prototype

```
FText SWorldHierarchyItem::GetGameVisibilityToolTip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148432)

Комментарий исходника

```
Gets the tooltip for the game visibility toggle
```

<a id="sym-1148485"></a>

## SWorldHierarchyItem::GetSaveToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 137 · prototype

```
FText SWorldHierarchyItem::GetSaveToolTip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148433)

Комментарий исходника

```
Gets the tooltip for the save button
```

<a id="sym-1148486"></a>

## SWorldHierarchyItem::GetKismetToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 140 · prototype

```
FText SWorldHierarchyItem::GetKismetToolTip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148434)

Комментарий исходника

```
Gets the tooltip text for the Kismet button
```

<a id="sym-1148487"></a>

## SWorldHierarchyItem::GetDisplayNameText

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 145 · prototype

```
FText SWorldHierarchyItem::GetDisplayNameText() const
```

Комментарий исходника

```
@return The text of level name while it is not being edited
```

<a id="sym-1148488"></a>

## SWorldHierarchyItem::GetDisplayNameTooltip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 150 · prototype

```
FText SWorldHierarchyItem::GetDisplayNameTooltip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148410)

Комментарий исходника

```
@return The tooltip of level name (shows the full path of the asset package)
```

<a id="sym-1148489"></a>

## SWorldHierarchyItem::GetDisplayNameFont

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 153 · prototype

```
FSlateFontInfo SWorldHierarchyItem::GetDisplayNameFont() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148440)

<a id="sym-1148490"></a>

## SWorldHierarchyItem::GetDisplayNameColorAndOpacity

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 156 · prototype

```
FSlateColor SWorldHierarchyItem::GetDisplayNameColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148441)

<a id="sym-1148491"></a>

## SWorldHierarchyItem::GetLevelIconBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 161 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLevelIconBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148442)

Комментарий исходника

```
@return	The SlateBrush representing level icon
```

<a id="sym-1148492"></a>

## SWorldHierarchyItem::GetLevelVisibilityBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 169 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLevelVisibilityBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148443)

Комментарий исходника

```
Called to get the Slate Image Brush representing the visibility state of
the Level this item widget represents

@return	The SlateBrush representing the Level's visibility state
```

<a id="sym-1148493"></a>

## SWorldHierarchyItem::GetGameVisibilityBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 170 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetGameVisibilityBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148444)

<a id="sym-1148494"></a>

## SWorldHierarchyItem::GetLightingScenarioBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 172 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLightingScenarioBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148445)

<a id="sym-1148495"></a>

## SWorldHierarchyItem::GetLevelLockBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 180 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLevelLockBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148447)

Комментарий исходника

```
Called to get the Slate Image Brush representing the lock state of
the Level this item widget represents

@return	The SlateBrush representing the Level's lock state
```

<a id="sym-1148496"></a>

## SWorldHierarchyItem::GetLevelSaveBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 188 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLevelSaveBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148451)

Комментарий исходника

```
Called to get the Slate Image Brush representing the save state of
the Level this row widget represents

@return	The SlateBrush representing the Level's save state
```

<a id="sym-1148497"></a>

## SWorldHierarchyItem::GetLevelKismetBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 196 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLevelKismetBrush() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148452)

Комментарий исходника

```
Called to get the Slate Image Brush representing the kismet state of
the Level this row widget represents

@return	The SlateBrush representing the Level's kismet state
```

<a id="sym-1148498"></a>

## SWorldHierarchyItem::GetLevelColorBrush

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 204 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetLevelColorBrush() const
```

Комментарий исходника

```
Called to get the Slate Image Brush representing the color of
the Level this row widget represents

@return	The SlateBrush representing the Level's color
```

<a id="sym-1148499"></a>

## SWorldHierarchyItem::GetLightingScenarioToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 207 · prototype

```
FText SWorldHierarchyItem::GetLightingScenarioToolTip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148446)

<a id="sym-1148500"></a>

## SWorldHierarchyItem::GetLevelLockToolTip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 210 · prototype

```
FText SWorldHierarchyItem::GetLevelLockToolTip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148448)

<a id="sym-1148501"></a>

## SWorldHierarchyItem::GetSCCStateTooltip

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 213 · prototype

```
FText SWorldHierarchyItem::GetSCCStateTooltip() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148449)

<a id="sym-1148502"></a>

## SWorldHierarchyItem::GetSCCStateImage

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 216 · prototype

```
const FSlateBrush * SWorldHierarchyItem::GetSCCStateImage() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148450)

<a id="sym-1148503"></a>

## SWorldHierarchyItem::OnVerifyItemLabelChanged

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 218 · prototype

```
bool SWorldHierarchyItem::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148409)

<a id="sym-1148504"></a>

## SWorldHierarchyItem::OnLabelCommitted

Source/Editor/WorldBrowser/Private/SWorldHierarchyItem.h, строка 220 · prototype

```
void SWorldHierarchyItem::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148408)

<a id="sym-1148505"></a>

## FStreamingLevelCollectionModel::FStreamingLevelCollectionModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 33 · function

```
FStreamingLevelCollectionModel::FStreamingLevelCollectionModel()
```

AST · строки 33–43

```
34 Инициализирует — : FLevelCollectionModel() , AddedLevelStreamingClass(ULevelStreamingDynamic::StaticClass()) , bAssetDialogOpen(false)
38 Объявляет — const TSubclassOf<ULevelStreaming> DefaultLevelStreamingClass = GetDefault<ULevelEditorMiscSettings>()->DefaultLevelStreamingClass;
39 Если ( DefaultLevelStreamingClass )
41   Записывает в AddedLevelStreamingClass значение DefaultLevelStreamingClass
```

<a id="sym-1148506"></a>

## FStreamingLevelCollectionModel::~FStreamingLevelCollectionModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 45 · function

```
FStreamingLevelCollectionModel::~FStreamingLevelCollectionModel()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает GEditor->UnregisterForUndo( this )
```

<a id="sym-1148507"></a>

## FStreamingLevelCollectionModel::Initialize

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 50 · function

```
void FStreamingLevelCollectionModel::Initialize(UWorld * InWorld)
```

AST · строки 50–56

```
52 Вызывает BindCommands()
53 Вызывает GEditor->RegisterForUndo( this )
55 Вызывает FLevelCollectionModel::Initialize(InWorld)
```

<a id="sym-1148508"></a>

## FStreamingLevelCollectionModel::OnLevelsCollectionChanged

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 58 · function

```
void FStreamingLevelCollectionModel::OnLevelsCollectionChanged()
```

AST · строки 58–93

```
60 Вызывает InvalidSelectedLevels.Empty()
63 Если (!CurrentWorld.IsValid())
65   Завершает вызов без значения
69 Объявляет — TSharedPtr<FStreamingLevelModel> PersistentLevelModel = MakeShareable(new FStreamingLevelModel(*this, nullptr));
70 Вызывает PersistentLevelModel->SetLevelExpansionFlag(true)
71 Вызывает RootLevelsList.Add(PersistentLevelModel)
72 Вызывает AllLevelsList.Add(PersistentLevelModel)
73 Вызывает AllLevelsMap.Add(PersistentLevelModel->GetLongPackageName(), PersistentLevelModel)
76 Перебор — for (ULevelStreaming* StreamingLevel : CurrentWorld->GetStreamingLevels())
78   Если (StreamingLevel && StreamingLevel->ShowInLevelCollection())
80     Объявляет — TSharedPtr<FStreamingLevelModel> LevelModel = MakeShareable(new FStreamingLevelModel(*this, StreamingLevel));
81     Вызывает AllLevelsList.Add(LevelModel)
82     Вызывает AllLevelsMap.Add(LevelModel->GetLongPackageName(), LevelModel)
84     Вызывает PersistentLevelModel->AddChild(LevelModel)
85     Вызывает LevelModel->SetParent(PersistentLevelModel)
89 Вызывает FLevelCollectionModel::OnLevelsCollectionChanged()
92 Вызывает SetSelectedLevelsFromWorld()
```

<a id="sym-1148509"></a>

## FStreamingLevelCollectionModel::OnLevelsSelectionChanged

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 95 · function

```
void FStreamingLevelCollectionModel::OnLevelsSelectionChanged()
```

AST · строки 95–108

```
97 Вызывает InvalidSelectedLevels.Empty()
99 Перебор — for (TSharedPtr<FLevelModel> LevelModel : SelectedLevelsList)
101   Если (!LevelModel->HasValidPackage())
103     Вызывает InvalidSelectedLevels.Add(LevelModel)
107 Вызывает FLevelCollectionModel::OnLevelsSelectionChanged()
```

<a id="sym-1148510"></a>

## FStreamingLevelCollectionModel::UnloadLevels

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 110 · function

```
void FStreamingLevelCollectionModel::UnloadLevels(const FLevelModelList & InLevelList)
```

AST · строки 110–153

```
112 Если (IsReadOnly())
114   Завершает вызов без значения
118 Если (InLevelList.Num() == 1 && InLevelList[0]->IsPersistent())
120   Завершает вызов без значения
123 Объявляет — bool bHaveDirtyLevels = false;
124 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : InLevelList)
126   Если (!bHaveDirtyLevels && LevelModel->IsDirty() && !LevelModel->IsLocked() && !LevelModel->IsPersistent())
129     Записывает в bHaveDirtyLevels значение true
134 Объявляет — FText LevelWarning = LOCTEXT("RemoveLevel_Undo", "Removing levels cannot be undone.  Proceed?");
135 Если (bHaveDirtyLevels)
137   Записывает в LevelWarning значение LOCTEXT("RemoveLevel_Dirty", "Removing levels cannot be undone.  Any changes to these levels will be lost.  Proceed?")
141 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LevelWarning, LOCTEXT("RemoveLevel_Message", "Remove Level"), "RemoveLevelWarning" );
142 Записывает в Info.ConfirmText значение LOCTEXT( "RemoveLevel_Yes", "Yes")
143 Записывает в Info.CancelText значение LOCTEXT( "RemoveLevel_No", "No")
144 Объявляет — FSuppressableWarningDialog RemoveLevelWarning( Info );
145 Если (RemoveLevelWarning.ShowModal() == FSuppressableWarningDialog::Cancel)
147   Завершает вызов без значения
151 Вызывает FLevelCollectionModel::UnloadLevels(InLevelList)
152 Вызывает PopulateLevelsList()
```

<a id="sym-1148511"></a>

## FStreamingLevelCollectionModel::AddExistingLevelsFromAssetData

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 155 · function

```
void FStreamingLevelCollectionModel::AddExistingLevelsFromAssetData(const TArray<FAssetData> & WorldList)
```

Передаёт управление HandleAddExistingLevelSelected с аргументами WorldList, false. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает HandleAddExistingLevelSelected(WorldList, false)
```

<a id="sym-1148512"></a>

## FStreamingLevelCollectionModel::BindCommands

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 160 · function

```
void FStreamingLevelCollectionModel::BindCommands()
```

AST · строки 160–230

```
162 Вызывает FLevelCollectionModel::BindCommands()
164 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
165 Объявляет — FUICommandList& ActionList = *CommandList;
168 Вызывает ActionList.MapAction( Commands.FixUpInvalidReference, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::FixupInvalidReference_Executed ) )
171 Вызывает ActionList.MapAction( Commands.RemoveInvalidReference, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::RemoveInvalidSelectedLevels_Executed ))
175 Вызывает ActionList.MapAction( Commands.World_CreateNewLevel, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::CreateNewLevel_Executed ) )
178 Вызывает ActionList.MapAction( Commands.World_AddExistingLevel, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::AddExistingLevel_Executed ) )
181 Вызывает ActionList.MapAction( Commands.World_AddSelectedActorsToNewLevel, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::AddSelectedActorsToNewLevel_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::AreActorsSelected ) )
185 Вызывает ActionList.MapAction( Commands.World_RemoveSelectedLevels, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::UnloadSelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::AreAllSelectedLevelsRemovable ) )
189 Вызывает ActionList.MapAction( Commands.World_MergeSelectedLevels, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::MergeSelectedLevels_Executed ), FCanExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::AreAllSelectedLevelsEditableAndNotPersistent ) )
194 Вызывает ActionList.MapAction( Commands.SetAddStreamingMethod_Blueprint, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SetAddedLevelStreamingClass_Executed, ULevelStreamingDynamic::StaticClass() ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &FStreamingLevelCollectionModel::IsNewStreamingMethodChecked, ULevelStreamingDynamic::StaticClass()))
199 Вызывает ActionList.MapAction( Commands.SetAddStreamingMethod_AlwaysLoaded, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SetAddedLevelStreamingClass_Executed, ULevelStreamingAlwaysLoaded::StaticClass() ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &FStreamingLevelCollectionModel::IsNewStreamingMethodChecked, ULevelStreamingAlwaysLoaded::StaticClass()))
205 Вызывает ActionList.MapAction( Commands.SetStreamingMethod_Blueprint, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SetStreamingLevelsClass_Executed, ULevelStreamingDynamic::StaticClass() ), FCanExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::AreAllSelectedLevelsEditable ), FIsActionChecked::CreateSP( this, &FStreamingLevelCollectionModel::IsStreamingMethodChecked, ULevelStreamingDynamic::StaticClass()))
210 Вызывает ActionList.MapAction( Commands.SetStreamingMethod_AlwaysLoaded, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SetStreamingLevelsClass_Executed, ULevelStreamingAlwaysLoaded::StaticClass() ), FCanExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::AreAllSelectedLevelsEditable ), FIsActionChecked::CreateSP( this, &FStreamingLevelCollectionModel::IsStreamingMethodChecked, ULevelStreamingAlwaysLoaded::StaticClass()))
215 Вызывает ActionList.MapAction( Commands.SetLightingScenario_Enabled, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SetIsLightingScenario, true ), FCanExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::IsNewLightingScenarioState, true ), FIsActionChecked::CreateSP( this, &FStreamingLevelCollectionModel::IsNewLightingScenarioState, false ))
220 Вызывает ActionList.MapAction( Commands.SetLightingScenario_Disabled, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SetIsLightingScenario, false ), FCanExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::IsNewLightingScenarioState, false ), FIsActionChecked::CreateSP( this, &FStreamingLevelCollectionModel::IsNewLightingScenarioState, true ))
226 Вызывает ActionList.MapAction( Commands.SelectStreamingVolumes, FExecuteAction::CreateSP( this, &FStreamingLevelCollectionModel::SelectStreamingVolumes_Executed ), FCanExecuteAction::CreateSP( this, &FLevelCollectionModel::AreAllSelectedLevelsEditable))
```

<a id="sym-1148513"></a>

## FStreamingLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 232 · function

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FStreamingLevelCollectionModel::CreateDragDropOp() const
```

Возвращает результат CreateDragDropOp с аргументами SelectedLevelsList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает CreateDragDropOp(SelectedLevelsList)
```

<a id="sym-1148514"></a>

## FStreamingLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 237 · function

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FStreamingLevelCollectionModel::CreateDragDropOp(const FLevelModelList & InLevels) const
```

AST · строки 237–260

```
239 Объявляет — TArray<TWeakObjectPtr<ULevelStreaming>> LevelsToDrag;
241 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : InLevels)
243   Вызывает check(AllLevelsList.Contains(LevelModel))
244   Объявляет — TSharedPtr<FStreamingLevelModel> TargetModel = StaticCastSharedPtr<FStreamingLevelModel>(LevelModel);
246   Если (TargetModel->GetLevelStreaming().IsValid())
248     Вызывает LevelsToDrag.AddUnique(TargetModel->GetLevelStreaming())
252 Если (LevelsToDrag.Num())
254   Возвращает WorldHierarchy::FWorldBrowserDragDropOp::New(LevelsToDrag)
256 Иначе
258   Возвращает FLevelCollectionModel::CreateDragDropOp()
```

<a id="sym-1148515"></a>

## FStreamingLevelCollectionModel::BuildHierarchyMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 262 · function

```
void FStreamingLevelCollectionModel::BuildHierarchyMenu(FMenuBuilder & InMenuBuilder,EBuildHierarchyMenuFlags Flags) const
```

AST · строки 262–366

```
264 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
267 Если (IsOneLevelSelected() && InvalidSelectedLevels.Num() == 1)
269   Вызывает InMenuBuilder.BeginSection("MissingLevel", LOCTEXT("ViewHeaderRemove", "Missing Level") )
271   Вызывает InMenuBuilder.AddMenuEntry( Commands.FixUpInvalidReference )
272   Вызывает InMenuBuilder.AddMenuEntry( Commands.RemoveInvalidReference )
274   Вызывает InMenuBuilder.EndSection()
278 Вызывает InMenuBuilder.BeginSection("Levels", LOCTEXT("LevelsHeader", "Levels") )
281 Если (IsOneLevelSelected())
283   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_MakeLevelCurrent )
287 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("EditorVisibilityHeader", "Visibility in Editor"), LOCTEXT("EditorVisibilitySubMenu_ToolTip", "Selected Level(s) visibility commands for editor worlds"), FNewMenuDelegate::CreateSP(const_cast<FStreamingLevelCollectionModel*>(this), &FStreamingLevelCollectionModel::FillEditorVisibilitySubMenu ) )
293 Если (EnumHasAnyFlags(Flags, EBuildHierarchyMenuFlags::ShowGameVisibility))
295   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("GameVisibilityHeader", "Visibility in Game"), LOCTEXT("GameVisibilitySubMenu_ToolTip", "Selected Level(s) visibility commands for game worlds"), FNewMenuDelegate::CreateSP(const_cast<FStreamingLevelCollectionModel*>(this), &FStreamingLevelCollectionModel::FillGameVisibilitySubMenu ) )
303 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("LockHeader", "Lock"), LOCTEXT("LockSubMenu_ToolTip", "Selected Level(s) lock commands"), FNewMenuDelegate::CreateSP(const_cast<FStreamingLevelCollectionModel*>(this), &FStreamingLevelCollectionModel::FillLockSubMenu ) )
309 Если (AreAllSelectedLevelsUserManaged() && !(IsOneLevelSelected() && GetSelectedLevels()[0]->IsPersistent()))
311   Вызывает InMenuBuilder.AddMenuEntry(Commands.World_RemoveSelectedLevels)
313   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("LevelsChangeStreamingMethod", "Change Streaming Method"), LOCTEXT("LevelsChangeStreamingMethod_Tooltip", "Changes the streaming method for the selected levels"), FNewMenuDelegate::CreateRaw(const_cast<FStreamingLevelCollectionModel*>(this), &FStreamingLevelCollectionModel::FillSetStreamingMethodSubMenu ))
319 Если (IsOneLevelSelected() && !GetSelectedLevels()[0]->IsPersistent())
321   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("LevelsChangeLightingScenario", "Lighting Scenario"), LOCTEXT("LevelsChangeLightingScenario_Tooltip", "Changes Lighting Scenario Status for the selected level"), FNewMenuDelegate::CreateRaw(const_cast<FStreamingLevelCollectionModel*>(this), &FStreamingLevelCollectionModel::FillChangeLightingScenarioSubMenu ))
327 Вызывает InMenuBuilder.AddMenuEntry(Commands.World_FindInContentBrowser)
329 Вызывает InMenuBuilder.EndSection()
333 Вызывает InMenuBuilder.BeginSection("LevelsSelection", LOCTEXT("SelectionHeader", "Selection") )
335 Вызывает InMenuBuilder.AddMenuEntry( Commands.SelectAllLevels )
336 Вызывает InMenuBuilder.AddMenuEntry( Commands.DeselectAllLevels )
337 Вызывает InMenuBuilder.AddMenuEntry( Commands.InvertLevelSelection )
339 Вызывает InMenuBuilder.EndSection()
342 Вызывает InMenuBuilder.BeginSection("Actors", LOCTEXT("ActorsHeader", "Actors") )
344 Вызывает InMenuBuilder.AddMenuEntry( Commands.AddsActors )
345 Вызывает InMenuBuilder.AddMenuEntry( Commands.RemovesActors )
348 Если (IsOneLevelSelected())
350   Вызывает InMenuBuilder.AddMenuEntry( Commands.MoveActorsToSelected )
351   Вызывает InMenuBuilder.AddMenuEntry( Commands.MoveFoliageToSelected )
354 Если (AreAllSelectedLevelsUserManaged())
356   Вызывает InMenuBuilder.AddMenuEntry(Commands.ConvertLevelToExternalActors)
357   Вызывает InMenuBuilder.AddMenuEntry(Commands.ConvertLevelToInternalActors)
360 Если (AreAnyLevelsSelected() && !(IsOneLevelSelected() && SelectedLevelsList[0]->IsPersistent()))
362   Вызывает InMenuBuilder.AddMenuEntry( Commands.SelectStreamingVolumes )
365 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1148516"></a>

## FStreamingLevelCollectionModel::FillSetStreamingMethodSubMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 368 · function

```
void FStreamingLevelCollectionModel::FillSetStreamingMethodSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 368–373

```
370 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
371 Вызывает InMenuBuilder.AddMenuEntry( Commands.SetStreamingMethod_Blueprint, NAME_None, LOCTEXT("SetStreamingMethodBlueprintOverride", "Blueprint") )
372 Вызывает InMenuBuilder.AddMenuEntry( Commands.SetStreamingMethod_AlwaysLoaded, NAME_None, LOCTEXT("SetStreamingMethodAlwaysLoadedOverride", "Always Loaded") )
```

<a id="sym-1148517"></a>

## FStreamingLevelCollectionModel::FillChangeLightingScenarioSubMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 375 · function

```
void FStreamingLevelCollectionModel::FillChangeLightingScenarioSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 375–380

```
377 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
378 Вызывает InMenuBuilder.AddMenuEntry( Commands.SetLightingScenario_Enabled, NAME_None, LOCTEXT("SetLightingScenarioEnabled", "Change to Lighting Scenario") )
379 Вызывает InMenuBuilder.AddMenuEntry( Commands.SetLightingScenario_Disabled, NAME_None, LOCTEXT("SetLightingScenarioDisabled", "Change to regular Level") )
```

<a id="sym-1148518"></a>

## FStreamingLevelCollectionModel::CustomizeFileMainMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 382 · function

```
void FStreamingLevelCollectionModel::CustomizeFileMainMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 382–412

```
384 Вызывает FLevelCollectionModel::CustomizeFileMainMenu(InMenuBuilder)
386 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
388 Вызывает InMenuBuilder.BeginSection("LevelsAddLevel")
390 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("LevelsStreamingMethod", "Default Streaming Method"), LOCTEXT("LevelsStreamingMethod_Tooltip", "Changes the default streaming method for a new levels"), FNewMenuDelegate::CreateRaw(const_cast<FStreamingLevelCollectionModel*>(this), &FStreamingLevelCollectionModel::FillDefaultStreamingMethodSubMenu ) )
395 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_CreateNewLevel )
396 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_AddExistingLevel )
397 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_AddSelectedActorsToNewLevel )
398 Вызывает InMenuBuilder.AddMenuEntry( Commands.World_MergeSelectedLevels )
400 Вызывает InMenuBuilder.EndSection()
402 Вызывает InMenuBuilder.BeginSection("Options", LOCTEXT("OptionsLabel", "Options"))
404 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
405 Объявляет — TSharedRef<FUICommandList> GlobalLevelCommandList = LevelEditorModule.GetGlobalLevelEditorActions();
406 Вызывает InMenuBuilder.PushCommandList(GlobalLevelCommandList)
408 Вызывает InMenuBuilder.AddMenuEntry(FLevelEditorCommands::Get().OnlyLoadVisibleInPIE)
409 Вызывает InMenuBuilder.AddMenuEntry(FLevelEditorCommands::Get().LevelStreamingVolumePrevis)
411 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1148519"></a>

## FStreamingLevelCollectionModel::FillDefaultStreamingMethodSubMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 414 · function

```
void FStreamingLevelCollectionModel::FillDefaultStreamingMethodSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 414–419

```
416 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
417 Вызывает InMenuBuilder.AddMenuEntry( Commands.SetAddStreamingMethod_Blueprint, NAME_None, LOCTEXT("SetAddStreamingMethodBlueprintOverride", "Blueprint") )
418 Вызывает InMenuBuilder.AddMenuEntry( Commands.SetAddStreamingMethod_AlwaysLoaded, NAME_None, LOCTEXT("SetAddStreamingMethodAlwaysLoadedOverride", "Always Loaded") )
```

<a id="sym-1148520"></a>

## FStreamingLevelCollectionModel::RegisterDetailsCustomization

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 421 · function

```
void FStreamingLevelCollectionModel::RegisterDetailsCustomization(FPropertyEditorModule & InPropertyModule,TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 421–429

```
424 Объявляет — TSharedRef<FStreamingLevelCollectionModel> WorldModel = StaticCastSharedRef<FStreamingLevelCollectionModel>(this->AsShared());
426 Вызывает InDetailsView->RegisterInstancedCustomPropertyLayout(ULevelStreaming::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FStreamingLevelCustomization::MakeInstance, WorldModel) )
```

<a id="sym-1148521"></a>

## FStreamingLevelCollectionModel::UnregisterDetailsCustomization

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 431 · function

```
void FStreamingLevelCollectionModel::UnregisterDetailsCustomization(FPropertyEditorModule & InPropertyModule,TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 431–435

```
434 Вызывает InDetailsView->UnregisterInstancedCustomPropertyLayout(ULevelStreaming::StaticClass())
```

<a id="sym-1148522"></a>

## FStreamingLevelCollectionModel::GetInvalidSelectedLevels

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 437 · function

```
const FLevelModelList & FStreamingLevelCollectionModel::GetInvalidSelectedLevels() const
```

Границы Ctags · строки 437–440

```
439 Возвращает InvalidSelectedLevels
```

<a id="sym-1148523"></a>

## FStreamingLevelCollectionModel::CreateNewLevel_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 443 · function

```
void FStreamingLevelCollectionModel::CreateNewLevel_Executed()
```

AST · строки 443–461

```
445 Объявляет — FString TemplateMapPackageName;
446 Объявляет — bool bOutIsPartitionedWorld = false;
447 Объявляет — const bool bShowPartitionedTemplates = false;
448 Объявляет — FNewLevelDialogModule& NewLevelDialogModule = FModuleManager::LoadModuleChecked<FNewLevelDialogModule>("NewLevelDialog");
449 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
450 Если (NewLevelDialogModule.CreateAndShowNewLevelDialog(MainFrameModule.GetParentWindow(), TemplateMapPackageName, bShowPartitionedTemplates, bOutIsPartitionedWorld))
452   Объявляет — UPackage* TemplatePackage = TemplateMapPackageName.Len() ? LoadPackage(nullptr, *TemplateMapPackageName, LOAD_None) : nullptr;
453   Объявляет — UWorld* TemplateWorld = TemplatePackage ? UWorld::FindWorldInPackage(TemplatePackage) : nullptr;
456   Вызывает EditorLevelUtils::CreateNewStreamingLevelForWorld(*CurrentWorld, AddedLevelStreamingClass, TEXT(""), false, TemplateWorld)
459   Вызывает PopulateLevelsList()
```

<a id="sym-1148524"></a>

## FStreamingLevelCollectionModel::AddExistingLevel_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 463 · function

```
void FStreamingLevelCollectionModel::AddExistingLevel_Executed()
```

Передаёт управление AddExistingLevel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает AddExistingLevel()
```

<a id="sym-1148525"></a>

## FStreamingLevelCollectionModel::AddExistingLevel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 468 · function

```
void FStreamingLevelCollectionModel::AddExistingLevel(bool bRemoveInvalidSelectedLevelsAfter)
```

AST · строки 468–478

```
470 Если (!bAssetDialogOpen)
472   Записывает в bAssetDialogOpen значение true
473   Объявляет — FEditorFileUtils::FOnLevelsChosen LevelsChosenDelegate = FEditorFileUtils::FOnLevelsChosen::CreateSP(this, &FStreamingLevelCollectionModel::HandleAddExistingLevelSelected, bRemoveInvalidSelectedLevelsAfter);
474   Объявляет — FEditorFileUtils::FOnLevelPickingCancelled LevelPickingCancelledDelegate = FEditorFileUtils::FOnLevelPickingCancelled::CreateSP(this, &FStreamingLevelCollectionModel::HandleAddExistingLevelCancelled);
475   Объявляет — const bool bAllowMultipleSelection = true;
476   Вызывает FEditorFileUtils::OpenLevelPickingDialog(LevelsChosenDelegate, LevelPickingCancelledDelegate, bAllowMultipleSelection)
```

<a id="sym-1148526"></a>

## FStreamingLevelCollectionModel::HandleAddExistingLevelSelected

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 480 · function

```
void FStreamingLevelCollectionModel::HandleAddExistingLevelSelected(const TArray<FAssetData> & SelectedAssets,bool bRemoveInvalidSelectedLevelsAfter)
```

AST · строки 480–518

```
482 Записывает в bAssetDialogOpen значение false
484 Объявляет — TArray<FString> PackageNames;
485 Перебор — for (const FAssetData& AssetData : SelectedAssets)
487   Если (ULevel::GetIsLevelPartitionedFromPackage(AssetData.PackageName))
489     Объявляет — const FText MessageText = FText::Format(NSLOCTEXT("UnrealEd", "LevelIsPartitioned", "Level ({0}) is partitioned, can't add."), FText::FromName(AssetData.PackageName));
491     Объявляет — FSuppressableWarningDialog::FSetupInfo Info(MessageText, LOCTEXT("AddLevelToWorld_Title", "Add Level"), "LevelIsPartitionedWarning");
492     Записывает в Info.ConfirmText значение LOCTEXT("IsPartitioned_Ok", "Ok")
493     Объявляет — FSuppressableWarningDialog RemoveLevelWarning(Info);
494     Вызывает RemoveLevelWarning.ShowModal()
496   Иначе
498     Вызывает PackageNames.Add(AssetData.PackageName.ToString())
502 Если (PackageNames.Num())
505   Объявляет — FLevelModelList SavedInvalidSelectedLevels = InvalidSelectedLevels;
507   Вызывает EditorLevelUtils::AddLevelsToWorld(CurrentWorld.Get(), MoveTemp(PackageNames), AddedLevelStreamingClass)
510   Вызывает PopulateLevelsList()
512   Если (bRemoveInvalidSelectedLevelsAfter)
514     Записывает в InvalidSelectedLevels значение SavedInvalidSelectedLevels
515     Вызывает RemoveInvalidSelectedLevels_Executed()
```

<a id="sym-1148527"></a>

## FStreamingLevelCollectionModel::HandleAddExistingLevelCancelled

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 520 · function

```
void FStreamingLevelCollectionModel::HandleAddExistingLevelCancelled()
```

Выполняет присваивание bAssetDialogOpen из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 520–523

```
522 Записывает в bAssetDialogOpen значение false
```

<a id="sym-1148528"></a>

## FStreamingLevelCollectionModel::AddSelectedActorsToNewLevel_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 525 · function

```
void FStreamingLevelCollectionModel::AddSelectedActorsToNewLevel_Executed()
```

AST · строки 525–531

```
527 Вызывает EditorLevelUtils::CreateNewStreamingLevelForWorld( *CurrentWorld, AddedLevelStreamingClass, TEXT(""), true)
530 Вызывает PopulateLevelsList()
```

<a id="sym-1148529"></a>

## FStreamingLevelCollectionModel::FixupInvalidReference_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 533 · function

```
void FStreamingLevelCollectionModel::FixupInvalidReference_Executed()
```

AST · строки 533–538

```
536 Объявляет — const bool bRemoveInvalidSelectedLevelsAfter = true;
537 Вызывает AddExistingLevel(bRemoveInvalidSelectedLevelsAfter)
```

<a id="sym-1148530"></a>

## FStreamingLevelCollectionModel::RemoveInvalidSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 540 · function

```
void FStreamingLevelCollectionModel::RemoveInvalidSelectedLevels_Executed()
```

AST · строки 540–556

```
543 Цикл — for (int32 LevelIdx = InvalidSelectedLevels.Num() - 1; LevelIdx >= 0; LevelIdx--)
545   Объявляет — TSharedPtr<FStreamingLevelModel> TargetModel = StaticCastSharedPtr<FStreamingLevelModel>(InvalidSelectedLevels[LevelIdx]);
546   Объявляет — ULevelStreaming* LevelStreaming = TargetModel->GetLevelStreaming().Get();
548   Если (LevelStreaming)
550     Вызывает EditorLevelUtils::RemoveInvalidLevelFromWorld(LevelStreaming)
555 Вызывает PopulateLevelsList()
```

<a id="sym-1148531"></a>

## FStreamingLevelCollectionModel::MergeSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 558 · function

```
void FStreamingLevelCollectionModel::MergeSelectedLevels_Executed()
```

AST · строки 558–598

```
560 Если (SelectedLevelsList.Num() <= 1)
562   Завершает вызов без значения
566 Объявляет — FLevelModelList SelectedLevelsCopy = SelectedLevelsList;
569 Вызывает ShowInEditorSelectedLevels_Executed()
570 Вызывает ShowInGameSelectedLevels_Executed()
573 Вызывает SetSelectedLevels(SelectedLevelsCopy)
574 Вызывает SelectActors_Executed()
577 Объявляет — ULevelStreaming* NewStreamingLevel = EditorLevelUtils::CreateNewStreamingLevelForWorld(*CurrentWorld, AddedLevelStreamingClass, TEXT(""), true);
580 Если ((NewStreamingLevel != nullptr) && (CurrentWorld.IsValid()))
582   Объявляет — ULevel* NewLevel = NewStreamingLevel->GetLoadedLevel();
584   Если (CurrentWorld->SetCurrentLevel(NewLevel))
586     Вызывает FEditorDelegates::NewCurrentLevel.Broadcast()
589   Вызывает GEditor->NoteSelectionChange()
592   Вызывает SetSelectedLevels(SelectedLevelsCopy)
593   Вызывает UnloadSelectedLevels_Executed()
597 Вызывает PopulateLevelsList()
```

<a id="sym-1148532"></a>

## FStreamingLevelCollectionModel::SetAddedLevelStreamingClass_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 600 · function

```
void FStreamingLevelCollectionModel::SetAddedLevelStreamingClass_Executed(UClass * InClass)
```

Выполняет присваивание AddedLevelStreamingClass из InClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 600–603

```
602 Записывает в AddedLevelStreamingClass значение InClass
```

<a id="sym-1148533"></a>

## FStreamingLevelCollectionModel::IsNewStreamingMethodChecked

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 605 · function

```
bool FStreamingLevelCollectionModel::IsNewStreamingMethodChecked(UClass * InClass) const
```

Результат определяет оператор == для левого операнда AddedLevelStreamingClass и правого операнда InClass.

AST · строки 605–608

```
607 Возвращает AddedLevelStreamingClass == InClass
```

<a id="sym-1148534"></a>

## FStreamingLevelCollectionModel::IsStreamingMethodChecked

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 610 · function

```
bool FStreamingLevelCollectionModel::IsStreamingMethodChecked(UClass * InClass) const
```

AST · строки 610–623

```
612 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : SelectedLevelsList)
614   Объявляет — TSharedPtr<FStreamingLevelModel> TargetModel = StaticCastSharedPtr<FStreamingLevelModel>(LevelModel);
615   Объявляет — ULevelStreaming* LevelStreaming = TargetModel->GetLevelStreaming().Get();
617   Если (LevelStreaming && LevelStreaming->GetClass() == InClass)
619     Возвращает true
622 Возвращает false
```

<a id="sym-1148535"></a>

## FStreamingLevelCollectionModel::AreAllSelectedLevelsRemovable

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 625 · function

```
bool FStreamingLevelCollectionModel::AreAllSelectedLevelsRemovable() const
```

AST · строки 625–636

```
627 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : SelectedLevelsList)
629   Если (LevelModel->IsLocked() || LevelModel->IsPersistent() || !LevelModel->IsUserManaged())
631     Возвращает false
635 Возвращает AreAnyLevelsSelected()
```

<a id="sym-1148536"></a>

## FStreamingLevelCollectionModel::SetStreamingLevelsClass_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 638 · function

```
void FStreamingLevelCollectionModel::SetStreamingLevelsClass_Executed(UClass * InClass)
```

AST · строки 638–657

```
641 Вызывает SaveSelectedLevels_Executed()
644 Объявляет — FLevelModelList SelectedLevelsCopy = GetSelectedLevels();
647 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : SelectedLevelsCopy)
649   Объявляет — TSharedPtr<FStreamingLevelModel> TargetModel = StaticCastSharedPtr<FStreamingLevelModel>(LevelModel);
650   Вызывает TargetModel->SetStreamingClass(InClass)
653 Вызывает SetSelectedLevels(SelectedLevelsCopy)
656 Вызывает PopulateLevelsList()
```

<a id="sym-1148537"></a>

## FStreamingLevelCollectionModel::SelectStreamingVolumes_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.cpp, строка 660 · function

```
void FStreamingLevelCollectionModel::SelectStreamingVolumes_Executed()
```

AST · строки 660–692

```
663 Объявляет — TArray<ALevelStreamingVolume*> LevelStreamingVolumesToSelect;
664 Перебор — for (const TSharedPtr<FLevelModel>& LevelModel : SelectedLevelsList)
666   Объявляет — TSharedPtr<FStreamingLevelModel> TargetModel = StaticCastSharedPtr<FStreamingLevelModel>(LevelModel);
667   Объявляет — ULevelStreaming* StreamingLevel = TargetModel->GetLevelStreaming().Get();
669   Если (StreamingLevel)
671     Перебор — for (ALevelStreamingVolume* LevelStreamingVolume : StreamingLevel->EditorStreamingVolumes)
673       Если (LevelStreamingVolume)
675         Вызывает LevelStreamingVolumesToSelect.Add(LevelStreamingVolume)
682 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SelectAssociatedStreamingVolumes", "Select Associated Streaming Volumes") );
683 Вызывает GEditor->GetSelectedActors()->Modify()
684 Вызывает GEditor->SelectNone(false, true)
686 Перебор — for (ALevelStreamingVolume* LevelStreamingVolume : LevelStreamingVolumesToSelect)
688   Вызывает GEditor->SelectActor(LevelStreamingVolume, /*bInSelected=*/ true, false, true)
691 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1148538"></a>

## FStreamingLevelCollectionModel::~FStreamingLevelCollectionModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 21 · prototype

```
FStreamingLevelCollectionModel::~FStreamingLevelCollectionModel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148506)

Комментарий исходника

```
FStreamingLevelCollectionModel destructor
```

<a id="sym-1148539"></a>

## FStreamingLevelCollectionModel::Create

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 28 · function

```
TSharedRef<FStreamingLevelCollectionModel> FStreamingLevelCollectionModel::Create(UWorld * InWorld)
```

AST · строки 28–33

```
30 Объявляет — TSharedRef<FStreamingLevelCollectionModel> LevelCollectionModel(new FStreamingLevelCollectionModel());
31 Вызывает LevelCollectionModel->Initialize(InWorld)
32 Возвращает LevelCollectionModel
```

<a id="sym-1148540"></a>

## FStreamingLevelCollectionModel::UnloadLevels

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 37 · prototype

```
void FStreamingLevelCollectionModel::UnloadLevels(const FLevelModelList & InLevelList)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148510)

Комментарий исходника

```
FLevelCollection interface
```

<a id="sym-1148541"></a>

## FStreamingLevelCollectionModel::AddExistingLevelsFromAssetData

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 38 · prototype

```
void FStreamingLevelCollectionModel::AddExistingLevelsFromAssetData(const TArray<FAssetData> & WorldList)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148511)

<a id="sym-1148542"></a>

## FStreamingLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 39 · prototype

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FStreamingLevelCollectionModel::CreateDragDropOp() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148513)

<a id="sym-1148543"></a>

## FStreamingLevelCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 40 · prototype

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FStreamingLevelCollectionModel::CreateDragDropOp(const FLevelModelList & InLevels) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148514)

<a id="sym-1148544"></a>

## FStreamingLevelCollectionModel::BuildHierarchyMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 41 · prototype

```
void FStreamingLevelCollectionModel::BuildHierarchyMenu(FMenuBuilder & InMenuBuilder,EBuildHierarchyMenuFlags Flags) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148515)

<a id="sym-1148545"></a>

## FStreamingLevelCollectionModel::CustomizeFileMainMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 42 · prototype

```
void FStreamingLevelCollectionModel::CustomizeFileMainMenu(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148518)

<a id="sym-1148546"></a>

## FStreamingLevelCollectionModel::RegisterDetailsCustomization

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 43 · prototype

```
void FStreamingLevelCollectionModel::RegisterDetailsCustomization(class FPropertyEditorModule & PropertyModule,TSharedPtr<class IDetailsView> InDetailsView)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148520)

<a id="sym-1148547"></a>

## FStreamingLevelCollectionModel::UnregisterDetailsCustomization

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 44 · prototype

```
void FStreamingLevelCollectionModel::UnregisterDetailsCustomization(class FPropertyEditorModule & PropertyModule,TSharedPtr<class IDetailsView> InDetailsView)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148521)

<a id="sym-1148548"></a>

## FStreamingLevelCollectionModel::HasFolderSupport

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 45 · function

```
bool FStreamingLevelCollectionModel::HasFolderSupport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1148549"></a>

## FStreamingLevelCollectionModel::Initialize

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 48 · prototype

```
void FStreamingLevelCollectionModel::Initialize(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148507)

<a id="sym-1148550"></a>

## FStreamingLevelCollectionModel::BindCommands

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 49 · prototype

```
void FStreamingLevelCollectionModel::BindCommands()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148512)

<a id="sym-1148551"></a>

## FStreamingLevelCollectionModel::OnLevelsCollectionChanged

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 50 · prototype

```
void FStreamingLevelCollectionModel::OnLevelsCollectionChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148508)

<a id="sym-1148552"></a>

## FStreamingLevelCollectionModel::OnLevelsSelectionChanged

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 51 · prototype

```
void FStreamingLevelCollectionModel::OnLevelsSelectionChanged()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148509)

<a id="sym-1148553"></a>

## FStreamingLevelCollectionModel::GetInvalidSelectedLevels

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 56 · prototype

```
const FLevelModelList & FStreamingLevelCollectionModel::GetInvalidSelectedLevels() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148522)

Комментарий исходника

```
@return Any selected ULevel objects in the LevelsView that are NULL
```

<a id="sym-1148554"></a>

## FStreamingLevelCollectionModel::FStreamingLevelCollectionModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 65 · prototype

```
FStreamingLevelCollectionModel::FStreamingLevelCollectionModel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148505)

Комментарий исходника

```
FStreamingLevelCollectionModel Constructor

@param	InWorldLevels	The Level management logic object
@param	InEditor		The UEditorEngine to use
```

<a id="sym-1148555"></a>

## FStreamingLevelCollectionModel::PostUndo

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 68 · function

```
void FStreamingLevelCollectionModel::PostUndo(bool bSuccess)
```

Передаёт управление UpdateAllLevels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает UpdateAllLevels()
```

<a id="sym-1148556"></a>

## FStreamingLevelCollectionModel::PostRedo

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 69 · function

```
void FStreamingLevelCollectionModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает PostUndo(bSuccess)
```

<a id="sym-1148557"></a>

## FStreamingLevelCollectionModel::FixupInvalidReference_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 74 · prototype

```
void FStreamingLevelCollectionModel::FixupInvalidReference_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148529)

Комментарий исходника

```
Adds an existing level; prompts for path
```

<a id="sym-1148558"></a>

## FStreamingLevelCollectionModel::RemoveInvalidSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 77 · prototype

```
void FStreamingLevelCollectionModel::RemoveInvalidSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148530)

Комментарий исходника

```
Removes selected levels from world
```

<a id="sym-1148559"></a>

## FStreamingLevelCollectionModel::CreateNewLevel_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 80 · prototype

```
void FStreamingLevelCollectionModel::CreateNewLevel_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148523)

Комментарий исходника

```
Creates a new level; prompts for level save location
```

<a id="sym-1148560"></a>

## FStreamingLevelCollectionModel::AddExistingLevel_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 83 · prototype

```
void FStreamingLevelCollectionModel::AddExistingLevel_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148524)

Комментарий исходника

```
Calls AddExistingLevel which adds an existing level; prompts for path
```

<a id="sym-1148561"></a>

## FStreamingLevelCollectionModel::AddExistingLevel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 86 · prototype

```
void FStreamingLevelCollectionModel::AddExistingLevel(bool bRemoveInvalidSelectedLevelsAfter=false)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148525)

Комментарий исходника

```
Adds an existing level; prompts for path, Returns true if a level is selected
```

<a id="sym-1148562"></a>

## FStreamingLevelCollectionModel::HandleAddExistingLevelSelected

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 89 · prototype

```
void FStreamingLevelCollectionModel::HandleAddExistingLevelSelected(const TArray<FAssetData> & SelectedAssets,bool bRemoveInvalidSelectedLevelsAfter)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148526)

Комментарий исходника

```
Handler for when a level is selected after invoking AddExistingLevel
```

<a id="sym-1148563"></a>

## FStreamingLevelCollectionModel::HandleAddExistingLevelCancelled

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 92 · prototype

```
void FStreamingLevelCollectionModel::HandleAddExistingLevelCancelled()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148527)

Комментарий исходника

```
Handler for when the level picker dialog is cancelled
```

<a id="sym-1148564"></a>

## FStreamingLevelCollectionModel::AddSelectedActorsToNewLevel_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 95 · prototype

```
void FStreamingLevelCollectionModel::AddSelectedActorsToNewLevel_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148528)

Комментарий исходника

```
Add Selected Actors to New Level; prompts for level save location
```

<a id="sym-1148565"></a>

## FStreamingLevelCollectionModel::MergeSelectedLevels_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 98 · prototype

```
void FStreamingLevelCollectionModel::MergeSelectedLevels_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148531)

Комментарий исходника

```
Merges selected levels into a new level; prompts for level save location
```

<a id="sym-1148566"></a>

## FStreamingLevelCollectionModel::SetAddedLevelStreamingClass_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 101 · prototype

```
void FStreamingLevelCollectionModel::SetAddedLevelStreamingClass_Executed(UClass * InClass)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148532)

Комментарий исходника

```
Changes the streaming method for new or added levels.
```

<a id="sym-1148567"></a>

## FStreamingLevelCollectionModel::IsNewStreamingMethodChecked

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 104 · prototype

```
bool FStreamingLevelCollectionModel::IsNewStreamingMethodChecked(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148533)

Комментарий исходника

```
Checks if the passed in streaming method is checked
```

<a id="sym-1148568"></a>

## FStreamingLevelCollectionModel::IsStreamingMethodChecked

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 107 · prototype

```
bool FStreamingLevelCollectionModel::IsStreamingMethodChecked(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148534)

Комментарий исходника

```
Checks if the passed in streaming method is the current streaming method
```

<a id="sym-1148569"></a>

## FStreamingLevelCollectionModel::AreAllSelectedLevelsRemovable

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 110 · prototype

```
bool FStreamingLevelCollectionModel::AreAllSelectedLevelsRemovable() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148535)

Комментарий исходника

```
@return	whether the selected levels are allowed to be removed from the world
```

<a id="sym-1148570"></a>

## FStreamingLevelCollectionModel::SetStreamingLevelsClass_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 113 · prototype

```
void FStreamingLevelCollectionModel::SetStreamingLevelsClass_Executed(UClass * InClass)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148536)

Комментарий исходника

```
Changes the streaming method for the selected levels.
```

<a id="sym-1148571"></a>

## FStreamingLevelCollectionModel::SelectStreamingVolumes_Executed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 116 · prototype

```
void FStreamingLevelCollectionModel::SelectStreamingVolumes_Executed()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148537)

Комментарий исходника

```
Selects the streaming volumes associated with the selected levels
```

<a id="sym-1148572"></a>

## FStreamingLevelCollectionModel::FillSetStreamingMethodSubMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 119 · prototype

```
void FStreamingLevelCollectionModel::FillSetStreamingMethodSubMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148516)

<a id="sym-1148573"></a>

## FStreamingLevelCollectionModel::FillChangeLightingScenarioSubMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 122 · prototype

```
void FStreamingLevelCollectionModel::FillChangeLightingScenarioSubMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148517)

<a id="sym-1148574"></a>

## FStreamingLevelCollectionModel::FillDefaultStreamingMethodSubMenu

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCollectionModel.h, строка 125 · prototype

```
void FStreamingLevelCollectionModel::FillDefaultStreamingMethodSubMenu(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148519)

<a id="sym-1148575"></a>

## FStreamingLevelCustomization::FStreamingLevelCustomization

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 30 · function

```
FStreamingLevelCustomization::FStreamingLevelCustomization()
```

AST · строки 30–33

```
31 Инициализирует — : bSliderMovement(false)
32 Пустое тело функции.
```

<a id="sym-1148576"></a>

## FStreamingLevelCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 35 · function

```
TSharedRef<IDetailCustomization> FStreamingLevelCustomization::MakeInstance(TSharedRef<FStreamingLevelCollectionModel> InWorldModel)
```

AST · строки 35–40

```
37 Объявляет — TSharedRef<FStreamingLevelCustomization> Instance = MakeShareable(new FStreamingLevelCustomization());
38 Записывает в Instance->WorldModel значение InWorldModel
39 Возвращает Instance
```

<a id="sym-1148577"></a>

## FStreamingLevelCustomization::CustomizeDetails

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 42 · function

```
void FStreamingLevelCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 42–140

```
44 Объявляет — IDetailCategoryBuilder& LevelStreamingCategory = DetailLayoutBuilder.EditCategory("LevelStreaming");
47 Объявляет — TSharedPtr<IPropertyHandle> LevelTransformProperty = DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULevelStreaming, LevelTransform));
48 Вызывает DetailLayoutBuilder.HideProperty(LevelTransformProperty)
49 Записывает в LevelPositionProperty значение LevelTransformProperty->GetChildHandle("Translation")
50 Записывает в LevelRotationProperty значение LevelTransformProperty->GetChildHandle("Rotation")
53 Операция — LevelStreamingCategory.AddCustomRow(LOCTEXT("Position", "Position")) .CopyAction(CreateCopyAction(ELevelTransformField::Location)) .PasteAction(CreatePasteAction(ELevelTransformField::Location)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Position", "Position")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(500) [ SNew(SNumericVectorInputBox<FVector::FReal>) .IsEnabled(this, &FStreamingLevelCustomization::LevelEditTextTransformAllowed) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .bColorAxisLabels(true) .AllowSpin(false) .X(this, &FStreamingLevelCustomization::OnGetLevelPosition, 0) .Y(this, &FStreamingLevelCustomization::OnGetLevelPosition, 1) .Z(this, &FStreamingLevelCustomization::OnGetLevelPosition, 2) .OnXCommitted(this, &FStreamingLevelCustomization::OnSetLevelPosition, 0) .OnYCommitted(this, &FStreamingLevelCustomization::OnSetLevelPosition, 1) .OnZCommitted(this, &FStreamingLevelCustomization::OnSetLevelPosition, 2) ]
80 Операция — LevelStreamingCategory.AddCustomRow(LOCTEXT("Rotation", "Rotation")) .CopyAction(CreateCopyAction(ELevelTransformField::Rotation)) .PasteAction(CreatePasteAction(ELevelTransformField::Rotation)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Rotation", "Rotation")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(500) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0,2,0,2) [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &FStreamingLevelCustomization::LevelEditTextTransformAllowed) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .AllowSpin(true) .MinValue(0) .MaxValue(360 - 1) .MinSliderValue(0) .MaxSliderValue(360 - 1) .Value(this, &FStreamingLevelCustomization::GetLevelRotation) .OnValueChanged(this, &FStreamingLevelCustomization::OnChangedLevelRotation) .OnValueCommitted(this, &FStreamingLevelCustomization::OnSetLevelRotation) .OnBeginSliderMovement(this, &FStreamingLevelCustomization::OnBeginLevelRotationSlider) .OnEndSliderMovement(this, &FStreamingLevelCustomization::OnEndLevelRotationSlider) .LabelPadding(0) .Label() [ SNumericEntryBox<float>::BuildLabel(LOCTEXT("LevelRotation_Label", "Yaw"), FLinearColor::White, SNumericEntryBox<int32>::BlueLabelBackgroundColor) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( SButton ) .Text(LOCTEXT("EditLevelTransform", "Viewport Edit")) .ToolTipText(LOCTEXT("EditLevelToolTip", "Edit level transform in viewport.")) .OnClicked(this, &FStreamingLevelCustomization::OnEditLevelClicked) .IsEnabled(this, &FStreamingLevelCustomization::LevelViewportTransformAllowed) .ContentPadding(1) ] ]
132 Объявляет — TSharedRef<IPropertyHandle> EditorStreamingVolumesProperty = DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULevelStreaming, EditorStreamingVolumes));
133 Объявляет — const bool bGenerateHeader = true;
134 Объявляет — const bool bDisplayResetToDefault = false;
135 Объявляет — TSharedRef<FDetailArrayBuilder> EditorStreamingVolumesBuilder = MakeShareable(new FDetailArrayBuilder(EditorStreamingVolumesProperty, bGenerateHeader, bDisplayResetToDefault));
136 Вызывает EditorStreamingVolumesBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FStreamingLevelCustomization::OnGenerateElementForEditorStreamingVolume))
138 Объявляет — const bool bForAdvanced = false;
139 Вызывает LevelStreamingCategory.AddCustomBuilder(EditorStreamingVolumesBuilder, bForAdvanced)
```

<a id="sym-1148578"></a>

## FStreamingLevelCustomization::OnGenerateElementForEditorStreamingVolume

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 142 · function

```
void FStreamingLevelCustomization::OnGenerateElementForEditorStreamingVolume(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 142–166

```
144 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(ElementProperty);
145 Объявляет — TSharedPtr<SWidget> NameWidget;
146 Объявляет — TSharedPtr<SWidget> ValueWidget;
147 Объявляет — FDetailWidgetRow Row;
148 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
150 Операция — PropertyRow.CustomWidget() .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(ElementProperty) .AllowedClass(ALevelStreamingVolume::StaticClass()) .OnShouldSetAsset(this, &FStreamingLevelCustomization::OnShouldSetEditorStreamingVolume, ElementProperty) ]
```

<a id="sym-1148579"></a>

## FStreamingLevelCustomization::OnShouldSetEditorStreamingVolume

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 168 · function

```
bool FStreamingLevelCustomization::OnShouldSetEditorStreamingVolume(const FAssetData & AssetData,TSharedRef<IPropertyHandle> ElementProperty) const
```

AST · строки 168–225

```
170 Объявляет — ALevelStreamingVolume* Volume = Cast<ALevelStreamingVolume>(AssetData.GetAsset());
172 Если (Volume != nullptr)
175   Объявляет — bool bIsUnique = true;
176   Объявляет — TSharedPtr<IPropertyHandle> ParentProperty = ElementProperty->GetParentHandle();
177   Объявляет — TSharedPtr<IPropertyHandleArray> ParentPropertyAsArray = ParentProperty.IsValid() ? ParentProperty->AsArray() : nullptr;
178   Если (ParentPropertyAsArray.IsValid())
180     Объявляет — int32 Index = ElementProperty->GetIndexInArray();
181     Вызывает check(Index != INDEX_NONE)
183     Объявляет — uint32 NumItems = 0;
184     Вызывает ensure(ParentPropertyAsArray->GetNumElements(NumItems) == FPropertyAccess::Success)
186     Цикл — for (uint32 ElementIndex = 0; ElementIndex < NumItems; ElementIndex++)
188       Если (ElementIndex != Index)
190         Объявляет — TSharedRef<IPropertyHandle> ElementToCompare = ParentPropertyAsArray->GetElement(ElementIndex);
191         Объявляет — UObject* ElementValue = nullptr;
192         Вызывает ensure(ElementToCompare->GetValue(ElementValue) == FPropertyAccess::Success)
193         Если (ElementValue == Volume)
195           Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("DuplicateVolume", "This volume is already in the list."))
199           Записывает в bIsUnique значение false
200           Выходит из ближайшего цикла или switch — break;
207   Объявляет — bool bIsInPersistentLevel = Volume->IsInPersistentLevel();
209   Если (!bIsInPersistentLevel)
211     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("VolumeMustBeInPersistentLevel", "Cannot add a Level Streaming Volume which is not in the persistent level."))
216   Возвращает bIsInPersistentLevel && bIsUnique
218 Иначе
218   Если (!AssetData.IsValid())
221     Возвращает true
224 Возвращает false
```

<a id="sym-1148580"></a>

## FStreamingLevelCustomization::OnCopy

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 227 · function

```
void FStreamingLevelCustomization::OnCopy(ELevelTransformField::Type TransformField)
```

AST · строки 227–247

```
230 Объявляет — FString CopyStr;
231 Выбор ветви — switch (TransformField)
233   Ветка ELevelTransformField::Location
234     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), OnGetLevelPosition(0).GetValue(), OnGetLevelPosition(1).GetValue(), OnGetLevelPosition(2).GetValue())
235     Выходит из ближайшего цикла или switch — break;
236   Ветка ELevelTransformField::Rotation
237     Записывает в CopyStr значение FString::Printf(TEXT("(Pitch=%f,Yaw=%f,Roll=%f)"), 0.0f, (float)GetLevelRotation().GetValue(), 0.0f)
238     Выходит из ближайшего цикла или switch — break;
239   Ветка default
240     Выходит из ближайшего цикла или switch — break;
243 Если (!CopyStr.IsEmpty())
245   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1148581"></a>

## FStreamingLevelCustomization::OnPaste

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 249 · function

```
void FStreamingLevelCustomization::OnPaste(ELevelTransformField::Type TransformField)
```

AST · строки 249–282

```
251 Объявляет — FString PastedText;
252 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
254 Выбор ветви — switch (TransformField)
256   Ветка ELevelTransformField::Location
258     Объявляет — FVector Location;
259     Если (Location.InitFromString(PastedText))
261       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteLocation", "Paste Location"));
262       Вызывает OnSetLevelPosition(Location)
265     Выходит из ближайшего цикла или switch — break;
266   Ветка ELevelTransformField::Rotation
268     Объявляет — FRotator Rotation;
269     Вызывает PastedText.ReplaceInline(TEXT("Pitch="), TEXT("P="))
270     Вызывает PastedText.ReplaceInline(TEXT("Yaw="), TEXT("Y="))
271     Вызывает PastedText.ReplaceInline(TEXT("Roll="), TEXT("R="))
272     Если (Rotation.InitFromString(PastedText))
274       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteRotation", "Paste Rotation"));
275       Вызывает OnSetLevelRotation(Rotation.Yaw, ETextCommit::OnEnter)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1148582"></a>

## FStreamingLevelCustomization::CreateCopyAction

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 284 · function

```
FUIAction FStreamingLevelCustomization::CreateCopyAction(ELevelTransformField::Type TransformField) const
```

AST · строки 284–291

```
286 Возвращает FUIAction ( FExecuteAction::CreateSP(const_cast<FStreamingLevelCustomization*>(this), &FStreamingLevelCustomization::OnCopy, TransformField) )
```

<a id="sym-1148583"></a>

## FStreamingLevelCustomization::CreatePasteAction

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 293 · function

```
FUIAction FStreamingLevelCustomization::CreatePasteAction(ELevelTransformField::Type TransformField) const
```

AST · строки 293–297

```
295 Возвращает FUIAction(FExecuteAction::CreateSP(const_cast<FStreamingLevelCustomization*>(this), &FStreamingLevelCustomization::OnPaste, TransformField))
```

<a id="sym-1148584"></a>

## FStreamingLevelCustomization::OnSetLevelPosition

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 299 · function

```
void FStreamingLevelCustomization::OnSetLevelPosition(FVector::FReal NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

AST · строки 299–325

```
301 Если (CommitInfo == ETextCommit::Default)
303   Завершает вызов без значения
305 Объявляет — TSharedPtr<FStreamingLevelCollectionModel> CollectionModel = WorldModel.Pin();
306 Если (CollectionModel.IsValid())
308   Объявляет — FLevelModelList SelectedLevels = CollectionModel->GetSelectedLevels();
309   Цикл — for (auto It = SelectedLevels.CreateIterator(); It; ++It)
311     Объявляет — TSharedPtr<FStreamingLevelModel> LevelModel = StaticCastSharedPtr<FStreamingLevelModel>(*It);
312     Если (LevelModel->IsEditable() && LevelModel->GetLevelStreaming().IsValid())
314       Объявляет — ULevelStreaming* LevelStreaming = LevelModel->GetLevelStreaming().Get();
316       Объявляет — FTransform LevelTransform = LevelStreaming->LevelTransform;
317       Объявляет — FVector LevelTranslation = LevelTransform.GetTranslation();
318       Записывает в LevelTranslation[Axis] значение NewValue
319       Вызывает LevelTransform.SetTranslation(LevelTranslation)
321       Вызывает FLevelUtils::SetEditorTransform(LevelStreaming, LevelTransform)
```

<a id="sym-1148585"></a>

## FStreamingLevelCustomization::OnSetLevelPosition

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 327 · function

```
void FStreamingLevelCustomization::OnSetLevelPosition(FVector NewValue)
```

AST · строки 327–347

```
329 Объявляет — TSharedPtr<FStreamingLevelCollectionModel> CollectionModel = WorldModel.Pin();
330 Если (CollectionModel.IsValid())
332   Объявляет — FLevelModelList SelectedLevels = CollectionModel->GetSelectedLevels();
333   Цикл — for (auto It = SelectedLevels.CreateIterator(); It; ++It)
335     Объявляет — TSharedPtr<FStreamingLevelModel> LevelModel = StaticCastSharedPtr<FStreamingLevelModel>(*It);
336     Если (LevelModel->IsEditable() && LevelModel->GetLevelStreaming().IsValid())
338       Объявляет — ULevelStreaming* LevelStreaming = LevelModel->GetLevelStreaming().Get();
340       Объявляет — FTransform LevelTransform = LevelStreaming->LevelTransform;
341       Вызывает LevelTransform.SetTranslation(NewValue)
343       Вызывает FLevelUtils::SetEditorTransform(LevelStreaming, LevelTransform)
```

<a id="sym-1148586"></a>

## FStreamingLevelCustomization::OnGetLevelPosition

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 349 · function

```
TOptional<FVector::FReal> FStreamingLevelCustomization::OnGetLevelPosition(int32 Axis) const
```

AST · строки 349–358

```
351 Объявляет — FVector::FReal AxisVal = 0.f;
352 Если (LevelPositionProperty->GetChildHandle(Axis)->GetValue(AxisVal) == FPropertyAccess::Success)
354   Возвращает AxisVal
357 Возвращает TOptional<FVector::FReal>()
```

<a id="sym-1148587"></a>

## FStreamingLevelCustomization::OnChangedLevelRotation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 360 · function

```
void FStreamingLevelCustomization::OnChangedLevelRotation(int32 NewValue)
```

Выполняет присваивание CachedYawValue из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–363

```
362 Записывает в CachedYawValue значение NewValue
```

<a id="sym-1148588"></a>

## FStreamingLevelCustomization::OnSetLevelRotation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 365 · function

```
void FStreamingLevelCustomization::OnSetLevelRotation(int32 NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 365–395

```
367 Записывает в CachedYawValue значение NewValue
368 Если (CommitInfo == ETextCommit::Default)
370   Завершает вызов без значения
374 Объявляет — TSharedPtr<FStreamingLevelCollectionModel> CollectionModel = WorldModel.Pin();
375 Если (CollectionModel.IsValid())
377   Объявляет — FQuat NewRotation = FRotator(0.f, (float)CachedYawValue.GetValue(), 0.f).Quaternion();
379   Объявляет — FLevelModelList SelectedLevels = CollectionModel->GetSelectedLevels();
380   Цикл — for (auto It = SelectedLevels.CreateIterator(); It; ++It)
382     Объявляет — TSharedPtr<FStreamingLevelModel> LevelModel = StaticCastSharedPtr<FStreamingLevelModel>(*It);
383     Если (LevelModel->IsEditable() && LevelModel->GetLevelStreaming().IsValid())
385       Объявляет — ULevelStreaming* LevelStreaming = LevelModel->GetLevelStreaming().Get();
386       Объявляет — FTransform LevelTransform = LevelStreaming->LevelTransform;
387       Если (LevelTransform.GetRotation() != NewRotation)
389         Вызывает LevelTransform.SetRotation(NewRotation)
390         Вызывает FLevelUtils::SetEditorTransform(LevelStreaming, LevelTransform)
```

<a id="sym-1148589"></a>

## FStreamingLevelCustomization::OnBeginLevelRotationSlider

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 397 · function

```
void FStreamingLevelCustomization::OnBeginLevelRotationSlider()
```

AST · строки 397–401

```
399 Записывает в CachedYawValue значение GetLevelRotation()
400 Записывает в bSliderMovement значение true
```

<a id="sym-1148590"></a>

## FStreamingLevelCustomization::OnEndLevelRotationSlider

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 403 · function

```
void FStreamingLevelCustomization::OnEndLevelRotationSlider(int32 NewValue)
```

Выполняет присваивание bSliderMovement из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–406

```
405 Записывает в bSliderMovement значение false
```

<a id="sym-1148591"></a>

## FStreamingLevelCustomization::GetLevelRotation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 408 · function

```
TOptional<int32> FStreamingLevelCustomization::GetLevelRotation() const
```

AST · строки 408–424

```
410 Если (bSliderMovement)
412   Возвращает CachedYawValue
416 Объявляет — FQuat RotQ;
417 Если (LevelRotationProperty->GetValue(RotQ) == FPropertyAccess::Success)
419   Объявляет — int32 YawValue = FMath::RoundToInt(RotQ.Rotator().Yaw);
420   Возвращает YawValue < 0 ? (YawValue + 360) : YawValue
423 Возвращает TOptional<int32>()
```

<a id="sym-1148592"></a>

## FStreamingLevelCustomization::LevelViewportTransformAllowed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 426 · function

```
bool FStreamingLevelCustomization::LevelViewportTransformAllowed() const
```

AST · строки 426–436

```
428 Объявляет — TSharedPtr<FStreamingLevelCollectionModel> CollectionModel = WorldModel.Pin();
429 Если (CollectionModel.IsValid() && CollectionModel->IsOneLevelSelected())
431   Объявляет — auto SelectedLevel = CollectionModel->GetSelectedLevels()[0];
432   Возвращает SelectedLevel->IsEditable() && SelectedLevel->IsVisibleInEditor()
435 Возвращает false
```

<a id="sym-1148593"></a>

## FStreamingLevelCustomization::LevelEditTextTransformAllowed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 438 · function

```
bool FStreamingLevelCustomization::LevelEditTextTransformAllowed() const
```

AST · строки 438–459

```
440 Объявляет — TSharedPtr<FStreamingLevelCollectionModel> CollectionModel = WorldModel.Pin();
441 Если (!CollectionModel.IsValid() || !CollectionModel->AreAnySelectedLevelsEditable())
443   Возвращает false
446 Объявляет — auto LevelModel = StaticCastSharedPtr<FStreamingLevelModel>(CollectionModel->GetSelectedLevels()[0]);
447 Объявляет — ULevelStreaming* LevelStreaming = LevelModel->GetLevelStreaming().Get();
449 Объявляет — auto* ActiveMode = static_cast<FStreamingLevelEdMode*>( GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_StreamingLevel) );
453 Если (ActiveMode && ActiveMode->IsEditing(LevelStreaming) == true)
455   Возвращает false
458 Возвращает CollectionModel->AreAnySelectedLevelsEditable()
```

<a id="sym-1148594"></a>

## FStreamingLevelCustomization::OnEditLevelClicked

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.cpp, строка 461 · function

```
FReply FStreamingLevelCustomization::OnEditLevelClicked()
```

AST · строки 461–499

```
463 Объявляет — TSharedPtr<FStreamingLevelCollectionModel> CollectionModel = WorldModel.Pin();
464 Если (!CollectionModel.IsValid() || !CollectionModel->AreAnySelectedLevelsEditable())
466   Возвращает FReply::Handled()
469 Объявляет — auto LevelModel = StaticCastSharedPtr<FStreamingLevelModel>(CollectionModel->GetSelectedLevels()[0]);
470 Объявляет — ULevelStreaming* LevelStreaming = LevelModel->GetLevelStreaming().Get();
472 Если (!LevelStreaming)
474   Возвращает FReply::Handled()
477 Если (!GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_StreamingLevel))
480   Вызывает GLevelEditorModeTools().ActivateMode(FBuiltinEditorModes::EM_StreamingLevel)
483 Объявляет — auto* ActiveMode = GLevelEditorModeTools().GetActiveModeTyped<FStreamingLevelEdMode>(FBuiltinEditorModes::EM_StreamingLevel);
484 Вызывает check(ActiveMode != NULL)
486 Если (ActiveMode->IsEditing(LevelStreaming) == true)
489   Вызывает GLevelEditorModeTools().DeactivateMode(FBuiltinEditorModes::EM_StreamingLevel)
492 Иначе
495   Вызывает ActiveMode->SetLevel(LevelStreaming)
498 Возвращает FReply::Handled()
```

<a id="sym-1148595"></a>

## FStreamingLevelCustomization::MakeInstance

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FStreamingLevelCustomization::MakeInstance(TSharedRef<FStreamingLevelCollectionModel> InWorldData)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148576)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1148596"></a>

## FStreamingLevelCustomization::CustomizeDetails

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 31 · prototype

```
void FStreamingLevelCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148577)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1148597"></a>

## FStreamingLevelCustomization::FStreamingLevelCustomization

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 35 · prototype

```
FStreamingLevelCustomization::FStreamingLevelCustomization()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148575)

<a id="sym-1148598"></a>

## FStreamingLevelCustomization::OnSetLevelPosition

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 44 · prototype

```
void FStreamingLevelCustomization::OnSetLevelPosition(FVector::FReal NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148584)

Комментарий исходника

```
Called by the Editor Level Transform column, to set the new values.

@param NewValue		The new value entered.
@param CommitInfo	The way in which the value was committed, currently ignored, we always use the new value.
@param Axis			The axis being edited.
```

<a id="sym-1148599"></a>

## FStreamingLevelCustomization::OnSetLevelPosition

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 51 · prototype

```
void FStreamingLevelCustomization::OnSetLevelPosition(FVector NewValue)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148585)

Комментарий исходника

```
Called by the Editor Level Transform column, to set the new values.

@param NewValue		The new value entered.
```

<a id="sym-1148600"></a>

## FStreamingLevelCustomization::OnGetLevelPosition

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 60 · prototype

```
TOptional<FVector::FReal> FStreamingLevelCustomization::OnGetLevelPosition(int32 Axis) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148586)

Комментарий исходника

```
Called by the Editor Level Transform column, to get the current values.

@param Axis		The axis to return the value for.

@return			The current value of the translation for given axis.
```

<a id="sym-1148601"></a>

## FStreamingLevelCustomization::OnChangedLevelRotation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 67 · prototype

```
void FStreamingLevelCustomization::OnChangedLevelRotation(int32 NewValue)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148587)

Комментарий исходника

```
Called by the Editor Level Rotation column, to update the displayed value as we spin

@param NewValue		The new value entered.
```

<a id="sym-1148602"></a>

## FStreamingLevelCustomization::OnSetLevelRotation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 75 · prototype

```
void FStreamingLevelCustomization::OnSetLevelRotation(int32 NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148588)

Комментарий исходника

```
Called by the Editor Level Rotation column, to set the new values.

@param NewValue		The new value entered.
@param CommitInfo	How the value was set.
```

<a id="sym-1148603"></a>

## FStreamingLevelCustomization::OnBeginLevelRotationSlider

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 80 · prototype

```
void FStreamingLevelCustomization::OnBeginLevelRotationSlider()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148589)

Комментарий исходника

```
Called by the Editor Level Rotation column, to set weve started spinning the value.
```

<a id="sym-1148604"></a>

## FStreamingLevelCustomization::OnEndLevelRotationSlider

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 87 · prototype

```
void FStreamingLevelCustomization::OnEndLevelRotationSlider(int32 NewValue)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148590)

Комментарий исходника

```
Called by the Editor Level Rotation column, to set weve stopped spinning the value.

@param NewValue		The new value entered.
```

<a id="sym-1148605"></a>

## FStreamingLevelCustomization::GetLevelRotation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 94 · prototype

```
TOptional<int32> FStreamingLevelCustomization::GetLevelRotation() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148591)

Комментарий исходника

```
Called by the Editor Level Transform column, to get the current values.

@return			The current value of the Level Yaw.
```

<a id="sym-1148606"></a>

## FStreamingLevelCustomization::LevelViewportTransformAllowed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 97 · prototype

```
bool FStreamingLevelCustomization::LevelViewportTransformAllowed() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148592)

Комментарий исходника

```
@return Whether we can edit level transform in a viewport
```

<a id="sym-1148607"></a>

## FStreamingLevelCustomization::LevelEditTextTransformAllowed

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 100 · prototype

```
bool FStreamingLevelCustomization::LevelEditTextTransformAllowed() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148593)

Комментарий исходника

```
@return Whether we can edit level transform through property editor text fields
```

<a id="sym-1148608"></a>

## FStreamingLevelCustomization::OnEditLevelClicked

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 103 · prototype

```
FReply FStreamingLevelCustomization::OnEditLevelClicked()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148594)

Комментарий исходника

```
Handle for edit level transform button
```

<a id="sym-1148609"></a>

## FStreamingLevelCustomization::OnGenerateElementForEditorStreamingVolume

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 106 · prototype

```
void FStreamingLevelCustomization::OnGenerateElementForEditorStreamingVolume(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148578)

Комментарий исходника

```
Generate custom widget for the EditorStreamingVolumes array customization
```

<a id="sym-1148610"></a>

## FStreamingLevelCustomization::OnShouldSetEditorStreamingVolume

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 109 · prototype

```
bool FStreamingLevelCustomization::OnShouldSetEditorStreamingVolume(const FAssetData & AssetData,TSharedRef<IPropertyHandle> ElementProperty) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148579)

Комментарий исходника

```
Called to determine whether the selected streaming volume can be set or not
```

<a id="sym-1148611"></a>

## FStreamingLevelCustomization::OnCopy

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 114 · prototype

```
void FStreamingLevelCustomization::OnCopy(ELevelTransformField::Type TransformField)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148580)

Комментарий исходника

```
Copies the specified transform field to the clipboard
```

<a id="sym-1148612"></a>

## FStreamingLevelCustomization::OnPaste

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 119 · prototype

```
void FStreamingLevelCustomization::OnPaste(ELevelTransformField::Type TransformField)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148581)

Комментарий исходника

```
Pastes the specified transform field from the clipboard
```

<a id="sym-1148613"></a>

## FStreamingLevelCustomization::CreateCopyAction

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 124 · prototype

```
FUIAction FStreamingLevelCustomization::CreateCopyAction(ELevelTransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148582)

Комментарий исходника

```
Creates a UI action for copying a specified transform field
```

<a id="sym-1148614"></a>

## FStreamingLevelCustomization::CreatePasteAction

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelCustomization.h, строка 129 · prototype

```
FUIAction FStreamingLevelCustomization::CreatePasteAction(ELevelTransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148583)

Комментарий исходника

```
Creates a UI action for pasting a specified transform field
```

<a id="sym-1148615"></a>

## FStreamingLevelEdMode::FStreamingLevelEdMode

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 15 · function

```
FStreamingLevelEdMode::FStreamingLevelEdMode()
```

AST · строки 15–22

```
16 Инициализирует — : FEdMode()
18 Объявляет — UMaterial* GizmoMaterial = (UMaterial*)StaticLoadObject( UMaterial::StaticClass(),NULL,TEXT("/Engine/EditorMaterials/LevelTransformMaterial.LevelTransformMaterial") );
19 Записывает в BoxMaterial значение UMaterialInstanceDynamic::Create( GizmoMaterial, NULL )
21 Записывает в bIsTracking значение false
```

<a id="sym-1148616"></a>

## FStreamingLevelEdMode::~FStreamingLevelEdMode

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 25 · function

```
FStreamingLevelEdMode::~FStreamingLevelEdMode()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-1148617"></a>

## FStreamingLevelEdMode::AddReferencedObjects

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 30 · function

```
void FStreamingLevelEdMode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 30–36

```
33 Вызывает FEdMode::AddReferencedObjects( Collector )
35 Вызывает Collector.AddReferencedObject(BoxMaterial)
```

<a id="sym-1148618"></a>

## FStreamingLevelEdMode::GetWidgetAxisToDraw

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 38 · function

```
EAxisList::Type FStreamingLevelEdMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 38–51

```
40 Выбор ветви — switch(InWidgetMode)
42   Ветка UE::Widget::WM_Translate
43     Возвращает EAxisList::XYZ
44   Ветка UE::Widget::WM_Rotate
45     Возвращает EAxisList::Z
46   Ветка UE::Widget::WM_Scale
47     Возвращает EAxisList::None
48   Ветка default
49     Возвращает EAxisList::None
```

<a id="sym-1148619"></a>

## FStreamingLevelEdMode::ShouldDrawWidget

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 53 · function

```
bool FStreamingLevelEdMode::ShouldDrawWidget() const
```

Возвращает результат SelectedLevel.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает SelectedLevel.IsValid()
```

<a id="sym-1148620"></a>

## FStreamingLevelEdMode::UsesTransformWidget

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 58 · function

```
bool FStreamingLevelEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 58–65

```
60 Если ( CheckMode == UE::Widget::EWidgetMode::WM_Scale )
62   Возвращает false
64 Возвращает true
```

<a id="sym-1148621"></a>

## FStreamingLevelEdMode::GetWidgetLocation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 67 · function

```
FVector FStreamingLevelEdMode::GetWidgetLocation() const
```

AST · строки 67–74

```
69 Если (SelectedLevel.IsValid())
71   Возвращает LevelTransform.GetTranslation()
73 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-1148622"></a>

## FStreamingLevelEdMode::SetLevel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 76 · function

```
void FStreamingLevelEdMode::SetLevel(ULevelStreaming * LevelStream)
```

AST · строки 76–110

```
78 Если ( SelectedLevel.IsValid() && SelectedLevel.Get() != LevelStream )
81   Вызывает ApplyPostEditMove()
84 Записывает в SelectedLevel значение LevelStream
85 Записывает в bIsDirty значение false
86 Если ( SelectedLevel.IsValid() )
88   Записывает в LevelTransform значение SelectedLevel->LevelTransform
89   Объявляет — ULevel* Level = SelectedLevel->GetLoadedLevel();
93   Записывает в LevelBounds значение FBox(ForceInit)
95   Если ( Level )
97     Цикл — for( int32 ActorIndex=0; ActorIndex< Level->Actors.Num(); ActorIndex++ )
99       Объявляет — AActor* Actor = Level->Actors[ActorIndex];
102       Если ( Actor && FActorEditorUtils::IsABuilderBrush(Actor) == false && Level->GetWorldSettings() != Actor )
104         Обновляет LevelBounds операцией += с Actor->GetComponentsBoundingBox()
109 Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1148623"></a>

## FStreamingLevelEdMode::InputDelta

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 112 · function

```
bool FStreamingLevelEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 112–128

```
115 Если (InViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
117   Объявляет — FVector Translation = LevelTransform.GetTranslation();
118   Обновляет Translation операцией += с InDrag
119   Вызывает LevelTransform.SetTranslation( Translation )
121   Объявляет — FRotator Rot = LevelTransform.GetRotation().Rotator();
122   Обновляет Rot операцией += с InRot
123   Вызывает LevelTransform.SetRotation( Rot.Quaternion() )
124   Возвращает true
127 Возвращает false
```

<a id="sym-1148624"></a>

## FStreamingLevelEdMode::Render

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 130 · function

```
void FStreamingLevelEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 130–149

```
132 Вызывает FEdMode::Render( View, Viewport, PDI )
134 Если ( SelectedLevel.IsValid() )
136   Если ( !bIsTracking && !LevelTransform.Equals( SelectedLevel->LevelTransform ) )
139     Обновляет LevelBounds.Min операцией -= с ( LevelTransform.GetLocation() - SelectedLevel->LevelTransform.GetLocation() )
140     Обновляет LevelBounds.Max операцией -= с ( LevelTransform.GetLocation() - SelectedLevel->LevelTransform.GetLocation() )
141     Записывает в LevelTransform значение SelectedLevel->LevelTransform
144   Объявляет — FTransform BoxTransform = LevelTransform;
145   Объявляет — FVector BoxLocation = ( LevelBounds.GetCenter() ) + ( LevelTransform.GetLocation() - SelectedLevel->LevelTransform.GetLocation() );
146   Вызывает BoxTransform.SetLocation( BoxLocation )
147   Вызывает DrawBox( PDI, BoxTransform.ToMatrixWithScale(), LevelBounds.GetExtent(), BoxMaterial->GetRenderProxy(), SDPG_World )
```

<a id="sym-1148625"></a>

## FStreamingLevelEdMode::StartTracking

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 151 · function

```
bool FStreamingLevelEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 151–155

```
153 Записывает в bIsTracking значение true
154 Возвращает true
```

<a id="sym-1148626"></a>

## FStreamingLevelEdMode::EndTracking

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 157 · function

```
bool FStreamingLevelEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 157–171

```
159 Записывает в bIsTracking значение false
160 Если ( SelectedLevel.IsValid() && !LevelTransform.Equals( SelectedLevel->LevelTransform ) )
162   Записывает в bIsDirty значение true
164   Обновляет LevelBounds.Min операцией += с ( LevelTransform.GetLocation() - SelectedLevel->LevelTransform.GetLocation() )
165   Обновляет LevelBounds.Max операцией += с ( LevelTransform.GetLocation() - SelectedLevel->LevelTransform.GetLocation() )
168   Вызывает FLevelUtils::SetEditorTransform( SelectedLevel.Get(), LevelTransform, false )
170 Возвращает true
```

<a id="sym-1148627"></a>

## FStreamingLevelEdMode::Enter

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 173 · function

```
void FStreamingLevelEdMode::Enter()
```

AST · строки 173–177

```
175 Вызывает FEdMode::Enter()
176 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddSP(this, &FStreamingLevelEdMode::OnLevelRemovedFromWorld)
```

<a id="sym-1148628"></a>

## FStreamingLevelEdMode::Exit

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 179 · function

```
void FStreamingLevelEdMode::Exit()
```

AST · строки 179–185

```
181 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
182 Вызывает ApplyPostEditMove()
183 Записывает в SelectedLevel значение NULL
184 Вызывает FEdMode::Exit()
```

<a id="sym-1148629"></a>

## FStreamingLevelEdMode::ApplyPostEditMove

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 187 · function

```
void FStreamingLevelEdMode::ApplyPostEditMove()
```

AST · строки 187–198

```
189 Если ( SelectedLevel.IsValid() && bIsDirty )
191   Объявляет — ULevel* LoadedLevel = SelectedLevel->GetLoadedLevel();
192   Если ( LoadedLevel != NULL )
194     Вызывает FLevelUtils::ApplyPostEditMove(LoadedLevel)
195     Записывает в bIsDirty значение false
```

<a id="sym-1148630"></a>

## FStreamingLevelEdMode::IsEditing

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 200 · function

```
bool FStreamingLevelEdMode::IsEditing(ULevelStreaming * Level)
```

AST · строки 200–203

```
202 Возвращает Level == SelectedLevel.Get()
```

<a id="sym-1148631"></a>

## FStreamingLevelEdMode::IsSnapRotationEnabled

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 205 · function

```
bool FStreamingLevelEdMode::IsSnapRotationEnabled()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–208

```
207 Возвращает true
```

<a id="sym-1148632"></a>

## FStreamingLevelEdMode::SnapRotatorToGridOverride

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 210 · function

```
bool FStreamingLevelEdMode::SnapRotatorToGridOverride(FRotator & Rotation)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–214

```
213 Возвращает true
```

<a id="sym-1148633"></a>

## FStreamingLevelEdMode::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.cpp, строка 216 · function

```
void FStreamingLevelEdMode::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 216–226

```
218 Если (SelectedLevel.IsValid())
220   Если (SelectedLevel->GetLoadedLevel() == InLevel)
222     Записывает в SelectedLevel значение NULL
223     Вызывает Exit()
```

<a id="sym-1148634"></a>

## FStreamingLevelEdMode::FStreamingLevelEdMode

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 20 · prototype

```
FStreamingLevelEdMode::FStreamingLevelEdMode()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148615)

Комментарий исходника

```
Constructor
```

<a id="sym-1148635"></a>

## FStreamingLevelEdMode::~FStreamingLevelEdMode

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 23 · prototype

```
FStreamingLevelEdMode::~FStreamingLevelEdMode()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148616)

Комментарий исходника

```
Destructor
```

<a id="sym-1148636"></a>

## FStreamingLevelEdMode::Enter

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 26 · prototype

```
void FStreamingLevelEdMode::Enter()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148627)

Комментарий исходника

```
Begin FEdMode
```

<a id="sym-1148637"></a>

## FStreamingLevelEdMode::Exit

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 27 · prototype

```
void FStreamingLevelEdMode::Exit()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148628)

<a id="sym-1148638"></a>

## FStreamingLevelEdMode::AddReferencedObjects

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 29 · prototype

```
void FStreamingLevelEdMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148617)

<a id="sym-1148639"></a>

## FStreamingLevelEdMode::GetWidgetAxisToDraw

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 31 · prototype

```
EAxisList::Type FStreamingLevelEdMode::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148618)

<a id="sym-1148640"></a>

## FStreamingLevelEdMode::ShouldDrawWidget

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 33 · prototype

```
bool FStreamingLevelEdMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148619)

<a id="sym-1148641"></a>

## FStreamingLevelEdMode::UsesTransformWidget

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 35 · prototype

```
bool FStreamingLevelEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148620)

<a id="sym-1148642"></a>

## FStreamingLevelEdMode::GetWidgetLocation

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 37 · prototype

```
FVector FStreamingLevelEdMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148621)

<a id="sym-1148643"></a>

## FStreamingLevelEdMode::AllowWidgetMove

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 39 · function

```
bool FStreamingLevelEdMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1148644"></a>

## FStreamingLevelEdMode::InputDelta

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 41 · prototype

```
bool FStreamingLevelEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148623)

<a id="sym-1148645"></a>

## FStreamingLevelEdMode::Render

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 43 · prototype

```
void FStreamingLevelEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148624)

<a id="sym-1148646"></a>

## FStreamingLevelEdMode::StartTracking

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 45 · prototype

```
bool FStreamingLevelEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148625)

<a id="sym-1148647"></a>

## FStreamingLevelEdMode::EndTracking

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 47 · prototype

```
bool FStreamingLevelEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148626)

<a id="sym-1148648"></a>

## FStreamingLevelEdMode::IsSnapRotationEnabled

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 49 · prototype

```
bool FStreamingLevelEdMode::IsSnapRotationEnabled()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148631)

<a id="sym-1148649"></a>

## FStreamingLevelEdMode::SnapRotatorToGridOverride

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 51 · prototype

```
bool FStreamingLevelEdMode::SnapRotatorToGridOverride(FRotator & Rotation)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148632)

<a id="sym-1148650"></a>

## FStreamingLevelEdMode::SetLevel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 56 · prototype

```
void FStreamingLevelEdMode::SetLevel(ULevelStreaming * Level)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148622)

Комментарий исходника

```
Sets the level we will be transforming
```

<a id="sym-1148651"></a>

## FStreamingLevelEdMode::IsEditing

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 59 · prototype

```
bool FStreamingLevelEdMode::IsEditing(ULevelStreaming * Level)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148630)

Комментарий исходника

```
Returns true if this is the current level were editing
```

<a id="sym-1148652"></a>

## FStreamingLevelEdMode::ApplyPostEditMove

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 62 · prototype

```
void FStreamingLevelEdMode::ApplyPostEditMove()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148629)

Комментарий исходника

```
Calls Apply Post Edit Move on all Actors in the level
```

<a id="sym-1148653"></a>

## FStreamingLevelEdMode::OnLevelRemovedFromWorld

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelEdMode.h, строка 66 · prototype

```
void FStreamingLevelEdMode::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148633)

Комментарий исходника

```
Called when level was removed from the world
```

<a id="sym-1148654"></a>

## FStreamingLevelModel::FStreamingLevelModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 13 · function

```
FStreamingLevelModel::FStreamingLevelModel(FStreamingLevelCollectionModel & InWorldData,ULevelStreaming * InLevelStreaming)
```

AST · строки 13–20

```
15 Инициализирует — : FLevelModel(InWorldData) , LevelStreaming(InLevelStreaming) , bHasValidPackageName(false)
19 Вызывает GEditor->RegisterForUndo( this )
```

<a id="sym-1148655"></a>

## FStreamingLevelModel::~FStreamingLevelModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 22 · function

```
FStreamingLevelModel::~FStreamingLevelModel()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает GEditor->UnregisterForUndo( this )
```

<a id="sym-1148656"></a>

## FStreamingLevelModel::HasValidPackage

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 27 · function

```
bool FStreamingLevelModel::HasValidPackage() const
```

AST · строки 27–30

```
29 Возвращает bHasValidPackageName
```

<a id="sym-1148657"></a>

## FStreamingLevelModel::GetNodeObject

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 32 · function

```
UObject * FStreamingLevelModel::GetNodeObject()
```

Возвращает результат LevelStreaming.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LevelStreaming.Get()
```

<a id="sym-1148658"></a>

## FStreamingLevelModel::GetLevelObject

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 37 · function

```
ULevel * FStreamingLevelModel::GetLevelObject() const
```

AST · строки 37–49

```
39 Объявляет — ULevelStreaming* StreamingObj = LevelStreaming.Get();
41 Если (StreamingObj)
43   Возвращает StreamingObj->GetLoadedLevel()
45 Иначе
47   Возвращает LevelCollectionModel.GetWorld()->PersistentLevel
```

<a id="sym-1148659"></a>

## FStreamingLevelModel::IsTransient

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 51 · function

```
bool FStreamingLevelModel::IsTransient() const
```

AST · строки 51–59

```
53 Если (ULevelStreaming* StreamingObj = LevelStreaming.Get())
55   Возвращает StreamingObj->HasAnyFlags(RF_Transient)
58 Возвращает false
```

<a id="sym-1148660"></a>

## FStreamingLevelModel::GetAssetName

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 61 · function

```
FName FStreamingLevelModel::GetAssetName() const
```

AST · строки 61–64

```
63 Возвращает NAME_None
```

<a id="sym-1148661"></a>

## FStreamingLevelModel::GetLongPackageName

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 66 · function

```
FName FStreamingLevelModel::GetLongPackageName() const
```

AST · строки 66–76

```
68 Если (LevelStreaming.IsValid())
70   Возвращает LevelStreaming->GetWorldAssetPackageFName()
72 Иначе
74   Возвращает LevelCollectionModel.GetWorld()->PersistentLevel->GetOutermost()->GetFName()
```

<a id="sym-1148662"></a>

## FStreamingLevelModel::UpdateAsset

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 78 · function

```
void FStreamingLevelModel::UpdateAsset(const FAssetData & AssetData)
```

AST · строки 78–84

```
80 Если (LevelStreaming.IsValid())
82   Вызывает LevelStreaming->SetWorldAssetByPackageName(AssetData.PackageName)
```

<a id="sym-1148663"></a>

## FStreamingLevelModel::GetLevelColor

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 86 · function

```
FLinearColor FStreamingLevelModel::GetLevelColor() const
```

AST · строки 86–93

```
88 Если (LevelStreaming.IsValid())
90   Возвращает LevelStreaming.Get()->LevelColor
92 Возвращает FLevelModel::GetLevelColor()
```

<a id="sym-1148664"></a>

## FStreamingLevelModel::SetLevelColor

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 95 · function

```
void FStreamingLevelModel::SetLevelColor(FLinearColor InColor)
```

AST · строки 95–107

```
97 Если (LevelStreaming.IsValid())
99   Объявляет — FProperty* DrawColorProperty = FindFProperty<FProperty>(LevelStreaming->GetClass(), "LevelColor");
100   Вызывает LevelStreaming->PreEditChange(DrawColorProperty)
102   Записывает в LevelStreaming.Get()->LevelColor значение InColor
104   Объявляет — FPropertyChangedEvent PropertyChangedEvent(DrawColorProperty, EPropertyChangeType::ValueSet);
105   Вызывает LevelStreaming->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1148665"></a>

## FStreamingLevelModel::GetFolderPath

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 109 · function

```
FName FStreamingLevelModel::GetFolderPath() const
```

AST · строки 109–118

```
111 Объявляет — FName FolderPath = NAME_None;
112 Если (LevelStreaming.IsValid())
114   Записывает в FolderPath значение LevelStreaming->GetFolderPath()
117 Возвращает FolderPath
```

<a id="sym-1148666"></a>

## FStreamingLevelModel::SetFolderPath

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 120 · function

```
void FStreamingLevelModel::SetFolderPath(const FName & InFolderPath)
```

AST · строки 120–126

```
122 Если (LevelStreaming.IsValid())
124   Вызывает LevelStreaming->SetFolderPath(InFolderPath)
```

<a id="sym-1148667"></a>

## FStreamingLevelModel::Update

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 128 · function

```
void FStreamingLevelModel::Update()
```

AST · строки 128–132

```
130 Вызывает UpdatePackageFileAvailability()
131 Вызывает FLevelModel::Update()
```

<a id="sym-1148668"></a>

## FStreamingLevelModel::OnDrop

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 134 · function

```
void FStreamingLevelModel::OnDrop(const TSharedPtr<FLevelDragDropOp> & Op)
```

AST · строки 134–179

```
136 Объявляет — TArray<ULevelStreaming*> DropStreamingLevels;
138 Перебор — for (TWeakObjectPtr<ULevelStreaming>& WeakLevelStreaming : Op->StreamingLevelsToDrop)
140   Если (ULevelStreaming* LevelStreamingToDrop = WeakLevelStreaming.Get())
142     Вызывает DropStreamingLevels.AddUnique(LevelStreamingToDrop)
147 Если (DropStreamingLevels.Num())
149   Объявляет — ULevelStreaming* StreamingLevel = LevelStreaming.Get();
150   Если (DropStreamingLevels.Find(StreamingLevel) == INDEX_NONE)
153     Объявляет — UWorld* CurrentWorld = LevelCollectionModel.GetWorld();
154     Вызывает CurrentWorld->RemoveStreamingLevels(DropStreamingLevels)
156     Объявляет — TArray<ULevelStreaming*> StreamingLevels = CurrentWorld->GetStreamingLevels();
160     Объявляет — int32 InsertIndex = StreamingLevels.Find(StreamingLevel);
161     Если (InsertIndex == INDEX_NONE)
163       Записывает в InsertIndex значение 0
165     Иначе
167       Операция — InsertIndex++
170     Вызывает StreamingLevels.Insert(DropStreamingLevels, InsertIndex)
171     Вызывает CurrentWorld->SetStreamingLevels(MoveTemp(StreamingLevels))
173     Вызывает CurrentWorld->MarkPackageDirty()
176     Вызывает LevelCollectionModel.PopulateLevelsList()
```

<a id="sym-1148669"></a>

## FStreamingLevelModel::IsGoodToDrop

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 181 · function

```
bool FStreamingLevelModel::IsGoodToDrop(const TSharedPtr<FLevelDragDropOp> & Op) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–184

```
183 Возвращает true
```

<a id="sym-1148670"></a>

## FStreamingLevelModel::GetStreamingClass

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 203 · function

```
UClass * FStreamingLevelModel::GetStreamingClass() const
```

AST · строки 203–211

```
205 Если (!IsPersistent() && LevelStreaming.IsValid())
207   Возвращает LevelStreaming.Get()->GetClass()
210 Возвращает FLevelModel::GetStreamingClass()
```

<a id="sym-1148671"></a>

## FStreamingLevelModel::SetStreamingClass

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 213 · function

```
void FStreamingLevelModel::SetStreamingClass(UClass * LevelStreamingClass)
```

AST · строки 213–228

```
215 Если (IsPersistent())
218   Завершает вызов без значения
221 Объявляет — ULevelStreaming* StreamingLevel = LevelStreaming.Get();
222 Если (StreamingLevel)
224   Записывает в StreamingLevel значение EditorLevelUtils::SetStreamingClassForLevel( StreamingLevel, LevelStreamingClass )
227 Вызывает Update()
```

<a id="sym-1148672"></a>

## FStreamingLevelModel::GetLevelStreaming

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 230 · function

```
const TWeakObjectPtr<ULevelStreaming> FStreamingLevelModel::GetLevelStreaming()
```

AST · строки 230–233

```
232 Возвращает LevelStreaming
```

<a id="sym-1148673"></a>

## FStreamingLevelModel::UpdatePackageFileAvailability

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.cpp, строка 235 · function

```
void FStreamingLevelModel::UpdatePackageFileAvailability()
```

AST · строки 235–257

```
238 Если (!GetLevelObject())
240   Если (LevelStreaming.IsValid())
242     Объявляет — FString PackageName = LevelStreaming->PackageNameToLoad == NAME_None ? LevelStreaming->GetWorldAssetPackageName() : LevelStreaming->PackageNameToLoad.ToString();
246     Записывает в bHasValidPackageName значение FPackageName::DoesPackageExist(PackageName)
248   Иначе
250     Записывает в bHasValidPackageName значение false
253 Иначе
255   Записывает в bHasValidPackageName значение true
```

<a id="sym-1148674"></a>

## FStreamingLevelModel::FStreamingLevelModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 32 · prototype

```
FStreamingLevelModel::FStreamingLevelModel(FStreamingLevelCollectionModel & InWorldData,class ULevelStreaming * InLevelStreaming)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148654)

Комментарий исходника

```
FStreamingLevelModel Constructor

@param	InEditor			The UEditorEngine to use
@param	InWorldData			Level collection owning this model
@param	InLevelStreaming	Streaming object this model should represent
```

<a id="sym-1148675"></a>

## FStreamingLevelModel::~FStreamingLevelModel

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 33 · prototype

```
FStreamingLevelModel::~FStreamingLevelModel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148655)

<a id="sym-1148676"></a>

## FStreamingLevelModel::HasValidPackage

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 38 · prototype

```
bool FStreamingLevelModel::HasValidPackage() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148656)

Комментарий исходника

```
FLevelModel interface
```

<a id="sym-1148677"></a>

## FStreamingLevelModel::GetNodeObject

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 39 · prototype

```
UObject * FStreamingLevelModel::GetNodeObject()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148657)

<a id="sym-1148678"></a>

## FStreamingLevelModel::GetLevelObject

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 40 · prototype

```
ULevel * FStreamingLevelModel::GetLevelObject() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148658)

<a id="sym-1148679"></a>

## FStreamingLevelModel::GetAssetName

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 41 · prototype

```
FName FStreamingLevelModel::GetAssetName() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148660)

<a id="sym-1148680"></a>

## FStreamingLevelModel::GetLongPackageName

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 42 · prototype

```
FName FStreamingLevelModel::GetLongPackageName() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148661)

<a id="sym-1148681"></a>

## FStreamingLevelModel::UpdateAsset

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 43 · prototype

```
void FStreamingLevelModel::UpdateAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148662)

<a id="sym-1148682"></a>

## FStreamingLevelModel::GetLevelColor

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 44 · prototype

```
FLinearColor FStreamingLevelModel::GetLevelColor() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148663)

<a id="sym-1148683"></a>

## FStreamingLevelModel::SetLevelColor

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 45 · prototype

```
void FStreamingLevelModel::SetLevelColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148664)

<a id="sym-1148684"></a>

## FStreamingLevelModel::Update

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 46 · prototype

```
void FStreamingLevelModel::Update()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148667)

<a id="sym-1148685"></a>

## FStreamingLevelModel::OnDrop

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 47 · prototype

```
void FStreamingLevelModel::OnDrop(const TSharedPtr<FLevelDragDropOp> & Op)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148668)

<a id="sym-1148686"></a>

## FStreamingLevelModel::IsGoodToDrop

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 48 · prototype

```
bool FStreamingLevelModel::IsGoodToDrop(const TSharedPtr<FLevelDragDropOp> & Op) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148669)

<a id="sym-1148687"></a>

## FStreamingLevelModel::IsTransient

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 49 · prototype

```
bool FStreamingLevelModel::IsTransient() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148659)

<a id="sym-1148688"></a>

## FStreamingLevelModel::GetStreamingClass

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 50 · prototype

```
UClass * FStreamingLevelModel::GetStreamingClass() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148670)

<a id="sym-1148689"></a>

## FStreamingLevelModel::GetFolderPath

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 51 · prototype

```
FName FStreamingLevelModel::GetFolderPath() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148665)

<a id="sym-1148690"></a>

## FStreamingLevelModel::SetFolderPath

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 52 · prototype

```
void FStreamingLevelModel::SetFolderPath(const FName & InFolderPath)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148666)

<a id="sym-1148691"></a>

## FStreamingLevelModel::HasFolderSupport

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 53 · function

```
bool FStreamingLevelModel::HasFolderSupport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1148692"></a>

## FStreamingLevelModel::GetLevelStreaming

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 57 · prototype

```
const TWeakObjectPtr<ULevelStreaming> FStreamingLevelModel::GetLevelStreaming()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148672)

Комментарий исходника

```
@return The ULevelStreaming this viewmodel contains
```

<a id="sym-1148693"></a>

## FStreamingLevelModel::SetStreamingClass

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 60 · prototype

```
void FStreamingLevelModel::SetStreamingClass(UClass * LevelStreamingClass)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148671)

Комментарий исходника

```
Sets the Level's streaming class
```

<a id="sym-1148694"></a>

## FStreamingLevelModel::UpdatePackageFileAvailability

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 64 · prototype

```
void FStreamingLevelModel::UpdatePackageFileAvailability()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148673)

Комментарий исходника

```
Updates cached value of package file availability
```

<a id="sym-1148695"></a>

## FStreamingLevelModel::PostUndo

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 67 · function

```
void FStreamingLevelModel::PostUndo(bool bSuccess)
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает Update()
```

<a id="sym-1148696"></a>

## FStreamingLevelModel::PostRedo

Source/Editor/WorldBrowser/Private/StreamingLevels/StreamingLevelModel.h, строка 68 · function

```
void FStreamingLevelModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает PostUndo(bSuccess)
```

<a id="sym-1148697"></a>

## CalcLandscapeSquareResolution

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 24 · function

```
int32 CalcLandscapeSquareResolution(int32 ComponentsNumX,int32 SectionNumX,int32 SectionQuadsNumX)
```

AST · строки 24–27

```
26 Возвращает ComponentsNumX * SectionNumX * SectionQuadsNumX + 1
```

<a id="sym-1148698"></a>

## ExtractTileCoordinates

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 32 · function

```
FIntPoint ExtractTileCoordinates(FString BaseFilename)
```

AST · строки 32–52

```
35 Объявляет — FIntPoint ResultPosition(-1,-1);
37 Объявляет — int32 XPos = BaseFilename.Find(TEXT("_x"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
38 Объявляет — int32 YPos = BaseFilename.Find(TEXT("_y"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
39 Если (XPos != INDEX_NONE && YPos != INDEX_NONE && XPos < YPos)
41   Объявляет — FString XCoord = BaseFilename.Mid(XPos+2, YPos-(XPos+2));
42   Объявляет — FString YCoord = BaseFilename.Mid(YPos+2, BaseFilename.Len()-(YPos+2));
44   Если (XCoord.IsNumeric() && YCoord.IsNumeric())
46     Вызывает TTypeFromString<int32>::FromString(ResultPosition.X, *XCoord)
47     Вызывает TTypeFromString<int32>::FromString(ResultPosition.Y, *YCoord)
51 Возвращает ResultPosition
```

<a id="sym-1148699"></a>

## STiledLandscapeImportDlg::Construct

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 54 · function

```
void STiledLandscapeImportDlg::Construct(const FArguments & InArgs,TSharedPtr<SWindow> InParentWindow)
```

AST · строки 54–265

```
56 Записывает в bShouldImport значение false
57 Записывает в ParentWindow значение InParentWindow
59 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(0,10,0,10) [ SNew(SUniformGridPanel) .SlotPadding(2) // Select tiles +SUniformGridPanel::Slot(0, 0) +SUniformGridPanel::Slot(1, 0) .VAlign(VAlign_Center) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles) .Text(LOCTEXT("TiledLandscapeImport_SelectButtonText", "Select Heightmap Tiles...")) ] // Flip Y-Axis orientation +SUniformGridPanel::Slot(0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( LOCTEXT("TiledLandscapeImport_FlipYAxisText", "Flip Tile Y Coordinate" ) ) ] +SUniformGridPanel::Slot(1, 1) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &STiledLandscapeImportDlg::GetFlipYAxisState) .OnCheckStateChanged(this, &STiledLandscapeImportDlg::OnFlipYAxisStateChanged) .ToolTipText(LOCTEXT("TiledLandscapeImport_FlipYAxisToolTip", "Whether tile Y coordinate should be flipped (Make sure 'Flip Y-Axis Orientation' option is switched off in World Machine) ")) ] // Tiles origin offset +SUniformGridPanel::Slot(0, 3) .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(LOCTEXT("TiledLandscapeImport_TilesOffsetTooltip", "For example: tile x0_y0 will be treated as x(0+offsetX)_y(0+offsetY)")) .Text(LOCTEXT("TiledLandscapeImport_TilesOffsetText", "Tile Coordinates Offset")) ] +SUniformGridPanel::Slot(1, 3) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 1.0f, 2.0f, 1.0f) .FillWidth(1.f) [ SNew(SNumericEntryBox<int32>) .Value(this, &STiledLandscapeImportDlg::GetTileOffsetX) .OnValueChanged(this, &STiledLandscapeImportDlg::SetTileOffsetX) .LabelPadding(0) .Label() [ SNumericEntryBox<int32>::BuildLabel( LOCTEXT("X_Label", "X"), FLinearColor::White, SNumericEntryBox<int32>::RedLabelBackgroundColor ) ] ] +SHorizontalBox::Slot() .Padding(0.0f, 1.0f, 2.0f, 1.0f) .FillWidth(1.f) [ SNew(SNumericEntryBox<int32>) .Value(this, &STiledLandscapeImportDlg::GetTileOffsetY) .OnValueChanged(this, &STiledLandscapeImportDlg::SetTileOffsetY) .LabelPadding(0) .Label() [ SNumericEntryBox<int32>::BuildLabel( LOCTEXT("Y_Label", "Y"), FLinearColor::White, SNumericEntryBox<int32>::GreenLabelBackgroundColor ) ] ] ] // Tile configuration +SUniformGridPanel::Slot(0, 4) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TiledLandscapeImport_ConfigurationText", "Import Configuration")) ] +SUniformGridPanel::Slot(1, 4) .VAlign(VAlign_Center) [ SAssignNew(TileConfigurationComboBox, SComboBox<TSharedPtr<FTileImportConfiguration>>) .OptionsSource(&ActiveConfigurations) .OnSelectionChanged(this, &STiledLandscapeImportDlg::OnSetImportConfiguration) .OnGenerateWidget(this, &STiledLandscapeImportDlg::HandleTileConfigurationComboBoxGenarateWidget) .Content() [ SNew(STextBlock) .Text(this, &STiledLandscapeImportDlg::GetTileConfigurationText) ] ] // Scale +SUniformGridPanel::Slot(0, 5) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TiledLandscapeImport_ScaleText", "Landscape Scale")) ] +SUniformGridPanel::Slot(1, 5) .VAlign(VAlign_Center) [ SNew( SVectorInputBox ) .bColorAxisLabels( true ) .AllowSpin(false) .X( this, &STiledLandscapeImportDlg::GetScaleX ) .Y( this, &STiledLandscapeImportDlg::GetScaleY ) .Z( this, &STiledLandscapeImportDlg::GetScaleZ ) .OnXCommitted( this, &STiledLandscapeImportDlg::OnSetScale, 0 ) .OnYCommitted( this, &STiledLandscapeImportDlg::OnSetScale, 1 ) .OnZCommitted( this, &STiledLandscapeImportDlg::OnSetScale, 2 ) ] // Landcape material +SUniformGridPanel::Slot(0, 6) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TiledLandscapeImport_MaterialText", "Material")) ] +SUniformGridPanel::Slot(1, 6) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMaterialInterface::StaticClass()) .ObjectPath(this, &STiledLandscapeImportDlg::GetLandscapeMaterialPath) .OnObjectChanged(this, &STiledLandscapeImportDlg::OnLandscapeMaterialChanged) .AllowClear(true) ] ] // Layers +SVerticalBox::Slot() .AutoHeight() .Padding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) [ SAssignNew(LayerDataListView, SListView<TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings>>) .ListItemsSource( &LayerDataList ) .OnGenerateRow( this, &STiledLandscapeImportDlg::OnGenerateWidgetForLayerDataListView ) .SelectionMode(ESelectionMode::None) ] // Import summary +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) [ SNew(STextBlock) .Text(this, &STiledLandscapeImportDlg::GetImportSummaryText) .WrapTextAt(600.0f) ] // Import, Cancel +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0,10,0,10) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .IsEnabled(this, &STiledLandscapeImportDlg::IsImportEnabled) .OnClicked(this, &STiledLandscapeImportDlg::OnClickedImport) .Text(LOCTEXT("TiledLandscapeImport_ImportButtonText", "Import")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STiledLandscapeImportDlg::OnClickedCancel) .Text(LOCTEXT("TiledLandscapeImport_CancelButtonText", "Cancel")) ] ] ] ]
263 Вызывает GenerateAllPossibleTileConfigurations()
264 Записывает в ImportSettings.ComponentsNum значение 0
```

<a id="sym-1148700"></a>

## STiledLandscapeImportDlg::HandleTileConfigurationComboBoxGenarateWidget

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 267 · function

```
TSharedRef<SWidget> STiledLandscapeImportDlg::HandleTileConfigurationComboBoxGenarateWidget(TSharedPtr<FTileImportConfiguration> InItem) const
```

AST · строки 267–276

```
269 Объявляет — const FText ItemText = GenerateConfigurationText(InItem->NumComponents, InItem->NumSectionsPerComponent, InItem->NumQuadsPerSection);
271 Возвращает SNew(SBox) .Padding(4) [ SNew(STextBlock).Text(ItemText) ]
```

<a id="sym-1148701"></a>

## STiledLandscapeImportDlg::GetTileConfigurationText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 278 · function

```
FText STiledLandscapeImportDlg::GetTileConfigurationText() const
```

AST · строки 278–291

```
280 Если (ImportSettings.HeightmapFileList.Num() == 0)
282   Возвращает LOCTEXT("TiledLandscapeImport_NoTilesText", "No tiles selected")
285 Если (ImportSettings.SectionsPerComponent <= 0)
287   Возвращает LOCTEXT("TiledLandscapeImport_InvalidTileResolutionText", "Selected tiles have unsupported resolution")
290 Возвращает GenerateConfigurationText(ImportSettings.ComponentsNum, ImportSettings.SectionsPerComponent, ImportSettings.QuadsPerSection)
```

<a id="sym-1148702"></a>

## STiledLandscapeImportDlg::OnGenerateWidgetForLayerDataListView

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 293 · function

```
TSharedRef<ITableRow> STiledLandscapeImportDlg::OnGenerateWidgetForLayerDataListView(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 293–350

```
297 Возвращает SNew(STableRow<TSharedRef<FTiledLandscapeImportSettings::LandscapeLayerSettings>>, OwnerTable) [ SNew(SBorder) [ SNew(SHorizontalBox) // Layer name +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1) [ SNew(STextBlock).Text(FText::FromName(InLayerData->Name)) ] // Blend option +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &STiledLandscapeImportDlg::GetLayerBlendState, InLayerData) .OnCheckStateChanged(this, &STiledLandscapeImportDlg::OnLayerBlendStateChanged, InLayerData) .ToolTipText(LOCTEXT("TiledLandscapeImport_BlendOption", "Weight-Blended Layer")) ] // Number of selected weightmaps +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(2) .AutoWidth() [ SNew(STextBlock).Text(this, &STiledLandscapeImportDlg::GetWeightmapCountText, InLayerData) ] // Button for selecting weightmap files +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STiledLandscapeImportDlg::OnClickedSelectWeightmapTiles, InLayerData) .Text(LOCTEXT("TiledLandscapeImport_SelectWeightmapButtonText", "Select Weightmap Tiles...")) ] ] ]
```

<a id="sym-1148703"></a>

## STiledLandscapeImportDlg::ShouldImport

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 352 · function

```
bool STiledLandscapeImportDlg::ShouldImport() const
```

AST · строки 352–355

```
354 Возвращает bShouldImport
```

<a id="sym-1148704"></a>

## STiledLandscapeImportDlg::GetImportSettings

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 357 · function

```
const FTiledLandscapeImportSettings & STiledLandscapeImportDlg::GetImportSettings() const
```

Границы Ctags · строки 357–360

```
359 Возвращает ImportSettings
```

<a id="sym-1148705"></a>

## STiledLandscapeImportDlg::GetScaleX

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 362 · function

```
TOptional<float> STiledLandscapeImportDlg::GetScaleX() const
```

AST · строки 362–365

```
364 Возвращает ImportSettings.Scale3D.X
```

<a id="sym-1148706"></a>

## STiledLandscapeImportDlg::GetScaleY

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 367 · function

```
TOptional<float> STiledLandscapeImportDlg::GetScaleY() const
```

AST · строки 367–370

```
369 Возвращает ImportSettings.Scale3D.Y
```

<a id="sym-1148707"></a>

## STiledLandscapeImportDlg::GetScaleZ

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 372 · function

```
TOptional<float> STiledLandscapeImportDlg::GetScaleZ() const
```

AST · строки 372–375

```
374 Возвращает ImportSettings.Scale3D.Z
```

<a id="sym-1148708"></a>

## STiledLandscapeImportDlg::OnSetScale

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 377 · function

```
void STiledLandscapeImportDlg::OnSetScale(float InValue,ETextCommit::Type CommitType,int32 InAxis)
```

AST · строки 377–388

```
379 Если (InAxis < 2)
381   Записывает в ImportSettings.Scale3D.X значение FMath::Abs(InValue)
382   Записывает в ImportSettings.Scale3D.Y значение FMath::Abs(InValue)
384 Иначе
386   Записывает в ImportSettings.Scale3D.Z значение FMath::Abs(InValue)
```

<a id="sym-1148709"></a>

## STiledLandscapeImportDlg::GetTileOffsetX

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 390 · function

```
TOptional<int32> STiledLandscapeImportDlg::GetTileOffsetX() const
```

AST · строки 390–393

```
392 Возвращает ImportSettings.TilesCoordinatesOffset.X
```

<a id="sym-1148710"></a>

## STiledLandscapeImportDlg::SetTileOffsetX

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 395 · function

```
void STiledLandscapeImportDlg::SetTileOffsetX(int32 InValue)
```

Выполняет присваивание ImportSettings.TilesCoordinatesOffset.X из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в ImportSettings.TilesCoordinatesOffset.X значение InValue
```

<a id="sym-1148711"></a>

## STiledLandscapeImportDlg::GetTileOffsetY

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 400 · function

```
TOptional<int32> STiledLandscapeImportDlg::GetTileOffsetY() const
```

AST · строки 400–403

```
402 Возвращает ImportSettings.TilesCoordinatesOffset.Y
```

<a id="sym-1148712"></a>

## STiledLandscapeImportDlg::SetTileOffsetY

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 405 · function

```
void STiledLandscapeImportDlg::SetTileOffsetY(int32 InValue)
```

Выполняет присваивание ImportSettings.TilesCoordinatesOffset.Y из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в ImportSettings.TilesCoordinatesOffset.Y значение InValue
```

<a id="sym-1148713"></a>

## STiledLandscapeImportDlg::GetFlipYAxisState

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 410 · function

```
ECheckBoxState STiledLandscapeImportDlg::GetFlipYAxisState() const
```

Выбирает возвращаемое выражение по условию ImportSettings.bFlipYAxis. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 410–413

```
412 Возвращает ImportSettings.bFlipYAxis ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1148714"></a>

## STiledLandscapeImportDlg::OnFlipYAxisStateChanged

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 415 · function

```
void STiledLandscapeImportDlg::OnFlipYAxisStateChanged(ECheckBoxState NewState)
```

AST · строки 415–418

```
417 Записывает в ImportSettings.bFlipYAxis значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1148715"></a>

## STiledLandscapeImportDlg::OnSetImportConfiguration

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 420 · function

```
void STiledLandscapeImportDlg::OnSetImportConfiguration(TSharedPtr<FTileImportConfiguration> InTileConfig,ESelectInfo::Type SelectInfo)
```

AST · строки 420–434

```
422 Если (InTileConfig.IsValid())
424   Записывает в ImportSettings.ComponentsNum значение InTileConfig->NumComponents
425   Записывает в ImportSettings.QuadsPerSection значение InTileConfig->NumQuadsPerSection
426   Записывает в ImportSettings.SectionsPerComponent значение InTileConfig->NumSectionsPerComponent
427   Записывает в ImportSettings.SizeX значение InTileConfig->SizeX
429 Иначе
431   Записывает в ImportSettings.ComponentsNum значение 0
432   Вызывает ImportSettings.HeightmapFileList.Empty()
```

<a id="sym-1148716"></a>

## STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 436 · function

```
FReply STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles()
```

AST · строки 436–583

```
438 Записывает в TotalLandscapeRect значение FIntRect(MAX_int32, MAX_int32, MIN_int32, MIN_int32)
439 Вызывает ImportSettings.HeightmapFileList.Empty()
440 Вызывает ImportSettings.TileCoordinates.Empty()
442 Вызывает ActiveConfigurations.Empty()
443 Записывает в ImportSettings.ComponentsNum значение 0
444 Записывает в StatusMessage значение FText()
446 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
447 Если (DesktopPlatform)
449   Если (ParentWindow->GetNativeWindow().IsValid())
451     Объявляет — void* ParentWindowWindowHandle = ParentWindow->GetNativeWindow()->GetOSWindowHandle();
453     Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
454     Объявляет — const TCHAR* FileTypes = LandscapeEditorModule.GetHeightmapImportDialogTypeString();
456     Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("SelectHeightmapTiles", "Select heightmap tiles").ToString(), *FEditorDirectories::Get().GetLastDirectory(ELastDirectory::UNR), TEXT(""), FileTypes, EFileDialogFlags::Multiple, ImportSettings.HeightmapFileList);
465     Если (bOpened && ImportSettings.HeightmapFileList.Num() > 0)
467       Объявляет — IFileManager& FileManager = IFileManager::Get();
468       Объявляет — bool bValidTiles = true;
469       Объявляет — int32 TargetSizeX = 0;
471       Объявляет — const FString TargetExtension = FPaths::GetExtension(ImportSettings.HeightmapFileList[0], true);
472       Объявляет — const ILandscapeHeightmapFileFormat* HeightmapFormat = LandscapeEditorModule.GetHeightmapFormatByExtension(*TargetExtension);
475       Перебор — for (const FString& Filename : ImportSettings.HeightmapFileList)
477         Объявляет — FFormatNamedArguments Arguments;
479         Объявляет — FString BaseFilename = FPaths::GetBaseFilename(Filename);
480         Объявляет — FString CleanFilename = FPaths::GetCleanFilename(Filename);
482         Вызывает Arguments.Add(TEXT("FileName"), FText::FromString(CleanFilename))
484         Объявляет — FText FilenameError;
485         Если (FPackageName::DoesPackageNameContainInvalidCharacters(BaseFilename, &FilenameError))
487           Вызывает Arguments.Add(TEXT("FilenameError"), FilenameError)
488           Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_HeightmapTileInvalidName", "File name ({FileName}) contains invalid characters. {FilenameError}"), Arguments)
489           Записывает в bValidTiles значение false
490           Выходит из ближайшего цикла или switch — break;
493         Объявляет — FIntPoint TileCoordinate = ExtractTileCoordinates(BaseFilename);
494         Если (TileCoordinate.GetMin() < 0)
496           Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_HeightmapTileInvalidPattern", "File name ({FileName}) should match pattern: <name>_X<number>_Y<number>.<extension>"), Arguments)
497           Записывает в bValidTiles значение false
498           Выходит из ближайшего цикла или switch — break;
501         Если (!Filename.EndsWith(TargetExtension))
503           Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_HeightmapMixedFileTypes", "File ({FileName}) has a different file extension, please use all the same type (16-bit grayscale png preferred)."), Arguments)
504           Записывает в bValidTiles значение false
505           Выходит из ближайшего цикла или switch — break;
508         Если (!HeightmapFormat)
510           Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_UnrecognisedExtension", "Error loading file ({FileName}), unrecognised extension."), Arguments)
511           Записывает в bValidTiles значение false
512           Выходит из ближайшего цикла или switch — break;
515         Объявляет — FLandscapeFileInfo HeightmapInfo = HeightmapFormat->Validate(*Filename, NAME_None);
516         Если (HeightmapInfo.ResultCode != ELandscapeImportResult::Success)
518           Записывает в StatusMessage значение HeightmapInfo.ErrorMessage
520           Если (HeightmapInfo.ResultCode == ELandscapeImportResult::Error)
522             Записывает в bValidTiles значение false
523             Выходит из ближайшего цикла или switch — break;
527         Объявляет — const FLandscapeFileResolution* FoundSquareResolution = HeightmapInfo.PossibleResolutions.FindByPredicate( [](const FLandscapeFileResolution& Resolution) { return Resolution.Width == Resolution.Height; });
533         Если (!FoundSquareResolution)
535           Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_NotSquare", "File ({FileName}) is not square."), Arguments)
536           Записывает в bValidTiles значение false
537           Выходит из ближайшего цикла или switch — break;
540         Если (TargetSizeX == 0)
542           Записывает в TargetSizeX значение FoundSquareResolution->Width
543           Если (HeightmapInfo.DataScale.IsSet())
545             Записывает в ImportSettings.Scale3D значение HeightmapInfo.DataScale.GetValue()
546             Обновляет ImportSettings.Scale3D.Z операцией *= с LANDSCAPE_INV_ZSCALE
549         Иначе
551           Если (TargetSizeX != FoundSquareResolution->Width)
553             Вызывает Arguments.Add(TEXT("Size"), FoundSquareResolution->Width)
554             Вызывает Arguments.Add(TEXT("TargetSize"), TargetSizeX)
555             Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_HeightmapPngTileSizeMismatch", "File ({FileName}) size ({Size}\u00D7{Size}) should match other tiles file size ({TargetSize}\u00D7{TargetSize})."), Arguments)
556             Записывает в bValidTiles значение false
557             Выходит из ближайшего цикла или switch — break;
561         Вызывает TotalLandscapeRect.Include(TileCoordinate)
562         Вызывает ImportSettings.TileCoordinates.Add(TileCoordinate)
565       Если (bValidTiles)
567         Если (SetPossibleConfigurationsForFileWidth(TargetSizeX) < 1)
569           Объявляет — FFormatNamedArguments Arguments;
570           Вызывает Arguments.Add(TEXT("Size"), TargetSizeX)
571           Записывает в StatusMessage значение FText::Format(LOCTEXT("TiledLandscapeImport_HeightmapPngTileInvalidSize", "No landscape configuration found for ({Size}\u00D7{Size})."), Arguments)
572           Записывает в bValidTiles значение false
580 Вызывает TileConfigurationComboBox->RefreshOptions()
582 Возвращает FReply::Handled()
```

<a id="sym-1148717"></a>

## STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles::__anon955242a30102

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 530 · function

```
STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles::__anon955242a30102(const FLandscapeFileResolution& Resolution)
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — []
531 Возвращает Resolution.Width == Resolution.Height
```

<a id="sym-1148718"></a>

## STiledLandscapeImportDlg::OnClickedSelectWeightmapTiles

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 585 · function

```
FReply STiledLandscapeImportDlg::OnClickedSelectWeightmapTiles(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData)
```

AST · строки 585–624

```
587 Вызывает InLayerData->WeightmapFiles.Empty()
589 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
590 Если (DesktopPlatform)
592   Если (ParentWindow->GetNativeWindow().IsValid())
594     Объявляет — void* ParentWindowWindowHandle = ParentWindow->GetNativeWindow()->GetOSWindowHandle();
596     Объявляет — TArray<FString> WeightmapFilesList;
598     Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
599     Объявляет — const TCHAR* FileTypes = LandscapeEditorModule.GetWeightmapImportDialogTypeString();
601     Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("SelectWeightmapTiles", "Select weightmap tiles").ToString(), *FEditorDirectories::Get().GetLastDirectory(ELastDirectory::UNR), TEXT(""), FileTypes, EFileDialogFlags::Multiple, WeightmapFilesList);
610     Если (bOpened && WeightmapFilesList.Num())
612       Перебор — for (FString WeighmapFile : WeightmapFilesList)
614         Объявляет — FIntPoint TileCoordinate = ExtractTileCoordinates(FPaths::GetBaseFilename(WeighmapFile));
615         Вызывает InLayerData->WeightmapFiles.Add(TileCoordinate, WeighmapFile)
623 Возвращает FReply::Handled()
```

<a id="sym-1148719"></a>

## STiledLandscapeImportDlg::IsImportEnabled

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 626 · function

```
bool STiledLandscapeImportDlg::IsImportEnabled() const
```

AST · строки 626–629

```
628 Возвращает ImportSettings.HeightmapFileList.Num() && ImportSettings.ComponentsNum > 0
```

<a id="sym-1148720"></a>

## STiledLandscapeImportDlg::OnClickedImport

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 631 · function

```
FReply STiledLandscapeImportDlg::OnClickedImport()
```

AST · строки 631–644

```
634 Вызывает ImportSettings.LandscapeLayerSettingsList.Empty()
636 Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerDataList.Num(); ++LayerIdx)
638   Вызывает ImportSettings.LandscapeLayerSettingsList.Add(*(LayerDataList[LayerIdx].Get()))
641 Вызывает ParentWindow->RequestDestroyWindow()
642 Записывает в bShouldImport значение true
643 Возвращает FReply::Handled()
```

<a id="sym-1148721"></a>

## STiledLandscapeImportDlg::OnClickedCancel

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 646 · function

```
FReply STiledLandscapeImportDlg::OnClickedCancel()
```

AST · строки 646–652

```
648 Вызывает ParentWindow->RequestDestroyWindow()
649 Записывает в bShouldImport значение false
651 Возвращает FReply::Handled()
```

<a id="sym-1148722"></a>

## STiledLandscapeImportDlg::GetLandscapeMaterialPath

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 654 · function

```
FString STiledLandscapeImportDlg::GetLandscapeMaterialPath() const
```

AST · строки 654–657

```
656 Возвращает ImportSettings.LandscapeMaterial.IsValid() ? ImportSettings.LandscapeMaterial->GetPathName() : FString("")
```

<a id="sym-1148723"></a>

## STiledLandscapeImportDlg::OnLandscapeMaterialChanged

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 659 · function

```
void STiledLandscapeImportDlg::OnLandscapeMaterialChanged(const FAssetData & AssetData)
```

AST · строки 659–665

```
661 Записывает в ImportSettings.LandscapeMaterial значение Cast<UMaterialInterface>(AssetData.GetAsset())
664 Вызывает UpdateLandscapeLayerList()
```

<a id="sym-1148724"></a>

## STiledLandscapeImportDlg::SetPossibleConfigurationsForFileWidth

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 667 · function

```
int32 STiledLandscapeImportDlg::SetPossibleConfigurationsForFileWidth(int64 TargetFileWidth)
```

AST · строки 667–692

```
669 Объявляет — int32 Idx = AllConfigurations.IndexOfByPredicate([&](const FTileImportConfiguration& A){ return TargetFileWidth == A.SizeX; });
673 Вызывает ActiveConfigurations.Empty()
674 Записывает в ImportSettings.ComponentsNum значение 0
677 Цикл — for (; AllConfigurations.IsValidIndex(Idx) && AllConfigurations[Idx].SizeX == TargetFileWidth; ++Idx)
679   Объявляет — TSharedPtr<FTileImportConfiguration> TileConfig = MakeShareable(new FTileImportConfiguration(AllConfigurations[Idx]));
680   Вызывает ActiveConfigurations.Add(TileConfig)
684 Вызывает TileConfigurationComboBox->RefreshOptions()
686 Если (ActiveConfigurations.Num())
688   Вызывает TileConfigurationComboBox->SetSelectedItem(ActiveConfigurations[0])
691 Возвращает ActiveConfigurations.Num()
```

<a id="sym-1148725"></a>

## STiledLandscapeImportDlg::SetPossibleConfigurationsForFileWidth::__anon955242a30202

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 669 · function

```
STiledLandscapeImportDlg::SetPossibleConfigurationsForFileWidth::__anon955242a30202(const FTileImportConfiguration& A)
```

Лямбда AST · строки 669–671

```
669 Захват лямбды — [&]
670 Возвращает TargetFileWidth == A.SizeX
```

<a id="sym-1148726"></a>

## STiledLandscapeImportDlg::GenerateAllPossibleTileConfigurations

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 694 · function

```
void STiledLandscapeImportDlg::GenerateAllPossibleTileConfigurations()
```

AST · строки 694–722

```
696 Вызывает AllConfigurations.Empty()
697 Цикл — for (int32 ComponentsNum = 1; ComponentsNum <= 32; ComponentsNum++)
699   Цикл — for (int32 SectionsPerComponent = 1; SectionsPerComponent <= 2; SectionsPerComponent++)
701     Цикл — for (int32 QuadsPerSection = 3; QuadsPerSection <= 8; QuadsPerSection++)
703       Объявляет — FTileImportConfiguration Entry;
704       Записывает в Entry.NumComponents значение ComponentsNum
705       Записывает в Entry.NumSectionsPerComponent значение SectionsPerComponent
706       Записывает в Entry.NumQuadsPerSection значение (1 << QuadsPerSection) - 1
707       Записывает в Entry.SizeX значение CalcLandscapeSquareResolution(Entry.NumComponents, Entry.NumSectionsPerComponent, Entry.NumQuadsPerSection)
709       Вызывает AllConfigurations.Add(Entry)
715 Вызывает AllConfigurations.Sort([](const FTileImportConfiguration& A, const FTileImportConfiguration& B){ if (A.SizeX == B.SizeX) { return A.NumComponents < B.NumComponents; } return A.SizeX < B.SizeX; })
```

<a id="sym-1148727"></a>

## STiledLandscapeImportDlg::GenerateAllPossibleTileConfigurations::__anon955242a30302

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 715 · function

```
STiledLandscapeImportDlg::GenerateAllPossibleTileConfigurations::__anon955242a30302(const FTileImportConfiguration& A, const FTileImportConfiguration& B)
```

Лямбда AST · строки 715–721

```
715 Захват лямбды — []
716 Если (A.SizeX == B.SizeX)
718   Возвращает A.NumComponents < B.NumComponents
720 Возвращает A.SizeX < B.SizeX
```

<a id="sym-1148728"></a>

## STiledLandscapeImportDlg::GetImportSummaryText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 724 · function

```
FText STiledLandscapeImportDlg::GetImportSummaryText() const
```

AST · строки 724–749

```
726 Объявляет — FTextBuilder StatusMessageBuilder;
727 Вызывает StatusMessageBuilder.AppendLine(StatusMessage)
729 Если (ImportSettings.HeightmapFileList.Num() && ImportSettings.ComponentsNum > 0)
732   Объявляет — const FString TilesSummary = FString::Printf(TEXT("%d - %dx%d"), ImportSettings.HeightmapFileList.Num(), ImportSettings.SizeX, ImportSettings.SizeX);
735   Объявляет — int32 WidthInTilesX = TotalLandscapeRect.Width() + 1;
736   Объявляет — int32 WidthInTilesY = TotalLandscapeRect.Height() + 1;
737   Объявляет — float WidthX = 0.00001f*ImportSettings.Scale3D.X*WidthInTilesX*ImportSettings.SizeX;
738   Объявляет — float WidthY = 0.00001f*ImportSettings.Scale3D.Y*WidthInTilesY*ImportSettings.SizeX;
739   Объявляет — const FString LandscapeSummary = FString::Printf(TEXT("%.3fx%.3f"), WidthX, WidthY);
741   Вызывает StatusMessageBuilder.AppendLine(FText::Format( LOCTEXT("TiledLandscapeImport_SummaryText", "{0} tiles, {1}km landscape"), FText::FromString(TilesSummary), FText::FromString(LandscapeSummary) ))
748 Возвращает StatusMessageBuilder.ToText()
```

<a id="sym-1148729"></a>

## STiledLandscapeImportDlg::GetWeightmapCountText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 751 · function

```
FText STiledLandscapeImportDlg::GetWeightmapCountText(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData) const
```

AST · строки 751–755

```
753 Объявляет — int32 NumWeighmaps = InLayerData.IsValid() ? InLayerData->WeightmapFiles.Num() : 0;
754 Возвращает FText::AsNumber(NumWeighmaps)
```

<a id="sym-1148730"></a>

## STiledLandscapeImportDlg::GetLayerBlendState

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 757 · function

```
ECheckBoxState STiledLandscapeImportDlg::GetLayerBlendState(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData) const
```

AST · строки 757–760

```
759 Возвращает (InLayerData->bNoBlendWeight ? ECheckBoxState::Unchecked : ECheckBoxState::Checked)
```

<a id="sym-1148731"></a>

## STiledLandscapeImportDlg::OnLayerBlendStateChanged

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 762 · function

```
void STiledLandscapeImportDlg::OnLayerBlendStateChanged(ECheckBoxState NewState,TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData)
```

AST · строки 762–765

```
764 Записывает в InLayerData->bNoBlendWeight значение !(NewState == ECheckBoxState::Checked)
```

<a id="sym-1148732"></a>

## STiledLandscapeImportDlg::GenerateConfigurationText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 767 · function

```
FText STiledLandscapeImportDlg::GenerateConfigurationText(int32 NumComponents,int32 NumSectionsPerComponent,int32 NumQuadsPerSection) const
```

AST · строки 767–779

```
769 Объявляет — const FString ComponentsStr = FString::Printf(TEXT("%dx%d"), NumComponents, NumComponents);
770 Объявляет — const FString SectionsStr = FString::Printf(TEXT("%dx%d"), NumSectionsPerComponent, NumSectionsPerComponent);
771 Объявляет — const FString QuadsStr = FString::Printf(TEXT("%dx%d"), NumQuadsPerSection, NumQuadsPerSection);
773 Возвращает FText::Format( LOCTEXT("TiledLandscapeImport_ConfigurationDescFmt", "Components: {0} Sections: {1} Quads: {2}"), FText::FromString(ComponentsStr), FText::FromString(SectionsStr), FText::FromString(QuadsStr) )
```

<a id="sym-1148733"></a>

## STiledLandscapeImportDlg::UpdateLandscapeLayerList

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.cpp, строка 781 · function

```
void STiledLandscapeImportDlg::UpdateLandscapeLayerList()
```

AST · строки 781–794

```
783 Объявляет — TArray<FName> LayerNamesList = UE::Landscape::RetrieveTargetLayerNamesFromMaterial(ImportSettings.LandscapeMaterial.Get());
784 Вызывает LayerDataList.Empty()
785 Перебор — for (FName LayerName : LayerNamesList)
788   Объявляет — TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> LayerData = MakeShareable(new FTiledLandscapeImportSettings::LandscapeLayerSettings());
789   Записывает в LayerData->Name значение LayerName
790   Вызывает LayerDataList.Add(LayerData)
793 Вызывает LayerDataListView->RequestListRefresh()
```

<a id="sym-1148734"></a>

## STiledLandscapeImportDlg::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 32 · function

```
STiledLandscapeImportDlg::SLATE_BEGIN_ARGS(STiledLandscapeImportDlg)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1148735"></a>

## STiledLandscapeImportDlg::SLATE_END_ARGS

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 34 · prototype

```
STiledLandscapeImportDlg::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1148736"></a>

## STiledLandscapeImportDlg::ShouldImport

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 39 · prototype

```
bool STiledLandscapeImportDlg::ShouldImport() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148703)

<a id="sym-1148737"></a>

## STiledLandscapeImportDlg::GetImportSettings

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 40 · prototype

```
const FTiledLandscapeImportSettings & STiledLandscapeImportDlg::GetImportSettings() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148704)

<a id="sym-1148738"></a>

## STiledLandscapeImportDlg::HandleTileConfigurationComboBoxGenarateWidget

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 44 · prototype

```
TSharedRef<SWidget> STiledLandscapeImportDlg::HandleTileConfigurationComboBoxGenarateWidget(TSharedPtr<FTileImportConfiguration> InItem) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148700)

<a id="sym-1148739"></a>

## STiledLandscapeImportDlg::GetTileConfigurationText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 45 · prototype

```
FText STiledLandscapeImportDlg::GetTileConfigurationText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148701)

<a id="sym-1148740"></a>

## STiledLandscapeImportDlg::OnGenerateWidgetForLayerDataListView

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 48 · prototype

```
TSharedRef<ITableRow> STiledLandscapeImportDlg::OnGenerateWidgetForLayerDataListView(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148702)

<a id="sym-1148741"></a>

## STiledLandscapeImportDlg::GetScaleX

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 51 · prototype

```
TOptional<float> STiledLandscapeImportDlg::GetScaleX() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148705)

<a id="sym-1148742"></a>

## STiledLandscapeImportDlg::GetScaleY

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 52 · prototype

```
TOptional<float> STiledLandscapeImportDlg::GetScaleY() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148706)

<a id="sym-1148743"></a>

## STiledLandscapeImportDlg::GetScaleZ

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 53 · prototype

```
TOptional<float> STiledLandscapeImportDlg::GetScaleZ() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148707)

<a id="sym-1148744"></a>

## STiledLandscapeImportDlg::OnSetScale

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 54 · prototype

```
void STiledLandscapeImportDlg::OnSetScale(float InValue,ETextCommit::Type CommitType,int32 InAxis)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148708)

<a id="sym-1148745"></a>

## STiledLandscapeImportDlg::GetTileOffsetX

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 57 · prototype

```
TOptional<int32> STiledLandscapeImportDlg::GetTileOffsetX() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148709)

<a id="sym-1148746"></a>

## STiledLandscapeImportDlg::GetTileOffsetY

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 58 · prototype

```
TOptional<int32> STiledLandscapeImportDlg::GetTileOffsetY() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148711)

<a id="sym-1148747"></a>

## STiledLandscapeImportDlg::SetTileOffsetX

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 59 · prototype

```
void STiledLandscapeImportDlg::SetTileOffsetX(int32 InValue)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148710)

<a id="sym-1148748"></a>

## STiledLandscapeImportDlg::SetTileOffsetY

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 60 · prototype

```
void STiledLandscapeImportDlg::SetTileOffsetY(int32 InValue)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148712)

<a id="sym-1148749"></a>

## STiledLandscapeImportDlg::GetFlipYAxisState

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 63 · prototype

```
ECheckBoxState STiledLandscapeImportDlg::GetFlipYAxisState() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148713)

<a id="sym-1148750"></a>

## STiledLandscapeImportDlg::OnFlipYAxisStateChanged

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 64 · prototype

```
void STiledLandscapeImportDlg::OnFlipYAxisStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148714)

<a id="sym-1148751"></a>

## STiledLandscapeImportDlg::OnSetImportConfiguration

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 67 · prototype

```
void STiledLandscapeImportDlg::OnSetImportConfiguration(TSharedPtr<FTileImportConfiguration> InTileConfig,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148715)

<a id="sym-1148752"></a>

## STiledLandscapeImportDlg::IsImportEnabled

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 70 · prototype

```
bool STiledLandscapeImportDlg::IsImportEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148719)

<a id="sym-1148753"></a>

## STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 73 · prototype

```
FReply STiledLandscapeImportDlg::OnClickedSelectHeightmapTiles()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148716)

<a id="sym-1148754"></a>

## STiledLandscapeImportDlg::OnClickedSelectWeightmapTiles

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 74 · prototype

```
FReply STiledLandscapeImportDlg::OnClickedSelectWeightmapTiles(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148718)

<a id="sym-1148755"></a>

## STiledLandscapeImportDlg::OnClickedImport

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 75 · prototype

```
FReply STiledLandscapeImportDlg::OnClickedImport()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148720)

<a id="sym-1148756"></a>

## STiledLandscapeImportDlg::OnClickedCancel

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 76 · prototype

```
FReply STiledLandscapeImportDlg::OnClickedCancel()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148721)

<a id="sym-1148757"></a>

## STiledLandscapeImportDlg::GetLandscapeMaterialPath

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 79 · prototype

```
FString STiledLandscapeImportDlg::GetLandscapeMaterialPath() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148722)

<a id="sym-1148758"></a>

## STiledLandscapeImportDlg::OnLandscapeMaterialChanged

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 80 · prototype

```
void STiledLandscapeImportDlg::OnLandscapeMaterialChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148723)

<a id="sym-1148759"></a>

## STiledLandscapeImportDlg::GetImportSummaryText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 83 · prototype

```
FText STiledLandscapeImportDlg::GetImportSummaryText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148728)

<a id="sym-1148760"></a>

## STiledLandscapeImportDlg::GetWeightmapCountText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 84 · prototype

```
FText STiledLandscapeImportDlg::GetWeightmapCountText(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148729)

<a id="sym-1148761"></a>

## STiledLandscapeImportDlg::GetLayerBlendState

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 87 · prototype

```
ECheckBoxState STiledLandscapeImportDlg::GetLayerBlendState(TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148730)

<a id="sym-1148762"></a>

## STiledLandscapeImportDlg::OnLayerBlendStateChanged

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 88 · prototype

```
void STiledLandscapeImportDlg::OnLayerBlendStateChanged(ECheckBoxState NewState,TSharedPtr<FTiledLandscapeImportSettings::LandscapeLayerSettings> InLayerData)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148731)

<a id="sym-1148763"></a>

## STiledLandscapeImportDlg::SetPossibleConfigurationsForFileWidth

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 91 · prototype

```
int32 STiledLandscapeImportDlg::SetPossibleConfigurationsForFileWidth(int64 TargetFileWidth)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148724)

<a id="sym-1148764"></a>

## STiledLandscapeImportDlg::GenerateAllPossibleTileConfigurations

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 94 · prototype

```
void STiledLandscapeImportDlg::GenerateAllPossibleTileConfigurations()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148726)

<a id="sym-1148765"></a>

## STiledLandscapeImportDlg::GenerateConfigurationText

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 97 · prototype

```
FText STiledLandscapeImportDlg::GenerateConfigurationText(int32 NumComponents,int32 NumSectionsPerComponent,int32 NumQuadsPerSection) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148732)

<a id="sym-1148766"></a>

## STiledLandscapeImportDlg::UpdateLandscapeLayerList

Source/Editor/WorldBrowser/Private/Tiles/STiledLandscapeImportDlg.h, строка 100 · prototype

```
void STiledLandscapeImportDlg::UpdateLandscapeLayerList()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148733)

<a id="sym-1148767"></a>

## FWorldZoomLevelsContainer::GetZoomAmount

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 36 · function

```
float FWorldZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 36–39

```
38 Возвращает 1.f/FMath::Square(GetNumZoomLevels() - InZoomLevel + 1)*2.f
```

<a id="sym-1148768"></a>

## FWorldZoomLevelsContainer::GetNearestZoomLevel

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 41 · function

```
int32 FWorldZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 41–52

```
43 Цикл — for (int32 ZoomLevelIndex=0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
45   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
47     Возвращает ZoomLevelIndex
51 Возвращает GetDefaultZoomLevel()
```

<a id="sym-1148769"></a>

## FWorldZoomLevelsContainer::GetZoomText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 54 · function

```
FText FWorldZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

AST · строки 54–57

```
56 Возвращает FText::AsNumber(GetZoomAmount(InZoomLevel))
```

<a id="sym-1148770"></a>

## FWorldZoomLevelsContainer::GetNumZoomLevels

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 59 · function

```
int32 FWorldZoomLevelsContainer::GetNumZoomLevels() const
```

AST · строки 59–62

```
61 Возвращает 300
```

<a id="sym-1148771"></a>

## FWorldZoomLevelsContainer::GetDefaultZoomLevel

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 64 · function

```
int32 FWorldZoomLevelsContainer::GetDefaultZoomLevel() const
```

AST · строки 64–67

```
66 Возвращает GetNumZoomLevels() - 10
```

<a id="sym-1148772"></a>

## FWorldZoomLevelsContainer::GetLOD

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 69 · function

```
EGraphRenderingLOD::Type FWorldZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

AST · строки 69–72

```
71 Возвращает EGraphRenderingLOD::DefaultDetail
```

<a id="sym-1148773"></a>

## SWorldCompositionGrid::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 89 · function

```
SWorldCompositionGrid::SLATE_BEGIN_ARGS(SWorldCompositionGrid)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1148774"></a>

## SWorldCompositionGrid::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 90 · function

```
SWorldCompositionGrid::SLATE_ARGUMENT(TSharedPtr<FWorldTileCollectionModel>,InWorldModel)
```

Границы Ctags · строки 90–100

```
99 Пустое тело функции.
```

<a id="sym-1148775"></a>

## SWorldCompositionGrid::~SWorldCompositionGrid

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 102 · function

```
SWorldCompositionGrid::~SWorldCompositionGrid()
```

AST · строки 102–108

```
104 Вызывает WorldModel->SelectionChanged.RemoveAll(this)
105 Вызывает WorldModel->CollectionChanged.RemoveAll(this)
107 Вызывает FCoreDelegates::PreWorldOriginOffset.RemoveAll(this)
```

<a id="sym-1148776"></a>

## SWorldCompositionGrid::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 110 · function

```
void SWorldCompositionGrid::Construct(const FArguments & InArgs)
```

AST · строки 110–136

```
112 Вызывает SetZoomLevelsContainer<FWorldZoomLevelsContainer>()
114 Вызывает SNodePanel::Construct()
116 Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение true
119 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
122 Записывает в WorldModel значение InArgs._InWorldModel
123 Записывает в bUpdatingSelection значение false
125 Вызывает WorldModel->SelectionChanged.AddSP(this, &SWorldCompositionGrid::OnUpdateSelection)
126 Вызывает WorldModel->CollectionChanged.AddSP(this, &SWorldCompositionGrid::RefreshView)
127 Вызывает SelectionManager.OnSelectionChanged.BindSP(this, &SWorldCompositionGrid::OnSelectionChanged)
129 Вызывает FCoreDelegates::PreWorldOriginOffset.AddSP(this, &SWorldCompositionGrid::PreWorldOriginOffset)
131 Вызывает BindCommands()
133 Записывает в ThumbnailCollection значение MakeShareable(new FTileThumbnailCollection())
135 Вызывает RefreshView()
```

<a id="sym-1148777"></a>

## SWorldCompositionGrid::AddItem

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 139 · function

```
void SWorldCompositionGrid::AddItem(TSharedPtr<FWorldTileModel> LevelModel)
```

AST · строки 139–147

```
141 Объявляет — auto NewNode = SNew(SWorldTileItem) .InWorldModel(WorldModel) .InItemModel(LevelModel) .InThumbnailCollection(ThumbnailCollection);
146 Вызывает AddGraphNode(NewNode)
```

<a id="sym-1148778"></a>

## SWorldCompositionGrid::RemoveItem

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 150 · function

```
void SWorldCompositionGrid::RemoveItem(TSharedPtr<FLevelModel> LevelModel)
```

AST · строки 150–161

```
152 Объявляет — TSharedRef<SNode>* pItem = NodeToWidgetLookup.Find(LevelModel->GetNodeObject());
153 Если (pItem == NULL)
155   Завершает вызов без значения
158 Вызывает Children.Remove(*pItem)
159 Вызывает VisibleChildren.Remove(*pItem)
160 Вызывает NodeToWidgetLookup.Remove(LevelModel->GetNodeObject())
```

<a id="sym-1148779"></a>

## SWorldCompositionGrid::RefreshView

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 164 · function

```
void SWorldCompositionGrid::RefreshView()
```

AST · строки 164–173

```
166 Вызывает RemoveAllNodes()
168 Объявляет — FLevelModelList AllLevels = WorldModel->GetAllLevels();
169 Цикл — for (auto It = AllLevels.CreateConstIterator(); It; ++It)
171   Вызывает AddItem(StaticCastSharedPtr<FWorldTileModel>(*It))
```

<a id="sym-1148780"></a>

## SWorldCompositionGrid::Tick

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 176 · function

```
void SWorldCompositionGrid::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 176–205

```
178 Вызывает SNodePanel::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
181 Если (bIsFirstTickCall)
183   Записывает в bIsFirstTickCall значение false
184   Вызывает FitToSelection_Executed()
187 Объявляет — FVector2D CursorPosition = FSlateApplication::Get().GetCursorPos();
190 Записывает в WorldMouseLocation значение CursorToWorldPosition(AllottedGeometry, CursorPosition)
191 Записывает в WorldMarqueeSize значение Marquee.Rect.GetSize()/AllottedGeometry.Scale
194 Объявляет — const bool bShowPotentiallyVisibleLevels = FSlateApplication::Get().GetModifierKeys().IsAltDown() && AllottedGeometry.IsUnderLocation(CursorPosition);
197 Вызывает WorldModel->UpdateStreamingPreview(WorldMouseLocation, bShowPotentiallyVisibleLevels)
200 Если (bHasScrollByRequest)
202   Записывает в bHasScrollByRequest значение false
203   Вызывает SetViewOffset(GetViewOffset() + RequestedScrollByValue)
```

<a id="sym-1148781"></a>

## SWorldCompositionGrid::OnArrangeChildren

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 208 · function

```
void SWorldCompositionGrid::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 208–226

```
210 Цикл — for (int32 ChildIndex=0; ChildIndex < VisibleChildren.Num(); ++ChildIndex)
212   Объявляет — const auto Child = StaticCastSharedRef<SWorldTileItem>(VisibleChildren[ChildIndex]);
213   Объявляет — const EVisibility ChildVisibility = Child->GetVisibility();
215   Если (ArrangedChildren.Accepts(ChildVisibility))
217     Объявляет — FVector2f ChildPos = Child->GetPosition2f();
219     Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild(Child, ChildPos - GetViewOffset(), Child->GetDesiredSize(), GetZoomAmount() ))
```

<a id="sym-1148782"></a>

## SWorldCompositionGrid::OnPaint

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 229 · function

```
int32 SWorldCompositionGrid::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 229–363

```
233 Записывает в LayerId значение PaintBackground(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
234 Операция — LayerId++
237 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
238 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
243 Объявляет — const auto* SelectionToVisualize = &ObjectPtrDecay(SelectionManager.SelectedNodes);
244 Объявляет — decltype(SelectionManager.SelectedNodes) SelectionPreview;
245 Если (Marquee.IsValid())
247   Вызывает ApplyMarqueeSelection(Marquee, ObjectPtrDecay(SelectionManager.SelectedNodes), SelectionPreview)
248   Записывает в SelectionToVisualize значение &ObjectPtrDecay(SelectionPreview)
251 Объявляет — int32 NodesLayerId = LayerId;
253 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
255   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
256   Объявляет — TSharedRef<SWorldTileItem> ChildNode = StaticCastSharedRef<SWorldTileItem>(CurWidget.Widget);
258   Записывает в ChildNode->bAffectedByMarquee значение SelectionToVisualize->Contains(ChildNode->GetObjectBeingDisplayed())
259   Записывает в LayerId значение CurWidget.Widget->Paint(Args.WithNewParent(this), CurWidget.Geometry, MyCullingRect, OutDrawElements, NodesLayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
260   Записывает в ChildNode->bAffectedByMarquee значение false
264 Если (!WorldModel->IsSimulating())
266   Объявляет — float ScreenSpaceSize = FLevelCollectionModel::EditableAxisLength()*GetZoomAmount()*2.f;
267   Объявляет — FVector2f PaintSize = FVector2f(ScreenSpaceSize, ScreenSpaceSize);
268   Объявляет — FVector2f PaintPosition = GraphCoordToPanelCoord(FVector2f::ZeroVector) - (PaintSize*0.5f);
269   Объявляет — float Scale = 0.2f;
270   Объявляет — FSlateLayoutTransform LayoutTransform(Scale, AllottedGeometry.GetAccumulatedLayoutTransform().GetTranslation() + PaintPosition);
271   Объявляет — FSlateRenderTransform SlateRenderTransform(Scale, UE::Slate::CastToVector2f(AllottedGeometry.GetAccumulatedRenderTransform().GetTranslation()) + PaintPosition);
272   Объявляет — FPaintGeometry EditableArea(LayoutTransform, SlateRenderTransform, PaintSize/Scale, !SlateRenderTransform.IsIdentity());
274   Объявляет — FLinearColor PaintColor = FLinearColor::Yellow;
275   Записывает в PaintColor.A значение 0.4f
277   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, EditableArea, FAppStyle::GetBrush(TEXT("Graph.CompactNode.ShadowSelected")), ESlateDrawEffect::None, PaintColor )
288 Вызывает PaintMarquee(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
291 Вызывает PaintSoftwareCursor(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
293 Если (WorldModel->IsSimulating())
296   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("Graph.PlayInEditor")) )
306 Объявляет — FVector ObserverPosition;
307 Объявляет — FRotator ObserverRotation;
308 Если (WorldModel->GetObserverView(ObserverPosition, ObserverRotation))
310   Объявляет — FVector2f ObserverPositionScreen = GraphCoordToPanelCoord(FVector2f(UE_REAL_TO_FLOAT(ObserverPosition.X), UE_REAL_TO_FLOAT(ObserverPosition.Y)));
311   Объявляет — const FSlateBrush* CameraImage = FAppStyle::GetBrush(TEXT("WorldBrowser.SimulationViewPosition"));
317   Объявляет — FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry( CameraImage->ImageSize, FSlateLayoutTransform(ObserverPositionScreen - CameraImage->ImageSize*0.5f) );
322   Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, ++LayerId, PaintGeometry, CameraImage, ESlateDrawEffect::None, FMath::DegreesToRadians(ObserverRotation.Yaw), CameraImage->ImageSize*0.5f, FSlateDrawElement::RelativeToElement )
334 Объявляет — FVector PlayerPosition;
335 Объявляет — FRotator PlayerRotation;
336 Если (WorldModel->GetPlayerView(PlayerPosition, PlayerRotation))
338   Объявляет — FVector2f PlayerPositionScreen = GraphCoordToPanelCoord(FVector2f(UE_REAL_TO_FLOAT(PlayerPosition.X), UE_REAL_TO_FLOAT(PlayerPosition.Y)));
339   Объявляет — const FSlateBrush* CameraImage = FAppStyle::GetBrush(TEXT("WorldBrowser.SimulationViewPosition"));
341   Объявляет — FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry( CameraImage->ImageSize, FSlateLayoutTransform(PlayerPositionScreen - CameraImage->ImageSize*0.5f) );
346   Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, ++LayerId, PaintGeometry, CameraImage, ESlateDrawEffect::None, FMath::DegreesToRadians(PlayerRotation.Yaw), CameraImage->ImageSize*0.5f, FSlateDrawElement::RelativeToElement, FLinearColor(FColorList::Orange) )
361 Записывает в LayerId значение PaintScaleRuler(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
362 Возвращает LayerId
```

<a id="sym-1148783"></a>

## SWorldCompositionGrid::OnMouseMove

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 366 · function

```
FReply SWorldCompositionGrid::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 366–451

```
368 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::RightMouseButton );
369 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton );
370 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
372 Записывает в PastePosition значение PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) )
374 Если ( this->HasMouseCapture() )
376   Объявляет — const FVector2D CursorDelta = MouseEvent.GetCursorDelta();
378   Обновляет TotalMouseDelta операцией += с CursorDelta.Size()
381   Если (bIsRightMouseButtonDown && (bIsLeftMouseButtonDown || bIsMiddleMouseButtonDown || FSlateApplication::Get().GetModifierKeys().IsAltDown() || FSlateApplication::Get().IsUsingTrackpad()))
383     Возвращает SNodePanel::OnMouseMove(MyGeometry, MouseEvent)
385   Иначе
385     Если (bIsRightMouseButtonDown || bIsMiddleMouseButtonDown)
387       Объявляет — FReply ReplyState = FReply::Handled();
389       Если ( !CursorDelta.IsZero() )
391         Записывает в bShowSoftwareCursor значение true
395       Записывает в PastePosition значение PanelCoordToGraphCoord( 0.5f * MyGeometry.GetLocalSize() )
397       Записывает в this->bIsPanning значение true
398       Вызывает SetViewOffset(GetViewOffset() - CursorDelta / GetZoomAmount())
400       Возвращает ReplyState
402     Иначе
402       Если (bIsLeftMouseButtonDown)
404         Объявляет — TSharedPtr<SNode> NodeBeingDragged = NodeUnderMousePtr.Pin();
406         Если ( GetIsEditable() )
409           Вызывает UpdateViewOffset(MyGeometry, MouseEvent.GetScreenSpacePosition())
411           Объявляет — const bool bCursorInDeadZone = TotalMouseDelta <= FSlateApplication::Get().GetDragTriggerDistance();
413           Если ( NodeBeingDragged.IsValid() )
415             Если ( !bCursorInDeadZone )
418               Объявляет — FVector2f AnchorNodeNewPos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) ) - NodeGrabOffset;
421               Вызывает SelectionManager.StartDraggingNode(NodeBeingDragged->GetObjectBeingDisplayed(), MouseEvent)
425               Объявляет — const FVector2f AnchorNodeOldPos = NodeBeingDragged->GetPosition2f();
426               Объявляет — const FVector2f DeltaPos = AnchorNodeNewPos - AnchorNodeOldPos;
427               Если (DeltaPos.SizeSquared() > FMath::Square(KINDA_SMALL_NUMBER))
429                 Вызывает MoveSelectedNodes(NodeBeingDragged, AnchorNodeNewPos)
434             Возвращает FReply::Handled()
438         Если ( !NodeBeingDragged.IsValid() )
441           Объявляет — const FVector2D GraphMousePos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) );
442           Вызывает Marquee.Rect.UpdateEndPoint(GraphMousePos)
444           Вызывает FindNodesAffectedByMarquee( /*out*/ Marquee.AffectedNodes )
445           Возвращает FReply::Handled()
450 Возвращает FReply::Unhandled()
```

<a id="sym-1148784"></a>

## SWorldCompositionGrid::GetMarqueeWorldSize

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 454 · function

```
FVector2D SWorldCompositionGrid::GetMarqueeWorldSize() const
```

AST · строки 454–457

```
456 Возвращает WorldMarqueeSize
```

<a id="sym-1148785"></a>

## SWorldCompositionGrid::GetMouseWorldLocation

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 460 · function

```
FVector2D SWorldCompositionGrid::GetMouseWorldLocation() const
```

AST · строки 460–463

```
462 Возвращает WorldMouseLocation
```

<a id="sym-1148786"></a>

## SWorldCompositionGrid::BindCommands

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 467 · function

```
void SWorldCompositionGrid::BindCommands()
```

AST · строки 467–475

```
469 Объявляет — FUICommandList& CommandListRef = *CommandList;
471 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
473 Вызывает CommandListRef.MapAction(Commands.FitToSelection, FExecuteAction::CreateSP(this, &SWorldCompositionGrid::FitToSelection_Executed))
```

<a id="sym-1148787"></a>

## SWorldCompositionGrid::PaintBackground

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 477 · function

```
uint32 SWorldCompositionGrid::PaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

AST · строки 477–523

```
479 Объявляет — FVector2f ScreenWorldOrigin = GraphCoordToPanelCoord(FVector2f::ZeroVector);
480 Объявляет — FSlateRect ScreenRect(FVector2f::ZeroVector, AllottedGeometry.GetLocalSize());
483 Если (ScreenWorldOrigin.X > ScreenRect.Left && ScreenWorldOrigin.X < ScreenRect.Right)
486   Объявляет — TArray<FVector2f> LinePoints;
487   Вызывает LinePoints.Add(FVector2f(ScreenWorldOrigin.X, ScreenRect.Top))
488   Вызывает LinePoints.Add(FVector2f(ScreenWorldOrigin.X, ScreenRect.Bottom))
490   Объявляет — FLinearColor YAxisColor = FLinearColor::Green;
491   Записывает в YAxisColor.A значение 0.4f
493   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, YAxisColor)
503 Если (ScreenWorldOrigin.Y > ScreenRect.Top && ScreenWorldOrigin.Y < ScreenRect.Bottom)
506   Объявляет — TArray<FVector2f> LinePoints;
507   Вызывает LinePoints.Add(FVector2f(ScreenRect.Left, ScreenWorldOrigin.Y))
508   Вызывает LinePoints.Add(FVector2f(ScreenRect.Right, ScreenWorldOrigin.Y))
510   Объявляет — FLinearColor XAxisColor = FLinearColor::Red;
511   Записывает в XAxisColor.A значение 0.4f
513   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, XAxisColor)
522 Возвращает LayerId + 1
```

<a id="sym-1148788"></a>

## SWorldCompositionGrid::PaintScaleRuler

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 526 · function

```
uint32 SWorldCompositionGrid::PaintScaleRuler(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

AST · строки 526–565

```
528 Объявляет — const float ScaleRulerLength = 100.f;
529 Объявляет — TArray<FVector2f> LinePoints;
530 Вызывает LinePoints.Add(FVector2f::ZeroVector)
531 Вызывает LinePoints.Add(FVector2f::ZeroVector + FVector2f(ScaleRulerLength, 0.f))
533 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(FVector2f(10.0f, 40.0f)), LinePoints, ESlateDrawEffect::None, FColor(200, 200, 200))
541 Объявляет — const float UnitsInRuler = ScaleRulerLength/GetZoomAmount();
542 Объявляет — const int32 UnitsInMeter = 100;
543 Объявляет — const int32 UnitsInKilometer = UnitsInMeter*1000;
545 Объявляет — FString RulerText;
546 Если (UnitsInRuler > UnitsInKilometer)
548   Записывает в RulerText значение FString::Printf(TEXT("%.2f km"), UnitsInRuler/UnitsInKilometer)
550 Иначе
552   Записывает в RulerText значение FString::Printf(TEXT("%.2f m"), UnitsInRuler/UnitsInMeter)
555 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(FVector2f(10.0f, 27.0f)), RulerText, FAppStyle::GetFontStyle("NormalFont"), ESlateDrawEffect::None, FColor(200, 200, 200))
564 Возвращает LayerId + 1
```

<a id="sym-1148789"></a>

## SWorldCompositionGrid::OnKeyDown

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 568 · function

```
FReply SWorldCompositionGrid::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 568–581

```
570 Если (CommandList->ProcessCommandBindings(InKeyEvent))
572   Возвращает FReply::Handled()
575 Если (WorldModel->GetCommandList()->ProcessCommandBindings(InKeyEvent))
577   Возвращает FReply::Handled()
580 Возвращает SNodePanel::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1148790"></a>

## SWorldCompositionGrid::SupportsKeyboardFocus

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 584 · function

```
bool SWorldCompositionGrid::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 584–587

```
586 Возвращает true
```

<a id="sym-1148791"></a>

## SWorldCompositionGrid::OnSummonContextMenu

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 590 · function

```
TSharedPtr<SWidget> SWorldCompositionGrid::OnSummonContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 590–638

```
592 Если (WorldModel->IsReadOnly())
594   Возвращает SNullWidget::NullWidget
597 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
598 Объявляет — const bool bUpdateVisibilityAttributes = true;
599 Вызывает ArrangeChildren(MyGeometry, ArrangedChildren, bUpdateVisibilityAttributes)
601 Объявляет — const int32 NodeUnderMouseIndex = SWidget::FindChildUnderMouse( ArrangedChildren, MouseEvent );
602 Если (NodeUnderMouseIndex != INDEX_NONE)
605   Объявляет — const FArrangedWidget& NodeGeometry = ArrangedChildren[NodeUnderMouseIndex];
606   Объявляет — const FVector2f MousePositionInNode = NodeGeometry.Geometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
607   Объявляет — TSharedRef<SNode> NodeWidgetUnderMouse = StaticCastSharedRef<SNode>( NodeGeometry.Widget );
609   Если (NodeWidgetUnderMouse->CanBeSelected(MousePositionInNode))
611     Если (!SelectionManager.IsNodeSelected(NodeWidgetUnderMouse->GetObjectBeingDisplayed()))
613       Вызывает SelectionManager.SelectSingleNode(NodeWidgetUnderMouse->GetObjectBeingDisplayed())
617 Иначе
619   Вызывает SelectionManager.ClearSelectionSet()
623 Объявляет — FMenuBuilder MenuBuilder(true, WorldModel->GetCommandList());
624 Вызывает WorldModel->BuildWorldCompositionMenu(MenuBuilder)
625 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
627 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
629 Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuWidget.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
637 Возвращает MenuWidget
```

<a id="sym-1148792"></a>

## SWorldCompositionGrid::PopulateVisibleChildren

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 641 · function

```
void SWorldCompositionGrid::PopulateVisibleChildren(const FGeometry & AllottedGeometry)
```

AST · строки 641–684

```
643 Вызывает VisibleChildren.Empty()
645 Объявляет — FSlateRect PanelRect(FVector2D(0, 0), AllottedGeometry.GetLocalSize());
646 Объявляет — FVector2D ViewStartPos = PanelCoordToGraphCoord(FVector2D(PanelRect.Left, PanelRect.Top));
647 Объявляет — FVector2D ViewEndPos = PanelCoordToGraphCoord(FVector2D(PanelRect.Right, PanelRect.Bottom));
648 Объявляет — FSlateRect ViewRect(ViewStartPos, ViewEndPos);
650 Цикл — for (int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex)
652   Объявляет — const auto Child = StaticCastSharedRef<SWorldTileItem>(Children[ChildIndex]);
653   Объявляет — const auto LevelModel = Child->GetLevelModel();
654   Если (LevelModel->IsVisibleInCompositionView())
656     Объявляет — FSlateRect ChildRect = Child->GetItemRect();
657     Объявляет — FVector2D ChildSize = ChildRect.GetSize();
659     Если (ChildSize.X > 0.f && ChildSize.Y > 0.f && FSlateRect::DoRectanglesIntersect(ChildRect, ViewRect))
663       Вызывает VisibleChildren.Add(Child)
669 Операция — struct FVisibleTilesSorter { FVisibleTilesSorter(const FLevelCollectionModel& InWorldModel) : WorldModel(InWorldModel) {} bool operator()(const TSharedRef<SNodePanel::SNode>& A, const TSharedRef<SNodePanel::SNode>& B) const { TSharedRef<SWorldTileItem> ItemA = StaticCastSharedRef<SWorldTileItem>(A); TSharedRef<SWorldTileItem> ItemB = StaticCastSharedRef<SWorldTileItem>(B); return WorldModel.CompareLevelsZOrder(ItemA->GetLevelModel(), ItemB->GetLevelModel()); } const FLevelCollectionModel& WorldModel; }
683 Вызывает VisibleChildren.Sort(FVisibleTilesSorter(*WorldModel.Get()))
```

<a id="sym-1148793"></a>

## SWorldCompositionGrid::PopulateVisibleChildren::FVisibleTilesSorter::FVisibleTilesSorter

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 671 · function

```
SWorldCompositionGrid::PopulateVisibleChildren::FVisibleTilesSorter::FVisibleTilesSorter(const FLevelCollectionModel & InWorldModel)
```

AST · строки 671–672

```
671 Инициализирует — : WorldModel(InWorldModel)
672 Пустое тело функции.
```

<a id="sym-1148794"></a>

## SWorldCompositionGrid::PopulateVisibleChildren::FVisibleTilesSorter::operator ()

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 673 · function

```
bool SWorldCompositionGrid::PopulateVisibleChildren::FVisibleTilesSorter::operator ()(const TSharedRef<SNodePanel::SNode> & A,const TSharedRef<SNodePanel::SNode> & B) const
```

AST · строки 673–679

```
676 Объявляет — TSharedRef<SWorldTileItem> ItemA = StaticCastSharedRef<SWorldTileItem>(A);
677 Объявляет — TSharedRef<SWorldTileItem> ItemB = StaticCastSharedRef<SWorldTileItem>(B);
678 Возвращает WorldModel.CompareLevelsZOrder(ItemA->GetLevelModel(), ItemB->GetLevelModel())
```

<a id="sym-1148795"></a>

## SWorldCompositionGrid::OnBeginNodeInteraction

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 687 · function

```
void SWorldCompositionGrid::OnBeginNodeInteraction(const TSharedRef<SNode> & InNodeToDrag,const FVector2f & GrabOffset)
```

AST · строки 687–691

```
689 Записывает в bHasNodeInteraction значение true
690 Вызывает SNodePanel::OnBeginNodeInteraction(InNodeToDrag, GrabOffset)
```

<a id="sym-1148796"></a>

## SWorldCompositionGrid::OnEndNodeInteraction

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 694 · function

```
void SWorldCompositionGrid::OnEndNodeInteraction(const TSharedRef<SNode> & InNodeDragged)
```

AST · строки 694–715

```
696 Объявляет — const SWorldTileItem& Item = static_cast<const SWorldTileItem&>(InNodeDragged.Get());
697 Если (Item.IsItemEditable() && !WorldModel->IsLockTilesLocationEnabled())
699   Объявляет — FVector2D AbsoluteDelta = Item.GetLevelModel()->GetLevelTranslationDelta();
700   Объявляет — FIntPoint IntAbsoluteDelta = FIntPoint(AbsoluteDelta.X, AbsoluteDelta.Y);
703   Вызывает WorldModel->UpdateTranslationDelta(WorldModel->GetSelectedLevels(), FVector2D::ZeroVector, false, 0.f)
706   Если (IntAbsoluteDelta != FIntPoint::ZeroValue)
708     Вызывает WorldModel->TranslateLevels(WorldModel->GetSelectedLevels(), IntAbsoluteDelta)
712 Записывает в bHasNodeInteraction значение false
714 Вызывает SNodePanel::OnEndNodeInteraction(InNodeDragged)
```

<a id="sym-1148797"></a>

## SWorldCompositionGrid::OnSelectionChanged

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 718 · function

```
void SWorldCompositionGrid::OnSelectionChanged(const FGraphPanelSelectionSet & SelectedNodes)
```

AST · строки 718–740

```
720 Если (bUpdatingSelection)
722   Завершает вызов без значения
725 Записывает в bUpdatingSelection значение true
726 Объявляет — FLevelModelList SelectedLevels;
728 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
730   Объявляет — TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(*NodeIt);
731   Если (pWidget != NULL)
733     Объявляет — TSharedRef<SWorldTileItem> Item = StaticCastSharedRef<SWorldTileItem>(*pWidget);
734     Вызывает SelectedLevels.Add(Item->GetLevelModel())
738 Вызывает WorldModel->SetSelectedLevels(SelectedLevels)
739 Записывает в bUpdatingSelection значение false
```

<a id="sym-1148798"></a>

## SWorldCompositionGrid::OnUpdateSelection

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 743 · function

```
void SWorldCompositionGrid::OnUpdateSelection()
```

AST · строки 743–775

```
745 Если (bUpdatingSelection)
747   Завершает вызов без значения
750 Записывает в bUpdatingSelection значение true
752 Вызывает SelectionManager.ClearSelectionSet()
753 Объявляет — FLevelModelList SelectedLevels = WorldModel->GetSelectedLevels();
754 Цикл — for (auto It = SelectedLevels.CreateConstIterator(); It; ++It)
756   Вызывает SelectionManager.SetNodeSelection((*It)->GetNodeObject(), true)
759 Если (SelectionManager.AreAnyNodesSelected())
761   Объявляет — FVector2f MinCorner, MaxCorner;
762   Если (GetBoundsForNodes(true, MinCorner, MaxCorner, 0.f))
764     Объявляет — FSlateRect SelectionRect = FSlateRect(GraphCoordToPanelCoord(MinCorner), GraphCoordToPanelCoord(MaxCorner));
765     Объявляет — FSlateRect PanelRect = FSlateRect(FVector2f::ZeroVector, CachedGeometry.GetLocalSize());
766     Объявляет — bool bIsVisible = FSlateRect::DoRectanglesIntersect(PanelRect, SelectionRect);
767     Если (!bIsVisible)
769       Объявляет — FVector2f TargetPosition = MaxCorner/2.f + MinCorner/2.f;
770       Вызывает FitToSelection_Executed()
774 Записывает в bUpdatingSelection значение false
```

<a id="sym-1148799"></a>

## SWorldCompositionGrid::PreWorldOriginOffset

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 778 · function

```
void SWorldCompositionGrid::PreWorldOriginOffset(UWorld * InWorld,FIntVector InSrcOrigin,FIntVector InDstOrigin)
```

AST · строки 778–785

```
780 Если (InWorld && (WorldModel->GetWorld() == InWorld || WorldModel->GetSimulationWorld() == InWorld))
782   Объявляет — FIntVector Offset = InDstOrigin - InSrcOrigin;
783   Вызывает RequestScrollBy(-FVector2D(Offset.X, Offset.Y))
```

<a id="sym-1148800"></a>

## SWorldCompositionGrid::OnNewItemAdded

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 788 · function

```
void SWorldCompositionGrid::OnNewItemAdded(TSharedPtr<FLevelModel> NewItem)
```

Передаёт управление RefreshView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает RefreshView()
```

<a id="sym-1148801"></a>

## SWorldCompositionGrid::FitToSelection_Executed

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 794 · function

```
void SWorldCompositionGrid::FitToSelection_Executed()
```

AST · строки 794–806

```
796 Объявляет — FVector2f MinCorner, MaxCorner;
797 Если (GetBoundsForNodes(true, MinCorner, MaxCorner, 0.f))
800   Записывает в ZoomPadding значение FMath::Abs((MinCorner - MaxCorner).GetMax()) * WorldCompositionGridDefs::ZoomPaddingFraction
801   Если (GetBoundsForNodes(true, MinCorner, MaxCorner, ZoomPadding))
803     Вызывает ZoomToTarget(MinCorner, MaxCorner)
```

<a id="sym-1148802"></a>

## SWorldCompositionGrid::AreAnyItemsSelected

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 809 · function

```
bool SWorldCompositionGrid::AreAnyItemsSelected() const
```

Возвращает результат SelectionManager.AreAnyNodesSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает SelectionManager.AreAnyNodesSelected()
```

<a id="sym-1148803"></a>

## SWorldCompositionGrid::RequestScrollBy

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 814 · function

```
void SWorldCompositionGrid::RequestScrollBy(FVector2D InDelta)
```

AST · строки 814–818

```
816 Записывает в bHasScrollByRequest значение true
817 Записывает в RequestedScrollByValue значение InDelta
```

<a id="sym-1148804"></a>

## SWorldCompositionGrid::MoveLevelLeft_Executed

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 821 · function

```
void SWorldCompositionGrid::MoveLevelLeft_Executed()
```

AST · строки 821–827

```
823 Если (!bHasNodeInteraction)
825   Вызывает WorldModel->TranslateLevels(WorldModel->GetSelectedLevels(), FIntPoint(-1, 0))
```

<a id="sym-1148805"></a>

## SWorldCompositionGrid::MoveLevelRight_Executed

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 829 · function

```
void SWorldCompositionGrid::MoveLevelRight_Executed()
```

AST · строки 829–835

```
831 Если (!bHasNodeInteraction)
833   Вызывает WorldModel->TranslateLevels(WorldModel->GetSelectedLevels(), FIntPoint(+1, 0))
```

<a id="sym-1148806"></a>

## SWorldCompositionGrid::MoveLevelUp_Executed

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 837 · function

```
void SWorldCompositionGrid::MoveLevelUp_Executed()
```

AST · строки 837–843

```
839 Если (!bHasNodeInteraction)
841   Вызывает WorldModel->TranslateLevels(WorldModel->GetSelectedLevels(), FIntPoint(0, -1))
```

<a id="sym-1148807"></a>

## SWorldCompositionGrid::MoveLevelDown_Executed

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 845 · function

```
void SWorldCompositionGrid::MoveLevelDown_Executed()
```

AST · строки 845–851

```
847 Если (!bHasNodeInteraction)
849   Вызывает WorldModel->TranslateLevels(WorldModel->GetSelectedLevels(), FIntPoint(0, +1))
```

<a id="sym-1148808"></a>

## SWorldCompositionGrid::MoveSelectedNodes

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 854 · function

```
void SWorldCompositionGrid::MoveSelectedNodes(const TSharedPtr<SNode> & InNodeToDrag,FVector2f NewPosition)
```

AST · строки 854–877

```
856 Объявляет — auto ItemDragged = StaticCastSharedPtr<SWorldTileItem>(InNodeToDrag);
858 Если (ItemDragged->IsItemEditable() && !WorldModel->IsLockTilesLocationEnabled())
861   Объявляет — float SnappingDistanceWorld = 0.f;
862   Объявляет — const bool bBoundsSnapping = (FSlateApplication::Get().GetModifierKeys().IsControlDown() == false);
863   Если (bBoundsSnapping)
865     Записывает в SnappingDistanceWorld значение BoundsSnappingDistance/GetZoomAmount()
867   Иначе
867     Если (GetDefault<ULevelEditorViewportSettings>()->GridEnabled)
869       Записывает в SnappingDistanceWorld значение GEditor->GetGridSize()
872   Объявляет — FVector2f StartPosition = ItemDragged->GetPosition2f() - UE::Slate::CastToVector2f(ItemDragged->GetLevelModel()->GetLevelTranslationDelta());
873   Объявляет — FVector2f AbsoluteDelta = NewPosition - StartPosition;
875   Вызывает WorldModel->UpdateTranslationDelta(WorldModel->GetSelectedLevels(), FVector2D(AbsoluteDelta), bBoundsSnapping, SnappingDistanceWorld)
```

<a id="sym-1148809"></a>

## SWorldCompositionGrid::CursorToWorldPosition

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 880 · function

```
FVector2D SWorldCompositionGrid::CursorToWorldPosition(const FGeometry & InGeometry,FVector2D InAbsoluteCursorPosition)
```

AST · строки 880–884

```
882 Объявляет — FVector2D ViewSpacePosition = (InAbsoluteCursorPosition - FVector2D(InGeometry.AbsolutePosition))/InGeometry.Scale;
883 Возвращает PanelCoordToGraphCoord(ViewSpacePosition)
```

<a id="sym-1148810"></a>

## SWorldComposition::SWorldComposition

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 920 · function

```
SWorldComposition::SWorldComposition()
```

AST · строки 920–922

```
921 Пустое тело функции.
```

<a id="sym-1148811"></a>

## SWorldComposition::~SWorldComposition

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 924 · function

```
SWorldComposition::~SWorldComposition()
```

AST · строки 924–930

```
926 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
927 Вызывает WorldBrowserModule.OnBrowseWorld.RemoveAll(this)
929 Вызывает OnBrowseWorld(nullptr)
```

<a id="sym-1148812"></a>

## SWorldComposition::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 932 · function

```
void SWorldComposition::Construct(const FArguments & InArgs)
```

AST · строки 932–944

```
934 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
935 Вызывает WorldBrowserModule.OnBrowseWorld.AddSP(this, &SWorldComposition::OnBrowseWorld)
937 Операция — ChildSlot [ SAssignNew(ContentParent, SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) ]
943 Вызывает OnBrowseWorld(InArgs._InWorld)
```

<a id="sym-1148813"></a>

## SWorldComposition::OnBrowseWorld

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 946 · function

```
void SWorldComposition::OnBrowseWorld(UWorld * InWorld)
```

AST · строки 946–971

```
949 Вызывает ContentParent->SetContent(SNullWidget::NullWidget)
950 Записывает в LayersListWrapBox значение nullptr
951 Записывает в NewLayerButton значение nullptr
952 Вызывает NewLayerMenu.Reset()
953 Записывает в GridView значение nullptr
954 Записывает в TileWorldModel значение nullptr
957 Если (InWorld && InWorld->WorldComposition)
960   Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
961   Объявляет — auto SharedWorldModel = WorldBrowserModule.SharedWorldModel(InWorld);
964   Если (SharedWorldModel->IsTileWorld())
966     Записывает в TileWorldModel значение StaticCastSharedPtr<FWorldTileCollectionModel>(SharedWorldModel)
967     Вызывает ContentParent->SetContent(ConstructContentWidget())
968     Вызывает PopulateLayersList()
```

<a id="sym-1148814"></a>

## SWorldComposition::ConstructContentWidget

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 973 · function

```
TSharedRef<SWidget> SWorldComposition::ConstructContentWidget()
```

AST · строки 973–1132

```
975 Возвращает SNew(SVerticalBox) // Layers list +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(LayersListWrapBox, SWrapBox) .UseAllottedSize(true) ] +SVerticalBox::Slot() .FillHeight(1) [ SNew( SOverlay ) // Grid view +SOverlay::Slot() [ SAssignNew(GridView, SWorldCompositionGrid) .InWorldModel(TileWorldModel) ] // Grid view top status bar +SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Current world view scale +SHorizontalBox::Slot() .AutoWidth() [ SNullWidget::NullWidget ] +SHorizontalBox::Slot() .Padding(5,0,0,0) [ SNullWidget::NullWidget ] // World origin position +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush( "WorldBrowser.WorldOrigin" )) ] +SHorizontalBox::Slot() .Padding(5,0,0,0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "WorldBrowser.StatusBarText" ) .Text(this, &SWorldComposition::GetCurrentOriginText) ] // Current level +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(0,0,5,0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "WorldBrowser.StatusBarText" ) .Text(this, &SWorldComposition::GetCurrentLevelText) ] ] ] ] // Grid view bottom status bar +SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Mouse location +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush( "WorldBrowser.MouseLocation" )) ] +SHorizontalBox::Slot() .Padding(5,0,0,0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "WorldBrowser.StatusBarText" ) .Text(this, &SWorldComposition::GetMouseLocationText) ] // Selection marquee rectangle size +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush( "WorldBrowser.MarqueeRectSize" )) ] +SHorizontalBox::Slot() .Padding(5,0,0,0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "WorldBrowser.StatusBarText" ) .Text(this, &SWorldComposition::GetMarqueeSelectionSizeText) ] // World size +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush( "WorldBrowser.WorldSize" )) ] +SHorizontalBox::Slot() .Padding(5,0,5,0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "WorldBrowser.StatusBarText" ) .Text(this, &SWorldComposition::GetWorldSizeText) ] ] ] ] ] // Top-right corner text indicating that simulation is active +SOverlay::Slot() .Padding(20) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(this, &SWorldComposition::IsSimulationVisible) .TextStyle( FAppStyle::Get(), "Graph.SimulatingText" ) .Text(LOCTEXT("SimulatingNotification", "SIMULATING")) ] ]
```

<a id="sym-1148815"></a>

## SWorldComposition::PopulateLayersList

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1134 · function

```
void SWorldComposition::PopulateLayersList()
```

AST · строки 1134–1163

```
1136 Объявляет — TArray<FWorldTileLayer>& AllLayers = TileWorldModel->GetLayers();
1138 Вызывает LayersListWrapBox->ClearChildren()
1139 Перебор — for (auto WorldLayer : AllLayers)
1141   Операция — LayersListWrapBox->AddSlot() .Padding(1,1,0,0) [ SNew(SWorldLayerButton) .InWorldModel(TileWorldModel) .WorldLayer(WorldLayer) ]
1151 Операция — LayersListWrapBox->AddSlot() .Padding(1,1,0,0) [ SAssignNew(NewLayerButton, SButton) .OnClicked(this, &SWorldComposition::NewLayer_Clicked) .ButtonColorAndOpacity(FLinearColor(0.2f, 0.2f, 0.2f, 0.2f)) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("WorldBrowser.AddLayer")) ] ]
```

<a id="sym-1148816"></a>

## SWorldComposition::NewLayer_Clicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1165 · function

```
FReply SWorldComposition::NewLayer_Clicked()
```

AST · строки 1165–1187

```
1167 Если (TileWorldModel->IsReadOnly())
1169   Возвращает FReply::Handled()
1172 Объявляет — TSharedRef<SNewWorldLayerPopup> CreateLayerWidget = SNew(SNewWorldLayerPopup) .OnCreateLayer(this, &SWorldComposition::CreateNewLayer) .DefaultName(LOCTEXT("Layer_DefaultName", "MyLayer").ToString()) .InWorldModel(TileWorldModel);
1178 Записывает в NewLayerMenu значение FSlateApplication::Get().PushMenu( this->AsShared(), FWidgetPath(), CreateLayerWidget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
1186 Возвращает FReply::Handled()
```

<a id="sym-1148817"></a>

## SWorldComposition::CreateNewLayer

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1189 · function

```
FReply SWorldComposition::CreateNewLayer(const FWorldTileLayer & NewLayer)
```

AST · строки 1189–1200

```
1191 Вызывает TileWorldModel->AddManagedLayer(NewLayer)
1192 Вызывает PopulateLayersList()
1194 Если (NewLayerMenu.IsValid())
1196   Вызывает NewLayerMenu.Pin()->Dismiss()
1199 Возвращает FReply::Handled()
```

<a id="sym-1148818"></a>

## SWorldComposition::GetZoomText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1202 · function

```
FText SWorldComposition::GetZoomText() const
```

Возвращает результат GridView->GetZoomText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1202–1205

```
1204 Возвращает GridView->GetZoomText()
```

<a id="sym-1148819"></a>

## SWorldComposition::GetCurrentOriginText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1207 · function

```
FText SWorldComposition::GetCurrentOriginText() const
```

AST · строки 1207–1211

```
1209 Объявляет — UWorld* CurrentWorld = (TileWorldModel->IsSimulating() ? TileWorldModel->GetSimulationWorld() : TileWorldModel->GetWorld());
1210 Возвращает FText::Format(LOCTEXT("PositionXYFmt", "{0}, {1}"), FText::AsNumber(CurrentWorld->OriginLocation.X), FText::AsNumber(CurrentWorld->OriginLocation.Y))
```

<a id="sym-1148820"></a>

## SWorldComposition::GetCurrentLevelText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1213 · function

```
FText SWorldComposition::GetCurrentLevelText() const
```

AST · строки 1213–1224

```
1215 Объявляет — UWorld* CurrentWorld = (TileWorldModel->IsSimulating() ? TileWorldModel->GetSimulationWorld() : TileWorldModel->GetWorld());
1217 Если (CurrentWorld->GetCurrentLevel())
1219   Объявляет — UPackage* Package = CurrentWorld->GetCurrentLevel()->GetOutermost();
1220   Возвращает FText::FromString(FPackageName::GetShortName(Package->GetName()))
1223 Возвращает LOCTEXT("None", "None")
```

<a id="sym-1148821"></a>

## SWorldComposition::GetMouseLocationText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1226 · function

```
FText SWorldComposition::GetMouseLocationText() const
```

AST · строки 1226–1230

```
1228 Объявляет — FVector2D MouseLocation = GridView->GetMouseWorldLocation();
1229 Возвращает FText::Format(LOCTEXT("PositionXYFmt", "{0}, {1}"), FText::AsNumber(FMath::RoundToInt(MouseLocation.X)), FText::AsNumber(FMath::RoundToInt(MouseLocation.Y)))
```

<a id="sym-1148822"></a>

## SWorldComposition::GetMarqueeSelectionSizeText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1232 · function

```
FText SWorldComposition::GetMarqueeSelectionSizeText() const
```

AST · строки 1232–1245

```
1234 Объявляет — FVector2D MarqueeSize = GridView->GetMarqueeWorldSize();
1236 Если (MarqueeSize.X > 0 && MarqueeSize.Y > 0)
1239   Возвращает FText::Format(LOCTEXT("SizeXYFmt", "{0} x {1}"), FText::AsNumber(FMath::RoundToInt(MarqueeSize.X)), FText::AsNumber(FMath::RoundToInt(MarqueeSize.Y)))
1241 Иначе
1243   Возвращает FText::GetEmpty()
```

<a id="sym-1148823"></a>

## SWorldComposition::GetWorldSizeText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1247 · function

```
FText SWorldComposition::GetWorldSizeText() const
```

AST · строки 1247–1260

```
1249 Объявляет — FIntPoint WorldSize = TileWorldModel->GetWorldSize();
1251 Если (WorldSize.X > 0 && WorldSize.Y > 0)
1254   Возвращает FText::Format(LOCTEXT("SizeXYFmt", "{0} x {1}"), FText::AsNumber(WorldSize.X), FText::AsNumber(WorldSize.Y))
1256 Иначе
1258   Возвращает FText::GetEmpty()
```

<a id="sym-1148824"></a>

## SWorldComposition::IsSimulationVisible

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.cpp, строка 1262 · function

```
EVisibility SWorldComposition::IsSimulationVisible() const
```

AST · строки 1262–1265

```
1264 Возвращает (TileWorldModel->IsSimulating() ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1148825"></a>

## SWorldComposition::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 21 · function

```
SWorldComposition::SLATE_BEGIN_ARGS(SWorldComposition)
```

AST · строки 21–23

```
22 Инициализирует — :_InWorld(nullptr)
23 Пустое тело функции.
```

<a id="sym-1148826"></a>

## SWorldComposition::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 24 · prototype

```
SWorldComposition::SLATE_ARGUMENT(UWorld *,InWorld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1148827"></a>

## SWorldComposition::~SWorldComposition

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 28 · prototype

```
SWorldComposition::~SWorldComposition()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148811)

<a id="sym-1148828"></a>

## SWorldComposition::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 30 · prototype

```
void SWorldComposition::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148812)

<a id="sym-1148829"></a>

## SWorldComposition::OnBrowseWorld

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 34 · prototype

```
void SWorldComposition::OnBrowseWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148813)

<a id="sym-1148830"></a>

## SWorldComposition::ConstructContentWidget

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 37 · prototype

```
TSharedRef<SWidget> SWorldComposition::ConstructContentWidget()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148814)

<a id="sym-1148831"></a>

## SWorldComposition::PopulateLayersList

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 40 · prototype

```
void SWorldComposition::PopulateLayersList()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148815)

Комментарий исходника

```
Populate current FWorldTileLayer list to UI
```

<a id="sym-1148832"></a>

## SWorldComposition::NewLayer_Clicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 43 · prototype

```
FReply SWorldComposition::NewLayer_Clicked()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148816)

Комментарий исходника

```
Creates a popup window with New layer parameters
```

<a id="sym-1148833"></a>

## SWorldComposition::CreateNewLayer

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 46 · prototype

```
FReply SWorldComposition::CreateNewLayer(const FWorldTileLayer & NewLayer)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148817)

Комментарий исходника

```
Creates a new managed layer
```

<a id="sym-1148834"></a>

## SWorldComposition::GetZoomText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 49 · prototype

```
FText SWorldComposition::GetZoomText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148818)

Комментарий исходника

```
Top status bar details
```

<a id="sym-1148835"></a>

## SWorldComposition::GetCurrentOriginText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 50 · prototype

```
FText SWorldComposition::GetCurrentOriginText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148819)

<a id="sym-1148836"></a>

## SWorldComposition::GetCurrentLevelText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 51 · prototype

```
FText SWorldComposition::GetCurrentLevelText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148820)

<a id="sym-1148837"></a>

## SWorldComposition::GetMouseLocationText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 54 · prototype

```
FText SWorldComposition::GetMouseLocationText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148821)

Комментарий исходника

```
Bottom status bar details
```

<a id="sym-1148838"></a>

## SWorldComposition::GetMarqueeSelectionSizeText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 55 · prototype

```
FText SWorldComposition::GetMarqueeSelectionSizeText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148822)

<a id="sym-1148839"></a>

## SWorldComposition::GetWorldSizeText

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 56 · prototype

```
FText SWorldComposition::GetWorldSizeText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148823)

<a id="sym-1148840"></a>

## SWorldComposition::IsSimulationVisible

Source/Editor/WorldBrowser/Private/Tiles/SWorldComposition.h, строка 59 · prototype

```
EVisibility SWorldComposition::IsSimulationVisible() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148824)

Комментарий исходника

```
@return whether SIMULATION sign should be visible
```

<a id="sym-1148841"></a>

## SNewWorldLayerPopup::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNewWorldLayerPopup::Construct(const FArguments & InArgs)
```

AST · строки 21–117

```
23 Записывает в OnCreateLayer значение InArgs._OnCreateLayer
24 Записывает в LayerData.Name значение InArgs._DefaultName
28 Объявляет — const auto& AllLayersList = InArgs._InWorldModel->GetLayers();
29 Перебор — for (const auto& WorldLayer : AllLayersList)
31   Вызывает ExistingLayerNames.Add(WorldLayer.Name)
35 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2,2,0,0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Layer_Name", "Name:")) ] +SHorizontalBox::Slot() .Padding(4,0,0,0) [ SNew(SEditableTextBox) .Text(this, &SNewWorldLayerPopup::GetLayerName) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SNewWorldLayerPopup::SetLayerName) .OnTextCommitted(this, &SNewWorldLayerPopup::OnNameCommitted) .ClearKeyboardFocusOnCommit(false) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2,2,0,0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SNewWorldLayerPopup::GetDistanceStreamingState) .OnCheckStateChanged(this, &SNewWorldLayerPopup::OnDistanceStreamingStateChanged) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &SNewWorldLayerPopup::IsDistanceStreamingEnabled) .Value(this, &SNewWorldLayerPopup::GetStreamingDistance) .MinValue(1) .MaxValue(TNumericLimits<int32>::Max()) .OnValueChanged(this, &SNewWorldLayerPopup::SetStreamingDistance) .OnValueCommitted(this, &SNewWorldLayerPopup::OnDistanceCommitted) .LabelPadding(0) .Label() [ SNumericEntryBox<int32>::BuildLabel( LOCTEXT("LayerStreamingDistance", "Streaming distance"), FLinearColor::White, SNumericEntryBox<int32>::RedLabelBackgroundColor ) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2,2,0,0) [ SNew(SButton) .OnClicked(this, &SNewWorldLayerPopup::OnClickedCreate) .IsEnabled(this, &SNewWorldLayerPopup::CanCreateLayer) .Text(LOCTEXT("Layer_Create", "Create")) ] ] ]
```

<a id="sym-1148842"></a>

## SNewWorldLayerPopup::OnClickedCreate

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 120 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SNewWorldLayerPopup::OnClickedCreate()
```

Возвращает результат TryCreateLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает TryCreateLayer()
```

<a id="sym-1148843"></a>

## SNewWorldLayerPopup::OnNameCommitted

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 125 · function

```
void SNewWorldLayerPopup::OnNameCommitted(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 125–131

```
127 Если (CommitType == ETextCommit::OnEnter)
129   Вызывает TryCreateLayer()
```

<a id="sym-1148844"></a>

## SNewWorldLayerPopup::OnDistanceCommitted

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 133 · function

```
void SNewWorldLayerPopup::OnDistanceCommitted(int32 InValue,ETextCommit::Type CommitType)
```

AST · строки 133–139

```
135 Если (CommitType == ETextCommit::OnEnter)
137   Вызывает TryCreateLayer()
```

<a id="sym-1148845"></a>

## SNewWorldLayerPopup::TryCreateLayer

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 141 · function

```
FReply SNewWorldLayerPopup::TryCreateLayer()
```

AST · строки 141–150

```
143 Если (CanCreateLayer())
145   Возвращает OnCreateLayer.Execute(LayerData)
149 Возвращает FReply::Unhandled()
```

<a id="sym-1148846"></a>

## SNewWorldLayerPopup::CanCreateLayer

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 152 · function

```
bool SNewWorldLayerPopup::CanCreateLayer() const
```

AST · строки 152–160

```
154 Объявляет — const bool bValidStreamingDistance = LayerData.DistanceStreamingEnabled ? LayerData.StreamingDistance > 0 : true;
156 Возвращает (bValidStreamingDistance && LayerData.Name.Len() > 0 && !ExistingLayerNames.Contains(LayerData.Name) && OnCreateLayer.IsBound())
```

<a id="sym-1148847"></a>

## SLayerCheckBox::SetOnLayerDoubleClicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 169 · function

```
void SLayerCheckBox::SetOnLayerDoubleClicked(const FOnClicked & NewLayerDoubleClicked)
```

Выполняет присваивание OnLayerDoubleClicked из NewLayerDoubleClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в OnLayerDoubleClicked значение NewLayerDoubleClicked
```

<a id="sym-1148848"></a>

## SLayerCheckBox::SetOnLayerCtrlClicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 174 · function

```
void SLayerCheckBox::SetOnLayerCtrlClicked(const FOnClicked & NewLayerCtrlClicked)
```

Выполняет присваивание OnLayerCtrlClicked из NewLayerCtrlClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в OnLayerCtrlClicked значение NewLayerCtrlClicked
```

<a id="sym-1148849"></a>

## SLayerCheckBox::OnMouseButtonDoubleClick

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 179 · function

```
FReply SLayerCheckBox::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 179–189

```
181 Если (OnLayerDoubleClicked.IsBound())
183   Возвращает OnLayerDoubleClicked.Execute()
185 Иначе
187   Возвращает SCheckBox::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-1148850"></a>

## SLayerCheckBox::OnMouseButtonUp

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 191 · function

```
FReply SLayerCheckBox::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 191–212

```
193 Если (!InMouseEvent.IsControlDown())
195   Возвращает SCheckBox::OnMouseButtonUp(InMyGeometry, InMouseEvent)
198 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
200   Записывает в bIsPressed значение false
202   Если (IsHovered() && HasMouseCapture())
204     Если (OnLayerCtrlClicked.IsBound())
206       Возвращает OnLayerCtrlClicked.Execute()
211 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1148851"></a>

## SWorldLayerButton::~SWorldLayerButton

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 224 · function

```
SWorldLayerButton::~SWorldLayerButton()
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-1148852"></a>

## SWorldLayerButton::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 228 · function

```
void SWorldLayerButton::Construct(const FArguments & InArgs)
```

AST · строки 228–258

```
230 Записывает в WorldModel значение InArgs._InWorldModel
231 Записывает в WorldLayer значение InArgs._WorldLayer
233 Объявляет — TSharedPtr<SLayerCheckBox> CheckBox;
235 Операция — ChildSlot [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.2f)) .BorderImage(FAppStyle::GetBrush("ContentBrowser.FilterButtonBorder")) [ SAssignNew(CheckBox, SLayerCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .OnCheckStateChanged(this, &SWorldLayerButton::OnCheckStateChanged) .IsChecked(this, &SWorldLayerButton::IsChecked) .OnGetMenuContent(this, &SWorldLayerButton::GetRightClickMenu) .ToolTipText(this, &SWorldLayerButton::GetToolTipText) .Padding(3) [ SNew(STextBlock) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(FText::FromString(WorldLayer.Name)) ] ] ]
256 Вызывает CheckBox->SetOnLayerCtrlClicked(FOnClicked::CreateSP(this, &SWorldLayerButton::OnCtrlClicked))
257 Вызывает CheckBox->SetOnLayerDoubleClicked(FOnClicked::CreateSP(this, &SWorldLayerButton::OnDoubleClicked))
```

<a id="sym-1148853"></a>

## SWorldLayerButton::OnCheckStateChanged

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 260 · function

```
void SWorldLayerButton::OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 260–270

```
262 Если (NewState == ECheckBoxState::Checked)
264   Вызывает WorldModel->SetSelectedLayer(WorldLayer)
266 Иначе
268   Вызывает WorldModel->SetSelectedLayers(TArray<FWorldTileLayer>())
```

<a id="sym-1148854"></a>

## SWorldLayerButton::IsChecked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 272 · function

```
ECheckBoxState SWorldLayerButton::IsChecked() const
```

AST · строки 272–275

```
274 Возвращает WorldModel->IsLayerSelected(WorldLayer) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1148855"></a>

## SWorldLayerButton::OnDoubleClicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 278 · function

```
FReply SWorldLayerButton::OnDoubleClicked()
```

AST · строки 278–281

```
280 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1148856"></a>

## SWorldLayerButton::OnCtrlClicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 283 · function

```
FReply SWorldLayerButton::OnCtrlClicked()
```

AST · строки 283–287

```
285 Вызывает WorldModel->ToggleLayerSelection(WorldLayer)
286 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1148857"></a>

## SWorldLayerButton::GetRightClickMenu

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 289 · function

```
TSharedRef<SWidget> SWorldLayerButton::GetRightClickMenu()
```

AST · строки 289–292

```
291 Возвращает SNullWidget::NullWidget
```

<a id="sym-1148858"></a>

## SWorldLayerButton::GetToolTipText

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.cpp, строка 294 · function

```
FText SWorldLayerButton::GetToolTipText() const
```

AST · строки 294–304

```
296 Если (WorldLayer.DistanceStreamingEnabled)
298   Возвращает FText::Format(LOCTEXT("Layer_Distance_Tooltip", "Streaming Distance: {0}"), FText::AsNumber(WorldLayer.StreamingDistance))
300 Иначе
302   Возвращает FText(LOCTEXT("Layer_DisabledDistance_Tooltip", "Distance Streaming Disabled"))
```

<a id="sym-1148859"></a>

## SWorldLayerButton::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 23 · function

```
SWorldLayerButton::SLATE_BEGIN_ARGS(SWorldLayerButton)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1148860"></a>

## SWorldLayerButton::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 26 · prototype

```
SWorldLayerButton::SLATE_ARGUMENT(FWorldTileLayer,WorldLayer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Data for the asset this item represents
```

<a id="sym-1148861"></a>

## SWorldLayerButton::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 31 · prototype

```
void SWorldLayerButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148852)

<a id="sym-1148862"></a>

## SWorldLayerButton::OnCheckStateChanged

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 32 · prototype

```
void SWorldLayerButton::OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148853)

<a id="sym-1148863"></a>

## SWorldLayerButton::IsChecked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 33 · prototype

```
ECheckBoxState SWorldLayerButton::IsChecked() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148854)

<a id="sym-1148864"></a>

## SWorldLayerButton::OnDoubleClicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 34 · prototype

```
FReply SWorldLayerButton::OnDoubleClicked()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148855)

<a id="sym-1148865"></a>

## SWorldLayerButton::OnCtrlClicked

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 35 · prototype

```
FReply SWorldLayerButton::OnCtrlClicked()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148856)

<a id="sym-1148866"></a>

## SWorldLayerButton::GetRightClickMenu

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 36 · prototype

```
TSharedRef<SWidget> SWorldLayerButton::GetRightClickMenu()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148857)

<a id="sym-1148867"></a>

## SWorldLayerButton::GetToolTipText

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 37 · prototype

```
FText SWorldLayerButton::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148858)

<a id="sym-1148868"></a>

## SNewWorldLayerPopup::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 50 · function

```
SNewWorldLayerPopup::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnCreateLayer,const FWorldTileLayer &)
```

Границы Ctags · строки 50–53

```
53 Пустое тело функции.
```

<a id="sym-1148869"></a>

## SNewWorldLayerPopup::SLATE_EVENT

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 54 · prototype

```
SNewWorldLayerPopup::SLATE_EVENT(FOnCreateLayer,OnCreateLayer)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1148870"></a>

## SNewWorldLayerPopup::GetStreamingDistance

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 61 · function

```
TOptional<int32> SNewWorldLayerPopup::GetStreamingDistance() const
```

AST · строки 61–64

```
63 Возвращает LayerData.StreamingDistance
```

<a id="sym-1148871"></a>

## SNewWorldLayerPopup::GetDistanceStreamingState

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 66 · function

```
ECheckBoxState SNewWorldLayerPopup::GetDistanceStreamingState() const
```

AST · строки 66–69

```
68 Возвращает IsDistanceStreamingEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1148872"></a>

## SNewWorldLayerPopup::IsDistanceStreamingEnabled

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 71 · function

```
bool SNewWorldLayerPopup::IsDistanceStreamingEnabled() const
```

AST · строки 71–74

```
73 Возвращает LayerData.DistanceStreamingEnabled
```

<a id="sym-1148873"></a>

## SNewWorldLayerPopup::OnDistanceStreamingStateChanged

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 76 · function

```
void SNewWorldLayerPopup::OnDistanceStreamingStateChanged(ECheckBoxState NewState)
```

Передаёт управление SetDistanceStreamingState с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает SetDistanceStreamingState(NewState == ECheckBoxState::Checked)
```

<a id="sym-1148874"></a>

## SNewWorldLayerPopup::GetLayerName

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 81 · function

```
FText SNewWorldLayerPopup::GetLayerName() const
```

Возвращает результат FText::FromString с аргументами LayerData.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FText::FromString(LayerData.Name)
```

<a id="sym-1148875"></a>

## SNewWorldLayerPopup::OnClickedCreate

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 87 · prototype

```
FReply SNewWorldLayerPopup::OnClickedCreate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1148876"></a>

## SNewWorldLayerPopup::OnNameCommitted

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 89 · prototype

```
void SNewWorldLayerPopup::OnNameCommitted(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148843)

<a id="sym-1148877"></a>

## SNewWorldLayerPopup::OnDistanceCommitted

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 90 · prototype

```
void SNewWorldLayerPopup::OnDistanceCommitted(int32 InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148844)

<a id="sym-1148878"></a>

## SNewWorldLayerPopup::TryCreateLayer

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 93 · prototype

```
FReply SNewWorldLayerPopup::TryCreateLayer()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148845)

Комментарий исходника

```
Try to create a new streaming layer
```

<a id="sym-1148879"></a>

## SNewWorldLayerPopup::CanCreateLayer

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 95 · prototype

```
bool SNewWorldLayerPopup::CanCreateLayer() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148846)

<a id="sym-1148880"></a>

## SNewWorldLayerPopup::SetLayerName

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 97 · function

```
void SNewWorldLayerPopup::SetLayerName(const FText & InText)
```

AST · строки 97–100

```
99 Записывает в LayerData.Name значение InText.ToString()
```

<a id="sym-1148881"></a>

## SNewWorldLayerPopup::SetStreamingDistance

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 102 · function

```
void SNewWorldLayerPopup::SetStreamingDistance(int32 InValue)
```

Выполняет присваивание LayerData.StreamingDistance из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в LayerData.StreamingDistance значение InValue
```

<a id="sym-1148882"></a>

## SNewWorldLayerPopup::SetDistanceStreamingState

Source/Editor/WorldBrowser/Private/Tiles/SWorldLayers.h, строка 107 · function

```
void SNewWorldLayerPopup::SetDistanceStreamingState(bool bIsEnabled)
```

Выполняет присваивание LayerData.DistanceStreamingEnabled из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в LayerData.DistanceStreamingEnabled значение bIsEnabled
```

<a id="sym-1148883"></a>

## SWorldTileImage::OnPaint

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 22 · function

```
int32 SWorldTileImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 22–39

```
24 Объявляет — const FSlateBrush* ImageBrush = GetImageAttribute().Get();
26 Если ((ImageBrush != nullptr) && (ImageBrush->DrawAs != ESlateBrushDrawType::NoDrawType))
28   Объявляет — const bool bIsEnabled = EditableTile.Get() && ShouldBeEnabled(bParentEnabled);
29   Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
30   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ImageBrush, DrawEffects | ESlateDrawEffect::IgnoreTextureAlpha, FColor::White)
38 Возвращает LayerId
```

<a id="sym-1148884"></a>

## SWorldTileItem::SWorldTileItem

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 45 · function

```
SWorldTileItem::SWorldTileItem()
```

AST · строки 45–50

```
46 Инициализирует — : bAffectedByMarquee(false) , bNeedRefresh(false) , bIsDragging(false)
49 Пустое тело функции.
```

<a id="sym-1148885"></a>

## SWorldTileItem::~SWorldTileItem

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 52 · function

```
SWorldTileItem::~SWorldTileItem()
```

AST · строки 52–57

```
54 Вызывает ThumbnailImageWidget->SetImage(nullptr)
55 Вызывает ThumbnailCollection->UnregisterTile(*TileModel.Get())
56 Вызывает TileModel->ChangedEvent.RemoveAll(this)
```

<a id="sym-1148886"></a>

## SWorldTileItem::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 59 · function

```
void SWorldTileItem::Construct(const FArguments & InArgs)
```

AST · строки 59–80

```
61 Записывает в WorldModel значение InArgs._InWorldModel
62 Записывает в TileModel значение InArgs._InItemModel
63 Записывает в ThumbnailCollection значение InArgs._InThumbnailCollection
65 Вызывает TileModel->ChangedEvent.AddSP(this, &SWorldTileItem::RequestRefresh)
67 Операция — GetOrAddSlot( ENodeZone::Center ) [ SAssignNew(ThumbnailImageWidget, SWorldTileImage) .EditableTile(this, &SWorldTileItem::IsItemEnabled) ]
73 Вызывает ThumbnailCollection->RegisterTile(*TileModel.Get())
74 Объявляет — const FSlateBrush* TileBrush = ThumbnailCollection->GetTileBrush(*TileModel.Get());
75 Вызывает ThumbnailImageWidget->SetImage(TileBrush)
77 Вызывает SetToolTip(CreateToolTipWidget())
79 Записывает в bNeedRefresh значение true
```

<a id="sym-1148887"></a>

## SWorldTileItem::RequestRefresh

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 82 · function

```
void SWorldTileItem::RequestRefresh()
```

Выполняет присваивание bNeedRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bNeedRefresh значение true
```

<a id="sym-1148888"></a>

## SWorldTileItem::GetObjectBeingDisplayed

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 87 · function

```
UObject * SWorldTileItem::GetObjectBeingDisplayed() const
```

Возвращает результат TileModel->GetNodeObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает TileModel->GetNodeObject()
```

<a id="sym-1148889"></a>

## SWorldTileItem::CreateToolTipWidget

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 93 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SToolTip> SWorldTileItem::CreateToolTipWidget()
```

AST · строки 93–208

```
95 Объявляет — TSharedPtr<SToolTip> TooltipWidget;
97 Операция — SAssignNew(TooltipWidget, SToolTip) .TextMargin(2) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ SNew(SVerticalBox) // Level name section +SVerticalBox::Slot() .AutoHeight() .Padding(0,0,0,4) [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) // Level name +SHorizontalBox::Slot() .Padding(6,0,0,0) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text(this, &SWorldTileItem::GetLevelNameText) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) ] ] ] ] // Tile info section +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SUniformGridPanel) // Tile position +SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("Item_OriginOffset", "Position:")) ] +SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SWorldTileItem::GetPositionText) ] // Tile bounds +SUniformGridPanel::Slot(0, 1) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("Item_BoundsExtent", "Extent:")) ] +SUniformGridPanel::Slot(1, 1) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SWorldTileItem::GetBoundsExtentText) ] // Layer name +SUniformGridPanel::Slot(0, 2) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("Item_Name", "Layer Name:")) ] +SUniformGridPanel::Slot(1, 2) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SWorldTileItem::GetLevelLayerNameText) ] // Streaming distance +SUniformGridPanel::Slot(0, 3) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("Item_Distance", "Streaming Distance:")) ] +SUniformGridPanel::Slot(1, 3) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(this, &SWorldTileItem::GetLevelLayerDistanceText) ] ] ] ]
207 Возвращает TooltipWidget.ToSharedRef()
```

<a id="sym-1148890"></a>

## SWorldTileItem::GetPosition2f

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 211 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FVector2f SWorldTileItem::GetPosition2f() const
```

AST · строки 211–214

```
213 Возвращает UE::Slate::CastToVector2f(TileModel->GetLevelPosition2D())
```

<a id="sym-1148891"></a>

## SWorldTileItem::GetLevelModel

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 216 · function

```
TSharedPtr<FLevelModel> SWorldTileItem::GetLevelModel() const
```

AST · строки 216–219

```
218 Возвращает StaticCastSharedPtr<FLevelModel>(TileModel)
```

<a id="sym-1148892"></a>

## SWorldTileItem::GetShadowBrush

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 221 · function

```
const FSlateBrush * SWorldTileItem::GetShadowBrush(bool bSelected) const
```

AST · строки 221–224

```
223 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.CompactNode.ShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-1148893"></a>

## SWorldTileItem::GetDiffHighlightBrushes

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 226 · function

```
void SWorldTileItem::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

AST · строки 226–230

```
228 Записывает в BackgroundOut значение FAppStyle::GetBrush(TEXT("Graph.CompactNode.DiffHighlight"))
229 Записывает в ForegroundOut значение FAppStyle::GetBrush(TEXT("Graph.CompactNode.DiffHighlightShading"))
```

<a id="sym-1148894"></a>

## SWorldTileItem::GetItemWidth

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 232 · function

```
FOptionalSize SWorldTileItem::GetItemWidth() const
```

AST · строки 232–235

```
234 Возвращает FOptionalSize(TileModel->GetLevelSize2D().X)
```

<a id="sym-1148895"></a>

## SWorldTileItem::GetItemHeight

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 237 · function

```
FOptionalSize SWorldTileItem::GetItemHeight() const
```

AST · строки 237–240

```
239 Возвращает FOptionalSize(TileModel->GetLevelSize2D().Y)
```

<a id="sym-1148896"></a>

## SWorldTileItem::GetItemRect

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 242 · function

```
FSlateRect SWorldTileItem::GetItemRect() const
```

AST · строки 242–247

```
244 Объявляет — FVector2f LevelSize = UE::Slate::CastToVector2f(TileModel->GetLevelSize2D());
245 Объявляет — FVector2f LevelPos = GetPosition2f();
246 Возвращает FSlateRect(LevelPos, LevelPos + LevelSize)
```

<a id="sym-1148897"></a>

## SWorldTileItem::GetToolTip

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 249 · function

```
TSharedPtr<IToolTip> SWorldTileItem::GetToolTip()
```

AST · строки 249–258

```
252 Если (TileModel->GetLevelTranslationDelta().SizeSquared() > FMath::Square(KINDA_SMALL_NUMBER))
254   Возвращает NULL
257 Возвращает SNodePanel::SNode::GetToolTip()
```

<a id="sym-1148898"></a>

## SWorldTileItem::GetDesiredSizeForMarquee2f

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 260 · function

```
FVector2f SWorldTileItem::GetDesiredSizeForMarquee2f() const
```

AST · строки 260–269

```
263 Если (!WorldModel->PassesAllFilters(*TileModel))
265   Возвращает FVector2f::ZeroVector
268 Возвращает SNodePanel::SNode::GetDesiredSizeForMarquee2f()
```

<a id="sym-1148899"></a>

## SWorldTileItem::ComputeDesiredSize

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 271 · function

```
FVector2D SWorldTileItem::ComputeDesiredSize(float) const
```

Возвращает результат TileModel->GetLevelSize2D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает TileModel->GetLevelSize2D()
```

<a id="sym-1148900"></a>

## SWorldTileItem::OnPaint

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 276 · function

```
int32 SWorldTileItem::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & ClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 276–324

```
278 Объявляет — const bool bIsVisible = FSlateRect::DoRectanglesIntersect(AllottedGeometry.GetLayoutBoundingRect(), ClippingRect);
280 Если (bIsVisible)
283   Если (bNeedRefresh && !ThumbnailCollection->IsOnCooldown())
285     Записывает в bNeedRefresh значение false
286     Объявляет — const FSlateBrush* TileBrush = ThumbnailCollection->UpdateTileThumbnail(*TileModel.Get());
287     Вызывает ThumbnailImageWidget->SetImage(TileBrush)
290   Записывает в LayerId значение SNodePanel::SNode::OnPaint(Args, AllottedGeometry, ClippingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
292   Объявляет — const bool bSelected = (IsItemSelected() || bAffectedByMarquee);
293   Объявляет — const int32* PreviewLODIndex = WorldModel->GetPreviewStreamingLevels().Find(TileModel->TileDetails->PackageName);
294   Объявляет — const bool bHighlighted = (PreviewLODIndex != nullptr);
297   Если (bSelected || bHighlighted)
300     Объявляет — const FVector2D InflateAmount = FVector2D(4, 4);
301     Объявляет — const float Scale = 0.5f;
302     Объявляет — FSlateLayoutTransform LayoutTransform(Scale, AllottedGeometry.GetAccumulatedLayoutTransform().GetTranslation() - InflateAmount);
303     Объявляет — FSlateRenderTransform SlateRenderTransform(Scale, AllottedGeometry.GetAccumulatedRenderTransform().GetTranslation() - InflateAmount);
304     Объявляет — FPaintGeometry SelectionGeometry(LayoutTransform, SlateRenderTransform, (AllottedGeometry.GetLocalSize()*AllottedGeometry.Scale + InflateAmount*2)/Scale, !SlateRenderTransform.IsIdentity());
305     Объявляет — FLinearColor HighlightColor = FLinearColor::White;
306     Если (PreviewLODIndex)
309       Записывает в HighlightColor значение (*PreviewLODIndex == INDEX_NONE) ? FLinearColor::Green : FLinearColor(0.3f,1.0f,0.3f)
312     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, SelectionGeometry, GetShadowBrush(bSelected || bHighlighted), ESlateDrawEffect::None, HighlightColor )
323 Возвращает LayerId
```

<a id="sym-1148901"></a>

## SWorldTileItem::OnMouseButtonDoubleClick

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 326 · function

```
FReply SWorldTileItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 326–330

```
328 Вызывает TileModel->MakeLevelCurrent()
329 Возвращает FReply::Handled()
```

<a id="sym-1148902"></a>

## SWorldTileItem::GetLevelNameText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 332 · function

```
FText SWorldTileItem::GetLevelNameText() const
```

AST · строки 332–335

```
334 Возвращает FText::FromString(TileModel->GetDisplayName())
```

<a id="sym-1148903"></a>

## SWorldTileItem::GetPositionText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 337 · function

```
FText SWorldTileItem::GetPositionText() const
```

AST · строки 337–353

```
339 Объявляет — FIntVector Position = TileModel->GetRelativeLevelPosition();
340 Объявляет — bool bLocked = WorldModel->IsLockTilesLocationEnabled();
342 Объявляет — FTextFormat TextFormat;
343 Если (bLocked)
345   Записывает в TextFormat значение LOCTEXT("PositionXYZFmtLocked", "{0}, {1}, {2} (Locked)")
347 Иначе
349   Записывает в TextFormat значение LOCTEXT("PositionXYZFmt", "{0}, {1}, {2}")
352 Возвращает FText::Format(TextFormat, FText::AsNumber(Position.X), FText::AsNumber(Position.Y), FText::AsNumber(Position.Z))
```

<a id="sym-1148904"></a>

## SWorldTileItem::GetBoundsExtentText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 355 · function

```
FText SWorldTileItem::GetBoundsExtentText() const
```

AST · строки 355–359

```
357 Объявляет — FVector2D Size = TileModel->GetLevelSize2D();
358 Возвращает FText::Format(LOCTEXT("PositionXYFmt", "{0}, {1}"), FText::AsNumber(FMath::RoundToInt(Size.X*0.5f)), FText::AsNumber(FMath::RoundToInt(Size.Y*0.5f)))
```

<a id="sym-1148905"></a>

## SWorldTileItem::GetLevelLayerNameText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 361 · function

```
FText SWorldTileItem::GetLevelLayerNameText() const
```

Возвращает результат FText::FromString с аргументами TileModel->TileDetails->Layer.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает FText::FromString(TileModel->TileDetails->Layer.Name)
```

<a id="sym-1148906"></a>

## SWorldTileItem::GetLevelLayerDistanceText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 366 · function

```
FText SWorldTileItem::GetLevelLayerDistanceText() const
```

AST · строки 366–376

```
368 Если (TileModel->TileDetails->Layer.DistanceStreamingEnabled)
370   Возвращает FText::AsNumber(TileModel->TileDetails->Layer.StreamingDistance)
372 Иначе
374   Возвращает FText(LOCTEXT("DistanceStreamingDisabled", "Distance Streaming Disabled"))
```

<a id="sym-1148907"></a>

## SWorldTileItem::IsItemEditable

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 378 · function

```
bool SWorldTileItem::IsItemEditable() const
```

Возвращает результат TileModel->IsEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает TileModel->IsEditable()
```

<a id="sym-1148908"></a>

## SWorldTileItem::IsItemSelected

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 383 · function

```
bool SWorldTileItem::IsItemSelected() const
```

Возвращает результат TileModel->GetLevelSelectionFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает TileModel->GetLevelSelectionFlag()
```

<a id="sym-1148909"></a>

## SWorldTileItem::IsItemEnabled

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.cpp, строка 388 · function

```
bool SWorldTileItem::IsItemEnabled() const
```

AST · строки 388–398

```
390 Если (WorldModel->IsSimulating())
392   Возвращает TileModel->IsVisibleInEditor()
394 Иначе
396   Возвращает TileModel->IsEditable()
```

<a id="sym-1148910"></a>

## SWorldTileImage::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 27 · function

```
SWorldTileImage::SLATE_BEGIN_ARGS(SWorldTileImage)
```

AST · строки 27–29

```
28 Инициализирует — : _EditableTile(false)
29 Пустое тело функции.
```

<a id="sym-1148911"></a>

## SWorldTileImage::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 34 · function

```
void SWorldTileImage::Construct(const FArguments & InArgs)
```

Выполняет присваивание EditableTile из InArgs._EditableTile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в EditableTile значение InArgs._EditableTile
```

<a id="sym-1148912"></a>

## SWorldTileImage::OnPaint

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 39 · prototype

```
int32 SWorldTileImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148883)

<a id="sym-1148913"></a>

## SWorldTileItem::SLATE_BEGIN_ARGS

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 53 · function

```
SWorldTileItem::SLATE_BEGIN_ARGS(SWorldTileItem)
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-1148914"></a>

## SWorldTileItem::SLATE_ARGUMENT

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 56 · prototype

```
SWorldTileItem::SLATE_ARGUMENT(TSharedPtr<FWorldTileCollectionModel>,InWorldModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The world data
```

<a id="sym-1148915"></a>

## SWorldTileItem::~SWorldTileItem

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 64 · prototype

```
SWorldTileItem::~SWorldTileItem()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148885)

<a id="sym-1148916"></a>

## SWorldTileItem::Construct

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 66 · prototype

```
void SWorldTileItem::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148886)

<a id="sym-1148917"></a>

## SWorldTileItem::GetDesiredSizeForMarquee2f

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 69 · prototype

```
FVector2f SWorldTileItem::GetDesiredSizeForMarquee2f() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148898)

Комментарий исходника

```
SNodePanel::SNode interface start
```

<a id="sym-1148918"></a>

## SWorldTileItem::GetObjectBeingDisplayed

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 70 · prototype

```
UObject * SWorldTileItem::GetObjectBeingDisplayed() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148888)

<a id="sym-1148919"></a>

## SWorldTileItem::GetPosition2f

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 71 · prototype

```
FVector2f SWorldTileItem::GetPosition2f() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1148920"></a>

## SWorldTileItem::GetShadowBrush

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 72 · prototype

```
const FSlateBrush * SWorldTileItem::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148892)

<a id="sym-1148921"></a>

## SWorldTileItem::GetDiffHighlightBrushes

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 73 · prototype

```
void SWorldTileItem::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148893)

<a id="sym-1148922"></a>

## SWorldTileItem::RequestRefresh

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 77 · prototype

```
void SWorldTileItem::RequestRefresh()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148887)

Комментарий исходника

```
@return Deferred item refresh
```

<a id="sym-1148923"></a>

## SWorldTileItem::GetLevelModel

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 80 · prototype

```
TSharedPtr<FLevelModel> SWorldTileItem::GetLevelModel() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148891)

Комментарий исходника

```
@return LevelModel associated with this item
```

<a id="sym-1148924"></a>

## SWorldTileItem::GetItemWidth

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 83 · prototype

```
FOptionalSize SWorldTileItem::GetItemWidth() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148894)

Комментарий исходника

```
@return Item width in world units
```

<a id="sym-1148925"></a>

## SWorldTileItem::GetItemHeight

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 86 · prototype

```
FOptionalSize SWorldTileItem::GetItemHeight() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148895)

Комментарий исходника

```
@return Item height in world units
```

<a id="sym-1148926"></a>

## SWorldTileItem::GetItemRect

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 89 · prototype

```
FSlateRect SWorldTileItem::GetItemRect() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148896)

Комментарий исходника

```
@return Rectangle in world units for this item as FSlateRect
```

<a id="sym-1148927"></a>

## SWorldTileItem::IsItemEditable

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 92 · prototype

```
bool SWorldTileItem::IsItemEditable() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148907)

Комментарий исходника

```
@return Whether this item can be edited (loaded and not locked)
```

<a id="sym-1148928"></a>

## SWorldTileItem::IsItemSelected

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 95 · prototype

```
bool SWorldTileItem::IsItemSelected() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148908)

Комментарий исходника

```
@return Whether this item is selected
```

<a id="sym-1148929"></a>

## SWorldTileItem::IsItemEnabled

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 98 · prototype

```
bool SWorldTileItem::IsItemEnabled() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148909)

Комментарий исходника

```
@return Whether this item is enabled
```

<a id="sym-1148930"></a>

## SWorldTileItem::GetToolTip

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 102 · prototype

```
TSharedPtr<IToolTip> SWorldTileItem::GetToolTip()
```

[Разбор связанной реализации](symbols-1149.md#sym-1148897)

Комментарий исходника

```
SWidget interface start
```

<a id="sym-1148931"></a>

## SWorldTileItem::ComputeDesiredSize

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 103 · prototype

```
FVector2D SWorldTileItem::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148899)

<a id="sym-1148932"></a>

## SWorldTileItem::OnPaint

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 104 · prototype

```
int32 SWorldTileItem::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148900)

<a id="sym-1148933"></a>

## SWorldTileItem::OnMouseButtonDoubleClick

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 105 · prototype

```
FReply SWorldTileItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1149.md#sym-1148901)

<a id="sym-1148934"></a>

## SWorldTileItem::CreateToolTipWidget

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 108 · prototype

```
TSharedRef<SToolTip> SWorldTileItem::CreateToolTipWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-1148935"></a>

## SWorldTileItem::GetLevelNameText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 111 · prototype

```
FText SWorldTileItem::GetLevelNameText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148902)

Комментарий исходника

```
Tile tooltips fields
```

<a id="sym-1148936"></a>

## SWorldTileItem::GetPositionText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 112 · prototype

```
FText SWorldTileItem::GetPositionText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148903)

<a id="sym-1148937"></a>

## SWorldTileItem::GetBoundsExtentText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 113 · prototype

```
FText SWorldTileItem::GetBoundsExtentText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148904)

<a id="sym-1148938"></a>

## SWorldTileItem::GetLevelLayerNameText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 114 · prototype

```
FText SWorldTileItem::GetLevelLayerNameText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148905)

<a id="sym-1148939"></a>

## SWorldTileItem::GetLevelLayerDistanceText

Source/Editor/WorldBrowser/Private/Tiles/SWorldTileItem.h, строка 115 · prototype

```
FText SWorldTileItem::GetLevelLayerDistanceText() const
```

[Разбор связанной реализации](symbols-1149.md#sym-1148906)

<a id="sym-1148940"></a>

## FWorldTileCollectionModel::FWorldTileCollectionModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 61 · function

```
FWorldTileCollectionModel::FWorldTileCollectionModel()
```

AST · строки 61–67

```
62 Инициализирует — : FLevelCollectionModel() , PreviewLocation(0.0f,0.0f,0.0f) , bIsSavingLevel(false) , bMeshProxyAvailable(false)
66 Пустое тело функции.
```

<a id="sym-1148941"></a>

## FWorldTileCollectionModel::~FWorldTileCollectionModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 69 · function

```
FWorldTileCollectionModel::~FWorldTileCollectionModel()
```

AST · строки 69–82

```
72 Вызывает FlushAsyncLoading()
74 Записывает в CurrentWorld значение NULL
76 Вызывает GEditor->UnregisterForUndo(this)
77 Вызывает FCoreDelegates::PreWorldOriginOffset.RemoveAll(this)
78 Вызывает FCoreDelegates::PostWorldOriginOffset.RemoveAll(this)
79 Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
80 Вызывает FEditorDelegates::PostSaveWorldWithContext.RemoveAll(this)
81 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-1148942"></a>

## FWorldTileCollectionModel::Initialize

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 84 · function

```
void FWorldTileCollectionModel::Initialize(UWorld * InWorld)
```

AST · строки 84–104

```
87 Объявляет — FWorldTileLayer Layer;
88 Вызывает ManagedLayers.Empty()
89 Вызывает ManagedLayers.Add(Layer)
91 Вызывает GEditor->RegisterForUndo(this)
92 Вызывает FCoreDelegates::PreWorldOriginOffset.AddSP(this, &FWorldTileCollectionModel::PreWorldOriginOffset)
93 Вызывает FCoreDelegates::PostWorldOriginOffset.AddSP(this, &FWorldTileCollectionModel::PostWorldOriginOffset)
94 Вызывает FEditorDelegates::PreSaveWorldWithContext.AddSP(this, &FWorldTileCollectionModel::OnPreSaveWorld)
95 Вызывает FEditorDelegates::PostSaveWorldWithContext.AddSP(this, &FWorldTileCollectionModel::OnPostSaveWorld)
96 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &FWorldTileCollectionModel::OnNewCurrentLevel)
97 Вызывает BindCommands()
99 Вызывает FLevelCollectionModel::Initialize(InWorld)
102 Объявляет — IMeshReductionModule& ReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionModule>("MeshReductionInterface");
103 Записывает в bMeshProxyAvailable значение (ReductionModule.GetMeshMergingInterface() != nullptr)
```

<a id="sym-1148943"></a>

## FWorldTileCollectionModel::Tick

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 106 · function

```
void FWorldTileCollectionModel::Tick(float DeltaTime)
```

AST · строки 106–114

```
108 Если (!HasWorldRoot())
110   Завершает вызов без значения
113 Вызывает FLevelCollectionModel::Tick(DeltaTime)
```

<a id="sym-1148944"></a>

## FWorldTileCollectionModel::UnloadLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 116 · function

```
void FWorldTileCollectionModel::UnloadLevels(const FLevelModelList & InLevelList)
```

AST · строки 116–173

```
118 Если (IsReadOnly())
120   Завершает вызов без значения
124 Объявляет — bool bHasDirtyLevels = false;
125 Перебор — for (TSharedPtr<FLevelModel> LevelModel : InLevelList)
127   Объявляет — ULevel* Level = LevelModel->GetLevelObject();
128   Если (Level && Level->GetOutermost()->IsDirty())
130     Записывает в bHasDirtyLevels значение true
131     Выходит из ближайшего цикла или switch — break;
135 Объявляет — FLevelModelList LevelsToUnload = InLevelList;
137 Если (bHasDirtyLevels)
140   Объявляет — const FText RemoveDirtyWarning = LOCTEXT("UnloadingDirtyLevelFromWorld", "You are about to unload dirty levels from the world and your changes to these levels will be lost (all children levels will be unloaded as well).  Proceed?");
141   Если (FMessageDialog::Open(EAppMsgType::YesNo, RemoveDirtyWarning) == EAppReturnType::No)
143     Завершает вызов без значения
148   Операция — struct FHierarchyCollector : public FLevelModelVisitor { FLevelModelList& DirtyHierarchy; FHierarchyCollector(FLevelModelList& LevelToUnload) : DirtyHierarchy(LevelToUnload) {} virtual void Visit(FLevelModel& Item) override { DirtyHierarchy.AddUnique(Item.AsShared()); } }
159   Объявляет — FHierarchyCollector HierarchyCollector(LevelsToUnload);
161   Перебор — for (TSharedPtr<FLevelModel> LevelModel : InLevelList)
163     Объявляет — ULevel* Level = LevelModel->GetLevelObject();
164     Если (Level && Level->GetOutermost()->IsDirty())
166       Вызывает LevelModel->Accept(HierarchyCollector)
172 Вызывает FLevelCollectionModel::UnloadLevels(LevelsToUnload)
```

<a id="sym-1148945"></a>

## FWorldTileCollectionModel::UnloadLevels::FHierarchyCollector::FHierarchyCollector

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 151 · function

```
FWorldTileCollectionModel::UnloadLevels::FHierarchyCollector::FHierarchyCollector(FLevelModelList & LevelToUnload)
```

AST · строки 151–151

```
151 Инициализирует — : DirtyHierarchy(LevelToUnload)
151 Пустое тело функции.
```

<a id="sym-1148946"></a>

## FWorldTileCollectionModel::UnloadLevels::FHierarchyCollector::Visit

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 153 · function

```
void FWorldTileCollectionModel::UnloadLevels::FHierarchyCollector::Visit(FLevelModel & Item)
```

AST · строки 153–156

```
155 Вызывает DirtyHierarchy.AddUnique(Item.AsShared())
```

<a id="sym-1148947"></a>

## FWorldTileCollectionModel::TranslateLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 175 · function

```
void FWorldTileCollectionModel::TranslateLevels(const FLevelModelList & InLevels,FVector2D InDelta,bool bSnapDelta)
```

AST · строки 175–247

```
177 Если (IsReadOnly() || InLevels.Num() == 0 || IsLockTilesLocationEnabled())
179   Завершает вызов без значения
183 Объявляет — FLevelModelList TilesToMove;
184 Цикл — for (auto It = InLevels.CreateConstIterator(); It; ++It)
186   Если ((*It)->IsEditable())
188     Вызывает TilesToMove.Add(*It)
192 Если (TilesToMove.Num() == 0)
194   Завершает вызов без значения
199 Цикл — for (int32 TileIdx = TilesToMove.Num()-1; TileIdx >= 0; TileIdx--)
201   Объявляет — TSharedPtr<FLevelModel> TileModel = TilesToMove[TileIdx];
202   Цикл — for (int32 ParentIdx = 0; ParentIdx < TilesToMove.Num(); ++ParentIdx)
204     Если (TileModel->HasAncestor(TilesToMove[ParentIdx]))
206       Вызывает TilesToMove.RemoveAt(TileIdx)
207       Выходит из ближайшего цикла или switch — break;
213 Объявляет — FBox LevelsBBox = GetVisibleLevelsBoundingBox(TilesToMove, true);
214 Если (!LevelsBBox.IsValid)
216   Записывает в LevelsBBox значение GetLevelsBoundingBox(TilesToMove, true)
219 Объявляет — const FScopedTransaction MoveLevelsTransaction(LOCTEXT("MoveLevelsTransaction", "Move Levels"));
222 Если (LevelsBBox.IsValid)
224   Записывает в LevelsBBox значение LevelsBBox.ShiftBy(FVector(InDelta, 0))
225   Вызывает Focus(LevelsBBox, EnsureEditable)
229 Цикл — for (auto It = TilesToMove.CreateIterator(); It; ++It)
231   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
232   Объявляет — FIntVector NewPosition = TileModel->GetAbsoluteLevelPosition() + FIntVector(InDelta.X, InDelta.Y, 0);
233   Вызывает TileModel->SetLevelPosition(NewPosition)
237 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
239   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
240   Если (TileModel->ShouldBeVisible(EditableWorldArea()))
242     Вызывает TileModel->Unshelve()
246 Вызывает RequestUpdateAllLevels()
```

<a id="sym-1148948"></a>

## FWorldTileCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 249 · function

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FWorldTileCollectionModel::CreateDragDropOp() const
```

Возвращает результат CreateDragDropOp с аргументами SelectedLevelsList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает CreateDragDropOp(SelectedLevelsList)
```

<a id="sym-1148949"></a>

## FWorldTileCollectionModel::CreateDragDropOp

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 254 · function

```
TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> FWorldTileCollectionModel::CreateDragDropOp(const FLevelModelList & InLevels) const
```

AST · строки 254–304

```
256 Объявляет — TArray<TWeakObjectPtr<ULevel>> LevelsToDrag;
257 Объявляет — TArray<TWeakObjectPtr<ULevelStreaming>> StreamingLevelsToDrag;
259 Если (!IsReadOnly())
261   Перебор — for (TSharedPtr<FLevelModel> LevelModel : InLevels)
263     Вызывает check(AllLevelsList.Contains(LevelModel))
264     Объявляет — ULevel* Level = LevelModel->GetLevelObject();
265     Если (Level)
267       Вызывает LevelsToDrag.AddUnique(Level)
270     Объявляет — TSharedPtr<FWorldTileModel> Tile = StaticCastSharedPtr<FWorldTileModel>(LevelModel);
271     Если (Tile->IsLoaded())
273       Вызывает StreamingLevelsToDrag.AddUnique(Tile->GetAssociatedStreamingLevel())
275     Иначе
278       Объявляет — int32 TileStreamingIdx = GetWorld()->WorldComposition->TilesStreaming.IndexOfByPredicate( ULevelStreaming::FPackageNameMatcher(LevelModel->GetLongPackageName()) );
282       Если (GetWorld()->WorldComposition->TilesStreaming.IsValidIndex(TileStreamingIdx))
284         Вызывает StreamingLevelsToDrag.AddUnique(GetWorld()->WorldComposition->TilesStreaming[TileStreamingIdx])
290 Если (LevelsToDrag.Num())
292   Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> Op = WorldHierarchy::FWorldBrowserDragDropOp::New(LevelsToDrag);
293   Записывает в Op->StreamingLevelsToDrop значение StreamingLevelsToDrag
294   Возвращает Op
297 Если (StreamingLevelsToDrag.Num())
299   Объявляет — TSharedPtr<WorldHierarchy::FWorldBrowserDragDropOp> Op = WorldHierarchy::FWorldBrowserDragDropOp::New(StreamingLevelsToDrag);
300   Возвращает Op
303 Возвращает FLevelCollectionModel::CreateDragDropOp()
```

<a id="sym-1148950"></a>

## FWorldTileCollectionModel::PassesAllFilters

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 306 · function

```
bool FWorldTileCollectionModel::PassesAllFilters(const FLevelModel & Item) const
```

AST · строки 306–315

```
308 Объявляет — const FWorldTileModel& Tile = static_cast<const FWorldTileModel&>(Item);
309 Если (!Tile.IsInLayersList(SelectedLayers))
311   Возвращает false
314 Возвращает FLevelCollectionModel::PassesAllFilters(Item)
```

<a id="sym-1148951"></a>

## FWorldTileCollectionModel::BuildWorldCompositionMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 317 · function

```
void FWorldTileCollectionModel::BuildWorldCompositionMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 317–442

```
319 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
321 Если (!AreAnyLevelsSelected())
324   Если (IsOriginRebasingEnabled())
326     Вызывает InMenuBuilder.AddMenuEntry(Commands.ResetWorldOrigin)
330 Иначе
333   Вызывает InMenuBuilder.BeginSection("Levels", LOCTEXT("LevelsHeader", "Levels") )
336   Если (IsOneLevelSelected())
338     Вызывает InMenuBuilder.AddMenuEntry( Commands.World_MakeLevelCurrent )
342   Вызывает InMenuBuilder.AddMenuEntry(Commands.World_LoadLevel)
343   Вызывает InMenuBuilder.AddMenuEntry(Commands.World_UnloadLevel)
344   Вызывает InMenuBuilder.AddMenuEntry(Commands.World_SaveSelectedLevels)
347   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("EditorVisibilityHeader", "Visibility in Editor"), LOCTEXT("EditorVisibilitySubMenu_ToolTip", "Selected Level(s) visibility commands for editor worlds"), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillEditorVisibilitySubMenu ) )
353   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("GameVisibilityHeader", "Visibility in Game"), LOCTEXT("GameVisibilitySubMenu_ToolTip", "Selected Level(s) visibility commands for game worlds"), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillGameVisibilitySubMenu ) )
359   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("LockHeader", "Lock"), LOCTEXT("LockSubMenu_ToolTip", "Selected Level(s) lock commands"), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillLockSubMenu ) )
364   Вызывает InMenuBuilder.AddMenuEntry(Commands.World_FindInContentBrowser)
366   Вызывает InMenuBuilder.EndSection()
369   Если (AreAnySelectedLevelsEditable())
371     Вызывает InMenuBuilder.BeginSection("Menu_LayersSection")
373     Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("Layer_Assign", "Assign to Layer"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillLayersSubMenu))
378     Вызывает InMenuBuilder.EndSection()
382   Вызывает InMenuBuilder.BeginSection("Menu_LevelOriginSection")
385   Вызывает InMenuBuilder.AddMenuEntry(Commands.ResetLevelOrigin)
388   Если (IsOneLevelSelected() && IsOriginRebasingEnabled())
390     Вызывает InMenuBuilder.AddMenuEntry(Commands.MoveWorldOrigin)
393   Вызывает InMenuBuilder.EndSection()
396   Вызывает InMenuBuilder.BeginSection("Actors", LOCTEXT("ActorsHeader", "Actors") )
398   Вызывает InMenuBuilder.AddMenuEntry( Commands.AddsActors )
399   Вызывает InMenuBuilder.AddMenuEntry( Commands.RemovesActors )
401   Если (IsOneLevelSelected())
403     Вызывает InMenuBuilder.AddMenuEntry(Commands.MoveActorsToSelected)
404     Вызывает InMenuBuilder.AddMenuEntry(Commands.MoveFoliageToSelected)
407   Вызывает InMenuBuilder.EndSection()
410   Объявляет — const bool bCanReimportTiledLandscape = CanReimportTiledlandscape();
411   Объявляет — const bool bCanAddAdjacentLandscape = CanAddLandscapeProxy(FWorldTileModel::EWorldDirections::Any);
412   Если (bCanReimportTiledLandscape || bCanAddAdjacentLandscape)
414     Вызывает InMenuBuilder.BeginSection("Menu_LandscapeSection", LOCTEXT("Menu_LandscapeSectionTitle", "Landscape"))
417     Если (bCanAddAdjacentLandscape)
419       Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("AddLandscapeLevel", "Add Adjacent Landscape Level"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillAdjacentLandscapeSubMenu))
426     Если (bCanReimportTiledLandscape)
428       Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("ReimportTiledLandscape", "Reimport Tiled Landscape"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillReimportTiledLandscapeSubMenu))
434     Вызывает InMenuBuilder.EndSection()
439 Вызывает InMenuBuilder.BeginSection("Menu_CompositionSection", LOCTEXT("Menu_CompositionSectionTitle", "Composition"))
440 Вызывает InMenuBuilder.AddMenuEntry(Commands.LockTilesLocation)
441 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1148952"></a>

## FWorldTileCollectionModel::BuildHierarchyMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 444 · function

```
void FWorldTileCollectionModel::BuildHierarchyMenu(FMenuBuilder & InMenuBuilder,EBuildHierarchyMenuFlags Flags) const
```

AST · строки 444–535

```
446 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
449 Вызывает InMenuBuilder.BeginSection("Levels", LOCTEXT("LevelsHeader", "Levels") )
452 Если (IsOneLevelSelected())
454   Вызывает InMenuBuilder.AddMenuEntry( Commands.World_MakeLevelCurrent )
458 Вызывает InMenuBuilder.AddMenuEntry(Commands.World_LoadLevel)
459 Вызывает InMenuBuilder.AddMenuEntry(Commands.World_UnloadLevel)
460 Вызывает InMenuBuilder.AddMenuEntry(Commands.World_SaveSelectedLevels)
463 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("EditorVisibilityHeader", "Visibility in Editor"), LOCTEXT("EditorVisibilitySubMenu_ToolTip", "Selected Level(s) visibility commands for editor worlds"), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillEditorVisibilitySubMenu ) )
469 Если (EnumHasAnyFlags(Flags, EBuildHierarchyMenuFlags::ShowGameVisibility))
471   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("GameVisibilityHeader", "Visibility in Game"), LOCTEXT("GameVisibilitySubMenu_ToolTip", "Selected Level(s) visibility commands for game worlds"), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillGameVisibilitySubMenu ) )
478 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("LockHeader", "Lock"), LOCTEXT("LockSubMenu_ToolTip", "Selected Level(s) lock commands"), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillLockSubMenu ) )
483 Вызывает InMenuBuilder.AddMenuEntry(Commands.World_FindInContentBrowser)
485 Вызывает InMenuBuilder.EndSection()
488 Если (AreAnySelectedLevelsEditable())
490   Вызывает InMenuBuilder.BeginSection("Menu_LayersSection")
492   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("WorldLayers", "Assign to Layer"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::FillLayersSubMenu) )
498   Вызывает InMenuBuilder.EndSection()
502 Если (AreAnyLevelsSelected())
504   Вызывает InMenuBuilder.BeginSection("Menu_HierarchySection")
506   Вызывает InMenuBuilder.AddMenuEntry(Commands.ExpandSelectedItems)
507   Вызывает InMenuBuilder.AddMenuEntry(Commands.ClearParentLink)
509   Вызывает InMenuBuilder.EndSection()
513 Вызывает InMenuBuilder.BeginSection("LevelsSelection", LOCTEXT("SelectionHeader", "Selection") )
515 Вызывает InMenuBuilder.AddMenuEntry( Commands.SelectAllLevels )
516 Вызывает InMenuBuilder.AddMenuEntry( Commands.DeselectAllLevels )
517 Вызывает InMenuBuilder.AddMenuEntry( Commands.InvertLevelSelection )
519 Вызывает InMenuBuilder.EndSection()
522 Вызывает InMenuBuilder.BeginSection("Actors", LOCTEXT("ActorsHeader", "Actors") )
524 Вызывает InMenuBuilder.AddMenuEntry( Commands.AddsActors )
525 Вызывает InMenuBuilder.AddMenuEntry( Commands.RemovesActors )
528 Если (IsOneLevelSelected())
530   Вызывает InMenuBuilder.AddMenuEntry( Commands.MoveActorsToSelected )
531   Вызывает InMenuBuilder.AddMenuEntry( Commands.MoveFoliageToSelected )
534 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1148953"></a>

## FWorldTileCollectionModel::FillLayersSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 537 · function

```
void FWorldTileCollectionModel::FillLayersSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 537–550

```
539 Цикл — for (auto It = AllLayers.CreateConstIterator(); It; ++It)
541   Вызывает InMenuBuilder.AddMenuEntry( FText::FromString((*It).Name), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::AssignSelectedLevelsToLayer_Executed, (*It) ) ) )
```

<a id="sym-1148954"></a>

## FWorldTileCollectionModel::FillAdjacentLandscapeSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 552 · function

```
void FWorldTileCollectionModel::FillAdjacentLandscapeSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 552–560

```
554 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
556 Вызывает InMenuBuilder.AddMenuEntry(Commands.AddLandscapeLevelXNegative, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.DirectionXNegative"))
557 Вызывает InMenuBuilder.AddMenuEntry(Commands.AddLandscapeLevelXPositive, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.DirectionXPositive"))
558 Вызывает InMenuBuilder.AddMenuEntry(Commands.AddLandscapeLevelYNegative, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.DirectionYNegative"))
559 Вызывает InMenuBuilder.AddMenuEntry(Commands.AddLandscapeLevelYPositive, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "WorldBrowser.DirectionYPositive"))
```

<a id="sym-1148955"></a>

## FWorldTileCollectionModel::FillReimportTiledLandscapeSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 562 · function

```
void FWorldTileCollectionModel::FillReimportTiledLandscapeSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 562–582

```
564 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
567 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("Menu_HeightmapTitle", "Heightmap"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::ReimportTiledLandscape_Executed, HeightmapLayerName ) ) )
577 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("Menu_WeightmapsTitle", "Weightmaps"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &FWorldTileCollectionModel::FillWeightmapsSubMenu) )
```

<a id="sym-1148956"></a>

## FWorldTileCollectionModel::FillWeightmapsSubMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 584 · function

```
void FWorldTileCollectionModel::FillWeightmapsSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 584–622

```
587 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("Menu_AllWeightmapsTitle", "All Weightmaps"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::ReimportTiledLandscape_Executed, FName(NAME_None) ) ) )
596 Объявляет — TArray<FName> LayerNames;
598 Перебор — for (const auto& LevelModel : SelectedLevelsList)
600   Объявляет — auto TileModel = StaticCastSharedPtr<FWorldTileModel>(LevelModel);
601   Если (TileModel->IsLandscapeBased())
603     Объявляет — TArray<FName> Layers = UE::Landscape::RetrieveTargetLayerNamesFromMaterial(TileModel->GetLandscape()->LandscapeMaterial);
604     Перебор — for (FName LayerName : Layers)
606       Вызывает LayerNames.AddUnique(LayerName)
611 Перебор — for (FName LayerName : LayerNames)
613   Вызывает InMenuBuilder.AddMenuEntry( FText::FromName(LayerName), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( const_cast<FWorldTileCollectionModel*>(this), &FWorldTileCollectionModel::ReimportTiledLandscape_Executed, LayerName ) ) )
```

<a id="sym-1148957"></a>

## FWorldTileCollectionModel::CustomizeFileMainMenu

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 624 · function

```
void FWorldTileCollectionModel::CustomizeFileMainMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 624–636

```
626 Вызывает FLevelCollectionModel::CustomizeFileMainMenu(InMenuBuilder)
628 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
630 Вызывает InMenuBuilder.BeginSection("LevelsAddLevel")
632 Вызывает InMenuBuilder.AddMenuEntry(Commands.World_CreateNewLevel)
633 Вызывает InMenuBuilder.AddMenuEntry(Commands.ImportTiledLandscape)
635 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1148958"></a>

## FWorldTileCollectionModel::GetPlayerView

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 638 · function

```
bool FWorldTileCollectionModel::GetPlayerView(FVector & Location,FRotator & Rotation) const
```

AST · строки 638–654

```
640 Если (IsSimulating())
642   Объявляет — UWorld* SimulationWorld = GetSimulationWorld();
643   Цикл — for (FConstPlayerControllerIterator Iterator = SimulationWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
645     Если (APlayerController* PlayerActor = Iterator->Get())
647       Вызывает PlayerActor->GetPlayerViewPoint(Location, Rotation)
648       Возвращает true
653 Возвращает false
```

<a id="sym-1148959"></a>

## FWorldTileCollectionModel::GetObserverView

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 656 · function

```
bool FWorldTileCollectionModel::GetObserverView(FVector & Location,FRotator & Rotation) const
```

AST · строки 656–681

```
659 Если (GEditor->bIsSimulatingInEditor && GCurrentLevelEditingViewportClient->IsSimulateInEditorViewport())
661   Записывает в Rotation значение GCurrentLevelEditingViewportClient->GetViewRotation()
662   Записывает в Location значение GCurrentLevelEditingViewportClient->GetViewLocation()
663   Возвращает true
667 Если (GEditor->PlayWorld == nullptr)
669   Перебор — for (const FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
671     Если (ViewportClient && ViewportClient->IsPerspective())
673       Записывает в Rotation значение ViewportClient->GetViewRotation()
674       Записывает в Location значение ViewportClient->GetViewLocation()
675       Возвращает true
680 Возвращает false
```

<a id="sym-1148960"></a>

## Area

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 683 · function

```
double Area(FVector2D InRect)
```

AST · строки 683–686

```
685 Возвращает (double)InRect.X * (double)InRect.Y
```

<a id="sym-1148961"></a>

## FWorldTileCollectionModel::CompareLevelsZOrder

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 688 · function

```
bool FWorldTileCollectionModel::CompareLevelsZOrder(TSharedPtr<FLevelModel> InA,TSharedPtr<FLevelModel> InB) const
```

AST · строки 688–704

```
690 Объявляет — TSharedPtr<FWorldTileModel> A = StaticCastSharedPtr<FWorldTileModel>(InA);
691 Объявляет — TSharedPtr<FWorldTileModel> B = StaticCastSharedPtr<FWorldTileModel>(InB);
693 Если (A->TileDetails->ZOrder == B->TileDetails->ZOrder)
695   Если (A->GetLevelSelectionFlag() == B->GetLevelSelectionFlag())
697     Возвращает Area(B->GetLevelSize2D()) < Area(A->GetLevelSize2D())
700   Возвращает B->GetLevelSelectionFlag() > A->GetLevelSelectionFlag()
703 Возвращает B->TileDetails->ZOrder > A->TileDetails->ZOrder
```

<a id="sym-1148962"></a>

## FWorldTileCollectionModel::RegisterDetailsCustomization

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 706 · function

```
void FWorldTileCollectionModel::RegisterDetailsCustomization(FPropertyEditorModule & InPropertyModule,TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 706–723

```
709 Объявляет — TSharedRef<FWorldTileCollectionModel> WorldModel = StaticCastSharedRef<FWorldTileCollectionModel>(this->AsShared());
712 Вызывает InPropertyModule.RegisterCustomPropertyTypeLayout("TileStreamingLevelDetails", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStreamingLevelDetailsCustomization::MakeInstance, WorldModel) )
716 Вызывает InPropertyModule.RegisterCustomPropertyTypeLayout("TileLODEntryDetails", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTileLODEntryDetailsCustomization::MakeInstance, WorldModel) )
720 Вызывает InDetailsView->RegisterInstancedCustomPropertyLayout(UWorldTileDetails::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FWorldTileDetailsCustomization::MakeInstance, WorldModel) )
```

<a id="sym-1148963"></a>

## FWorldTileCollectionModel::UnregisterDetailsCustomization

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 725 · function

```
void FWorldTileCollectionModel::UnregisterDetailsCustomization(FPropertyEditorModule & InPropertyModule,TSharedPtr<IDetailsView> InDetailsView)
```

AST · строки 725–731

```
728 Вызывает InPropertyModule.UnregisterCustomPropertyTypeLayout("TileStreamingLevelDetails")
729 Вызывает InPropertyModule.UnregisterCustomPropertyTypeLayout("TileLODEntryDetails")
730 Вызывает InDetailsView->UnregisterInstancedCustomPropertyLayout(UWorldTileDetails::StaticClass())
```

<a id="sym-1148964"></a>

## FWorldTileCollectionModel::GetWorldRootModel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 733 · function

```
TSharedPtr<FWorldTileModel> FWorldTileCollectionModel::GetWorldRootModel()
```

AST · строки 733–736

```
735 Возвращает StaticCastSharedPtr<FWorldTileModel>(RootLevelsList[0])
```

<a id="sym-1148965"></a>

## InvalidateLightingCache

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 738 · function

```
void InvalidateLightingCache(const FLevelModelList & ModelList)
```

AST · строки 738–755

```
740 Цикл — for (auto It = ModelList.CreateConstIterator(); It; ++It)
742   Объявляет — ULevel* Level = (*It)->GetLevelObject();
743   Если (Level && Level->bIsVisible)
745     Цикл — for (auto ActorIt = Level->Actors.CreateIterator(); ActorIt; ++ActorIt)
747       Объявляет — ALight* Light = Cast<ALight>(*ActorIt);
748       Если (Light)
750         Вызывает Light->InvalidateLightingCache()
```

<a id="sym-1148966"></a>

## FWorldTileCollectionModel::HasWorldRoot

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 757 · function

```
bool FWorldTileCollectionModel::HasWorldRoot() const
```

Результат определяет оператор != для левого операнда CurrentWorld->WorldComposition и правого операнда NULL.

AST · строки 757–760

```
759 Возвращает CurrentWorld->WorldComposition != NULL
```

<a id="sym-1148967"></a>

## FWorldTileCollectionModel::BindCommands

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 762 · function

```
void FWorldTileCollectionModel::BindCommands()
```

AST · строки 762–815

```
764 Вызывает FLevelCollectionModel::BindCommands()
766 Объявляет — const FLevelCollectionCommands& Commands = FLevelCollectionCommands::Get();
767 Объявляет — FUICommandList& ActionList = *CommandList;
770 Вызывает ActionList.MapAction(Commands.World_CreateNewLevel, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::CreateNewLevel_Executed))
773 Вызывает ActionList.MapAction(Commands.ClearParentLink, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::ClearParentLink_Executed), FCanExecuteAction::CreateSP(this, &FLevelCollectionModel::AreAnySelectedLevelsEditable))
778 Вызывает ActionList.MapAction(Commands.MoveWorldOrigin, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::MoveWorldOrigin_Executed), FCanExecuteAction::CreateSP(this, &FWorldTileCollectionModel::IsOneLevelSelected))
782 Вызывает ActionList.MapAction(Commands.ResetWorldOrigin, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::ResetWorldOrigin_Executed))
785 Вызывает ActionList.MapAction(Commands.ResetLevelOrigin, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::ResetLevelOrigin_Executed), FCanExecuteAction::CreateSP(this, &FWorldTileCollectionModel::AreAnySelectedLevelsEditable))
791 Вызывает ActionList.MapAction(Commands.ImportTiledLandscape, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::ImportTiledLandscape_Executed))
794 Вызывает ActionList.MapAction(Commands.AddLandscapeLevelXNegative, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::AddLandscapeProxy_Executed, FWorldTileModel::XNegative), FCanExecuteAction::CreateSP(this, &FWorldTileCollectionModel::CanAddLandscapeProxy, FWorldTileModel::XNegative))
798 Вызывает ActionList.MapAction(Commands.AddLandscapeLevelXPositive, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::AddLandscapeProxy_Executed, FWorldTileModel::XPositive), FCanExecuteAction::CreateSP(this, &FWorldTileCollectionModel::CanAddLandscapeProxy, FWorldTileModel::XPositive))
802 Вызывает ActionList.MapAction(Commands.AddLandscapeLevelYNegative, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::AddLandscapeProxy_Executed, FWorldTileModel::YNegative), FCanExecuteAction::CreateSP(this, &FWorldTileCollectionModel::CanAddLandscapeProxy, FWorldTileModel::YNegative))
806 Вызывает ActionList.MapAction(Commands.AddLandscapeLevelYPositive, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::AddLandscapeProxy_Executed, FWorldTileModel::YPositive), FCanExecuteAction::CreateSP(this, &FWorldTileCollectionModel::CanAddLandscapeProxy, FWorldTileModel::YPositive))
810 Вызывает ActionList.MapAction( Commands.LockTilesLocation, FExecuteAction::CreateSP(this, &FWorldTileCollectionModel::OnToggleLockTilesLocation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FWorldTileCollectionModel::IsLockTilesLocationEnabled))
```

<a id="sym-1148968"></a>

## FWorldTileCollectionModel::OnLevelsCollectionChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 817 · function

```
void FWorldTileCollectionModel::OnLevelsCollectionChanged()
```

AST · строки 817–866

```
820 Вызывает StaticTileList.Empty()
821 Объявляет — UWorld* ThisWorld = CurrentWorld.Get();
822 Объявляет — UWorldComposition* WorldComposition = ThisWorld ? ThisWorld->WorldComposition.Get() : nullptr;
823 Если (WorldComposition)
826   Вызывает WorldComposition->Rescan(true)
829   Объявляет — TSharedPtr<FWorldTileModel> RootLevelModel = MakeShareable(new FWorldTileModel(*this, INDEX_NONE));
830   Вызывает RootLevelModel->SetLevelExpansionFlag(true)
832   Вызывает AllLevelsList.Add(RootLevelModel)
833   Вызывает AllLevelsMap.Add(RootLevelModel->TileDetails->PackageName, RootLevelModel)
834   Вызывает RootLevelsList.Add(RootLevelModel)
837   Объявляет — auto TileList = WorldComposition->GetTilesList();
838   Цикл — for (int32 TileIdx = 0; TileIdx < TileList.Num(); ++TileIdx)
840     Объявляет — TSharedPtr<FWorldTileModel> TileLevelModel = MakeShareable(new FWorldTileModel(*this, TileIdx));
843     Объявляет — ULevel* TileLevelObject = TileLevelModel->GetLevelObject();
844     Если (TileLevelObject && TileLevelObject->OwningWorld && TileLevelObject->OwningWorld != ThisWorld)
847       Вызывает ThisWorld->RemoveFromWorld(TileLevelObject)
848       Записывает в TileLevelObject->OwningWorld значение ThisWorld
851     Вызывает AllLevelsList.Add(TileLevelModel)
852     Вызывает AllLevelsMap.Add(TileLevelModel->TileDetails->PackageName, TileLevelModel)
855   Вызывает SetupParentChildLinks()
856   Вызывает GetWorldRootModel()->SortRecursive()
857   Вызывает UpdateAllLevels()
859   Вызывает PopulateLayersList()
862 Вызывает FLevelCollectionModel::OnLevelsCollectionChanged()
865 Вызывает SetSelectedLevelsFromWorld()
```

<a id="sym-1148969"></a>

## FWorldTileCollectionModel::PopulateLayersList

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 868 · function

```
void FWorldTileCollectionModel::PopulateLayersList()
```

AST · строки 868–883

```
870 Вызывает AllLayers.Empty()
871 Вызывает SelectedLayers.Empty()
873 Если (HasWorldRoot())
875   Вызывает AllLayers.Append(ManagedLayers)
877   Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
879     Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
880     Вызывает AllLayers.AddUnique(TileModel->TileDetails->Layer)
```

<a id="sym-1148970"></a>

## FWorldTileCollectionModel::SetupParentChildLinks

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 885 · function

```
void FWorldTileCollectionModel::SetupParentChildLinks()
```

AST · строки 885–912

```
888 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
890   Вызывает (*It)->SetParent(NULL)
891   Вызывает (*It)->RemoveAllChildren()
895 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
897   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
898   Если (!TileModel->IsRootTile())
900     Объявляет — TSharedPtr<FLevelModel> ParentModel = FindLevelModel(TileModel->TileDetails->ParentPackageName);
902     Если (!ParentModel.IsValid())
905       Записывает в ParentModel значение GetWorldRootModel()
908     Вызывает ParentModel->AddChild(TileModel)
909     Вызывает TileModel->SetParent(ParentModel)
```

<a id="sym-1148971"></a>

## FWorldTileCollectionModel::AreAnyLayersSelected

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 914 · function

```
bool FWorldTileCollectionModel::AreAnyLayersSelected() const
```

AST · строки 914–917

```
916 Возвращает SelectedLayers.Num() > 0
```

<a id="sym-1148972"></a>

## FWorldTileCollectionModel::OnLevelsSelectionChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 919 · function

```
void FWorldTileCollectionModel::OnLevelsSelectionChanged()
```

AST · строки 919–927

```
922 Объявляет — TSet<TSharedPtr<FLevelModel>> A;
922 Вызывает A.Append(GetLevelsHierarchy(GetSelectedLevels()))
923 Объявляет — TSet<TSharedPtr<FLevelModel>> B;
923 Вызывает B.Append(AllLevelsList)
924 Записывает в StaticTileList значение B.Difference(A).Array()
926 Вызывает FLevelCollectionModel::OnLevelsSelectionChanged()
```

<a id="sym-1148973"></a>

## FWorldTileCollectionModel::OnLevelsHierarchyChanged

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 929 · function

```
void FWorldTileCollectionModel::OnLevelsHierarchyChanged()
```

AST · строки 929–933

```
931 Вызывает GetWorldRootModel()->SortRecursive()
932 Вызывает FLevelCollectionModel::OnLevelsHierarchyChanged()
```

<a id="sym-1148974"></a>

## FWorldTileCollectionModel::OnPreLoadLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 935 · function

```
void FWorldTileCollectionModel::OnPreLoadLevels(const FLevelModelList & InList)
```

AST · строки 935–952

```
938 Объявляет — FBox FocusArea(ForceInit);
939 Цикл — for (auto It = InList.CreateConstIterator(); It; ++It)
941   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
943   Объявляет — FBox ResultBox = FocusArea + TileModel->GetLevelBounds();
944   Если (!ResultBox.IsValid || (ResultBox.GetExtent().X < EditableAxisLength() && ResultBox.GetExtent().Y < EditableAxisLength()))
947     Записывает в FocusArea значение ResultBox
951 Вызывает Focus(FocusArea, OriginAtCenter)
```

<a id="sym-1148975"></a>

## FWorldTileCollectionModel::OnPreShowLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 954 · function

```
void FWorldTileCollectionModel::OnPreShowLevels(const FLevelModelList & InList)
```

AST · строки 954–958

```
957 Вызывает Focus(GetLevelsBoundingBox(InList, false), EnsureEditableCentered)
```

<a id="sym-1148976"></a>

## FWorldTileCollectionModel::DeselectLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 960 · function

```
void FWorldTileCollectionModel::DeselectLevels(const FWorldTileLayer & InLayer)
```

AST · строки 960–971

```
962 Цикл — for (int32 LevelIdx = SelectedLevelsList.Num() - 1; LevelIdx >= 0; --LevelIdx)
964   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(SelectedLevelsList[LevelIdx]);
966   Если (TileModel->TileDetails->Layer == InLayer)
968     Вызывает SelectedLevelsList.RemoveAt(LevelIdx)
```

<a id="sym-1148977"></a>

## FWorldTileCollectionModel::GetPreviewStreamingLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 973 · function

```
const TMap<FName,int32> & FWorldTileCollectionModel::GetPreviewStreamingLevels() const
```

Границы Ctags · строки 973–976

```
975 Возвращает PreviewVisibleTiles
```

<a id="sym-1148978"></a>

## FWorldTileCollectionModel::UpdateStreamingPreview

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 978 · function

```
void FWorldTileCollectionModel::UpdateStreamingPreview(FVector2D InLocation,bool bEnabled)
```

AST · строки 978–1004

```
980 Если (bEnabled)
982   Объявляет — FVector NewPreviewLocation = FVector(InLocation, 0);
984   Если ((PreviewLocation-NewPreviewLocation).SizeSquared() > FMath::Square(KINDA_SMALL_NUMBER))
986     Записывает в PreviewLocation значение NewPreviewLocation
987     Вызывает PreviewVisibleTiles.Empty()
990     Объявляет — TArray<FDistanceVisibleLevel> DistanceVisibleLevels;
991     Объявляет — TArray<FDistanceVisibleLevel> DistanceHiddenLevels;
992     Вызывает GetWorld()->WorldComposition->GetDistanceVisibleLevels(PreviewLocation, DistanceVisibleLevels, DistanceHiddenLevels)
994     Перебор — for (const auto& VisibleLevel : DistanceVisibleLevels)
996       Вызывает PreviewVisibleTiles.Add(VisibleLevel.StreamingLevel->GetWorldAssetPackageFName(), VisibleLevel.LODIndex)
1000 Иначе
1002   Вызывает PreviewVisibleTiles.Empty()
```

<a id="sym-1148979"></a>

## FWorldTileCollectionModel::AddLevelToTheWorld

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1006 · function

```
bool FWorldTileCollectionModel::AddLevelToTheWorld(const TSharedPtr<FWorldTileModel> & InLevel)
```

AST · строки 1006–1030

```
1008 Если (InLevel.IsValid() && InLevel->GetLevelObject())
1011   Если (InLevel->ShouldBeVisible(EditableWorldArea()))
1014     Если (InLevel->GetLevelObject()->bIsVisible == false)
1016       Вызывает GetWorld()->AddToWorld(InLevel->GetLevelObject())
1019   Иначе
1022     Вызывает GetWorld()->AddLevel(InLevel->GetLevelObject())
1023     Вызывает InLevel->Shelve()
1026   Возвращает true
1029 Возвращает false
```

<a id="sym-1148980"></a>

## FWorldTileCollectionModel::ShelveLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1032 · function

```
void FWorldTileCollectionModel::ShelveLevels(const FWorldTileModelList & InLevels)
```

AST · строки 1032–1038

```
1034 Цикл — for (auto It = InLevels.CreateConstIterator(); It; ++It)
1036   Вызывает (*It)->Shelve()
```

<a id="sym-1148981"></a>

## FWorldTileCollectionModel::UnshelveLevels

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1040 · function

```
void FWorldTileCollectionModel::UnshelveLevels(const FWorldTileModelList & InLevels)
```

AST · строки 1040–1046

```
1042 Цикл — for (auto It = InLevels.CreateConstIterator(); It; ++It)
1044   Вызывает (*It)->Unshelve()
```

<a id="sym-1148982"></a>

## FWorldTileCollectionModel::CreateNewEmptyLevel

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1048 · function

```
TSharedPtr<FLevelModel> FWorldTileCollectionModel::CreateNewEmptyLevel()
```

AST · строки 1048–1091

```
1050 Объявляет — TSharedPtr<FLevelModel> NewLevelModel;
1052 Если (IsReadOnly())
1054   Возвращает NewLevelModel
1057 Вызывает GLevelEditorModeTools().ActivateDefaultMode()
1060 Объявляет — FString Directory = FPaths::GetPath(GetWorldRootModel()->GetPackageFileName());
1061 Если (SelectedLevelsList.Num() > 0)
1063   Записывает в Directory значение FPaths::GetPath(SelectedLevelsList[0]->GetPackageFileName())
1067 Объявляет — UWorld* NewGWorld = UWorld::CreateWorld(EWorldType::None, false );
1068 Вызывает check(NewGWorld)
1071 Объявляет — FString OldLastDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::UNR);
1073 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::UNR, Directory)
1075 Объявляет — bool bSaved = FEditorFileUtils::SaveLevel(NewGWorld->PersistentLevel);
1077 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::UNR, OldLastDirectory)
1080 Если (bSaved)
1082   Вызывает PopulateLevelsList()
1083   Записывает в NewLevelModel значение FindLevelModel(NewGWorld->GetOutermost()->GetFName())
1087 Вызывает NewGWorld->DestroyWorld( false )
1088 Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
1090 Возвращает NewLevelModel
```

<a id="sym-1148983"></a>

## FWorldTileCollectionModel::Focus

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1093 · function

```
void FWorldTileCollectionModel::Focus(FBox InArea,FocusStrategy InStrategy)
```

AST · строки 1093–1154

```
1095 Если (IsReadOnly() || !InArea.IsValid || !IsOriginRebasingEnabled())
1097   Завершает вызов без значения
1100 Объявляет — const bool bIsEditable = EditableWorldArea().IsInsideXY(InArea);
1102 Выбор ветви — switch (InStrategy)
1104   Ветка OriginAtCenter
1106     Объявляет — FIntVector OriginOffset = FIntVector(InArea.GetCenter().X, InArea.GetCenter().Y, 0);
1107     Вызывает GetWorld()->SetNewWorldOrigin(GetWorld()->OriginLocation + OriginOffset)
1109     Выходит из ближайшего цикла или switch — break;
1111   Ветка EnsureEditableCentered
1112     Если (!bIsEditable)
1114       Объявляет — FIntVector OriginOffset = FIntVector(InArea.GetCenter().X, InArea.GetCenter().Y, 0);
1115       Вызывает GetWorld()->SetNewWorldOrigin(GetWorld()->OriginLocation + OriginOffset)
1117     Выходит из ближайшего цикла или switch — break;
1119   Ветка EnsureEditable
1120     Если (!bIsEditable)
1122       Записывает в InArea значение InArea.ExpandBy(InArea.GetExtent().Size2D()*0.1f)
1123       Объявляет — FBox NewWorldBounds = EditableWorldArea();
1125       Если (InArea.Min.X < NewWorldBounds.Min.X)
1127         Записывает в NewWorldBounds.Min.X значение InArea.Min.X
1128         Записывает в NewWorldBounds.Max.X значение InArea.Min.X + EditableAxisLength()
1131       Если (InArea.Min.Y < NewWorldBounds.Min.Y)
1133         Записывает в NewWorldBounds.Min.Y значение InArea.Min.Y
1134         Записывает в NewWorldBounds.Max.Y значение InArea.Min.Y + EditableAxisLength()
1137       Если (InArea.Max.X > NewWorldBounds.Max.X)
1139         Записывает в NewWorldBounds.Max.X значение InArea.Max.X
1140         Записывает в NewWorldBounds.Min.X значение InArea.Max.X - EditableAxisLength()
1143       Если (InArea.Max.Y > NewWorldBounds.Max.Y)
1145         Записывает в NewWorldBounds.Max.Y значение InArea.Max.Y
1146         Записывает в NewWorldBounds.Min.Y значение InArea.Max.Y - EditableAxisLength()
1149       Объявляет — FIntVector OriginOffset = FIntVector(NewWorldBounds.GetCenter().X, NewWorldBounds.GetCenter().Y, 0);
1150       Вызывает GetWorld()->SetNewWorldOrigin(GetWorld()->OriginLocation + OriginOffset)
1152     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1148984"></a>

## FWorldTileCollectionModel::PreWorldOriginOffset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1156 · function

```
void FWorldTileCollectionModel::PreWorldOriginOffset(UWorld * InWorld,FIntVector InSrcOrigin,FIntVector InDstOrigin)
```

AST · строки 1156–1175

```
1159 Если (GetWorld() != InWorld)
1161   Завершает вызов без значения
1164 Объявляет — FBox NewWorldBounds = EditableWorldArea().ShiftBy(FVector(InDstOrigin - InSrcOrigin));
1167 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
1169   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
1170   Если (TileModel->ShouldBeVisible(NewWorldBounds) == false)
1172     Вызывает TileModel->Shelve()
```

<a id="sym-1148985"></a>

## FWorldTileCollectionModel::PostWorldOriginOffset

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1177 · function

```
void FWorldTileCollectionModel::PostWorldOriginOffset(UWorld * InWorld,FIntVector InSrcOrigin,FIntVector InDstOrigin)
```

AST · строки 1177–1196

```
1180 Если (GetWorld() != InWorld)
1182   Завершает вызов без значения
1185 Объявляет — FBox CurrentWorldBounds = EditableWorldArea();
1188 Цикл — for (auto It = AllLevelsList.CreateIterator(); It; ++It)
1190   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
1191   Если (TileModel->ShouldBeVisible(CurrentWorldBounds))
1193     Вызывает TileModel->Unshelve()
```

<a id="sym-1148986"></a>

## FWorldTileCollectionModel::AreAnySelectedLevelsHaveLandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1198 · function

```
bool FWorldTileCollectionModel::AreAnySelectedLevelsHaveLandscape() const
```

AST · строки 1198–1209

```
1200 Перебор — for (auto LevelModel : SelectedLevelsList)
1202   Если (LevelModel->IsLoaded() && StaticCastSharedPtr<FWorldTileModel>(LevelModel)->IsLandscapeBased())
1204     Возвращает true
1208 Возвращает false
```

<a id="sym-1148987"></a>

## FWorldTileCollectionModel::SnapTranslationDelta

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1211 · function

```
FVector2D FWorldTileCollectionModel::SnapTranslationDelta(const FLevelModelList & InLevels,FVector2D InTranslationDelta,bool bBoundsSnapping,FVector2D::FReal InSnappingValue)
```

AST · строки 1211–1328

```
1213 Цикл — for (auto It = InLevels.CreateConstIterator(); It; ++It)
1215   Объявляет — TSharedPtr<FWorldTileModel> TileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
1216   Если (TileModel->IsLandscapeBased())
1218     Возвращает SnapTranslationDeltaLandscape(TileModel, InTranslationDelta, InSnappingValue)
1223 Если (!bBoundsSnapping)
1225   Записывает в InSnappingValue значение FMath::Max(0.f, InSnappingValue)
1226   Записывает в InTranslationDelta.X значение FMath::GridSnap(InTranslationDelta.X, InSnappingValue)
1227   Записывает в InTranslationDelta.Y значение FMath::GridSnap(InTranslationDelta.Y, InSnappingValue)
1228   Возвращает InTranslationDelta
1236 Объявляет — FBox MovingLevelsBBoxStart = GetLevelsBoundingBox(InLevels, true);
1237 Объявляет — FBox MovingLevelsBBoxExpected = MovingLevelsBBoxStart.ShiftBy(FVector(InTranslationDelta, 0.f));
1240 Объявляет — FBox TestLevelsBBox = MovingLevelsBBoxExpected.ExpandBy(InSnappingValue);
1242 Объявляет — FVector2D ClosestValue(FLT_MAX, FLT_MAX);
1243 Объявляет — FVector2D MinDistance(FLT_MAX, FLT_MAX);
1245 Объявляет — FVector2D BoxSide( MovingLevelsBBoxExpected.Min.X, MovingLevelsBBoxExpected.Min.Y);
1249 Объявляет — float TestPointsX1[4] = { (float)MovingLevelsBBoxExpected.Min.X, (float)MovingLevelsBBoxExpected.Min.X, (float)MovingLevelsBBoxExpected.Max.X, (float)MovingLevelsBBoxExpected.Max.X };
1255 Объявляет — float TestPointsY1[4] = { (float)MovingLevelsBBoxExpected.Min.Y, (float)MovingLevelsBBoxExpected.Min.Y, (float)MovingLevelsBBoxExpected.Max.Y, (float)MovingLevelsBBoxExpected.Max.Y };
1261 Цикл — for (auto It = StaticTileList.CreateConstIterator(); It; ++It)
1263   Объявляет — TSharedPtr<FWorldTileModel> StaticTileModel = StaticCastSharedPtr<FWorldTileModel>(*It);
1264   Объявляет — FBox StaticLevelBBox = StaticTileModel->GetLevelBounds();
1266   Если (StaticLevelBBox.IntersectXY(TestLevelsBBox) || StaticLevelBBox.IsInsideXY(TestLevelsBBox) || TestLevelsBBox.IsInsideXY(StaticLevelBBox))
1272     Объявляет — FVector::FReal TestPointsX2[4] = { (float)StaticLevelBBox.Min.X, (float)StaticLevelBBox.Max.X, (float)StaticLevelBBox.Min.X, (float)StaticLevelBBox.Max.X };
1278     Цикл — for (int32 i = 0; i < 4; i++)
1280       Объявляет — float Distance = FMath::Abs(TestPointsX2[i] - TestPointsX1[i]);
1281       Если (Distance < MinDistance.X)
1283         Записывает в MinDistance.X значение Distance
1284         Записывает в ClosestValue.X значение TestPointsX2[i]
1285         Записывает в BoxSide.X значение TestPointsX1[i]
1290     Объявляет — float TestPointsY2[4] = { (float)StaticLevelBBox.Min.Y, (float)StaticLevelBBox.Max.Y, (float)StaticLevelBBox.Min.Y, (float)StaticLevelBBox.Max.Y };
1296     Цикл — for (int32 i = 0; i < 4; i++)
1298       Объявляет — float Distance = FMath::Abs(TestPointsY2[i] - TestPointsY1[i]);
1299       Если (Distance < MinDistance.Y)
1301         Записывает в MinDistance.Y значение Distance
1302         Записывает в ClosestValue.Y значение TestPointsY2[i]
1303         Записывает в BoxSide.Y значение TestPointsY1[i]
1310 Если (MinDistance.X < InSnappingValue)
1312   Объявляет — float Difference = ClosestValue.X - BoxSide.X;
1313   Обновляет MovingLevelsBBoxExpected.Min.X операцией += с Difference
1314   Обновляет MovingLevelsBBoxExpected.Max.X операцией += с Difference
1318 Если (MinDistance.Y < InSnappingValue)
1320   Объявляет — float Difference = ClosestValue.Y - BoxSide.Y;
1321   Обновляет MovingLevelsBBoxExpected.Min.Y операцией += с Difference
1322   Обновляет MovingLevelsBBoxExpected.Max.Y операцией += с Difference
1326 Объявляет — FVector Delta = MovingLevelsBBoxExpected.GetCenter() - MovingLevelsBBoxStart.GetCenter();
1327 Возвращает FIntPoint(Delta.X, Delta.Y)
```

<a id="sym-1148988"></a>

## FWorldTileCollectionModel::SnapTranslationDeltaLandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1330 · function

```
FVector2D FWorldTileCollectionModel::SnapTranslationDeltaLandscape(const TSharedPtr<FWorldTileModel> & LandscapeTile,FVector2D InAbsoluteDelta,float SnappingDistance)
```

AST · строки 1330–1339

```
1334 Объявляет — ALandscapeProxy* Landscape = LandscapeTile->GetLandscape();
1335 Объявляет — FVector ComponentScale = Landscape->GetRootComponent()->GetRelativeScale3D()*Landscape->ComponentSizeQuads;
1337 Возвращает FVector2D( FMath::GridSnap(InAbsoluteDelta.X, ComponentScale.X), FMath::GridSnap(InAbsoluteDelta.Y, ComponentScale.Y))
```

<a id="sym-1148989"></a>

## FWorldTileCollectionModel::GetLayers

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1341 · function

```
TArray<FWorldTileLayer> & FWorldTileCollectionModel::GetLayers()
```

Границы Ctags · строки 1341–1344

```
1343 Возвращает AllLayers
```

<a id="sym-1148990"></a>

## FWorldTileCollectionModel::AddLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1346 · function

```
void FWorldTileCollectionModel::AddLayer(const FWorldTileLayer & InLayer)
```

AST · строки 1346–1354

```
1348 Если (IsReadOnly())
1350   Завершает вызов без значения
1353 Вызывает AllLayers.AddUnique(InLayer)
```

<a id="sym-1148991"></a>

## FWorldTileCollectionModel::AddManagedLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1356 · function

```
void FWorldTileCollectionModel::AddManagedLayer(const FWorldTileLayer & InLayer)
```

AST · строки 1356–1365

```
1358 Если (IsReadOnly())
1360   Завершает вызов без значения
1363 Вызывает ManagedLayers.AddUnique(InLayer)
1364 Вызывает AllLayers.AddUnique(InLayer)
```

<a id="sym-1148992"></a>

## FWorldTileCollectionModel::SetSelectedLayer

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1367 · function

```
void FWorldTileCollectionModel::SetSelectedLayer(const FWorldTileLayer & InLayer)
```

AST · строки 1367–1375

```
1369 Вызывает SelectedLayers.Empty()
1370 Вызывает SelectedLayers.Add(InLayer)
1371 Вызывает OnFilterChanged()
1374 Вызывает SetSelectedLevels(FLevelModelList())
```

<a id="sym-1148993"></a>

## FWorldTileCollectionModel::SetSelectedLayers

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1377 · function

```
void FWorldTileCollectionModel::SetSelectedLayers(const TArray<FWorldTileLayer> & InLayers)
```

AST · строки 1377–1389

```
1379 Вызывает SelectedLayers.Empty()
1380 Цикл — for (int32 LayerIndex = 0; LayerIndex < InLayers.Num(); ++LayerIndex)
1382   Вызывает SelectedLayers.AddUnique(InLayers[LayerIndex])
1385 Вызывает OnFilterChanged()
1388 Вызывает SetSelectedLevels(FLevelModelList())
```

<a id="sym-1148994"></a>

## FWorldTileCollectionModel::ToggleLayerSelection

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1391 · function

```
void FWorldTileCollectionModel::ToggleLayerSelection(const FWorldTileLayer & InLayer)
```

AST · строки 1391–1405

```
1393 Если (IsLayerSelected(InLayer))
1395   Вызывает SelectedLayers.Remove(InLayer)
1396   Вызывает OnFilterChanged()
1398   Вызывает DeselectLevels(InLayer)
1400 Иначе
1402   Вызывает SelectedLayers.Add(InLayer)
1403   Вызывает OnFilterChanged()
```

<a id="sym-1148995"></a>

## FWorldTileCollectionModel::IsLayerSelected

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1407 · function

```
bool FWorldTileCollectionModel::IsLayerSelected(const FWorldTileLayer & InLayer)
```

Возвращает результат SelectedLayers.Contains с аргументами InLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1407–1410

```
1409 Возвращает SelectedLayers.Contains(InLayer)
```

<a id="sym-1148996"></a>

## FWorldTileCollectionModel::CreateNewLevel_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1412 · function

```
void FWorldTileCollectionModel::CreateNewLevel_Executed()
```

Передаёт управление CreateNewEmptyLevel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1412–1415

```
1414 Вызывает CreateNewEmptyLevel()
```

<a id="sym-1148997"></a>

## FWorldTileCollectionModel::AssignSelectedLevelsToLayer_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1417 · function

```
void FWorldTileCollectionModel::AssignSelectedLevelsToLayer_Executed(FWorldTileLayer InLayer)
```

AST · строки 1417–1430

```
1419 Если (IsReadOnly())
1421   Завершает вызов без значения
1424 Цикл — for(auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1426   Вызывает StaticCastSharedPtr<FWorldTileModel>(*It)->AssignToLayer(InLayer)
1429 Вызывает PopulateFilteredLevelsList()
```

<a id="sym-1148998"></a>

## FWorldTileCollectionModel::ClearParentLink_Executed

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1432 · function

```
void FWorldTileCollectionModel::ClearParentLink_Executed()
```

AST · строки 1432–1439

```
1434 Цикл — for(auto It = SelectedLevelsList.CreateConstIterator(); It; ++It)
1436   Вызывает (*It)->AttachTo(GetWorldRootModel())
1438 Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1148999"></a>

## FWorldTileCollectionModel::CanAddLandscapeProxy

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1441 · function

```
bool FWorldTileCollectionModel::CanAddLandscapeProxy(FWorldTileModel::EWorldDirections InWhere) const
```

AST · строки 1441–1451

```
1443 Если (SelectedLevelsList.Num() == 1 && SelectedLevelsList[0]->IsVisibleInEditor() && StaticCastSharedPtr<FWorldTileModel>(SelectedLevelsList[0])->IsLandscapeBased())
1447   Возвращает true
1450 Возвращает false
```

<a id="sym-1149000"></a>

## FWorldTileCollectionModel::CanReimportTiledlandscape

Source/Editor/WorldBrowser/Private/Tiles/WorldTileCollectionModel.cpp, строка 1453 · function

```
bool FWorldTileCollectionModel::CanReimportTiledlandscape() const
```

AST · строки 1453–1464

```
1455 Перебор — for (const auto& LevelModel : SelectedLevelsList)
1457   Если (LevelModel->IsEditable() && StaticCastSharedPtr<FWorldTileModel>(LevelModel)->CanReimportHeightmap())
1459     Возвращает true
1463 Возвращает false
```

