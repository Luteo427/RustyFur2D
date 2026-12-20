# Записи 177001–178000

[По модулям](README.md) · [Предыдущий том](symbols-0177.md) · [Следующий том](symbols-0179.md)

<a id="sym-177001"></a>

## FObjectMixerOutlinerMode::OnEditPasteActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 278 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditPasteActorsBegin()
```

[Разбор связанной реализации](symbols-0177.md#sym-176457)

Комментарий исходника

```
Called by engine when edit paste actors begins
```

<a id="sym-177002"></a>

## FObjectMixerOutlinerMode::OnEditPasteActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 281 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditPasteActorsEnd()
```

[Разбор связанной реализации](symbols-0177.md#sym-176458)

Комментарий исходника

```
Called by engine when edit paste actors ends
```

<a id="sym-177003"></a>

## FObjectMixerOutlinerMode::OnDuplicateActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 284 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnDuplicateActorsBegin()
```

[Разбор связанной реализации](symbols-0177.md#sym-176459)

Комментарий исходника

```
Called by engine when edit duplicate actors begins
```

<a id="sym-177004"></a>

## FObjectMixerOutlinerMode::OnDuplicateActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 287 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnDuplicateActorsEnd()
```

[Разбор связанной реализации](symbols-0177.md#sym-176460)

Комментарий исходника

```
Called by engine when edit duplicate actors ends
```

<a id="sym-177005"></a>

## FObjectMixerOutlinerMode::OnDeleteActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 290 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnDeleteActorsBegin()
```

[Разбор связанной реализации](symbols-0177.md#sym-176461)

Комментарий исходника

```
Called by engine when edit delete actors begins
```

<a id="sym-177006"></a>

## FObjectMixerOutlinerMode::OnDeleteActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 293 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnDeleteActorsEnd()
```

[Разбор связанной реализации](symbols-0177.md#sym-176462)

Комментарий исходника

```
Called by engine when edit delete actors ends
```

<a id="sym-177007"></a>

## FObjectMixerOutlinerMode::CompareItemWithClassName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 296 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> &) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176467)

Комментарий исходника

```
Function called by the Outliner Filter Bar to compare an item with Type Filters
```

<a id="sym-177008"></a>

## FObjectMixerOutlinerMode::ShouldAllowHybridRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 299 · prototype

```
UE_API bool FObjectMixerOutlinerMode::ShouldAllowHybridRows() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176463)

Комментарий исходника

```
Check whether hybrid rows are allowed for the associated object list
```

<a id="sym-177009"></a>

## FObjectMixerOutlinerMode::OnMapChange

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 305 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-0177.md#sym-176307)

<a id="sym-177010"></a>

## FObjectMixerOutlinerMode::OnNewCurrentLevel

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 306 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-0177.md#sym-176308)

<a id="sym-177011"></a>

## FObjectMixerOutlinerMode::OnEditorSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 308 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-0177.md#sym-176309)

<a id="sym-177012"></a>

## FObjectMixerOutlinerMode::OnActorLabelChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 309 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnActorLabelChanged(AActor * ChangedActor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176331)

<a id="sym-177013"></a>

## FObjectMixerOutlinerMode::OnObjectsReplaced

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 310 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0177.md#sym-176332)

<a id="sym-177014"></a>

## FObjectMixerOutlinerMode::OnLevelActorRequestsRename

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 311 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnLevelActorRequestsRename(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176310)

<a id="sym-177015"></a>

## FObjectMixerOutlinerMode::OnPostLoadMapWithWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 312 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnPostLoadMapWithWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0177.md#sym-176311)

<a id="sym-177016"></a>

## FObjectMixerOutlinerMode::ShouldSyncSelectionToEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 314 · prototype

```
UE_API bool FObjectMixerOutlinerMode::ShouldSyncSelectionToEditor()
```

[Разбор связанной реализации](symbols-0177.md#sym-176313)

<a id="sym-177017"></a>

## FObjectMixerOutlinerMode::ShouldSyncSelectionFromEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 315 · prototype

```
UE_API bool FObjectMixerOutlinerMode::ShouldSyncSelectionFromEditor()
```

[Разбор связанной реализации](symbols-0177.md#sym-176314)

<a id="sym-177018"></a>

## FObjectMixerOutlinerMode::SynchronizeAllSelectionsToEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 316 · prototype

```
UE_API void FObjectMixerOutlinerMode::SynchronizeAllSelectionsToEditor()
```

[Разбор связанной реализации](symbols-0177.md#sym-176315)

<a id="sym-177019"></a>

## FObjectMixerOutlinerMode::HasActorSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 317 · prototype

```
UE_API bool FObjectMixerOutlinerMode::HasActorSelectionChanged(TArray<AActor * > & OutSelectedActors,bool & bOutAreAnyInPIE)
```

[Разбор связанной реализации](symbols-0177.md#sym-176316)

<a id="sym-177020"></a>

## FObjectMixerOutlinerMode::HasComponentSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 318 · prototype

```
UE_API bool FObjectMixerOutlinerMode::HasComponentSelectionChanged(TArray<UActorComponent * > & OutSelectedComponents,bool & bOutAreAnyInPIE)
```

[Разбор связанной реализации](symbols-0177.md#sym-176317)

<a id="sym-177021"></a>

## FObjectMixerOutlinerMode::SelectActorsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 319 · prototype

```
UE_API void FObjectMixerOutlinerMode::SelectActorsInEditor(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176318)

<a id="sym-177022"></a>

## FObjectMixerOutlinerMode::SelectComponentsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 320 · prototype

```
UE_API void FObjectMixerOutlinerMode::SelectComponentsInEditor(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176319)

<a id="sym-177023"></a>

## FObjectMixerOutlinerMode::SelectSubObjectsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 321 · prototype

```
UE_API void FObjectMixerOutlinerMode::SelectSubObjectsInEditor(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176320)

<a id="sym-177024"></a>

## FObjectMixerOutlinerMode::SelectActorsInMixer

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 322 · prototype

```
UE_API void FObjectMixerOutlinerMode::SelectActorsInMixer(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176321)

<a id="sym-177025"></a>

## FObjectMixerOutlinerMode::SelectComponentsInMixer

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 323 · prototype

```
UE_API void FObjectMixerOutlinerMode::SelectComponentsInMixer(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176324)

<a id="sym-177026"></a>

## FObjectMixerOutlinerMode::GetSelectedActorsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 326 · prototype

```
UE_API TArray<AActor * > FObjectMixerOutlinerMode::GetSelectedActorsInEditor() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176327)

Комментарий исходника

```
Get the list of actors selected in the editor
```

<a id="sym-177027"></a>

## FObjectMixerOutlinerMode::GetSelectedComponentsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 329 · prototype

```
UE_API TArray<UActorComponent * > FObjectMixerOutlinerMode::GetSelectedComponentsInEditor() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176328)

Комментарий исходника

```
Get the list of components selected in the editor
```

<a id="sym-177028"></a>

## FObjectMixerOutlinerMode::GetSelectedSubObjectsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 332 · prototype

```
UE_API TArray<UObject * > FObjectMixerOutlinerMode::GetSelectedSubObjectsInEditor() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176329)

Комментарий исходника

```
Gets the list of actor sub-objects that are selected in the editor.
```

<a id="sym-177029"></a>

## FObjectMixerOutlinerMode::GetIsObjectOfFilteredClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 335 · prototype

```
UE_API bool FObjectMixerOutlinerMode::GetIsObjectOfFilteredClass(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176330)

Комментарий исходника

```
Check if an object is a member of one of the classes our list model is filtered to
```

<a id="sym-177030"></a>

## FObjectMixerOutlinerMode::BuildContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 338 · prototype

```
UE_API TSharedPtr<SWidget> FObjectMixerOutlinerMode::BuildContextMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176383)

Комментарий исходника

```
Build and up the context menu
```

<a id="sym-177031"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 340 · prototype

```
UE_API void FObjectMixerOutlinerMode::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176373)

Комментарий исходника

```
Register the context menu with the engine
```

<a id="sym-177032"></a>

## FObjectMixerOutlinerMode::CanPasteFoldersOnlyFromClipboard

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 341 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanPasteFoldersOnlyFromClipboard() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176411)

<a id="sym-177033"></a>

## FObjectMixerOutlinerMode::GetFolderNamesFromPayload

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 343 · prototype

```
UE_API bool FObjectMixerOutlinerMode::GetFolderNamesFromPayload(const FSceneOutlinerDragDropPayload & InPayload,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176412)

<a id="sym-177034"></a>

## FObjectMixerOutlinerMode::GetWorldDefaultRootFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 344 · prototype

```
UE_API FFolder FObjectMixerOutlinerMode::GetWorldDefaultRootFolder() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176415)

<a id="sym-177035"></a>

## FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 347 · prototype

```
UE_API void FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection()
```

[Разбор связанной реализации](symbols-0177.md#sym-176416)

Комментарий исходника

```
Synchronize both the actor and component selection with the editor, with components taking priority over actors
```

<a id="sym-177036"></a>

## FObjectMixerOutlinerMode::SynchronizeSelectedActorDescs

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 348 · prototype

```
UE_API void FObjectMixerOutlinerMode::SynchronizeSelectedActorDescs()
```

[Разбор связанной реализации](symbols-0177.md#sym-176420)

<a id="sym-177037"></a>

## FObjectMixerOutlinerMode::SynchronizeSubObjectSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 351 · prototype

```
UE_API void FObjectMixerOutlinerMode::SynchronizeSubObjectSelection()
```

[Разбор связанной реализации](symbols-0177.md#sym-176421)

Комментарий исходника

```
Synchronizes the object mixer's selection with any sub-objects selected elsewhere in the editor
```

<a id="sym-177038"></a>

## FObjectMixerOutlinerMode::OnActorEditorContextSubsystemChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 353 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnActorEditorContextSubsystemChanged()
```

[Разбор связанной реализации](symbols-0177.md#sym-176339)

<a id="sym-177039"></a>

## FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 356 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176355)

Комментарий исходника

```
Filter factories
```

<a id="sym-177040"></a>

## FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 357 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176357)

<a id="sym-177041"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 358 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176359)

<a id="sym-177042"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 359 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176361)

<a id="sym-177043"></a>

## FObjectMixerOutlinerMode::CreateHideComponentsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 360 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideComponentsFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176365)

<a id="sym-177044"></a>

## FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 361 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176367)

<a id="sym-177045"></a>

## FObjectMixerOutlinerMode::CreateHideUnloadedActorsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 362 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideUnloadedActorsFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176369)

<a id="sym-177046"></a>

## FObjectMixerOutlinerMode::CreateHideEmptyFoldersFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 363 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideEmptyFoldersFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176371)

<a id="sym-177047"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 364 · prototype

```
UE_API TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176363)

<a id="sym-177048"></a>

## FObjectMixerOutlinerMode::OnToggleAlwaysFrameSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 367 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnToggleAlwaysFrameSelection()
```

[Разбор связанной реализации](symbols-0177.md#sym-176340)

Комментарий исходника

```
Functions to expose selection framing to the UI
```

<a id="sym-177049"></a>

## FObjectMixerOutlinerMode::ShouldAlwaysFrameSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 368 · prototype

```
UE_API bool FObjectMixerOutlinerMode::ShouldAlwaysFrameSelection()
```

[Разбор связанной реализации](symbols-0177.md#sym-176341)

<a id="sym-177050"></a>

## FObjectMixerOutlinerMode::GetMutableConfig

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 375 · prototype

```
UE_API FObjectMixerOutlinerModeConfig * FObjectMixerOutlinerMode::GetMutableConfig() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176464)

Комментарий исходника

```
Get a mutable version of the ActorBrowser config for setting values.
@returns		The config for this ActorBrowser.
@note		If OutlinerIdentifier is not set for this outliner, it is not possible to store settings.
```

<a id="sym-177051"></a>

## FObjectMixerOutlinerMode::GetConstConfig

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 382 · prototype

```
UE_API const FObjectMixerOutlinerModeConfig * FObjectMixerOutlinerMode::GetConstConfig() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176465)

Комментарий исходника

```
Get a const version of the ActorBrowser config for getting values.
@returns		The config for this ActorBrowser.
@note		If OutlinerIdentifier is not set for this outliner, it is not possible to store settings.
```

<a id="sym-177052"></a>

## FObjectMixerOutlinerMode::SaveConfig

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 385 · prototype

```
UE_API void FObjectMixerOutlinerMode::SaveConfig()
```

[Разбор связанной реализации](symbols-0177.md#sym-176466)

Комментарий исходника

```
Save the config for this ActorBrowser
```

<a id="sym-177053"></a>

## FObjectMixerOutlinerMode::OnGenerateFilterClassMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 403 · prototype

```
UE_API TSharedRef<SWidget> FObjectMixerOutlinerMode::OnGenerateFilterClassMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176343)

<a id="sym-177054"></a>

## FObjectMixerOutlinerVisibilityColumn::FObjectMixerOutlinerVisibilityColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 18 · function

```
FObjectMixerOutlinerVisibilityColumn::FObjectMixerOutlinerVisibilityColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 18–29

```
18 Инициализирует — : FSceneOutlinerGutter(SceneOutliner)
20 Объявляет — const FName VisibleHoveredBrushName = TEXT("Level.VisibleHighlightIcon16x");
21 Объявляет — const FName VisibleNotHoveredBrushName = TEXT("Level.VisibleIcon16x");
22 Объявляет — const FName NotVisibleHoveredBrushName = TEXT("Level.NotVisibleHighlightIcon16x");
23 Объявляет — const FName NotVisibleNotHoveredBrushName = TEXT("Level.NotVisibleIcon16x");
25 Записывает в VisibleHoveredBrush значение FAppStyle::Get().GetBrush(VisibleHoveredBrushName)
26 Записывает в VisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(VisibleNotHoveredBrushName)
27 Записывает в NotVisibleHoveredBrush значение FAppStyle::Get().GetBrush(NotVisibleHoveredBrushName)
28 Записывает в NotVisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NotVisibleNotHoveredBrushName)
```

<a id="sym-177055"></a>

## FObjectMixerOutlinerVisibilityColumn::~FObjectMixerOutlinerVisibilityColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 30 · prototype

```
FObjectMixerOutlinerVisibilityColumn::~FObjectMixerOutlinerVisibilityColumn()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177056"></a>

## FObjectMixerOutlinerVisibilityColumn::ConstructRowWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 34 · prototype

```
const TSharedRef<SWidget> FObjectMixerOutlinerVisibilityColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0177.md#sym-176468)

Комментарий исходника

```

Begin ISceneOutlinerColumn Implementation
```

<a id="sym-177057"></a>

## FObjectMixerOutlinerSoloColumn::FObjectMixerOutlinerSoloColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 49 · function

```
FObjectMixerOutlinerSoloColumn::FObjectMixerOutlinerSoloColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 49–52

```
51 Записывает в WeakOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
```

<a id="sym-177058"></a>

## FObjectMixerOutlinerSoloColumn::~FObjectMixerOutlinerSoloColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 53 · prototype

```
FObjectMixerOutlinerSoloColumn::~FObjectMixerOutlinerSoloColumn()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177059"></a>

## FObjectMixerOutlinerSoloColumn::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 54 · prototype

```
FName FObjectMixerOutlinerSoloColumn::GetID()
```

[Разбор связанной реализации](symbols-0177.md#sym-176469)

<a id="sym-177060"></a>

## FObjectMixerOutlinerSoloColumn::GetLocalizedColumnName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 56 · prototype

```
FText FObjectMixerOutlinerSoloColumn::GetLocalizedColumnName()
```

[Разбор связанной реализации](symbols-0177.md#sym-176470)

<a id="sym-177061"></a>

## FObjectMixerOutlinerSoloColumn::GetColumnID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 60 · function

```
FName FObjectMixerOutlinerSoloColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает GetID()
```

<a id="sym-177062"></a>

## FObjectMixerOutlinerSoloColumn::ConstructHeaderRowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 61 · prototype

```
SHeaderRow::FColumn::FArguments FObjectMixerOutlinerSoloColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0177.md#sym-176471)

<a id="sym-177063"></a>

## FObjectMixerOutlinerSoloColumn::ConstructRowWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 62 · prototype

```
const TSharedRef<SWidget> FObjectMixerOutlinerSoloColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0177.md#sym-176472)

<a id="sym-177064"></a>

## FObjectMixerOutlinerSoloColumn::SupportsSorting

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 63 · function

```
bool FObjectMixerOutlinerSoloColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-177065"></a>

## FObjectMixerOutlinerSoloColumn::SortItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 64 · prototype

```
void FObjectMixerOutlinerSoloColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176474)

<a id="sym-177066"></a>

## FObjectMixerOutlinerSoloColumn::GetForegroundColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 70 · prototype

```
FSlateColor FObjectMixerOutlinerSoloColumn::GetForegroundColor(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> * Row) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176477)

<a id="sym-177067"></a>

## FObjectMixerOutlinerSoloColumn::OnClickSoloIcon

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 73 · prototype

```
void FObjectMixerOutlinerSoloColumn::OnClickSoloIcon(const FSceneOutlinerTreeItemRef RowPtr)
```

[Разбор связанной реализации](symbols-0177.md#sym-176478)

<a id="sym-177068"></a>

## FObjectMixerOutlinerPropertyColumn::FObjectMixerOutlinerPropertyColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 81 · function

```
FObjectMixerOutlinerPropertyColumn::FObjectMixerOutlinerPropertyColumn(ISceneOutliner & SceneOutliner,FProperty * InProperty)
```

AST · строки 81–85

```
83 Записывает в Property значение InProperty
84 Записывает в WeakOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
```

<a id="sym-177069"></a>

## FObjectMixerOutlinerPropertyColumn::~FObjectMixerOutlinerPropertyColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 86 · prototype

```
FObjectMixerOutlinerPropertyColumn::~FObjectMixerOutlinerPropertyColumn()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177070"></a>

## FObjectMixerOutlinerPropertyColumn::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 87 · prototype

```
FName FObjectMixerOutlinerPropertyColumn::GetID(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0177.md#sym-176480)

<a id="sym-177071"></a>

## FObjectMixerOutlinerPropertyColumn::GetDisplayNameText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 89 · prototype

```
FText FObjectMixerOutlinerPropertyColumn::GetDisplayNameText(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0177.md#sym-176481)

<a id="sym-177072"></a>

## FObjectMixerOutlinerPropertyColumn::GetColumnID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 93 · function

```
FName FObjectMixerOutlinerPropertyColumn::GetColumnID()
```

Возвращает результат GetID с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает GetID(Property)
```

<a id="sym-177073"></a>

## FObjectMixerOutlinerPropertyColumn::ConstructHeaderRowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 94 · prototype

```
SHeaderRow::FColumn::FArguments FObjectMixerOutlinerPropertyColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0177.md#sym-176482)

<a id="sym-177074"></a>

## FObjectMixerOutlinerPropertyColumn::ConstructRowWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 95 · prototype

```
const TSharedRef<SWidget> FObjectMixerOutlinerPropertyColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0177.md#sym-176483)

<a id="sym-177075"></a>

## FObjectMixerOutlinerPropertyColumn::SupportsSorting

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 96 · function

```
bool FObjectMixerOutlinerPropertyColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-177076"></a>

## FObjectMixerOutlinerPropertyColumn::OnPropertyChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 102 · prototype

```
void FObjectMixerOutlinerPropertyColumn::OnPropertyChanged(const FPropertyChangedEvent & Event,TWeakPtr<ISceneOutlinerTreeItem> WeakRowPtr) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176484)

<a id="sym-177077"></a>

## FObjectMixerOutlinerTextInfoColumn::FObjectMixerOutlinerTextInfoColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.h, строка 111 · function

```
FObjectMixerOutlinerTextInfoColumn::FObjectMixerOutlinerTextInfoColumn(ISceneOutliner & SceneOutliner,const FName InColumnName,const FGetTextForItem & InGetTextForItem,const FText InColumnToolTip)
```

AST · строки 111–115

```
114 Инициализирует — : FTextInfoColumn(SceneOutliner, InColumnName, InGetTextForItem, InColumnToolTip)
115 Пустое тело функции.
```

<a id="sym-177078"></a>

## FAssetClassMap::operator ==

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 20 · function

```
bool FAssetClassMap::operator ==(const FAssetClassMap & Other) const
```

Результат определяет оператор == для левого операнда Class и правого операнда Other.Class.

AST · строки 20–23

```
22 Возвращает Class == Other.Class
```

<a id="sym-177079"></a>

## SFilterClassMenuItem::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 30 · function

```
SFilterClassMenuItem::SLATE_BEGIN_ARGS(SFilterClassMenuItem)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-177080"></a>

## SFilterClassMenuItem::SLATE_END_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 33 · function

```
SFilterClassMenuItem::SLATE_END_ARGS()
```

Границы Ctags · строки 33–126

```
38 Объявляет — const bool bHasValidAssetData = AssetClassMap.AssetData.IsValid();
40 Объявляет — FText ToolTipText;
41 Если (bHasValidAssetData)
43   Объявляет — const TSharedPtr<FUICommandInfo> FindInContentBrowserCommand = FGlobalEditorCommonCommands::Get().FindInContentBrowser;
44   Вызывает checkf(FindInContentBrowserCommand.IsValid(), TEXT("FGlobalEditorCommonCommands::FindInContentBrowser command not found!"))
45   Записывает в ToolTipText значение FindInContentBrowserCommand->GetDescription()
47 Иначе
49   Записывает в ToolTipText значение NSLOCTEXT("SFilterClassMenuItem", "NoBlueprintFilterFound", "This filter class is not a Blueprint class.")
52 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText(TooltipText) .IsEnabled(!bIsDefaultClass) +SHorizontalBox::Slot() .Padding(FMargin(0, 0, 8, 0)) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this, AssetClassMap, &FilterClassSelectionInfos](ECheckBoxState NewState) { if (FObjectMixerOutlinerMode::FFilterClassSelectionInfo* Match = Algo::FindByPredicate(FilterClassSelectionInfos, [AssetClassMap](const FObjectMixerOutlinerMode::FFilterClassSelectionInfo& Other) { return Other.Class == AssetClassMap.Class; })) { Match->bIsUserSelected = !Match->bIsUserSelected; } }) .IsChecked_Lambda([this, AssetClassMap, &FilterClassSelectionInfos]() { bool bShouldBeChecked = false; if (const FObjectMixerOutlinerMode::FFilterClassSelectionInfo* Match = Algo::FindByPredicate(FilterClassSelectionInfos, [AssetClassMap](const FObjectMixerOutlinerMode::FFilterClassSelectionInfo& Other) { return Other.Class == AssetClassMap.Class; })) { bShouldBeChecked = Match->bIsUserSelected; } return bShouldBeChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 8, 0)) [ SNew(STextBlock) .Text(FText::FromString( AssetClassMap.Class->GetName().EndsWith(TEXT("_C")) ? AssetClassMap.Class->GetName().LeftChop(2) : AssetClassMap.Class->GetName())) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FMargin(2)) .IsEnabled(bHasValidAssetData) .ToolTipText(ToolTipText) .OnClicked_Lambda([AssetClassMap]() { const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets({AssetClassMap.AssetData}); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SystemWideCommands.FindInContentBrowser.Small")) ] ] ]
```

<a id="sym-177081"></a>

## SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 64 · function

```
SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530102(ECheckBoxState NewState)
```

Лямбда AST · строки 64–74

```
63 Захват лямбды — [this, AssetClassMap, &FilterClassSelectionInfos]
65 Если (FObjectMixerOutlinerMode::FFilterClassSelectionInfo* Match = Algo::FindByPredicate(FilterClassSelectionInfos, [AssetClassMap](const FObjectMixerOutlinerMode::FFilterClassSelectionInfo& Other) { return Other.Class == AssetClassMap.Class; }))
72   Записывает в Match->bIsUserSelected значение !Match->bIsUserSelected
```

<a id="sym-177082"></a>

## SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530102::__anon347dec530202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 68 · function

```
SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530102::__anon347dec530202(const FObjectMixerOutlinerMode::FFilterClassSelectionInfo& Other)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [AssetClassMap]
69 Возвращает Other.Class == AssetClassMap.Class
```

<a id="sym-177083"></a>

## SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 76 · function

```
SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530302()
```

Лямбда AST · строки 76–89

```
75 Захват лямбды — [this, AssetClassMap, &FilterClassSelectionInfos]
77 Объявляет — bool bShouldBeChecked = false;
79 Если (const FObjectMixerOutlinerMode::FFilterClassSelectionInfo* Match = Algo::FindByPredicate(FilterClassSelectionInfos, [AssetClassMap](const FObjectMixerOutlinerMode::FFilterClassSelectionInfo& Other) { return Other.Class == AssetClassMap.Class; }))
86   Записывает в bShouldBeChecked значение Match->bIsUserSelected
88 Возвращает bShouldBeChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-177084"></a>

## SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530302::__anon347dec530402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 82 · function

```
SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530302::__anon347dec530402(const FObjectMixerOutlinerMode::FFilterClassSelectionInfo& Other)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [AssetClassMap]
83 Возвращает Other.Class == AssetClassMap.Class
```

<a id="sym-177085"></a>

## SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/SFilterClassMenuItem.h, строка 114 · function

```
SFilterClassMenuItem::SLATE_END_ARGS::__anon347dec530502()
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — [AssetClassMap]
115 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
116 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets({AssetClassMap.AssetData})
118 Возвращает FReply::Handled()
```

<a id="sym-177086"></a>

## FObjectMixerEditorList::FObjectMixerEditorList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 25 · prototype

```
UE_API FObjectMixerEditorList::FObjectMixerEditorList(const FName InModuleName,TSharedPtr<IObjectMixerSelectionInterface> InSelectionInterface=nullptr)
```

[Разбор связанной реализации](symbols-0177.md#sym-176511)

<a id="sym-177087"></a>

## FObjectMixerEditorList::~FObjectMixerEditorList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 27 · prototype

```
UE_API FObjectMixerEditorList::~FObjectMixerEditorList()
```

[Разбор связанной реализации](symbols-0177.md#sym-176512)

<a id="sym-177088"></a>

## FObjectMixerEditorList::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 29 · prototype

```
UE_API void FObjectMixerEditorList::Initialize()
```

[Разбор связанной реализации](symbols-0177.md#sym-176485)

<a id="sym-177089"></a>

## FObjectMixerEditorList::RegisterAndMapContextMenuCommands

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 31 · prototype

```
UE_API void FObjectMixerEditorList::RegisterAndMapContextMenuCommands()
```

[Разбор связанной реализации](symbols-0177.md#sym-176487)

<a id="sym-177090"></a>

## FObjectMixerEditorList::GetOrCreateWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> FObjectMixerEditorList::GetOrCreateWidget()
```

[Разбор связанной реализации](symbols-0177.md#sym-176514)

Комментарий исходника

```
Creates a new widget only if one does not already exist. Otherwise returns the existing widget.
```

<a id="sym-177091"></a>

## FObjectMixerEditorList::CreateWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 37 · prototype

```
UE_API TSharedRef<SWidget> FObjectMixerEditorList::CreateWidget()
```

[Разбор связанной реализации](symbols-0177.md#sym-176515)

Комментарий исходника

```
Creates a new widget, replacing the existing one's pointer. Not useful to call alone, use RequestRegenerateListWidget
```

<a id="sym-177092"></a>

## FObjectMixerEditorList::RequestRegenerateListWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 40 · prototype

```
UE_API void FObjectMixerEditorList::RequestRegenerateListWidget()
```

[Разбор связанной реализации](symbols-0177.md#sym-176516)

Комментарий исходника

```
Calls back to the module to replace the widget in the dock tab. Call when columns or the object filters have changed.
```

<a id="sym-177093"></a>

## FObjectMixerEditorList::RequestRebuildList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 43 · prototype

```
UE_API void FObjectMixerEditorList::RequestRebuildList() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176518)

Комментарий исходника

```
Rebuild the list items and refresh the list. Call when adding or removing items.
```

<a id="sym-177094"></a>

## FObjectMixerEditorList::RefreshList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 49 · prototype

```
UE_API void FObjectMixerEditorList::RefreshList() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176519)

Комментарий исходника

```
Refresh list filters and sorting.
Useful for when the list state has gone stale but the variable count has not changed.
```

<a id="sym-177095"></a>

## FObjectMixerEditorList::GetSelectionInterface

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 52 · function

```
TSharedPtr<IObjectMixerSelectionInterface> FObjectMixerEditorList::GetSelectionInterface() const
```

AST · строки 52–52

```
52 Возвращает SelectionInterface
```

<a id="sym-177096"></a>

## FObjectMixerEditorList::BuildPerformanceCache

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 54 · prototype

```
UE_API void FObjectMixerEditorList::BuildPerformanceCache()
```

[Разбор связанной реализации](symbols-0177.md#sym-176520)

<a id="sym-177097"></a>

## FObjectMixerEditorList::ShouldShowTransientObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 56 · prototype

```
UE_API bool FObjectMixerEditorList::ShouldShowTransientObjects() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176521)

<a id="sym-177098"></a>

## FObjectMixerEditorList::OnRenameCommand

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 59 · prototype

```
UE_API void FObjectMixerEditorList::OnRenameCommand()
```

[Разбор связанной реализации](symbols-0177.md#sym-176522)

Комментарий исходника

```
Called when the Rename command is executed from the UI or hotkey.
```

<a id="sym-177099"></a>

## FObjectMixerEditorList::RebuildCollectionSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 61 · prototype

```
UE_API void FObjectMixerEditorList::RebuildCollectionSelector()
```

[Разбор связанной реализации](symbols-0177.md#sym-176488)

<a id="sym-177100"></a>

## FObjectMixerEditorList::SetDefaultFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 63 · prototype

```
UE_API void FObjectMixerEditorList::SetDefaultFilterClass(UClass * InNewClass)
```

[Разбор связанной реализации](symbols-0177.md#sym-176489)

<a id="sym-177101"></a>

## FObjectMixerEditorList::IsClassSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 64 · prototype

```
UE_API bool FObjectMixerEditorList::IsClassSelected(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176490)

<a id="sym-177102"></a>

## FObjectMixerEditorList::GetObjectFilterInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 66 · prototype

```
UE_API const TArray<TObjectPtr<UObjectMixerObjectFilter>> & FObjectMixerEditorList::GetObjectFilterInstances()
```

[Разбор связанной реализации](symbols-0177.md#sym-176491)

<a id="sym-177103"></a>

## FObjectMixerEditorList::GetMainObjectFilterInstance

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 68 · prototype

```
UE_API const UObjectMixerObjectFilter * FObjectMixerEditorList::GetMainObjectFilterInstance()
```

[Разбор связанной реализации](symbols-0177.md#sym-176492)

<a id="sym-177104"></a>

## FObjectMixerEditorList::CacheObjectFilterInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 70 · prototype

```
UE_API void FObjectMixerEditorList::CacheObjectFilterInstances()
```

[Разбор связанной реализации](symbols-0177.md#sym-176493)

<a id="sym-177105"></a>

## FObjectMixerEditorList::GetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 73 · function

```
EObjectMixerTreeViewMode FObjectMixerEditorList::GetTreeViewMode()
```

AST · строки 73–76

```
75 Возвращает TreeViewMode
```

<a id="sym-177106"></a>

## FObjectMixerEditorList::SetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 78 · function

```
void FObjectMixerEditorList::SetTreeViewMode(EObjectMixerTreeViewMode InViewMode)
```

AST · строки 78–82

```
80 Записывает в TreeViewMode значение InViewMode
81 Вызывает RequestRebuildList()
```

<a id="sym-177107"></a>

## FObjectMixerEditorList::ForceGetObjectClassesToFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 88 · prototype

```
UE_API TSet<UClass * > FObjectMixerEditorList::ForceGetObjectClassesToFilter()
```

[Разбор связанной реализации](symbols-0177.md#sym-176494)

Комментарий исходника

```
Force returns result from Filter->ForceGetObjectClassesToFilter.
Generally, you want to get this from the public performance cache.
```

<a id="sym-177108"></a>

## FObjectMixerEditorList::ForceGetObjectClassesToPlace

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 94 · prototype

```
UE_API TSet<TSubclassOf<AActor>> FObjectMixerEditorList::ForceGetObjectClassesToPlace()
```

[Разбор связанной реализации](symbols-0177.md#sym-176495)

Комментарий исходника

```
Force returns result from Filter->ForceGetObjectClassesToPlace.
Generally, you want to get this from the public performance cache.
```

<a id="sym-177109"></a>

## FObjectMixerEditorList::GetObjectFilterClasses

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 96 · function

```
const TArray<TSubclassOf<UObjectMixerObjectFilter>> & FObjectMixerEditorList::GetObjectFilterClasses() const
```

Границы Ctags · строки 96–99

```
98 Возвращает ObjectFilterClasses
```

<a id="sym-177110"></a>

## FObjectMixerEditorList::AddObjectFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 101 · prototype

```
UE_API void FObjectMixerEditorList::AddObjectFilterClass(UClass * InObjectFilterClass,const bool bShouldRebuild=true)
```

[Разбор связанной реализации](symbols-0177.md#sym-176496)

<a id="sym-177111"></a>

## FObjectMixerEditorList::RemoveObjectFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 103 · prototype

```
UE_API void FObjectMixerEditorList::RemoveObjectFilterClass(UClass * InObjectFilterClass,const bool bCacheAndRebuild=true)
```

[Разбор связанной реализации](symbols-0177.md#sym-176497)

<a id="sym-177112"></a>

## FObjectMixerEditorList::ResetObjectFilterClasses

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 105 · function

```
void FObjectMixerEditorList::ResetObjectFilterClasses(const bool bCacheAndRebuild=true)
```

AST · строки 105–113

```
107 Вызывает ObjectFilterClasses.Empty(ObjectFilterClasses.Num())
109 Если (bCacheAndRebuild)
111   Вызывает CacheAndRebuildFilters()
```

<a id="sym-177113"></a>

## FObjectMixerEditorList::CacheAndRebuildFilters

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 115 · function

```
void FObjectMixerEditorList::CacheAndRebuildFilters(const bool bShouldRegenerateWidget=false)
```

AST · строки 115–126

```
117 Вызывает CacheObjectFilterInstances()
119 Если (bShouldRegenerateWidget)
121   Вызывает RequestRegenerateListWidget()
122   Завершает вызов без значения
125 Вызывает RequestRebuildList()
```

<a id="sym-177114"></a>

## FObjectMixerEditorList::GetModuleName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 129 · function

```
FName FObjectMixerEditorList::GetModuleName() const
```

AST · строки 129–132

```
131 Возвращает ModuleName
```

<a id="sym-177115"></a>

## FObjectMixerEditorList::GetModulePtr

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 134 · prototype

```
UE_API FObjectMixerEditorModule * FObjectMixerEditorList::GetModulePtr() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176498)

<a id="sym-177116"></a>

## FObjectMixerEditorList::GetSerializedData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 139 · prototype

```
UE_API UObjectMixerEditorSerializedData * FObjectMixerEditorList::GetSerializedData() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176499)

Комментарий исходника

```
Get a pointer to the UObjectMixerEditorSerializedData object along with the name of the filter represented by this ListModel instance.
```

<a id="sym-177117"></a>

## FObjectMixerEditorList::RequestAddObjectsToCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 140 · prototype

```
UE_API bool FObjectMixerEditorList::RequestAddObjectsToCollection(const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToAdd) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176500)

<a id="sym-177118"></a>

## FObjectMixerEditorList::RequestRemoveObjectsFromCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 141 · prototype

```
UE_API bool FObjectMixerEditorList::RequestRemoveObjectsFromCollection(const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToRemove) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176501)

<a id="sym-177119"></a>

## FObjectMixerEditorList::RequestRemoveCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 142 · prototype

```
UE_API bool FObjectMixerEditorList::RequestRemoveCollection(const FName & CollectionName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176502)

<a id="sym-177120"></a>

## FObjectMixerEditorList::RequestDuplicateCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 143 · prototype

```
UE_API bool FObjectMixerEditorList::RequestDuplicateCollection(const FName & CollectionToDuplicateName,FName & DesiredDuplicateName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176503)

<a id="sym-177121"></a>

## FObjectMixerEditorList::RequestReorderCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 144 · prototype

```
UE_API bool FObjectMixerEditorList::RequestReorderCollection(const FName & CollectionToMoveName,const FName & CollectionInsertBeforeName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176504)

<a id="sym-177122"></a>

## FObjectMixerEditorList::RequestRenameCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 145 · prototype

```
UE_API bool FObjectMixerEditorList::RequestRenameCollection(const FName & CollectionNameToRename,const FName & NewCollectionName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176505)

<a id="sym-177123"></a>

## FObjectMixerEditorList::DoesCollectionExist

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 146 · prototype

```
UE_API bool FObjectMixerEditorList::DoesCollectionExist(const FName & CollectionName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176506)

<a id="sym-177124"></a>

## FObjectMixerEditorList::IsObjectInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 147 · prototype

```
UE_API bool FObjectMixerEditorList::IsObjectInCollection(const FName & CollectionName,const FSoftObjectPath & InObject) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176507)

<a id="sym-177125"></a>

## FObjectMixerEditorList::GetCollectionsForObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 148 · prototype

```
UE_API TSet<FName> FObjectMixerEditorList::GetCollectionsForObject(const FSoftObjectPath & InObject) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176508)

<a id="sym-177126"></a>

## FObjectMixerEditorList::GetAllCollectionNames

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 149 · prototype

```
UE_API TArray<FName> FObjectMixerEditorList::GetAllCollectionNames() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176509)

<a id="sym-177127"></a>

## FObjectMixerEditorList::GetDefaultFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 155 · prototype

```
UE_API const TSubclassOf<UObjectMixerObjectFilter> & FObjectMixerEditorList::GetDefaultFilterClass() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176510)

Комментарий исходника

```
This is the filter class used to initialize the ListModel.
This filter class cannot be turned off by the end user.
```

<a id="sym-177128"></a>

## FObjectMixerEditorList::OnPostFilterChange

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 157 · prototype

```
UE_API void FObjectMixerEditorList::OnPostFilterChange()
```

[Разбор связанной реализации](symbols-0177.md#sym-176517)

<a id="sym-177129"></a>

## FObjectMixerEditorList::FlushWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 165 · prototype

```
UE_API void FObjectMixerEditorList::FlushWidget()
```

[Разбор связанной реализации](symbols-0177.md#sym-176513)

<a id="sym-177130"></a>

## FObjectMixerEditorList::GetSelectedTreeViewItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 167 · prototype

```
UE_API TArray<TSharedPtr<ISceneOutlinerTreeItem>> FObjectMixerEditorList::GetSelectedTreeViewItems() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176523)

<a id="sym-177131"></a>

## FObjectMixerEditorList::GetSelectedTreeViewItemCount

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 168 · prototype

```
UE_API int32 FObjectMixerEditorList::GetSelectedTreeViewItemCount() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176524)

<a id="sym-177132"></a>

## FObjectMixerEditorList::GetSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 170 · prototype

```
UE_API TSet<TSharedPtr<ISceneOutlinerTreeItem>> FObjectMixerEditorList::GetSoloRows() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176525)

<a id="sym-177133"></a>

## FObjectMixerEditorList::ClearSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 171 · prototype

```
UE_API void FObjectMixerEditorList::ClearSoloRows()
```

[Разбор связанной реализации](symbols-0177.md#sym-176526)

<a id="sym-177134"></a>

## FObjectMixerEditorList::IsListInSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 174 · prototype

```
UE_API bool FObjectMixerEditorList::IsListInSoloState() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176527)

Комментарий исходника

```
Returns true if at least one row is set to Solo.
```

<a id="sym-177135"></a>

## FObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 180 · prototype

```
UE_API void FObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow()
```

[Разбор связанной реализации](symbols-0177.md#sym-176528)

Комментарий исходника

```
Determines whether rows' objects should be temporarily hidden in editor based on each row's visibility rules,
then sets each object's visibility in editor.
```

<a id="sym-177136"></a>

## FObjectMixerEditorList::GetSelectedCollections

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 183 · prototype

```
UE_API const TSet<FName> & FObjectMixerEditorList::GetSelectedCollections() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176529)

Комментарий исходника

```
Represents the collections the user has selected in the UI. If empty, "All" is considered as selected.
```

<a id="sym-177137"></a>

## FObjectMixerEditorList::IsCollectionSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 184 · prototype

```
UE_API bool FObjectMixerEditorList::IsCollectionSelected(const FName & CollectionName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176530)

Комментарий исходника

```
Represents the collections the user has selected in the UI. If empty, "All" is considered as selected.
```

<a id="sym-177138"></a>

## FObjectMixerEditorList::SetSelectedCollections

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 185 · prototype

```
UE_API void FObjectMixerEditorList::SetSelectedCollections(const TSet<FName> InSelectedCollections)
```

[Разбор связанной реализации](symbols-0177.md#sym-176531)

Комментарий исходника

```
Represents the collections the user has selected in the UI. If empty, "All" is considered as selected.
```

<a id="sym-177139"></a>

## FObjectMixerEditorList::SetCollectionSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 186 · prototype

```
UE_API void FObjectMixerEditorList::SetCollectionSelected(const FName & CollectionName,const bool bNewSelected)
```

[Разбор связанной реализации](symbols-0177.md#sym-176532)

<a id="sym-177140"></a>

## FObjectMixerEditorList::BindRefreshDelegates

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 200 · prototype

```
UE_API void FObjectMixerEditorList::BindRefreshDelegates()
```

[Разбор связанной реализации](symbols-0177.md#sym-176533)

Комментарий исходника

```
Bind delegates to refresh the list when editor state changes.
```

<a id="sym-177141"></a>

## FObjectMixerEditorList::UnbindRefreshDelegates

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 203 · prototype

```
UE_API void FObjectMixerEditorList::UnbindRefreshDelegates()
```

[Разбор связанной реализации](symbols-0177.md#sym-176548)

Комментарий исходника

```
Unbind delegates to refresh the list when editor state changes.
```

<a id="sym-177142"></a>

## FObjectMixerEditorList::GetPropertiesThatRequireRefresh

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 206 · prototype

```
UE_API TSet<FName> FObjectMixerEditorList::GetPropertiesThatRequireRefresh()
```

[Разбор связанной реализации](symbols-0177.md#sym-176549)

Комментарий исходника

```
If a property is changed that has a name found in this set, the list will be refreshed.
```

<a id="sym-177143"></a>

## FObjectMixerEditorList::AddReferencedObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 208 · function

```
void FObjectMixerEditorList::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ObjectFilterInstances. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Collector.AddReferencedObjects(ObjectFilterInstances)
```

<a id="sym-177144"></a>

## FObjectMixerEditorList::GetReferencerName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorList.h, строка 212 · function

```
FString FObjectMixerEditorList::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FObjectMixerEditorList". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает TEXT("FObjectMixerEditorList")
```

<a id="sym-177145"></a>

## FObjectMixerEditorListRowData::FPropertyPropagationInfo::FPropertyPropagationInfo

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 36 · prototype

```
FObjectMixerEditorListRowData::FPropertyPropagationInfo::FPropertyPropagationInfo()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177146"></a>

## FObjectMixerEditorListRowData::FPropertyPropagationInfo::operator ==

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 42 · function

```
bool FObjectMixerEditorListRowData::FPropertyPropagationInfo::operator ==(const FPropertyPropagationInfo & Other) const
```

Результат определяет оператор == для левого операнда PropertyName и правого операнда Other.PropertyName.

AST · строки 42–45

```
44 Возвращает PropertyName == Other.PropertyName
```

<a id="sym-177147"></a>

## FObjectMixerEditorListRowData::GetTypeHash

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 47 · function

```
uint32 FObjectMixerEditorListRowData::GetTypeHash(const FPropertyPropagationInfo & Other)
```

Возвращает результат GetTypeHash с аргументами Other.PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetTypeHash(Other.PropertyName)
```

<a id="sym-177148"></a>

## FObjectMixerEditorListRowData::FObjectMixerEditorListRowData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 53 · function

```
FObjectMixerEditorListRowData::FObjectMixerEditorListRowData(SSceneOutliner * InSceneOutliner,const FText & InDisplayNameOverride=FText::GetEmpty ())
```

AST · строки 53–61

```
55 Инициализирует — : DisplayNameOverride(InDisplayNameOverride)
57 Если (InSceneOutliner)
59   Записывает в SceneOutlinerPtr значение StaticCastSharedRef<SSceneOutliner>(InSceneOutliner->AsShared())
```

<a id="sym-177149"></a>

## FObjectMixerEditorListRowData::FObjectMixerEditorListRowData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 63 · prototype

```
FObjectMixerEditorListRowData::FObjectMixerEditorListRowData()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177150"></a>

## FObjectMixerEditorListRowData::~FObjectMixerEditorListRowData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 65 · prototype

```
FObjectMixerEditorListRowData::~FObjectMixerEditorListRowData()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177151"></a>

## FObjectMixerEditorListRowData::IsValid

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 67 · function

```
bool FObjectMixerEditorListRowData::IsValid() const
```

Возвращает результат SceneOutlinerPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает SceneOutlinerPtr.IsValid()
```

<a id="sym-177152"></a>

## FObjectMixerEditorListRowData::GetObjectFilterInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 72 · prototype

```
UE_API const TArray<TObjectPtr<UObjectMixerObjectFilter>> & FObjectMixerEditorListRowData::GetObjectFilterInstances() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176550)

<a id="sym-177153"></a>

## FObjectMixerEditorListRowData::GetMainObjectFilterInstance

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 74 · prototype

```
UE_API const UObjectMixerObjectFilter * FObjectMixerEditorListRowData::GetMainObjectFilterInstance() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176551)

<a id="sym-177154"></a>

## FObjectMixerEditorListRowData::GetIsTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 76 · prototype

```
UE_API bool FObjectMixerEditorListRowData::GetIsTreeViewItemExpanded(const TSharedRef<ISceneOutlinerTreeItem> InRow)
```

[Разбор связанной реализации](symbols-0177.md#sym-176552)

<a id="sym-177155"></a>

## FObjectMixerEditorListRowData::SetIsTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 77 · prototype

```
UE_API void FObjectMixerEditorListRowData::SetIsTreeViewItemExpanded(const TSharedRef<ISceneOutlinerTreeItem> InRow,const bool bNewExpanded)
```

[Разбор связанной реализации](symbols-0177.md#sym-176553)

<a id="sym-177156"></a>

## FObjectMixerEditorListRowData::GetIsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 79 · prototype

```
UE_API bool FObjectMixerEditorListRowData::GetIsSelected(const TSharedRef<ISceneOutlinerTreeItem> InRow)
```

[Разбор связанной реализации](symbols-0177.md#sym-176554)

<a id="sym-177157"></a>

## FObjectMixerEditorListRowData::SetIsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 80 · prototype

```
UE_API void FObjectMixerEditorListRowData::SetIsSelected(const TSharedRef<ISceneOutlinerTreeItem> InRow,const bool bNewSelected)
```

[Разбор связанной реализации](symbols-0177.md#sym-176555)

<a id="sym-177158"></a>

## FObjectMixerEditorListRowData::HasAtLeastOneChildThatIsNotSolo

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 82 · prototype

```
UE_API bool FObjectMixerEditorListRowData::HasAtLeastOneChildThatIsNotSolo(const TSharedRef<ISceneOutlinerTreeItem> InRow,const bool bRecursive=true) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176556)

<a id="sym-177159"></a>

## FObjectMixerEditorListRowData::GetDisplayNameOverride

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 85 · function

```
const FText & FObjectMixerEditorListRowData::GetDisplayNameOverride() const
```

Границы Ctags · строки 85–88

```
87 Возвращает DisplayNameOverride
```

<a id="sym-177160"></a>

## FObjectMixerEditorListRowData::SetDisplayNameOverride

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 90 · function

```
void FObjectMixerEditorListRowData::SetDisplayNameOverride(const FText & InDisplayNameOverride)
```

Выполняет присваивание DisplayNameOverride из InDisplayNameOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в DisplayNameOverride значение InDisplayNameOverride
```

<a id="sym-177161"></a>

## FObjectMixerEditorListRowData::GetListView

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 95 · prototype

```
UE_API TWeakPtr<SObjectMixerEditorList> FObjectMixerEditorListRowData::GetListView() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176557)

<a id="sym-177162"></a>

## FObjectMixerEditorListRowData::GetSelectedTreeViewItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 97 · prototype

```
UE_API TArray<TSharedPtr<ISceneOutlinerTreeItem>> FObjectMixerEditorListRowData::GetSelectedTreeViewItems() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176558)

<a id="sym-177163"></a>

## FObjectMixerEditorListRowData::OnChangeVisibility

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 99 · prototype

```
UE_API void FObjectMixerEditorListRowData::OnChangeVisibility(const FSceneOutlinerTreeItemRef TreeItem,const bool bNewVisible)
```

[Разбор связанной реализации](symbols-0177.md#sym-176559)

<a id="sym-177164"></a>

## FObjectMixerEditorListRowData::GetVisibilityRules

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 101 · prototype

```
UE_API const FTransientEditorVisibilityRules & FObjectMixerEditorListRowData::GetVisibilityRules() const
```

Реализация для этой записи пока не установлена.

<a id="sym-177165"></a>

## FObjectMixerEditorListRowData::SetVisibilityRules

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 102 · prototype

```
UE_API void FObjectMixerEditorListRowData::SetVisibilityRules(const FTransientEditorVisibilityRules & InVisibilityRules)
```

[Разбор связанной реализации](symbols-0177.md#sym-176568)

<a id="sym-177166"></a>

## FObjectMixerEditorListRowData::IsUserSetHiddenInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 104 · prototype

```
UE_API bool FObjectMixerEditorListRowData::IsUserSetHiddenInEditor() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176560)

<a id="sym-177167"></a>

## FObjectMixerEditorListRowData::SetUserHiddenInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 105 · prototype

```
UE_API void FObjectMixerEditorListRowData::SetUserHiddenInEditor(const bool bNewHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176561)

<a id="sym-177168"></a>

## FObjectMixerEditorListRowData::GetRowSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 107 · prototype

```
UE_API bool FObjectMixerEditorListRowData::GetRowSoloState() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176562)

<a id="sym-177169"></a>

## FObjectMixerEditorListRowData::SetRowSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 108 · prototype

```
UE_API void FObjectMixerEditorListRowData::SetRowSoloState(const bool bNewSolo)
```

[Разбор связанной реализации](symbols-0177.md#sym-176563)

<a id="sym-177170"></a>

## FObjectMixerEditorListRowData::ClearSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 110 · prototype

```
UE_API void FObjectMixerEditorListRowData::ClearSoloRows() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176564)

<a id="sym-177171"></a>

## FObjectMixerEditorListRowData::GetIsHybridRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 112 · function

```
bool FObjectMixerEditorListRowData::GetIsHybridRow() const
```

Возвращает результат HybridComponentPath.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает HybridComponentPath.IsValid()
```

<a id="sym-177172"></a>

## FObjectMixerEditorListRowData::GetHybridComponent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 117 · function

```
UActorComponent * FObjectMixerEditorListRowData::GetHybridComponent() const
```

Возвращает результат HybridComponentPath.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает HybridComponentPath.Get()
```

<a id="sym-177173"></a>

## FObjectMixerEditorListRowData::SetHybridComponent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 123 · function

```
void FObjectMixerEditorListRowData::SetHybridComponent(UActorComponent * InHybridComponent)
```

Выполняет присваивание HybridComponentPath из InHybridComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в HybridComponentPath значение InHybridComponent
```

<a id="sym-177174"></a>

## FObjectMixerEditorListRowData::PropagateChangesToSimilarSelectedRowProperties

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerEditorListRowData.h, строка 131 · prototype

```
UE_API bool FObjectMixerEditorListRowData::PropagateChangesToSimilarSelectedRowProperties(const TSharedRef<ISceneOutlinerTreeItem> InRow,const FPropertyPropagationInfo PropertyPropagationInfo)
```

[Разбор связанной реализации](symbols-0177.md#sym-176566)

Комментарий исходника

```
Attempt to propagate a property's new value to other selected rows.
@return Returns true if the property's handle was found or there is no work to do (i.e., no property name specified or this row is not selected)
```

<a id="sym-177175"></a>

## FObjectMixerUtils::AsFolderRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 24 · prototype

```
FObjectMixerEditorListRowFolder * FObjectMixerUtils::AsFolderRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176569)

<a id="sym-177176"></a>

## FObjectMixerUtils::AsActorRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 25 · prototype

```
FObjectMixerEditorListRowActor * FObjectMixerUtils::AsActorRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176570)

<a id="sym-177177"></a>

## FObjectMixerUtils::AsComponentRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 26 · prototype

```
FObjectMixerEditorListRowComponent * FObjectMixerUtils::AsComponentRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176571)

<a id="sym-177178"></a>

## FObjectMixerUtils::AsObjectRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 27 · prototype

```
FObjectMixerEditorListRowUObject * FObjectMixerUtils::AsObjectRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176572)

<a id="sym-177179"></a>

## FObjectMixerUtils::GetRowData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 29 · prototype

```
FObjectMixerEditorListRowData * FObjectMixerUtils::GetRowData(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176573)

<a id="sym-177180"></a>

## FObjectMixerUtils::GetRowObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 31 · prototype

```
UObject * FObjectMixerUtils::GetRowObject(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem,const bool bGetHybridRowComponent=false)
```

[Разбор связанной реализации](symbols-0177.md#sym-176574)

<a id="sym-177181"></a>

## FObjectMixerUtils::GetSelfOrOuterAsActor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 33 · prototype

```
AActor * FObjectMixerUtils::GetSelfOrOuterAsActor(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176575)

<a id="sym-177182"></a>

## FObjectMixerUtils::IsObjectRefInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 35 · prototype

```
bool FObjectMixerUtils::IsObjectRefInCollection(const FName & CollectionName,const UObject * Object,const TSharedPtr<FObjectMixerEditorList> ListModel)
```

[Разбор связанной реализации](symbols-0177.md#sym-176576)

<a id="sym-177183"></a>

## FObjectMixerUtils::IsObjectRefInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 36 · prototype

```
bool FObjectMixerUtils::IsObjectRefInCollection(const FName & CollectionName,TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176577)

<a id="sym-177184"></a>

## FObjectMixerUtils::SetChildRowsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/ObjectMixerUtils.h, строка 38 · prototype

```
void FObjectMixerUtils::SetChildRowsSelected(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem,const bool bNewSelected,const bool bRecursive)
```

[Разбор связанной реализации](symbols-0177.md#sym-176578)

<a id="sym-177185"></a>

## FObjectMixerEditorListRowActor::FObjectMixerEditorListRowActor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowActor.h, строка 15 · function

```
FObjectMixerEditorListRowActor::FObjectMixerEditorListRowActor(AActor * InObject,SSceneOutliner * InSceneOutliner,const FText & InDisplayNameOverride=FText::GetEmpty (),AActor * InOverrideParent=nullptr)
```

AST · строки 15–26

```
20 Инициализирует — : FActorTreeItem(InObject) , OriginalObjectSoftPtr(InObject) , OverrideParent(InOverrideParent)
24 Записывает в TreeType значение Type
25 Записывает в RowData значение FObjectMixerEditorListRowData(InSceneOutliner, InDisplayNameOverride)
```

<a id="sym-177186"></a>

## FObjectMixerEditorListRowActor::OnVisibilityChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowActor.h, строка 38 · prototype

```
UE_API void FObjectMixerEditorListRowActor::OnVisibilityChanged(const bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0177.md#sym-176579)

<a id="sym-177187"></a>

## FObjectMixerEditorListRowActor::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowActor.h, строка 39 · prototype

```
UE_API FSceneOutlinerTreeItemID FObjectMixerEditorListRowActor::GetID() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176580)

<a id="sym-177188"></a>

## FObjectMixerEditorListRowComponent::FObjectMixerEditorListRowComponent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowComponent.h, строка 14 · function

```
FObjectMixerEditorListRowComponent::FObjectMixerEditorListRowComponent(UActorComponent * InObject,SSceneOutliner * InSceneOutliner,const FText & InDisplayNameOverride=FText::GetEmpty ())
```

AST · строки 14–22

```
17 Инициализирует — : FComponentTreeItem(InObject) , OriginalObjectSoftPtr(InObject)
20 Записывает в TreeType значение Type
21 Записывает в RowData значение FObjectMixerEditorListRowData(InSceneOutliner, InDisplayNameOverride)
```

<a id="sym-177189"></a>

## FObjectMixerEditorListRowContainer::FObjectMixerEditorListRowContainer

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 13 · prototype

```
FObjectMixerEditorListRowContainer::FObjectMixerEditorListRowContainer(UObject * InPropertyOwner,FName InPropertyName,SSceneOutliner * InSceneOutliner)
```

[Разбор связанной реализации](symbols-0177.md#sym-176581)

<a id="sym-177190"></a>

## FObjectMixerEditorListRowContainer::GetDisplayString

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 17 · prototype

```
UE_API FString FObjectMixerEditorListRowContainer::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176582)

<a id="sym-177191"></a>

## FObjectMixerEditorListRowContainer::CanInteract

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 18 · function

```
bool FObjectMixerEditorListRowContainer::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-177192"></a>

## FObjectMixerEditorListRowContainer::IsValid

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 19 · function

```
bool FObjectMixerEditorListRowContainer::IsValid() const
```

AST · строки 19–19

```
19 Возвращает !PropertyOwner.IsNull() && Property != nullptr
```

<a id="sym-177193"></a>

## FObjectMixerEditorListRowContainer::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 20 · function

```
FSceneOutlinerTreeItemID FObjectMixerEditorListRowContainer::GetID() const
```

AST · строки 20–20

```
20 Возвращает IsValid() ? UniqueId : FSceneOutlinerTreeItemID()
```

<a id="sym-177194"></a>

## FObjectMixerEditorListRowContainer::GenerateLabelWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 21 · prototype

```
TSharedRef<SWidget> FObjectMixerEditorListRowContainer::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0177.md#sym-176589)

<a id="sym-177195"></a>

## FObjectMixerEditorListRowContainer::GetPropertyOwner

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 25 · function

```
UObject * FObjectMixerEditorListRowContainer::GetPropertyOwner() const
```

Возвращает результат PropertyOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает PropertyOwner.Get()
```

<a id="sym-177196"></a>

## FObjectMixerEditorListRowContainer::GetContainerProperty

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowContainer.h, строка 28 · function

```
const FProperty * FObjectMixerEditorListRowContainer::GetContainerProperty() const
```

AST · строки 28–28

```
28 Возвращает Property
```

<a id="sym-177197"></a>

## FObjectMixerEditorListRowFolder::FObjectMixerEditorListRowFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowFolder.h, строка 16 · function

```
FObjectMixerEditorListRowFolder::FObjectMixerEditorListRowFolder(const FFolder InFolder,SSceneOutliner * InSceneOutliner,UWorld * World,const FText & InDisplayNameOverride=FText::GetEmpty ())
```

AST · строки 16–23

```
19 Инициализирует — : FActorFolderTreeItem(InFolder, World)
21 Записывает в TreeType значение Type
22 Записывает в RowData значение FObjectMixerEditorListRowData(InSceneOutliner, InDisplayNameOverride)
```

<a id="sym-177198"></a>

## FObjectMixerEditorListRowFolder::OnVisibilityChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowFolder.h, строка 29 · prototype

```
UE_API void FObjectMixerEditorListRowFolder::OnVisibilityChanged(const bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0177.md#sym-176590)

<a id="sym-177199"></a>

## FObjectMixerEditorListRowUObject::FObjectMixerEditorListRowUObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowUObject.h, строка 16 · function

```
FObjectMixerEditorListRowUObject::FObjectMixerEditorListRowUObject(UObject * InObject,SSceneOutliner * InSceneOutliner,const FText & InDisplayNameOverride=FText::GetEmpty ())
```

AST · строки 16–25

```
19 Инициализирует — : ISceneOutlinerTreeItem(Type) , ObjectSoftPtr(InObject) , ID(InObject)
23 Записывает в TreeType значение Type
24 Записывает в RowData значение FObjectMixerEditorListRowData(InSceneOutliner, InDisplayNameOverride)
```

<a id="sym-177200"></a>

## FObjectMixerEditorListRowUObject::GetDisplayString

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowUObject.h, строка 43 · prototype

```
UE_API FString FObjectMixerEditorListRowUObject::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176591)

<a id="sym-177201"></a>

## FObjectMixerEditorListRowUObject::CanInteract

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowUObject.h, строка 44 · function

```
bool FObjectMixerEditorListRowUObject::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-177202"></a>

## FObjectMixerEditorListRowUObject::IsValid

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowUObject.h, строка 45 · function

```
bool FObjectMixerEditorListRowUObject::IsValid() const
```

AST · строки 45–45

```
45 Возвращает !ObjectSoftPtr.IsNull()
```

<a id="sym-177203"></a>

## FObjectMixerEditorListRowUObject::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowUObject.h, строка 46 · function

```
FSceneOutlinerTreeItemID FObjectMixerEditorListRowUObject::GetID() const
```

AST · строки 46–46

```
46 Возвращает ID
```

<a id="sym-177204"></a>

## FObjectMixerEditorListRowUObject::GenerateLabelWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/RowTypes/ObjectMixerEditorListRowUObject.h, строка 47 · prototype

```
TSharedRef<SWidget> FObjectMixerEditorListRowUObject::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0177.md#sym-176599)

<a id="sym-177205"></a>

## SObjectMixerEditorList::DECLARE_EVENT

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 76 · prototype

```
SObjectMixerEditorList::DECLARE_EVENT(SObjectMixerEditorList,FSelectionSynchronizedEvent)
```

Явное объявление · строки 76–76

```
Объявляет событие. Аргументы объявления — (SObjectMixerEditorList,FSelectionSynchronizedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-177206"></a>

## SObjectMixerEditorList::Construct

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 83 · prototype

```
UE_API void SObjectMixerEditorList::Construct(const FArguments & InArgs,TSharedRef<FObjectMixerEditorList> ListModel)
```

[Разбор связанной реализации](symbols-0177.md#sym-176601)

<a id="sym-177207"></a>

## SObjectMixerEditorList::~SObjectMixerEditorList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 85 · prototype

```
UE_API SObjectMixerEditorList::~SObjectMixerEditorList()
```

[Разбор связанной реализации](symbols-0177.md#sym-176603)

<a id="sym-177208"></a>

## SObjectMixerEditorList::OnKeyDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 87 · prototype

```
UE_API FReply SObjectMixerEditorList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176604)

<a id="sym-177209"></a>

## SObjectMixerEditorList::GetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 92 · prototype

```
UE_API EObjectMixerTreeViewMode SObjectMixerEditorList::GetTreeViewMode()
```

[Разбор связанной реализации](symbols-0177.md#sym-176608)

Комментарий исходника

```
Determines the style of the tree (flat list or hierarchy)
```

<a id="sym-177210"></a>

## SObjectMixerEditorList::SetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 96 · prototype

```
UE_API void SObjectMixerEditorList::SetTreeViewMode(EObjectMixerTreeViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0177.md#sym-176609)

Комментарий исходника

```
Determine the style of the tree (flat list or hierarchy)
```

<a id="sym-177211"></a>

## SObjectMixerEditorList::GetSelectedCollections

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 98 · prototype

```
UE_API const TSet<FName> & SObjectMixerEditorList::GetSelectedCollections()
```

[Разбор связанной реализации](symbols-0177.md#sym-176610)

<a id="sym-177212"></a>

## SObjectMixerEditorList::IsCollectionSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 99 · prototype

```
UE_API bool SObjectMixerEditorList::IsCollectionSelected(const FName & CollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176611)

<a id="sym-177213"></a>

## SObjectMixerEditorList::RebuildCollectionSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 101 · prototype

```
UE_API void SObjectMixerEditorList::RebuildCollectionSelector()
```

[Разбор связанной реализации](symbols-0177.md#sym-176612)

<a id="sym-177214"></a>

## SObjectMixerEditorList::RequestRemoveCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 103 · prototype

```
UE_API bool SObjectMixerEditorList::RequestRemoveCollection(const FName & CollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176614)

<a id="sym-177215"></a>

## SObjectMixerEditorList::RequestDuplicateCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 104 · prototype

```
UE_API bool SObjectMixerEditorList::RequestDuplicateCollection(const FName & CollectionToDuplicateName,FName & DesiredDuplicateName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176615)

<a id="sym-177216"></a>

## SObjectMixerEditorList::RequestRenameCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 105 · prototype

```
UE_API bool SObjectMixerEditorList::RequestRenameCollection(const FName & CollectionNameToRename,const FName & NewCollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176616)

<a id="sym-177217"></a>

## SObjectMixerEditorList::DoesCollectionExist

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 106 · prototype

```
UE_API bool SObjectMixerEditorList::DoesCollectionExist(const FName & CollectionName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176617)

<a id="sym-177218"></a>

## SObjectMixerEditorList::OnCollectionCheckedStateChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 108 · prototype

```
UE_API void SObjectMixerEditorList::OnCollectionCheckedStateChanged(bool bShouldBeChecked,FName CollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176618)

<a id="sym-177219"></a>

## SObjectMixerEditorList::GetCollectionCheckedState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 109 · prototype

```
UE_API ECheckBoxState SObjectMixerEditorList::GetCollectionCheckedState(FName CollectionName) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176619)

<a id="sym-177220"></a>

## SObjectMixerEditorList::GetCastedMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 111 · prototype

```
UE_API FObjectMixerOutlinerMode * SObjectMixerEditorList::GetCastedMode() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176620)

<a id="sym-177221"></a>

## SObjectMixerEditorList::GetWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 112 · prototype

```
UE_API UWorld * SObjectMixerEditorList::GetWorld() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176621)

<a id="sym-177222"></a>

## SObjectMixerEditorList::GetListModelPtr

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 114 · function

```
TWeakPtr<FObjectMixerEditorList> SObjectMixerEditorList::GetListModelPtr() const
```

AST · строки 114–117

```
116 Возвращает ListModelPtr
```

<a id="sym-177223"></a>

## SObjectMixerEditorList::RefreshList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 123 · prototype

```
UE_API void SObjectMixerEditorList::RefreshList()
```

[Разбор связанной реализации](symbols-0177.md#sym-176623)

Комментарий исходника

```
Refresh filters and sorting.
Useful for when the list state has gone stale but the variable count has not changed.
```

<a id="sym-177224"></a>

## SObjectMixerEditorList::RequestRebuildList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 128 · prototype

```
UE_API void SObjectMixerEditorList::RequestRebuildList(const FString & InItemToScrollTo="")
```

[Разбор связанной реализации](symbols-0177.md#sym-176624)

Комментарий исходника

```
Regenerate the list items and refresh the list. Call when adding or removing items.
```

<a id="sym-177225"></a>

## SObjectMixerEditorList::OnRenameCommand

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 131 · prototype

```
UE_API void SObjectMixerEditorList::OnRenameCommand()
```

[Разбор связанной реализации](symbols-0177.md#sym-176626)

Комментарий исходника

```
Called when the Rename command is executed from the UI or hotkey.
```

<a id="sym-177226"></a>

## SObjectMixerEditorList::AddToPendingPropertyPropagations

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 133 · prototype

```
UE_API void SObjectMixerEditorList::AddToPendingPropertyPropagations(const FObjectMixerEditorListRowData::FPropertyPropagationInfo & InPropagationInfo)
```

[Разбор связанной реализации](symbols-0177.md#sym-176627)

<a id="sym-177227"></a>

## SObjectMixerEditorList::GetSelectedTreeViewItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 135 · prototype

```
UE_API TArray<TSharedPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetSelectedTreeViewItems() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176628)

<a id="sym-177228"></a>

## SObjectMixerEditorList::GetSelectedTreeViewItemCount

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 136 · prototype

```
UE_API int32 SObjectMixerEditorList::GetSelectedTreeViewItemCount() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176629)

<a id="sym-177229"></a>

## SObjectMixerEditorList::SetTreeViewItemSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 138 · prototype

```
UE_API void SObjectMixerEditorList::SetTreeViewItemSelected(TSharedRef<ISceneOutlinerTreeItem> Item,const bool bNewSelected)
```

[Разбор связанной реализации](symbols-0177.md#sym-176630)

<a id="sym-177230"></a>

## SObjectMixerEditorList::IsTreeViewItemSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 140 · prototype

```
UE_API bool SObjectMixerEditorList::IsTreeViewItemSelected(TSharedPtr<ISceneOutlinerTreeItem> Item)
```

[Разбор связанной реализации](symbols-0177.md#sym-176631)

<a id="sym-177231"></a>

## SObjectMixerEditorList::GetTreeRootItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 142 · prototype

```
UE_API TSet<TSharedPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetTreeRootItems() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176634)

<a id="sym-177232"></a>

## SObjectMixerEditorList::GetWeakTreeRootItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 143 · prototype

```
UE_API TSet<TWeakPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetWeakTreeRootItems() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176635)

<a id="sym-177233"></a>

## SObjectMixerEditorList::GetSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 145 · prototype

```
UE_API TSet<TSharedPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetSoloRows() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176632)

<a id="sym-177234"></a>

## SObjectMixerEditorList::ClearSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 146 · prototype

```
UE_API void SObjectMixerEditorList::ClearSoloRows()
```

[Разбор связанной реализации](symbols-0177.md#sym-176636)

<a id="sym-177235"></a>

## SObjectMixerEditorList::IsListInSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 149 · prototype

```
UE_API bool SObjectMixerEditorList::IsListInSoloState() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176638)

Комментарий исходника

```
Returns true if at least one row is set to Solo.
```

<a id="sym-177236"></a>

## SObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 155 · prototype

```
UE_API void SObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow()
```

[Разбор связанной реализации](symbols-0177.md#sym-176640)

Комментарий исходника

```
Determines whether rows' objects should be temporarily hidden in editor based on each row's visibility rules,
then sets each object's visibility in editor.
```

<a id="sym-177237"></a>

## SObjectMixerEditorList::IsTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 157 · prototype

```
UE_API bool SObjectMixerEditorList::IsTreeViewItemExpanded(const TSharedPtr<ISceneOutlinerTreeItem> & Row) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176642)

<a id="sym-177238"></a>

## SObjectMixerEditorList::SetTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 158 · prototype

```
UE_API void SObjectMixerEditorList::SetTreeViewItemExpanded(const TSharedPtr<ISceneOutlinerTreeItem> & RowToExpand,const bool bNewExpansion) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176643)

<a id="sym-177239"></a>

## SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 160 · prototype

```
UE_API void SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows()
```

[Разбор связанной реализации](symbols-0177.md#sym-176681)

<a id="sym-177240"></a>

## SObjectMixerEditorList::GetColumnInfoByPropertyName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 164 · prototype

```
UE_API FObjectMixerSceneOutlinerColumnInfo * SObjectMixerEditorList::GetColumnInfoByPropertyName(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176644)

<a id="sym-177241"></a>

## SObjectMixerEditorList::RestoreDefaultPropertyColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 165 · prototype

```
UE_API void SObjectMixerEditorList::RestoreDefaultPropertyColumns()
```

[Разбор связанной реализации](symbols-0177.md#sym-176646)

<a id="sym-177242"></a>

## SObjectMixerEditorList::GenerateHeaderRowContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 166 · prototype

```
UE_API TSharedRef<SWidget> SObjectMixerEditorList::GenerateHeaderRowContextMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176651)

<a id="sym-177243"></a>

## SObjectMixerEditorList::GetOnSelectionSynchronized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 169 · function

```
FSelectionSynchronizedEvent & SObjectMixerEditorList::GetOnSelectionSynchronized()
```

Границы Ctags · строки 169–169

```
169 Возвращает OnSelectionSynchronizedEvent
```

<a id="sym-177244"></a>

## SObjectMixerEditorList::CustomAddToToolbar

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 172 · prototype

```
UE_API void SObjectMixerEditorList::CustomAddToToolbar(TSharedPtr<class SHorizontalBox> Toolbar)
```

[Разбор связанной реализации](symbols-0177.md#sym-176647)

Комментарий исходника

```
Begin SSceneOutliner Interface
```

<a id="sym-177245"></a>

## SObjectMixerEditorList::CanCreateFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 195 · prototype

```
UE_API bool SObjectMixerEditorList::CanCreateFolder() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176605)

<a id="sym-177246"></a>

## SObjectMixerEditorList::OnGenerateAddObjectButtonMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 196 · prototype

```
UE_API TSharedRef<SWidget> SObjectMixerEditorList::OnGenerateAddObjectButtonMenu() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176606)

<a id="sym-177247"></a>

## SObjectMixerEditorList::SetSingleCollectionSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 199 · prototype

```
UE_API void SObjectMixerEditorList::SetSingleCollectionSelection(const FName & CollectionToEnableName=UObjectMixerEditorSerializedData::AllCollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176607)

Комментарий исходника

```
Disable all collection filters except CollectionToEnableName
```

<a id="sym-177248"></a>

## SObjectMixerEditorList::Tick

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 201 · prototype

```
UE_API void SObjectMixerEditorList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0177.md#sym-176650)

<a id="sym-177249"></a>

## SObjectMixerEditorList::OnActorSpawnedOrDestroyed

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 203 · function

```
void SObjectMixerEditorList::OnActorSpawnedOrDestroyed(AActor * Object)
```

Передаёт управление RequestRebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает RequestRebuildList()
```

<a id="sym-177250"></a>

## SObjectMixerEditorList::RebuildList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 211 · prototype

```
UE_API void SObjectMixerEditorList::RebuildList()
```

[Разбор связанной реализации](symbols-0177.md#sym-176622)

Комментарий исходника

```
Regenerate the list items and refresh the list. Call when adding or removing items.
```

<a id="sym-177251"></a>

## SObjectMixerEditorList::InsertCollectionSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 213 · prototype

```
UE_API void SObjectMixerEditorList::InsertCollectionSelector()
```

[Разбор связанной реализации](symbols-0177.md#sym-176625)

<a id="sym-177252"></a>

## SObjectMixerEditorList::AddUniquePropertyColumnInfo

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 220 · prototype

```
UE_API bool SObjectMixerEditorList::AddUniquePropertyColumnInfo(FProperty * Property,const bool bForceIncludeProperty=false,const TSet<FName> & PropertySkipList={} )
```

[Разбор связанной реализации](symbols-0177.md#sym-176656)

Комментарий исходника

```
Only adds properties that pass a series of tests, including having only one unique entry in the column list array.
@param bForceIncludeProperty If true, only Skiplist and Uniqueness tests will be checked, bypassing class, blueprint editability and other requirements.
@param PropertySkipList These property names will be skipped when they are encountered in the iteration.
```

<a id="sym-177253"></a>

## SObjectMixerEditorList::GetLevelColumnName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 226 · prototype

```
UE_API FText SObjectMixerEditorList::GetLevelColumnName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176658)

<a id="sym-177254"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 227 · prototype

```
UE_API void SObjectMixerEditorList::CreateActorTextInfoColumns(FSceneOutlinerInitializationOptions & OutInitOptions)
```

[Разбор связанной реализации](symbols-0177.md#sym-176659)

<a id="sym-177255"></a>

## SObjectMixerEditorList::SetupColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 228 · prototype

```
UE_API void SObjectMixerEditorList::SetupColumns(FSceneOutlinerInitializationOptions & OutInitOptions)
```

[Разбор связанной реализации](symbols-0177.md#sym-176672)

<a id="sym-177256"></a>

## SObjectMixerEditorList::SortColumnsForHeaderContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/SObjectMixerEditorList.h, строка 229 · prototype

```
UE_API void SObjectMixerEditorList::SortColumnsForHeaderContextMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176677)

<a id="sym-177257"></a>

## UObjectMixerEditorListMenuContext::RegisterFoldersOnlyContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 30 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::RegisterFoldersOnlyContextMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176686)

<a id="sym-177258"></a>

## UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 31 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension(const FName & MenuName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176689)

<a id="sym-177259"></a>

## UObjectMixerEditorListMenuContext::DoesSelectionHaveType

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 37 · prototype

```
UE_API bool UObjectMixerEditorListMenuContext::DoesSelectionHaveType(const FObjectMixerEditorListMenuContextData & InData,UClass * Type)
```

[Разбор связанной реализации](symbols-0177.md#sym-176684)

<a id="sym-177260"></a>

## UObjectMixerEditorListMenuContext::AddCollectionWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 38 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::AddCollectionWidget(const FName & Key,const FObjectMixerEditorListMenuContextData & ContextData,UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0177.md#sym-176691)

<a id="sym-177261"></a>

## UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 39 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu(UToolMenu * Menu,FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176693)

<a id="sym-177262"></a>

## UObjectMixerEditorListMenuContext::AddCollectionsMenuItem

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 40 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::AddCollectionsMenuItem(UToolMenu * InMenu,const FObjectMixerEditorListMenuContextData & ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176688)

<a id="sym-177263"></a>

## UObjectMixerEditorListMenuContext::OnTextCommitted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 41 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType,const FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176696)

<a id="sym-177264"></a>

## UObjectMixerEditorListMenuContext::OnCollectionMenuEntryCheckStateChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 43 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::OnCollectionMenuEntryCheckStateChanged(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176697)

<a id="sym-177265"></a>

## UObjectMixerEditorListMenuContext::AddObjectsToCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 44 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::AddObjectsToCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176698)

<a id="sym-177266"></a>

## UObjectMixerEditorListMenuContext::RemoveObjectsFromCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 45 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::RemoveObjectsFromCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176699)

<a id="sym-177267"></a>

## UObjectMixerEditorListMenuContext::AreAllObjectsInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 46 · prototype

```
UE_API bool UObjectMixerEditorListMenuContext::AreAllObjectsInCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176700)

<a id="sym-177268"></a>

## UObjectMixerEditorListMenuContext::GetCheckStateForCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 47 · prototype

```
UE_API ECheckBoxState UObjectMixerEditorListMenuContext::GetCheckStateForCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176701)

<a id="sym-177269"></a>

## UObjectMixerEditorListMenuContext::MakeCustomEditMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 49 · prototype

```
UE_API FToolMenuEntry UObjectMixerEditorListMenuContext::MakeCustomEditMenu(const FObjectMixerEditorListMenuContextData & ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176702)

<a id="sym-177270"></a>

## UObjectMixerEditorListMenuContext::ReplaceEditSubMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorListMenuContext.h, строка 50 · prototype

```
UE_API void UObjectMixerEditorListMenuContext::ReplaceEditSubMenu(const FObjectMixerEditorListMenuContextData & ContextData)
```

[Разбор связанной реализации](symbols-0177.md#sym-176704)

<a id="sym-177271"></a>

## UObjectMixerEditorUWidget::GetPaletteCategory

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorUWidget.h, строка 38 · prototype

```
UE_API const FText UObjectMixerEditorUWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0177.md#sym-176705)

<a id="sym-177272"></a>

## UObjectMixerEditorUWidget::RebuildWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/ObjectMixerEditorUWidget.h, строка 42 · prototype

```
UE_API TSharedRef<SWidget> UObjectMixerEditorUWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0177.md#sym-176706)

Комментарий исходника

```
UWidget
```

<a id="sym-177273"></a>

## SCollectionSelectionButton::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 20 · function

```
SCollectionSelectionButton::SLATE_BEGIN_ARGS(SCollectionSelectionButton)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-177274"></a>

## SCollectionSelectionButton::SLATE_END_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 23 · prototype

```
SCollectionSelectionButton::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-177275"></a>

## SCollectionSelectionButton::GetContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 30 · prototype

```
TSharedRef<SWidget> SCollectionSelectionButton::GetContextMenu() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176710)

<a id="sym-177276"></a>

## SCollectionSelectionButton::OnEditableTextCommitted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 32 · prototype

```
void SCollectionSelectionButton::OnEditableTextCommitted(const FText & Text,ETextCommit::Type Type)
```

[Разбор связанной реализации](symbols-0177.md#sym-176714)

<a id="sym-177277"></a>

## SCollectionSelectionButton::OnMouseButtonDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 34 · prototype

```
FReply SCollectionSelectionButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176715)

<a id="sym-177278"></a>

## SCollectionSelectionButton::OnMouseButtonUp

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 36 · prototype

```
FReply SCollectionSelectionButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176716)

<a id="sym-177279"></a>

## SCollectionSelectionButton::OnDragDetected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 38 · prototype

```
FReply SCollectionSelectionButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176717)

<a id="sym-177280"></a>

## SCollectionSelectionButton::OnDragEnter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 40 · prototype

```
void SCollectionSelectionButton::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176718)

<a id="sym-177281"></a>

## SCollectionSelectionButton::OnDragLeave

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 42 · prototype

```
void SCollectionSelectionButton::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176719)

<a id="sym-177282"></a>

## SCollectionSelectionButton::OnDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 44 · prototype

```
FReply SCollectionSelectionButton::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176720)

<a id="sym-177283"></a>

## SCollectionSelectionButton::GetBorderBrush

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 46 · prototype

```
const FSlateBrush * SCollectionSelectionButton::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176721)

<a id="sym-177284"></a>

## SCollectionSelectionButton::GetBorderForeground

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 47 · prototype

```
FSlateColor SCollectionSelectionButton::GetBorderForeground() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176722)

<a id="sym-177285"></a>

## SCollectionSelectionButton::GetIsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SCollectionSelectionButton.h, строка 50 · prototype

```
bool SCollectionSelectionButton::GetIsSelected() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176723)

Комментарий исходника

```
Whether the associated collection is selected
```

<a id="sym-177286"></a>

## SHyperlinkWithTextHighlight::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SHyperlinkWithTextHighlight.h, строка 30 · function

```
SHyperlinkWithTextHighlight::SLATE_BEGIN_ARGS(SHyperlinkWithTextHighlight)
```

AST · строки 30–39

```
31 Инициализирует — : _Text() , _Style(&FAppStyle::Get().GetWidgetStyle< FHyperlinkStyle >("Hyperlink")) , _UnderlineStyle(nullptr) , _Padding() , _OnNavigate() , _TextShapingMethod() , _TextFlowDirection() , _HighlightText()
39 Пустое тело функции.
```

<a id="sym-177287"></a>

## SHyperlinkWithTextHighlight::SLATE_ATTRIBUTE

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SHyperlinkWithTextHighlight.h, строка 41 · function

```
SHyperlinkWithTextHighlight::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 41–92

```
66 Записывает в this->OnNavigate значение InArgs._OnNavigate
68 Вызывает check (InArgs._Style)
69 Объявляет — const FButtonStyle* UnderlineStyle = InArgs._UnderlineStyle != nullptr ? InArgs._UnderlineStyle : &InArgs._Style->UnderlineStyle;
70 Объявляет — TAttribute<FMargin> Padding = InArgs._Padding.IsSet() ? InArgs._Padding : InArgs._Style->Padding;
72 Записывает в EditableTextBlockStyle значение FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle")
73 Записывает в EditableTextBlockStyle.TextStyle значение InArgs._Style->TextStyle
75 Вызывает SButton::Construct( SButton::FArguments() .ContentPadding(Padding) .ButtonStyle(UnderlineStyle) .OnClicked(this, &SHyperlinkWithTextHighlight::Hyperlink_OnClicked) .ForegroundColor(FSlateColor::UseForeground()) .TextShapingMethod(InArgs._TextShapingMethod) .TextFlowDirection(InArgs._TextFlowDirection) [ SAssignNew(EditableTextBlock, SInlineEditableTextBlock) .Style(&EditableTextBlockStyle) .Text(InArgs._Text) .HighlightText(InArgs._HighlightText) .OnTextCommitted(InArgs._OnTextCommitted) .IsSelected(InArgs._IsSelected) ] )
```

<a id="sym-177288"></a>

## SHyperlinkWithTextHighlight::OnCursorQuery

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SHyperlinkWithTextHighlight.h, строка 98 · function

```
FCursorReply SHyperlinkWithTextHighlight::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::Hand . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FCursorReply::Cursor( EMouseCursor::Hand )
```

<a id="sym-177289"></a>

## SHyperlinkWithTextHighlight::CreateAccessibleWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SHyperlinkWithTextHighlight.h, строка 103 · function

```
TSharedRef<FSlateAccessibleWidget> SHyperlinkWithTextHighlight::CreateAccessibleWidget()
```

AST · строки 103–106

```
105 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleHyperlink(SharedThis(this)))
```

<a id="sym-177290"></a>

## SHyperlinkWithTextHighlight::Hyperlink_OnClicked

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SHyperlinkWithTextHighlight.h, строка 114 · function

```
FReply SHyperlinkWithTextHighlight::Hyperlink_OnClicked()
```

AST · строки 114–119

```
116 Вызывает OnNavigate.ExecuteIfBound()
118 Возвращает FReply::Handled()
```

<a id="sym-177291"></a>

## SInlinePropertyCellWidget::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 17 · function

```
SInlinePropertyCellWidget::SLATE_BEGIN_ARGS(SInlinePropertyCellWidget)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-177292"></a>

## SInlinePropertyCellWidget::SLATE_EVENT

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 20 · prototype

```
SInlinePropertyCellWidget::SLATE_EVENT(TDelegate<void (const FPropertyChangedEvent &)>,OnPropertyValueChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-177293"></a>

## SInlinePropertyCellWidget::OnMouseButtonUp

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 26 · prototype

```
FReply SInlinePropertyCellWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176727)

<a id="sym-177294"></a>

## SInlinePropertyCellWidget::MakePropertyContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 28 · prototype

```
FReply SInlinePropertyCellWidget::MakePropertyContextMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176728)

<a id="sym-177295"></a>

## SInlinePropertyCellWidget::CopyPropertyValue

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 32 · prototype

```
void SInlinePropertyCellWidget::CopyPropertyValue() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176729)

<a id="sym-177296"></a>

## SInlinePropertyCellWidget::PastePropertyValue

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 34 · prototype

```
void SInlinePropertyCellWidget::PastePropertyValue() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176730)

<a id="sym-177297"></a>

## SInlinePropertyCellWidget::CanPaste

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 36 · prototype

```
bool SInlinePropertyCellWidget::CanPaste() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176731)

<a id="sym-177298"></a>

## SInlinePropertyCellWidget::CopyPropertyName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/Widgets/SInlinePropertyCellWidget.h, строка 38 · prototype

```
void SInlinePropertyCellWidget::CopyPropertyName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176732)

<a id="sym-177299"></a>

## FDefaultPluginWizardDefinition::FDefaultPluginWizardDefinition

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 13 · function

```
FDefaultPluginWizardDefinition::FDefaultPluginWizardDefinition(bool bContentOnlyProject)
```

AST · строки 13–19

```
14 Инициализирует — : bIsContentOnlyProject(bContentOnlyProject)
16 Записывает в PluginBaseDir значение IPluginManager::Get().FindPlugin(TEXT("PluginBrowser"))->GetBaseDir()
18 Вызывает PopulateTemplatesSource()
```

<a id="sym-177300"></a>

## FDefaultPluginWizardDefinition::PopulateTemplatesSource

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 21 · function

```
void FDefaultPluginWizardDefinition::PopulateTemplatesSource()
```

AST · строки 21–46

```
23 Записывает в TemplateDefinitions значение FPluginBrowserModule::Get().GetDefaultPluginTemplates()
26 Вызывает TemplateDefinitions.Append(FPluginBrowserModule::Get().GetAddedPluginTemplates())
29 Объявляет — const bool bAllowEnginePlugins = !FApp::IsEngineInstalled();
30 Перебор — for (const TSharedRef<FPluginTemplateDescription>& Template : TemplateDefinitions)
32   Записывает в Template->bCanBePlacedInEngine значение Template->bCanBePlacedInEngine && bAllowEnginePlugins
35 Вызывает TemplateDefinitions.Sort([](const TSharedRef<FPluginTemplateDescription>& A, const TSharedRef<FPluginTemplateDescription>& B) { if (A->SortPriority != B->SortPriority) { return A->SortPriority > B->SortPriority; } else { return A->Name.CompareTo(B->Name) <= 0; } })
```

<a id="sym-177301"></a>

## FDefaultPluginWizardDefinition::PopulateTemplatesSource::__anone479fcb90102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 36 · function

```
FDefaultPluginWizardDefinition::PopulateTemplatesSource::__anone479fcb90102(const TSharedRef<FPluginTemplateDescription>& A, const TSharedRef<FPluginTemplateDescription>& B)
```

Лямбда AST · строки 36–45

```
35 Захват лямбды — []
37 Если (A->SortPriority != B->SortPriority)
39   Возвращает A->SortPriority > B->SortPriority
41 Иначе
43   Возвращает A->Name.CompareTo(B->Name) <= 0
```

<a id="sym-177302"></a>

## FDefaultPluginWizardDefinition::GetTemplatesSource

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 48 · function

```
const TArray<TSharedRef<FPluginTemplateDescription>> & FDefaultPluginWizardDefinition::GetTemplatesSource() const
```

Границы Ctags · строки 48–51

```
50 Возвращает TemplateDefinitions
```

<a id="sym-177303"></a>

## FDefaultPluginWizardDefinition::OnTemplateSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 54 · function

```
void FDefaultPluginWizardDefinition::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InSelectedItem,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание CurrentTemplateDefinition из InSelectedItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в CurrentTemplateDefinition значение InSelectedItem
```

<a id="sym-177304"></a>

## FDefaultPluginWizardDefinition::GetSelectedTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 59 · function

```
TSharedPtr<FPluginTemplateDescription> FDefaultPluginWizardDefinition::GetSelectedTemplate() const
```

AST · строки 59–62

```
61 Возвращает CurrentTemplateDefinition
```

<a id="sym-177305"></a>

## FDefaultPluginWizardDefinition::HasValidTemplateSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 64 · function

```
bool FDefaultPluginWizardDefinition::HasValidTemplateSelection() const
```

Возвращает результат CurrentTemplateDefinition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает CurrentTemplateDefinition.IsValid()
```

<a id="sym-177306"></a>

## FDefaultPluginWizardDefinition::ClearTemplateSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 69 · function

```
void FDefaultPluginWizardDefinition::ClearTemplateSelection()
```

Передаёт управление CurrentTemplateDefinition.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает CurrentTemplateDefinition.Reset()
```

<a id="sym-177307"></a>

## FDefaultPluginWizardDefinition::HasModules

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 74 · function

```
bool FDefaultPluginWizardDefinition::HasModules() const
```

AST · строки 74–79

```
76 Объявляет — FString SourceFolderPath = GetPluginFolderPath() / TEXT("Source");
78 Возвращает FPaths::DirectoryExists(SourceFolderPath)
```

<a id="sym-177308"></a>

## FDefaultPluginWizardDefinition::IsMod

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 81 · function

```
bool FDefaultPluginWizardDefinition::IsMod() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-177309"></a>

## FDefaultPluginWizardDefinition::GetInstructions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 86 · function

```
FText FDefaultPluginWizardDefinition::GetInstructions() const
```

Возвращает результат LOCTEXT с аргументами "ChoosePluginTemplate", "Choose a template and then specify a name to create a new plugin.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает LOCTEXT("ChoosePluginTemplate", "Choose a template and then specify a name to create a new plugin.")
```

<a id="sym-177310"></a>

## FDefaultPluginWizardDefinition::GetPluginIconPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 91 · function

```
bool FDefaultPluginWizardDefinition::GetPluginIconPath(FString & OutIconPath) const
```

AST · строки 91–94

```
93 Возвращает GetTemplateIconPath(CurrentTemplateDefinition.ToSharedRef(), OutIconPath)
```

<a id="sym-177311"></a>

## FDefaultPluginWizardDefinition::GetPluginModuleDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 96 · function

```
EHostType::Type FDefaultPluginWizardDefinition::GetPluginModuleDescriptor() const
```

AST · строки 96–106

```
98 Объявляет — EHostType::Type ModuleDescriptorType = EHostType::Runtime;
100 Если (CurrentTemplateDefinition.IsValid())
102   Записывает в ModuleDescriptorType значение CurrentTemplateDefinition->ModuleDescriptorType
105 Возвращает ModuleDescriptorType
```

<a id="sym-177312"></a>

## FDefaultPluginWizardDefinition::GetPluginLoadingPhase

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 108 · function

```
ELoadingPhase::Type FDefaultPluginWizardDefinition::GetPluginLoadingPhase() const
```

AST · строки 108–118

```
110 Объявляет — ELoadingPhase::Type Phase = ELoadingPhase::Default;
112 Если (CurrentTemplateDefinition.IsValid())
114   Записывает в Phase значение CurrentTemplateDefinition->LoadingPhase
117 Возвращает Phase
```

<a id="sym-177313"></a>

## FDefaultPluginWizardDefinition::GetTemplateIconPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 120 · function

```
bool FDefaultPluginWizardDefinition::GetTemplateIconPath(TSharedRef<FPluginTemplateDescription> Template,FString & OutIconPath) const
```

AST · строки 120–134

```
122 Объявляет — bool bRequiresDefaultIcon = false;
124 Объявляет — FString TemplateFolderName = GetFolderForTemplate(Template);
126 Записывает в OutIconPath значение TemplateFolderName / TEXT("Resources/Icon128.png")
127 Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*OutIconPath))
129   Записывает в OutIconPath значение PluginBaseDir / TEXT("Resources/DefaultIcon128.png")
130   Записывает в bRequiresDefaultIcon значение true
133 Возвращает bRequiresDefaultIcon
```

<a id="sym-177314"></a>

## FDefaultPluginWizardDefinition::GetFoldersForSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 136 · function

```
TArray<FString> FDefaultPluginWizardDefinition::GetFoldersForSelection() const
```

AST · строки 136–146

```
138 Объявляет — TArray<FString> SelectedFolders;
140 Если (CurrentTemplateDefinition.IsValid())
142   Вызывает SelectedFolders.Add(GetFolderForTemplate(CurrentTemplateDefinition.ToSharedRef()))
145 Возвращает SelectedFolders
```

<a id="sym-177315"></a>

## FDefaultPluginWizardDefinition::PluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 148 · function

```
void FDefaultPluginWizardDefinition::PluginCreated(const FString & PluginName,bool bWasSuccessful) const
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-177316"></a>

## FDefaultPluginWizardDefinition::GetPluginFolderPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 152 · function

```
FString FDefaultPluginWizardDefinition::GetPluginFolderPath() const
```

AST · строки 152–155

```
154 Возвращает GetFolderForTemplate(CurrentTemplateDefinition.ToSharedRef())
```

<a id="sym-177317"></a>

## FDefaultPluginWizardDefinition::GetFolderForTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.cpp, строка 157 · function

```
FString FDefaultPluginWizardDefinition::GetFolderForTemplate(TSharedRef<FPluginTemplateDescription> InTemplate) const
```

AST · строки 157–160

```
159 Возвращает InTemplate->OnDiskPath
```

<a id="sym-177318"></a>

## FDefaultPluginWizardDefinition::FDefaultPluginWizardDefinition

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 11 · prototype

```
FDefaultPluginWizardDefinition::FDefaultPluginWizardDefinition(bool bIsContentOnlyProject=false)
```

[Разбор связанной реализации](symbols-0178.md#sym-177299)

<a id="sym-177319"></a>

## FDefaultPluginWizardDefinition::GetTemplatesSource

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 14 · prototype

```
const TArray<TSharedRef<FPluginTemplateDescription>> & FDefaultPluginWizardDefinition::GetTemplatesSource() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177302)

Комментарий исходника

```
Begin IPluginWizardDefinition interface
```

<a id="sym-177320"></a>

## FDefaultPluginWizardDefinition::OnTemplateSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 15 · prototype

```
void FDefaultPluginWizardDefinition::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0178.md#sym-177303)

<a id="sym-177321"></a>

## FDefaultPluginWizardDefinition::GetSelectedTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 16 · prototype

```
TSharedPtr<FPluginTemplateDescription> FDefaultPluginWizardDefinition::GetSelectedTemplate() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177304)

<a id="sym-177322"></a>

## FDefaultPluginWizardDefinition::ClearTemplateSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 17 · prototype

```
void FDefaultPluginWizardDefinition::ClearTemplateSelection()
```

[Разбор связанной реализации](symbols-0178.md#sym-177306)

<a id="sym-177323"></a>

## FDefaultPluginWizardDefinition::HasValidTemplateSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 18 · prototype

```
bool FDefaultPluginWizardDefinition::HasValidTemplateSelection() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177305)

<a id="sym-177324"></a>

## FDefaultPluginWizardDefinition::CanShowOnStartup

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 20 · function

```
bool FDefaultPluginWizardDefinition::CanShowOnStartup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-177325"></a>

## FDefaultPluginWizardDefinition::HasModules

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 21 · prototype

```
bool FDefaultPluginWizardDefinition::HasModules() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177307)

<a id="sym-177326"></a>

## FDefaultPluginWizardDefinition::IsMod

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 22 · prototype

```
bool FDefaultPluginWizardDefinition::IsMod() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177308)

<a id="sym-177327"></a>

## FDefaultPluginWizardDefinition::OnShowOnStartupCheckboxChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 23 · function

```
void FDefaultPluginWizardDefinition::OnShowOnStartupCheckboxChanged(ECheckBoxState CheckBoxState)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-177328"></a>

## FDefaultPluginWizardDefinition::GetShowOnStartupCheckBoxState

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 24 · function

```
ECheckBoxState FDefaultPluginWizardDefinition::GetShowOnStartupCheckBoxState() const
```

AST · строки 24–24

```
24 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-177329"></a>

## FDefaultPluginWizardDefinition::GetCustomHeaderWidget

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 25 · function

```
TSharedPtr<class SWidget> FDefaultPluginWizardDefinition::GetCustomHeaderWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–25

```
25 Возвращает nullptr
```

<a id="sym-177330"></a>

## FDefaultPluginWizardDefinition::GetInstructions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 26 · prototype

```
FText FDefaultPluginWizardDefinition::GetInstructions() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177309)

<a id="sym-177331"></a>

## FDefaultPluginWizardDefinition::GetPluginIconPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 28 · prototype

```
bool FDefaultPluginWizardDefinition::GetPluginIconPath(FString & OutIconPath) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177310)

<a id="sym-177332"></a>

## FDefaultPluginWizardDefinition::GetPluginModuleDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 29 · prototype

```
EHostType::Type FDefaultPluginWizardDefinition::GetPluginModuleDescriptor() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177311)

<a id="sym-177333"></a>

## FDefaultPluginWizardDefinition::GetPluginLoadingPhase

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 30 · prototype

```
ELoadingPhase::Type FDefaultPluginWizardDefinition::GetPluginLoadingPhase() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177312)

<a id="sym-177334"></a>

## FDefaultPluginWizardDefinition::GetTemplateIconPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 31 · prototype

```
bool FDefaultPluginWizardDefinition::GetTemplateIconPath(TSharedRef<FPluginTemplateDescription> InTemplate,FString & OutIconPath) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177313)

<a id="sym-177335"></a>

## FDefaultPluginWizardDefinition::GetPluginFolderPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 32 · prototype

```
FString FDefaultPluginWizardDefinition::GetPluginFolderPath() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177316)

<a id="sym-177336"></a>

## FDefaultPluginWizardDefinition::GetFoldersForSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 33 · prototype

```
TArray<FString> FDefaultPluginWizardDefinition::GetFoldersForSelection() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177314)

<a id="sym-177337"></a>

## FDefaultPluginWizardDefinition::PluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 34 · prototype

```
void FDefaultPluginWizardDefinition::PluginCreated(const FString & PluginName,bool bWasSuccessful) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177315)

<a id="sym-177338"></a>

## FDefaultPluginWizardDefinition::PopulateTemplatesSource

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 39 · prototype

```
void FDefaultPluginWizardDefinition::PopulateTemplatesSource()
```

[Разбор связанной реализации](symbols-0178.md#sym-177300)

Комментарий исходника

```
Creates the templates that can be used by the plugin manager to generate the plugin
```

<a id="sym-177339"></a>

## FDefaultPluginWizardDefinition::GetFolderForTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/DefaultPluginWizardDefinition.h, строка 42 · prototype

```
FString FDefaultPluginWizardDefinition::GetFolderForTemplate(TSharedRef<FPluginTemplateDescription> InTemplate) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177317)

Комментарий исходника

```
Gets the folder for the specified template.
```

<a id="sym-177340"></a>

## UNewPluginDescriptorData::UNewPluginDescriptorData

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/NewPluginDescriptorData.cpp, строка 7 · function

```
UNewPluginDescriptorData::UNewPluginDescriptorData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer) , bIsBetaVersion(false)
10 Пустое тело функции.
```

<a id="sym-177341"></a>

## UNewPluginDescriptorData::UNewPluginDescriptorData

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/NewPluginDescriptorData.h, строка 18 · prototype

```
UNewPluginDescriptorData::UNewPluginDescriptorData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0178.md#sym-177340)

<a id="sym-177342"></a>

## UNewPluginPythonOptionsData::UNewPluginPythonOptionsData

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/NewPluginPythonOptionsData.cpp, строка 6 · function

```
UNewPluginPythonOptionsData::UNewPluginPythonOptionsData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-177343"></a>

## UNewPluginPythonOptionsData::UNewPluginPythonOptionsData

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/NewPluginPythonOptionsData.h, строка 19 · prototype

```
UNewPluginPythonOptionsData::UNewPluginPythonOptionsData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0178.md#sym-177342)

<a id="sym-177344"></a>

## PluginActions::PackagePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginActions.cpp, строка 13 · function

```
void PluginActions::PackagePlugin(TSharedRef<IPlugin> Plugin,TSharedPtr<SWidget> ParentWidget)
```

AST · строки 13–41

```
15 Объявляет — FString DefaultDirectory;
16 Объявляет — FString OutputDirectory;
18 Если ( !FDesktopPlatformModule::Get()->OpenDirectoryDialog(FSlateApplication::Get().FindBestParentWindowHandleForDialogs(ParentWidget), LOCTEXT("PackagePluginDialogTitle", "Package Plugin...").ToString(), DefaultDirectory, OutputDirectory) )
20   Завершает вызов без значения
24 Объявляет — FString DescriptorFilename = Plugin->GetDescriptorFileName();
25 Объявляет — FString DescriptorFullPath = FPaths::ConvertRelativePathToFull(DescriptorFilename);
26 Записывает в OutputDirectory значение FPaths::Combine(OutputDirectory, Plugin->GetName())
27 Объявляет — FString CommandLine = FString::Printf(TEXT("BuildPlugin -Plugin=\"%s\" -Package=\"%s\" -CreateSubFolder"), *DescriptorFullPath, *OutputDirectory);
29 Ветка препроцессора — #if PLATFORM_WINDOWS
30   Объявляет — FText PlatformName = LOCTEXT("PlatformName_Windows", "Windows");
31   Ветка препроцессора — #elif PLATFORM_MAC
32     Объявляет — FText PlatformName = LOCTEXT("PlatformName_Mac", "Mac");
33     Ветка препроцессора — #elif PLATFORM_LINUX
34       Объявляет — FText PlatformName = LOCTEXT("PlatformName_Linux", "Linux");
35       Ветка препроцессора — #else
36         Объявляет — FText PlatformName = LOCTEXT("PlatformName_Other", "Other OS");
39 Вызывает IUATHelperModule::Get().CreateUatTask(CommandLine, PlatformName, LOCTEXT("PackagePluginTaskName", "Packaging Plugin"), LOCTEXT("PackagePluginTaskShortName", "Package Plugin Task"), FAppStyle::GetBrush(TEXT("MainFrame.CookContent")))
```

<a id="sym-177345"></a>

## PluginActions::PackagePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginActions.h, строка 12 · prototype

```
void PluginActions::PackagePlugin(TSharedRef<IPlugin> Plugin,TSharedPtr<SWidget> ParentWidget)
```

[Разбор связанной реализации](symbols-0178.md#sym-177344)

<a id="sym-177346"></a>

## LLM_DEFINE_TAG

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 32 · prototype

```
LLM_DEFINE_TAG(PluginBrowser)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-177347"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogPluginBrowser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-177348"></a>

## IMPLEMENT_MODULE

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FPluginBrowserModule,PluginBrowser) const
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-177349"></a>

## FPluginBrowserModule::StartupModule

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 42 · function

```
void FPluginBrowserModule::StartupModule()
```

AST · строки 42–111

```
44 Вызывает LLM_SCOPE_BYTAG(PluginBrowser)
46 Вызывает FPluginStyle::Initialize()
49 Вызывает IModularFeatures::Get().RegisterModularFeature( EditorFeatures::PluginsEditor, this )
52 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
53 Вызывает PropertyModule.RegisterCustomClassLayout(UPluginMetadataObject::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPluginMetadataCustomization::MakeInstance))
56 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner( PluginsEditorTabName, FOnSpawnTab::CreateRaw(this, &FPluginBrowserModule::HandleSpawnPluginBrowserTab ) ) .SetDisplayName( LOCTEXT( "PluginsEditorTabTitle", "Plugins" ) ) .SetTooltipText( LOCTEXT( "PluginsEditorTooltipText", "Open the Plugins Browser tab." ) ) .SetIcon(FSlateIcon(FPluginStyle::Get()->GetStyleSetName(), "Plugins.TabIcon"))
61 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( PluginCreatorTabName, FOnSpawnTab::CreateRaw(this, &FPluginBrowserModule::HandleSpawnPluginCreatorTab)) .SetDisplayName(LOCTEXT("NewPluginTabHeader", "New Plugin")) .SetMenuType(ETabSpawnerMenuType::Hidden)
68 Объявляет — const FVector2D DefaultCreatorSize(1000.0f, 750.0f);
69 Вызывает FTabManager::RegisterDefaultTabWindowSize(PluginCreatorTabName, DefaultCreatorSize)
72 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ExternalDirectoriesTabName, FOnSpawnTab::CreateRaw(this, &FPluginBrowserModule::HandleSpawnExternalDirectoriesTab)) .SetDisplayName(LOCTEXT("ExternalPluginDirectoriesTabTitle", "Plugin Directories")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FPluginStyle::Get()->GetStyleSetName(), "Plugins.TabIcon"))
77 Объявляет — const FVector2D DefaultDirectoriesSize(750.0f, 600.0f);
78 Вызывает FTabManager::RegisterDefaultTabWindowSize(ExternalDirectoriesTabName, DefaultDirectoriesSize)
81 Объявляет — TArray<FString> PreviousInstalledPlugins;
82 Вызывает GConfig->GetArray(TEXT("PluginBrowser"), TEXT("InstalledPlugins"), PreviousInstalledPlugins, GEditorPerProjectIni)
85 Перебор — for(const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetDiscoveredPlugins())
87   Если (Plugin->GetDescriptor().bInstalled)
89     Вызывает InstalledPlugins.Add(Plugin->GetName())
94 Вызывает NewlyInstalledPlugins.Reset()
95 Перебор — for(const FString& InstalledPlugin : InstalledPlugins)
97   Если (!PreviousInstalledPlugins.Contains(InstalledPlugin))
99     Вызывает NewlyInstalledPlugins.Add(InstalledPlugin)
104 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
105 Вызывает MainFrameModule.OnMainFrameCreationFinished().AddRaw(this, &FPluginBrowserModule::OnMainFrameLoaded)
107 Вызывает AddContentBrowserMenuExtensions()
108 Вызывает GenerateDefaultPluginTemplateDescriptions()
110 Вызывает IPluginManager::Get().GetExternalPluginSources(OriginalExternalSources)
```

<a id="sym-177350"></a>

## FPluginBrowserModule::ShutdownModule

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 113 · function

```
void FPluginBrowserModule::ShutdownModule()
```

AST · строки 113–131

```
115 Вызывает FPluginStyle::Shutdown()
118 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
120   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
121   Вызывает MainFrameModule.OnMainFrameCreationFinished().RemoveAll(this)
125 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner( PluginsEditorTabName )
126 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner( PluginCreatorTabName )
127 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ExternalDirectoriesTabName)
130 Вызывает IModularFeatures::Get().UnregisterModularFeature( EditorFeatures::PluginsEditor, this )
```

<a id="sym-177351"></a>

## CreatePluginMenu

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 133 · function

```
void CreatePluginMenu(UToolMenu * Menu,TSharedRef<IPlugin> Plugin)
```

AST · строки 133–222

```
135 Объявляет — UContentBrowserDataMenuContext_FolderMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
137 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("PluginMenu");
138 Вызывает Section.AddMenuEntry( "EditPluginProperties", LOCTEXT("PluginContextMenu.EditPlugin", "Edit"), LOCTEXT("PluginContextMenu.EditPlugin.ToolTip", "Edit this plugin's properties."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FExecuteAction::CreateLambda([Plugin](){ FPluginBrowserModule::Get().OpenPluginEditor(Plugin, {}, {}); }) )
148 Вызывает Section.AddMenuEntry( "PackagePlugin", LOCTEXT("PluginContextMenu.PackagePlugin", "Package"), LOCTEXT("PluginContextMenu.PackagePlugin.ToolTip", "Package this plugin for distribution"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Package"), FExecuteAction::CreateLambda([Plugin](){ PluginActions::PackagePlugin(Plugin, {}); }) )
158 Если (FPluginBrowserModule::Get().OnLaunchReferenceViewerDelegate().IsBound())
160   Вызывает Section.AddMenuEntry( "PluginReferenceViewer", LOCTEXT("PluginContextMenu.ReferenceViewer", "Reference Viewer"), LOCTEXT("PluginContextMenu.ReferenceViewer.ToolTip", "Open the plugin reference viewer showing references to and from this plugin"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.ReferenceViewer"), FExecuteAction::CreateLambda([Plugin](){ FPluginBrowserModule::Get().OnLaunchReferenceViewerDelegate().Execute(Plugin); }) )
171 Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
172 Если (Descriptor.SupportURL.StartsWith(TEXT("http://")))
174   Вызывает Section.AddMenuEntry( "PluginSupport", LOCTEXT("PluginContextMenu.Support", "Support"), LOCTEXT("PluginContextMenu.Support.ToolTip", "Open the plugin's online support URL"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Comment"), FExecuteAction::CreateLambda([Plugin](){ const FPluginDescriptor& Descriptor = Plugin->GetDescriptor(); if (Descriptor.SupportURL.StartsWith(TEXT("http://"))) { FPlatformProcess::LaunchURL(*Descriptor.SupportURL, nullptr, nullptr); } }) )
189 Если (Descriptor.DocsURL.StartsWith(TEXT("http://")))
191   Вызывает Section.AddMenuEntry( "PluginDocumentation", LOCTEXT("PluginContextMenu.Documentation", "Documentation"), LOCTEXT("PluginContextMenu.Documentation.ToolTip", "Open the plugin's online support URL."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation"), FExecuteAction::CreateLambda([Plugin](){ const FPluginDescriptor& Descriptor = Plugin->GetDescriptor(); if (Descriptor.DocsURL.StartsWith(TEXT("http://"))) { FPlatformProcess::LaunchURL(*Descriptor.DocsURL, nullptr, nullptr); } }) )
206 Если (Descriptor.CreatedBy.IsEmpty() == false && Descriptor.CreatedByURL.StartsWith(TEXT("http://")))
208   Вызывает Section.AddMenuEntry( "PluginVendor", LOCTEXT("PluginContextMenu.Vendor", "Vendor"), LOCTEXT("PluginContextMenu.Vendor.ToolTip", "Visit the plugin vendor's website."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.OpenInBrowser"), FExecuteAction::CreateLambda([Plugin](){ const FPluginDescriptor& Descriptor = Plugin->GetDescriptor(); if (!Descriptor.CreatedBy.IsEmpty() && Descriptor.CreatedByURL.StartsWith(TEXT("http://"))) { FPlatformProcess::LaunchURL(*Descriptor.CreatedByURL, nullptr, nullptr); } }) )
```

<a id="sym-177352"></a>

## CreatePluginMenu::__anonb11910840102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 143 · function

```
CreatePluginMenu::__anonb11910840102()
```

Лямбда AST · строки 143–145

```
143 Захват лямбды — [Plugin]
144 Вызывает FPluginBrowserModule::Get().OpenPluginEditor(Plugin, {}, {})
```

<a id="sym-177353"></a>

## CreatePluginMenu::__anonb11910840202

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 153 · function

```
CreatePluginMenu::__anonb11910840202()
```

Лямбда AST · строки 153–155

```
153 Захват лямбды — [Plugin]
154 Вызывает PluginActions::PackagePlugin(Plugin, {})
```

<a id="sym-177354"></a>

## CreatePluginMenu::__anonb11910840302

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 165 · function

```
CreatePluginMenu::__anonb11910840302()
```

Лямбда AST · строки 165–167

```
165 Захват лямбды — [Plugin]
166 Вызывает FPluginBrowserModule::Get().OnLaunchReferenceViewerDelegate().Execute(Plugin)
```

<a id="sym-177355"></a>

## CreatePluginMenu::__anonb11910840402

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 179 · function

```
CreatePluginMenu::__anonb11910840402()
```

Лямбда AST · строки 179–185

```
179 Захват лямбды — [Plugin]
180 Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
181 Если (Descriptor.SupportURL.StartsWith(TEXT("http://")))
183   Вызывает FPlatformProcess::LaunchURL(*Descriptor.SupportURL, nullptr, nullptr)
```

<a id="sym-177356"></a>

## CreatePluginMenu::__anonb11910840502

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 196 · function

```
CreatePluginMenu::__anonb11910840502()
```

Лямбда AST · строки 196–202

```
196 Захват лямбды — [Plugin]
197 Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
198 Если (Descriptor.DocsURL.StartsWith(TEXT("http://")))
200   Вызывает FPlatformProcess::LaunchURL(*Descriptor.DocsURL, nullptr, nullptr)
```

<a id="sym-177357"></a>

## CreatePluginMenu::__anonb11910840602

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 213 · function

```
CreatePluginMenu::__anonb11910840602()
```

Лямбда AST · строки 213–219

```
213 Захват лямбды — [Plugin]
214 Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
215 Если (!Descriptor.CreatedBy.IsEmpty() && Descriptor.CreatedByURL.StartsWith(TEXT("http://")))
217   Вызывает FPlatformProcess::LaunchURL(*Descriptor.CreatedByURL, nullptr, nullptr)
```

<a id="sym-177358"></a>

## AddPluginMenuToContextMenu

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 224 · function

```
void AddPluginMenuToContextMenu(UToolMenu * InMenu,const TSharedPtr<IPlugin> & Plugin,FName AddToSection)
```

AST · строки 224–233

```
226 Объявляет — FToolMenuSection &Section = InMenu->FindOrAddSection(AddToSection);
227 Вызывает Section.AddSubMenu("Plugin", LOCTEXT("ContentBrowserPluginMenuName", "Plugin"), LOCTEXT("ContentBrowserPluginMenuTooltip", "Plugin Actions"), FNewToolMenuDelegate::CreateStatic(&CreatePluginMenu, Plugin.ToSharedRef()), false, FSlateIcon(FPluginStyle::Get()->GetStyleSetName(), "Plugins.TabIcon"))
```

<a id="sym-177359"></a>

## FPluginBrowserModule::AddContentBrowserMenuExtensions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 235 · function

```
void FPluginBrowserModule::AddContentBrowserMenuExtensions()
```

AST · строки 235–272

```
237 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu"))
239   Объявляет — FToolMenuSection& Section = Menu->AddDynamicSection(TEXT("DynamicSection_Plugins"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UContentBrowserDataMenuContext_FolderMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>(); // Only show the menu if there is a single item selected as most commands don't work nicely for multiple plugins if (Context->SelectedItems.Num() == 1 && Context->SelectedItems[0].IsInPlugin()) { FNameBuilder ItemPath{Context->SelectedItems[0].GetInternalPath()}; FStringView PluginName = FPathViews::GetMountPointNameFromPath(ItemPath.ToView()); if (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName)) { AddPluginMenuToContextMenu(InMenu, Plugin, "Section"); } } }));
255 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu"))
257   Объявляет — FToolMenuSection& Section = Menu->AddDynamicSection(TEXT("DynamicSection_Plugins"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UContentBrowserDataMenuContext_FileMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>(); // Only show the menu if there is a single item selected as most commands don't work nicely for multiple plugins if (Context->SelectedItems.Num() == 1 && Context->SelectedItems[0].IsInPlugin()) { FNameBuilder ItemPath{Context->SelectedItems[0].GetInternalPath()}; FStringView PluginName = FPathViews::GetMountPointNameFromPath(ItemPath.ToView()); if (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName)) { AddPluginMenuToContextMenu(InMenu, Plugin, "AssetContextExploreMenuOptions"); } } }));
```

<a id="sym-177360"></a>

## FPluginBrowserModule::AddContentBrowserMenuExtensions::__anonb11910840702

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 240 · function

```
FPluginBrowserModule::AddContentBrowserMenuExtensions::__anonb11910840702(UToolMenu* InMenu)
```

Лямбда AST · строки 240–252

```
239 Захват лямбды — []
241 Объявляет — UContentBrowserDataMenuContext_FolderMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
243 Если (Context->SelectedItems.Num() == 1 && Context->SelectedItems[0].IsInPlugin())
245   Объявляет — FNameBuilder ItemPath{Context->SelectedItems[0].GetInternalPath()};
246   Объявляет — FStringView PluginName = FPathViews::GetMountPointNameFromPath(ItemPath.ToView());
247   Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
249     Вызывает AddPluginMenuToContextMenu(InMenu, Plugin, "Section")
```

<a id="sym-177361"></a>

## FPluginBrowserModule::AddContentBrowserMenuExtensions::__anonb11910840802

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 258 · function

```
FPluginBrowserModule::AddContentBrowserMenuExtensions::__anonb11910840802(UToolMenu* InMenu)
```

Лямбда AST · строки 258–270

```
257 Захват лямбды — []
259 Объявляет — UContentBrowserDataMenuContext_FileMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
261 Если (Context->SelectedItems.Num() == 1 && Context->SelectedItems[0].IsInPlugin())
263   Объявляет — FNameBuilder ItemPath{Context->SelectedItems[0].GetInternalPath()};
264   Объявляет — FStringView PluginName = FPathViews::GetMountPointNameFromPath(ItemPath.ToView());
265   Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
267     Вызывает AddPluginMenuToContextMenu(InMenu, Plugin, "AssetContextExploreMenuOptions")
```

<a id="sym-177362"></a>

## FPluginBrowserModule::GenerateDefaultPluginTemplateDescriptions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 274 · function

```
void FPluginBrowserModule::GenerateDefaultPluginTemplateDescriptions()
```

AST · строки 274–310

```
276 Вызывает DefaultPluginTemplates.Reset(7)
277 Объявляет — const FString PluginBaseDir = IPluginManager::Get().FindPlugin(TEXT("PluginBrowser"))->GetBaseDir();
279 Объявляет — const FText BlankTemplateName = LOCTEXT("BlankLabel", "Blank");
280 Объявляет — const FText ContentOnlyTemplateName = LOCTEXT("ContentOnlyLabel", "Content Only");
281 Объявляет — const FText BasicTemplateName = LOCTEXT("BasicTemplateTabLabel", "Editor Toolbar Button");
282 Объявляет — const FText AdvancedTemplateName = LOCTEXT("AdvancedTemplateTabLabel", "Editor Standalone Window");
283 Объявляет — const FText BlueprintLibTemplateName = LOCTEXT("BlueprintLibTemplateLabel", "Blueprint Library");
284 Объявляет — const FText EditorModeTemplateName = LOCTEXT("EditorModeTemplateLabel", "Editor Mode");
285 Объявляет — const FText ThirdPartyTemplateName = LOCTEXT("ThirdPartyTemplateLabel", "Third Party Library");
287 Объявляет — const FText BlankDescription = LOCTEXT("BlankTemplateDesc", "Create a blank plugin with a minimal amount of code.\n\nChoose this if you want to set everything up from scratch or are making a non-visual plugin.\nA plugin created with this template will appear in the Editor's plugin list but will not register any buttons or menu entries.");
288 Объявляет — const FText ContentOnlyDescription = LOCTEXT("ContentOnlyTemplateDesc", "Create a blank plugin that can only contain content.");
289 Объявляет — const FText BasicDescription = LOCTEXT("BasicTemplateDesc", "Create a plugin that will add a button to the toolbar in the Level Editor.\n\nStart by implementing something in the created \"OnButtonClick\" event.");
290 Объявляет — const FText AdvancedDescription = LOCTEXT("AdvancedTemplateDesc", "Create a plugin that will add a button to the toolbar in the Level Editor that summons an empty standalone tab window when clicked.");
291 Объявляет — const FText BlueprintLibDescription = LOCTEXT("BPLibTemplateDesc", "Create a plugin that will contain Blueprint Function Library.\n\nChoose this if you want to create static blueprint nodes.");
292 Объявляет — const FText EditorModeDescription = LOCTEXT("EditorModeDesc", "Create a plugin that will have an editor mode.\n\nThis will include a toolkit example to specify UI that will appear in \"Modes\" tab (next to Foliage, Landscape etc).\nIt will also include very basic UI that demonstrates editor interaction and undo/redo functions usage.");
293 Объявляет — const FText ThirdPartyDescription = LOCTEXT("ThirdPartyDesc", "Create a plugin that uses an included third party library.\n\nThis can be used as an example of how to include, load and use a third party library yourself.");
295 Объявляет — TSharedRef<FPluginTemplateDescription> ContentOnlyTemplate = MakeShareable(new FPluginTemplateDescription(ContentOnlyTemplateName, ContentOnlyDescription, PluginBaseDir / TEXT("Templates") / TEXT("ContentOnly"), true, EHostType::Runtime));
296 Записывает в ContentOnlyTemplate->SortPriority значение 1
297 Вызывает DefaultPluginTemplates.Add(ContentOnlyTemplate)
301 Объявляет — TSharedRef<FPluginTemplateDescription> BlankTemplate = MakeShareable(new FPluginTemplateDescription(BlankTemplateName, BlankDescription, PluginBaseDir / TEXT("Templates") / TEXT("Blank"), true, EHostType::Runtime, ELoadingPhase::Default, false));
302 Записывает в BlankTemplate->SortPriority значение 2
303 Вызывает DefaultPluginTemplates.Add(BlankTemplate)
305 Вызывает DefaultPluginTemplates.Add(MakeShareable(new FPluginTemplateDescription(BlueprintLibTemplateName, BlueprintLibDescription, PluginBaseDir / TEXT("Templates") / TEXT("BlueprintLibrary"), true, EHostType::Runtime, ELoadingPhase::PreLoadingScreen, false)))
306 Вызывает DefaultPluginTemplates.Add(MakeShareable(new FPluginTemplateDescription(BasicTemplateName, BasicDescription, PluginBaseDir / TEXT("Templates") / TEXT("Basic"), false, EHostType::Editor, ELoadingPhase::Default, false)))
307 Вызывает DefaultPluginTemplates.Add(MakeShareable(new FPluginTemplateDescription(AdvancedTemplateName, AdvancedDescription, PluginBaseDir / TEXT("Templates") / TEXT("Advanced"), false, EHostType::Editor, ELoadingPhase::Default, false)))
308 Вызывает DefaultPluginTemplates.Add(MakeShareable(new FPluginTemplateDescription(EditorModeTemplateName, EditorModeDescription, PluginBaseDir / TEXT("Templates") / TEXT("EditorMode"), false, EHostType::Editor, ELoadingPhase::Default, false)))
309 Вызывает DefaultPluginTemplates.Add(MakeShareable(new FPluginTemplateDescription(ThirdPartyTemplateName, ThirdPartyDescription, PluginBaseDir / TEXT("Templates") / TEXT("ThirdPartyLibrary"), true, EHostType::Runtime, ELoadingPhase::Default, false)))
```

<a id="sym-177363"></a>

## FPluginBrowserModule::RegisterPluginTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 312 · function

```
void FPluginBrowserModule::RegisterPluginTemplate(TSharedRef<FPluginTemplateDescription> Template)
```

AST · строки 312–316

```
314 Вызывает LLM_SCOPE_BYTAG(PluginBrowser)
315 Вызывает AddedPluginTemplates.Add(Template)
```

<a id="sym-177364"></a>

## FPluginBrowserModule::UnregisterPluginTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 318 · function

```
void FPluginBrowserModule::UnregisterPluginTemplate(TSharedRef<FPluginTemplateDescription> Template)
```

Передаёт управление AddedPluginTemplates.RemoveSingle с аргументами Template. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает AddedPluginTemplates.RemoveSingle(Template)
```

<a id="sym-177365"></a>

## FPluginBrowserModule::RegisterPluginEditorExtension

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 323 · function

```
FPluginEditorExtensionHandle FPluginBrowserModule::RegisterPluginEditorExtension(FOnPluginBeingEdited Extension)
```

AST · строки 323–330

```
325 Вызывает LLM_SCOPE_BYTAG(PluginBrowser)
326 Операция — ++EditorExtensionCounter
327 Объявляет — FPluginEditorExtensionHandle Result = EditorExtensionCounter;
328 Вызывает CustomizePluginEditingDelegates.Add(MakeTuple(Extension, Result))
329 Возвращает Result
```

<a id="sym-177366"></a>

## FPluginBrowserModule::UnregisterPluginEditorExtension

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 332 · function

```
void FPluginBrowserModule::UnregisterPluginEditorExtension(FPluginEditorExtensionHandle ExtensionHandle)
```

AST · строки 332–335

```
334 Вызывает CustomizePluginEditingDelegates.RemoveAll([=](TPair<FOnPluginBeingEdited, FPluginEditorExtensionHandle>& Value) { return Value.Value == ExtensionHandle; })
```

<a id="sym-177367"></a>

## FPluginBrowserModule::UnregisterPluginEditorExtension::__anonb11910840902

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 334 · function

```
FPluginBrowserModule::UnregisterPluginEditorExtension::__anonb11910840902(TPair<FOnPluginBeingEdited, FPluginEditorExtensionHandle>& Value)
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [=]
334 Возвращает Value.Value == ExtensionHandle
```

<a id="sym-177368"></a>

## FPluginBrowserModule::OpenPluginEditor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 337 · function

```
void FPluginBrowserModule::OpenPluginEditor(TSharedRef<IPlugin> PluginToEdit,TSharedPtr<SWidget> ParentWidget,FSimpleDelegate OnEditCommitted)
```

Передаёт управление FPluginDescriptorEditor::OpenEditorWindow с аргументами PluginToEdit, ParentWidget, OnEditCommitted. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает FPluginDescriptorEditor::OpenEditorWindow(PluginToEdit, ParentWidget, OnEditCommitted)
```

<a id="sym-177369"></a>

## FPluginBrowserModule::SetPluginPendingEnableState

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 342 · function

```
void FPluginBrowserModule::SetPluginPendingEnableState(const FString & PluginName,bool bCurrentlyEnabled,bool bPendingEnabled)
```

AST · строки 342–352

```
344 Если (bCurrentlyEnabled == bPendingEnabled)
346   Вызывает PendingEnablePlugins.Remove(PluginName)
348 Иначе
350   Записывает в PendingEnablePlugins.FindOrAdd(PluginName) значение bPendingEnabled
```

<a id="sym-177370"></a>

## FPluginBrowserModule::GetPluginPendingEnableState

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 354 · function

```
bool FPluginBrowserModule::GetPluginPendingEnableState(const FString & PluginName) const
```

AST · строки 354–359

```
356 Вызывает check(PendingEnablePlugins.Contains(PluginName))
358 Возвращает PendingEnablePlugins[PluginName]
```

<a id="sym-177371"></a>

## FPluginBrowserModule::HasPluginPendingEnable

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 361 · function

```
bool FPluginBrowserModule::HasPluginPendingEnable(const FString & PluginName) const
```

Возвращает результат PendingEnablePlugins.Contains с аргументами PluginName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает PendingEnablePlugins.Contains(PluginName)
```

<a id="sym-177372"></a>

## FPluginBrowserModule::IsNewlyInstalledPlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 366 · function

```
bool FPluginBrowserModule::IsNewlyInstalledPlugin(const FString & PluginName) const
```

Возвращает результат NewlyInstalledPlugins.Contains с аргументами PluginName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает NewlyInstalledPlugins.Contains(PluginName)
```

<a id="sym-177373"></a>

## FPluginBrowserModule::ShowPendingRestart

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 371 · function

```
bool FPluginBrowserModule::ShowPendingRestart() const
```

AST · строки 371–382

```
373 Вызывает LastQueriedExternalSources.Reset()
374 Вызывает IPluginManager::Get().GetExternalPluginSources(LastQueriedExternalSources)
377 Объявляет — const bool bExternalSourcesChanged = (LastQueriedExternalSources.Num() != OriginalExternalSources.Num()) || !OriginalExternalSources.Includes(LastQueriedExternalSources);
381 Возвращает HasPluginsPendingEnable() || bExternalSourcesChanged
```

<a id="sym-177374"></a>

## FPluginBrowserModule::HandleSpawnPluginBrowserTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 384 · function

```
TSharedRef<SDockTab> FPluginBrowserModule::HandleSpawnPluginBrowserTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 384–410

```
386 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew( SDockTab ) .TabRole( ETabRole::MajorTab );
390 Вызывает MajorTab->SetContent( SNew( SPluginBrowser ) .OnRestartClicked_Lambda([this]() -> FReply { if (OnRestartClickedDelegate.IsBound()) { OnRestartClickedDelegate.Execute(); } else { const bool bWarn_false = false; FUnrealEdMisc::Get().RestartEditor(bWarn_false); } return FReply::Handled(); }) )
407 Вызывает UpdatePreviousInstalledPlugins()
409 Возвращает MajorTab
```

<a id="sym-177375"></a>

## FPluginBrowserModule::HandleSpawnPluginBrowserTab::__anonb11910840a02

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 393 · function

```
FReply FPluginBrowserModule::HandleSpawnPluginBrowserTab::__anonb11910840a02()
```

Лямбда AST · строки 393–404

```
392 Захват лямбды — [this]
394 Если (OnRestartClickedDelegate.IsBound())
396   Вызывает OnRestartClickedDelegate.Execute()
398 Иначе
400   Объявляет — const bool bWarn_false = false;
401   Вызывает FUnrealEdMisc::Get().RestartEditor(bWarn_false)
403 Возвращает FReply::Handled()
```

<a id="sym-177376"></a>

## FPluginBrowserModule::HandleSpawnPluginCreatorTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 412 · function

```
TSharedRef<SDockTab> FPluginBrowserModule::HandleSpawnPluginCreatorTab(const FSpawnTabArgs & SpawnTabArgs)
```

Возвращает результат SpawnPluginCreatorTab с аргументами SpawnTabArgs, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–416

```
415 Возвращает SpawnPluginCreatorTab(SpawnTabArgs, nullptr)
```

<a id="sym-177377"></a>

## FPluginBrowserModule::SpawnPluginCreatorTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 418 · function

```
TSharedRef<SDockTab> FPluginBrowserModule::SpawnPluginCreatorTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<IPluginWizardDefinition> PluginWizardDefinition)
```

AST · строки 418–427

```
420 Объявляет — TSharedRef<SDockTab> ResultTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
423 Объявляет — TSharedRef<SWidget> TabContentWidget = SNew(SNewPluginWizard, ResultTab, PluginWizardDefinition);
424 Вызывает ResultTab->SetContent(TabContentWidget)
426 Возвращает ResultTab
```

<a id="sym-177378"></a>

## FPluginBrowserModule::HandleSpawnExternalDirectoriesTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 429 · function

```
TSharedRef<SDockTab> FPluginBrowserModule::HandleSpawnExternalDirectoriesTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 429–438

```
431 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
434 Объявляет — TSharedRef<SWidget> TabContent = SNew(SPluginPaths);
435 Вызывает MajorTab->SetContent(TabContent)
437 Возвращает MajorTab
```

<a id="sym-177379"></a>

## FPluginBrowserModule::OnMainFrameLoaded

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 440 · function

```
void FPluginBrowserModule::OnMainFrameLoaded(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

AST · строки 440–458

```
443 Если (!bIsRunningStartupDialog && NewlyInstalledPlugins.Num() > 0 && FGlobalTabmanager::Get()->GetTabPermissionList()->PassesFilter(PluginsEditorTabName))
447   Объявляет — FNotificationInfo Info(LOCTEXT("NewPluginsPopupTitle", "New plugins are available"));
448   Записывает в Info.bFireAndForget значение true
449   Записывает в Info.bUseLargeFont значение true
450   Записывает в Info.bUseThrobber значение false
451   Записывает в Info.ExpireDuration значение 10.0f
452   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NewPluginsPopupSettings", "Manage Plugins..."), LOCTEXT("NewPluginsPopupSettingsTT", "Open the plugin browser to enable plugins"), FSimpleDelegate::CreateRaw(this, &FPluginBrowserModule::OnNewPluginsPopupSettingsClicked)))
453   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NewPluginsPopupDismiss", "Dismiss"), LOCTEXT("NewPluginsPopupDismissTT", "Dismiss this notification"), FSimpleDelegate::CreateRaw(this, &FPluginBrowserModule::OnNewPluginsPopupDismissClicked)))
455   Записывает в NewPluginsNotification значение FSlateNotificationManager::Get().AddNotification(Info)
456   Вызывает NewPluginsNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-177380"></a>

## FPluginBrowserModule::OnNewPluginsPopupSettingsClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 460 · function

```
void FPluginBrowserModule::OnNewPluginsPopupSettingsClicked()
```

AST · строки 460–467

```
462 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PluginsEditorTabName)
463 Вызывает NewPluginsNotification.Pin()->SetCompletionState(SNotificationItem::CS_None)
464 Вызывает NewPluginsNotification.Pin()->SetExpireDuration(0.0f)
465 Вызывает NewPluginsNotification.Pin()->SetFadeOutDuration(0.0f)
466 Вызывает NewPluginsNotification.Pin()->ExpireAndFadeout()
```

<a id="sym-177381"></a>

## FPluginBrowserModule::OnNewPluginsPopupDismissClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 469 · function

```
void FPluginBrowserModule::OnNewPluginsPopupDismissClicked()
```

AST · строки 469–476

```
471 Вызывает NewPluginsNotification.Pin()->SetCompletionState(SNotificationItem::CS_None)
472 Вызывает NewPluginsNotification.Pin()->SetExpireDuration(0.0f)
473 Вызывает NewPluginsNotification.Pin()->SetFadeOutDuration(0.0f)
474 Вызывает NewPluginsNotification.Pin()->ExpireAndFadeout()
475 Вызывает UpdatePreviousInstalledPlugins()
```

<a id="sym-177382"></a>

## FPluginBrowserModule::UpdatePreviousInstalledPlugins

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.cpp, строка 478 · function

```
void FPluginBrowserModule::UpdatePreviousInstalledPlugins()
```

AST · строки 478–481

```
480 Вызывает GConfig->SetArray(TEXT("PluginBrowser"), TEXT("InstalledPlugins"), InstalledPlugins, GEditorPerProjectIni)
```

<a id="sym-177383"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnNewPluginCreated)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewPluginCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-177384"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPluginBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-177385"></a>

## FPluginBrowserModule::Get

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 24 · function

```
FPluginBrowserModule & FPluginBrowserModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::Get().GetModuleChecked<FPluginBrowserModule>(TEXT("PluginBrowser"))
```

<a id="sym-177386"></a>

## FPluginBrowserModule::StartupModule

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 30 · prototype

```
void FPluginBrowserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0178.md#sym-177349)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177387"></a>

## FPluginBrowserModule::ShutdownModule

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 31 · prototype

```
void FPluginBrowserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0178.md#sym-177350)

<a id="sym-177388"></a>

## FPluginBrowserModule::RegisterPluginTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 34 · prototype

```
void FPluginBrowserModule::RegisterPluginTemplate(TSharedRef<FPluginTemplateDescription> Template)
```

[Разбор связанной реализации](symbols-0178.md#sym-177363)

Комментарий исходника

```
IPluginsEditorFeature implementation
```

<a id="sym-177389"></a>

## FPluginBrowserModule::UnregisterPluginTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 35 · prototype

```
void FPluginBrowserModule::UnregisterPluginTemplate(TSharedRef<FPluginTemplateDescription> Template)
```

[Разбор связанной реализации](symbols-0178.md#sym-177364)

<a id="sym-177390"></a>

## FPluginBrowserModule::RegisterPluginEditorExtension

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 36 · prototype

```
FPluginEditorExtensionHandle FPluginBrowserModule::RegisterPluginEditorExtension(FOnPluginBeingEdited Extension)
```

[Разбор связанной реализации](symbols-0178.md#sym-177365)

<a id="sym-177391"></a>

## FPluginBrowserModule::UnregisterPluginEditorExtension

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 37 · prototype

```
void FPluginBrowserModule::UnregisterPluginEditorExtension(FPluginEditorExtensionHandle ExtensionHandle)
```

[Разбор связанной реализации](symbols-0178.md#sym-177366)

<a id="sym-177392"></a>

## FPluginBrowserModule::GetDefaultPluginTemplates

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 38 · function

```
const TArray<TSharedRef<FPluginTemplateDescription>> & FPluginBrowserModule::GetDefaultPluginTemplates() const
```

Границы Ctags · строки 38–38

```
38 Возвращает DefaultPluginTemplates
```

<a id="sym-177393"></a>

## FPluginBrowserModule::OpenPluginEditor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 39 · prototype

```
void FPluginBrowserModule::OpenPluginEditor(TSharedRef<IPlugin> PluginToEdit,TSharedPtr<SWidget> ParentWidget,FSimpleDelegate OnEditCommitted)
```

[Разбор связанной реализации](symbols-0178.md#sym-177368)

<a id="sym-177394"></a>

## FPluginBrowserModule::OnNewPluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 42 · function

```
FOnNewPluginCreated & FPluginBrowserModule::OnNewPluginCreated()
```

Границы Ctags · строки 42–42

```
42 Возвращает NewPluginCreatedDelegate
```

<a id="sym-177395"></a>

## FPluginBrowserModule::BroadcastNewPluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 45 · function

```
void FPluginBrowserModule::BroadcastNewPluginCreated() const
```

Передаёт управление NewPluginCreatedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает NewPluginCreatedDelegate.Broadcast()
```

<a id="sym-177396"></a>

## FPluginBrowserModule::OnLaunchReferenceViewerDelegate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 47 · function

```
FOnLaunchReferenceViewer & FPluginBrowserModule::OnLaunchReferenceViewerDelegate()
```

Границы Ctags · строки 47–47

```
47 Возвращает LaunchReferenceViewerDelegate
```

<a id="sym-177397"></a>

## FPluginBrowserModule::OnPluginDirectoriesChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 48 · function

```
FOnPluginDirectoriesChanged & FPluginBrowserModule::OnPluginDirectoriesChanged()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnPluginDirectoriesChangedDelegate
```

<a id="sym-177398"></a>

## FPluginBrowserModule::OnRestartClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 49 · function

```
FSimpleDelegate & FPluginBrowserModule::OnRestartClicked()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnRestartClickedDelegate
```

<a id="sym-177399"></a>

## FPluginBrowserModule::SetPluginPendingEnableState

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 57 · prototype

```
void FPluginBrowserModule::SetPluginPendingEnableState(const FString & PluginName,bool bCurrentlyEnabled,bool bPendingEnabled)
```

[Разбор связанной реализации](symbols-0178.md#sym-177369)

Комментарий исходника

```
Sets whether a plugin is pending enable/disable
@param PluginName The name of the plugin
@param bCurrentlyEnabled The current state of this plugin, so that we can decide whether a change is no longer pending
@param bPendingEnabled Whether to set this plugin to pending enable or disable
```

<a id="sym-177400"></a>

## FPluginBrowserModule::GetPluginPendingEnableState

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 64 · prototype

```
bool FPluginBrowserModule::GetPluginPendingEnableState(const FString & PluginName) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177370)

Комментарий исходника

```
Gets whether a plugin is pending enable/disable
This should only be used when you know this is the case after using HasPluginPendingEnable
@param PluginName The name of the plugin
```

<a id="sym-177401"></a>

## FPluginBrowserModule::HasPluginsPendingEnable

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 67 · function

```
bool FPluginBrowserModule::HasPluginsPendingEnable() const
```

AST · строки 67–67

```
67 Возвращает PendingEnablePlugins.Num() > 0
```

<a id="sym-177402"></a>

## FPluginBrowserModule::HasPluginPendingEnable

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 73 · prototype

```
bool FPluginBrowserModule::HasPluginPendingEnable(const FString & PluginName) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177371)

Комментарий исходника

```
Whether a specific plugin is pending enable/disable
@param PluginName The name of the plugin
```

<a id="sym-177403"></a>

## FPluginBrowserModule::IsNewlyInstalledPlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 76 · prototype

```
bool FPluginBrowserModule::IsNewlyInstalledPlugin(const FString & PluginName) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177372)

Комментарий исходника

```
Checks whether the given plugin should be displayed with a 'NEW' label
```

<a id="sym-177404"></a>

## FPluginBrowserModule::ShowPendingRestart

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 79 · prototype

```
bool FPluginBrowserModule::ShowPendingRestart() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177373)

Комментарий исходника

```
Whether the restart editor notice should be displayed.
```

<a id="sym-177405"></a>

## FPluginBrowserModule::SpawnPluginCreatorTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 91 · prototype

```
TSharedRef<SDockTab> FPluginBrowserModule::SpawnPluginCreatorTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<IPluginWizardDefinition> PluginWizardDefinition)
```

[Разбор связанной реализации](symbols-0178.md#sym-177377)

Комментарий исходника

```
Spawns the plugin creator tab with a specific wizard definition
```

<a id="sym-177406"></a>

## FPluginBrowserModule::GetAddedPluginTemplates

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 93 · function

```
const TArray<TSharedRef<FPluginTemplateDescription>> & FPluginBrowserModule::GetAddedPluginTemplates() const
```

Границы Ctags · строки 93–93

```
93 Возвращает AddedPluginTemplates
```

<a id="sym-177407"></a>

## FPluginBrowserModule::GetCustomizePluginEditingDelegates

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 95 · function

```
const TArray<TPair<FOnPluginBeingEdited,FPluginEditorExtensionHandle>> & FPluginBrowserModule::GetCustomizePluginEditingDelegates()
```

Границы Ctags · строки 95–95

```
95 Возвращает CustomizePluginEditingDelegates
```

<a id="sym-177408"></a>

## FPluginBrowserModule::HandleSpawnPluginBrowserTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 99 · prototype

```
TSharedRef<SDockTab> FPluginBrowserModule::HandleSpawnPluginBrowserTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0178.md#sym-177374)

Комментарий исходника

```
Called to spawn the plugin browser tab
```

<a id="sym-177409"></a>

## FPluginBrowserModule::HandleSpawnPluginCreatorTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 102 · prototype

```
TSharedRef<SDockTab> FPluginBrowserModule::HandleSpawnPluginCreatorTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0178.md#sym-177376)

Комментарий исходника

```
Called to spawn the plugin creator tab
```

<a id="sym-177410"></a>

## FPluginBrowserModule::HandleSpawnExternalDirectoriesTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 105 · prototype

```
TSharedRef<SDockTab> FPluginBrowserModule::HandleSpawnExternalDirectoriesTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0178.md#sym-177378)

Комментарий исходника

```
Called to spawn the external directories tab
```

<a id="sym-177411"></a>

## FPluginBrowserModule::OnMainFrameLoaded

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 108 · prototype

```
void FPluginBrowserModule::OnMainFrameLoaded(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-0178.md#sym-177379)

Комментарий исходника

```
Callback for the main frame finishing load
```

<a id="sym-177412"></a>

## FPluginBrowserModule::OnNewPluginsPopupSettingsClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 111 · prototype

```
void FPluginBrowserModule::OnNewPluginsPopupSettingsClicked()
```

[Разбор связанной реализации](symbols-0178.md#sym-177380)

Комментарий исходника

```
Callback for when the user selects to edit installed plugins
```

<a id="sym-177413"></a>

## FPluginBrowserModule::OnNewPluginsPopupDismissClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 114 · prototype

```
void FPluginBrowserModule::OnNewPluginsPopupDismissClicked()
```

[Разбор связанной реализации](symbols-0178.md#sym-177381)

Комментарий исходника

```
Callback for when the user selects to edit installed plugins
```

<a id="sym-177414"></a>

## FPluginBrowserModule::UpdatePreviousInstalledPlugins

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 117 · prototype

```
void FPluginBrowserModule::UpdatePreviousInstalledPlugins()
```

[Разбор связанной реализации](symbols-0178.md#sym-177382)

Комментарий исходника

```
Updates the user's config file with the list of installed plugins that they've seen.
```

<a id="sym-177415"></a>

## FPluginBrowserModule::AddContentBrowserMenuExtensions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 120 · prototype

```
void FPluginBrowserModule::AddContentBrowserMenuExtensions()
```

[Разбор связанной реализации](symbols-0178.md#sym-177359)

Комментарий исходника

```
Register menu extensions for the content browser
```

<a id="sym-177416"></a>

## FPluginBrowserModule::GenerateDefaultPluginTemplateDescriptions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginBrowserModule.h, строка 123 · prototype

```
void FPluginBrowserModule::GenerateDefaultPluginTemplateDescriptions()
```

[Разбор связанной реализации](symbols-0178.md#sym-177362)

Комментарий исходника

```
Generate Default Plugin Template Descriptions
```

<a id="sym-177417"></a>

## FPluginDescriptorEditor::OpenEditorWindow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginDescriptorEditor.cpp, строка 25 · function

```
void FPluginDescriptorEditor::OpenEditorWindow(TSharedRef<IPlugin> Plugin,TSharedPtr<SWidget> ParentWidget,FSimpleDelegate OnEditCommitted)
```

AST · строки 25–86

```
28 Объявляет — UPluginMetadataObject* MetadataObject = NewObject<UPluginMetadataObject>();
29 Записывает в MetadataObject->TargetIconPath значение Plugin->GetBaseDir() / TEXT("Resources/Icon128.png")
30 Вызывает MetadataObject->PopulateFromPlugin(Plugin)
31 Вызывает MetadataObject->AddToRoot()
34 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
36 Объявляет — FDetailsViewArgs DetailsViewArgs;
37 Записывает в DetailsViewArgs.bAllowSearch значение false
38 Записывает в DetailsViewArgs.bHideSelectionTip значение true
40 Объявляет — TSharedRef<IDetailsView> PropertyView = EditModule.CreateDetailView(DetailsViewArgs);
41 Вызывает PropertyView->SetObject(MetadataObject, true)
44 Объявляет — TSharedRef<SWindow> PropertiesWindow = SNew(SWindow) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(700.0f, 700.0f)) .Title(LOCTEXT("PluginMetadata", "Plugin Properties"));
51 Вызывает PropertiesWindow->SetContent( SNew(SBorder) .Padding(FMargin(8.0f, 8.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 10.0f, 5.0f, 5.0f)) [ SNew(STextBlock) .Font(FPluginStyle::Get()->GetFontStyle(TEXT("PluginMetadataNameFont"))) .Text(FText::FromString(Plugin->GetName())) ] + SVerticalBox::Slot() .Padding(5) [ PropertyView ] + SVerticalBox::Slot() .AutoHeight() .Padding(5) .HAlign(HAlign_Right) [ SNew(SButton) .ContentPadding(FMargin(20.0f, 2.0f)) .Text(LOCTEXT("OkButtonLabel", "Ok")) .OnClicked(FOnClicked::CreateStatic(&FPluginDescriptorEditor::OnEditPluginFinished, MetadataObject, TSharedPtr<IPlugin>(Plugin), OnEditCommitted, TWeakPtr<SWindow>(PropertiesWindow))) ] ] )
85 Вызывает FSlateApplication::Get().AddModalWindow(PropertiesWindow, ParentWidget)
```

<a id="sym-177418"></a>

## FPluginDescriptorEditor::OnEditPluginFinished

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginDescriptorEditor.cpp, строка 88 · function

```
FReply FPluginDescriptorEditor::OnEditPluginFinished(UPluginMetadataObject * MetadataObject,TSharedPtr<IPlugin> Plugin,FSimpleDelegate OnEditCommitted,TWeakPtr<SWindow> WeakWindow)
```

AST · строки 88–146

```
90 Объявляет — FPluginDescriptor OldDescriptor = Plugin->GetDescriptor();
92 Объявляет — bool bAutoSortPluginDependencies = false;
93 Если (GConfig && GConfig->GetBool(TEXT("PluginDescriptorSettings"), TEXT("bAutoSortPluginDependencies"), bAutoSortPluginDependencies, GEditorIni) && bAutoSortPluginDependencies)
97   Вызывает MetadataObject->SortDependencies()
101 Объявляет — FPluginDescriptor NewDescriptor = OldDescriptor;
102 Вызывает MetadataObject->CopyIntoDescriptor(NewDescriptor)
103 Вызывает MetadataObject->RemoveFromRoot()
106 Объявляет — TSharedPtr<SWindow> PropertiesWindow = WeakWindow.Pin();
107 Если (PropertiesWindow.IsValid())
109   Вызывает PropertiesWindow->RequestDestroyWindow()
113 Объявляет — FString OldText;
114 Вызывает OldDescriptor.Write(OldText)
115 Объявляет — FString NewText;
116 Вызывает NewDescriptor.Write(NewText)
117 Если (OldText.Compare(NewText, ESearchCase::CaseSensitive) != 0)
119   Объявляет — FString DescriptorFileName = Plugin->GetDescriptorFileName();
122   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
123   Если (SourceControlModule.IsEnabled())
125     Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("CheckOutPlugin", "Checking out plugin..."));
127     Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
128     Объявляет — TSharedPtr<ISourceControlState, ESPMode::ThreadSafe> SourceControlState = SourceControlProvider.GetState(DescriptorFileName, EStateCacheUsage::ForceUpdate);
129     Если (SourceControlState.IsValid() && SourceControlState->CanCheckout())
131       Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), DescriptorFileName)
136   Объявляет — FText FailReason;
137   Если (!Plugin->UpdateDescriptor(NewDescriptor, FailReason))
139     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailReason)
143 Вызывает OnEditCommitted.ExecuteIfBound()
145 Возвращает FReply::Handled()
```

<a id="sym-177419"></a>

## FPluginDescriptorEditor::OpenEditorWindow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginDescriptorEditor.h, строка 20 · prototype

```
void FPluginDescriptorEditor::OpenEditorWindow(TSharedRef<IPlugin> PluginToEdit,TSharedPtr<SWidget> ParentWidget,FSimpleDelegate OnEditCommitted)
```

[Разбор связанной реализации](symbols-0178.md#sym-177417)

<a id="sym-177420"></a>

## FPluginDescriptorEditor::OnEditPluginFinished

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginDescriptorEditor.h, строка 23 · prototype

```
FReply FPluginDescriptorEditor::OnEditPluginFinished(UPluginMetadataObject * MetadataObject,TSharedPtr<IPlugin> Plugin,FSimpleDelegate OnEditCommitted,TWeakPtr<SWindow> WeakWindow)
```

[Разбор связанной реализации](symbols-0178.md#sym-177418)

<a id="sym-177421"></a>

## FPluginReferenceMetadata::PopulateFromDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 17 · function

```
void FPluginReferenceMetadata::PopulateFromDescriptor(const FPluginReferenceDescriptor & InDescriptor)
```

AST · строки 17–23

```
19 Записывает в Name значение InDescriptor.Name
20 Записывает в bEnabled значение InDescriptor.bEnabled
21 Записывает в bOptional значение InDescriptor.bOptional
22 Записывает в bActivate значение InDescriptor.bActivate
```

<a id="sym-177422"></a>

## FPluginReferenceMetadata::CopyIntoDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 25 · function

```
void FPluginReferenceMetadata::CopyIntoDescriptor(FPluginReferenceDescriptor & OutDescriptor) const
```

AST · строки 25–31

```
27 Записывает в OutDescriptor.Name значение Name
28 Записывает в OutDescriptor.bEnabled значение bEnabled
29 Записывает в OutDescriptor.bOptional значение bOptional
30 Записывает в OutDescriptor.bActivate значение bActivate
```

<a id="sym-177423"></a>

## FPluginDisallowedMetadata::PopulateFromDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 33 · function

```
void FPluginDisallowedMetadata::PopulateFromDescriptor(const FPluginDisallowedDescriptor & InDescriptor)
```

AST · строки 33–37

```
35 Записывает в Name значение InDescriptor.Name
36 Записывает в Comment значение InDescriptor.Comment
```

<a id="sym-177424"></a>

## FPluginDisallowedMetadata::CopyIntoDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 39 · function

```
void FPluginDisallowedMetadata::CopyIntoDescriptor(FPluginDisallowedDescriptor & OutDescriptor) const
```

AST · строки 39–43

```
41 Записывает в OutDescriptor.Name значение Name
42 Записывает в OutDescriptor.Comment значение Comment
```

<a id="sym-177425"></a>

## UPluginMetadataObject::UPluginMetadataObject

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 45 · function

```
UPluginMetadataObject::UPluginMetadataObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-177426"></a>

## UPluginMetadataObject::SortDependencies

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 49 · function

```
void UPluginMetadataObject::SortDependencies()
```

AST · строки 49–59

```
51 Вызывает Plugins.StableSort([] (const FPluginReferenceMetadata& First, const FPluginReferenceMetadata& Second) { return First.Name < Second.Name; })
55 Вызывает DisallowedPlugins.StableSort([] (const FPluginDisallowedMetadata& First, const FPluginDisallowedMetadata& Second) { return First.Name < Second.Name; })
```

<a id="sym-177427"></a>

## UPluginMetadataObject::SortDependencies::__anon3a1e10920102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 52 · function

```
UPluginMetadataObject::SortDependencies::__anon3a1e10920102(const FPluginReferenceMetadata& First, const FPluginReferenceMetadata& Second)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает First.Name < Second.Name
```

<a id="sym-177428"></a>

## UPluginMetadataObject::SortDependencies::__anon3a1e10920202

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 56 · function

```
UPluginMetadataObject::SortDependencies::__anon3a1e10920202(const FPluginDisallowedMetadata& First, const FPluginDisallowedMetadata& Second)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает First.Name < Second.Name
```

<a id="sym-177429"></a>

## UPluginMetadataObject::PopulateFromPlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 61 · function

```
void UPluginMetadataObject::PopulateFromPlugin(TSharedPtr<IPlugin> InPlugin)
```

AST · строки 61–97

```
63 Записывает в SourcePlugin значение InPlugin
65 Объявляет — const FPluginDescriptor& InDescriptor = InPlugin->GetDescriptor();
66 Записывает в Version значение InDescriptor.Version
67 Записывает в VersionName значение InDescriptor.VersionName
68 Записывает в FriendlyName значение InDescriptor.FriendlyName
69 Записывает в Description значение InDescriptor.Description
70 Записывает в Category значение InDescriptor.Category
71 Записывает в CreatedBy значение InDescriptor.CreatedBy
72 Записывает в CreatedByURL значение InDescriptor.CreatedByURL
73 Записывает в DocsURL значение InDescriptor.DocsURL
74 Записывает в MarketplaceURL значение InDescriptor.MarketplaceURL
75 Записывает в SupportURL значение InDescriptor.SupportURL
76 Записывает в EditorCustomVirtualPath значение InDescriptor.EditorCustomVirtualPath
77 Записывает в bCanContainContent значение InDescriptor.bCanContainContent
78 Записывает в bIsBetaVersion значение InDescriptor.bIsBetaVersion
79 Записывает в bIsEnabledByDefault значение (InDescriptor.EnabledByDefault == EPluginEnabledByDefault::Enabled)
80 Записывает в bExplicitlyLoaded значение InDescriptor.bExplicitlyLoaded
81 Записывает в bIsSealed значение InDescriptor.bIsSealed
82 Записывает в bNoCode значение InDescriptor.bNoCode
84 Вызывает Plugins.Reset(InDescriptor.Plugins.Num())
85 Перебор — for (const FPluginReferenceDescriptor& PluginRefDesc : InDescriptor.Plugins)
87   Объявляет — FPluginReferenceMetadata& PluginRef = Plugins.AddDefaulted_GetRef();
88   Вызывает PluginRef.PopulateFromDescriptor(PluginRefDesc)
91 Вызывает DisallowedPlugins.Reset(InDescriptor.DisallowedPlugins.Num())
92 Перебор — for (const FPluginDisallowedDescriptor& PluginRefDesc : InDescriptor.DisallowedPlugins)
94   Объявляет — FPluginDisallowedMetadata& PluginRef = DisallowedPlugins.AddDefaulted_GetRef();
95   Вызывает PluginRef.PopulateFromDescriptor(PluginRefDesc)
```

<a id="sym-177430"></a>

## UPluginMetadataObject::CopyIntoDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 99 · function

```
void UPluginMetadataObject::CopyIntoDescriptor(FPluginDescriptor & OutDescriptor) const
```

AST · строки 99–163

```
101 Записывает в OutDescriptor.Version значение Version
102 Записывает в OutDescriptor.VersionName значение VersionName
103 Записывает в OutDescriptor.FriendlyName значение FriendlyName
104 Записывает в OutDescriptor.Description значение Description
105 Записывает в OutDescriptor.Category значение Category
106 Записывает в OutDescriptor.CreatedBy значение CreatedBy
107 Записывает в OutDescriptor.CreatedByURL значение CreatedByURL
108 Записывает в OutDescriptor.DocsURL значение DocsURL
109 Записывает в OutDescriptor.MarketplaceURL значение MarketplaceURL
110 Записывает в OutDescriptor.EditorCustomVirtualPath значение EditorCustomVirtualPath
111 Записывает в OutDescriptor.SupportURL значение SupportURL
112 Записывает в OutDescriptor.bCanContainContent значение bCanContainContent
113 Записывает в OutDescriptor.bIsBetaVersion значение bIsBetaVersion
114 Записывает в OutDescriptor.bIsSealed значение bIsSealed
115 Записывает в OutDescriptor.bNoCode значение bNoCode
117 Объявляет — TArray<FPluginReferenceDescriptor> NewPlugins;
118 Вызывает NewPlugins.Reserve(Plugins.Num())
120 Перебор — for (const FPluginReferenceMetadata& PluginRefMetadata : Plugins)
122   Если (PluginRefMetadata.Name.IsEmpty())
124     Переходит к следующей итерации — continue;
127   Объявляет — FPluginReferenceDescriptor& NewPluginRefDesc = NewPlugins.AddDefaulted_GetRef();
129   Если (FPluginReferenceDescriptor* OldPluginRefDesc = OutDescriptor.Plugins.FindByPredicate([&PluginRefMetadata](const FPluginReferenceDescriptor& Item) { return Item.Name == PluginRefMetadata.Name; }))
131     Записывает в NewPluginRefDesc значение *OldPluginRefDesc
132     Вызывает OldPluginRefDesc->Name.Empty()
135   Вызывает PluginRefMetadata.CopyIntoDescriptor(NewPluginRefDesc)
138 Записывает в OutDescriptor.Plugins значение MoveTemp(NewPlugins)
141 Объявляет — TArray<FPluginDisallowedDescriptor> NewDisallowedPlugins;
142 Вызывает NewDisallowedPlugins.Reserve(DisallowedPlugins.Num())
144 Перебор — for (const FPluginDisallowedMetadata& DisallowedRefMetadata : DisallowedPlugins)
146   Если (DisallowedRefMetadata.Name.IsEmpty())
148     Переходит к следующей итерации — continue;
151   Объявляет — FPluginDisallowedDescriptor& NewDisallowedRefDesc = NewDisallowedPlugins.AddDefaulted_GetRef();
152   Вызывает DisallowedRefMetadata.CopyIntoDescriptor(NewDisallowedRefDesc)
155 Записывает в OutDescriptor.DisallowedPlugins значение MoveTemp(NewDisallowedPlugins)
159 Перебор — for (const TSharedPtr<FPluginEditorExtension>& Extension : Extensions)
161   Вызывает Extension->CommitEdits(OutDescriptor)
```

<a id="sym-177431"></a>

## UPluginMetadataObject::CopyIntoDescriptor::__anon3a1e10920302

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 129 · function

```
UPluginMetadataObject::CopyIntoDescriptor::__anon3a1e10920302(const FPluginReferenceDescriptor& Item)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [&PluginRefMetadata]
129 Возвращает Item.Name == PluginRefMetadata.Name
```

<a id="sym-177432"></a>

## UPluginMetadataObject::GetAvailablePluginDependencies

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 165 · function

```
TArray<FString> UPluginMetadataObject::GetAvailablePluginDependencies() const
```

AST · строки 165–214

```
167 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
168 Объявляет — TArray<FString> Result;
169 Вызывает Result.Reserve(AllPlugins.Num())
171 Объявляет — const FString MyName = SourcePlugin.Pin()->GetName();
174 Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
176   Если (Plugin == SourcePlugin)
178     Переходит к следующей итерации — continue;
182   Если (Plugin->GetDescriptor().bIsSealed)
184     Переходит к следующей итерации — continue;
187   Объявляет — bool bDependencyDisallowed = false;
188   Перебор — for (const FPluginDisallowedDescriptor& DisallowedPlugin : Plugin->GetDescriptor().DisallowedPlugins)
190     Если (Plugin->GetName() == DisallowedPlugin.Name)
192       Записывает в bDependencyDisallowed значение true
193       Выходит из ближайшего цикла или switch — break;
197   Объявляет — bool bDependsOnMe = false;
198   Перебор — for (const FPluginReferenceDescriptor& Dependency : Plugin->GetDescriptor().Plugins)
200     Если (Dependency.Name == MyName)
202       Записывает в bDependsOnMe значение true
203       Выходит из ближайшего цикла или switch — break;
207   Если (!bDependsOnMe && !bDependencyDisallowed)
209     Вызывает Result.Add(Plugin->GetName())
213 Возвращает Result
```

<a id="sym-177433"></a>

## UPluginMetadataObject::GetDisallowedPluginsOptions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 216 · function

```
TArray<FString> UPluginMetadataObject::GetDisallowedPluginsOptions() const
```

AST · строки 216–233

```
218 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
219 Объявляет — TArray<FString> Result;
220 Вызывает Result.Reserve(AllPlugins.Num())
222 Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
224   Если (Plugin == SourcePlugin)
226     Переходит к следующей итерации — continue;
229   Вызывает Result.Add(Plugin->GetName())
232 Возвращает Result
```

<a id="sym-177434"></a>

## FPluginMetadataCustomization::MakeInstance

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 237 · function

```
TSharedRef<IDetailCustomization> FPluginMetadataCustomization::MakeInstance()
```

AST · строки 237–240

```
239 Возвращает MakeShareable(new FPluginMetadataCustomization())
```

<a id="sym-177435"></a>

## FPluginMetadataCustomization::CustomizeDetails

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.cpp, строка 242 · function

```
void FPluginMetadataCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 242–306

```
244 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
245 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
247 Если (Objects.Num() == 1 && Objects[0].IsValid())
249   Объявляет — UPluginMetadataObject* PluginMetadata = Cast<UPluginMetadataObject>(Objects[0].Get());
250   Вызывает check(PluginMetadata)
253   Вызывает PluginMetadata->Extensions.Reset()
254   Объявляет — FPluginEditingContext PluginEditingContext;
255   Записывает в PluginEditingContext.PluginBeingEdited значение PluginMetadata->SourcePlugin.Pin()
256   Перебор — for (const auto& KVP : FPluginBrowserModule::Get().GetCustomizePluginEditingDelegates())
258     Объявляет — TSharedPtr<FPluginEditorExtension> Extension = KVP.Key.Execute(PluginEditingContext, DetailBuilder);
259     Если (Extension.IsValid())
261       Вызывает PluginMetadata->Extensions.Add(Extension)
265   Если (PluginMetadata->TargetIconPath.Len() > 0)
268     Объявляет — FString CurrentIconPath = PluginMetadata->TargetIconPath;
269     Если (!FPaths::FileExists(CurrentIconPath))
271       Записывает в CurrentIconPath значение IPluginManager::Get().FindPlugin(TEXT("PluginBrowser"))->GetBaseDir() / TEXT("Resources") / TEXT("DefaultIcon128.png")
275     Объявляет — IDetailCategoryBuilder& ImageCategory = DetailBuilder.EditCategory(TEXT("Icon"));
276     Объявляет — const FText IconDesc(NSLOCTEXT("PluginBrowser", "PluginIcon", "Icon"));
277     Операция — ImageCategory.AddCustomRow(IconDesc) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(IconDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, CurrentIconPath, PluginMetadata->TargetIconPath) .FileDescription(IconDesc) .RequiredSize(FIntPoint(128, 128)) ] ]
```

<a id="sym-177436"></a>

## FPluginReferenceMetadata::PopulateFromDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 43 · prototype

```
void FPluginReferenceMetadata::PopulateFromDescriptor(const FPluginReferenceDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0178.md#sym-177421)

Комментарий исходника

```
Populate the fields of this object from an existing descriptor.
```

<a id="sym-177437"></a>

## FPluginReferenceMetadata::CopyIntoDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 48 · prototype

```
void FPluginReferenceMetadata::CopyIntoDescriptor(FPluginReferenceDescriptor & OutDescriptor) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177422)

Комментарий исходника

```
Copy the metadata fields into a plugin descriptor.
```

<a id="sym-177438"></a>

## FPluginDisallowedMetadata::PopulateFromDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 67 · prototype

```
void FPluginDisallowedMetadata::PopulateFromDescriptor(const FPluginDisallowedDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0178.md#sym-177423)

Комментарий исходника

```
Populate the fields of this object from an existing descriptor.
```

<a id="sym-177439"></a>

## FPluginDisallowedMetadata::CopyIntoDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 72 · prototype

```
void FPluginDisallowedMetadata::CopyIntoDescriptor(FPluginDisallowedDescriptor & OutDescriptor) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177424)

Комментарий исходника

```
Copy the metadata fields into a plugin descriptor.
```

<a id="sym-177440"></a>

## UPluginMetadataObject::UPluginMetadataObject

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 85 · prototype

```
UPluginMetadataObject::UPluginMetadataObject(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0178.md#sym-177425)

Комментарий исходника

```
Default constructor
```

<a id="sym-177441"></a>

## UPluginMetadataObject::SortDependencies

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 176 · prototype

```
void UPluginMetadataObject::SortDependencies()
```

[Разбор связанной реализации](symbols-0178.md#sym-177426)

Комментарий исходника

```
Sort the plugins and disallowed plugins references in ascending name order
```

<a id="sym-177442"></a>

## UPluginMetadataObject::PopulateFromPlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 181 · prototype

```
void UPluginMetadataObject::PopulateFromPlugin(TSharedPtr<IPlugin> InPlugin)
```

[Разбор связанной реализации](symbols-0178.md#sym-177429)

Комментарий исходника

```
Populate the fields of this object from an existing descriptor.
```

<a id="sym-177443"></a>

## UPluginMetadataObject::CopyIntoDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 186 · prototype

```
void UPluginMetadataObject::CopyIntoDescriptor(FPluginDescriptor & OutDescriptor) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177430)

Комментарий исходника

```
Copy the metadata fields into a plugin descriptor.
```

<a id="sym-177444"></a>

## UPluginMetadataObject::GetAvailablePluginDependencies

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 189 · prototype

```
TArray<FString> UPluginMetadataObject::GetAvailablePluginDependencies() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177432)

<a id="sym-177445"></a>

## UPluginMetadataObject::GetDisallowedPluginsOptions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 192 · prototype

```
TArray<FString> UPluginMetadataObject::GetDisallowedPluginsOptions() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177433)

<a id="sym-177446"></a>

## FPluginMetadataCustomization::MakeInstance

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 201 · prototype

```
TSharedRef<IDetailCustomization> FPluginMetadataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0178.md#sym-177434)

<a id="sym-177447"></a>

## FPluginMetadataCustomization::CustomizeDetails

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginMetadataObject.h, строка 202 · prototype

```
void FPluginMetadataCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0178.md#sym-177435)

<a id="sym-177448"></a>

## FPluginStyle::InContent

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.cpp, строка 21 · function

```
FString FPluginStyle::InContent(const FString & RelativePath,const TCHAR * Extension)
```

AST · строки 21–25

```
23 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("PluginBrowser"))->GetContentDir();
24 Возвращает ( ContentDir / RelativePath ) + Extension
```

<a id="sym-177449"></a>

## FPluginStyle::Get

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.cpp, строка 28 · function

```
TSharedPtr<class ISlateStyle> FPluginStyle::Get()
```

AST · строки 28–28

```
28 Возвращает StyleSet
```

<a id="sym-177450"></a>

## FPluginStyle::Initialize

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.cpp, строка 30 · function

```
void FPluginStyle::Initialize()
```

AST · строки 30–183

```
33 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
34 Объявляет — const FVector2D Icon9x19(9.0f, 19.0f);
35 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
36 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
37 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
38 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
39 Объявляет — const FVector2D Icon22x22(22.0f, 22.0f);
40 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
41 Объявляет — const FVector2D Icon27x31(27.0f, 31.0f);
42 Объявляет — const FVector2D Icon26x26(26.0f, 26.0f);
43 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
44 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
45 Объявляет — const FVector2D Icon75x82(75.0f, 82.0f);
46 Объявляет — const FVector2D Icon360x32(360.0f, 32.0f);
47 Объявляет — const FVector2D Icon171x39(171.0f, 39.0f);
48 Объявляет — const FVector2D Icon170x50(170.0f, 50.0f);
49 Объявляет — const FVector2D Icon267x140(170.0f, 50.0f);
52 Если ( StyleSet.IsValid() )
54   Завершает вызов без значения
57 Записывает в StyleSet значение MakeShareable( new FSlateStyleSet("PluginStyle") )
58 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
61 Объявляет — const FTextBlockStyle NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
62 Объявляет — const FTextBlockStyle ButtonText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText");
63 Объявляет — FTextBlockStyle LargeText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Text.Large");
65 Вызывает StyleSet->Set( "Plugins.TabIcon", new IMAGE_BRUSH_SVG( "Plugins", Icon16x16 ) )
66 Вызывает StyleSet->Set( "Plugins.BreadcrumbArrow", new IMAGE_BRUSH( "SmallArrowRight", Icon10x10 ) )
67 Вызывает StyleSet->Set( "Plugins.ListBorder", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.0f))
68 Вызывает StyleSet->Set( "Plugins.RestartWarningBorder", new FSlateRoundedBoxBrush(FStyleColors::Panel , 5.0f, FStyleColors::Warning, 1.0f))
70 Объявляет — FTextBlockStyle WarningText = FTextBlockStyle(NormalText) .SetColorAndOpacity(FStyleColors::White);
73 Вызывает StyleSet->Set("Plugins.WarningText", WarningText)
76 Объявляет — const float IconSize = 16.0f;
77 Объявляет — const float PaddingAmount = 2.0f;
79 Вызывает StyleSet->Set( "CategoryTreeItem.IconSize", IconSize )
80 Вызывает StyleSet->Set( "CategoryTreeItem.PaddingAmount", PaddingAmount )
82 Вызывает StyleSet->Set( "CategoryTreeItem.BuiltIn", new IMAGE_BRUSH( "icon_plugins_builtin_20x", Icon20x20 ) )
83 Вызывает StyleSet->Set( "CategoryTreeItem.Installed", new IMAGE_BRUSH( "icon_plugins_installed_20x", Icon20x20 ) )
84 Вызывает StyleSet->Set( "CategoryTreeItem.LeafItemWithPlugin", new IMAGE_BRUSH( "hiererchy_16x", Icon12x12 ) )
85 Вызывает StyleSet->Set( "CategoryTreeItem.ExpandedCategory", new IMAGE_BRUSH( "FolderOpen", FVector2D(18, 16) ) )
86 Вызывает StyleSet->Set( "CategoryTreeItem.Category", new IMAGE_BRUSH( "FolderClosed", FVector2D(18, 16) ) )
89 Объявляет — const float ExtraTopPadding = 12.f;
90 Объявляет — const float ExtraBottomPadding = 8.f;
91 Объявляет — const float AllPluginsExtraTopPadding = 9.f;
92 Объявляет — const float AllPluginsExtraBottomPadding = 7.f;
94 Вызывает StyleSet->Set( "CategoryTreeItem.Root.BackgroundBrush", new FSlateNoResource )
95 Вызывает StyleSet->Set( "CategoryTreeItem.Root.BackgroundPadding", FMargin( PaddingAmount, PaddingAmount + ExtraTopPadding, PaddingAmount, PaddingAmount + ExtraBottomPadding) )
96 Вызывает StyleSet->Set("CategoryTreeItem.Root.AllPluginsBackgroundPadding", FMargin(PaddingAmount, PaddingAmount + AllPluginsExtraTopPadding, PaddingAmount, PaddingAmount + AllPluginsExtraBottomPadding))
98 Объявляет — FTextBlockStyle Text = FTextBlockStyle(ButtonText);
99 Записывает в Text.ColorAndOpacity значение FStyleColors::Foreground
100 Записывает в Text.TransformPolicy значение ETextTransformPolicy::ToUpper
101 Вызывает StyleSet->Set( "CategoryTreeItem.Root.Text", Text )
104 Объявляет — FTextBlockStyle RootPluginCountText = FTextBlockStyle( NormalText );
105 Вызывает StyleSet->Set( "CategoryTreeItem.Root.PluginCountText", RootPluginCountText)
108 Вызывает StyleSet->Set( "CategoryTreeItem.BackgroundBrush", new FSlateNoResource )
109 Вызывает StyleSet->Set( "CategoryTreeItem.BackgroundPadding", FMargin( PaddingAmount ) )
112 Объявляет — FTextBlockStyle CategoryText = FTextBlockStyle( NormalText );
113 Записывает в CategoryText.ColorAndOpacity значение FStyleColors::Foreground
114 Вызывает StyleSet->Set( "CategoryTreeItem.Text", CategoryText)
116 Объявляет — FTextBlockStyle PluginCountText = FTextBlockStyle( NormalText );
117 Вызывает StyleSet->Set( "CategoryTreeItem.PluginCountText", PluginCountText )
121 Вызывает StyleSet->Set("PluginTile.RestrictedBorderImage", new FSlateRoundedBoxBrush(FStyleColors::AccentRed, 8.f))
122 Вызывает StyleSet->Set("PluginTile.BetaBorderImage", new FSlateRoundedBoxBrush(FStyleColors::AccentOrange.GetSpecifiedColor().CopyWithNewOpacity(0.8f), 8.f))
123 Вызывает StyleSet->Set("PluginTile.ExperimentalBorderImage", new FSlateRoundedBoxBrush(FStyleColors::AccentPurple, 8.f))
124 Вызывает StyleSet->Set("PluginTile.NewLabelBorderImage", new FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().CopyWithNewOpacity(0.8f), 8.f))
125 Вызывает StyleSet->Set("PluginTile.BorderImage", new FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f))
126 Вызывает StyleSet->Set("PluginTile.ThumbnailBorderImage", new FSlateRoundedBoxBrush(FStyleColors::Panel, 4.0f))
128 Вызывает StyleSet->Set( "PluginTile.Padding", PaddingAmount )
130 Объявляет — const float HorizontalTilePadding = 8.0f;
131 Вызывает StyleSet->Set("PluginTile.HorizontalTilePadding", HorizontalTilePadding)
133 Объявляет — const float VerticalTilePadding = 4.0f;
134 Вызывает StyleSet->Set("PluginTile.VerticalTilePadding", VerticalTilePadding)
136 Объявляет — const float ThumbnailImageSize = 69.0f;
137 Вызывает StyleSet->Set( "PluginTile.ThumbnailImageSize", ThumbnailImageSize )
139 Объявляет — FString ThumbnailImageFallBack = IPluginManager::Get().FindPlugin(TEXT("PluginBrowser"))->GetBaseDir() / TEXT("Resources/DefaultIcon128.png");
140 Вызывает StyleSet->Set( "PluginTile.ThumbnailImageFallBack", new FSlateImageBrush(ThumbnailImageFallBack, CoreStyleConstants::Icon128x128) )
142 Вызывает StyleSet->Set( "PluginTile.BackgroundBrush", new FSlateNoResource )
143 Вызывает StyleSet->Set( "PluginTile.BackgroundPadding", FMargin( PaddingAmount ) )
145 Объявляет — FTextBlockStyle NameText = FTextBlockStyle( LargeText ) .SetColorAndOpacity( FStyleColors::White );
147 Вызывает StyleSet->Set( "PluginTile.NameText", NameText )
149 Объявляет — FTextBlockStyle DescriptionText = FTextBlockStyle(NormalText) .SetColorAndOpacity( FStyleColors::Foreground );
151 Вызывает StyleSet->Set("PluginTile.DescriptionText", DescriptionText)
154 Объявляет — FTextBlockStyle BetaText = FTextBlockStyle( NormalText ) .SetColorAndOpacity( FStyleColors::White );
156 Вызывает StyleSet->Set( "PluginTile.BetaText", BetaText )
159 Объявляет — FTextBlockStyle VersionNumberText = FTextBlockStyle(LargeText) .SetColorAndOpacity(FStyleColors::Foreground);
161 Вызывает StyleSet->Set( "PluginTile.VersionNumberText", VersionNumberText )
163 Объявляет — FTextBlockStyle NewLabelText = FTextBlockStyle( NormalText ) .SetColorAndOpacity( FLinearColor( 0.05f, 0.05f, 0.05f ) );
165 Вызывает StyleSet->Set( "PluginTile.NewLabelText", NewLabelText )
167 Вызывает StyleSet->Set( "PluginTile.BetaWarning", new IMAGE_BRUSH( "icon_plugins_betawarn_14px", FVector2D(14, 14) ) )
170 Вызывает StyleSet->Set("PluginMetadataNameFont", DEFAULT_FONT("Bold", 18))
173 Объявляет — const FButtonStyle& BaseButtonStyle = FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FButtonStyle>("Button");
174 Вызывает StyleSet->Set("PluginPath.BrowseButton", FButtonStyle(BaseButtonStyle) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f, FStyleColors::Secondary, 2.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f, FStyleColors::Hover, 2.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Header, 2.0f)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1)))
182 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-177451"></a>

## FPluginStyle::Shutdown

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.cpp, строка 185 · function

```
void FPluginStyle::Shutdown()
```

AST · строки 185–193

```
187 Если ( StyleSet.IsValid() )
189   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
190   Вызывает ensure( StyleSet.IsUnique() )
191   Вызывает StyleSet.Reset()
```

<a id="sym-177452"></a>

## FPluginStyle::Initialize

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.h, строка 11 · prototype

```
void FPluginStyle::Initialize()
```

[Разбор связанной реализации](symbols-0178.md#sym-177450)

<a id="sym-177453"></a>

## FPluginStyle::Shutdown

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.h, строка 12 · prototype

```
void FPluginStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0178.md#sym-177451)

<a id="sym-177454"></a>

## FPluginStyle::Get

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FPluginStyle::Get()
```

[Разбор связанной реализации](symbols-0178.md#sym-177449)

<a id="sym-177455"></a>

## FPluginStyle::InContent

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/PluginStyle.h, строка 18 · prototype

```
FString FPluginStyle::InContent(const FString & RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-0178.md#sym-177448)

<a id="sym-177456"></a>

## SFilePathBlock::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.cpp, строка 13 · function

```
void SFilePathBlock::Construct(const FArguments & InArgs)
```

AST · строки 13–89

```
15 Объявляет — FText BrowseForFolderToolTipText;
17 Объявляет — const bool bReadOnlyFolderPath = InArgs._ReadOnlyFolderPath;
19 Если (bReadOnlyFolderPath)
21   Записывает в BrowseForFolderToolTipText значение LOCTEXT("BrowseForFolderDisabled", "You cannot modify this location")
23 Иначе
25   Записывает в BrowseForFolderToolTipText значение LOCTEXT("BrowseForFolder", "Browse for a folder")
28 Объявляет — const float DesiredWidth = 700.0f;
29 Объявляет — const float DesiredRatioForPath = 2.0f;
31 Объявляет — const float DerivedMinWidthForPath = DesiredWidth * DesiredRatioForPath / (DesiredRatioForPath + 1.0f);
32 Объявляет — const float DerivedMinWidthForName = DesiredWidth - DerivedMinWidthForPath;
34 Операция — ChildSlot [ SNew(SHorizontalBox) // Folder input +SHorizontalBox::Slot() .FillWidth(DesiredRatioForPath) [ SNew(SBox) .MinDesiredWidth(DerivedMinWidthForPath) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(FolderPathTextBox, SEditableTextBox) .Text(InArgs._FolderPath) // Large right hand padding to make room for the browse button .Padding(FMargin(5.f, 3.f, 25.f, 3.f)) .OnTextChanged(InArgs._OnFolderChanged) .OnTextCommitted(InArgs._OnFolderCommitted) .IsReadOnly(bReadOnlyFolderPath) .HintText(LOCTEXT("Folder", "Folder")) .ForegroundColor(FSlateColor::UseForeground()) ] + SOverlay::Slot() .HAlign(HAlign_Right) .Padding(1) [ SNew(SButton) .ButtonStyle(FPluginStyle::Get(), "PluginPath.BrowseButton") .OnClicked(InArgs._OnBrowseForFolder) .ContentPadding(0) .ToolTipText(BrowseForFolderToolTipText) .Text(LOCTEXT("...", "...")) .IsEnabled(!bReadOnlyFolderPath) ] ] ] // Name input + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(DerivedMinWidthForName) [ SAssignNew(NameTextBox, SEditableTextBox) .Text(InArgs._Name) .Padding(FMargin(5.f, 3.f)) .HintText(InArgs._NameHint) .OnTextChanged(InArgs._OnNameChanged) .OnTextCommitted(InArgs._OnNameCommitted) ] ] ]
```

<a id="sym-177457"></a>

## SFilePathBlock::SetFolderPathError

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.cpp, строка 91 · function

```
void SFilePathBlock::SetFolderPathError(const FText & ErrorText)
```

AST · строки 91–97

```
93 Если (FolderPathTextBox.IsValid())
95   Вызывает FolderPathTextBox->SetError(ErrorText)
```

<a id="sym-177458"></a>

## SFilePathBlock::SetNameError

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.cpp, строка 99 · function

```
void SFilePathBlock::SetNameError(const FText & ErrorText)
```

AST · строки 99–105

```
101 Если (NameTextBox.IsValid())
103   Вызывает NameTextBox->SetError(ErrorText)
```

<a id="sym-177459"></a>

## SFilePathBlock::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.h, строка 20 · function

```
SFilePathBlock::SLATE_BEGIN_ARGS(SFilePathBlock)
```

AST · строки 20–22

```
21 Инициализирует — : _ReadOnlyFolderPath(false)
22 Пустое тело функции.
```

<a id="sym-177460"></a>

## SFilePathBlock::SLATE_ATTRIBUTE

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.h, строка 24 · prototype

```
SFilePathBlock::SLATE_ATTRIBUTE(FText,FolderPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Attribute specifying the text to display in the folder input
```

<a id="sym-177461"></a>

## SFilePathBlock::SetFolderPathError

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.h, строка 51 · prototype

```
void SFilePathBlock::SetFolderPathError(const FText & ErrorText)
```

[Разбор связанной реализации](symbols-0178.md#sym-177457)

<a id="sym-177462"></a>

## SFilePathBlock::SetNameError

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SFilePathBlock.h, строка 52 · prototype

```
void SFilePathBlock::SetNameError(const FText & ErrorText)
```

[Разбор связанной реализации](symbols-0178.md#sym-177458)

<a id="sym-177463"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogPluginWizard)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-177464"></a>

## IsContentOnlyProject

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 47 · function

```
bool IsContentOnlyProject()
```

AST · строки 47–51

```
49 Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
50 Возвращает CurrentProject == nullptr || CurrentProject->Modules.Num() == 0 || !FGameProjectGenerationModule::Get().ProjectHasCodeFiles()
```

<a id="sym-177465"></a>

## SNewPluginWizard::SNewPluginWizard

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 53 · function

```
SNewPluginWizard::SNewPluginWizard()
```

AST · строки 53–63

```
54 Инициализирует — : bIsPluginPathValid(false) , bIsPluginNameValid(false) , bIsSelectedPathInEngine(false) , bIsWaitingForAssetDiscoveryToFinish(false)
59 Записывает в AbsoluteGamePluginPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::ProjectPluginsDir())
60 Вызывает FPaths::MakePlatformFilename(AbsoluteGamePluginPath)
61 Записывает в AbsoluteEnginePluginPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::EnginePluginsDir())
62 Вызывает FPaths::MakePlatformFilename(AbsoluteEnginePluginPath)
```

<a id="sym-177466"></a>

## SNewPluginWizard::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 65 · function

```
void SNewPluginWizard::Construct(const FArguments & Args,TSharedPtr<SDockTab> InOwnerTab,TSharedPtr<IPluginWizardDefinition> InPluginWizardDefinition)
```

AST · строки 65–297

```
67 Записывает в OwnerTab значение InOwnerTab
69 Записывает в PluginWizardDefinition значение InPluginWizardDefinition
72 Записывает в DescriptorData значение NewObject<UNewPluginDescriptorData>()
73 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
74 Объявляет — FDetailsViewArgs DetailsViewArgs;
76 Записывает в DetailsViewArgs.bAllowSearch значение false
77 Записывает в DetailsViewArgs.bShowOptions значение false
78 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
79 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
80 Записывает в DetailsViewArgs.bShowObjectLabel значение false
81 Записывает в DetailsViewArgs.bHideSelectionTip значение true
83 Объявляет — TSharedPtr<IDetailsView> DescriptorDetailView = EditModule.CreateDetailView(DetailsViewArgs);
85 Записывает в PythonOptionsData значение NewObject<UNewPluginPythonOptionsData>()
86 Объявляет — TSharedPtr<IDetailsView> PythonOptionsDetailView = EditModule.CreateDetailView(DetailsViewArgs);
88 Если ( !PluginWizardDefinition.IsValid() )
90   Записывает в PluginWizardDefinition значение MakeShared<FDefaultPluginWizardDefinition>(IsContentOnlyProject())
92 Вызывает check(PluginWizardDefinition.IsValid())
95 Вызывает PluginWizardDefinition->ClearTemplateSelection()
97 Объявляет — IPluginWizardDefinition* WizardDef = PluginWizardDefinition.Get();
100 Если (PluginWizardDefinition->IsMod())
102   Записывает в AbsoluteGamePluginPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::ProjectModsDir())
103   Вызывает FPaths::MakePlatformFilename(AbsoluteGamePluginPath)
106 Записывает в LastBrowsePath значение AbsoluteGamePluginPath
107 Записывает в PluginFolderPath значение AbsoluteGamePluginPath
108 Записывает в bIsPluginPathValid значение true
111 Вызывает GenerateListViewWidget()
112 Вызывает check(ListView.IsValid())
114 Объявляет — TSharedPtr<SWidget> HeaderWidget = PluginWizardDefinition->GetCustomHeaderWidget();
115 Объявляет — FText PluginNameTextHint = PluginWizardDefinition->IsMod() ? LOCTEXT("ModNameTextHint", "Mod Name") : LOCTEXT("PluginNameTextHint", "Plugin Name");
117 Объявляет — const FMargin PaddingAmount(5.0f);
119 Объявляет — TSharedRef<SVerticalBox> MainContent = SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(PaddingAmount) .AutoHeight() [ SNew(SHorizontalBox) // Custom header widget display + SHorizontalBox::Slot() .AutoWidth() .Padding(PaddingAmount) [ HeaderWidget.IsValid() ? HeaderWidget.ToSharedRef() : SNullWidget::NullWidget ] // Instructions + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(PaddingAmount) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(PaddingAmount) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew(STextBlock) .Text(WizardDef, &IPluginWizardDefinition::GetInstructions) .AutoWrapText(true) ] ] ] +SVerticalBox::Slot() .Padding(PaddingAmount) [ // main list of plugins ListView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .Padding(PaddingAmount) .HAlign(HAlign_Center) [ SAssignNew(FilePathBlock, SFilePathBlock) .OnBrowseForFolder(this, &SNewPluginWizard::OnBrowseButtonClicked) .FolderPath(this, &SNewPluginWizard::GetPluginDestinationPath) .Name(this, &SNewPluginWizard::GetCurrentPluginName) .NameHint(PluginNameTextHint) .OnFolderChanged(this, &SNewPluginWizard::OnFolderPathTextChanged) .OnNameChanged(this, &SNewPluginWizard::OnPluginNameTextChanged) ];
174 Если (DescriptorData.IsValid() && DescriptorDetailView.IsValid())
176   Вызывает DescriptorDetailView->SetObject(DescriptorData.Get())
178   Операция — MainContent->AddSlot() .AutoHeight() .Padding(PaddingAmount) [ DescriptorDetailView.ToSharedRef() ]
187 Если (PythonOptionsData.IsValid() && PythonOptionsDetailView.IsValid())
189   Вызывает PythonOptionsDetailView->SetObject(PythonOptionsData.Get())
191   Операция — MainContent->AddSlot() .AutoHeight() .Padding(PaddingAmount) [ SNew(SBox) .Visibility_Lambda([this]() { FPluginTemplateDescription* Template = PluginWizardDefinition->GetSelectedTemplate().Get(); return ((Template != nullptr) && !Template->PostCreatePythonScriptPath.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed; }) [ PythonOptionsDetailView.ToSharedRef() ] ]
207 Операция — MainContent->AddSlot() .AutoHeight() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(PaddingAmount) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SNewPluginWizard::OnEnginePluginCheckboxChanged) .IsChecked(this, &SNewPluginWizard::IsEnginePlugin) .Visibility_Lambda([this]() { FPluginTemplateDescription* Template = PluginWizardDefinition->GetSelectedTemplate().Get(); return ((Template != nullptr) && Template->bCanBePlacedInEngine) ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText(LOCTEXT("EnginePluginButtonToolTip", "Toggles whether this plugin will be created in the current project or the engine directory.")) .Content() [ SNew(STextBlock) .Text(LOCTEXT("EnginePluginCheckbox", "Is Engine Plugin")) ] ] ]
232 Если (PluginWizardDefinition->CanShowOnStartup())
234   Операция — MainContent->AddSlot() .AutoHeight() .Padding(PaddingAmount) [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(WizardDef, &IPluginWizardDefinition::OnShowOnStartupCheckboxChanged) .IsChecked(WizardDef, &IPluginWizardDefinition::GetShowOnStartupCheckBoxState) .ToolTipText(LOCTEXT("ShowOnStartupToolTip", "Toggles whether this wizard will show when the editor is launched.")) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ShowOnStartupCheckbox", "Show on Startup")) ] ] ]
256 Операция — MainContent->AddSlot() .AutoHeight() .Padding(PaddingAmount) [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(ShowPluginContentDirectoryCheckBox, SCheckBox) .IsChecked(ECheckBoxState::Checked) .Visibility_Lambda([this]() { FPluginTemplateDescription* Template = PluginWizardDefinition->GetSelectedTemplate().Get(); return ((Template != nullptr) && Template->bCanContainContent) ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText(LOCTEXT("ShowPluginContentDirectoryToolTip", "Shows the content directory after creation.")) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ShowPluginContentDirectoryText", "Show Content Directory")) ] ] ]
280 Объявляет — FText CreateButtonLabel = PluginWizardDefinition->IsMod() ? LOCTEXT("CreateModButtonLabel", "Create Mod") : LOCTEXT("CreatePluginButtonLabel", "Create Plugin");
282 Операция — MainContent->AddSlot() .AutoHeight() .Padding(10) .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .IsEnabled(this, &SNewPluginWizard::CanCreatePlugin) .Text(CreateButtonLabel) .OnClicked(this, &SNewPluginWizard::OnCreatePluginClicked) ]
293 Операция — ChildSlot [ MainContent ]
```

<a id="sym-177467"></a>

## SNewPluginWizard::Construct::__anon14c2f7080102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 197 · function

```
SNewPluginWizard::Construct::__anon14c2f7080102()
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — [this]
198 Объявляет — FPluginTemplateDescription* Template = PluginWizardDefinition->GetSelectedTemplate().Get();
199 Возвращает ((Template != nullptr) && !Template->PostCreatePythonScriptPath.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-177468"></a>

## SNewPluginWizard::Construct::__anon14c2f7080202

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 219 · function

```
SNewPluginWizard::Construct::__anon14c2f7080202()
```

Лямбда AST · строки 219–222

```
218 Захват лямбды — [this]
220 Объявляет — FPluginTemplateDescription* Template = PluginWizardDefinition->GetSelectedTemplate().Get();
221 Возвращает ((Template != nullptr) && Template->bCanBePlacedInEngine) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-177469"></a>

## SNewPluginWizard::Construct::__anon14c2f7080302

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 267 · function

```
SNewPluginWizard::Construct::__anon14c2f7080302()
```

Лямбда AST · строки 267–270

```
266 Захват лямбды — [this]
268 Объявляет — FPluginTemplateDescription* Template = PluginWizardDefinition->GetSelectedTemplate().Get();
269 Возвращает ((Template != nullptr) && Template->bCanContainContent) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-177470"></a>

## SNewPluginWizard::GenerateListViewWidget

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 299 · function

```
void SNewPluginWizard::GenerateListViewWidget()
```

AST · строки 299–309

```
302 Объявляет — const TArray<TSharedRef<FPluginTemplateDescription>>& TemplateSource = PluginWizardDefinition->GetTemplatesSource();
304 Записывает в ListView значение SNew(SListView<TSharedRef<FPluginTemplateDescription>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&TemplateSource) .OnGenerateRow(this, &SNewPluginWizard::OnGenerateTemplateRow) .OnSelectionChanged(this, &SNewPluginWizard::OnTemplateSelectionChanged)
```

<a id="sym-177471"></a>

## SNewPluginWizard::GeneratePluginTemplateDynamicBrush

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 311 · function

```
void SNewPluginWizard::GeneratePluginTemplateDynamicBrush(TSharedRef<FPluginTemplateDescription> InItem)
```

AST · строки 311–326

```
313 Если ( !InItem->PluginIconDynamicImageBrush.IsValid() )
316   Объявляет — FString Icon128FilePath;
317   Вызывает PluginWizardDefinition->GetTemplateIconPath(InItem, Icon128FilePath)
319   Объявляет — const FName BrushName(*Icon128FilePath);
320   Объявляет — const FIntPoint Size = FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(BrushName);
321   Если ((Size.X > 0) && (Size.Y > 0))
323     Записывает в InItem->PluginIconDynamicImageBrush значение MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(Size.X, Size.Y)))
```

<a id="sym-177472"></a>

## SNewPluginWizard::OnGenerateTemplateTile

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 328 · function

```
TSharedRef<ITableRow> SNewPluginWizard::OnGenerateTemplateTile(TSharedRef<FPluginTemplateDescription> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 328–385

```
330 Объявляет — const float PaddingAmount = FPluginStyle::Get()->GetFloat("PluginTile.Padding");
331 Объявляет — const float ThumbnailImageSize = FPluginStyle::Get()->GetFloat("PluginTile.ThumbnailImageSize");
333 Вызывает GeneratePluginTemplateDynamicBrush(InItem)
335 Возвращает SNew(STableRow< TSharedRef<FPluginTemplateDescription> >, OwnerTable) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(PaddingAmount) .ToolTipText(InItem->Description) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(PaddingAmount) [ SNew(SVerticalBox) // Template thumbnail image + SVerticalBox::Slot() .Padding(PaddingAmount) .AutoHeight() [ SNew(SBox) .WidthOverride(ThumbnailImageSize) .HeightOverride(ThumbnailImageSize) [ SNew(SImage) .Image(InItem->PluginIconDynamicImageBrush.IsValid() ? InItem->PluginIconDynamicImageBrush.Get() : nullptr) ] ] // Template name + SVerticalBox::Slot() .Padding(PaddingAmount) .FillHeight(1.0) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PaddingAmount) .HAlign(HAlign_Center) .FillWidth(1.0) [ SNew(STextBlock) .Text(InItem->Name) .TextStyle(FPluginStyle::Get(), "PluginTile.DescriptionText") .AutoWrapText(true) .Justification(ETextJustify::Center) ] ] ] ] ]
```

<a id="sym-177473"></a>

## SNewPluginWizard::OnGenerateTemplateRow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 387 · function

```
TSharedRef<ITableRow> SNewPluginWizard::OnGenerateTemplateRow(TSharedRef<FPluginTemplateDescription> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 387–450

```
389 Объявляет — const float PaddingAmount = FPluginStyle::Get()->GetFloat("PluginTile.Padding");
390 Объявляет — const float ThumbnailImageSize = FPluginStyle::Get()->GetFloat("PluginTile.ThumbnailImageSize");
391 Объявляет — const bool bTemplateEnabled = InItem->bSupportsContentOnlyProjects || !IsContentOnlyProject();
393 Вызывает GeneratePluginTemplateDynamicBrush(InItem)
395 Возвращает SNew(STableRow< TSharedRef<FPluginTemplateDescription> >, OwnerTable) .IsEnabled(bTemplateEnabled) .ToolTipText_Lambda([bTemplateEnabled] { return !bTemplateEnabled ? LOCTEXT("TemplateDisabled", "This template is not available in Blueprint-only projects.") : FText::GetEmpty(); }) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(PaddingAmount) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(PaddingAmount) [ SNew(SHorizontalBox) // Template thumbnail image + SHorizontalBox::Slot() .Padding(PaddingAmount) .AutoWidth() [ SNew(SBox) .WidthOverride(ThumbnailImageSize) .HeightOverride(ThumbnailImageSize) [ SNew(SImage) .Image(InItem->PluginIconDynamicImageBrush.IsValid() ? InItem->PluginIconDynamicImageBrush.Get() : nullptr) ] ] // Template name and description + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(PaddingAmount) [ SNew(STextBlock) .Text(InItem->Name) .TextStyle(FPluginStyle::Get(), "PluginTile.NameText") ] + SVerticalBox::Slot() .AutoHeight() .Padding(PaddingAmount) [ SNew(SRichTextBlock) .Text(InItem->Description) .TextStyle(FPluginStyle::Get(), "PluginTile.DescriptionText") .AutoWrapText(true) ] ] ] ] ]
```

<a id="sym-177474"></a>

## SNewPluginWizard::OnGenerateTemplateRow::__anon14c2f7080402

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 397 · function

```
SNewPluginWizard::OnGenerateTemplateRow::__anon14c2f7080402
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — [bTemplateEnabled]
397 Возвращает !bTemplateEnabled ? LOCTEXT("TemplateDisabled", "This template is not available in Blueprint-only projects.") : FText::GetEmpty()
```

<a id="sym-177475"></a>

## SNewPluginWizard::OnTemplateSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 453 · function

```
void SNewPluginWizard::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 453–489

```
456 Объявляет — TSharedPtr<FPluginTemplateDescription> SelectedItem;
458 Если (ListView.IsValid())
460   Если (ListView->GetSelectedItems().Num() > 0)
462     Записывает в SelectedItem значение ListView->GetSelectedItems()[0]
466 Если (PluginWizardDefinition.IsValid())
468   Объявляет — TSharedPtr<FPluginTemplateDescription> OldSelectedItem = PluginWizardDefinition->GetSelectedTemplate();
470   Если (OldSelectedItem != SelectedItem)
472     Если (OldSelectedItem.IsValid())
474       Вызывает OldSelectedItem->UpdatePathWhenTemplateUnselected(PluginFolderPath)
475       Вызывает OldSelectedItem->UpdatePluginNameTextWhenTemplateUnselected(PluginNameText)
478     Вызывает PluginWizardDefinition->OnTemplateSelectionChanged(SelectedItem, SelectInfo)
480     Если (SelectedItem.IsValid())
482       Вызывает SelectedItem->UpdatePathWhenTemplateSelected(PluginFolderPath)
483       Вызывает SelectedItem->UpdatePluginNameTextWhenTemplateSelected(PluginNameText)
488 Вызывает ValidateFullPluginPath()
```

<a id="sym-177476"></a>

## SNewPluginWizard::OnFolderPathTextChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 491 · function

```
void SNewPluginWizard::OnFolderPathTextChanged(const FText & InText)
```

AST · строки 491–496

```
493 Записывает в PluginFolderPath значение InText.ToString()
494 Вызывает FPaths::MakePlatformFilename(PluginFolderPath)
495 Вызывает ValidateFullPluginPath()
```

<a id="sym-177477"></a>

## SNewPluginWizard::OnPluginNameTextChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 498 · function

```
void SNewPluginWizard::OnPluginNameTextChanged(const FText & InText)
```

AST · строки 498–502

```
500 Записывает в PluginNameText значение InText
501 Вызывает ValidateFullPluginPath()
```

<a id="sym-177478"></a>

## SNewPluginWizard::OnBrowseButtonClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 504 · function

```
FReply SNewPluginWizard::OnBrowseButtonClicked()
```

AST · строки 504–535

```
506 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
507 Если (DesktopPlatform)
509   Объявляет — void* ParentWindowWindowHandle = NULL;
511   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
512   Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
513   Если (MainFrameParentWindow.IsValid() && MainFrameParentWindow->GetNativeWindow().IsValid())
515     Записывает в ParentWindowWindowHandle значение MainFrameParentWindow->GetNativeWindow()->GetOSWindowHandle()
518   Объявляет — FString FolderName;
519   Объявляет — const FString Title = LOCTEXT("NewPluginBrowseTitle", "Choose a plugin location").ToString();
520   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, LastBrowsePath, FolderName );
527   Если (bFolderSelected)
529     Записывает в LastBrowsePath значение FolderName
530     Вызывает OnFolderPathTextChanged(FText::FromString(FolderName))
534 Возвращает FReply::Handled()
```

<a id="sym-177479"></a>

## SNewPluginWizard::ValidateFullPluginPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 537 · function

```
void SNewPluginWizard::ValidateFullPluginPath()
```

AST · строки 537–605

```
540 Записывает в bIsPluginPathValid значение false
541 Объявляет — bool bIsNewPathValid = true;
542 Объявляет — FText FolderPathError;
544 Если (!FPaths::ValidatePath(GetPluginDestinationPath().ToString(), &FolderPathError))
546   Записывает в bIsNewPathValid значение false
549 Если (bIsNewPathValid)
551   Объявляет — bool bFoundKnownPath = false;
552   Объявляет — bool bPathIsInEngine = false;
553   Объявляет — FString AbsolutePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*GetPluginDestinationPath().ToString());
554   Вызывает FPaths::MakePlatformFilename(AbsolutePath)
556   Если (AbsolutePath.StartsWith(AbsoluteGamePluginPath))
558     Записывает в bFoundKnownPath значение true
559     Записывает в bPathIsInEngine значение false
561   Иначе
561     Если (AbsolutePath.StartsWith(AbsoluteEnginePluginPath))
563       Записывает в bFoundKnownPath значение true
564       Записывает в bPathIsInEngine значение true
566     Иначе
572   Записывает в bIsSelectedPathInEngine значение bPathIsInEngine
575   Объявляет — TSharedPtr<FPluginTemplateDescription> Template = PluginWizardDefinition->GetSelectedTemplate();
576   Если (Template.IsValid() && bIsNewPathValid)
578     Если (bFoundKnownPath && bPathIsInEngine && !Template->bCanBePlacedInEngine)
580       Записывает в bIsNewPathValid значение false
581       Если (FApp::IsInstalled())
583         Записывает в FolderPathError значение LOCTEXT("TemplateCannotBeInEngine_InstalledBuild", "Plugins created in installed builds cannot be placed in the engine folder")
585       Иначе
587         Записывает в FolderPathError значение LOCTEXT("TemplateCannotBeInEngine", "Plugins created from this template cannot be placed in the engine folder")
592   Если (bIsNewPathValid && Template.IsValid())
594     Записывает в bIsNewPathValid значение Template->ValidatePathForPlugin(AbsolutePath, /*out*/ FolderPathError)
598 Записывает в bIsPluginPathValid значение bIsNewPathValid
599 Вызывает FilePathBlock->SetFolderPathError(FolderPathError)
602 Объявляет — FText PluginNameError;
603 Записывает в bIsPluginNameValid значение !GetCurrentPluginName().IsEmpty() && FPluginUtils::ValidateNewPluginNameAndLocation(GetExpandedPluginName(), PluginFolderPath, &PluginNameError)
604 Вызывает FilePathBlock->SetNameError(PluginNameError)
```

<a id="sym-177480"></a>

## SNewPluginWizard::CanCreatePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 607 · function

```
bool SNewPluginWizard::CanCreatePlugin() const
```

AST · строки 607–610

```
609 Возвращает bIsPluginPathValid && bIsPluginNameValid && PluginWizardDefinition->HasValidTemplateSelection() && !bIsWaitingForAssetDiscoveryToFinish
```

<a id="sym-177481"></a>

## SNewPluginWizard::GetPluginDestinationPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 612 · function

```
FText SNewPluginWizard::GetPluginDestinationPath() const
```

Возвращает результат FText::FromString с аргументами PluginFolderPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает FText::FromString(PluginFolderPath)
```

<a id="sym-177482"></a>

## SNewPluginWizard::GetCurrentPluginName

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 617 · function

```
FText SNewPluginWizard::GetCurrentPluginName() const
```

AST · строки 617–620

```
619 Возвращает PluginNameText
```

<a id="sym-177483"></a>

## SNewPluginWizard::GetExpandedPluginName

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 622 · function

```
FString SNewPluginWizard::GetExpandedPluginName() const
```

AST · строки 622–639

```
624 Объявляет — TSharedPtr<FPluginTemplateDescription> Template = PluginWizardDefinition->GetSelectedTemplate();
625 Если (Template.IsValid())
627   Объявляет — TArray<FString> UPluginFiles;
628   Вызывает IFileManager::Get().FindFiles(UPluginFiles, *Template->OnDiskPath, TEXT("*.uplugin"))
629   Перебор — for (FString File : UPluginFiles)
631     Вызывает File.RemoveFromEnd(TEXT(".uplugin"))
632     Если (File.Contains(TEXT("PLUGIN_NAME")))
634       Возвращает File.Replace(TEXT("PLUGIN_NAME"), *GetCurrentPluginName().ToString(), ESearchCase::CaseSensitive)
638 Возвращает GetCurrentPluginName().ToString()
```

<a id="sym-177484"></a>

## SNewPluginWizard::IsEnginePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 641 · function

```
ECheckBoxState SNewPluginWizard::IsEnginePlugin() const
```

Выбирает возвращаемое выражение по условию bIsSelectedPathInEngine. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 641–644

```
643 Возвращает bIsSelectedPathInEngine ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-177485"></a>

## SNewPluginWizard::OnEnginePluginCheckboxChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 646 · function

```
void SNewPluginWizard::OnEnginePluginCheckboxChanged(ECheckBoxState NewCheckedState)
```

AST · строки 646–663

```
648 Объявляет — bool bNewEnginePluginState = NewCheckedState == ECheckBoxState::Checked;
649 Если (bIsSelectedPathInEngine != bNewEnginePluginState)
651   Записывает в bIsSelectedPathInEngine значение bNewEnginePluginState
652   Если (bIsSelectedPathInEngine)
654     Записывает в PluginFolderPath значение AbsoluteEnginePluginPath
656   Иначе
658     Записывает в PluginFolderPath значение AbsoluteGamePluginPath
661   Вызывает ValidateFullPluginPath()
```

<a id="sym-177486"></a>

## SNewPluginWizard::OnCreatePluginClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 665 · function

```
FReply SNewPluginWizard::OnCreatePluginClicked()
```

AST · строки 665–766

```
667 Если (!ensure(!PluginFolderPath.IsEmpty() && !GetCurrentPluginName().IsEmpty()))
670   Возвращает FReply::Unhandled()
673 Объявляет — TSharedPtr<FPluginTemplateDescription> Template = PluginWizardDefinition->GetSelectedTemplate();
674 Если (!ensure(Template.IsValid()))
676   Возвращает FReply::Unhandled()
679 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
680 Если (AssetToolsModule.Get().IsDiscoveringAssetsInProgress())
682   Записывает в bIsWaitingForAssetDiscoveryToFinish значение true
683   Вызывает AssetToolsModule.Get().OpenDiscoveringAssetsDialog(IAssetTools::FOnAssetsDiscovered::CreateSP(this, &SNewPluginWizard::DiscoveringAssetsCalback))
684   Возвращает FReply::Unhandled()
687 Объявляет — FString PluginName = GetExpandedPluginName();
688 Объявляет — const bool bHasModules = PluginWizardDefinition->HasModules();
690 Объявляет — FPluginUtils::FNewPluginParamsWithDescriptor CreationParams;
691 Записывает в CreationParams.TemplateFolders значение PluginWizardDefinition->GetFoldersForSelection()
692 Записывает в CreationParams.NameToReplace значение GetCurrentPluginName().ToString()
693 Записывает в CreationParams.Descriptor.bCanContainContent значение Template->bCanContainContent
695 Если (bHasModules)
697   Вызывает CreationParams.Descriptor.Modules.Add(FModuleDescriptor(*PluginName, PluginWizardDefinition->GetPluginModuleDescriptor(), PluginWizardDefinition->GetPluginLoadingPhase()))
700 Записывает в CreationParams.Descriptor.FriendlyName значение PluginName
701 Записывает в CreationParams.Descriptor.Version значение 1
702 Записывает в CreationParams.Descriptor.VersionName значение TEXT("1.0")
703 Записывает в CreationParams.Descriptor.Category значение TEXT("Other")
705 Вызывает PluginWizardDefinition->GetPluginIconPath(/*out*/ CreationParams.PluginIconPath)
706 Если (DescriptorData.IsValid())
708   Записывает в CreationParams.Descriptor.CreatedBy значение DescriptorData->CreatedBy
709   Записывает в CreationParams.Descriptor.CreatedByURL значение DescriptorData->CreatedByURL
710   Записывает в CreationParams.Descriptor.Description значение DescriptorData->Description
711   Записывает в CreationParams.Descriptor.bIsBetaVersion значение DescriptorData->bIsBetaVersion
714 Записывает в CreationParams.PostCreatePythonScriptPath значение Template->PostCreatePythonScriptPath
715 Записывает в CreationParams.PostCreatePythonScriptArguments значение Template->PostCreatePythonScriptArguments
717 Если (PythonOptionsData.IsValid())
719   Записывает в CreationParams.PostCreatePythonScriptAdditionalArguments значение PythonOptionsData->AdditionalArguments
722 Объявляет — FText FailReason;
723 Объявляет — FPluginUtils::FLoadPluginParams LoadParams;
724 Записывает в LoadParams.bEnablePluginInProject значение true
725 Записывает в LoadParams.bUpdateProjectPluginSearchPath значение true
726 Записывает в LoadParams.bSelectInContentBrowser значение ShowPluginContentDirectoryCheckBox->IsChecked()
727 Записывает в LoadParams.OutFailReason значение &FailReason
729 Вызывает Template->CustomizeDescriptorBeforeCreation(CreationParams.Descriptor)
732 Объявляет — TSharedPtr<IPlugin> NewPlugin = FPluginUtils::CreateAndLoadNewPlugin(PluginName, PluginFolderPath, CreationParams, LoadParams);
733 Объявляет — const bool bSucceeded = NewPlugin.IsValid();
736 Вызывает PluginWizardDefinition->PluginCreated(PluginName, bSucceeded)
738 Если (bSucceeded)
741   Вызывает Template->OnPluginCreated(NewPlugin)
744   Объявляет — FPluginBrowserModule& PluginBrowserModule = FPluginBrowserModule::Get();
745   Вызывает PluginBrowserModule.BroadcastNewPluginCreated()
747   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("PluginCreatedSuccessfully", "'{0}' was created successfully."), FText::FromString(PluginName)));
748   Записывает в Info.bUseThrobber значение false
749   Записывает в Info.ExpireDuration значение 8.0f
750   Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Success)
752   Вызывает OwnerTab.Pin()->RequestCloseTab()
754   Если (bHasModules)
756     Вызывает FSourceCodeNavigation::OpenModuleSolution()
759   Возвращает FReply::Handled()
761 Иначе
763   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailReason, LOCTEXT("UnableToCreatePlugin", "Unable to create plugin"))
764   Возвращает FReply::Unhandled()
```

<a id="sym-177487"></a>

## SNewPluginWizard::DiscoveringAssetsCalback

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.cpp, строка 768 · function

```
void SNewPluginWizard::DiscoveringAssetsCalback()
```

Выполняет присваивание bIsWaitingForAssetDiscoveryToFinish из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 768–771

```
770 Записывает в bIsWaitingForAssetDiscoveryToFinish значение false
```

<a id="sym-177488"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPluginWizard,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-177489"></a>

## SNewPluginWizard::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 32 · function

```
SNewPluginWizard::SLATE_BEGIN_ARGS(SNewPluginWizard)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-177490"></a>

## SNewPluginWizard::SNewPluginWizard

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 36 · prototype

```
SLATE_END_ARGS () SNewPluginWizard::SNewPluginWizard()
```

Комментарий исходника

```
Constructor
```

<a id="sym-177491"></a>

## SNewPluginWizard::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 39 · prototype

```
void SNewPluginWizard::Construct(const FArguments & InArgs,TSharedPtr<SDockTab> InOwnerTab,TSharedPtr<IPluginWizardDefinition> InPluginWizardDefinition=nullptr)
```

[Разбор связанной реализации](symbols-0178.md#sym-177466)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-177492"></a>

## SNewPluginWizard::OnFolderPathTextChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 46 · prototype

```
void SNewPluginWizard::OnFolderPathTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0178.md#sym-177476)

Комментарий исходника

```
Called when Folder Path textbox changes value
@param InText The new Plugin Folder Path text
```

<a id="sym-177493"></a>

## SNewPluginWizard::OnGenerateTemplateRow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 54 · prototype

```
TSharedRef<ITableRow> SNewPluginWizard::OnGenerateTemplateRow(TSharedRef<FPluginTemplateDescription> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0178.md#sym-177473)

Комментарий исходника

```
Called to generate a widget for the specified list item
@param Item The template information for this row
@param OwnerTable The table that owns these rows
@return The widget for this template
```

<a id="sym-177494"></a>

## SNewPluginWizard::OnGenerateTemplateTile

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 62 · prototype

```
TSharedRef<ITableRow> SNewPluginWizard::OnGenerateTemplateTile(TSharedRef<FPluginTemplateDescription> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0178.md#sym-177472)

Комментарий исходника

```
Called to generate a widget for the specified tile item
@param Item The template information for this row
@param OwnerTable The table that owns these rows
@return The widget for this template
```

<a id="sym-177495"></a>

## SNewPluginWizard::OnTemplateSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 67 · prototype

```
void SNewPluginWizard::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0178.md#sym-177475)

Комментарий исходника

```
Called when the template selection changes
```

<a id="sym-177496"></a>

## SNewPluginWizard::OnPluginNameTextChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 73 · prototype

```
void SNewPluginWizard::OnPluginNameTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0178.md#sym-177477)

Комментарий исходника

```
Called when Plugin Name textbox changes value
@param InText The new Plugin name text
```

<a id="sym-177497"></a>

## SNewPluginWizard::OnBrowseButtonClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 76 · prototype

```
FReply SNewPluginWizard::OnBrowseButtonClicked()
```

[Разбор связанной реализации](symbols-0178.md#sym-177478)

Комментарий исходника

```
Handler for when the Browse button is clicked
```

<a id="sym-177498"></a>

## SNewPluginWizard::ValidateFullPluginPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 82 · prototype

```
void SNewPluginWizard::ValidateFullPluginPath()
```

[Разбор связанной реализации](symbols-0178.md#sym-177479)

Комментарий исходника

```
Validates both the current path and plugin name as the final step in name
validation requires a valid path.
```

<a id="sym-177499"></a>

## SNewPluginWizard::CanCreatePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 87 · prototype

```
bool SNewPluginWizard::CanCreatePlugin() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177480)

Комментарий исходника

```
Whether we are currently able to create a plugin
```

<a id="sym-177500"></a>

## SNewPluginWizard::GetPluginDestinationPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 92 · prototype

```
FText SNewPluginWizard::GetPluginDestinationPath() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177481)

Комментарий исходника

```
Get the path where we will create a plugin
```

<a id="sym-177501"></a>

## SNewPluginWizard::GetCurrentPluginName

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 95 · prototype

```
FText SNewPluginWizard::GetCurrentPluginName() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177482)

Комментарий исходника

```
Get the current name of the plugin
```

<a id="sym-177502"></a>

## SNewPluginWizard::GetExpandedPluginName

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 102 · prototype

```
FString SNewPluginWizard::GetExpandedPluginName() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177483)

Комментарий исходника

```
Get the actual name of the plugin that will be created, derived from the selected template's
.uplugin filename (replacing the PLUGIN_NAME token with the user-entered name). Falls back to
the user-entered name if the template does not use the token.
```

<a id="sym-177503"></a>

## SNewPluginWizard::IsEnginePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 107 · prototype

```
ECheckBoxState SNewPluginWizard::IsEnginePlugin() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177484)

Комментарий исходника

```
Whether we will create a plugin in the engine directory
```

<a id="sym-177504"></a>

## SNewPluginWizard::OnEnginePluginCheckboxChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 113 · prototype

```
void SNewPluginWizard::OnEnginePluginCheckboxChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0178.md#sym-177485)

Комментарий исходника

```
Called when state of Engine plugin checkbox changes
@param NewCheckedState New state of the checkbox
```

<a id="sym-177505"></a>

## SNewPluginWizard::OnCreatePluginClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 119 · prototype

```
FReply SNewPluginWizard::OnCreatePluginClicked()
```

[Разбор связанной реализации](symbols-0178.md#sym-177486)

Комментарий исходника

```
This is where all the magic happens.
Create actual plugin using parameters collected from other widgets
```

<a id="sym-177506"></a>

## SNewPluginWizard::DiscoveringAssetsCalback

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 124 · prototype

```
void SNewPluginWizard::DiscoveringAssetsCalback()
```

[Разбор связанной реализации](symbols-0178.md#sym-177487)

Комментарий исходника

```
Called when asset discovering completes if the user attempts to create a new plugin while asset discovery is still in progress.
```

<a id="sym-177507"></a>

## SNewPluginWizard::GenerateListViewWidget

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 129 · prototype

```
void SNewPluginWizard::GenerateListViewWidget()
```

[Разбор связанной реализации](symbols-0178.md#sym-177470)

Комментарий исходника

```
Generates the expected list view for the plugin wizard, based on the wizard's definition
```

<a id="sym-177508"></a>

## SNewPluginWizard::GeneratePluginTemplateDynamicBrush

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SNewPluginWizard.h, строка 134 · prototype

```
void SNewPluginWizard::GeneratePluginTemplateDynamicBrush(TSharedRef<FPluginTemplateDescription> InItem)
```

[Разбор связанной реализации](symbols-0178.md#sym-177471)

Комментарий исходника

```
Generates the dynamic brush resource for a plugin template definition if it has not yet been created
```

<a id="sym-177509"></a>

## SPluginBrowser::~SPluginBrowser

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 29 · function

```
SPluginBrowser::~SPluginBrowser()
```

AST · строки 29–38

```
31 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
32 Перебор — for(auto& Pair: WatchDirectories)
34   Вызывает DirectoryWatcherModule.Get()->UnregisterDirectoryChangedCallback_Handle(Pair.Key, Pair.Value)
37 Вызывает FPluginBrowserModule::Get().OnNewPluginCreated().RemoveAll(this)
```

<a id="sym-177510"></a>

## SPluginBrowser::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 40 · function

```
void SPluginBrowser::Construct(const FArguments & Args)
```

AST с фрагментами · строки 40–342

```
42 Записывает в OnRestartClicked значение Args._OnRestartClicked
45 Объявляет — TArray<FString> WatchDirectoryNames;
46 Вызывает WatchDirectoryNames.Add(FPaths::EnginePluginsDir())
47 Если (FPaths::DirectoryExists(FPaths::EnterprisePluginsDir()))
49   Вызывает WatchDirectoryNames.Add(FPaths::EnterprisePluginsDir())
51 Если (FApp::HasProjectName())
53   Объявляет — const FString ProjectPluginsDir = FPaths::ProjectPluginsDir();
54   Если (FPaths::DirectoryExists(ProjectPluginsDir))
56     Вызывает WatchDirectoryNames.Add(ProjectPluginsDir)
58   Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
59   Если (Project != nullptr)
61     Перебор — for (const FString& Path : Project->GetAdditionalPluginDirectories())
63       Если (FPaths::DirectoryExists(Path))
65         Вызывает WatchDirectoryNames.Add(Path)
72 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
73 Перебор — for(const FString& WatchDirectoryName: WatchDirectoryNames)
75   Объявляет — FDelegateHandle Handle;
76   Если (DirectoryWatcherModule.Get()->RegisterDirectoryChangedCallback_Handle(WatchDirectoryName, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &SPluginBrowser::OnPluginDirectoryChanged), Handle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges))
78     Вызывает WatchDirectories.Add(WatchDirectoryName, Handle)
82 Вызывает FPluginBrowserModule::Get().OnNewPluginCreated().AddSP(this, &SPluginBrowser::OnNewPluginCreated)
84 Вызывает RegisterActiveTimer (0.f, FWidgetActiveTimerDelegate::CreateSP (this, &SPluginBrowser::TriggerBreadcrumbRefresh))
86 Операция — struct Local { static void PluginToStringArray(const IPlugin* Plugin, OUT TArray< FString >& StringArray) { const FPluginDescriptor& Descriptor = Plugin->GetDescriptor(); StringArray.Add(Plugin->GetFriendlyName()); StringArray.Add(Descriptor.Description); } }
97 Записывает в PluginTextFilter значение MakeShareable( new FPluginTextFilter( FPluginTextFilter::FItemToStringArray::CreateStatic( &Local::PluginToStringArray ) ) )
99 Объявляет — const float PaddingAmount = 2.0f;
101 Записывает в PluginCategories значение SNew( SPluginCategoryTree, SharedThis( this ) )
103 Объявляет — FMenuBuilder DetailViewOptions(true, nullptr);
104 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyEnabled", "Show Only Enabled"), LOCTEXT("ShowOnlyEnabled_ToolTip", "Displays only the plugins which are enabled"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { PluginCategories->ToggleFilterType(SPluginCategoryTree::EFilterType::OnlyEnabled); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() -> bool { return PluginCategories->IsFilterEnabled(SPluginCategoryTree::EFilterType::OnlyEnabled); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
123 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowOnlyDisabled", "Show Only Disabled"), LOCTEXT("ShowOnlyDisabled_ToolTip", "Displays only the plugins which are disabled"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { PluginCategories->ToggleFilterType(SPluginCategoryTree::EFilterType::OnlyDisabled); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() -> bool { return PluginCategories->IsFilterEnabled(SPluginCategoryTree::EFilterType::OnlyDisabled); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
142 Объявляет — TSharedRef<SBorder> MainContent = SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Add Plugin button +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(12, 7, 0, 7)) .AutoWidth() [ SNew(SButton) .ToolTip(SNew(SToolTip).Text(LOCTEXT("NewPluginEnabled", "Click here to open the Plugin Creator dialog."))) .ContentPadding(FMargin(0, 5.f, 0, 4.f)) .OnClicked(this, &SPluginBrowser::HandleNewPluginButtonClicked) .IsEnabled_Static([]() { bool bCreateEnabled = true; GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanCreatePluginsFromBrowser"), bCreateEnabled, GEditorIni); return bCreateEnabled; }) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] + SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallButtonText") .Text(LOCTEXT("NewPluginLabel", "Add")) ] ] ] // Plugin Directories button +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(7, 7, 18, 7)) .AutoWidth() [ SNew(SButton) .ToolTip(SNew(SToolTip).Text(LOCTEXT("PluginDirectoriesTooltip", "Click here to configure additional plugin search directories."))) .OnClicked_Static([]() -> FReply { FGlobalTabmanager::Get()->TryInvokeTab(FPluginBrowserModule::ExternalDirectoriesTabName); return FReply::Handled(); }) .ContentPadding(FMargin(0, 5.f, 0, 4.f)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FPluginStyle::Get()->GetBrush("Plugins.TabIcon")) ] + SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallButtonText") .Text(LOCTEXT("PluginDirectoriesLabel", "Plugin Directories")) ] ] ] // Search Box + SHorizontalBox::Slot() .Padding(0, 7, 0, 7) [ SAssignNew(SearchBoxPtr, SSearchBox) .OnTextChanged(this, &SPluginBrowser::SearchBox_OnPluginSearchTextChanged) ] // Settings button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(14.f, 0.f, 14.f, 0.f)) [ SNew(SComboButton) .ContentPadding(0) .HasDownArrow(false) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ DetailViewOptions.MakeWidget() ] .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Toolbar.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(FMargin(5, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("SettingsLabel", "Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] +SVerticalBox::Slot() [ SNew( SSplitter ) .Style(FAppStyle::Get(), "SplitterPanel") +SSplitter::Slot() .Value(.35f) [ SNew(SBorder) .Padding(8.0f) .BorderImage(FPluginStyle::Get()->GetBrush("Plugins.ListBorder")) [ PluginCategories.ToSharedRef() ] ] +SSplitter::Slot() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, PaddingAmount)) .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( PaddingAmount ) [ SAssignNew( BreadcrumbTrail, SBreadcrumbTrail<TSharedPtr<FPluginCategory>> ) .DelimiterImage( FAppStyle::Get().GetBrush( "Icons.ChevronRight" ) ) .ShowLeadingDelimiter( false ) .OnCrumbClicked( this, &SPluginBrowser::BreadcrumbTrail_OnCrumbClicked ) ] ] +SVerticalBox::Slot() [ SAssignNew(PluginList, SPluginTileList, SharedThis(this)) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(18.0f, 20.0f, 18.0f, 16.0f)) [ SNew(SWarningOrErrorBox) .Visibility(this, &SPluginBrowser::HandleRestartNoticeVisibility) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("PluginSettingsRestartNotice", "You must restart Unreal Editor for your changes to take effect.")) [ SNew(SButton) .OnClicked(this, &SPluginBrowser::HandleRestartButtonClicked) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("PluginSettingsRestartEditor", "Restart Now")) ] ] ] ] ];
338 Операция — ChildSlot [ MainContent ]
```

<a id="sym-177511"></a>

## SPluginBrowser::Construct::Local::PluginToStringArray

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 88 · function

```
void SPluginBrowser::Construct::Local::PluginToStringArray(const IPlugin * Plugin,OUT TArray<FString> & StringArray)
```

AST · строки 88–93

```
90 Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
91 Вызывает StringArray.Add(Plugin->GetFriendlyName())
92 Вызывает StringArray.Add(Descriptor.Description)
```

<a id="sym-177512"></a>

## SPluginBrowser::Construct::__anond23c8d710102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 110 · function

```
SPluginBrowser::Construct::__anond23c8d710102
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Вызывает PluginCategories->ToggleFilterType(SPluginCategoryTree::EFilterType::OnlyEnabled)
```

<a id="sym-177513"></a>

## SPluginBrowser::Construct::__anond23c8d710202

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 115 · function

```
bool SPluginBrowser::Construct::__anond23c8d710202()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Возвращает PluginCategories->IsFilterEnabled(SPluginCategoryTree::EFilterType::OnlyEnabled)
```

<a id="sym-177514"></a>

## SPluginBrowser::Construct::__anond23c8d710302

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 129 · function

```
SPluginBrowser::Construct::__anond23c8d710302
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Вызывает PluginCategories->ToggleFilterType(SPluginCategoryTree::EFilterType::OnlyDisabled)
```

<a id="sym-177515"></a>

## SPluginBrowser::Construct::__anond23c8d710402

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 134 · function

```
bool SPluginBrowser::Construct::__anond23c8d710402()
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Возвращает PluginCategories->IsFilterEnabled(SPluginCategoryTree::EFilterType::OnlyDisabled)
```

<a id="sym-177516"></a>

## SPluginBrowser::Construct::__anond23c8d710502

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 164 · function

```
SPluginBrowser::Construct::__anond23c8d710502()
```

Лямбда AST · строки 164–168

```
163 Захват лямбды — []
165 Объявляет — bool bCreateEnabled = true;
166 Вызывает GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanCreatePluginsFromBrowser"), bCreateEnabled, GEditorIni)
167 Возвращает bCreateEnabled
```

<a id="sym-177517"></a>

## SPluginBrowser::Construct::__anond23c8d710602

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 202 · function

```
FReply SPluginBrowser::Construct::__anond23c8d710602()
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — []
203 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FPluginBrowserModule::ExternalDirectoriesTabName)
204 Возвращает FReply::Handled()
```

<a id="sym-177518"></a>

## SPluginBrowser::Tick

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 344 · function

```
void SPluginBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 344–352

```
346 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
348 Если (!bInitialFocusTaken)
350   Записывает в bInitialFocusTaken значение FSlateApplication::Get().SetKeyboardFocus(SearchBoxPtr)
```

<a id="sym-177519"></a>

## SPluginBrowser::HandleRestartNoticeVisibility

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 354 · function

```
EVisibility SPluginBrowser::HandleRestartNoticeVisibility() const
```

AST · строки 354–357

```
356 Возвращает FPluginBrowserModule::Get().ShowPendingRestart() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-177520"></a>

## SPluginBrowser::HandleRestartButtonClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 359 · function

```
FReply SPluginBrowser::HandleRestartButtonClicked() const
```

AST · строки 359–367

```
361 Если (ensure(OnRestartClicked.IsBound()))
363   Возвращает OnRestartClicked.Execute()
366 Возвращает FReply::Unhandled()
```

<a id="sym-177521"></a>

## SPluginBrowser::SearchBox_OnPluginSearchTextChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 369 · function

```
void SPluginBrowser::SearchBox_OnPluginSearchTextChanged(const FText & NewText)
```

AST · строки 369–373

```
371 Вызывает PluginTextFilter->SetRawFilterText( NewText )
372 Вызывает SearchBoxPtr->SetError( PluginTextFilter->GetFilterErrorText() )
```

<a id="sym-177522"></a>

## SPluginBrowser::GetSelectedCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 376 · function

```
TSharedPtr<FPluginCategory> SPluginBrowser::GetSelectedCategory() const
```

AST · строки 376–379

```
378 Возвращает PluginCategories.IsValid() ? PluginCategories->GetSelectedCategory() : nullptr
```

<a id="sym-177523"></a>

## SPluginBrowser::OnCategorySelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 382 · function

```
void SPluginBrowser::OnCategorySelectionChanged()
```

AST · строки 382–391

```
384 Если ( PluginList.IsValid() )
386   Вызывает PluginList->SetNeedsRefresh()
390 Вызывает RegisterActiveTimer (0.f, FWidgetActiveTimerDelegate::CreateSP (this, &SPluginBrowser::TriggerBreadcrumbRefresh))
```

<a id="sym-177524"></a>

## SPluginBrowser::SetNeedsRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 393 · function

```
void SPluginBrowser::SetNeedsRefresh()
```

AST · строки 393–407

```
395 Если ( PluginList.IsValid() )
397   Вызывает PluginList->SetNeedsRefresh()
400 Если ( PluginCategories.IsValid() )
402   Вызывает PluginCategories->SetNeedsRefresh()
406 Вызывает RegisterActiveTimer (0.f, FWidgetActiveTimerDelegate::CreateSP (this, &SPluginBrowser::TriggerBreadcrumbRefresh))
```

<a id="sym-177525"></a>

## SPluginBrowser::OnPluginDirectoryChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 409 · function

```
void SPluginBrowser::OnPluginDirectoryChanged(const TArray<struct FFileChangeData> &)
```

AST · строки 409–416

```
411 Если (UpdatePluginsTimerHandle.IsValid())
413   Вызывает UnRegisterActiveTimer(UpdatePluginsTimerHandle.ToSharedRef())
415 Записывает в UpdatePluginsTimerHandle значение RegisterActiveTimer(2.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SPluginBrowser::UpdatePluginsTimerCallback))
```

<a id="sym-177526"></a>

## SPluginBrowser::OnNewPluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 418 · function

```
void SPluginBrowser::OnNewPluginCreated()
```

AST · строки 418–425

```
420 Если (UpdatePluginsTimerHandle.IsValid())
422   Вызывает UnRegisterActiveTimer(UpdatePluginsTimerHandle.ToSharedRef())
424 Записывает в UpdatePluginsTimerHandle значение RegisterActiveTimer(2.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SPluginBrowser::UpdatePluginsTimerCallback))
```

<a id="sym-177527"></a>

## SPluginBrowser::UpdatePluginsTimerCallback

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 427 · function

```
EActiveTimerReturnType SPluginBrowser::UpdatePluginsTimerCallback(double InCurrentTime,float InDeltaTime)
```

AST · строки 427–432

```
429 Вызывает IPluginManager::Get().RefreshPluginsList()
430 Вызывает SetNeedsRefresh()
431 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-177528"></a>

## SPluginBrowser::TriggerBreadcrumbRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 434 · function

```
EActiveTimerReturnType SPluginBrowser::TriggerBreadcrumbRefresh(double InCurrentTime,float InDeltaTime)
```

AST · строки 434–438

```
436 Вызывает RefreshBreadcrumbTrail()
437 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-177529"></a>

## SPluginBrowser::RefreshBreadcrumbTrail

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 440 · function

```
void SPluginBrowser::RefreshBreadcrumbTrail()
```

AST · строки 440–464

```
443 Если ( BreadcrumbTrail.IsValid() )
445   Объявляет — TSharedPtr<FPluginCategory> SelectedCategory = PluginCategories->GetSelectedCategory();
448   Объявляет — TArray<TSharedPtr<FPluginCategory>> CategoryPath;
449   Если (SelectedCategory.IsValid())
451     Цикл — for(TSharedPtr<FPluginCategory> NextCategory = SelectedCategory; NextCategory.IsValid(); NextCategory = NextCategory->ParentCategory.Pin())
453       Вызывает CategoryPath.Insert( NextCategory, 0 )
458   Вызывает BreadcrumbTrail->ClearCrumbs()
459   Перебор — for(TSharedPtr<FPluginCategory>& Category: CategoryPath)
461     Вызывает BreadcrumbTrail->PushCrumb( Category->DisplayName, Category )
```

<a id="sym-177530"></a>

## SPluginBrowser::BreadcrumbTrail_OnCrumbClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 467 · function

```
void SPluginBrowser::BreadcrumbTrail_OnCrumbClicked(const TSharedPtr<FPluginCategory> & Category)
```

AST · строки 467–473

```
469 Если ( PluginCategories.IsValid() )
471   Вызывает PluginCategories->SelectCategory( Category )
```

<a id="sym-177531"></a>

## SPluginBrowser::HandleNewPluginButtonClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.cpp, строка 475 · function

```
FReply SPluginBrowser::HandleNewPluginButtonClicked() const
```

AST · строки 475–480

```
477 Вызывает FGlobalTabmanager::Get()->TryInvokeTab( FPluginBrowserModule::PluginCreatorTabName )
479 Возвращает FReply::Handled()
```

<a id="sym-177532"></a>

## SPluginBrowser::DECLARE_DELEGATE_RetVal

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 21 · prototype

```
SPluginBrowser::DECLARE_DELEGATE_RetVal(FReply,FReplyDelegate)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FReplyDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-177533"></a>

## SPluginBrowser::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 23 · function

```
SPluginBrowser::SLATE_BEGIN_ARGS(SPluginBrowser)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-177534"></a>

## SPluginBrowser::SLATE_EVENT

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 27 · prototype

```
SPluginBrowser::SLATE_EVENT(FReplyDelegate,OnRestartClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-177535"></a>

## SPluginBrowser::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 35 · prototype

```
void SPluginBrowser::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0178.md#sym-177510)

Комментарий исходника

```
Widget constructor
```

<a id="sym-177536"></a>

## SPluginBrowser::Tick

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 37 · prototype

```
void SPluginBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0178.md#sym-177518)

<a id="sym-177537"></a>

## SPluginBrowser::GetPluginTextFilter

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 40 · function

```
FPluginTextFilter & SPluginBrowser::GetPluginTextFilter()
```

Границы Ctags · строки 40–43

```
42 Возвращает *PluginTextFilter
```

<a id="sym-177538"></a>

## SPluginBrowser::GetSelectedCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 46 · prototype

```
TSharedPtr<class FPluginCategory> SPluginBrowser::GetSelectedCategory() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177522)

Комментарий исходника

```
@return Returns the currently selected category
```

<a id="sym-177539"></a>

## SPluginBrowser::OnCategorySelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 49 · prototype

```
void SPluginBrowser::OnCategorySelectionChanged()
```

[Разбор связанной реализации](symbols-0178.md#sym-177523)

Комментарий исходника

```
Called when the selected category changes so we can invalidate the list
```

<a id="sym-177540"></a>

## SPluginBrowser::SetNeedsRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 52 · prototype

```
void SPluginBrowser::SetNeedsRefresh()
```

[Разбор связанной реализации](symbols-0178.md#sym-177524)

Комментарий исходника

```
Refresh the whole window
```

<a id="sym-177541"></a>

## SPluginBrowser::OnPluginDirectoryChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 57 · prototype

```
void SPluginBrowser::OnPluginDirectoryChanged(const TArray<struct FFileChangeData> &)
```

[Разбор связанной реализации](symbols-0178.md#sym-177525)

Комментарий исходника

```
Called with notification that one of the plugin directories has changed
```

<a id="sym-177542"></a>

## SPluginBrowser::OnNewPluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 60 · prototype

```
void SPluginBrowser::OnNewPluginCreated()
```

[Разбор связанной реализации](symbols-0178.md#sym-177526)

Комментарий исходника

```
Called with notification that a new plugin has been created
```

<a id="sym-177543"></a>

## SPluginBrowser::UpdatePluginsTimerCallback

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 63 · prototype

```
EActiveTimerReturnType SPluginBrowser::UpdatePluginsTimerCallback(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0178.md#sym-177527)

Комментарий исходника

```
Timer callback for when
```

<a id="sym-177544"></a>

## SPluginBrowser::HandleRestartNoticeVisibility

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 66 · prototype

```
EVisibility SPluginBrowser::HandleRestartNoticeVisibility() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177519)

Комментарий исходника

```
@return Is the "restart required" notice visible?
```

<a id="sym-177545"></a>

## SPluginBrowser::HandleRestartButtonClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 69 · prototype

```
FReply SPluginBrowser::HandleRestartButtonClicked() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177520)

Комментарий исходника

```
Handle the "restart now" button being clicked
```

<a id="sym-177546"></a>

## SPluginBrowser::SearchBox_OnPluginSearchTextChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 72 · prototype

```
void SPluginBrowser::SearchBox_OnPluginSearchTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0178.md#sym-177521)

Комментарий исходника

```
Called when the text in the search box was changed
```

<a id="sym-177547"></a>

## SPluginBrowser::BreadcrumbTrail_OnCrumbClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 75 · prototype

```
void SPluginBrowser::BreadcrumbTrail_OnCrumbClicked(const TSharedPtr<FPluginCategory> & CrumbData)
```

[Разбор связанной реализации](symbols-0178.md#sym-177530)

Комментарий исходника

```
Called when a breadcrumb is clicked on the breadcrumb trail
```

<a id="sym-177548"></a>

## SPluginBrowser::RefreshBreadcrumbTrail

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 78 · prototype

```
void SPluginBrowser::RefreshBreadcrumbTrail()
```

[Разбор связанной реализации](symbols-0178.md#sym-177529)

Комментарий исходника

```
Called to refresh the breadcrumb trail immediately
```

<a id="sym-177549"></a>

## SPluginBrowser::TriggerBreadcrumbRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 81 · prototype

```
EActiveTimerReturnType SPluginBrowser::TriggerBreadcrumbRefresh(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0178.md#sym-177528)

Комментарий исходника

```
One-off active timer to trigger a refresh of the breadcrumb trail as needed
```

<a id="sym-177550"></a>

## SPluginBrowser::HandleNewPluginButtonClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginBrowser.h, строка 84 · prototype

```
FReply SPluginBrowser::HandleNewPluginButtonClicked() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177531)

Комментарий исходника

```
Handle the "new plugin" button being clicked
```

<a id="sym-177551"></a>

## SPluginCategory::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.cpp, строка 11 · function

```
void SPluginCategory::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FPluginCategory> & InCategory)
```

AST · строки 11–101

```
13 Записывает в Category значение InCategory
15 Объявляет — const float CategoryIconSize = FPluginStyle::Get()->GetFloat("CategoryTreeItem.IconSize");
16 Объявляет — const float PaddingAmount = FPluginStyle::Get()->GetFloat("CategoryTreeItem.PaddingAmount");
16 Операция — ;
19 Объявляет — const auto bIsRootItem = !Category->ParentCategory.IsValid();
20 Объявляет — const auto bIsAllPlugins = bIsRootItem && !Category->SubCategories.Num();
22 Объявляет — auto PluginCountLambda = [&]() -> FText { return FText::Format(LOCTEXT("NumberOfPluginsWrapper", "{0}"), FText::AsNumber(Category->Plugins.Num())); };
26 Объявляет — FName BorderPadding = (bIsRootItem ? (bIsAllPlugins ? "CategoryTreeItem.Root.AllPluginsBackgroundPadding" : "CategoryTreeItem.Root.BackgroundPadding") : "CategoryTreeItem.BackgroundPadding");
28 Объявляет — TSharedRef<SWidget> WidgetContent = SNew( SBorder ) .BorderImage( FPluginStyle::Get()->GetBrush(bIsRootItem ? "CategoryTreeItem.Root.BackgroundBrush" : "CategoryTreeItem.BackgroundBrush") ) .Padding(FPluginStyle::Get()->GetMargin(BorderPadding) ) [ SNew( SHorizontalBox ) // Icon image +SHorizontalBox::Slot() .Padding( PaddingAmount ) .AutoWidth() .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( CategoryIconSize ) .HeightOverride( CategoryIconSize ) [ SNew( SImage ) .Image( this, &SPluginCategory::GetIconBrush ) ] ] // Category name +SHorizontalBox::Slot() .Padding( PaddingAmount ) .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( Category->DisplayName ) .TextStyle( FPluginStyle::Get(), bIsRootItem ? "CategoryTreeItem.Root.Text" : "CategoryTreeItem.Text" ) ] // Plugin count +SHorizontalBox::Slot() .AutoWidth() .Padding( PaddingAmount, PaddingAmount, PaddingAmount + 8.f, PaddingAmount) // Extra padding on the right .VAlign(VAlign_Center) [ SNew( STextBlock ) // Only display if at there is least one plugin is in this category .Visibility( Category->Plugins.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed ) .Text_Lambda( PluginCountLambda ) .TextStyle( FPluginStyle::Get(), bIsRootItem ? "CategoryTreeItem.Root.PluginCountText" : "CategoryTreeItem.PluginCountText" ) ] ];
76 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this) ) .IndentAmount(0) ] + SHorizontalBox::Slot() .FillWidth(1) [ WidgetContent ] ]
96 Вызывает STableRow< TSharedPtr<FPluginCategory> >::ConstructInternal( STableRow::FArguments().Style(&FAppStyle::Get(), "SimpleTableView.Row") .ShowSelection(true), InOwnerTableView )
```

<a id="sym-177552"></a>

## SPluginCategory::Construct::__anon46eebf0b0102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.cpp, строка 22 · function

```
FText SPluginCategory::Construct::__anon46eebf0b0102()
```

Лямбда AST · строки 22–24

```
22 Захват лямбды — [&]
23 Возвращает FText::Format(LOCTEXT("NumberOfPluginsWrapper", "{0}"), FText::AsNumber(Category->Plugins.Num()))
```

<a id="sym-177553"></a>

## SPluginCategory::GetIconBrush

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.cpp, строка 104 · function

```
const FSlateBrush * SPluginCategory::GetIconBrush() const
```

AST · строки 104–114

```
106 Если (Category->Name == TEXT("All"))
108   Возвращает FPluginStyle::Get()->GetBrush("Plugins.TabIcon")
110 Иначе
112   Возвращает nullptr
```

<a id="sym-177554"></a>

## FPluginCategory::FPluginCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.h, строка 36 · function

```
FPluginCategory::FPluginCategory(TSharedPtr<FPluginCategory> InParentCategory,const FString & InName,const FText & InDisplayName)
```

AST · строки 36–41

```
37 Инициализирует — : ParentCategory(InParentCategory), Name(InName), DisplayName(InDisplayName)
40 Пустое тело функции.
```

<a id="sym-177555"></a>

## FPluginCategory::FindSubCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.h, строка 44 · function

```
TSharedPtr<FPluginCategory> FPluginCategory::FindSubCategory(const FString & SubCategoryName)
```

AST · строки 44–54

```
46 Перебор — for (TSharedPtr<FPluginCategory>& SubCategory : SubCategories)
48   Если (SubCategory->Name == SubCategoryName)
50     Возвращает SubCategory
53 Возвращает TSharedPtr<FPluginCategory>()
```

<a id="sym-177556"></a>

## SPluginCategory::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.h, строка 62 · function

```
SPluginCategory::SLATE_BEGIN_ARGS(SPluginCategory)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-177557"></a>

## SPluginCategory::SLATE_END_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.h, строка 66 · prototype

```
SPluginCategory::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-177558"></a>

## SPluginCategory::GetIconBrush

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategory.h, строка 74 · prototype

```
const FSlateBrush * SPluginCategory::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177553)

Комментарий исходника

```
@return Gets the icon brush to use for this item's current state
```

<a id="sym-177559"></a>

## SPluginCategoryTree::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 15 · function

```
void SPluginCategoryTree::Construct(const FArguments & Args,const TSharedRef<SPluginBrowser> Owner)
```

AST · строки 15–45

```
17 Записывает в OwnerWeak значение Owner
19 Записывает в FilterType значение EFilterType::None
22 Записывает в AllCategory значение MakeShareable(new FPluginCategory(NULL, TEXT("All"), LOCTEXT("AllCategoryName", "All Plugins")))
23 Записывает в BuiltInCategory значение MakeShareable(new FPluginCategory(NULL, TEXT("Built-In"), LOCTEXT("BuiltInCategoryName", "Built-In")))
24 Записывает в ExternalCategory значение MakeShareable(new FPluginCategory(NULL, TEXT("External"), LOCTEXT("ExternalCategoryName", "External")))
25 Записывает в InstalledCategory значение MakeShareable(new FPluginCategory(NULL, TEXT("Installed"), LOCTEXT("InstalledCategoryName", "Installed")))
26 Записывает в ProjectCategory значение MakeShareable(new FPluginCategory(NULL, TEXT("Project"), LOCTEXT("ProjectCategoryName", "Project")))
27 Записывает в ModCategory значение MakeShareable(new FPluginCategory(NULL, TEXT("Mods"), LOCTEXT("ModsCategoryName", "Mods")))
30 Записывает в TreeView значение SNew( STreeView<TSharedPtr<FPluginCategory>> ) // For now we only support selecting a single folder in the tree .SelectionMode( ESelectionMode::Single ) .ClearSelectionOnClick( false ) // Don't allow user to select nothing. We always expect a category to be selected! .TreeItemsSource( &RootCategories ) .OnGenerateRow( this, &SPluginCategoryTree::PluginCategoryTreeView_OnGenerateRow ) .OnGetChildren( this, &SPluginCategoryTree::PluginCategoryTreeView_OnGetChildren ) .TreeViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnSelectionChanged( this, &SPluginCategoryTree::PluginCategoryTreeView_OnSelectionChanged )
42 Вызывает RebuildAndFilterCategoryTree()
44 Вызывает ChildSlot.AttachWidget( TreeView.ToSharedRef() )
```

<a id="sym-177560"></a>

## SPluginCategoryTree::~SPluginCategoryTree

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 48 · function

```
SPluginCategoryTree::~SPluginCategoryTree()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-177561"></a>

## SPluginCategoryTree::GetOwner

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 54 · function

```
SPluginBrowser & SPluginCategoryTree::GetOwner()
```

Границы Ctags · строки 54–57

```
56 Возвращает *OwnerWeak.Pin()
```

<a id="sym-177562"></a>

## ResetCategories

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 60 · function

```
void ResetCategories(TArray<TSharedPtr<FPluginCategory>> & Categories)
```

AST · строки 60–68

```
62 Перебор — for (const TSharedPtr<FPluginCategory>& Category : Categories)
64   Вызывает ResetCategories(Category->SubCategories)
65   Вызывает Category->Plugins.Reset()
66   Вызывает Category->SubCategories.Reset()
```

<a id="sym-177563"></a>

## SPluginCategoryTree::RebuildAndFilterCategoryTree

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 70 · function

```
void SPluginCategoryTree::RebuildAndFilterCategoryTree()
```

AST · строки 70–280

```
73 Объявляет — TArray<FString> SelectCategoryPath;
74 Если (auto SelectedItems = TreeView->GetSelectedItems(); SelectedItems.Num() > 0)
76   Объявляет — TSharedPtr<FPluginCategory> SelectedItem = SelectedItems[0];
77   Цикл — for (const FPluginCategory* Category = SelectedItem.Get(); Category != nullptr; Category = Category->ParentCategory.Pin().Get())
79     Вызывает SelectCategoryPath.Insert(Category->Name, 0)
84 Вызывает ResetCategories(RootCategories)
87 Перебор — for(TSharedRef<IPlugin> Plugin: IPluginManager::Get().GetDiscoveredPlugins())
89   Если (Plugin->IsHidden())
91     Переходит к следующей итерации — continue;
94   Выбор ветви — switch (FilterType)
96     Ветка SPluginCategoryTree::EFilterType::None
97       Выходит из ближайшего цикла или switch — break;
98     Ветка SPluginCategoryTree::EFilterType::OnlyEnabled
99       Если (!Plugin->IsEnabled())
101         Переходит к следующей итерации — continue;
103       Выходит из ближайшего цикла или switch — break;
104     Ветка SPluginCategoryTree::EFilterType::OnlyDisabled
105       Если (Plugin->IsEnabled())
107         Переходит к следующей итерации — continue;
109       Выходит из ближайшего цикла или switch — break;
113   Объявляет — TSharedPtr<FPluginCategory> RootCategory;
114   Если (Plugin->GetType() == EPluginType::Mod)
116     Записывает в RootCategory значение ModCategory
118   Иначе
118     Если (Plugin->GetType() == EPluginType::External)
120       Записывает в RootCategory значение ExternalCategory
122     Иначе
122       Если (Plugin->GetDescriptor().bInstalled)
124         Записывает в RootCategory значение InstalledCategory
126       Иначе
126         Если (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Engine)
128           Записывает в RootCategory значение BuiltInCategory
130         Иначе
132           Записывает в RootCategory значение ProjectCategory
136   Объявляет — FString CategoryName = Plugin->GetDescriptor().Category;
137   Если (CategoryName.IsEmpty())
139     Записывает в CategoryName значение TEXT("Other")
143   Объявляет — TSharedPtr<FPluginCategory> FoundCategory = NULL;
144   Перебор — for(TSharedPtr<FPluginCategory> TestCategory: RootCategory->SubCategories)
146     Если (TestCategory->Name == CategoryName)
148       Записывает в FoundCategory значение TestCategory
149       Выходит из ближайшего цикла или switch — break;
153   Если ( !FoundCategory.IsValid() )
156     Записывает в FoundCategory значение MakeShareable(new FPluginCategory(RootCategory, CategoryName, FText::FromString(CategoryName)))
157     Вызывает RootCategory->SubCategories.Add( FoundCategory )
161   Вызывает FoundCategory->Plugins.Add(Plugin)
163   Объявляет — TSharedPtr<FPluginCategory> ParentCategory = FoundCategory->ParentCategory.Pin();
164   Цикл с условием — while (ParentCategory.IsValid())
166     Вызывает ParentCategory->Plugins.Add(Plugin)
167     Записывает в ParentCategory значение ParentCategory->ParentCategory.Pin()
171   Если (AllCategory.IsValid())
173     Вызывает AllCategory->Plugins.Add(Plugin)
178 Перебор — for(TSharedPtr<FPluginCategory> RootCategory: RootCategories)
180   Цикл — for(int32 Idx = 0; Idx < RootCategory->SubCategories.Num(); Idx++)
182     Если (RootCategory->SubCategories[Idx]->Plugins.Num() == 0)
184       Вызывает RootCategory->SubCategories.RemoveAt(Idx)
190 Объявляет — TSharedPtr<FPluginCategory> SelectCategory;
191 Если (SelectCategoryPath.Num() > 0)
193   Перебор — for (TSharedPtr<FPluginCategory> RootCategory : RootCategories)
195     Если (RootCategory->Name == SelectCategoryPath[0])
197       Записывает в SelectCategory значение RootCategory
198       Цикл — for (int Idx = 1; Idx < SelectCategoryPath.Num(); Idx++)
200         Объявляет — TSharedPtr<FPluginCategory> SubCategory = SelectCategory->FindSubCategory(SelectCategoryPath[Idx]);
201         Если (!SubCategory.IsValid())
203           Выходит из ближайшего цикла или switch — break;
205         Записывает в SelectCategory значение SubCategory
207       Выходит из ближайшего цикла или switch — break;
213 Вызывает RootCategories.Reset()
214 Если (ModCategory->SubCategories.Num() > 0 || ModCategory->Plugins.Num() > 0)
216   Вызывает RootCategories.Add(ModCategory)
218 Если (ProjectCategory->SubCategories.Num() > 0 || ProjectCategory->Plugins.Num() > 0)
220   Вызывает RootCategories.Add(ProjectCategory)
222 Если (InstalledCategory->SubCategories.Num() > 0 || InstalledCategory->Plugins.Num() > 0)
224   Вызывает RootCategories.Add(InstalledCategory)
226 Если (ExternalCategory->SubCategories.Num() > 0 || ExternalCategory->Plugins.Num() > 0)
228   Вызывает RootCategories.Add(ExternalCategory)
230 Если (BuiltInCategory->SubCategories.Num() > 0 || BuiltInCategory->Plugins.Num() > 0)
232   Вызывает RootCategories.Add(BuiltInCategory)
234 Если (RootCategories.Num() > 0)
236   Вызывает RootCategories.Insert(AllCategory, 0)
241 Объявляет — TArray<FString> HiddenCategoryNames;
242 Вызывает GConfig->GetArray(TEXT("EditorSettings"), TEXT("HidePluginCategoriesFromBrowser"), HiddenCategoryNames, GEditorIni)
244 Цикл — for (TArray<TSharedPtr<FPluginCategory>>::TIterator CategoryIter = RootCategories.CreateIterator(); CategoryIter; ++CategoryIter)
246   Если (HiddenCategoryNames.Contains((*CategoryIter)->Name))
248     Вызывает CategoryIter.RemoveCurrent()
254 Перебор — for(TSharedPtr<FPluginCategory> RootCategory: RootCategories)
256   Вызывает RootCategory->SubCategories.Sort([](const TSharedPtr<FPluginCategory>& A, const TSharedPtr<FPluginCategory>& B) -> bool { return A->DisplayName.CompareTo(B->DisplayName) < 0; })
260 Перебор — for(TSharedPtr<FPluginCategory> RootCategory: RootCategories)
262   Вызывает TreeView->SetItemExpansion(RootCategory, true)
266 Вызывает TreeView->RequestTreeRefresh()
269 Если (RootCategories.Num() > 0)
271   Если (SelectCategory.IsValid())
273     Вызывает TreeView->SetSelection(SelectCategory)
275   Иначе
277     Вызывает TreeView->SetSelection(AllCategory)
```

<a id="sym-177564"></a>

## SPluginCategoryTree::RebuildAndFilterCategoryTree::__anon0917963b0102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 256 · function

```
bool SPluginCategoryTree::RebuildAndFilterCategoryTree::__anon0917963b0102(const TSharedPtr<FPluginCategory>& A, const TSharedPtr<FPluginCategory>& B)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — []
256 Возвращает A->DisplayName.CompareTo(B->DisplayName) < 0
```

<a id="sym-177565"></a>

## SPluginCategoryTree::PluginCategoryTreeView_OnGenerateRow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 282 · function

```
TSharedRef<ITableRow> SPluginCategoryTree::PluginCategoryTreeView_OnGenerateRow(TSharedPtr<FPluginCategory> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 282–285

```
284 Возвращает SNew(SPluginCategory, OwnerTable, Item.ToSharedRef())
```

<a id="sym-177566"></a>

## SPluginCategoryTree::PluginCategoryTreeView_OnGetChildren

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 288 · function

```
void SPluginCategoryTree::PluginCategoryTreeView_OnGetChildren(TSharedPtr<FPluginCategory> Item,TArray<TSharedPtr<FPluginCategory>> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами Item->SubCategories. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает OutChildren.Append(Item->SubCategories)
```

<a id="sym-177567"></a>

## SPluginCategoryTree::PluginCategoryTreeView_OnSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 294 · function

```
void SPluginCategoryTree::PluginCategoryTreeView_OnSelectionChanged(TSharedPtr<FPluginCategory> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 294–298

```
297 Вызывает OwnerWeak.Pin()->OnCategorySelectionChanged()
```

<a id="sym-177568"></a>

## SPluginCategoryTree::GetSelectedCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 301 · function

```
TSharedPtr<FPluginCategory> SPluginCategoryTree::GetSelectedCategory() const
```

AST · строки 301–314

```
303 Если ( TreeView.IsValid() )
305   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
306   Если ( SelectedItems.Num() > 0 )
308     Объявляет — const auto& SelectedCategoryItem = SelectedItems[ 0 ];
309     Возвращает SelectedCategoryItem
313 Возвращает NULL
```

<a id="sym-177569"></a>

## SPluginCategoryTree::SelectCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 316 · function

```
void SPluginCategoryTree::SelectCategory(const TSharedPtr<FPluginCategory> & CategoryToSelect)
```

AST · строки 316–322

```
318 Если ( ensure( TreeView.IsValid() ) )
320   Вызывает TreeView->SetSelection( CategoryToSelect )
```

<a id="sym-177570"></a>

## SPluginCategoryTree::IsItemExpanded

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 324 · function

```
bool SPluginCategoryTree::IsItemExpanded(const TSharedPtr<FPluginCategory> Item) const
```

Возвращает результат TreeView->IsItemExpanded с аргументами  Item . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает TreeView->IsItemExpanded( Item )
```

<a id="sym-177571"></a>

## SPluginCategoryTree::SetNeedsRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 329 · function

```
void SPluginCategoryTree::SetNeedsRefresh()
```

AST · строки 329–332

```
331 Вызывает RegisterActiveTimer (0.f, FWidgetActiveTimerDelegate::CreateSP (this, &SPluginCategoryTree::TriggerCategoriesRefresh))
```

<a id="sym-177572"></a>

## SPluginCategoryTree::IsFilterEnabled

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 334 · function

```
bool SPluginCategoryTree::IsFilterEnabled(EFilterType FilterValue) const
```

AST · строки 334–337

```
336 Возвращает (FilterType == FilterValue)
```

<a id="sym-177573"></a>

## SPluginCategoryTree::ToggleFilterType

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 339 · function

```
void SPluginCategoryTree::ToggleFilterType(EFilterType FilterValue)
```

AST · строки 339–343

```
341 Записывает в FilterType значение IsFilterEnabled(FilterValue) ? EFilterType::None : FilterValue
342 Вызывает SetNeedsRefresh()
```

<a id="sym-177574"></a>

## SPluginCategoryTree::TriggerCategoriesRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.cpp, строка 345 · function

```
EActiveTimerReturnType SPluginCategoryTree::TriggerCategoriesRefresh(double InCurrentTime,float InDeltaTime)
```

AST · строки 345–349

```
347 Вызывает RebuildAndFilterCategoryTree()
348 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-177575"></a>

## SPluginCategoryTree::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 29 · function

```
SPluginCategoryTree::SLATE_BEGIN_ARGS(SPluginCategoryTree)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-177576"></a>

## SPluginCategoryTree::SLATE_END_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 33 · prototype

```
SPluginCategoryTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-177577"></a>

## SPluginCategoryTree::~SPluginCategoryTree

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 40 · prototype

```
SPluginCategoryTree::~SPluginCategoryTree()
```

[Разбор связанной реализации](symbols-0178.md#sym-177560)

Комментарий исходника

```
Destructor
```

<a id="sym-177578"></a>

## SPluginCategoryTree::GetOwner

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 43 · prototype

```
SPluginBrowser & SPluginCategoryTree::GetOwner()
```

[Разбор связанной реализации](symbols-0178.md#sym-177561)

Комментарий исходника

```
@return Gets the owner of this categories tree
```

<a id="sym-177579"></a>

## SPluginCategoryTree::GetSelectedCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 46 · prototype

```
TSharedPtr<FPluginCategory> SPluginCategoryTree::GetSelectedCategory() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177568)

Комментарий исходника

```
@return Returns the currently selected category item
```

<a id="sym-177580"></a>

## SPluginCategoryTree::SelectCategory

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 49 · prototype

```
void SPluginCategoryTree::SelectCategory(const TSharedPtr<FPluginCategory> & CategoryToSelect)
```

[Разбор связанной реализации](symbols-0178.md#sym-177569)

Комментарий исходника

```
Selects the specified category
```

<a id="sym-177581"></a>

## SPluginCategoryTree::IsItemExpanded

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 52 · prototype

```
bool SPluginCategoryTree::IsItemExpanded(const TSharedPtr<FPluginCategory> Item) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177570)

Комментарий исходника

```
@return Returns true if the specified item is currently expanded in the tree
```

<a id="sym-177582"></a>

## SPluginCategoryTree::SetNeedsRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 55 · prototype

```
void SPluginCategoryTree::SetNeedsRefresh()
```

[Разбор связанной реализации](symbols-0178.md#sym-177571)

Комментарий исходника

```
Signal that the categories list needs to be refreshed
```

<a id="sym-177583"></a>

## SPluginCategoryTree::ToggleFilterType

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 57 · prototype

```
void SPluginCategoryTree::ToggleFilterType(EFilterType FilterValue)
```

[Разбор связанной реализации](symbols-0178.md#sym-177573)

<a id="sym-177584"></a>

## SPluginCategoryTree::IsFilterEnabled

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 58 · prototype

```
bool SPluginCategoryTree::IsFilterEnabled(EFilterType FilterValue) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177572)

<a id="sym-177585"></a>

## SPluginCategoryTree::PluginCategoryTreeView_OnGenerateRow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 63 · prototype

```
TSharedRef<ITableRow> SPluginCategoryTree::PluginCategoryTreeView_OnGenerateRow(TSharedPtr<FPluginCategory> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0178.md#sym-177565)

Комментарий исходника

```
Called to generate a widget for the specified tree item
```

<a id="sym-177586"></a>

## SPluginCategoryTree::PluginCategoryTreeView_OnGetChildren

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 66 · prototype

```
void SPluginCategoryTree::PluginCategoryTreeView_OnGetChildren(TSharedPtr<FPluginCategory> Item,TArray<TSharedPtr<FPluginCategory>> & OutChildren)
```

[Разбор связанной реализации](symbols-0178.md#sym-177566)

Комментарий исходника

```
Given a tree item, fills an array of child items
```

<a id="sym-177587"></a>

## SPluginCategoryTree::PluginCategoryTreeView_OnSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 69 · prototype

```
void SPluginCategoryTree::PluginCategoryTreeView_OnSelectionChanged(TSharedPtr<FPluginCategory> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0178.md#sym-177567)

Комментарий исходника

```
Called when the user clicks on a plugin item, or when selection changes by some other means
```

<a id="sym-177588"></a>

## SPluginCategoryTree::RebuildAndFilterCategoryTree

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 72 · prototype

```
void SPluginCategoryTree::RebuildAndFilterCategoryTree()
```

[Разбор связанной реализации](symbols-0178.md#sym-177563)

Комментарий исходника

```
Rebuilds the category tree from scratch
```

<a id="sym-177589"></a>

## SPluginCategoryTree::TriggerCategoriesRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginCategoryTree.h, строка 75 · prototype

```
EActiveTimerReturnType SPluginCategoryTree::TriggerCategoriesRefresh(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0178.md#sym-177574)

Комментарий исходника

```
Callback for refreshing the tree
```

<a id="sym-177590"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 31 · function

```
SLATE_IMPLEMENT_WIDGET(SPluginPaths)
```

Границы Ctags · строки 31–36

```
35 Пустое тело функции.
```

<a id="sym-177591"></a>

## SPluginPaths::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 39 · function

```
void SPluginPaths::Construct(const FArguments & InArgs)
```

AST · строки 39–146

```
41 Записывает в ExternalPathsStruct значение MakeShared<TStructOnScope<FPluginPaths_External>>()
42 Вызывает ExternalPathsStruct->InitializeAs<FPluginPaths_External>()
43 Объявляет — FPluginPaths_External& ExternalPaths = GetExternalPaths();
45 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
48 Объявляет — TSet<FExternalPluginPath> AllExternalPaths;
49 Вызывает PluginManager.GetExternalPluginSources(AllExternalPaths)
51 Перебор — for (const FExternalPluginPath& ExternalPath : AllExternalPaths)
53   Выбор ветви — switch (ExternalPath.Source)
55     Ветка EPluginExternalSource::ProjectDescriptor
56       Вызывает ExternalPaths.AdditionalPluginDirectories.Add(FDirectoryPath{ ExternalPath.Path })
57       Выходит из ближайшего цикла или switch — break;
58     Ветка EPluginExternalSource::Other
59       Вызывает ExternalPaths.UserPluginDirectories.Add(FDirectoryPath{ ExternalPath.Path })
60       Выходит из ближайшего цикла или switch — break;
61     Ветка EPluginExternalSource::CommandLine
62       Вызывает ExternalPaths.CommandLineDirectories.Add(FDirectoryPath{ ExternalPath.Path })
63       Выходит из ближайшего цикла или switch — break;
64     Ветка EPluginExternalSource::Environment
65       Вызывает ExternalPaths.EnvironmentDirectories.Add(FDirectoryPath{ ExternalPath.Path })
66       Выходит из ближайшего цикла или switch — break;
67     Ветка default
68       Вызывает ensureAlways("Unhandled external plugin source")
72 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
75 Объявляет — FDetailsViewArgs DetailsViewArgs;
76 Записывает в DetailsViewArgs.NotifyHook значение this
77 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
78 Записывает в DetailsViewArgs.bAllowSearch значение false
79 Записывает в DetailsViewArgs.bHideSelectionTip значение true
80 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
81 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
82 Записывает в DetailsViewArgs.bShowHiddenPropertiesWhilePlayingOption значение false
83 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
84 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
85 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
89 Объявляет — FStructureDetailsViewArgs StructViewArgs;
90 Записывает в StructViewArgs.bShowObjects значение true
91 Записывает в StructViewArgs.bShowInterfaces значение true
93 Записывает в ExternalView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructViewArgs, ExternalPathsStruct)
94 Вызывает ExternalView->GetDetailsView()->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SPluginPaths::HandleIsPropertyReadOnly))
95 Вызывает ExternalView->GetDetailsView()->SetIsPropertyVisibleDelegate(FIsPropertyReadOnly::CreateSP(this, &SPluginPaths::HandleIsPropertyVisible))
96 Вызывает ExternalView->GetDetailsView()->ForceRefresh()
98 Объявляет — TSharedPtr<SWidget> CheckoutWidget;
99 Если (CanModifyProjectPaths())
101   Записывает в CheckoutWidget значение SNew(SSettingsEditorCheckoutNotice) .ConfigFilePath(FPaths::GetProjectFilePath())
105 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(24.f, 16.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Category title SNew(STextBlock) .Font(FAppStyle::GetFontStyle("SettingsEditor.CatgoryAndSectionFont")) .Text(LOCTEXT("SettingsTitle", "External Plugin Directories")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 5.f, 0.f, 0.f) [ // Category description SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("SettingsDescription", "Configure additional locations which should be enumerated for plugins.")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 8.f, 0.f) [ CheckoutWidget ? CheckoutWidget.ToSharedRef() : SNullWidget::NullWidget ] + SVerticalBox::Slot() .AutoHeight() [ ExternalView->GetWidget().ToSharedRef() ] ]
```

<a id="sym-177592"></a>

## SPluginPaths::NotifyPreChange

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 149 · function

```
void SPluginPaths::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 149–155

```
151 Вызывает FNotifyHook::NotifyPreChange(PropertyAboutToChange)
154 Записывает в PreviousExternalPathsForDiff значение GetExternalPaths()
```

<a id="sym-177593"></a>

## SPluginPaths::NotifyPostChange

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 157 · function

```
void SPluginPaths::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 157–250

```
159 Вызывает FNotifyHook::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
161 Если (InPropertyThatChanged == nullptr)
163   Завершает вызов без значения
166 Объявляет — const FName ActiveMemberName = InPropertyThatChanged->GetActiveMemberNode()->GetValue()->GetFName();
168 Объявляет — bool bPluginDirectoriesChanged = false;
170 Если (ActiveMemberName == ProjectPathsName)
172   Объявляет — const FString ProjectPath = FPaths::GetProjectFilePath();
173   Если (!SettingsHelpers::CheckOutOrAddFile(ProjectPath))
175     Вызывает SettingsHelpers::MakeWritable(ProjectPath)
178   Объявляет — TSet<FString> AddedPaths, RemovedPaths;
179   Вызывает DiffAddedAndRemoved( PreviousExternalPathsForDiff.AdditionalPluginDirectories, GetExternalPaths().AdditionalPluginDirectories, AddedPaths, RemovedPaths )
186   Если (AddedPaths.Num())
188     Вызывает UE_LOGFMT(LogPluginBrowser, Display, "Added project plugin directories: {AddedPaths}", FString::Join(AddedPaths, TEXT("; ")))
192   Если (RemovedPaths.Num())
194     Вызывает UE_LOGFMT(LogPluginBrowser, Display, "Removed project plugin directories: {RemovedPaths}", FString::Join(RemovedPaths, TEXT("; ")))
198   Объявляет — IProjectManager& ProjectManager = IProjectManager::Get();
199   Перебор — for (const FString& RemovedPath : RemovedPaths)
201     Обновляет bPluginDirectoriesChanged операцией |= с ProjectManager.UpdateAdditionalPluginDirectory(RemovedPath, false)
203   Перебор — for (const FString& AddedPath : AddedPaths)
205     Обновляет bPluginDirectoriesChanged операцией |= с ProjectManager.UpdateAdditionalPluginDirectory(AddedPath, true)
208 Иначе
208   Если (ActiveMemberName == UserPathsName)
210     Объявляет — TSet<FString> AddedPaths, RemovedPaths;
211     Вызывает DiffAddedAndRemoved( PreviousExternalPathsForDiff.UserPluginDirectories, GetExternalPaths().UserPluginDirectories, AddedPaths, RemovedPaths )
218     Если (AddedPaths.Num())
220       Вызывает UE_LOGFMT(LogPluginBrowser, Display, "Added user plugin directories: {AddedPaths}", FString::Join(AddedPaths, TEXT("; ")))
224     Если (RemovedPaths.Num())
226       Вызывает UE_LOGFMT(LogPluginBrowser, Display, "Removed user plugin directories: {RemovedPaths}", FString::Join(RemovedPaths, TEXT("; ")))
230     Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
231     Перебор — for (const FString& RemovedPath : RemovedPaths)
233       Обновляет bPluginDirectoriesChanged операцией |= с PluginManager.RemovePluginSearchPath(RemovedPath, false)
235     Перебор — for (const FString& AddedPath : AddedPaths)
237       Обновляет bPluginDirectoriesChanged операцией |= с PluginManager.AddPluginSearchPath(AddedPath, false)
240     Если (bPluginDirectoriesChanged)
242       Вызывает PluginManager.RefreshPluginsList()
246 Если (bPluginDirectoriesChanged)
248   Вызывает FPluginBrowserModule::Get().OnPluginDirectoriesChanged().Broadcast()
```

<a id="sym-177594"></a>

## SPluginPaths::GetExternalPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 253 · function

```
FPluginPaths_External & SPluginPaths::GetExternalPaths()
```

Границы Ctags · строки 253–257

```
255 Вызывает check(ExternalPathsStruct)
256 Возвращает *ExternalPathsStruct->Get()
```

<a id="sym-177595"></a>

## SPluginPaths::GetExternalPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 260 · function

```
const FPluginPaths_External & SPluginPaths::GetExternalPaths() const
```

Границы Ctags · строки 260–264

```
262 Вызывает check(ExternalPathsStruct)
263 Возвращает *ExternalPathsStruct->Get()
```

<a id="sym-177596"></a>

## SPluginPaths::CanModifyProjectPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 267 · function

```
bool SPluginPaths::CanModifyProjectPaths() const
```

AST · строки 267–280

```
270 Объявляет — bool bCanModifyProject = true;
271 Если (GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanModifyProjectPluginDirectoriesFromBrowser"), bCanModifyProject, GEditorIni))
273   Возвращает bCanModifyProject
277 Объявляет — bool bModifyPluginsEnabled = true;
278 Вызывает GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanModifyPluginsFromBrowser"), bModifyPluginsEnabled, GEditorIni)
279 Возвращает bModifyPluginsEnabled
```

<a id="sym-177597"></a>

## SPluginPaths::CanModifyUserPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 283 · function

```
bool SPluginPaths::CanModifyUserPaths() const
```

AST · строки 283–288

```
285 Объявляет — bool bCanModifyExternal = false;
286 Вызывает GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanModifyUserPluginDirectoriesFromBrowser"), bCanModifyExternal, GEditorIni)
287 Возвращает bCanModifyExternal
```

<a id="sym-177598"></a>

## SPluginPaths::ShouldShowProjectPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 291 · function

```
bool SPluginPaths::ShouldShowProjectPaths() const
```

AST · строки 291–294

```
293 Возвращает CanModifyProjectPaths() || (GetExternalPaths().AdditionalPluginDirectories.Num() > 0)
```

<a id="sym-177599"></a>

## SPluginPaths::ShouldShowUserPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 297 · function

```
bool SPluginPaths::ShouldShowUserPaths() const
```

AST · строки 297–300

```
299 Возвращает CanModifyUserPaths() || (GetExternalPaths().UserPluginDirectories.Num() > 0)
```

<a id="sym-177600"></a>

## SPluginPaths::HandleIsPropertyReadOnly

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 303 · function

```
bool SPluginPaths::HandleIsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 303–330

```
305 Объявляет — const FName PropertyName = InPropertyAndParent.Property.GetFName();
306 Объявляет — const FName ParentName = (InPropertyAndParent.ParentProperties.Num() > 0) ? InPropertyAndParent.ParentProperties[0]->GetFName() : NAME_None;
309 Если (PropertyName == ProjectPathsName || ParentName == ProjectPathsName)
311   Возвращает !CanModifyProjectPaths()
314 Если (PropertyName == UserPathsName || ParentName == UserPathsName)
316   Возвращает !CanModifyUserPaths()
319 Если (ParentName == CmdLinePathsName)
321   Возвращает true
324 Если (ParentName == EnvironmentPathsName)
326   Возвращает true
329 Возвращает false
```

<a id="sym-177601"></a>

## SPluginPaths::HandleIsPropertyVisible

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 333 · function

```
bool SPluginPaths::HandleIsPropertyVisible(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 333–350

```
335 Объявляет — const FName PropertyName = InPropertyAndParent.Property.GetFName();
336 Объявляет — const FName ParentName = (InPropertyAndParent.ParentProperties.Num() > 0) ? InPropertyAndParent.ParentProperties[0]->GetFName() : NAME_None;
339 Если (PropertyName == ProjectPathsName || ParentName == ProjectPathsName)
341   Возвращает ShouldShowProjectPaths()
344 Если (PropertyName == UserPathsName || ParentName == UserPathsName)
346   Возвращает ShouldShowUserPaths()
349 Возвращает true
```

<a id="sym-177602"></a>

## SPluginPaths::DiffAddedAndRemoved

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.cpp, строка 353 · function

```
void SPluginPaths::DiffAddedAndRemoved(const TArray<FDirectoryPath> & InBefore,const TArray<FDirectoryPath> & InAfter,TSet<FString> & OutAdded,TSet<FString> & OutRemoved)
```

AST · строки 353–381

```
359 Объявляет — TSet<FString> BeforeSet;
360 Вызывает BeforeSet.Reserve(InBefore.Num())
361 Перебор — for (const FDirectoryPath& BeforePath : InBefore)
363   Если (!BeforePath.Path.IsEmpty())
365     Вызывает BeforeSet.Add(BeforePath.Path)
369 Объявляет — TSet<FString> AfterSet;
370 Вызывает AfterSet.Reserve(InAfter.Num())
371 Перебор — for (const FDirectoryPath& AfterPath : InAfter)
373   Если (!AfterPath.Path.IsEmpty())
375     Вызывает AfterSet.Add(AfterPath.Path)
379 Записывает в OutAdded значение AfterSet.Difference(BeforeSet)
380 Записывает в OutRemoved значение BeforeSet.Difference(AfterSet)
```

<a id="sym-177603"></a>

## SPluginPaths::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 49 · function

```
SPluginPaths::SLATE_BEGIN_ARGS(SPluginPaths)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-177604"></a>

## SPluginPaths::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 53 · prototype

```
void SPluginPaths::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0178.md#sym-177591)

<a id="sym-177605"></a>

## SPluginPaths::NotifyPreChange

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 56 · prototype

```
void SPluginPaths::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0178.md#sym-177592)

Комментарий исходника

```
~ BEGIN FNotifyHook interface
```

<a id="sym-177606"></a>

## SPluginPaths::NotifyPostChange

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 57 · prototype

```
void SPluginPaths::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0178.md#sym-177593)

<a id="sym-177607"></a>

## SPluginPaths::GetExternalPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 62 · prototype

```
FPluginPaths_External & SPluginPaths::GetExternalPaths()
```

[Разбор связанной реализации](symbols-0178.md#sym-177594)

Комментарий исходника

```
Mutable convenience getter for ExternalPathsStruct TStructOnScope.
```

<a id="sym-177608"></a>

## SPluginPaths::GetExternalPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 64 · prototype

```
const FPluginPaths_External & SPluginPaths::GetExternalPaths() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177595)

Комментарий исходника

```
Const convenience getter for ExternalPathsStruct TStructOnScope.
```

<a id="sym-177609"></a>

## SPluginPaths::CanModifyProjectPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 66 · prototype

```
bool SPluginPaths::CanModifyProjectPaths() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177596)

<a id="sym-177610"></a>

## SPluginPaths::CanModifyUserPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 67 · prototype

```
bool SPluginPaths::CanModifyUserPaths() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177597)

<a id="sym-177611"></a>

## SPluginPaths::ShouldShowProjectPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 68 · prototype

```
bool SPluginPaths::ShouldShowProjectPaths() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177598)

<a id="sym-177612"></a>

## SPluginPaths::ShouldShowUserPaths

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 69 · prototype

```
bool SPluginPaths::ShouldShowUserPaths() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177599)

<a id="sym-177613"></a>

## SPluginPaths::HandleIsPropertyReadOnly

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 72 · prototype

```
bool SPluginPaths::HandleIsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177600)

Комментарий исходника

```
Details view read-only delegate.
```

<a id="sym-177614"></a>

## SPluginPaths::HandleIsPropertyVisible

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 75 · prototype

```
bool SPluginPaths::HandleIsPropertyVisible(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177601)

Комментарий исходника

```
Details view visibility delegate.
```

<a id="sym-177615"></a>

## SPluginPaths::DiffAddedAndRemoved

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginPaths.h, строка 78 · prototype

```
void SPluginPaths::DiffAddedAndRemoved(const TArray<FDirectoryPath> & InBefore,const TArray<FDirectoryPath> & InAfter,TSet<FString> & OutAdded,TSet<FString> & OutRemoved)
```

[Разбор связанной реализации](symbols-0178.md#sym-177602)

Комментарий исходника

```
Given two FDirectoryPath arrays, indicate what path strings were added/removed from InAfter compared to InBefore.
```

<a id="sym-177616"></a>

## SPluginTile::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 31 · function

```
void SPluginTile::Construct(const FArguments & Args,const TSharedRef<SPluginTileList> Owner,TSharedRef<IPlugin> InPlugin)
```

AST · строки 31–37

```
33 Записывает в OwnerWeak значение Owner
34 Записывает в Plugin значение InPlugin
36 Вызывает RecreateWidgets()
```

<a id="sym-177617"></a>

## SPluginTile::GetPluginNameText

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 39 · function

```
FText SPluginTile::GetPluginNameText() const
```

AST · строки 39–42

```
41 Возвращает FText::FromString(Plugin->GetFriendlyName())
```

<a id="sym-177618"></a>

## SPluginTile::RecreateWidgets

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 44 · function

```
void SPluginTile::RecreateWidgets()
```

AST · строки 44–520

```
46 Объявляет — const float PaddingAmount = FPluginStyle::Get()->GetFloat( "PluginTile.Padding" );
47 Объявляет — const float ThumbnailImageSize = FPluginStyle::Get()->GetFloat( "PluginTile.ThumbnailImageSize" );
48 Объявляет — const float HorizontalTilePadding = FPluginStyle::Get()->GetFloat("PluginTile.HorizontalTilePadding");
49 Объявляет — const float VerticalTilePadding = FPluginStyle::Get()->GetFloat("PluginTile.VerticalTilePadding");
57 Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
60 Объявляет — FString Icon128FilePath = Plugin->GetBaseDir() / TEXT("Resources/Icon128.png");
62 Объявляет — const FName BrushName(*Icon128FilePath);
63 Объявляет — const FIntPoint Size = FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(BrushName);
65 Если ((Size.X > 0) && (Size.Y > 0))
67   Записывает в PluginIconDynamicImageBrush значение MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(Size.X, Size.Y)))
70 Объявляет — const bool bIsNewPlugin = FPluginBrowserModule::Get().IsNewlyInstalledPlugin(Plugin->GetName());
73 Объявляет — TSharedPtr<SWidget> SupportWidget;
75 Если (PluginDescriptor.SupportURL.IsEmpty() || !PluginDescriptor.SupportURL.StartsWith("https://"))
77   Записывает в SupportWidget значение SNullWidget::NullWidget
79 Иначе
81   Объявляет — FString SupportURL = PluginDescriptor.SupportURL;
82   Записывает в SupportWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Comment")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .Text(LOCTEXT("SupportLink", "Support")) .ToolTipText(FText::Format(LOCTEXT("NavigateToSupportURL", "Open the plug-in's online support ({0})"), FText::FromString(SupportURL))) .OnNavigate_Lambda([=]() { FPlatformProcess::LaunchURL(*SupportURL, nullptr, nullptr); }) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") ]
108 Объявляет — TSharedPtr<SWidget> DocumentationWidget;
110 Если (PluginDescriptor.DocsURL.IsEmpty() || !PluginDescriptor.DocsURL.StartsWith("https://"))
112   Записывает в DocumentationWidget значение SNullWidget::NullWidget
114 Иначе
116   Объявляет — FString DocsURL = PluginDescriptor.DocsURL;
117   Записывает в DocumentationWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Documentation")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .Text(LOCTEXT("DocumentationLink", "Documentation")) .ToolTipText(FText::Format(LOCTEXT("NavigateToDocumentation", "Open the plug-in's online documentation ({0})"), FText::FromString(DocsURL))) .OnNavigate_Lambda([=]() { FPlatformProcess::LaunchURL(*DocsURL, nullptr, nullptr); }) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") ]
143 Объявляет — TSharedPtr<SWidget> CreatedByWidget;
145 Если (PluginDescriptor.CreatedBy.IsEmpty())
147   Записывает в CreatedByWidget значение SNullWidget::NullWidget
149 Иначе
149   Если (PluginDescriptor.CreatedByURL.IsEmpty() || !PluginDescriptor.CreatedByURL.StartsWith("https://"))
151     Записывает в CreatedByWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(PluginDescriptor.CreatedBy)) ]
162   Иначе
164     Объявляет — FString CreatedByURL = PluginDescriptor.CreatedByURL;
165     Записывает в CreatedByWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .Text(FText::FromString(PluginDescriptor.CreatedBy)) .ToolTipText(FText::Format(LOCTEXT("NavigateToCreatedByURL", "Visit the vendor's web site ({0})"), FText::FromString(CreatedByURL))) .OnNavigate_Lambda([=]() { FPlatformProcess::LaunchURL(*CreatedByURL, nullptr, nullptr); }) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.OpenInBrowser")) ]
190 Объявляет — TSharedRef<SWidget> RestrictedPluginWidget = SNullWidget::NullWidget;
191 Если (FPaths::IsRestrictedPath(Plugin->GetDescriptorFileName()))
193   Записывает в RestrictedPluginWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(0.0f, 0.0f, 8.0f, 0.f) [ SNew(SBorder) .BorderImage(FPluginStyle::Get()->GetBrush("PluginTile.RestrictedBorderImage")) .Padding(FMargin(8.f, 1.f, 8.f, 2.f)) [ SNew(STextBlock) .TextStyle(FPluginStyle::Get(), "PluginTile.BetaText") .Text(LOCTEXT("PluginRestrictedText", "Restricted")) .ToolTipText(FText::AsCultureInvariant(Plugin->GetDescriptorFileName())) ] ]
212 Объявляет — TSharedPtr<SWidget> ReferenceViewerWidget = SNullWidget::NullWidget;
213 Если (FPluginBrowserModule::Get().OnLaunchReferenceViewerDelegate().IsBound())
215   Записывает в ReferenceViewerWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("ContentBrowser.ReferenceViewer")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .OnNavigate(this, &SPluginTile::OnOpenPluginReferenceViewer) .Text(LOCTEXT("PluginReferenceViewer", "Reference Viewer")) .ToolTipText(LOCTEXT("NavigateToPluginReferenceViewer", "Launches the plugin reference viewer showing this plugins' references")) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") ]
239 Объявляет — TSharedRef<SHorizontalBox> MiscLinks = SNew(SHorizontalBox);
242 Операция — MiscLinks->AddSlot() .Padding(PaddingAmount, PaddingAmount, PaddingAmount + 14.f, PaddingAmount) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SHorizontalBox) .Visibility(this, &SPluginTile::GetAuthoringButtonsVisibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Edit")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .OnNavigate(this, &SPluginTile::OnEditPlugin) .Text(LOCTEXT("EditPlugin", "Edit")) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") ] ]
271 Операция — MiscLinks->AddSlot() .AutoWidth() .Padding(PaddingAmount, PaddingAmount, PaddingAmount + 14.f, PaddingAmount) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) .Visibility(this, &SPluginTile::GetAuthoringButtonsVisibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Package")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHyperlink) .OnNavigate(this, &SPluginTile::OnPackagePlugin) .Text(LOCTEXT("PackagePlugin", "Package")) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") ] ]
299 Если (ReferenceViewerWidget != SNullWidget::NullWidget)
301   Операция — MiscLinks->AddSlot() .AutoWidth() .Padding(PaddingAmount, PaddingAmount, PaddingAmount + 14.f, PaddingAmount) .HAlign(HAlign_Left) [ ReferenceViewerWidget.ToSharedRef() ]
310 Если (DocumentationWidget != SNullWidget::NullWidget)
312   Операция — MiscLinks->AddSlot() .AutoWidth() .Padding(PaddingAmount, PaddingAmount, PaddingAmount + 14.f, PaddingAmount) .HAlign(HAlign_Left) [ DocumentationWidget.ToSharedRef() ]
322 Если (SupportWidget != SNullWidget::NullWidget)
324   Операция — MiscLinks->AddSlot() .AutoWidth() .Padding(PaddingAmount, PaddingAmount, PaddingAmount + 14.f, PaddingAmount) .HAlign(HAlign_Left) [ SupportWidget.ToSharedRef() ]
333 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(HorizontalTilePadding, VerticalTilePadding)) [ SNew(SBorder) .BorderImage(FPluginStyle::Get()->GetBrush("PluginTile.BorderImage")) .Padding(PaddingAmount) [ SNew(SHorizontalBox) // Enable checkbox + SHorizontalBox::Slot() .Padding(FMargin(18, 0, 17, 0)) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SPluginTile::OnEnablePluginCheckboxChanged) .IsChecked(this, &SPluginTile::IsPluginEnabled) .IsEnabled(this, &SPluginTile::CanModifyPlugins) .ToolTipText(CanModifyPlugins() ? LOCTEXT("EnableDisableButtonToolTip", "Toggles whether this plugin is enabled for your current project.  You may need to restart the program for this change to take effect.") : LOCTEXT("NonEditableButtonToolTip", "Editing plugin enabled/disabled state from the Plugin Browser has been disabled for this project.")) ] // Thumbnail image + SHorizontalBox::Slot() .Padding(PaddingAmount, PaddingAmount + 4.f, PaddingAmount + 10.f, PaddingAmount) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SBox) .WidthOverride(ThumbnailImageSize) .HeightOverride(ThumbnailImageSize) [ SNew(SBorder) .BorderImage(FPluginStyle::Get()->GetBrush("PluginTile.ThumbnailBorderImage")) [ SNew(SImage) .Image(PluginIconDynamicImageBrush.IsValid() ? PluginIconDynamicImageBrush.Get() : FPluginStyle::Get()->GetBrush("PluginTile.ThumbnailImageFallBack")) ] ] ] +SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Friendly name +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(PaddingAmount, PaddingAmount + 3.f, PaddingAmount + 8.f, 0.f) [ SNew(STextBlock) .Text(GetPluginNameText()) .HighlightText_Raw(&OwnerWeak.Pin()->GetOwner().GetPluginTextFilter(), &FPluginTextFilter::GetRawFilterText) .TextStyle(FPluginStyle::Get(), "PluginTile.NameText") ] // "NEW!" label + SHorizontalBox::Slot() .AutoWidth() .Padding(0, PaddingAmount, bIsNewPlugin ? 8.f : 0.f, 0) // Extra Padding to the right if new label is visible .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(FMargin(8.f, 1.f, 8.f, 2.f)) .BorderImage(FPluginStyle::Get()->GetBrush("PluginTile.NewLabelBorderImage")) [ SNew(STextBlock) .Visibility(bIsNewPlugin ? EVisibility::Visible : EVisibility::Collapsed) .Text(LOCTEXT("PluginNewLabel", "New")) .TextStyle(FPluginStyle::Get(), "PluginTile.BetaText") ] ] // noredist/restricted label + SHorizontalBox::Slot() .AutoWidth() .Padding(0, PaddingAmount, 0, 0) .VAlign(VAlign_Center) [ RestrictedPluginWidget ] // beta version label + SHorizontalBox::Slot() .AutoWidth() .Padding(0, PaddingAmount, 0, 0) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FPluginStyle::Get()->GetBrush(PluginDescriptor.bIsExperimentalVersion ? "PluginTile.ExperimentalBorderImage" : "PluginTile.BetaBorderImage")) .Visibility((PluginDescriptor.bIsBetaVersion || PluginDescriptor.bIsExperimentalVersion) ? EVisibility::Visible : EVisibility::Collapsed) .Padding(FMargin(8.f, 1.f, 8.f, 2.f)) [ SNew(STextBlock) .TextStyle(FPluginStyle::Get(), "PluginTile.BetaText") .Text(PluginDescriptor.bIsExperimentalVersion ? LOCTEXT("PluginExperimentalVersionText", "Experimental") : LOCTEXT("PluginBetaVersionText", "Beta")) .ToolTipText(this, &SPluginTile::GetBetaOrExperimentalHelpText) ] ] // Gap + SHorizontalBox::Slot() [ SNew(SSpacer) ] // Version + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(PaddingAmount, PaddingAmount, PaddingAmount, 0) .AutoWidth() [ SNew(SHorizontalBox) // version number + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Bottom ) .Padding(0.0f, 6.0f, 0.0f, 1.0f) // Lower padding to align font with version number base [ SNew(STextBlock) .Text(LOCTEXT("PluginVersionLabel", "Version ")) .TextStyle(FPluginStyle::Get(), "PluginTile.VersionNumberText") ] + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Bottom ) .Padding( 0.0f, 3.0f, 16.0f, 1.0f ) // Extra padding from the right edge [ SNew(STextBlock) .Text(FText::FromString(PluginDescriptor.VersionName)) .TextStyle(FPluginStyle::Get(), "PluginTile.VersionNumberText") ] ] ] + SVerticalBox::Slot() [ SNew(SVerticalBox) // Description + SVerticalBox::Slot() .Padding( PaddingAmount, 0, PaddingAmount, PaddingAmount) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(PluginDescriptor.Description)) .HighlightText_Raw(&OwnerWeak.Pin()->GetOwner().GetPluginTextFilter(), &FPluginTextFilter::GetRawFilterText) .AutoWrapText(true) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(PaddingAmount + 14.f, 0.f, PaddingAmount + 14.f, 0.f) [ CreatedByWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(PaddingAmount, PaddingAmount + 5.f, PaddingAmount, PaddingAmount + 4.f) .AutoHeight() [ MiscLinks ] ] ] ] ] ]
```

<a id="sym-177619"></a>

## SPluginTile::RecreateWidgets::__anonebef639b0102

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 101 · function

```
SPluginTile::RecreateWidgets::__anonebef639b0102()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [=]
101 Вызывает FPlatformProcess::LaunchURL(*SupportURL, nullptr, nullptr)
```

<a id="sym-177620"></a>

## SPluginTile::RecreateWidgets::__anonebef639b0202

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 136 · function

```
SPluginTile::RecreateWidgets::__anonebef639b0202()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [=]
136 Вызывает FPlatformProcess::LaunchURL(*DocsURL, nullptr, nullptr)
```

<a id="sym-177621"></a>

## SPluginTile::RecreateWidgets::__anonebef639b0302

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 174 · function

```
SPluginTile::RecreateWidgets::__anonebef639b0302()
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [=]
174 Вызывает FPlatformProcess::LaunchURL(*CreatedByURL, nullptr, nullptr)
```

<a id="sym-177622"></a>

## SPluginTile::CanModifyPlugins

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 522 · function

```
bool SPluginTile::CanModifyPlugins() const
```

AST · строки 522–527

```
524 Объявляет — bool bValue = true;
525 Вызывает GConfig->GetBool(TEXT("EditorSettings"), TEXT("bCanModifyPluginsFromBrowser"), bValue, GEditorIni)
526 Возвращает bValue
```

<a id="sym-177623"></a>

## SPluginTile::IsPluginEnabled

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 529 · function

```
ECheckBoxState SPluginTile::IsPluginEnabled() const
```

AST · строки 529–540

```
531 Объявляет — FPluginBrowserModule& PluginBrowserModule = FPluginBrowserModule::Get();
532 Если (PluginBrowserModule.HasPluginPendingEnable(Plugin->GetName()))
534   Возвращает PluginBrowserModule.GetPluginPendingEnableState(Plugin->GetName()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
536 Иначе
538   Возвращает Plugin->IsEnabled()? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-177624"></a>

## FindPluginDependencies

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 542 · function

```
void FindPluginDependencies(const FString & Name,TSet<FString> & Dependencies,TMap<FString,IPlugin * > & NameToPlugin)
```

AST · строки 542–556

```
544 Объявляет — IPlugin* Plugin = NameToPlugin.FindRef(Name);
545 Если (Plugin != nullptr)
547   Перебор — for (const FPluginReferenceDescriptor& Reference : Plugin->GetDescriptor().Plugins)
549     Если (Reference.bEnabled && !Dependencies.Contains(Reference.Name))
551       Вызывает Dependencies.Add(Reference.Name)
552       Вызывает FindPluginDependencies(Reference.Name, Dependencies, NameToPlugin)
```

<a id="sym-177625"></a>

## SPluginTile::OnEnablePluginCheckboxChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 558 · function

```
void SPluginTile::OnEnablePluginCheckboxChanged(ECheckBoxState NewCheckedState)
```

AST · строки 558–657

```
560 Если (!CanModifyPlugins())
562   Завершает вызов без значения
565 Объявляет — const bool bNewEnabledState = NewCheckedState == ECheckBoxState::Checked;
567 Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
569 Если (bNewEnabledState)
572   Если (PluginDescriptor.bIsExperimentalVersion)
574     Объявляет — FText WarningMessage = FText::Format(LOCTEXT("Warning_EnablingExperimentalPlugin", "Plugin '{0}' is an experimental version. {1} Are you sure you want to enable the plugin?"), GetPluginNameText(), GetBetaOrExperimentalHelpText());
575     Если (EAppReturnType::No == FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage))
577       Завершает вызов без значения
580   Иначе
580     Если (PluginDescriptor.bIsBetaVersion)
582       Объявляет — FText WarningMessage = FText::Format(LOCTEXT("Warning_EnablingBetaPlugin", "Plugin '{0}' is a beta version. {1} Are you sure you want to enable the plugin?"), GetPluginNameText(), GetBetaOrExperimentalHelpText());
583       Если (EAppReturnType::No == FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage))
585         Завершает вызов без значения
589 Иначе
592   Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPlugins();
595   Объявляет — TMap<FString, IPlugin*> NameToPlugin;
596   Перебор — for (TSharedRef<IPlugin>& EnabledPlugin : EnabledPlugins)
598     Записывает в NameToPlugin.FindOrAdd(EnabledPlugin->GetName()) значение &(EnabledPlugin.Get())
602   Объявляет — TArray<FString> DependentPluginNames;
603   Перебор — for (TSharedRef<IPlugin>& EnabledPlugin : EnabledPlugins)
605     Объявляет — FString EnabledPluginName = EnabledPlugin->GetName();
607     Объявляет — TSet<FString> Dependencies;
608     Вызывает FindPluginDependencies(EnabledPluginName, Dependencies, NameToPlugin)
610     Если (Dependencies.Num() > 0 && Dependencies.Contains(Plugin->GetName()))
612       Объявляет — FText Caption = LOCTEXT("DisableDependenciesCaption", "Disable Dependencies");
613       Объявляет — FText Message = FText::Format(LOCTEXT("DisableDependenciesMessage", "This plugin is required by {0}. Would you like to disable it as well?"), FText::FromString(EnabledPluginName));
614       Если (FMessageDialog::Open(EAppMsgType::YesNo, Message, Caption) == EAppReturnType::No)
616         Завершает вызов без значения
618       Вызывает DependentPluginNames.Add(EnabledPluginName)
623   Перебор — for (const FString& DependentPluginName : DependentPluginNames)
625     Объявляет — FText FailureMessage;
626     Если (!IProjectManager::Get().SetPluginEnabled(DependentPluginName, false, FailureMessage))
628       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureMessage)
631     Объявляет — TSharedPtr<IPlugin> DependentPlugin = IPluginManager::Get().FindPlugin(DependentPluginName);
632     Если (DependentPlugin.IsValid())
634       Вызывает FPluginBrowserModule::Get().SetPluginPendingEnableState(DependentPluginName, DependentPlugin->IsEnabled(), false)
640 Объявляет — FText FailMessage;
641 Объявляет — bool bSuccess = IProjectManager::Get().SetPluginEnabled(Plugin->GetName(), bNewEnabledState, FailMessage);
643 Если (bSuccess && IProjectManager::Get().IsCurrentProjectDirty())
645   Вызывает FGameProjectGenerationModule::Get().TryMakeProjectFileWriteable(FPaths::GetProjectFilePath())
646   Записывает в bSuccess значение IProjectManager::Get().SaveCurrentProjectToDisk(FailMessage)
649 Если (bSuccess)
651   Вызывает FPluginBrowserModule::Get().SetPluginPendingEnableState(Plugin->GetName(), Plugin->IsEnabled(), bNewEnabledState)
653 Иначе
655   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailMessage)
```

<a id="sym-177626"></a>

## SPluginTile::GetAuthoringButtonsVisibility

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 659 · function

```
EVisibility SPluginTile::GetAuthoringButtonsVisibility() const
```

AST · строки 659–670

```
661 Если (FApp::IsEngineInstalled() && Plugin->GetLoadedFrom() == EPluginLoadedFrom::Engine)
663   Возвращает EVisibility::Collapsed
665 Если (FApp::IsInstalled() && Plugin->GetType() != EPluginType::Mod)
667   Возвращает EVisibility::Collapsed
669 Возвращает EVisibility::Visible
```

<a id="sym-177627"></a>

## SPluginTile::OnEditPlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 672 · function

```
void SPluginTile::OnEditPlugin()
```

AST · строки 672–675

```
674 Вызывает FPluginBrowserModule::Get().OpenPluginEditor(Plugin.ToSharedRef(), OwnerWeak.Pin(), FSimpleDelegate::CreateRaw(this, &SPluginTile::OnEditPluginFinished))
```

<a id="sym-177628"></a>

## SPluginTile::OnEditPluginFinished

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 677 · function

```
void SPluginTile::OnEditPluginFinished()
```

AST · строки 677–687

```
680 Вызывает RecreateWidgets()
683 Если (OwnerWeak.IsValid())
685   Вызывает OwnerWeak.Pin()->GetOwner().SetNeedsRefresh()
```

<a id="sym-177629"></a>

## SPluginTile::OnPackagePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 689 · function

```
void SPluginTile::OnPackagePlugin()
```

AST · строки 689–695

```
691 Если (ensure(Plugin.IsValid()))
693   Вызывает PluginActions::PackagePlugin(Plugin.ToSharedRef(), AsShared())
```

<a id="sym-177630"></a>

## SPluginTile::OnOpenPluginReferenceViewer

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 697 · function

```
void SPluginTile::OnOpenPluginReferenceViewer()
```

AST · строки 697–700

```
699 Вызывает FPluginBrowserModule::Get().OnLaunchReferenceViewerDelegate().Execute(Plugin)
```

<a id="sym-177631"></a>

## SPluginTile::GetBetaOrExperimentalHelpText

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.cpp, строка 702 · function

```
FText SPluginTile::GetBetaOrExperimentalHelpText() const
```

AST · строки 702–720

```
704 Если (!Plugin)
706   Возвращает FText()
709 Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
710 Если (PluginDescriptor.bIsExperimentalVersion)
712   Возвращает LOCTEXT("Description_ExperimentalPlugin", "Epic does not recommend shipping projects with experimental plugins. APIs, features, and the plugin itself are subject to change or be removed without notice.")
714 Если (PluginDescriptor.bIsBetaVersion)
716   Возвращает LOCTEXT("Description_BetaPlugin", "Epic recommends using caution when shipping projects with beta plugins. Beta plugins support backwards compatibility for assets and APIs, but performance, stability, and platform support may not be shipping quality.")
719 Возвращает FText()
```

<a id="sym-177632"></a>

## SPluginTile::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 18 · function

```
SPluginTile::SLATE_BEGIN_ARGS(SPluginTile)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-177633"></a>

## SPluginTile::SLATE_END_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 22 · prototype

```
SPluginTile::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-177634"></a>

## SPluginTile::GetPluginNameText

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 31 · prototype

```
FText SPluginTile::GetPluginNameText() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177617)

Комментарий исходника

```
Returns text to display for the plugin name.
```

<a id="sym-177635"></a>

## SPluginTile::RecreateWidgets

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 34 · prototype

```
void SPluginTile::RecreateWidgets()
```

[Разбор связанной реализации](symbols-0178.md#sym-177618)

Комментарий исходника

```
Updates the contents of this tile
```

<a id="sym-177636"></a>

## SPluginTile::CanModifyPlugins

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 37 · prototype

```
bool SPluginTile::CanModifyPlugins() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177622)

Комментарий исходника

```
Returns whether users are able to modify the enabled/disabled state of plugins from the plugin browser
```

<a id="sym-177637"></a>

## SPluginTile::IsPluginEnabled

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 40 · prototype

```
ECheckBoxState SPluginTile::IsPluginEnabled() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177623)

Комментарий исходника

```
Returns the checked state for the enabled checkbox
```

<a id="sym-177638"></a>

## SPluginTile::OnEnablePluginCheckboxChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 43 · prototype

```
void SPluginTile::OnEnablePluginCheckboxChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0178.md#sym-177625)

Комментарий исходника

```
Called when the enabled checkbox is clicked
```

<a id="sym-177639"></a>

## SPluginTile::GetAuthoringButtonsVisibility

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 46 · prototype

```
EVisibility SPluginTile::GetAuthoringButtonsVisibility() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177626)

Комментарий исходника

```
Used to determine whether to show the edit and package buttons for this plugin
```

<a id="sym-177640"></a>

## SPluginTile::OnEditPlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 49 · prototype

```
void SPluginTile::OnEditPlugin()
```

[Разбор связанной реализации](symbols-0178.md#sym-177627)

Комментарий исходника

```
Called when the 'edit' hyperlink is clicked
```

<a id="sym-177641"></a>

## SPluginTile::OnEditPluginFinished

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 52 · prototype

```
void SPluginTile::OnEditPluginFinished()
```

[Разбор связанной реализации](symbols-0178.md#sym-177628)

Комментарий исходника

```
Called when the edit window is committed
```

<a id="sym-177642"></a>

## SPluginTile::OnPackagePlugin

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 55 · prototype

```
void SPluginTile::OnPackagePlugin()
```

[Разбор связанной реализации](symbols-0178.md#sym-177629)

Комментарий исходника

```
Called when the 'package' hyperlink is clicked
```

<a id="sym-177643"></a>

## SPluginTile::OnOpenPluginReferenceViewer

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 58 · prototype

```
void SPluginTile::OnOpenPluginReferenceViewer()
```

[Разбор связанной реализации](symbols-0178.md#sym-177630)

Комментарий исходника

```
Called when the "reference viewer' hyperlink is clicked
```

<a id="sym-177644"></a>

## SPluginTile::GetBetaOrExperimentalHelpText

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTile.h, строка 61 · prototype

```
FText SPluginTile::GetBetaOrExperimentalHelpText() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177631)

Комментарий исходника

```
Called when the beta or experimental flags are hovered over, or when a beta or experimental plugin is enabled
```

<a id="sym-177645"></a>

## SPluginTileList::Construct

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 17 · function

```
void SPluginTileList::Construct(const FArguments & Args,const TSharedRef<SPluginBrowser> Owner)
```

AST · строки 17–43

```
19 Записывает в OwnerWeak значение Owner
22 Вызывает Owner->GetPluginTextFilter().OnChanged().AddSP( this, &SPluginTileList::OnPluginTextFilterChanged )
24 Записывает в bIsActiveTimerRegistered значение false
25 Вызывает RebuildAndFilterPluginList()
29 Записывает в PluginListView значение SNew( SListView<TSharedRef<IPlugin>> ) .SelectionMode( ESelectionMode::None ) // No need to select plugins! .ListItemsSource( &PluginListItems ) .OnGenerateRow( this, &SPluginTileList::PluginListView_OnGenerateRow ) .ListViewStyle( FAppStyle::Get(), "SimpleListView" )
36 Объявляет — TSharedPtr<SScrollBorder> ChildWidget = SNew(SScrollBorder, PluginListView.ToSharedRef()) .BorderFadeDistance(this, &SPluginTileList::GetListBorderFadeDistance) [ PluginListView.ToSharedRef() ];
42 Вызывает ChildSlot.AttachWidget(ChildWidget.ToSharedRef())
```

<a id="sym-177646"></a>

## SPluginTileList::~SPluginTileList

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 46 · function

```
SPluginTileList::~SPluginTileList()
```

AST · строки 46–53

```
48 Объявляет — const TSharedPtr< SPluginBrowser > Owner( OwnerWeak.Pin() );
49 Если ( Owner.IsValid() )
51   Вызывает Owner->GetPluginTextFilter().OnChanged().RemoveAll( this )
```

<a id="sym-177647"></a>

## SPluginTileList::GetOwner

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 57 · function

```
SPluginBrowser & SPluginTileList::GetOwner()
```

Границы Ctags · строки 57–60

```
59 Возвращает *OwnerWeak.Pin()
```

<a id="sym-177648"></a>

## SPluginTileList::PluginListView_OnGenerateRow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 63 · function

```
TSharedRef<ITableRow> SPluginTileList::PluginListView_OnGenerateRow(TSharedRef<IPlugin> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 63–70

```
65 Возвращает SNew( STableRow< TSharedRef<IPlugin> >, OwnerTable ) [ SNew( SPluginTile, SharedThis( this ), Item ) ]
```

<a id="sym-177649"></a>

## SPluginTileList::RebuildAndFilterPluginList

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 74 · function

```
void SPluginTileList::RebuildAndFilterPluginList()
```

AST · строки 74–112

```
78 Вызывает PluginListItems.Reset()
81 Объявляет — const TSharedPtr<FPluginCategory>& SelectedCategory = OwnerWeak.Pin()->GetSelectedCategory();
82 Если ( SelectedCategory.IsValid() )
84   Перебор — for(TSharedRef<IPlugin> Plugin: SelectedCategory->Plugins)
86     Если (OwnerWeak.Pin()->GetPluginTextFilter().PassesFilter(&Plugin.Get()))
88       Вызывает PluginListItems.Add(Plugin)
95 Операция — struct FPluginListItemSorter { bool operator()(const TSharedRef<IPlugin>& A, const TSharedRef<IPlugin>& B) const { return A->GetFriendlyName() < B->GetFriendlyName(); } }
102 Вызывает PluginListItems.Sort( FPluginListItemSorter() )
108 Если ( PluginListView.IsValid() )
110   Вызывает PluginListView->RequestListRefresh()
```

<a id="sym-177650"></a>

## SPluginTileList::RebuildAndFilterPluginList::FPluginListItemSorter::operator ()

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 97 · function

```
bool SPluginTileList::RebuildAndFilterPluginList::FPluginListItemSorter::operator ()(const TSharedRef<IPlugin> & A,const TSharedRef<IPlugin> & B) const
```

AST · строки 97–100

```
99 Возвращает A->GetFriendlyName() < B->GetFriendlyName()
```

<a id="sym-177651"></a>

## SPluginTileList::TriggerListRebuild

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 114 · function

```
EActiveTimerReturnType SPluginTileList::TriggerListRebuild(double InCurrentTime,float InDeltaTime)
```

AST · строки 114–120

```
116 Вызывает RebuildAndFilterPluginList()
118 Записывает в bIsActiveTimerRegistered значение false
119 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-177652"></a>

## SPluginTileList::OnPluginTextFilterChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 122 · function

```
void SPluginTileList::OnPluginTextFilterChanged()
```

Передаёт управление SetNeedsRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает SetNeedsRefresh()
```

<a id="sym-177653"></a>

## SPluginTileList::SetNeedsRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 128 · function

```
void SPluginTileList::SetNeedsRefresh()
```

AST · строки 128–135

```
130 Если (!bIsActiveTimerRegistered)
132   Записывает в bIsActiveTimerRegistered значение true
133   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SPluginTileList::TriggerListRebuild))
```

<a id="sym-177654"></a>

## SPluginTileList::GetListBorderFadeDistance

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.cpp, строка 137 · function

```
FVector2D SPluginTileList::GetListBorderFadeDistance() const
```

AST · строки 137–143

```
140 Объявляет — FVector2D ReturnVal = FPluginBrowserModule::Get().ShowPendingRestart() ? FVector2D(0.01f, 0.01f) : FVector2D(-1.0f, -1.0f);
142 Возвращает ReturnVal
```

<a id="sym-177655"></a>

## SPluginTileList::SLATE_BEGIN_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 19 · function

```
SPluginTileList::SLATE_BEGIN_ARGS(SPluginTileList)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-177656"></a>

## SPluginTileList::SLATE_END_ARGS

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 23 · prototype

```
SPluginTileList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-177657"></a>

## SPluginTileList::~SPluginTileList

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 29 · prototype

```
SPluginTileList::~SPluginTileList()
```

[Разбор связанной реализации](symbols-0178.md#sym-177646)

Комментарий исходника

```
Destructor
```

<a id="sym-177658"></a>

## SPluginTileList::GetOwner

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 32 · prototype

```
SPluginBrowser & SPluginTileList::GetOwner()
```

[Разбор связанной реализации](symbols-0178.md#sym-177647)

Комментарий исходника

```
@return Gets the owner of this list
```

<a id="sym-177659"></a>

## SPluginTileList::SetNeedsRefresh

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 35 · prototype

```
void SPluginTileList::SetNeedsRefresh()
```

[Разбор связанной реализации](symbols-0178.md#sym-177653)

Комментарий исходника

```
Called to invalidate the list
```

<a id="sym-177660"></a>

## SPluginTileList::OnPluginTextFilterChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 41 · prototype

```
void SPluginTileList::OnPluginTextFilterChanged()
```

[Разбор связанной реализации](symbols-0178.md#sym-177652)

Комментарий исходника

```
Called when the plugin text filter has changed what its filtering
```

<a id="sym-177661"></a>

## SPluginTileList::PluginListView_OnGenerateRow

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 44 · prototype

```
TSharedRef<ITableRow> SPluginTileList::PluginListView_OnGenerateRow(TSharedRef<IPlugin> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0178.md#sym-177648)

Комментарий исходника

```
Called to generate a widget for the specified list item
```

<a id="sym-177662"></a>

## SPluginTileList::RebuildAndFilterPluginList

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 47 · prototype

```
void SPluginTileList::RebuildAndFilterPluginList()
```

[Разбор связанной реализации](symbols-0178.md#sym-177649)

Комментарий исходника

```
Rebuilds the list of plugins from scratch and applies filtering.
```

<a id="sym-177663"></a>

## SPluginTileList::TriggerListRebuild

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 50 · prototype

```
EActiveTimerReturnType SPluginTileList::TriggerListRebuild(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0178.md#sym-177651)

Комментарий исходника

```
One-off active timer to trigger a full refresh when something has changed with either our filtering or the loaded plugin set
```

<a id="sym-177664"></a>

## SPluginTileList::GetListBorderFadeDistance

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Private/SPluginTileList.h, строка 52 · prototype

```
FVector2D SPluginTileList::GetListBorderFadeDistance() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177654)

<a id="sym-177665"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 8 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLaunchReferenceViewer,TSharedPtr<IPlugin>)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLaunchReferenceViewer,TSharedPtr<IPlugin>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-177666"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 9 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnPluginDirectoriesChanged)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPluginDirectoriesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-177667"></a>

## IPluginBrowser::Get

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 25 · function

```
IPluginBrowser & IPluginBrowser::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IPluginBrowser >( "PluginBrowser" )
```

<a id="sym-177668"></a>

## IPluginBrowser::IsAvailable

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 35 · function

```
bool IPluginBrowser::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "PluginBrowser" )
```

<a id="sym-177669"></a>

## IPluginBrowser::SpawnPluginCreatorTab

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 48 · prototype

```
TSharedRef<class SDockTab> IPluginBrowser::SpawnPluginCreatorTab(const class FSpawnTabArgs & SpawnTabArgs,TSharedPtr<class IPluginWizardDefinition> PluginWizardDefinition)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177670"></a>

## IPluginBrowser::OnLaunchReferenceViewerDelegate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 53 · prototype

```
FOnLaunchReferenceViewer & IPluginBrowser::OnLaunchReferenceViewerDelegate()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177671"></a>

## IPluginBrowser::OnPluginDirectoriesChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 56 · prototype

```
FOnPluginDirectoriesChanged & IPluginBrowser::OnPluginDirectoriesChanged()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177672"></a>

## IPluginBrowser::OnRestartClicked

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginBrowser.h, строка 59 · prototype

```
FSimpleDelegate & IPluginBrowser::OnRestartClicked()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177673"></a>

## IPluginWizardDefinition::~IPluginWizardDefinition

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 15 · prototype

```
IPluginWizardDefinition::~IPluginWizardDefinition()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-177674"></a>

## IPluginWizardDefinition::GetTemplatesSource

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 18 · prototype

```
const TArray<TSharedRef<FPluginTemplateDescription>> & IPluginWizardDefinition::GetTemplatesSource() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177675"></a>

## IPluginWizardDefinition::OnTemplateSelectionChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 21 · prototype

```
void IPluginWizardDefinition::OnTemplateSelectionChanged(TSharedPtr<FPluginTemplateDescription> InSelectedItem,ESelectInfo::Type SelectInfo)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177676"></a>

## IPluginWizardDefinition::HasValidTemplateSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 24 · prototype

```
bool IPluginWizardDefinition::HasValidTemplateSelection() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177677"></a>

## IPluginWizardDefinition::GetSelectedTemplate

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 27 · prototype

```
TSharedPtr<FPluginTemplateDescription> IPluginWizardDefinition::GetSelectedTemplate() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177678"></a>

## IPluginWizardDefinition::ClearTemplateSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 30 · prototype

```
void IPluginWizardDefinition::ClearTemplateSelection()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177679"></a>

## IPluginWizardDefinition::CanShowOnStartup

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 33 · prototype

```
bool IPluginWizardDefinition::CanShowOnStartup() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177680"></a>

## IPluginWizardDefinition::HasModules

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 36 · prototype

```
bool IPluginWizardDefinition::HasModules() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177681"></a>

## IPluginWizardDefinition::IsMod

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 39 · prototype

```
bool IPluginWizardDefinition::IsMod() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177682"></a>

## IPluginWizardDefinition::OnShowOnStartupCheckboxChanged

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 42 · prototype

```
void IPluginWizardDefinition::OnShowOnStartupCheckboxChanged(ECheckBoxState CheckBoxState)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177683"></a>

## IPluginWizardDefinition::GetShowOnStartupCheckBoxState

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 45 · prototype

```
ECheckBoxState IPluginWizardDefinition::GetShowOnStartupCheckBoxState() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177684"></a>

## IPluginWizardDefinition::GetCustomHeaderWidget

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 48 · prototype

```
TSharedPtr<class SWidget> IPluginWizardDefinition::GetCustomHeaderWidget()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177685"></a>

## IPluginWizardDefinition::GetInstructions

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 51 · prototype

```
FText IPluginWizardDefinition::GetInstructions() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177686"></a>

## IPluginWizardDefinition::GetPluginIconPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 54 · prototype

```
bool IPluginWizardDefinition::GetPluginIconPath(FString & OutIconPath) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177687"></a>

## IPluginWizardDefinition::GetPluginModuleDescriptor

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 57 · prototype

```
EHostType::Type IPluginWizardDefinition::GetPluginModuleDescriptor() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177688"></a>

## IPluginWizardDefinition::GetPluginLoadingPhase

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 60 · prototype

```
ELoadingPhase::Type IPluginWizardDefinition::GetPluginLoadingPhase() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177689"></a>

## IPluginWizardDefinition::GetTemplateIconPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 63 · prototype

```
bool IPluginWizardDefinition::GetTemplateIconPath(TSharedRef<FPluginTemplateDescription> InTemplate,FString & OutIconPath) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177690"></a>

## IPluginWizardDefinition::GetPluginFolderPath

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 66 · prototype

```
FString IPluginWizardDefinition::GetPluginFolderPath() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177691"></a>

## IPluginWizardDefinition::GetFoldersForSelection

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 69 · prototype

```
TArray<FString> IPluginWizardDefinition::GetFoldersForSelection() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177692"></a>

## IPluginWizardDefinition::PluginCreated

Plugins/Editor/PluginBrowser/Source/PluginBrowser/Public/IPluginWizardDefinition.h, строка 72 · prototype

```
void IPluginWizardDefinition::PluginCreated(const FString & PluginName,bool bWasSuccessful) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-177693"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 16 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

AST · строки 16–37

```
20 Вызывает FPLUGIN_NAMEStyle::Initialize()
21 Вызывает FPLUGIN_NAMEStyle::ReloadTextures()
23 Вызывает FPLUGIN_NAMECommands::Register()
25 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
27 Вызывает PluginCommands->MapAction( FPLUGIN_NAMECommands::Get().OpenPluginWindow, FExecuteAction::CreateRaw(this, &FPLUGIN_NAMEModule::PluginButtonClicked), FCanExecuteAction())
32 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPLUGIN_NAMEModule::RegisterMenus))
34 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PLUGIN_NAMETabName, FOnSpawnTab::CreateRaw(this, &FPLUGIN_NAMEModule::OnSpawnPluginTab)) .SetDisplayName(LOCTEXT("FPLUGIN_NAMETabTitle", "PLUGIN_NAME")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-177694"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 39 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

AST · строки 39–53

```
44 Вызывает UToolMenus::UnRegisterStartupCallback(this)
46 Вызывает UToolMenus::UnregisterOwner(this)
48 Вызывает FPLUGIN_NAMEStyle::Shutdown()
50 Вызывает FPLUGIN_NAMECommands::Unregister()
52 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PLUGIN_NAMETabName)
```

<a id="sym-177695"></a>

## FPLUGIN_NAMEModule::OnSpawnPluginTab

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 55 · function

```
TSharedRef<SDockTab> FPLUGIN_NAMEModule::OnSpawnPluginTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 55–75

```
57 Объявляет — FText WidgetText = FText::Format( LOCTEXT("WindowWidgetText", "Add code to {0} in {1} to override this window's contents"), FText::FromString(TEXT("FPLUGIN_NAMEModule::OnSpawnPluginTab")), FText::FromString(TEXT("PLUGIN_NAME.cpp")) );
63 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ // Put your tab content here! SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(WidgetText) ] ]
```

<a id="sym-177696"></a>

## FPLUGIN_NAMEModule::PluginButtonClicked

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 77 · function

```
void FPLUGIN_NAMEModule::PluginButtonClicked()
```

AST · строки 77–80

```
79 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PLUGIN_NAMETabName)
```

<a id="sym-177697"></a>

## FPLUGIN_NAMEModule::RegisterMenus

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 82 · function

```
void FPLUGIN_NAMEModule::RegisterMenus()
```

AST · строки 82–105

```
85 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
88 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window");
90 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("WindowLayout");
91 Вызывает Section.AddMenuEntryWithCommandList(FPLUGIN_NAMECommands::Get().OpenPluginWindow, PluginCommands)
96 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.PlayToolBar");
98 Объявляет — FToolMenuSection& Section = ToolbarMenu->FindOrAddSection("PluginTools");
100 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FPLUGIN_NAMECommands::Get().OpenPluginWindow));
101 Вызывает Entry.SetCommandList(PluginCommands)
```

<a id="sym-177698"></a>

## FPLUGIN_NAMECommands::RegisterCommands

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMECommands.cpp, строка 7 · function

```
void FPLUGIN_NAMECommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(OpenPluginWindow, "PLUGIN_NAME", "Bring up PLUGIN_NAME window", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-177699"></a>

## FPLUGIN_NAMEStyle::Initialize

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 14 · function

```
void FPLUGIN_NAMEStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-177700"></a>

## FPLUGIN_NAMEStyle::Shutdown

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 23 · function

```
void FPLUGIN_NAMEStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-177701"></a>

## FPLUGIN_NAMEStyle::GetStyleSetName

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 30 · function

```
FName FPLUGIN_NAMEStyle::GetStyleSetName()
```

AST · строки 30–34

```
32 Объявляет — static FName StyleSetName(TEXT("PLUGIN_NAMEStyle"));
33 Возвращает StyleSetName
```

<a id="sym-177702"></a>

## FPLUGIN_NAMEStyle::Create

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 39 · function

```
TSharedRef<FSlateStyleSet> FPLUGIN_NAMEStyle::Create()
```

AST · строки 39–47

```
41 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("PLUGIN_NAMEStyle"));
42 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("PLUGIN_NAME")->GetBaseDir() / TEXT("Resources"))
44 Вызывает Style->Set("PLUGIN_NAME.OpenPluginWindow", new IMAGE_BRUSH_SVG(TEXT("PlaceholderButtonIcon"), Icon20x20))
46 Возвращает Style
```

<a id="sym-177703"></a>

## FPLUGIN_NAMEStyle::ReloadTextures

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 49 · function

```
void FPLUGIN_NAMEStyle::ReloadTextures()
```

AST · строки 49–55

```
51 Если (FSlateApplication::IsInitialized())
53   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-177704"></a>

## FPLUGIN_NAMEStyle::Get

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 57 · function

```
const ISlateStyle & FPLUGIN_NAMEStyle::Get()
```

Границы Ctags · строки 57–60

```
59 Возвращает *StyleInstance
```

<a id="sym-177705"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 15 · prototype

```
void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177706"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 16 · prototype

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-177707"></a>

## FPLUGIN_NAMEModule::PluginButtonClicked

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 19 · prototype

```
void FPLUGIN_NAMEModule::PluginButtonClicked()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177696) · [вариант 2](symbols-0178.md#sym-177720)

Комментарий исходника

```
This function will be bound to Command (by default it will bring up plugin window)
```

<a id="sym-177708"></a>

## FPLUGIN_NAMEModule::RegisterMenus

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 23 · prototype

```
void FPLUGIN_NAMEModule::RegisterMenus()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177697) · [вариант 2](symbols-0178.md#sym-177721)

<a id="sym-177709"></a>

## FPLUGIN_NAMEModule::OnSpawnPluginTab

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 25 · prototype

```
TSharedRef<class SDockTab> FPLUGIN_NAMEModule::OnSpawnPluginTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0178.md#sym-177695)

<a id="sym-177710"></a>

## FPLUGIN_NAMECommands::FPLUGIN_NAMECommands

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMECommands.h, строка 12 · function

```
FPLUGIN_NAMECommands::FPLUGIN_NAMECommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FPLUGIN_NAMECommands>(TEXT("PLUGIN_NAME"), NSLOCTEXT("Contexts", "PLUGIN_NAME", "PLUGIN_NAME Plugin"), NAME_None, FPLUGIN_NAMEStyle::GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-177711"></a>

## FPLUGIN_NAMECommands::RegisterCommands

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMECommands.h, строка 18 · prototype

```
void FPLUGIN_NAMECommands::RegisterCommands()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177698) · [вариант 2](symbols-0178.md#sym-177722)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-177712"></a>

## FPLUGIN_NAMEStyle::Initialize

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 12 · prototype

```
void FPLUGIN_NAMEStyle::Initialize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177699) · [вариант 2](symbols-0178.md#sym-177723)

Употребления имени в той же области · [строка 20](symbols-0178.md#sym-177693) · [строка 17](symbols-0178.md#sym-177718)

<a id="sym-177713"></a>

## FPLUGIN_NAMEStyle::Shutdown

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 14 · prototype

```
void FPLUGIN_NAMEStyle::Shutdown()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177700) · [вариант 2](symbols-0178.md#sym-177724)

Употребления имени в той же области · [строка 48](symbols-0178.md#sym-177694) · [строка 41](symbols-0178.md#sym-177719)

<a id="sym-177714"></a>

## FPLUGIN_NAMEStyle::ReloadTextures

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 17 · prototype

```
void FPLUGIN_NAMEStyle::ReloadTextures()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177703) · [вариант 2](symbols-0178.md#sym-177727)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-177715"></a>

## FPLUGIN_NAMEStyle::Get

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 20 · prototype

```
const ISlateStyle & FPLUGIN_NAMEStyle::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177704) · [вариант 2](symbols-0178.md#sym-177728)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-177716"></a>

## FPLUGIN_NAMEStyle::GetStyleSetName

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 22 · prototype

```
FName FPLUGIN_NAMEStyle::GetStyleSetName()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177701) · [вариант 2](symbols-0178.md#sym-177725)

<a id="sym-177717"></a>

## FPLUGIN_NAMEStyle::Create

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 26 · prototype

```
TSharedRef<class FSlateStyleSet> FPLUGIN_NAMEStyle::Create()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177702) · [вариант 2](symbols-0178.md#sym-177726)

<a id="sym-177718"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 13 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

AST · строки 13–30

```
17 Вызывает FPLUGIN_NAMEStyle::Initialize()
18 Вызывает FPLUGIN_NAMEStyle::ReloadTextures()
20 Вызывает FPLUGIN_NAMECommands::Register()
22 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
24 Вызывает PluginCommands->MapAction( FPLUGIN_NAMECommands::Get().PluginAction, FExecuteAction::CreateRaw(this, &FPLUGIN_NAMEModule::PluginButtonClicked), FCanExecuteAction())
29 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPLUGIN_NAMEModule::RegisterMenus))
```

<a id="sym-177719"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 32 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

AST · строки 32–44

```
37 Вызывает UToolMenus::UnRegisterStartupCallback(this)
39 Вызывает UToolMenus::UnregisterOwner(this)
41 Вызывает FPLUGIN_NAMEStyle::Shutdown()
43 Вызывает FPLUGIN_NAMECommands::Unregister()
```

<a id="sym-177720"></a>

## FPLUGIN_NAMEModule::PluginButtonClicked

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 46 · function

```
void FPLUGIN_NAMEModule::PluginButtonClicked()
```

AST · строки 46–55

```
49 Объявляет — FText DialogText = FText::Format( LOCTEXT("PluginButtonDialogText", "Add code to {0} in {1} to override this button's actions"), FText::FromString(TEXT("FPLUGIN_NAMEModule::PluginButtonClicked()")), FText::FromString(TEXT("PLUGIN_NAME.cpp")) );
54 Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogText)
```

<a id="sym-177721"></a>

## FPLUGIN_NAMEModule::RegisterMenus

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 57 · function

```
void FPLUGIN_NAMEModule::RegisterMenus()
```

AST · строки 57–80

```
60 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
63 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window");
65 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("WindowLayout");
66 Вызывает Section.AddMenuEntryWithCommandList(FPLUGIN_NAMECommands::Get().PluginAction, PluginCommands)
71 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.PlayToolBar");
73 Объявляет — FToolMenuSection& Section = ToolbarMenu->FindOrAddSection("PluginTools");
75 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FPLUGIN_NAMECommands::Get().PluginAction));
76 Вызывает Entry.SetCommandList(PluginCommands)
```

<a id="sym-177722"></a>

## FPLUGIN_NAMECommands::RegisterCommands

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMECommands.cpp, строка 7 · function

```
void FPLUGIN_NAMECommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(PluginAction, "PLUGIN_NAME", "Execute PLUGIN_NAME action", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-177723"></a>

## FPLUGIN_NAMEStyle::Initialize

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 15 · function

```
void FPLUGIN_NAMEStyle::Initialize()
```

AST · строки 15–22

```
17 Если (!StyleInstance.IsValid())
19   Записывает в StyleInstance значение Create()
20   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-177724"></a>

## FPLUGIN_NAMEStyle::Shutdown

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 24 · function

```
void FPLUGIN_NAMEStyle::Shutdown()
```

AST · строки 24–29

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
27 Вызывает ensure(StyleInstance.IsUnique())
28 Вызывает StyleInstance.Reset()
```

<a id="sym-177725"></a>

## FPLUGIN_NAMEStyle::GetStyleSetName

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 31 · function

```
FName FPLUGIN_NAMEStyle::GetStyleSetName()
```

AST · строки 31–35

```
33 Объявляет — static FName StyleSetName(TEXT("PLUGIN_NAMEStyle"));
34 Возвращает StyleSetName
```

<a id="sym-177726"></a>

## FPLUGIN_NAMEStyle::Create

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 41 · function

```
TSharedRef<FSlateStyleSet> FPLUGIN_NAMEStyle::Create()
```

AST · строки 41–48

```
43 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("PLUGIN_NAMEStyle"));
44 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("PLUGIN_NAME")->GetBaseDir() / TEXT("Resources"))
46 Вызывает Style->Set("PLUGIN_NAME.PluginAction", new IMAGE_BRUSH_SVG(TEXT("PlaceholderButtonIcon"), Icon20x20))
47 Возвращает Style
```

<a id="sym-177727"></a>

## FPLUGIN_NAMEStyle::ReloadTextures

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 50 · function

```
void FPLUGIN_NAMEStyle::ReloadTextures()
```

AST · строки 50–56

```
52 Если (FSlateApplication::IsInitialized())
54   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-177728"></a>

## FPLUGIN_NAMEStyle::Get

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 58 · function

```
const ISlateStyle & FPLUGIN_NAMEStyle::Get()
```

Границы Ctags · строки 58–61

```
60 Возвращает *StyleInstance
```

<a id="sym-177729"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 15 · prototype

```
void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177730"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 16 · prototype

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-177731"></a>

## FPLUGIN_NAMEModule::PluginButtonClicked

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 19 · prototype

```
void FPLUGIN_NAMEModule::PluginButtonClicked()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177696) · [вариант 2](symbols-0178.md#sym-177720)

Комментарий исходника

```
This function will be bound to Command.
```

<a id="sym-177732"></a>

## FPLUGIN_NAMEModule::RegisterMenus

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 23 · prototype

```
void FPLUGIN_NAMEModule::RegisterMenus()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177697) · [вариант 2](symbols-0178.md#sym-177721)

<a id="sym-177733"></a>

## FPLUGIN_NAMECommands::FPLUGIN_NAMECommands

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMECommands.h, строка 12 · function

```
FPLUGIN_NAMECommands::FPLUGIN_NAMECommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FPLUGIN_NAMECommands>(TEXT("PLUGIN_NAME"), NSLOCTEXT("Contexts", "PLUGIN_NAME", "PLUGIN_NAME Plugin"), NAME_None, FPLUGIN_NAMEStyle::GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-177734"></a>

## FPLUGIN_NAMECommands::RegisterCommands

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMECommands.h, строка 18 · prototype

```
void FPLUGIN_NAMECommands::RegisterCommands()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177698) · [вариант 2](symbols-0178.md#sym-177722)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-177735"></a>

## FPLUGIN_NAMEStyle::Initialize

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 11 · prototype

```
void FPLUGIN_NAMEStyle::Initialize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177699) · [вариант 2](symbols-0178.md#sym-177723)

Употребления имени в той же области · [строка 20](symbols-0178.md#sym-177693) · [строка 17](symbols-0178.md#sym-177718)

<a id="sym-177736"></a>

## FPLUGIN_NAMEStyle::Shutdown

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 13 · prototype

```
void FPLUGIN_NAMEStyle::Shutdown()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177700) · [вариант 2](symbols-0178.md#sym-177724)

Употребления имени в той же области · [строка 48](symbols-0178.md#sym-177694) · [строка 41](symbols-0178.md#sym-177719)

<a id="sym-177737"></a>

## FPLUGIN_NAMEStyle::ReloadTextures

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 16 · prototype

```
void FPLUGIN_NAMEStyle::ReloadTextures()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177703) · [вариант 2](symbols-0178.md#sym-177727)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-177738"></a>

## FPLUGIN_NAMEStyle::Get

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 19 · prototype

```
const ISlateStyle & FPLUGIN_NAMEStyle::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177704) · [вариант 2](symbols-0178.md#sym-177728)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-177739"></a>

## FPLUGIN_NAMEStyle::GetStyleSetName

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 21 · prototype

```
FName FPLUGIN_NAMEStyle::GetStyleSetName()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177701) · [вариант 2](symbols-0178.md#sym-177725)

<a id="sym-177740"></a>

## FPLUGIN_NAMEStyle::Create

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/Public/PLUGIN_NAMEStyle.h, строка 25 · prototype

```
TSharedRef<class FSlateStyleSet> FPLUGIN_NAMEStyle::Create()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0178.md#sym-177702) · [вариант 2](symbols-0178.md#sym-177726)

<a id="sym-177741"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/Blank/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 7 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-177742"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/Blank/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 12 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-177743"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/Blank/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 12 · prototype

```
void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177744"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/Blank/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 13 · prototype

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-177745"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 7 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

AST · строки 7–11

```
8 Пустое тело функции.
```

<a id="sym-177746"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 13 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

AST · строки 13–18

```
14 Пустое тело функции.
```

<a id="sym-177747"></a>

## UPLUGIN_NAMEBPLibrary::UPLUGIN_NAMEBPLibrary

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Private/PLUGIN_NAMEBPLibrary.cpp, строка 6 · function

```
UPLUGIN_NAMEBPLibrary::UPLUGIN_NAMEBPLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–10

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-177748"></a>

## UPLUGIN_NAMEBPLibrary::PLUGIN_NAMESampleFunction

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Private/PLUGIN_NAMEBPLibrary.cpp, строка 12 · function

```
float UPLUGIN_NAMEBPLibrary::PLUGIN_NAMESampleFunction(float Param)
```

AST · строки 12–15

```
14 Возвращает -1
```

<a id="sym-177749"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 12 · prototype

```
void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177750"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 13 · prototype

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-177751"></a>

## UPLUGIN_NAMEBPLibrary::PLUGIN_NAMESampleFunction

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/Public/PLUGIN_NAMEBPLibrary.h, строка 31 · prototype

```
float UPLUGIN_NAMEBPLibrary::PLUGIN_NAMESampleFunction(float Param)
```

[Разбор связанной реализации](symbols-0178.md#sym-177748)

<a id="sym-177752"></a>

## UPLUGIN_NAMEEditorMode::UPLUGIN_NAMEEditorMode

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorMode.cpp, строка 30 · function

```
UPLUGIN_NAMEEditorMode::UPLUGIN_NAMEEditorMode()
```

AST · строки 30–39

```
32 Вызывает FModuleManager::Get().LoadModule("EditorStyle")
35 Записывает в Info значение FEditorModeInfo(UPLUGIN_NAMEEditorMode::EM_PLUGIN_NAMEEditorModeId, LOCTEXT("ModeName", "PLUGIN_NAME"), FSlateIcon(), true)
```

<a id="sym-177753"></a>

## UPLUGIN_NAMEEditorMode::~UPLUGIN_NAMEEditorMode

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorMode.cpp, строка 42 · function

```
UPLUGIN_NAMEEditorMode::~UPLUGIN_NAMEEditorMode()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-177754"></a>

## UPLUGIN_NAMEEditorMode::ActorSelectionChangeNotify

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorMode.cpp, строка 47 · function

```
void UPLUGIN_NAMEEditorMode::ActorSelectionChangeNotify()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-177755"></a>

## UPLUGIN_NAMEEditorMode::Enter

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorMode.cpp, строка 51 · function

```
void UPLUGIN_NAMEEditorMode::Enter()
```

AST · строки 51–68

```
53 Вызывает UEdMode::Enter()
61 Объявляет — const FPLUGIN_NAMEEditorModeCommands& SampleToolCommands = FPLUGIN_NAMEEditorModeCommands::Get();
63 Вызывает RegisterTool(SampleToolCommands.SimpleTool, SimpleToolName, NewObject<UPLUGIN_NAMESimpleToolBuilder>(this))
64 Вызывает RegisterTool(SampleToolCommands.InteractiveTool, InteractiveToolName, NewObject<UPLUGIN_NAMEInteractiveToolBuilder>(this))
67 Вызывает GetToolManager()->SelectActiveToolType(EToolSide::Left, SimpleToolName)
```

<a id="sym-177756"></a>

## UPLUGIN_NAMEEditorMode::CreateToolkit

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorMode.cpp, строка 70 · function

```
void UPLUGIN_NAMEEditorMode::CreateToolkit()
```

AST · строки 70–73

```
72 Записывает в Toolkit значение MakeShareable(new FPLUGIN_NAMEEditorModeToolkit)
```

<a id="sym-177757"></a>

## UPLUGIN_NAMEEditorMode::GetModeCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorMode.cpp, строка 75 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UPLUGIN_NAMEEditorMode::GetModeCommands() const
```

AST · строки 75–78

```
77 Возвращает FPLUGIN_NAMEEditorModeCommands::Get().GetCommands()
```

<a id="sym-177758"></a>

## FPLUGIN_NAMEEditorModeCommands::FPLUGIN_NAMEEditorModeCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeCommands.cpp, строка 9 · function

```
FPLUGIN_NAMEEditorModeCommands::FPLUGIN_NAMEEditorModeCommands()
```

AST · строки 9–15

```
10 Инициализирует — : TCommands<FPLUGIN_NAMEEditorModeCommands>("PLUGIN_NAMEEditorMode", NSLOCTEXT("PLUGIN_NAMEEditorMode", "PLUGIN_NAMEEditorModeCommands", "PLUGIN_NAME Editor Mode"), NAME_None, FAppStyle::GetAppStyleSetName())
14 Пустое тело функции.
```

<a id="sym-177759"></a>

## FPLUGIN_NAMEEditorModeCommands::RegisterCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeCommands.cpp, строка 17 · function

```
void FPLUGIN_NAMEEditorModeCommands::RegisterCommands()
```

AST · строки 17–26

```
19 Объявляет — TArray <TSharedPtr<FUICommandInfo>>& ToolCommands = Commands.FindOrAdd(NAME_Default);
21 Вызывает UI_COMMAND(SimpleTool, "Show Actor Info", "Opens message box with info about a clicked actor", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает ToolCommands.Add(SimpleTool)
24 Вызывает UI_COMMAND(InteractiveTool, "Measure Distance", "Measures distance between 2 points (click to set origin, shift-click to set end point)", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает ToolCommands.Add(InteractiveTool)
```

<a id="sym-177760"></a>

## FPLUGIN_NAMEEditorModeCommands::GetCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeCommands.cpp, строка 28 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> FPLUGIN_NAMEEditorModeCommands::GetCommands()
```

AST · строки 28–31

```
30 Возвращает FPLUGIN_NAMEEditorModeCommands::Get().Commands
```

<a id="sym-177761"></a>

## FPLUGIN_NAMEEditorModeToolkit::FPLUGIN_NAMEEditorModeToolkit

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeToolkit.cpp, строка 14 · function

```
FPLUGIN_NAMEEditorModeToolkit::FPLUGIN_NAMEEditorModeToolkit()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-177762"></a>

## FPLUGIN_NAMEEditorModeToolkit::Init

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeToolkit.cpp, строка 18 · function

```
void FPLUGIN_NAMEEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

Передаёт управление FModeToolkit::Init с аргументами InitToolkitHost, InOwningMode. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
```

<a id="sym-177763"></a>

## FPLUGIN_NAMEEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeToolkit.cpp, строка 23 · function

```
void FPLUGIN_NAMEEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

Передаёт управление PaletteNames.Add с аргументами NAME_Default. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает PaletteNames.Add(NAME_Default)
```

<a id="sym-177764"></a>

## FPLUGIN_NAMEEditorModeToolkit::GetToolkitFName

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeToolkit.cpp, строка 29 · function

```
FName FPLUGIN_NAMEEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "PLUGIN_NAMEEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FName("PLUGIN_NAMEEditorMode")
```

<a id="sym-177765"></a>

## FPLUGIN_NAMEEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEEditorModeToolkit.cpp, строка 34 · function

```
FText FPLUGIN_NAMEEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PLUGIN_NAMEEditorMode Toolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("DisplayName", "PLUGIN_NAMEEditorMode Toolkit")
```

<a id="sym-177766"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.cpp, строка 8 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

Передаёт управление FPLUGIN_NAMEEditorModeCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–13

```
12 Вызывает FPLUGIN_NAMEEditorModeCommands::Register()
```

<a id="sym-177767"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.cpp, строка 15 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Передаёт управление FPLUGIN_NAMEEditorModeCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–21

```
20 Вызывает FPLUGIN_NAMEEditorModeCommands::Unregister()
```

<a id="sym-177768"></a>

## UPLUGIN_NAMEInteractiveToolBuilder::BuildTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 22 · function

```
UInteractiveTool * UPLUGIN_NAMEInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 22–27

```
24 Объявляет — UPLUGIN_NAMEInteractiveTool* NewTool = NewObject<UPLUGIN_NAMEInteractiveTool>(SceneState.ToolManager);
25 Вызывает NewTool->SetWorld(SceneState.World)
26 Возвращает NewTool
```

<a id="sym-177769"></a>

## UPLUGIN_NAMEInteractiveToolProperties::UPLUGIN_NAMEInteractiveToolProperties

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 35 · function

```
UPLUGIN_NAMEInteractiveToolProperties::UPLUGIN_NAMEInteractiveToolProperties()
```

AST · строки 35–41

```
38 Записывает в StartPoint значение FVector(0,0,0)
39 Записывает в EndPoint значение FVector(0,0,100)
40 Записывает в Distance значение 100
```

<a id="sym-177770"></a>

## UPLUGIN_NAMEInteractiveTool::SetWorld

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 44 · function

```
void UPLUGIN_NAMEInteractiveTool::SetWorld(UWorld * World)
```

AST · строки 44–48

```
46 Вызывает check(World)
47 Записывает в this->TargetWorld значение World
```

<a id="sym-177771"></a>

## UPLUGIN_NAMEInteractiveTool::Setup

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 51 · function

```
void UPLUGIN_NAMEInteractiveTool::Setup()
```

AST · строки 51–69

```
53 Вызывает UInteractiveTool::Setup()
56 Объявляет — UClickDragInputBehavior* MouseBehavior = NewObject<UClickDragInputBehavior>();
59 Вызывает MouseBehavior->Modifiers.RegisterModifier(MoveSecondPointModifierID, FInputDeviceState::IsShiftKeyDown)
60 Вызывает MouseBehavior->Initialize(this)
61 Вызывает AddInputBehavior(MouseBehavior)
64 Записывает в Properties значение NewObject<UPLUGIN_NAMEInteractiveToolProperties>(this, "Measurement")
65 Вызывает AddToolPropertySource(Properties)
67 Записывает в bSecondPointModifierDown значение false
68 Записывает в bMoveSecondPoint значение false
```

<a id="sym-177772"></a>

## UPLUGIN_NAMEInteractiveTool::OnUpdateModifierState

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 72 · function

```
void UPLUGIN_NAMEInteractiveTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 72–79

```
75 Если (ModifierID == MoveSecondPointModifierID)
77   Записывает в bSecondPointModifierDown значение bIsOn
```

<a id="sym-177773"></a>

## UPLUGIN_NAMEInteractiveTool::CanBeginClickDragSequence

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 82 · function

```
FInputRayHit UPLUGIN_NAMEInteractiveTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 82–88

```
85 Объявляет — FVector Temp;
86 Объявляет — FInputRayHit Result = FindRayHit(PressPos.WorldRay, Temp);
87 Возвращает Result
```

<a id="sym-177774"></a>

## UPLUGIN_NAMEInteractiveTool::OnClickPress

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 91 · function

```
void UPLUGIN_NAMEInteractiveTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 91–96

```
94 Записывает в bMoveSecondPoint значение bSecondPointModifierDown
95 Вызывает UpdatePosition(PressPos.WorldRay)
```

<a id="sym-177775"></a>

## UPLUGIN_NAMEInteractiveTool::OnClickDrag

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 99 · function

```
void UPLUGIN_NAMEInteractiveTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

Передаёт управление UpdatePosition с аргументами DragPos.WorldRay. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает UpdatePosition(DragPos.WorldRay)
```

<a id="sym-177776"></a>

## UPLUGIN_NAMEInteractiveTool::FindRayHit

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 105 · function

```
FInputRayHit UPLUGIN_NAMEInteractiveTool::FindRayHit(const FRay & WorldRay,FVector & HitPos)
```

AST · строки 105–117

```
108 Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
109 Объявляет — FHitResult Result;
110 Объявляет — bool bHitWorld = TargetWorld->LineTraceSingleByObjectType(Result, WorldRay.Origin, WorldRay.PointAt(999999), QueryParams);
111 Если (bHitWorld)
113   Записывает в HitPos значение Result.ImpactPoint
114   Возвращает FInputRayHit(Result.Distance)
116 Возвращает FInputRayHit()
```

<a id="sym-177777"></a>

## UPLUGIN_NAMEInteractiveTool::UpdatePosition

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 120 · function

```
void UPLUGIN_NAMEInteractiveTool::UpdatePosition(const FRay & WorldRay)
```

AST · строки 120–127

```
122 Объявляет — FInputRayHit HitResult = FindRayHit(WorldRay, (bMoveSecondPoint) ? Properties->EndPoint : Properties->StartPoint);
123 Если (HitResult.bHit)
125   Вызывает UpdateDistance()
```

<a id="sym-177778"></a>

## UPLUGIN_NAMEInteractiveTool::UpdateDistance

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 130 · function

```
void UPLUGIN_NAMEInteractiveTool::UpdateDistance()
```

AST · строки 130–133

```
132 Записывает в Properties->Distance значение FVector::Distance(Properties->StartPoint, Properties->EndPoint)
```

<a id="sym-177779"></a>

## UPLUGIN_NAMEInteractiveTool::OnPropertyModified

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 136 · function

```
void UPLUGIN_NAMEInteractiveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление UpdateDistance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–140

```
139 Вызывает UpdateDistance()
```

<a id="sym-177780"></a>

## UPLUGIN_NAMEInteractiveTool::Render

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.cpp, строка 143 · function

```
void UPLUGIN_NAMEInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 143–152

```
145 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
147 Вызывает PDI->DrawLine(Properties->StartPoint, Properties->EndPoint, FColor(240, 16, 16), SDPG_Foreground, 2.0f, 0.0f, true)
150 Вызывает PDI->DrawLine(Properties->StartPoint, Properties->EndPoint, FColor(240, 16, 16), SDPG_World, 4.0f, 0.0f, true)
```

<a id="sym-177781"></a>

## UPLUGIN_NAMEInteractiveToolBuilder::CanBuildTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 19 · function

```
bool UPLUGIN_NAMEInteractiveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-177782"></a>

## UPLUGIN_NAMEInteractiveToolBuilder::BuildTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 20 · prototype

```
UInteractiveTool * UPLUGIN_NAMEInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177768)

<a id="sym-177783"></a>

## UPLUGIN_NAMEInteractiveToolProperties::UPLUGIN_NAMEInteractiveToolProperties

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 33 · prototype

```
UPLUGIN_NAMEInteractiveToolProperties::UPLUGIN_NAMEInteractiveToolProperties()
```

[Разбор связанной реализации](symbols-0178.md#sym-177769)

<a id="sym-177784"></a>

## UPLUGIN_NAMEInteractiveTool::SetWorld

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 61 · prototype

```
void UPLUGIN_NAMEInteractiveTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0178.md#sym-177770)

<a id="sym-177785"></a>

## UPLUGIN_NAMEInteractiveTool::Setup

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 64 · prototype

```
void UPLUGIN_NAMEInteractiveTool::Setup()
```

[Разбор связанной реализации](symbols-0178.md#sym-177771)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-177786"></a>

## UPLUGIN_NAMEInteractiveTool::Render

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 65 · prototype

```
void UPLUGIN_NAMEInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0178.md#sym-177780)

<a id="sym-177787"></a>

## UPLUGIN_NAMEInteractiveTool::OnPropertyModified

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 66 · prototype

```
void UPLUGIN_NAMEInteractiveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0178.md#sym-177779)

<a id="sym-177788"></a>

## UPLUGIN_NAMEInteractiveTool::CanBeginClickDragSequence

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 69 · prototype

```
FInputRayHit UPLUGIN_NAMEInteractiveTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0178.md#sym-177773)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-177789"></a>

## UPLUGIN_NAMEInteractiveTool::OnClickPress

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 70 · prototype

```
void UPLUGIN_NAMEInteractiveTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0178.md#sym-177774)

<a id="sym-177790"></a>

## UPLUGIN_NAMEInteractiveTool::OnClickDrag

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 71 · prototype

```
void UPLUGIN_NAMEInteractiveTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0178.md#sym-177775)

<a id="sym-177791"></a>

## UPLUGIN_NAMEInteractiveTool::OnClickRelease

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 73 · function

```
void UPLUGIN_NAMEInteractiveTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-177792"></a>

## UPLUGIN_NAMEInteractiveTool::OnTerminateDragSequence

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 74 · function

```
void UPLUGIN_NAMEInteractiveTool::OnTerminateDragSequence()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-177793"></a>

## UPLUGIN_NAMEInteractiveTool::OnUpdateModifierState

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 77 · prototype

```
void UPLUGIN_NAMEInteractiveTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0178.md#sym-177772)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation (inherited via IClickDragBehaviorTarget)
```

<a id="sym-177794"></a>

## UPLUGIN_NAMEInteractiveTool::FindRayHit

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 93 · prototype

```
FInputRayHit UPLUGIN_NAMEInteractiveTool::FindRayHit(const FRay & WorldRay,FVector & HitPos)
```

[Разбор связанной реализации](symbols-0178.md#sym-177776)

<a id="sym-177795"></a>

## UPLUGIN_NAMEInteractiveTool::UpdatePosition

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 94 · prototype

```
void UPLUGIN_NAMEInteractiveTool::UpdatePosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0178.md#sym-177777)

<a id="sym-177796"></a>

## UPLUGIN_NAMEInteractiveTool::UpdateDistance

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMEInteractiveTool.h, строка 95 · prototype

```
void UPLUGIN_NAMEInteractiveTool::UpdateDistance()
```

[Разбор связанной реализации](symbols-0178.md#sym-177778)

<a id="sym-177797"></a>

## UPLUGIN_NAMESimpleToolBuilder::BuildTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.cpp, строка 18 · function

```
UInteractiveTool * UPLUGIN_NAMESimpleToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 18–23

```
20 Объявляет — UPLUGIN_NAMESimpleTool* NewTool = NewObject<UPLUGIN_NAMESimpleTool>(SceneState.ToolManager);
21 Вызывает NewTool->SetWorld(SceneState.World)
22 Возвращает NewTool
```

<a id="sym-177798"></a>

## UPLUGIN_NAMESimpleToolProperties::UPLUGIN_NAMESimpleToolProperties

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.cpp, строка 31 · function

```
UPLUGIN_NAMESimpleToolProperties::UPLUGIN_NAMESimpleToolProperties()
```

Выполняет присваивание ShowExtendedInfo из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в ShowExtendedInfo значение true
```

<a id="sym-177799"></a>

## UPLUGIN_NAMESimpleTool::UPLUGIN_NAMESimpleTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.cpp, строка 41 · function

```
UPLUGIN_NAMESimpleTool::UPLUGIN_NAMESimpleTool()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-177800"></a>

## UPLUGIN_NAMESimpleTool::SetWorld

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.cpp, строка 46 · function

```
void UPLUGIN_NAMESimpleTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в this->TargetWorld значение World
```

<a id="sym-177801"></a>

## UPLUGIN_NAMESimpleTool::Setup

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.cpp, строка 52 · function

```
void UPLUGIN_NAMESimpleTool::Setup()
```

AST · строки 52–58

```
54 Вызывает USingleClickTool::Setup()
56 Записывает в Properties значение NewObject<UPLUGIN_NAMESimpleToolProperties>(this)
57 Вызывает AddToolPropertySource(Properties)
```

<a id="sym-177802"></a>

## UPLUGIN_NAMESimpleTool::OnClicked

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.cpp, строка 61 · function

```
void UPLUGIN_NAMESimpleTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 61–94

```
64 Объявляет — FVector NewActorPos = FVector::ZeroVector;
67 Объявляет — FVector RayStart = ClickPos.WorldRay.Origin;
68 Объявляет — FVector RayEnd = ClickPos.WorldRay.PointAt(99999999.f);
69 Объявляет — FCollisionObjectQueryParams QueryParams(FCollisionObjectQueryParams::AllObjects);
70 Объявляет — FHitResult Result;
71 Если (TargetWorld->LineTraceSingleByObjectType(Result, RayStart, RayEnd, QueryParams))
73   Если (AActor* ClickedActor = Result.GetActor())
75     Объявляет — FText ActorInfoMsg;
77     Если (Properties->ShowExtendedInfo)
79       Записывает в ActorInfoMsg значение FText::Format(LOCTEXT("ExtendedActorInfo", "Name: {0}\nClass: {1}"), FText::FromString(ClickedActor->GetName()), FText::FromString(ClickedActor->GetClass()->GetName()) )
84     Иначе
86       Записывает в ActorInfoMsg значение FText::Format(LOCTEXT("BasicActorInfo", "Name: {0}"), FText::FromString(Result.GetActor()->GetName()))
89     Объявляет — FText Title = LOCTEXT("ActorInfoDialogTitle", "Actor Info");
91     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ActorInfoMsg, Title)
```

<a id="sym-177803"></a>

## UPLUGIN_NAMESimpleToolBuilder::CanBuildTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 19 · function

```
bool UPLUGIN_NAMESimpleToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-177804"></a>

## UPLUGIN_NAMESimpleToolBuilder::BuildTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 20 · prototype

```
UInteractiveTool * UPLUGIN_NAMESimpleToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177797)

<a id="sym-177805"></a>

## UPLUGIN_NAMESimpleToolProperties::UPLUGIN_NAMESimpleToolProperties

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 34 · prototype

```
UPLUGIN_NAMESimpleToolProperties::UPLUGIN_NAMESimpleToolProperties()
```

[Разбор связанной реализации](symbols-0178.md#sym-177798)

<a id="sym-177806"></a>

## UPLUGIN_NAMESimpleTool::UPLUGIN_NAMESimpleTool

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 54 · prototype

```
UPLUGIN_NAMESimpleTool::UPLUGIN_NAMESimpleTool()
```

[Разбор связанной реализации](symbols-0178.md#sym-177799)

<a id="sym-177807"></a>

## UPLUGIN_NAMESimpleTool::SetWorld

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 56 · prototype

```
void UPLUGIN_NAMESimpleTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0178.md#sym-177800)

<a id="sym-177808"></a>

## UPLUGIN_NAMESimpleTool::Setup

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 58 · prototype

```
void UPLUGIN_NAMESimpleTool::Setup()
```

[Разбор связанной реализации](symbols-0178.md#sym-177801)

<a id="sym-177809"></a>

## UPLUGIN_NAMESimpleTool::OnClicked

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Private/Tools/PLUGIN_NAMESimpleTool.h, строка 60 · prototype

```
void UPLUGIN_NAMESimpleTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0178.md#sym-177802)

<a id="sym-177810"></a>

## UPLUGIN_NAMEEditorMode::UPLUGIN_NAMEEditorMode

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorMode.h, строка 27 · prototype

```
UPLUGIN_NAMEEditorMode::UPLUGIN_NAMEEditorMode()
```

[Разбор связанной реализации](symbols-0178.md#sym-177752)

<a id="sym-177811"></a>

## UPLUGIN_NAMEEditorMode::~UPLUGIN_NAMEEditorMode

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorMode.h, строка 28 · prototype

```
UPLUGIN_NAMEEditorMode::~UPLUGIN_NAMEEditorMode()
```

[Разбор связанной реализации](symbols-0178.md#sym-177753)

<a id="sym-177812"></a>

## UPLUGIN_NAMEEditorMode::Enter

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorMode.h, строка 31 · prototype

```
void UPLUGIN_NAMEEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0178.md#sym-177755)

Комментарий исходника

```
UEdMode interface
```

<a id="sym-177813"></a>

## UPLUGIN_NAMEEditorMode::ActorSelectionChangeNotify

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorMode.h, строка 32 · prototype

```
void UPLUGIN_NAMEEditorMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0178.md#sym-177754)

<a id="sym-177814"></a>

## UPLUGIN_NAMEEditorMode::CreateToolkit

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorMode.h, строка 33 · prototype

```
void UPLUGIN_NAMEEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0178.md#sym-177756)

<a id="sym-177815"></a>

## UPLUGIN_NAMEEditorMode::GetModeCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorMode.h, строка 34 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UPLUGIN_NAMEEditorMode::GetModeCommands() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177757)

<a id="sym-177816"></a>

## FPLUGIN_NAMEEditorModeCommands::FPLUGIN_NAMEEditorModeCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeCommands.h, строка 13 · prototype

```
FPLUGIN_NAMEEditorModeCommands::FPLUGIN_NAMEEditorModeCommands()
```

[Разбор связанной реализации](symbols-0178.md#sym-177758)

<a id="sym-177817"></a>

## FPLUGIN_NAMEEditorModeCommands::RegisterCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeCommands.h, строка 15 · prototype

```
void FPLUGIN_NAMEEditorModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0178.md#sym-177759)

<a id="sym-177818"></a>

## FPLUGIN_NAMEEditorModeCommands::GetCommands

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeCommands.h, строка 16 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> FPLUGIN_NAMEEditorModeCommands::GetCommands()
```

[Разбор связанной реализации](symbols-0178.md#sym-177760)

<a id="sym-177819"></a>

## FPLUGIN_NAMEEditorModeToolkit::FPLUGIN_NAMEEditorModeToolkit

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeToolkit.h, строка 15 · prototype

```
FPLUGIN_NAMEEditorModeToolkit::FPLUGIN_NAMEEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0178.md#sym-177761)

<a id="sym-177820"></a>

## FPLUGIN_NAMEEditorModeToolkit::Init

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeToolkit.h, строка 18 · prototype

```
void FPLUGIN_NAMEEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0178.md#sym-177762)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-177821"></a>

## FPLUGIN_NAMEEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeToolkit.h, строка 19 · prototype

```
void FPLUGIN_NAMEEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177763)

<a id="sym-177822"></a>

## FPLUGIN_NAMEEditorModeToolkit::GetToolkitFName

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeToolkit.h, строка 22 · prototype

```
FName FPLUGIN_NAMEEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177764)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-177823"></a>

## FPLUGIN_NAMEEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEEditorModeToolkit.h, строка 23 · prototype

```
FText FPLUGIN_NAMEEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177765)

<a id="sym-177824"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEModule.h, строка 16 · prototype

```
void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177825"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/Public/PLUGIN_NAMEModule.h, строка 17 · prototype

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-177826"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 13 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

AST · строки 13–41

```
18 Объявляет — FString BaseDir = IPluginManager::Get().FindPlugin("PLUGIN_NAME")->GetBaseDir();
21 Объявляет — FString LibraryPath;
22 Ветка препроцессора — #if PLATFORM_WINDOWS
23   Записывает в LibraryPath значение FPaths::Combine(*BaseDir, TEXT("Binaries/ThirdParty/PLUGIN_NAMELibrary/Win64/ExampleLibrary.dll"))
24   Ветка препроцессора — #elif PLATFORM_MAC
25     Записывает в LibraryPath значение FPaths::Combine(*BaseDir, TEXT("Source/ThirdParty/PLUGIN_NAMELibrary/Mac/Release/libExampleLibrary.dylib"))
26     Ветка препроцессора — #elif PLATFORM_LINUX
27       Записывает в LibraryPath значение FPaths::Combine(*BaseDir, TEXT("Binaries/ThirdParty/PLUGIN_NAMELibrary/Linux/x86_64-unknown-linux-gnu/libExampleLibrary.so"))
30 Записывает в ExampleLibraryHandle значение !LibraryPath.IsEmpty() ? FPlatformProcess::GetDllHandle(*LibraryPath) : nullptr
32 Если (ExampleLibraryHandle)
35   Вызывает ExampleLibraryFunction()
37 Иначе
39   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ThirdPartyLibraryError", "Failed to load example third party library"))
```

<a id="sym-177827"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/PLUGIN_NAME/Private/PLUGIN_NAME.cpp, строка 43 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

AST · строки 43–51

```
49 Вызывает FPlatformProcess::FreeDllHandle(ExampleLibraryHandle)
50 Записывает в ExampleLibraryHandle значение nullptr
```

<a id="sym-177828"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 12 · prototype

```
void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-177829"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/PLUGIN_NAME/Public/PLUGIN_NAME.h, строка 13 · prototype

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-177830"></a>

## ExampleLibraryFunction

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/ThirdParty/PLUGIN_NAMELibrary/ExampleLibrary.cpp, строка 13 · function

```
EXAMPLELIBRARY_EXPORT void ExampleLibraryFunction()
```

AST · строки 13–20

```
15 Ветка препроцессора — #if defined _WIN32 || defined _WIN64
16   Вызывает MessageBox(NULL, TEXT("Loaded ExampleLibrary.dll from Third Party Plugin sample."), TEXT("Third Party Plugin"), MB_OK)
17   Ветка препроцессора — #else
18     Вызывает printf("Loaded ExampleLibrary from Third Party Plugin sample")
```

<a id="sym-177831"></a>

## ExampleLibraryFunction

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/ThirdParty/PLUGIN_NAMELibrary/Public/PLUGIN_NAMELibrary/ExampleLibrary.h, строка 9 · prototype

```
EXAMPLELIBRARY_IMPORT void ExampleLibraryFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-177832"></a>

## ProxyLOD::InterpolateVertexData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODBarycentricUtilities.h, строка 20 · function

```
T ProxyLOD::InterpolateVertexData(const DArray3d & BarycentricPos,const T (& VertexData)[3])
```

AST · строки 20–24

```
23 Возвращает BarycentricPos[0] * VertexData[0] + BarycentricPos[1] * VertexData[1] + BarycentricPos[2] * VertexData[2]
```

<a id="sym-177833"></a>

## ProxyLOD::ComputeScaledDistances

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODBarycentricUtilities.h, строка 35 · function

```
void ProxyLOD::ComputeScaledDistances(const DTriangle2d & Vertices,const DVec2d & Point,DArray3d & OutScaledDistances)
```

AST · строки 35–41

```
37 Записывает в OutScaledDistances[0] значение ScaledDistanceToLine(Vertices[1], Vertices[2], Point)
38 Записывает в OutScaledDistances[1] значение ScaledDistanceToLine(Vertices[2], Vertices[0], Point)
39 Записывает в OutScaledDistances[2] значение ScaledDistanceToLine(Vertices[0], Vertices[1], Point)
```

<a id="sym-177834"></a>

## ProxyLOD::ConvertScaledDistanceToBarycentric

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODBarycentricUtilities.h, строка 54 · function

```
void ProxyLOD::ConvertScaledDistanceToBarycentric(const DTriangle2d & Vertices,DArray3d & InOutScaledDistances)
```

AST · строки 54–59

```
56 Обновляет InOutScaledDistances[0] операцией /= с ScaledDistanceToLine(Vertices[1], Vertices[2], Vertices[0])
57 Обновляет InOutScaledDistances[1] операцией /= с ScaledDistanceToLine(Vertices[2], Vertices[0], Vertices[1])
58 Обновляет InOutScaledDistances[2] операцией /= с ScaledDistanceToLine(Vertices[0], Vertices[1], Vertices[2])
```

<a id="sym-177835"></a>

## ProxyLOD::ComputeBarycentricWeights

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODBarycentricUtilities.h, строка 72 · function

```
DArray3d ProxyLOD::ComputeBarycentricWeights(const DTriangle2d & Vertices,const DVec2d & Point)
```

AST · строки 72–87

```
76 Объявляет — DArray3d Weights;
78 Вызывает ComputeScaledDistances(Vertices, Point, Weights)
83 Вызывает ConvertScaledDistanceToBarycentric(Vertices, Weights)
86 Возвращает Weights
```

<a id="sym-177836"></a>

## ProxyLOD::ComputeBarycentricWeights

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODBarycentricUtilities.h, строка 102 · function

```
DArray3d ProxyLOD::ComputeBarycentricWeights(const FVector3f (& Vertices)[3],const FVector3f & Point)
```

AST · строки 102–148

```
105 Если (1)
107   Объявляет — const FVector3f U = Vertices[1] - Vertices[0];
108   Объявляет — const FVector3f V = Vertices[2] - Vertices[0];
109   Объявляет — const FVector3f W = Point - Vertices[0];
110   Объявляет — const FVector3f NormDir = FVector3f::CrossProduct(U, V);
111   Объявляет — const float NSqr = FVector3f::DotProduct(NormDir, NormDir);
113   Объявляет — FVector3f Tmp = FVector3f::CrossProduct(U, W);
114   Объявляет — double Gamma = FVector3f::DotProduct(Tmp, NormDir) / NSqr;
116   Записывает в Tmp значение FVector3f::CrossProduct(W, V)
117   Объявляет — double Beta = FVector3f::DotProduct(Tmp, NormDir) / NSqr;
119   Объявляет — DArray3d Result = { 1. - Gamma - Beta, Beta, Gamma };
120   Возвращает Result
122 Иначе
127   Объявляет — const FVector3f E10 = Vertices[1] - Vertices[0];
128   Объявляет — const FVector3f E20 = Vertices[2] - Vertices[0];
129   Объявляет — const FVector3f Ndir = FVector3f::CrossProduct(E10, E20);
130   Объявляет — float LengthSqr = FVector3f::DotProduct(Ndir, Ndir);
134   Объявляет — const FVector3f Pprime = Point - Ndir * FVector3f::DotProduct(Point, Ndir) / LengthSqr;
136   Объявляет — const FVector3f E21 = Vertices[2] - Vertices[1];
137   Объявляет — const FVector3f Na = FVector3f::CrossProduct(E21, Pprime - Vertices[1]);
138   Объявляет — const FVector3f Nb = -FVector3f::CrossProduct(E20, Pprime - Vertices[2]);
139   Объявляет — const FVector3f Nc = FVector3f::CrossProduct(E10, Pprime - Vertices[0]);
141   Объявляет — float Alpha = FVector3f::DotProduct(Na, Ndir) / LengthSqr;
142   Объявляет — float Beta = FVector3f::DotProduct(Nb, Ndir) / LengthSqr;
143   Объявляет — float Gamma = FVector3f::DotProduct(Nc, Ndir) / LengthSqr;
144   Объявляет — DArray3d Result = { Alpha, Beta, Gamma };
145   Возвращает Result
```

<a id="sym-177837"></a>

## ProxyLOD::FTextureAtlasDesc::FTextureAtlasDesc

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 17 · function

```
ProxyLOD::FTextureAtlasDesc::FTextureAtlasDesc()
```

AST · строки 17–21

```
18 Инициализирует — : Size() , Gutter()
20 Пустое тело функции.
```

<a id="sym-177838"></a>

## ProxyLOD::FTextureAtlasDesc::FTextureAtlasDesc

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 23 · function

```
ProxyLOD::FTextureAtlasDesc::FTextureAtlasDesc(const FIntPoint & S,const double G)
```

AST · строки 23–27

```
24 Инициализирует — : Size(S) , Gutter(G)
26 Пустое тело функции.
```

<a id="sym-177839"></a>

## ProxyLOD::TGrid::Create

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 51 · function

```
Ptr ProxyLOD::TGrid::Create(int32 INum,int32 JNum)
```

AST · строки 51–55

```
53 Объявляет — Ptr TwoDGrid(new TGrid(INum, JNum));
54 Возвращает TwoDGrid
```

<a id="sym-177840"></a>

## ProxyLOD::TGrid::TGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 62 · prototype

```
ProxyLOD::TGrid::TGrid(uint32 INum,uint32 JNum)
```

[Разбор связанной реализации](symbols-0178.md#sym-177867)

Комментарий исходника

```
Constructor
@param  INum  number of elements in the 1st direction.
@param  JNum  number of elements in the 2nd direction.
```

<a id="sym-177841"></a>

## ProxyLOD::TGrid::~TGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 68 · prototype

```
ProxyLOD::TGrid::~TGrid()
```

[Разбор связанной реализации](symbols-0178.md#sym-177868)

Комментарий исходника

```
Destructor. Deletes any allocated memory.
```

<a id="sym-177842"></a>

## ProxyLOD::TGrid::Size

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 76 · prototype

```
FIntPoint ProxyLOD::TGrid::Size() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177869)

Комментарий исходника

```
The Shape of this two dimensional grid.

@return (Imax, Jmax) the length of the 1st and 2nd dimensions mananged by this grid.
```

<a id="sym-177843"></a>

## ProxyLOD::TGrid::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 89 · prototype

```
const ValueType & ProxyLOD::TGrid::Get(const uint32 i,const uint32 j) const
```

Употребления имени в той же области · [строка 318](symbols-0178.md#sym-177872) · [строка 323](symbols-0178.md#sym-177873)

Комментарий исходника

```
Const and non-const access memory in 2d layout fashion. 

NB: i should be in the range [0, IMax -1]
    j should be in the range [0, JMax -1]

@param i  The coordinate in first direction.
@param j  The coordinate in second direction.

@return const/nonconst reference to Value nominally stored at (i,j)
```

<a id="sym-177844"></a>

## ProxyLOD::TGrid::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 90 · prototype

```
ValueType & ProxyLOD::TGrid::Get(const uint32 i,const uint32 j)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 318](symbols-0178.md#sym-177872) · [строка 323](symbols-0178.md#sym-177873)

<a id="sym-177845"></a>

## ProxyLOD::TGrid::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 104 · prototype

```
const ValueType & ProxyLOD::TGrid::operator ()(const uint32 i,const uint32 j) const
```

Комментарий исходника

```
Const and non-const access memory in 2d layout fashion.

NB: i should be in the range [0, IMax -1]
    j should be in the range [0, JMax -1]

@param i  The coordinate in first direction.
@param j  The coordinate in second direction.

@return const/nonconst reference to Value nominally stored at (i,j)
```

<a id="sym-177846"></a>

## ProxyLOD::TGrid::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 105 · prototype

```
ValueType & ProxyLOD::TGrid::operator ()(const uint32 i,const uint32 j)
```

Реализация для этой записи пока не установлена.

<a id="sym-177847"></a>

## ProxyLOD::TGrid::GetData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 112 · function

```
const ValueType * ProxyLOD::TGrid::GetData() const
```

AST · строки 112–115

```
114 Возвращает DataArray
```

<a id="sym-177848"></a>

## ProxyLOD::TGrid::GetData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 116 · function

```
ValueType * ProxyLOD::TGrid::GetData()
```

AST · строки 116–119

```
118 Возвращает DataArray
```

<a id="sym-177849"></a>

## ProxyLOD::TGrid::Swap

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 126 · prototype

```
void ProxyLOD::TGrid::Swap(TGrid<ValueType> & other)
```

Комментарий исходника

```
Swap the data payload of this grid with another grid containing the same data type payload.
```

<a id="sym-177850"></a>

## ProxyLOD::TGrid::TGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 132 · function

```
ProxyLOD::TGrid::TGrid(const TGrid & other)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-177851"></a>

## ProxyLOD::TGridWrapper::TGridWrapper

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 161 · prototype

```
ProxyLOD::TGridWrapper::TGridWrapper(TArray<ValueType> & LinearArray,const FIntPoint & Shape)
```

[Разбор связанной реализации](symbols-0178.md#sym-177861)

Комментарий исходника

```
Constructor used to map a TArray to a grid.

NB: It is required that the shape and the size fo the grid are 
    consitent: Shape.X * Shape.Y == LinearArray.Num()

@param  LinearArray  The underlying array to be expressed at a 2d grid.
@param  Shape defines the (Imax, Jmax) extent of the grid
```

<a id="sym-177852"></a>

## ProxyLOD::TGridWrapper::Size

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 168 · prototype

```
FIntPoint ProxyLOD::TGridWrapper::Size() const
```

[Разбор связанной реализации](symbols-0178.md#sym-177862)

Комментарий исходника

```
The Shape of this two dimensional grid.

@return (Imax, Jmax) the length of the 1st and 2nd dimensions managed by this grid.
```

<a id="sym-177853"></a>

## ProxyLOD::TGridWrapper::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 181 · prototype

```
const ValueType & ProxyLOD::TGridWrapper::Get(const int32 i,const int32 j) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177863)

Комментарий исходника

```
Const and non-const access memory in 2d layout fashion.

NB: i should be in the range [0, IMax -1]
    j should be in the range [0, JMax -1]

@param i  The coordinate in first direction.
@param j  The coordinate in second direction.

@return const/nonconst reference to Value nominally stored at (i,j)
```

<a id="sym-177854"></a>

## ProxyLOD::TGridWrapper::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 182 · prototype

```
ValueType & ProxyLOD::TGridWrapper::Get(const int32 i,const int32 j)
```

[Разбор связанной реализации](symbols-0178.md#sym-177864)

<a id="sym-177855"></a>

## ProxyLOD::TGridWrapper::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 195 · prototype

```
const ValueType & ProxyLOD::TGridWrapper::operator ()(const int32 i,const int32 j) const
```

[Разбор связанной реализации](symbols-0178.md#sym-177865)

Комментарий исходника

```
Const and non-const access memory in 2d layout fashion.

NB: i should be in the range [0, IMax -1]
    j should be in the range [0, JMax -1]

@param i  The coordinate in first direction.
@param j  The coordinate in second direction.

@return const/nonconst reference to Value nominally stored at (i,j)
```

<a id="sym-177856"></a>

## ProxyLOD::TGridWrapper::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 196 · prototype

```
ValueType & ProxyLOD::TGridWrapper::operator ()(const int32 i,const int32 j)
```

[Разбор связанной реализации](symbols-0178.md#sym-177866)

<a id="sym-177857"></a>

## ProxyLOD::TGridWrapper::GetData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 204 · function

```
const ValueType * ProxyLOD::TGridWrapper::GetData() const
```

AST · строки 204–207

```
206 Возвращает DataArray
```

<a id="sym-177858"></a>

## ProxyLOD::TGridWrapper::GetData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 208 · function

```
ValueType * ProxyLOD::TGridWrapper::GetData()
```

AST · строки 208–211

```
210 Возвращает DataArray
```

<a id="sym-177859"></a>

## ProxyLOD::TGridWrapper::TGridWrapper

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 216 · prototype

```
ProxyLOD::TGridWrapper::TGridWrapper()
```

Комментарий исходника

```
No.  Can only construct with a TArray
```

<a id="sym-177860"></a>

## ProxyLOD::TGridWrapper::TGridWrapper

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 218 · prototype

```
ProxyLOD::TGridWrapper::TGridWrapper(const TGridWrapper &)
```

Комментарий исходника

```
No need to copy this wrapper.
```

<a id="sym-177861"></a>

## ProxyLOD::TGridWrapper::TGridWrapper

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 229 · function

```
ProxyLOD::TGridWrapper::TGridWrapper(TArray<ValueType> & LinearArray,const FIntPoint & Shape)
```

AST · строки 229–235

```
229 Инициализирует — : IMax(Shape.X), JMax(Shape.Y), DataArray(LinearArray.GetData())
234 Вызывает check(Shape.X * Shape.Y == LinearArray.Num())
```

<a id="sym-177862"></a>

## ProxyLOD::TGridWrapper::Size

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 238 · function

```
FIntPoint ProxyLOD::TGridWrapper::Size() const
```

Возвращает результат FIntPoint с аргументами IMax, JMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает FIntPoint(IMax, JMax)
```

<a id="sym-177863"></a>

## ProxyLOD::TGridWrapper::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 244 · function

```
const ValueType & ProxyLOD::TGridWrapper::Get(const int32 i,const int32 j) const
```

Границы Ctags · строки 244–251

```
246 Вызывает checkSlow(i < IMax && j < JMax)
247 Вызывает checkSlow(i > -1 && j > -1)
249 Объявляет — const size_t Idx = i + j * IMax;
250 Возвращает DataArray[Idx]
```

<a id="sym-177864"></a>

## ProxyLOD::TGridWrapper::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 254 · function

```
ValueType & ProxyLOD::TGridWrapper::Get(const int32 i,const int32 j)
```

Границы Ctags · строки 254–262

```
256 Вызывает checkSlow(i < IMax && j < JMax)
257 Вызывает checkSlow(i > -1 && j > -1)
260 Объявляет — const size_t Idx = i + j * IMax;
261 Возвращает DataArray[Idx]
```

<a id="sym-177865"></a>

## ProxyLOD::TGridWrapper::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 265 · function

```
const ValueType & ProxyLOD::TGridWrapper::operator ()(const int32 i,const int32 j) const
```

Возвращает результат Get с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 265–268

```
267 Возвращает Get(i, j)
```

<a id="sym-177866"></a>

## ProxyLOD::TGridWrapper::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 271 · function

```
ValueType & ProxyLOD::TGridWrapper::operator ()(const int32 i,const int32 j)
```

Возвращает результат Get с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 271–274

```
273 Возвращает Get(i, j)
```

<a id="sym-177867"></a>

## ProxyLOD::TGrid::TGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 280 · function

```
ProxyLOD::TGrid::TGrid(uint32 INum,uint32 JNum)
```

AST · строки 280–286

```
280 Инициализирует — : IMax(INum), JMax(JNum)
284 Записывает в DataArray значение new GridDataType[IMax * JMax]
```

<a id="sym-177868"></a>

## ProxyLOD::TGrid::~TGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 289 · function

```
ProxyLOD::TGrid::~TGrid()
```

AST · строки 289–292

```
291 Если (DataArray)
291   Операция — delete[] DataArray
```

<a id="sym-177869"></a>

## ProxyLOD::TGrid::Size

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 295 · function

```
FIntPoint ProxyLOD::TGrid::Size() const
```

Возвращает результат FIntPoint с аргументами IMax, JMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает FIntPoint(IMax, JMax)
```

<a id="sym-177870"></a>

## ProxyLOD::TGrid::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 300 · function

```
const GridDataType & ProxyLOD::TGrid::Get(const uint32 i,const uint32 j) const
```

Границы Ctags · строки 300–306

```
302 Вызывает checkSlow(i < IMax && j < JMax)
304 Объявляет — const size_t Idx = i + j * IMax;
305 Возвращает DataArray[Idx]
```

<a id="sym-177871"></a>

## ProxyLOD::TGrid::Get

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 308 · function

```
GridDataType & ProxyLOD::TGrid::Get(const uint32 i,const uint32 j)
```

Границы Ctags · строки 308–314

```
310 Вызывает checkSlow(i < IMax && j < JMax)
312 Объявляет — const size_t Idx = i + j * IMax;
313 Возвращает DataArray[Idx]
```

<a id="sym-177872"></a>

## ProxyLOD::TGrid::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 316 · function

```
const GridDataType & ProxyLOD::TGrid::operator ()(const uint32 i,const uint32 j) const
```

Возвращает результат Get с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–319

```
318 Возвращает Get(i, j)
```

<a id="sym-177873"></a>

## ProxyLOD::TGrid::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 321 · function

```
GridDataType & ProxyLOD::TGrid::operator ()(const uint32 i,const uint32 j)
```

Возвращает результат Get с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 321–324

```
323 Возвращает Get(i, j)
```

<a id="sym-177874"></a>

## ProxyLOD::TGrid::Swap

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODGrid2d.h, строка 326 · function

```
void ProxyLOD::TGrid::Swap(TGrid<GridDataType> & other)
```

AST · строки 326–339

```
328 Объявляет — uint32 IMaxTemp = IMax;
329 Объявляет — uint32 JMaxTemp = JMax;
330 Объявляет — GridDataType* DataTemp = DataArray;
332 Записывает в IMax значение other.IMax
333 Записывает в JMax значение other.JMax
334 Записывает в DataArray значение other.DataArray
336 Записывает в other.IMax значение IMaxTemp
337 Записывает в other.JMax значение JMaxTemp
338 Записывает в other.DataArray значение DataTemp
```

<a id="sym-177875"></a>

## __anon29a6cc070111::EvaluateHit

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 24 · function

```
float __anon29a6cc070111::EvaluateHit(const FVector3f & HitPoint,const uint32 SrcPolyId,const FMeshDescriptionArrayAdapter & MeshAdapter,ProxyLOD::FSrcMeshData & HitPayload,TestFunctorType & TestFunctor)
```

AST · строки 24–99

```
27 Объявляет — int32 MeshId, InstanceIdx, LocalFaceNumber;
28 Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly SrcPoly = MeshAdapter.GetRawPoly(SrcPolyId, MeshId, InstanceIdx, LocalFaceNumber, ERawPolyValues::WedgeTexCoords | ERawPolyValues::VertexPositions | ERawPolyValues::WedgeTangents);
29 Объявляет — int32 MaterialIdx = SrcPoly.FaceMaterialIndex;
31 Объявляет — FVector2D UVs[3];
32 Цикл — for (int i = 0; i < 3; ++i)
34   Записывает в UVs[i] значение SrcPoly.WedgeTexCoords[0][i]
38 Объявляет — const FMeshMergeData& MeshMergeData = MeshAdapter.GetMeshMergeData(MeshId);
40 Объявляет — const bool bHasNewUVs = (MeshMergeData.NewUVs.Num() != 0);
42 Если (bHasNewUVs)
44   Объявляет — const TArray<FVector2D>& NewUVs = MeshMergeData.NewUVs;
46   Цикл — for (int32 i = 0, Offset = LocalFaceNumber * 3; i < 3; ++i)
48     Записывает в UVs[i] значение NewUVs[Offset + i]
53 Если (!bHasNewUVs && MeshMergeData.TexCoordBounds.IsValidIndex(MaterialIdx))
55   Объявляет — const FBox2D& Bounds = MeshMergeData.TexCoordBounds[MaterialIdx];
56   Если (Bounds.GetArea() > 0)
58     Объявляет — const FVector2D MinUV = Bounds.Min;
59     Объявляет — const FVector2D ScaleUV(1.0f / (Bounds.Max.X - Bounds.Min.X), 1.0f / (Bounds.Max.Y - Bounds.Min.Y));
61     Цикл — for (int32 i = 0; i < 3; ++i)
64       Записывает в UVs[i] значение (UVs[i] - MinUV) * ScaleUV
69 Записывает в HitPayload.MaterialId значение MaterialIdx
70 Записывает в HitPayload.TriangleId значение SrcPolyId
73 Записывает в HitPayload.BarycentricCoords значение ProxyLOD::ComputeBarycentricWeights(SrcPoly.VertexPositions, HitPoint)
76 Записывает в HitPayload.UV значение ProxyLOD::InterpolateVertexData(HitPayload.BarycentricCoords, UVs)
80 Объявляет — float Chirality[3];
81 Цикл — for (int32 i = 0; i < 3; ++i)
84   Объявляет — FMatrix Basis( FPlane((FVector)SrcPoly.WedgeTangentX[i], 0), FPlane((FVector)SrcPoly.WedgeTangentY[i], 0), FPlane((FVector)SrcPoly.WedgeTangentZ[i], 0), FPlane(0, 0, 0, 1) );
90   Записывает в Chirality[i] значение (Basis.Determinant() < 0) ? -1.f : 1.f
92 Объявляет — float Handedness = FMath::Clamp(ProxyLOD::InterpolateVertexData(HitPayload.BarycentricCoords, Chirality), -1.f, 1.f);
93 Записывает в HitPayload.Handedness значение (Handedness > 0) ? 1 : -1
98 Возвращает TestFunctor(SrcPoly)
```

<a id="sym-177876"></a>

## __anon29a6cc070111::EvaluateHit

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 101 · function

```
float __anon29a6cc070111::EvaluateHit(const FVector3f & HitPoint,const uint32 SrcPolyId,const FMeshDescriptionArrayAdapter & MeshAdapter,ProxyLOD::FSrcMeshData & HitPayload)
```

AST · строки 101–107

```
104 Объявляет — auto NoOpFunctor = [](const FMeshDescriptionArrayAdapter::FRawPoly& RawPoly)->float {return 1; };
106 Возвращает EvaluateHit(HitPoint, SrcPolyId, MeshAdapter, HitPayload, NoOpFunctor)
```

<a id="sym-177877"></a>

## __anon29a6cc070111::EvaluateHit::__anon29a6cc070202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 104 · function

```
float __anon29a6cc070111::EvaluateHit::__anon29a6cc070202(const FMeshDescriptionArrayAdapter::FRawPoly& RawPoly)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Возвращает 1
```

<a id="sym-177878"></a>

## __anon29a6cc070111::EvaluateHit

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 111 · function

```
float __anon29a6cc070111::EvaluateHit(const FkHitResult & HitResult,const FVector3f & RayStart,const FVector3f & RayDirection,const FMeshDescriptionArrayAdapter & MeshAdapter,ProxyLOD::FSrcMeshData & HitPayload)
```

AST · строки 111–139

```
117 Объявляет — const uint32 SrcPolyId = HitResult.Item;
121 Объявляет — const float HitTime = (Forward) ? HitResult.Time : -HitResult.Time;
122 Объявляет — const FVector3f HitPoint = RayStart + HitTime * RayDirection;
124 Объявляет — auto DirectionalTest = [&RayDirection](const FMeshDescriptionArrayAdapter::FRawPoly& RawPoly)->float { // Is the SrcNormal roughly in the same direction as the ray // the face normal of this poly // const FVector3f SrcNormal = ComputeNormal(RawPoly.VertexPositions); FVector3f SrcNormal = RawPoly.WedgeTangentZ[0] + RawPoly.WedgeTangentZ[1] + RawPoly.WedgeTangentZ[2]; SrcNormal.Normalize(); return FVector3f::DotProduct(SrcNormal, RayDirection); };
136 Записывает в HitPayload.Forward значение (Forward == true) ? 1 : 0
138 Возвращает EvaluateHit(HitPoint, SrcPolyId, MeshAdapter, HitPayload, DirectionalTest)
```

<a id="sym-177879"></a>

## __anon29a6cc070111::EvaluateHit::__anon29a6cc070302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 125 · function

```
float __anon29a6cc070111::EvaluateHit::__anon29a6cc070302(const FMeshDescriptionArrayAdapter::FRawPoly& RawPoly)
```

Лямбда AST · строки 125–134

```
124 Захват лямбды — [&RayDirection]
130 Объявляет — FVector3f SrcNormal = RawPoly.WedgeTangentZ[0] + RawPoly.WedgeTangentZ[1] + RawPoly.WedgeTangentZ[2];
131 Вызывает SrcNormal.Normalize()
133 Возвращает FVector3f::DotProduct(SrcNormal, RayDirection)
```

<a id="sym-177880"></a>

## ProxyLOD::CreateCorrespondence

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 146 · function

```
ProxyLOD::FSrcDataGrid::Ptr ProxyLOD::CreateCorrespondence(const FMeshDescriptionArrayAdapter & SrcMesh,const FkDOPTree & SrckDOPTree,const FVertexDataMesh & ReducedMesh,const ProxyLOD::FRasterGrid & UVGrid,const int32 TransferType,float MaxRayLength)
```

AST с фрагментами · строки 146–376

```
154 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::CreateCorrespondence) const
156 Объявляет — int32 TestTransferType = TransferType;
160 Объявляет — const FIntPoint Size = UVGrid.Size();
164 Объявляет — ProxyLOD::FSrcDataGrid::Ptr TargetGridPtr = ProxyLOD::FSrcDataGrid::Create(Size.X, Size.Y);
165 Объявляет — ProxyLOD::FSrcDataGrid& TargetGrid = *TargetGridPtr;
167 Объявляет — FUnitTransformDataProvider kDOPDataProvider(SrckDOPTree);
171 Объявляет — const auto& Indices = ReducedMesh.Indices;
172 Объявляет — const auto& Points = ReducedMesh.Points;
173 Объявляет — const auto& Normal = (ReducedMesh.TransferNormal.Num() == 0) ? ReducedMesh.Normal : ReducedMesh.TransferNormal;
175 Вызывает checkSlow(Normal.Num() == Points.Num())
179 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, Size.Y), [&](const ProxyLOD::FIntRange& Range) { for (int j = Range.begin(); j < Range.end(); ++j) { for (int i = 0; i < Size.X; ++i) { const auto& TexelData = UVGrid(i, j); ProxyLOD::FSrcMeshData& TargetTexel = TargetGrid(i, j); // initialize with values that will be over-written if we // can create a correspondence with the source mesh for this texel. TargetTexel.MaterialId = -1; // This texel is associated with a triangle on the target geometry. if (TexelData.TriangleId > -1) { const uint32 TriangleId = TexelData.TriangleId; // The Barycentric Coords we identify with this texel. // NB: when Data.SignedDistance > 0 this is a point on the closest // triangle. // In order BarycentricCoords = distance from {V0-V1 edge, V1-V2 edge, V2-V1 edge}. const auto& BarycentricCoords = TexelData.BarycentricCoords; // The vertices of the triangle in question. const uint32 Offset = TriangleId * 3; // The triangle in the simplified mesh that corresponds to this texel const FVector3f VertPos[3] = { Points[Indices[Offset + 0]], Points[Indices[Offset + 1]], Points[Indices[Offset + 2]] }; const FVector3f VertNormal[3] = { Normal[Indices[Offset + 0]], Normal[Indices[Offset + 1]], Normal[Indices[Offset + 2]] }; // Find the location in 3d space the corresponds to this UV on this triangle, // this will be the origin for rays we shoot. // NB: This is interpolating based on the texture-space barycentric-coords. // This could introduce some distortion. const FVector3f RayOrigin = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertPos); // face normal.. used for testing // FVector3f RayDirection = ComputeNormal(VertPos); // The averaged normal at this position, revert to face normal if this fails. FVector3f RayDirection = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertNormal); bool bSuccess = RayDirection.Normalize(1.e-5f); // Todo: what if this normalize fails? if (!bSuccess) { RayDirection = ComputeNormal(VertPos); } // Slight offset to the star point when casting rays to insure that we don't miss the case // when the Src geometry is actually co-planar with triangle we are shooting from. const FVector3f ForwardRayStart = RayOrigin - 0.0001 * RayDirection; const FVector3f ReverseRayStart = RayOrigin + 0.0001 * RayDirection; // We have to shoot rays in forward & back-facing normal direction to look for the closest source triangle. // Construct a forward and a reverse ray. FVector3f ForwardRayEnd = ForwardRayStart + RayDirection * MaxRayLength; FVector3f ReverseRayEnd = ReverseRayStart - RayDirection * MaxRayLength; // Find t FkHitResult ForwardResult; TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ForwardRay((FVector)ForwardRayStart, (FVector)ForwardRayEnd, true, kDOPDataProvider, &ForwardResult); FkHitResult ReverseResult; TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ReverseRay((FVector)ReverseRayStart, (FVector)ReverseRayEnd, true, kDOPDataProvider, &ReverseResult); // Fire both rays bool bForwardHit = SrckDOPTree.LineCheck(ForwardRay); bool bReverseHit = SrckDOPTree.LineCheck(ReverseRay); //int32 HitTriIdx = -1; //int32 HitForward = -2; ProxyLOD::FSrcMeshData HitPayload; HitPayload.MaterialId = -1; HitPayload.UV = FVector2D(0.f, 0.f); if (TestTransferType == 0) { if (bForwardHit && bReverseHit) // Both directions hit. { ProxyLOD::FSrcMeshData ForwardHitPayload; const float ForwardHitNormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, ForwardHitPayload); const bool bForwardCodirectional = (ForwardHitNormalDotNormal > 0); ProxyLOD::FSrcMeshData ReverseHitPayload; const float ReverseHitNormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, ReverseHitPayload); const bool bReverseCodirectional = (ReverseHitNormalDotNormal > 0); // If either are co-aligned, we will use it. HitPayload.CoAligned = (bForwardCodirectional || bReverseCodirectional) ? 1 : -1; if (bForwardCodirectional && bReverseCodirectional) // Both hits were "valid" { // pick the closest if (ForwardResult.Time < ReverseResult.Time) { HitPayload = ForwardHitPayload; HitPayload.Forward = 1; } else { HitPayload = ReverseHitPayload; HitPayload.Forward = 0; } } else if (bForwardCodirectional) // only the forward hit was "valid" { HitPayload = ForwardHitPayload; HitPayload.Forward = 1; } else if (bReverseCodirectional) // only the reverse hit was "valid" { HitPayload = ReverseHitPayload; HitPayload.Forward = 0; } else { HitPayload = ReverseHitPayload; HitPayload.Forward = -1; } } else if (bForwardHit) // just forward hit { const float NormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload); HitPayload.CoAligned = (NormalDotNormal > 0) ? 1 : -1; } else if (bReverseHit) // just reverse hit { const float NormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload); HitPayload.CoAligned = (NormalDotNormal > 0) ? 1 : -1; } }// end test type 0 else { float NormalDotNormal; // both directions hit. if (bForwardHit && bReverseHit) { // just pick the closest if (ForwardResult.Time < ReverseResult.Time) { NormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload); } else { NormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload); } } else if (bForwardHit) { NormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload); } else if (bReverseHit) { NormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload); } else { NormalDotNormal = 1; } HitPayload.CoAligned = (NormalDotNormal > 0.f) ? 1 : -1; } // if (HitPayload.MaterialId != -1) { TargetTexel = HitPayload; } } } } })
375 Возвращает TargetGridPtr
```

<a id="sym-177881"></a>

## ProxyLOD::CreateCorrespondence::__anon29a6cc070402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 181 · function

```
ProxyLOD::CreateCorrespondence::__anon29a6cc070402(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 181–373

```
180 Захват лямбды — [&]
183 Цикл — for (int j = Range.begin(); j < Range.end(); ++j)
185   Цикл — for (int i = 0; i < Size.X; ++i)
187     Объявляет — const auto& TexelData = UVGrid(i, j);
188     Объявляет — ProxyLOD::FSrcMeshData& TargetTexel = TargetGrid(i, j);
193     Записывает в TargetTexel.MaterialId значение -1
196     Если (TexelData.TriangleId > -1)
198       Объявляет — const uint32 TriangleId = TexelData.TriangleId;
206       Объявляет — const auto& BarycentricCoords = TexelData.BarycentricCoords;
210       Объявляет — const uint32 Offset = TriangleId * 3;
214       Объявляет — const FVector3f VertPos[3] = { Points[Indices[Offset + 0]], Points[Indices[Offset + 1]], Points[Indices[Offset + 2]] };
215       Объявляет — const FVector3f VertNormal[3] = { Normal[Indices[Offset + 0]], Normal[Indices[Offset + 1]], Normal[Indices[Offset + 2]] };
222       Объявляет — const FVector3f RayOrigin = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertPos);
228       Объявляет — FVector3f RayDirection = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertNormal);
229       Объявляет — bool bSuccess = RayDirection.Normalize(1.e-5f);
230       Если (!bSuccess)
232         Записывает в RayDirection значение ComputeNormal(VertPos)
239       Объявляет — const FVector3f ForwardRayStart = RayOrigin - 0.0001 * RayDirection;
240       Объявляет — const FVector3f ReverseRayStart = RayOrigin + 0.0001 * RayDirection;
244       Объявляет — FVector3f ForwardRayEnd = ForwardRayStart + RayDirection * MaxRayLength;
245       Объявляет — FVector3f ReverseRayEnd = ReverseRayStart - RayDirection * MaxRayLength;
249       Объявляет — FkHitResult ForwardResult;
251       Объявляет — TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ForwardRay((FVector)ForwardRayStart, (FVector)ForwardRayEnd, true, kDOPDataProvider, &ForwardResult);
253       Объявляет — FkHitResult ReverseResult;
255       Объявляет — TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ReverseRay((FVector)ReverseRayStart, (FVector)ReverseRayEnd, true, kDOPDataProvider, &ReverseResult);
260       Объявляет — bool bForwardHit = SrckDOPTree.LineCheck(ForwardRay);
261       Объявляет — bool bReverseHit = SrckDOPTree.LineCheck(ReverseRay);
267       Объявляет — ProxyLOD::FSrcMeshData HitPayload;
268       Записывает в HitPayload.MaterialId значение -1
269       Записывает в HitPayload.UV значение FVector2D(0.f, 0.f)
270       Если (TestTransferType == 0)
273         Если (bForwardHit && bReverseHit)
277           Объявляет — ProxyLOD::FSrcMeshData ForwardHitPayload;
278           Объявляет — const float ForwardHitNormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, ForwardHitPayload);
279           Объявляет — const bool bForwardCodirectional = (ForwardHitNormalDotNormal > 0);
281           Объявляет — ProxyLOD::FSrcMeshData ReverseHitPayload;
282           Объявляет — const float ReverseHitNormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, ReverseHitPayload);
283           Объявляет — const bool bReverseCodirectional = (ReverseHitNormalDotNormal > 0);
286           Записывает в HitPayload.CoAligned значение (bForwardCodirectional || bReverseCodirectional) ? 1 : -1
288           Если (bForwardCodirectional && bReverseCodirectional)
292             Если (ForwardResult.Time < ReverseResult.Time)
294               Записывает в HitPayload значение ForwardHitPayload
295               Записывает в HitPayload.Forward значение 1
297             Иначе
299               Записывает в HitPayload значение ReverseHitPayload
300               Записывает в HitPayload.Forward значение 0
303           Иначе
303             Если (bForwardCodirectional)
305               Записывает в HitPayload значение ForwardHitPayload
306               Записывает в HitPayload.Forward значение 1
308             Иначе
308               Если (bReverseCodirectional)
310                 Записывает в HitPayload значение ReverseHitPayload
311                 Записывает в HitPayload.Forward значение 0
313               Иначе
315                 Записывает в HitPayload значение ReverseHitPayload
316                 Записывает в HitPayload.Forward значение -1
319         Иначе
319           Если (bForwardHit)
321             Объявляет — const float NormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload);
322             Записывает в HitPayload.CoAligned значение (NormalDotNormal > 0) ? 1 : -1
324           Иначе
324             Если (bReverseHit)
326               Объявляет — const float NormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload);
327               Записывает в HitPayload.CoAligned значение (NormalDotNormal > 0) ? 1 : -1
330       Иначе
332         Объявляет — float NormalDotNormal;
335         Если (bForwardHit && bReverseHit)
338           Если (ForwardResult.Time < ReverseResult.Time)
340             Записывает в NormalDotNormal значение EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload)
342           Иначе
344             Записывает в NormalDotNormal значение EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload)
347         Иначе
347           Если (bForwardHit)
349             Записывает в NormalDotNormal значение EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload)
352           Иначе
352             Если (bReverseHit)
354               Записывает в NormalDotNormal значение EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload)
356             Иначе
358               Записывает в NormalDotNormal значение 1
360         Записывает в HitPayload.CoAligned значение (NormalDotNormal > 0.f) ? 1 : -1
364       Если (HitPayload.MaterialId != -1)
366         Записывает в TargetTexel значение HitPayload
```

<a id="sym-177882"></a>

## ProxyLOD::CreateCorrespondence

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 381 · function

```
ProxyLOD::FSrcDataGrid::Ptr ProxyLOD::CreateCorrespondence(const openvdb::Int32Grid & ClosestPolyGrid,const FMeshDescriptionArrayAdapter & SrcMesh,const FkDOPTree & SrckDOPTree,const FVertexDataMesh & ReducedMesh,const ProxyLOD::FRasterGrid & UVGrid,const int32 TransferType,float MaxRayLength)
```

AST · строки 381–602

```
391 Объявляет — const int32 TestTransferType = TransferType;
395 Объявляет — const FIntPoint Size = UVGrid.Size();
399 Объявляет — ProxyLOD::FSrcDataGrid::Ptr TargetGridPtr = ProxyLOD::FSrcDataGrid::Create(Size.X, Size.Y);
400 Объявляет — ProxyLOD::FSrcDataGrid& TargetGrid = *TargetGridPtr;
405 Объявляет — FUnitTransformDataProvider kDOPDataProvider(SrckDOPTree);
409 Объявляет — const auto& Indices = ReducedMesh.Indices;
410 Объявляет — const auto& Points = ReducedMesh.Points;
411 Объявляет — const auto& Normal = (ReducedMesh.TransferNormal.Num() == 0) ? ReducedMesh.Normal : ReducedMesh.TransferNormal;
413 Вызывает checkSlow(Normal.Num() == Points.Num())
419 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, Size.Y), [&](const ProxyLOD::FIntRange& Range) { // Accessor used to find the closest poly used in generating the isosurface openvdb::Int32Grid::ConstAccessor ClosestPolyIdAccessor = ClosestPolyGrid.getConstAccessor(); const auto& XForm = ClosestPolyGrid.transform(); for (int j = Range.begin(); j < Range.end(); ++j) { for (int i = 0; i < Size.X; ++i) { const auto& TexelData = UVGrid(i, j); ProxyLOD::FSrcMeshData& TargetTexel = TargetGrid(i, j); TargetTexel.MaterialId = -1; if (TexelData.TriangleId > -1) { const uint32 TriangleId = TexelData.TriangleId; // The Barycentric Coords we identify with this texel. // NB: when Data.SignedDistance > 0 this is a point on the closest // triangle. // In order BarycentricCoords = distance from {V0-V1 edge, V1-V2 edge, V2-V1 edge}. const auto& BarycentricCoords = TexelData.BarycentricCoords; // The vertices of the triangle in question. const uint32 Offset = TriangleId * 3; // The triangle in the simplified mesh that corresponds to this texel const FVector3f VertPos[3] = { Points[Indices[Offset + 0]], Points[Indices[Offset + 1]], Points[Indices[Offset + 2]] }; // Find the location in 3d space the corresponds to this UV on this triangle, // this will be the origin for rays we shoot. // NB: This is interpolating based on the texture-space barycentric-coords. // This could introduce some distortion. const FVector3f RayOrigin = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertPos); ProxyLOD::FSrcMeshData HitPayload; HitPayload.MaterialId = -1; HitPayload.UV = FVector2D(0.f, 0.f); // Find the closest poly using the vdb index grid. This should only return src polys that contributed // to the resulting iso-surface. openvdb::Int32 ClosestPolyId; const openvdb::Coord ijk = XForm.worldToIndexCellCentered(openvdb::Vec3d(RayOrigin.X, RayOrigin.Y, RayOrigin.Z)); bool bFoundClosePoly = ClosestPolyIdAccessor.probeValue(ijk, ClosestPolyId); if (bFoundClosePoly) { // compute the barycentric coords of the projection of 'RayOrigin' onto the closest poly EvaluateHit(RayOrigin, ClosestPolyId, SrcMesh, HitPayload); HitPayload.Forward = -2; } else { const FVector3f VertNormal[3] = { Normal[Indices[Offset + 0]], Normal[Indices[Offset + 1]], Normal[Indices[Offset + 2]] }; // Look for the closest poly. // face normal.. used for testing // FVector3f RayDirection = ComputeNormal(VertPos); // The averaged normal at this position. FVector3f RayDirection = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertNormal); RayDirection.Normalize(); // Todo: what if this normalize fails? // Slight offset to the star point when casting rays to insure that we don't miss the case // when the Src geometry is actually co-planar with triangle we are shooting from. const FVector3f ForwardRayStart = RayOrigin - 0.0001 * RayDirection; const FVector3f ReverseRayStart = RayOrigin + 0.0001 * RayDirection; // We have to shoot rays in forward & backfacing normal direction to look for the closest source triangle. // Construct a forward and a reverse ray. FVector3f ForwardRayEnd = ForwardRayStart + RayDirection * MaxRayLength; FVector3f ReverseRayEnd = ReverseRayStart - RayDirection * MaxRayLength; // Find t FkHitResult ForwardResult; TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ForwardRay((FVector)ForwardRayStart, (FVector)ForwardRayEnd, true, kDOPDataProvider, &ForwardResult); FkHitResult ReverseResult; TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ReverseRay((FVector)ReverseRayStart, (FVector)ReverseRayEnd, true, kDOPDataProvider, &ReverseResult); // Fire both rays bool bForwardHit = SrckDOPTree.LineCheck(ForwardRay); bool bReverseHit = SrckDOPTree.LineCheck(ReverseRay); if (bForwardHit && bReverseHit) // Both directions hit. { ProxyLOD::FSrcMeshData ForwardHitPayload; const float ForwardHitNormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, ForwardHitPayload); const bool bForwardCodirectional = (ForwardHitNormalDotNormal > 0); ProxyLOD::FSrcMeshData ReverseHitPayload; const float ReverseHitNormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, ReverseHitPayload); const bool bReverseCodirectional = (ReverseHitNormalDotNormal > 0); if (bForwardCodirectional && bReverseCodirectional) // Both hits were "valid" { if (TestTransferType == 0) { // pick the closest. if (ForwardResult.Time < ReverseResult.Time) { HitPayload = ForwardHitPayload; } else { HitPayload = ReverseHitPayload; } } else { // pick forward HitPayload = ForwardHitPayload; } } else if (bForwardCodirectional) // only the forward hit was "valid" { // pick forward HitPayload = ForwardHitPayload; } else if (bReverseCodirectional) // only the reverse hit was "valid" { HitPayload = ReverseHitPayload; } else { HitPayload = ReverseHitPayload; HitPayload.Forward = -1; } } else if (bForwardHit) { EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload); } else if (bReverseHit) { EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload); } } // if (HitPayload.MaterialId != -1) { TargetTexel = HitPayload; } } } } })
601 Возвращает TargetGridPtr
```

<a id="sym-177883"></a>

## ProxyLOD::CreateCorrespondence::__anon29a6cc070502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 421 · function

```
ProxyLOD::CreateCorrespondence::__anon29a6cc070502(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 421–599

```
420 Захват лямбды — [&]
425 Объявляет — openvdb::Int32Grid::ConstAccessor ClosestPolyIdAccessor = ClosestPolyGrid.getConstAccessor();
426 Объявляет — const auto& XForm = ClosestPolyGrid.transform();
429 Цикл — for (int j = Range.begin(); j < Range.end(); ++j)
431   Цикл — for (int i = 0; i < Size.X; ++i)
433     Объявляет — const auto& TexelData = UVGrid(i, j);
434     Объявляет — ProxyLOD::FSrcMeshData& TargetTexel = TargetGrid(i, j);
435     Записывает в TargetTexel.MaterialId значение -1
437     Если (TexelData.TriangleId > -1)
439       Объявляет — const uint32 TriangleId = TexelData.TriangleId;
447       Объявляет — const auto& BarycentricCoords = TexelData.BarycentricCoords;
451       Объявляет — const uint32 Offset = TriangleId * 3;
455       Объявляет — const FVector3f VertPos[3] = { Points[Indices[Offset + 0]], Points[Indices[Offset + 1]], Points[Indices[Offset + 2]] };
462       Объявляет — const FVector3f RayOrigin = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertPos);
465       Объявляет — ProxyLOD::FSrcMeshData HitPayload;
466       Записывает в HitPayload.MaterialId значение -1
467       Записывает в HitPayload.UV значение FVector2D(0.f, 0.f)
472       Объявляет — openvdb::Int32 ClosestPolyId;
473       Объявляет — const openvdb::Coord ijk = XForm.worldToIndexCellCentered(openvdb::Vec3d(RayOrigin.X, RayOrigin.Y, RayOrigin.Z));
474       Объявляет — bool bFoundClosePoly = ClosestPolyIdAccessor.probeValue(ijk, ClosestPolyId);
476       Если (bFoundClosePoly)
480         Вызывает EvaluateHit(RayOrigin, ClosestPolyId, SrcMesh, HitPayload)
481         Записывает в HitPayload.Forward значение -2
484       Иначе
488         Объявляет — const FVector3f VertNormal[3] = { Normal[Indices[Offset + 0]], Normal[Indices[Offset + 1]], Normal[Indices[Offset + 2]] };
499         Объявляет — FVector3f RayDirection = ProxyLOD::InterpolateVertexData(BarycentricCoords, VertNormal);
500         Вызывает RayDirection.Normalize()
507         Объявляет — const FVector3f ForwardRayStart = RayOrigin - 0.0001 * RayDirection;
508         Объявляет — const FVector3f ReverseRayStart = RayOrigin + 0.0001 * RayDirection;
512         Объявляет — FVector3f ForwardRayEnd = ForwardRayStart + RayDirection * MaxRayLength;
513         Объявляет — FVector3f ReverseRayEnd = ReverseRayStart - RayDirection * MaxRayLength;
517         Объявляет — FkHitResult ForwardResult;
519         Объявляет — TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ForwardRay((FVector)ForwardRayStart, (FVector)ForwardRayEnd, true, kDOPDataProvider, &ForwardResult);
521         Объявляет — FkHitResult ReverseResult;
523         Объявляет — TkDOPLineCollisionCheck<const FUnitTransformDataProvider, uint32> ReverseRay((FVector)ReverseRayStart, (FVector)ReverseRayEnd, true, kDOPDataProvider, &ReverseResult);
528         Объявляет — bool bForwardHit = SrckDOPTree.LineCheck(ForwardRay);
529         Объявляет — bool bReverseHit = SrckDOPTree.LineCheck(ReverseRay);
531         Если (bForwardHit && bReverseHit)
533           Объявляет — ProxyLOD::FSrcMeshData ForwardHitPayload;
534           Объявляет — const float ForwardHitNormalDotNormal = EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, ForwardHitPayload);
535           Объявляет — const bool bForwardCodirectional = (ForwardHitNormalDotNormal > 0);
537           Объявляет — ProxyLOD::FSrcMeshData ReverseHitPayload;
538           Объявляет — const float ReverseHitNormalDotNormal = EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, ReverseHitPayload);
539           Объявляет — const bool bReverseCodirectional = (ReverseHitNormalDotNormal > 0);
542           Если (bForwardCodirectional && bReverseCodirectional)
544             Если (TestTransferType == 0)
547               Если (ForwardResult.Time < ReverseResult.Time)
549                 Записывает в HitPayload значение ForwardHitPayload
551               Иначе
553                 Записывает в HitPayload значение ReverseHitPayload
557             Иначе
560               Записывает в HitPayload значение ForwardHitPayload
563           Иначе
563             Если (bForwardCodirectional)
566               Записывает в HitPayload значение ForwardHitPayload
568             Иначе
568               Если (bReverseCodirectional)
570                 Записывает в HitPayload значение ReverseHitPayload
572               Иначе
574                 Записывает в HitPayload значение ReverseHitPayload
575                 Записывает в HitPayload.Forward значение -1
578         Иначе
578           Если (bForwardHit)
580             Вызывает EvaluateHit<true>(ForwardResult, ForwardRayStart, RayDirection, SrcMesh, HitPayload)
582           Иначе
582             Если (bReverseHit)
584               Вызывает EvaluateHit<false>(ReverseResult, ReverseRayStart, RayDirection, SrcMesh, HitPayload)
590       Если (HitPayload.MaterialId != -1)
592         Записывает в TargetTexel значение HitPayload
```

<a id="sym-177884"></a>

## __anon29a6cc070611::TransferMaterial

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 609 · function

```
void __anon29a6cc070611::TransferMaterial(const ProxyLOD::FSrcDataGrid & CorrespondenceGrid,const ProxyLOD::FRasterGrid & UVGrid,const TArray<FFlattenMaterial> & InputMaterials,TArray<FLinearColor> & SamplesBuffer,const FLinearColor DefaultColor=FLinearColor (0.,0.,0.,0.))
```

AST · строки 609–735

```
611 Вызывает checkSlow(CorrespondenceGrid.Size() == UVGrid.Size())
613 Объявляет — const FIntPoint Size = UVGrid.Size();
614 Объявляет — const int32 BufferSize = Size.X * Size.Y;
615 Вызывает ResizeArray(SamplesBuffer, BufferSize)
619 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, BufferSize), [&SamplesBuffer, DefaultColor](const ProxyLOD::FIntRange& Range) { const float MinFloat = std::numeric_limits<float>::lowest(); FLinearColor* Data = SamplesBuffer.GetData(); for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) Data[i] = DefaultColor; })
630 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, Size.Y), [&](const ProxyLOD::FIntRange& Range) { const FColor EmptySrcColor = FColor::Black; auto GetColorFromBuffer = [](const FIntPoint& Size, const TArray<FColor>& Buffer, const FIntPoint& ij)->FLinearColor { FIntPoint SampleIJ = ij; // if the sample requested is outside the 2d array bounds, just shift it to the closest valid point. if (SampleIJ.X > Size.X - 1) SampleIJ.X = Size.X - 1; if (SampleIJ.Y > Size.Y - 1) SampleIJ.Y = Size.Y - 1; if (SampleIJ.X < 0) SampleIJ.X = 0; if (SampleIJ.Y < 0) SampleIJ.Y = 0; FColor SampleColor = Buffer[SampleIJ.X + SampleIJ.Y * Size.X]; return FLinearColor(SampleColor); }; for (int32 j = Range.begin(); j < Range.end(); ++j) { for (int32 i = 0; i < Size.X; ++i) { const float MinFloat = std::numeric_limits<float>::lowest(); // init the result with a non-valid number. FLinearColor ResultLinearColor = FLinearColor(MinFloat, 0.f, 0.f, 0.f); const auto& DstTexelData = UVGrid(i, j); const int32 DstTriangleId = DstTexelData.TriangleId; const ProxyLOD::FSrcMeshData& CorrespondenceData = CorrespondenceGrid(i, j); if (DstTriangleId > -1) { if (CorrespondenceData.MaterialId == -1) continue; const int32 MaterialIdx = CorrespondenceData.MaterialId; FVector2D SrcUV = CorrespondenceData.UV; // Why is this happening? if (SrcUV.X > 1 || SrcUV.X < 0 || SrcUV.Y > 1 || SrcUV.Y < 0) { SrcUV = FVector2D(0.f, 0.f); } const FIntPoint SrcBufferSize = InputMaterials[MaterialIdx].GetPropertySize(PropertyType); const TArray<FColor>& SrcBuffer = InputMaterials[MaterialIdx].GetPropertySamples(PropertyType); // Look up the color at the hit point // bilinear interpolation of the color if (SrcBuffer.Num() > 1) { const FVector2D SrcTexelLocation(SrcUV.X * SrcBufferSize.X, SrcUV.Y * SrcBufferSize.Y); // 0,0 corner const FIntPoint Min(FMath::FloorToInt32(SrcTexelLocation.X), FMath::FloorToInt32(SrcTexelLocation.Y)); // offset. const FVector2D Delta(SrcTexelLocation.X - (float)Min.X, SrcTexelLocation.Y - (float)Min.Y); // corner samples. FLinearColor Samples[4]; Samples[0] = GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 0)); Samples[1] = GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 0)); Samples[2] = GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 1)); Samples[3] = GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 1)); FLinearColor BilinearInterp = Samples[0] * (1. - Delta.X) * (1. - Delta.Y) + Samples[1] * Delta.X * (1. - Delta.Y) + Samples[2] * (1. - Delta.X) * Delta.Y + Samples[3] * Delta.X * Delta.Y; // The interpolated color ResultLinearColor = BilinearInterp; } else if (SrcBuffer.Num() == 1) { //ResultColor = SrcBuffer[0]; ResultLinearColor = FLinearColor(SrcBuffer[0]); } else // SrcBuffer.Num() == 0 { //ResultColor = EmptySrcColor; ResultLinearColor = FLinearColor(EmptySrcColor); } } // Store the result. SamplesBuffer[i + j * Size.X] = ResultLinearColor; } } })
```

<a id="sym-177885"></a>

## __anon29a6cc070611::TransferMaterial::__anon29a6cc070702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 621 · function

```
__anon29a6cc070611::TransferMaterial::__anon29a6cc070702(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 621–625

```
620 Захват лямбды — [&SamplesBuffer, DefaultColor]
622 Объявляет — const float MinFloat = std::numeric_limits<float>::lowest();
623 Объявляет — FLinearColor* Data = SamplesBuffer.GetData();
624 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
624   Записывает в Data[i] значение DefaultColor
```

<a id="sym-177886"></a>

## __anon29a6cc070611::TransferMaterial::__anon29a6cc070802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 632 · function

```
__anon29a6cc070611::TransferMaterial::__anon29a6cc070802(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 632–734

```
631 Захват лямбды — [&]
634 Объявляет — const FColor EmptySrcColor = FColor::Black;
636 Объявляет — auto GetColorFromBuffer = [](const FIntPoint& Size, const TArray<FColor>& Buffer, const FIntPoint& ij)->FLinearColor { FIntPoint SampleIJ = ij; // if the sample requested is outside the 2d array bounds, just shift it to the closest valid point. if (SampleIJ.X > Size.X - 1) SampleIJ.X = Size.X - 1; if (SampleIJ.Y > Size.Y - 1) SampleIJ.Y = Size.Y - 1; if (SampleIJ.X < 0) SampleIJ.X = 0; if (SampleIJ.Y < 0) SampleIJ.Y = 0; FColor SampleColor = Buffer[SampleIJ.X + SampleIJ.Y * Size.X]; return FLinearColor(SampleColor); };
650 Цикл — for (int32 j = Range.begin(); j < Range.end(); ++j)
653   Цикл — for (int32 i = 0; i < Size.X; ++i)
656     Объявляет — const float MinFloat = std::numeric_limits<float>::lowest();
659     Объявляет — FLinearColor ResultLinearColor = FLinearColor(MinFloat, 0.f, 0.f, 0.f);
661     Объявляет — const auto& DstTexelData = UVGrid(i, j);
662     Объявляет — const int32 DstTriangleId = DstTexelData.TriangleId;
663     Объявляет — const ProxyLOD::FSrcMeshData& CorrespondenceData = CorrespondenceGrid(i, j);
665     Если (DstTriangleId > -1)
668       Если (CorrespondenceData.MaterialId == -1)
668         Переходит к следующей итерации — continue;
670       Объявляет — const int32 MaterialIdx = CorrespondenceData.MaterialId;
672       Объявляет — FVector2D SrcUV = CorrespondenceData.UV;
675       Если (SrcUV.X > 1 || SrcUV.X < 0 || SrcUV.Y > 1 || SrcUV.Y < 0)
677         Записывает в SrcUV значение FVector2D(0.f, 0.f)
681       Объявляет — const FIntPoint SrcBufferSize = InputMaterials[MaterialIdx].GetPropertySize(PropertyType);
682       Объявляет — const TArray<FColor>& SrcBuffer = InputMaterials[MaterialIdx].GetPropertySamples(PropertyType);
688       Если (SrcBuffer.Num() > 1)
690         Объявляет — const FVector2D SrcTexelLocation(SrcUV.X * SrcBufferSize.X, SrcUV.Y * SrcBufferSize.Y);
693         Объявляет — const FIntPoint Min(FMath::FloorToInt32(SrcTexelLocation.X), FMath::FloorToInt32(SrcTexelLocation.Y));
696         Объявляет — const FVector2D Delta(SrcTexelLocation.X - (float)Min.X, SrcTexelLocation.Y - (float)Min.Y);
699         Объявляет — FLinearColor Samples[4];
700         Записывает в Samples[0] значение GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 0))
701         Записывает в Samples[1] значение GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 0))
702         Записывает в Samples[2] значение GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 1))
703         Записывает в Samples[3] значение GetColorFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 1))
705         Объявляет — FLinearColor BilinearInterp = Samples[0] * (1. - Delta.X) * (1. - Delta.Y) + Samples[1] * Delta.X * (1. - Delta.Y) + Samples[2] * (1. - Delta.X) * Delta.Y + Samples[3] * Delta.X * Delta.Y;
712         Записывает в ResultLinearColor значение BilinearInterp
714       Иначе
714         Если (SrcBuffer.Num() == 1)
717           Записывает в ResultLinearColor значение FLinearColor(SrcBuffer[0])
720         Иначе
723           Записывает в ResultLinearColor значение FLinearColor(EmptySrcColor)
730     Записывает в SamplesBuffer[i + j * Size.X] значение ResultLinearColor
```

<a id="sym-177887"></a>

## __anon29a6cc070611::TransferMaterial::__anon29a6cc070802::__anon29a6cc070902

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 637 · function

```
FLinearColor __anon29a6cc070611::TransferMaterial::__anon29a6cc070802::__anon29a6cc070902(const FIntPoint& Size, const TArray<FColor>& Buffer, const FIntPoint& ij)
```

Лямбда AST · строки 637–648

```
636 Захват лямбды — []
638 Объявляет — FIntPoint SampleIJ = ij;
640 Если (SampleIJ.X > Size.X - 1)
640   Записывает в SampleIJ.X значение Size.X - 1
641 Если (SampleIJ.Y > Size.Y - 1)
641   Записывает в SampleIJ.Y значение Size.Y - 1
642 Если (SampleIJ.X < 0)
642   Записывает в SampleIJ.X значение 0
643 Если (SampleIJ.Y < 0)
643   Записывает в SampleIJ.Y значение 0
645 Объявляет — FColor SampleColor = Buffer[SampleIJ.X + SampleIJ.Y * Size.X];
647 Возвращает FLinearColor(SampleColor)
```

<a id="sym-177888"></a>

## __anon29a6cc070611::DownSample2dGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 748 · function

```
void __anon29a6cc070611::DownSample2dGrid(const ProxyLOD::FLinearColorGrid & InSrcGrid,ProxyLOD::TGrid<FLinearColor> & OutGrid)
```

AST · строки 748–842

```
750 Операция — typedef FLinearColor ValueType;
752 Объявляет — const FIntPoint SrcSize = InSrcGrid.Size();
753 Объявляет — const FIntPoint DstSize = OutGrid.Size();
755 Вызывает checkSlow(SrcSize.X >= DstSize.X)
756 Вызывает checkSlow(SrcSize.Y >= DstSize.Y)
759 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, DstSize.Y), [&InSrcGrid, &OutGrid](const ProxyLOD::FIntRange& Range) { const int32 I = OutGrid.Size().X; const int32 SrcI = InSrcGrid.Size().X; const int32 SrcJ = InSrcGrid.Size().Y; double Dx = 1. / double(I); double Dy = 1. / double(OutGrid.Size().Y); double SrcDx = 1. / double(SrcI); double SrcDy = 1. / double(SrcJ); for (int32 j = Range.begin(), J = Range.end(); j < J; ++j) { // loop over the 'fast' grid direction, gathering from the src grid. for (int32 i = 0; i < I; ++i) { // Destination for our data is a // small square centered on i+1/2, j+1/2 // in unit space (US) double DstUSMin[2] = { Dx * i, Dy * j }; double DstUSMax[2] = { Dx * (i + 1), Dy * (j + 1) }; // Where are these corners in the SrcGrid // in the grid index space (IS) ? int32 SrcISMin[2] = { FMath::FloorToInt32(DstUSMin[0] * SrcI), FMath::FloorToInt32(DstUSMin[1] * SrcJ) }; int32 SrcISMax[2] = { FMath::CeilToInt32(DstUSMax[0] * SrcI), FMath::CeilToInt32(DstUSMax[1] * SrcJ) }; // clip against boundary SrcISMin[0] = FMath::Max(SrcISMin[0], 0); SrcISMin[1] = FMath::Max(SrcISMin[1], 0); SrcISMax[0] = FMath::Min(SrcISMax[0], SrcI); SrcISMax[1] = FMath::Min(SrcISMax[1], SrcJ); // access to the value we are going to update ValueType& DstValue = OutGrid(i, j); DstValue = ValueType(ForceInitToZero); double TotalIntersectArea = 0.; // loop over the src region that contributes to the dst region for (int32 jsrc = SrcISMin[1]; jsrc < SrcISMax[1]; ++jsrc) { for (int32 isrc = SrcISMin[0]; isrc < SrcISMax[0]; ++isrc) { const ValueType SrcValue = InSrcGrid(isrc, jsrc); // the bounding box in unit space for this src grid cell double SrcUSMin[2] = { SrcDx * isrc, SrcDy * jsrc }; double SrcUSMax[2] = { SrcDx * (isrc + 1), SrcDy * (jsrc + 1) }; // compute the intersection of the Src grid cell with the Dst grid cell. double IntersectMin[2] = { FMath::Max(SrcUSMin[0], DstUSMin[0]), FMath::Max(SrcUSMin[1], DstUSMin[1]) }; double IntersectMax[2] = { FMath::Min(SrcUSMax[0], DstUSMax[0]), FMath::Min(SrcUSMax[1], DstUSMax[1]) }; // area of intersection double IntersectArea = (IntersectMax[0] - IntersectMin[0]) * (IntersectMax[1] - IntersectMin[1]); TotalIntersectArea += IntersectArea; DstValue += IntersectArea * SrcValue; } } if (TotalIntersectArea > .1 * Dx * Dy) // less that 1/10 of the target texel { DstValue = DstValue / TotalIntersectArea; } else { DstValue = ValueType(ForceInitToZero); } } } })
```

<a id="sym-177889"></a>

## __anon29a6cc070611::DownSample2dGrid::__anon29a6cc070a02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 760 · function

```
__anon29a6cc070611::DownSample2dGrid::__anon29a6cc070a02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 760–841

```
759 Захват лямбды — [&InSrcGrid, &OutGrid]
761 Объявляет — const int32 I = OutGrid.Size().X;
763 Объявляет — const int32 SrcI = InSrcGrid.Size().X;
764 Объявляет — const int32 SrcJ = InSrcGrid.Size().Y;
766 Объявляет — double Dx = 1. / double(I);
767 Объявляет — double Dy = 1. / double(OutGrid.Size().Y);
769 Объявляет — double SrcDx = 1. / double(SrcI);
770 Объявляет — double SrcDy = 1. / double(SrcJ);
774 Цикл — for (int32 j = Range.begin(), J = Range.end(); j < J; ++j)
778   Цикл — for (int32 i = 0; i < I; ++i)
784     Объявляет — double DstUSMin[2] = { Dx * i, Dy * j };
785     Объявляет — double DstUSMax[2] = { Dx * (i + 1), Dy * (j + 1) };
789     Объявляет — int32 SrcISMin[2] = { FMath::FloorToInt32(DstUSMin[0] * SrcI), FMath::FloorToInt32(DstUSMin[1] * SrcJ) };
790     Объявляет — int32 SrcISMax[2] = { FMath::CeilToInt32(DstUSMax[0] * SrcI), FMath::CeilToInt32(DstUSMax[1] * SrcJ) };
793     Записывает в SrcISMin[0] значение FMath::Max(SrcISMin[0], 0)
794     Записывает в SrcISMin[1] значение FMath::Max(SrcISMin[1], 0)
796     Записывает в SrcISMax[0] значение FMath::Min(SrcISMax[0], SrcI)
797     Записывает в SrcISMax[1] значение FMath::Min(SrcISMax[1], SrcJ)
800     Объявляет — ValueType& DstValue = OutGrid(i, j);
802     Записывает в DstValue значение ValueType(ForceInitToZero)
804     Объявляет — double TotalIntersectArea = 0.;
806     Цикл — for (int32 jsrc = SrcISMin[1]; jsrc < SrcISMax[1]; ++jsrc)
808       Цикл — for (int32 isrc = SrcISMin[0]; isrc < SrcISMax[0]; ++isrc)
810         Объявляет — const ValueType SrcValue = InSrcGrid(isrc, jsrc);
813         Объявляет — double SrcUSMin[2] = { SrcDx * isrc, SrcDy * jsrc };
814         Объявляет — double SrcUSMax[2] = { SrcDx * (isrc + 1), SrcDy * (jsrc + 1) };
817         Объявляет — double IntersectMin[2] = { FMath::Max(SrcUSMin[0], DstUSMin[0]), FMath::Max(SrcUSMin[1], DstUSMin[1]) };
818         Объявляет — double IntersectMax[2] = { FMath::Min(SrcUSMax[0], DstUSMax[0]), FMath::Min(SrcUSMax[1], DstUSMax[1]) };
821         Объявляет — double IntersectArea = (IntersectMax[0] - IntersectMin[0]) * (IntersectMax[1] - IntersectMin[1]);
823         Обновляет TotalIntersectArea операцией += с IntersectArea
824         Обновляет DstValue операцией += с IntersectArea * SrcValue
829     Если (TotalIntersectArea > .1 * Dx * Dy)
831       Записывает в DstValue значение DstValue / TotalIntersectArea
833     Иначе
835       Записывает в DstValue значение ValueType(ForceInitToZero)
```

<a id="sym-177890"></a>

## __anon29a6cc070611::SparseDownSampleColor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 857 · function

```
void __anon29a6cc070611::SparseDownSampleColor(const ProxyLOD::TGridWrapper<FLinearColor> & SuperSampleGrid,ProxyLOD::FLinearColorGrid & OutGrid,const FLinearColor DefaultColor=FLinearColor (0.,0.,0.,0.))
```

AST · строки 857–945

```
859 Объявляет — FIntPoint SuperSampleSize = SuperSampleGrid.Size();
860 Объявляет — FIntPoint ResultSize = OutGrid.Size();
861 Объявляет — const int32 NumXSuperSamples = SuperSampleSize.X / ResultSize.X;
862 Объявляет — const int32 NumYSuperSamples = SuperSampleSize.Y / ResultSize.Y;
864 Вызывает checkSlow(SuperSampleSize.X == ResultSize.X * NumXSuperSamples)
865 Вызывает checkSlow(SuperSampleSize.Y == ResultSize.Y * NumYSuperSamples)
869 Объявляет — const auto ComputeLuma = [](const FLinearColor& Color)->float { bool bUseRec709 = false; float Result; if (bUseRec709) { Result = Color.R * 0.2126 + Color.G * 0.7152 + Color.B * 0.0722; } else { Result = Color.GetLuminance(); } return Result; };
888 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, ResultSize.Y), [&](const ProxyLOD::FIntRange& Range) { const FLinearColor* SuperSampleBuffer = SuperSampleGrid.GetData(); FLinearColor* ResultBuffer = OutGrid.GetData(); for (int32 j = Range.begin(), J = Range.end(); j < J; ++j) { int32 joffset = j * NumYSuperSamples; for (int32 i = 0; i < ResultSize.X; ++i) { FLinearColor ResultColor(0, 0, 0, 0); float Luma = 0; uint32 ResultCount = 0; int32 ioffset = i * NumXSuperSamples; // loop over the super samples for (int32 jj = joffset; jj < joffset + NumYSuperSamples; ++jj) { for (int32 ii = ioffset; ii < ioffset + NumXSuperSamples; ++ii) { const FLinearColor& SuperSampleColor = SuperSampleBuffer[ii + jj * SuperSampleSize.X]; if (SuperSampleColor.R != std::numeric_limits<float>::lowest()) { ResultColor += SuperSampleColor; Luma += ComputeLuma(SuperSampleColor); ResultCount++; } } } // Average the result if (ResultCount > 0) { ResultColor = ResultColor / float(ResultCount); Luma = Luma / float(ResultCount); float TmpLuma = ComputeLuma(ResultColor); if (TmpLuma > 1.e-3) { float LumaCorrection = Luma / ComputeLuma(ResultColor); ResultColor *= LumaCorrection; } } else { ResultColor = DefaultColor; } // write it into the buffer ResultBuffer[i + j * ResultSize.X] = ResultColor; } } })
```

<a id="sym-177891"></a>

## __anon29a6cc070611::SparseDownSampleColor::__anon29a6cc070b02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 870 · function

```
float __anon29a6cc070611::SparseDownSampleColor::__anon29a6cc070b02(const FLinearColor& Color)
```

Лямбда AST · строки 870–884

```
869 Захват лямбды — []
871 Объявляет — bool bUseRec709 = false;
872 Объявляет — float Result;
874 Если (bUseRec709)
876   Записывает в Result значение Color.R * 0.2126 + Color.G * 0.7152 + Color.B * 0.0722
878 Иначе
880   Записывает в Result значение Color.GetLuminance()
883 Возвращает Result
```

<a id="sym-177892"></a>

## __anon29a6cc070611::SparseDownSampleColor::__anon29a6cc070c02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 890 · function

```
__anon29a6cc070611::SparseDownSampleColor::__anon29a6cc070c02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 890–944

```
889 Захват лямбды — [&]
891 Объявляет — const FLinearColor* SuperSampleBuffer = SuperSampleGrid.GetData();
892 Объявляет — FLinearColor* ResultBuffer = OutGrid.GetData();
893 Цикл — for (int32 j = Range.begin(), J = Range.end(); j < J; ++j)
895   Объявляет — int32 joffset = j * NumYSuperSamples;
896   Цикл — for (int32 i = 0; i < ResultSize.X; ++i)
899     Объявляет — FLinearColor ResultColor(0, 0, 0, 0);
900     Объявляет — float Luma = 0;
901     Объявляет — uint32 ResultCount = 0;
903     Объявляет — int32 ioffset = i * NumXSuperSamples;
906     Цикл — for (int32 jj = joffset; jj < joffset + NumYSuperSamples; ++jj)
908       Цикл — for (int32 ii = ioffset; ii < ioffset + NumXSuperSamples; ++ii)
910         Объявляет — const FLinearColor& SuperSampleColor = SuperSampleBuffer[ii + jj * SuperSampleSize.X];
911         Если (SuperSampleColor.R != std::numeric_limits<float>::lowest())
913           Обновляет ResultColor операцией += с SuperSampleColor
915           Обновляет Luma операцией += с ComputeLuma(SuperSampleColor)
916           Операция — ResultCount++
924     Если (ResultCount > 0)
926       Записывает в ResultColor значение ResultColor / float(ResultCount)
927       Записывает в Luma значение Luma / float(ResultCount)
928       Объявляет — float TmpLuma = ComputeLuma(ResultColor);
929       Если (TmpLuma > 1.e-3)
931         Объявляет — float LumaCorrection = Luma / ComputeLuma(ResultColor);
932         Обновляет ResultColor операцией *= с LumaCorrection
935     Иначе
937       Записывает в ResultColor значение DefaultColor
941     Записывает в ResultBuffer[i + j * ResultSize.X] значение ResultColor
```

<a id="sym-177893"></a>

## __anon29a6cc070611::SparseDownSampleMaterial

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 960 · function

```
void __anon29a6cc070611::SparseDownSampleMaterial(const ProxyLOD::TGridWrapper<FLinearColor> & SuperSampleGrid,ProxyLOD::FLinearColorGrid & OutGrid)
```

AST · строки 960–1012

```
962 Объявляет — const FIntPoint SuperSampleSize = SuperSampleGrid.Size();
963 Объявляет — const FIntPoint ResultSize = OutGrid.Size();
964 Объявляет — const int32 NumXSuperSamples = SuperSampleSize.X / ResultSize.X;
965 Объявляет — const int32 NumYSuperSamples = SuperSampleSize.Y / ResultSize.Y;
967 Вызывает checkSlow(SuperSampleSize.X == ResultSize.X * NumXSuperSamples)
968 Вызывает checkSlow(SuperSampleSize.Y == ResultSize.Y * NumYSuperSamples)
972 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, ResultSize.Y), [&](const ProxyLOD::FIntRange& Range) { const FLinearColor* SuperSampleBuffer = SuperSampleGrid.GetData(); FLinearColor* ResultBuffer = OutGrid.GetData(); for (int32 j = Range.begin(), J = Range.end(); j < J; ++j) { int32 joffset = j * NumYSuperSamples; for (int32 i = 0; i < ResultSize.X; ++i) { FLinearColor ResultColor(0, 0, 0, 0); uint32 ResultCount = 0; int32 ioffset = i * NumXSuperSamples; // loop over the super samples for (int32 jj = joffset; jj < joffset + NumYSuperSamples; ++jj) { for (int32 ii = ioffset; ii < ioffset + NumXSuperSamples; ++ii) { const FLinearColor& SuperSampleColor = SuperSampleBuffer[ii + jj * SuperSampleSize.X]; if (SuperSampleColor.R != std::numeric_limits<float>::lowest()) { ResultColor += SuperSampleColor; ResultCount++; } } } // Average the result if (ResultCount > 0) ResultColor = ResultColor / float(ResultCount); // write it into the buffer ResultBuffer[i + j * ResultSize.X] = ResultColor; } } })
```

<a id="sym-177894"></a>

## __anon29a6cc070611::SparseDownSampleMaterial::__anon29a6cc070d02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 974 · function

```
__anon29a6cc070611::SparseDownSampleMaterial::__anon29a6cc070d02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 974–1011

```
973 Захват лямбды — [&]
975 Объявляет — const FLinearColor* SuperSampleBuffer = SuperSampleGrid.GetData();
976 Объявляет — FLinearColor* ResultBuffer = OutGrid.GetData();
977 Цикл — for (int32 j = Range.begin(), J = Range.end(); j < J; ++j)
979   Объявляет — int32 joffset = j * NumYSuperSamples;
980   Цикл — for (int32 i = 0; i < ResultSize.X; ++i)
983     Объявляет — FLinearColor ResultColor(0, 0, 0, 0);
984     Объявляет — uint32 ResultCount = 0;
986     Объявляет — int32 ioffset = i * NumXSuperSamples;
989     Цикл — for (int32 jj = joffset; jj < joffset + NumYSuperSamples; ++jj)
991       Цикл — for (int32 ii = ioffset; ii < ioffset + NumXSuperSamples; ++ii)
993         Объявляет — const FLinearColor& SuperSampleColor = SuperSampleBuffer[ii + jj * SuperSampleSize.X];
994         Если (SuperSampleColor.R != std::numeric_limits<float>::lowest())
996           Обновляет ResultColor операцией += с SuperSampleColor
997           Операция — ResultCount++
1005     Если (ResultCount > 0)
1005       Записывает в ResultColor значение ResultColor / float(ResultCount)
1008     Записывает в ResultBuffer[i + j * ResultSize.X] значение ResultColor
```

<a id="sym-177895"></a>

## __anon29a6cc070611::UnPackQuantizedVector

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1015 · function

```
FVector3f __anon29a6cc070611::UnPackQuantizedVector(const FColor & QuantizedNormal)
```

AST · строки 1015–1021

```
1017 Объявляет — FVector3f Vector(QuantizedNormal.R / 255.f, QuantizedNormal.G / 255.f, QuantizedNormal.B / 255.f);
1019 Записывает в Vector значение 2.f * Vector - FVector3f(1., 1., 1.)
1020 Возвращает Vector
```

<a id="sym-177896"></a>

## __anon29a6cc070611::QuantizeVector

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1023 · function

```
FColor __anon29a6cc070611::QuantizeVector(const FVector3f & Vector)
```

AST · строки 1023–1028

```
1025 Объявляет — FVector3f Tmp = 0.5 * (Vector + FVector3f(1., 1., 1.));
1026 Объявляет — FLinearColor LinearColor(Tmp);
1027 Возвращает LinearColor.QuantizeRound()
```

<a id="sym-177897"></a>

## __anon29a6cc070611::SuperSampleWSNormal

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1035 · function

```
void __anon29a6cc070611::SuperSampleWSNormal(const FMeshDescriptionArrayAdapter & SrcMeshAdapter,const ProxyLOD::FSrcDataGrid & SuperSampleCorrespondenceGrid,const ProxyLOD::FRasterGrid & SuperSampleUVGrid,const TArray<FFlattenMaterial> & InputMaterials,TArray<FVector3f> & SuperSampleBuffer)
```

AST · строки 1035–1228

```
1042 Операция — typedef FVector3f FTangentSpace[3];
1046 Объявляет — const FIntPoint BufferSize = SuperSampleUVGrid.Size();
1047 Объявляет — int32 BufferCount = BufferSize.X * BufferSize.Y;
1048 Вызывает ResizeArray(SuperSampleBuffer, BufferCount)
1052 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, BufferCount), [&SuperSampleBuffer](const ProxyLOD::FIntRange& Range) { FVector3f* Data = SuperSampleBuffer.GetData(); for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) Data[i] = FVector3f(0.f, 0.f, 0.f); })
1060 Вызывает checkSlow(SuperSampleCorrespondenceGrid.Size() == SuperSampleUVGrid.Size())
1062 Объявляет — const FColor DefaultMissColor(255, 0, 0);
1063 Объявляет — const FColor EmptySrcColor(0, 0, 255);
1067 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, BufferSize.Y), [&](const ProxyLOD::FIntRange& Range) { auto ComputeSrcTangentSpace = [&SrcMeshAdapter](const int32 TriangleId, const ProxyLOD::DArray3d& BarycentricCoords, FTangentSpace& TangentSpace) { int32 MeshId, InstanceIdx, LocalFaceNumber; const FMeshDescriptionArrayAdapter::FRawPoly SrcPoly = SrcMeshAdapter.GetRawPoly(TriangleId, MeshId, InstanceIdx, LocalFaceNumber, ERawPolyValues::WedgeTangents); // Get the tangent space: We try to compute this in a way that is consistent with LocalVertexFactory.usf (CalcTangentToLocal). TangentSpace[0] = ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentX); //TangentSpace[1] = ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentY); TangentSpace[2] = ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentZ); TangentSpace[2].Normalize(); TangentSpace[0].Normalize(); // bi-tangent TangentSpace[1] = FVector3f::CrossProduct(TangentSpace[2], TangentSpace[0]); // tangent TangentSpace[0] = FVector3f::CrossProduct(TangentSpace[1], TangentSpace[2]); }; // Samples the normal map and unpacks the result auto GetNormalFromBuffer = [](const FIntPoint& Size, const TArray<FColor>& Buffer, const FIntPoint& ij)->FVector3f { FIntPoint SampleIJ = ij; // if the sample requested is outside the 2d array bounds, just shift it to the closest valid point. if (SampleIJ.X > Size.X - 1) SampleIJ.X = Size.X - 1; if (SampleIJ.Y > Size.Y - 1) SampleIJ.Y = Size.Y - 1; if (SampleIJ.X < 0) SampleIJ.X = 0; if (SampleIJ.Y < 0) SampleIJ.Y = 0; // TangentSpace Normal FColor NormalAsColor = Buffer[SampleIJ.X + SampleIJ.Y * Size.X]; // Map from uint8 0, 255 x 0,255 x 0,255 to -1,1 x -1,1 x -1,1 region FVector3f TSNormal = UnPackQuantizedVector(NormalAsColor); TSNormal.Normalize(); return TSNormal; }; // Iterate over the target texels. for (int32 j = Range.begin(); j < Range.end(); ++j) { for (int32 i = 0; i < BufferSize.X; ++i) { const float MinFloat = std::numeric_limits<float>::lowest(); FVector3f& ResultNormal = SuperSampleBuffer[i + j * BufferSize.X]; ResultNormal = FVector3f(MinFloat, 0.f, 0.f); const auto& SuperSampleTexelData = SuperSampleUVGrid(i, j); const ProxyLOD::FSrcMeshData& CorrespondenceData = SuperSampleCorrespondenceGrid(i, j); const int32 DstTriangleId = SuperSampleTexelData.TriangleId; if (DstTriangleId > -1) { const auto& DstBarycentricCoords = SuperSampleTexelData.BarycentricCoords; if (CorrespondenceData.MaterialId == -1) continue; const int32 MaterialIdx = CorrespondenceData.MaterialId; FVector2D SrcUV = CorrespondenceData.UV; const int32 SrcTriangleId = CorrespondenceData.TriangleId; const auto& SrcBarycentricCoords = CorrespondenceData.BarycentricCoords; FTangentSpace SrcTangentSpace; ComputeSrcTangentSpace(SrcTriangleId, SrcBarycentricCoords, SrcTangentSpace); // Correct for triangles with inverted chirality (inverted UV handedness ) SrcTangentSpace[1] *= CorrespondenceData.Handedness; // Why is this happening? if (SrcUV.X > 1 || SrcUV.X < 0 || SrcUV.Y > 1 || SrcUV.Y < 0) { SrcUV = FVector2D(0.f, 0.f); } const FIntPoint SrcBufferSize = InputMaterials[MaterialIdx].GetPropertySize(EFlattenMaterialProperties::Normal); const TArray<FColor>& SrcBuffer = InputMaterials[MaterialIdx].GetPropertySamples(EFlattenMaterialProperties::Normal); // By convention, a baked down src normal map will have a single element in the case that the original geoemetry had no normal map. const bool bSrcHasNormalMap = (SrcBuffer.Num() > 1); // Get world space samples of the normal - either from the normal map or directly from geometry. // Sample the normal map in world space. Use bilinear filtering. if (bSrcHasNormalMap) // testing. We should just be encoding the geometry normal now. { const FVector2D SrcTexelLocation(SrcUV.X * SrcBufferSize.X, SrcUV.Y * SrcBufferSize.Y); // 0,0 corner const FIntPoint Min(FMath::FloorToInt32(SrcTexelLocation.X), FMath::FloorToInt32(SrcTexelLocation.Y)); // offset. const FVector2D Delta(SrcTexelLocation.X - (float)Min.X, SrcTexelLocation.Y - (float)Min.Y); // corner samples. FVector3f NormalSampleArray[4]; NormalSampleArray[0] = GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 0)); NormalSampleArray[1] = GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 0)); NormalSampleArray[2] = GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 1)); NormalSampleArray[3] = GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 1)); // Interpolate the results const FVector3f TangentSpaceNormal = NormalSampleArray[0] * (1. - Delta.X) * (1. - Delta.Y) + NormalSampleArray[1] * Delta.X * (1. - Delta.Y) + NormalSampleArray[2] * (1. - Delta.X) * Delta.Y + NormalSampleArray[3] * Delta.X * Delta.Y; // Convert to worldspace ResultNormal = TangentSpaceNormal.X * SrcTangentSpace[0] + TangentSpaceNormal.Y * SrcTangentSpace[1] + TangentSpaceNormal.Z * SrcTangentSpace[2]; // If the src triangle we are sampling actually faces the opposite direction of the dst triangle, we assume the src poly was marked as double sided. // ResultNormal[2] *= CorrespondenceData.CoAligned; } else // Src doesn't have NormalMap:   Sample the geometry normal in world space.
						{
							// We aren't filtering the normal from the geometry, but the fact that we // are doing super-sampling should help average things out. ResultNormal = SrcTangentSpace[2]; } } // end if in triangle. } // end i loop } // end j loop })
```

<a id="sym-177898"></a>

## __anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070e02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1054 · function

```
__anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070e02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1054–1057

```
1053 Захват лямбды — [&SuperSampleBuffer]
1055 Объявляет — FVector3f* Data = SuperSampleBuffer.GetData();
1056 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
1056   Записывает в Data[i] значение FVector3f(0.f, 0.f, 0.f)
```

<a id="sym-177899"></a>

## __anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070f02

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1069 · function

```
__anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070f02(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1069–1227

```
1068 Захват лямбды — [&]
1071 Объявляет — auto ComputeSrcTangentSpace = [&SrcMeshAdapter](const int32 TriangleId, const ProxyLOD::DArray3d& BarycentricCoords, FTangentSpace& TangentSpace) { int32 MeshId, InstanceIdx, LocalFaceNumber; const FMeshDescriptionArrayAdapter::FRawPoly SrcPoly = SrcMeshAdapter.GetRawPoly(TriangleId, MeshId, InstanceIdx, LocalFaceNumber, ERawPolyValues::WedgeTangents); // Get the tangent space: We try to compute this in a way that is consistent with LocalVertexFactory.usf (CalcTangentToLocal). TangentSpace[0] = ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentX); //TangentSpace[1] = ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentY); TangentSpace[2] = ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentZ); TangentSpace[2].Normalize(); TangentSpace[0].Normalize(); // bi-tangent TangentSpace[1] = FVector3f::CrossProduct(TangentSpace[2], TangentSpace[0]); // tangent TangentSpace[0] = FVector3f::CrossProduct(TangentSpace[1], TangentSpace[2]); };
1096 Объявляет — auto GetNormalFromBuffer = [](const FIntPoint& Size, const TArray<FColor>& Buffer, const FIntPoint& ij)->FVector3f { FIntPoint SampleIJ = ij; // if the sample requested is outside the 2d array bounds, just shift it to the closest valid point. if (SampleIJ.X > Size.X - 1) SampleIJ.X = Size.X - 1; if (SampleIJ.Y > Size.Y - 1) SampleIJ.Y = Size.Y - 1; if (SampleIJ.X < 0) SampleIJ.X = 0; if (SampleIJ.Y < 0) SampleIJ.Y = 0; // TangentSpace Normal FColor NormalAsColor = Buffer[SampleIJ.X + SampleIJ.Y * Size.X]; // Map from uint8 0, 255 x 0,255 x 0,255 to -1,1 x -1,1 x -1,1 region FVector3f TSNormal = UnPackQuantizedVector(NormalAsColor); TSNormal.Normalize(); return TSNormal; };
1118 Цикл — for (int32 j = Range.begin(); j < Range.end(); ++j)
1121   Цикл — for (int32 i = 0; i < BufferSize.X; ++i)
1125     Объявляет — const float MinFloat = std::numeric_limits<float>::lowest();
1126     Объявляет — FVector3f& ResultNormal = SuperSampleBuffer[i + j * BufferSize.X];
1127     Записывает в ResultNormal значение FVector3f(MinFloat, 0.f, 0.f)
1130     Объявляет — const auto& SuperSampleTexelData = SuperSampleUVGrid(i, j);
1131     Объявляет — const ProxyLOD::FSrcMeshData& CorrespondenceData = SuperSampleCorrespondenceGrid(i, j);
1132     Объявляет — const int32 DstTriangleId = SuperSampleTexelData.TriangleId;
1134     Если (DstTriangleId > -1)
1136       Объявляет — const auto& DstBarycentricCoords = SuperSampleTexelData.BarycentricCoords;
1140       Если (CorrespondenceData.MaterialId == -1)
1140         Переходит к следующей итерации — continue;
1142       Объявляет — const int32 MaterialIdx = CorrespondenceData.MaterialId;
1144       Объявляет — FVector2D SrcUV = CorrespondenceData.UV;
1146       Объявляет — const int32 SrcTriangleId = CorrespondenceData.TriangleId;
1147       Объявляет — const auto& SrcBarycentricCoords = CorrespondenceData.BarycentricCoords;
1148       Объявляет — FTangentSpace SrcTangentSpace;
1149       Вызывает ComputeSrcTangentSpace(SrcTriangleId, SrcBarycentricCoords, SrcTangentSpace)
1152       Обновляет SrcTangentSpace[1] операцией *= с CorrespondenceData.Handedness
1156       Если (SrcUV.X > 1 || SrcUV.X < 0 || SrcUV.Y > 1 || SrcUV.Y < 0)
1158         Записывает в SrcUV значение FVector2D(0.f, 0.f)
1162       Объявляет — const FIntPoint SrcBufferSize = InputMaterials[MaterialIdx].GetPropertySize(EFlattenMaterialProperties::Normal);
1163       Объявляет — const TArray<FColor>& SrcBuffer = InputMaterials[MaterialIdx].GetPropertySamples(EFlattenMaterialProperties::Normal);
1168       Объявляет — const bool bSrcHasNormalMap = (SrcBuffer.Num() > 1);
1174       Если (bSrcHasNormalMap)
1177         Объявляет — const FVector2D SrcTexelLocation(SrcUV.X * SrcBufferSize.X, SrcUV.Y * SrcBufferSize.Y);
1181         Объявляет — const FIntPoint Min(FMath::FloorToInt32(SrcTexelLocation.X), FMath::FloorToInt32(SrcTexelLocation.Y));
1185         Объявляет — const FVector2D Delta(SrcTexelLocation.X - (float)Min.X, SrcTexelLocation.Y - (float)Min.Y);
1189         Объявляет — FVector3f NormalSampleArray[4];
1190         Записывает в NormalSampleArray[0] значение GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 0))
1191         Записывает в NormalSampleArray[1] значение GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 0))
1192         Записывает в NormalSampleArray[2] значение GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(0, 1))
1193         Записывает в NormalSampleArray[3] значение GetNormalFromBuffer(SrcBufferSize, SrcBuffer, Min + FIntPoint(1, 1))
1197         Объявляет — const FVector3f TangentSpaceNormal = NormalSampleArray[0] * (1. - Delta.X) * (1. - Delta.Y) + NormalSampleArray[1] * Delta.X * (1. - Delta.Y) + NormalSampleArray[2] * (1. - Delta.X) * Delta.Y + NormalSampleArray[3] * Delta.X * Delta.Y;
1207         Записывает в ResultNormal значение TangentSpaceNormal.X * SrcTangentSpace[0] + TangentSpaceNormal.Y * SrcTangentSpace[1] + TangentSpaceNormal.Z * SrcTangentSpace[2]
1214       Иначе
1219         Записывает в ResultNormal значение SrcTangentSpace[2]
```

<a id="sym-177900"></a>

## __anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070f02::__anon29a6cc071002

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1072 · function

```
__anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070f02::__anon29a6cc071002(const int32 TriangleId, const ProxyLOD::DArray3d& BarycentricCoords, FTangentSpace& TangentSpace)
```

Лямбда AST · строки 1072–1091

```
1071 Захват лямбды — [&SrcMeshAdapter]
1073 Объявляет — int32 MeshId, InstanceIdx, LocalFaceNumber;
1074 Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly SrcPoly = SrcMeshAdapter.GetRawPoly(TriangleId, MeshId, InstanceIdx, LocalFaceNumber, ERawPolyValues::WedgeTangents);
1078 Записывает в TangentSpace[0] значение ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentX)
1080 Записывает в TangentSpace[2] значение ProxyLOD::InterpolateVertexData(BarycentricCoords, SrcPoly.WedgeTangentZ)
1082 Вызывает TangentSpace[2].Normalize()
1083 Вызывает TangentSpace[0].Normalize()
1086 Записывает в TangentSpace[1] значение FVector3f::CrossProduct(TangentSpace[2], TangentSpace[0])
1089 Записывает в TangentSpace[0] значение FVector3f::CrossProduct(TangentSpace[1], TangentSpace[2])
```

<a id="sym-177901"></a>

## __anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070f02::__anon29a6cc071102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1097 · function

```
FVector3f __anon29a6cc070611::SuperSampleWSNormal::__anon29a6cc070f02::__anon29a6cc071102(const FIntPoint& Size, const TArray<FColor>& Buffer, const FIntPoint& ij)
```

Лямбда AST · строки 1097–1114

```
1096 Захват лямбды — []
1098 Объявляет — FIntPoint SampleIJ = ij;
1100 Если (SampleIJ.X > Size.X - 1)
1100   Записывает в SampleIJ.X значение Size.X - 1
1101 Если (SampleIJ.Y > Size.Y - 1)
1101   Записывает в SampleIJ.Y значение Size.Y - 1
1102 Если (SampleIJ.X < 0)
1102   Записывает в SampleIJ.X значение 0
1103 Если (SampleIJ.Y < 0)
1103   Записывает в SampleIJ.Y значение 0
1106 Объявляет — FColor NormalAsColor = Buffer[SampleIJ.X + SampleIJ.Y * Size.X];
1109 Объявляет — FVector3f TSNormal = UnPackQuantizedVector(NormalAsColor);
1111 Вызывает TSNormal.Normalize()
1112 Возвращает TSNormal
```

<a id="sym-177902"></a>

## __anon29a6cc070611::SparseDownSampleNormal

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1253 · function

```
void __anon29a6cc070611::SparseDownSampleNormal(const ProxyLOD::TGridWrapper<FVector3f> & SuperSampledNormalGrid,const ProxyLOD::FRasterGrid & DstUVGrid,const FMeshDescription & MeshDescription,ProxyLOD::FLinearColorGrid & OutDstBufferGrid)
```

AST · строки 1253–1445

```
1257 Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
1259 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
1260 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
1261 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
1262 Объявляет — TVertexInstanceAttributesConstRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
1264 Объявляет — const FIntPoint SuperSampleSize = SuperSampledNormalGrid.Size();
1265 Объявляет — const FIntPoint DstBufferSize = OutDstBufferGrid.Size();
1266 Объявляет — const FIntPoint UVSize = DstUVGrid.Size();
1268 Объявляет — const int32 NumXSuperSamples = SuperSampleSize.X / UVSize.X;
1269 Объявляет — const int32 NumYSuperSamples = SuperSampleSize.Y / UVSize.Y;
1272 Вызывает checkSlow(SuperSampleSize.X == UVSize.X * NumXSuperSamples)
1273 Вызывает checkSlow(SuperSampleSize.Y == UVSize.Y * NumYSuperSamples)
1278 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, DstBufferSize.Y), [&](const ProxyLOD::FIntRange& Range) { // Store the tangent space in a 3x3 matrix. typedef openvdb::Mat3R FTangentSpace; auto ComputeDstTangentSpace = [&MeshDescription, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceNormals](const int32 TriangleId, const ProxyLOD::DArray3d& BarycentricCoords, FTangentSpace& TangentSpace) { const FVertexInstanceID VertexInstanceIDs[3] = { FVertexInstanceID(3 * TriangleId), FVertexInstanceID(3 * TriangleId + 1), FVertexInstanceID(3 * TriangleId + 2) }; // Compute the local tangent space FVector3f InterpolatedTangent; FVector3f TangentSamples[3]; TangentSamples[0] = VertexInstanceTangents[VertexInstanceIDs[0]]; TangentSamples[1] = VertexInstanceTangents[VertexInstanceIDs[1]]; TangentSamples[2] = VertexInstanceTangents[VertexInstanceIDs[2]]; InterpolatedTangent = ProxyLOD::InterpolateVertexData(BarycentricCoords, TangentSamples); FVector3f InterpolatedBiTangent; // The bi-tangent is reconstructed from the tangent and normal //{ FVector3f BiTangentSamples[3]; BiTangentSamples[0] = FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[0]], VertexInstanceTangents[VertexInstanceIDs[0]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[0]]; BiTangentSamples[1] = FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[1]], VertexInstanceTangents[VertexInstanceIDs[1]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[1]]; BiTangentSamples[2] = FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[2]], VertexInstanceTangents[VertexInstanceIDs[2]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[2]]; InterpolatedBiTangent = ProxyLOD::InterpolateVertexData(BarycentricCoords, BiTangentSamples); //} FVector3f InterpolatedNormal; //{ FVector3f NormalSamples[3]; NormalSamples[0] = VertexInstanceNormals[VertexInstanceIDs[0]]; NormalSamples[1] = VertexInstanceNormals[VertexInstanceIDs[1]]; NormalSamples[2] = VertexInstanceNormals[VertexInstanceIDs[2]]; InterpolatedNormal = ProxyLOD::InterpolateVertexData(BarycentricCoords, NormalSamples); //} // Testing handedness. Is the tangent x bitangent pointing (roughly) in the direction of the normal? float Chirality[3]; for (int32 i = 0; i < 3; ++i) { // StaticMeshVertexBuffer.h computes it this way...(see SetTangents) FMatrix Basis( FPlane((FVector)TangentSamples[i], 0), FPlane((FVector)BiTangentSamples[i], 0), FPlane((FVector)NormalSamples[i], 0), FPlane(0, 0, 0, 1) ); Chirality[i] = (Basis.Determinant() < 0) ? -1.f : 1.f; } // NB: I don't know why this minus sign makes things work.. it shouldn't.. float Handedness = FMath::Clamp(ProxyLOD::InterpolateVertexData(BarycentricCoords, Chirality), -1.f, 1.f); Handedness = (Handedness > 0) ? 1.f : -1.f; InterpolatedBiTangent = Handedness * FVector3f::CrossProduct(InterpolatedNormal, InterpolatedTangent); InterpolatedTangent = Handedness * FVector3f::CrossProduct(InterpolatedBiTangent, InterpolatedNormal); // Put the result in the column of a 3x3 matrix TangentSpace.setColumns(openvdb::Vec3f(InterpolatedTangent.X, InterpolatedTangent.Y, InterpolatedTangent.Z), openvdb::Vec3f(InterpolatedBiTangent.X, InterpolatedBiTangent.Y, InterpolatedBiTangent.Z), openvdb::Vec3f(InterpolatedNormal.X, InterpolatedNormal.Y, InterpolatedNormal.Z)); }; // Dotproduct between Vec3f and FVector3f auto LocalDot = [](const openvdb::Vec3f& VecA, const FVector3f& VecB)->float { return VecA[0] * VecB[0] + VecA[1] * VecB[1] + VecA[2] * VecB[2]; }; // Loop over the texels FLinearColor* DstBuffer = OutDstBufferGrid.GetData(); const FVector3f* SuperSampledNormals = SuperSampledNormalGrid.GetData(); for (int32 j = Range.begin(), J = Range.end(); j < J; ++j) { int32 joffset = j * NumYSuperSamples; for (int32 i = 0; i < DstBufferSize.X; ++i) { FLinearColor& ResultColor = DstBuffer[i + j * DstBufferSize.X]; ResultColor = FLinearColor(0, 0, 0, 0); // The actual requested texture size might be smaller than the buffer we are filling. if (i > UVSize.X - 1 || j > UVSize.Y - 1) continue; // Encode this normal in terms of the local tangent space. const auto& DstTexel = DstUVGrid(i, j); if (DstTexel.TriangleId < 0) continue; FTangentSpace XForm; ComputeDstTangentSpace(DstTexel.TriangleId, DstTexel.BarycentricCoords, XForm); FVector3f ResultVector(0, 0, 0); uint32 ResultCount = 0; int32 ioffset = i * NumXSuperSamples; const openvdb::Vec3f WorldNormal = XForm.col(2); // loop over the super samples for (int32 jj = joffset; jj < joffset + NumYSuperSamples; ++jj) { for (int32 ii = ioffset; ii < ioffset + NumXSuperSamples; ++ii) { const FVector3f& SuperSampleColor = SuperSampledNormals[ii + jj * SuperSampleSize.X]; if (SuperSampleColor.X != std::numeric_limits<float>::lowest()) { const float DotWithWorldNormal = LocalDot(WorldNormal, SuperSampleColor); ResultVector += SuperSampleColor / (DotWithWorldNormal * DotWithWorldNormal + 0.1); ResultCount++; } } } // Average the result if (ResultCount > 0) { ResultVector = ResultVector / float(ResultCount); } // Invert the tangent space if (FMath::Abs(XForm.det()) > 0.001) { XForm = XForm.inverse(); } else { XForm = XForm.transpose(); } // project the result onto the tangent space vectors. // note: the matrix formulation doesn't assume that the local tangent space is orthonormal. openvdb::Vec3f Tmp(ResultVector.X, ResultVector.Y, ResultVector.Z); Tmp = XForm * Tmp; // if outside of the compression range, then normalize if (Tmp[0] < -1.f || Tmp[0] > 1.f || Tmp[1] < -1.f || Tmp[1] > 1.f || Tmp[2] < -1.f || Tmp[2] > 1.f) { Tmp.normalize(); } // shift to the 0, range. Tmp = 0.5f * (Tmp + openvdb::Vec3f(1, 1, 1)); // write it into the buffer ResultColor = FLinearColor(Tmp[0], Tmp[1], Tmp[2]); } } })
```

<a id="sym-177903"></a>

## __anon29a6cc070611::SparseDownSampleNormal::__anon29a6cc071202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1280 · function

```
__anon29a6cc070611::SparseDownSampleNormal::__anon29a6cc071202(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1280–1443

```
1279 Захват лямбды — [&]
1283 Операция — typedef openvdb::Mat3R FTangentSpace;
1286 Объявляет — auto ComputeDstTangentSpace = [&MeshDescription, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceNormals](const int32 TriangleId, const ProxyLOD::DArray3d& BarycentricCoords, FTangentSpace& TangentSpace) { const FVertexInstanceID VertexInstanceIDs[3] = { FVertexInstanceID(3 * TriangleId), FVertexInstanceID(3 * TriangleId + 1), FVertexInstanceID(3 * TriangleId + 2) }; // Compute the local tangent space FVector3f InterpolatedTangent; FVector3f TangentSamples[3]; TangentSamples[0] = VertexInstanceTangents[VertexInstanceIDs[0]]; TangentSamples[1] = VertexInstanceTangents[VertexInstanceIDs[1]]; TangentSamples[2] = VertexInstanceTangents[VertexInstanceIDs[2]]; InterpolatedTangent = ProxyLOD::InterpolateVertexData(BarycentricCoords, TangentSamples); FVector3f InterpolatedBiTangent; // The bi-tangent is reconstructed from the tangent and normal //{ FVector3f BiTangentSamples[3]; BiTangentSamples[0] = FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[0]], VertexInstanceTangents[VertexInstanceIDs[0]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[0]]; BiTangentSamples[1] = FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[1]], VertexInstanceTangents[VertexInstanceIDs[1]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[1]]; BiTangentSamples[2] = FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[2]], VertexInstanceTangents[VertexInstanceIDs[2]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[2]]; InterpolatedBiTangent = ProxyLOD::InterpolateVertexData(BarycentricCoords, BiTangentSamples); //} FVector3f InterpolatedNormal; //{ FVector3f NormalSamples[3]; NormalSamples[0] = VertexInstanceNormals[VertexInstanceIDs[0]]; NormalSamples[1] = VertexInstanceNormals[VertexInstanceIDs[1]]; NormalSamples[2] = VertexInstanceNormals[VertexInstanceIDs[2]]; InterpolatedNormal = ProxyLOD::InterpolateVertexData(BarycentricCoords, NormalSamples); //} // Testing handedness. Is the tangent x bitangent pointing (roughly) in the direction of the normal? float Chirality[3]; for (int32 i = 0; i < 3; ++i) { // StaticMeshVertexBuffer.h computes it this way...(see SetTangents) FMatrix Basis( FPlane((FVector)TangentSamples[i], 0), FPlane((FVector)BiTangentSamples[i], 0), FPlane((FVector)NormalSamples[i], 0), FPlane(0, 0, 0, 1) ); Chirality[i] = (Basis.Determinant() < 0) ? -1.f : 1.f; } // NB: I don't know why this minus sign makes things work.. it shouldn't.. float Handedness = FMath::Clamp(ProxyLOD::InterpolateVertexData(BarycentricCoords, Chirality), -1.f, 1.f); Handedness = (Handedness > 0) ? 1.f : -1.f; InterpolatedBiTangent = Handedness * FVector3f::CrossProduct(InterpolatedNormal, InterpolatedTangent); InterpolatedTangent = Handedness * FVector3f::CrossProduct(InterpolatedBiTangent, InterpolatedNormal); // Put the result in the column of a 3x3 matrix TangentSpace.setColumns(openvdb::Vec3f(InterpolatedTangent.X, InterpolatedTangent.Y, InterpolatedTangent.Z), openvdb::Vec3f(InterpolatedBiTangent.X, InterpolatedBiTangent.Y, InterpolatedBiTangent.Z), openvdb::Vec3f(InterpolatedNormal.X, InterpolatedNormal.Y, InterpolatedNormal.Z)); };
1352 Объявляет — auto LocalDot = [](const openvdb::Vec3f& VecA, const FVector3f& VecB)->float { return VecA[0] * VecB[0] + VecA[1] * VecB[1] + VecA[2] * VecB[2]; };
1358 Объявляет — FLinearColor* DstBuffer = OutDstBufferGrid.GetData();
1359 Объявляет — const FVector3f* SuperSampledNormals = SuperSampledNormalGrid.GetData();
1361 Цикл — for (int32 j = Range.begin(), J = Range.end(); j < J; ++j)
1363   Объявляет — int32 joffset = j * NumYSuperSamples;
1364   Цикл — for (int32 i = 0; i < DstBufferSize.X; ++i)
1367     Объявляет — FLinearColor& ResultColor = DstBuffer[i + j * DstBufferSize.X];
1368     Записывает в ResultColor значение FLinearColor(0, 0, 0, 0)
1372     Если (i > UVSize.X - 1 || j > UVSize.Y - 1)
1372       Переходит к следующей итерации — continue;
1375     Объявляет — const auto& DstTexel = DstUVGrid(i, j);
1377     Если (DstTexel.TriangleId < 0)
1377       Переходит к следующей итерации — continue;
1379     Объявляет — FTangentSpace XForm;
1380     Вызывает ComputeDstTangentSpace(DstTexel.TriangleId, DstTexel.BarycentricCoords, XForm)
1382     Объявляет — FVector3f ResultVector(0, 0, 0);
1383     Объявляет — uint32 ResultCount = 0;
1385     Объявляет — int32 ioffset = i * NumXSuperSamples;
1387     Объявляет — const openvdb::Vec3f WorldNormal = XForm.col(2);
1390     Цикл — for (int32 jj = joffset; jj < joffset + NumYSuperSamples; ++jj)
1392       Цикл — for (int32 ii = ioffset; ii < ioffset + NumXSuperSamples; ++ii)
1394         Объявляет — const FVector3f& SuperSampleColor = SuperSampledNormals[ii + jj * SuperSampleSize.X];
1395         Если (SuperSampleColor.X != std::numeric_limits<float>::lowest())
1397           Объявляет — const float DotWithWorldNormal = LocalDot(WorldNormal, SuperSampleColor);
1398           Обновляет ResultVector операцией += с SuperSampleColor / (DotWithWorldNormal * DotWithWorldNormal + 0.1)
1399           Операция — ResultCount++
1405     Если (ResultCount > 0)
1407       Записывает в ResultVector значение ResultVector / float(ResultCount)
1412     Если (FMath::Abs(XForm.det()) > 0.001)
1414       Записывает в XForm значение XForm.inverse()
1416     Иначе
1418       Записывает в XForm значение XForm.transpose()
1425     Объявляет — openvdb::Vec3f Tmp(ResultVector.X, ResultVector.Y, ResultVector.Z);
1427     Записывает в Tmp значение XForm * Tmp
1430     Если (Tmp[0] < -1.f || Tmp[0] > 1.f || Tmp[1] < -1.f || Tmp[1] > 1.f || Tmp[2] < -1.f || Tmp[2] > 1.f)
1432       Вызывает Tmp.normalize()
1436     Записывает в Tmp значение 0.5f * (Tmp + openvdb::Vec3f(1, 1, 1))
1439     Записывает в ResultColor значение FLinearColor(Tmp[0], Tmp[1], Tmp[2])
```

<a id="sym-177904"></a>

## __anon29a6cc070611::SparseDownSampleNormal::__anon29a6cc071202::__anon29a6cc071302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1287 · function

```
__anon29a6cc070611::SparseDownSampleNormal::__anon29a6cc071202::__anon29a6cc071302(const int32 TriangleId, const ProxyLOD::DArray3d& BarycentricCoords, FTangentSpace& TangentSpace)
```

Лямбда AST · строки 1287–1348

```
1286 Захват лямбды — [&MeshDescription, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceNormals]
1288 Объявляет — const FVertexInstanceID VertexInstanceIDs[3] = { FVertexInstanceID(3 * TriangleId), FVertexInstanceID(3 * TriangleId + 1), FVertexInstanceID(3 * TriangleId + 2) };
1294 Объявляет — FVector3f InterpolatedTangent;
1295 Объявляет — FVector3f TangentSamples[3];
1296 Записывает в TangentSamples[0] значение VertexInstanceTangents[VertexInstanceIDs[0]]
1297 Записывает в TangentSamples[1] значение VertexInstanceTangents[VertexInstanceIDs[1]]
1298 Записывает в TangentSamples[2] значение VertexInstanceTangents[VertexInstanceIDs[2]]
1299 Записывает в InterpolatedTangent значение ProxyLOD::InterpolateVertexData(BarycentricCoords, TangentSamples)
1301 Объявляет — FVector3f InterpolatedBiTangent;
1304 Объявляет — FVector3f BiTangentSamples[3];
1305 Записывает в BiTangentSamples[0] значение FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[0]], VertexInstanceTangents[VertexInstanceIDs[0]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[0]]
1306 Записывает в BiTangentSamples[1] значение FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[1]], VertexInstanceTangents[VertexInstanceIDs[1]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[1]]
1307 Записывает в BiTangentSamples[2] значение FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceIDs[2]], VertexInstanceTangents[VertexInstanceIDs[2]]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceIDs[2]]
1308 Записывает в InterpolatedBiTangent значение ProxyLOD::InterpolateVertexData(BarycentricCoords, BiTangentSamples)
1311 Объявляет — FVector3f InterpolatedNormal;
1313 Объявляет — FVector3f NormalSamples[3];
1314 Записывает в NormalSamples[0] значение VertexInstanceNormals[VertexInstanceIDs[0]]
1315 Записывает в NormalSamples[1] значение VertexInstanceNormals[VertexInstanceIDs[1]]
1316 Записывает в NormalSamples[2] значение VertexInstanceNormals[VertexInstanceIDs[2]]
1317 Записывает в InterpolatedNormal значение ProxyLOD::InterpolateVertexData(BarycentricCoords, NormalSamples)
1321 Объявляет — float Chirality[3];
1322 Цикл — for (int32 i = 0; i < 3; ++i)
1325   Объявляет — FMatrix Basis( FPlane((FVector)TangentSamples[i], 0), FPlane((FVector)BiTangentSamples[i], 0), FPlane((FVector)NormalSamples[i], 0), FPlane(0, 0, 0, 1) );
1331   Записывает в Chirality[i] значение (Basis.Determinant() < 0) ? -1.f : 1.f
1334 Объявляет — float Handedness = FMath::Clamp(ProxyLOD::InterpolateVertexData(BarycentricCoords, Chirality), -1.f, 1.f);
1335 Записывает в Handedness значение (Handedness > 0) ? 1.f : -1.f
1338 Записывает в InterpolatedBiTangent значение Handedness * FVector3f::CrossProduct(InterpolatedNormal, InterpolatedTangent)
1339 Записывает в InterpolatedTangent значение Handedness * FVector3f::CrossProduct(InterpolatedBiTangent, InterpolatedNormal)
1344 Вызывает TangentSpace.setColumns(openvdb::Vec3f(InterpolatedTangent.X, InterpolatedTangent.Y, InterpolatedTangent.Z), openvdb::Vec3f(InterpolatedBiTangent.X, InterpolatedBiTangent.Y, InterpolatedBiTangent.Z), openvdb::Vec3f(InterpolatedNormal.X, InterpolatedNormal.Y, InterpolatedNormal.Z))
```

<a id="sym-177905"></a>

## __anon29a6cc070611::SparseDownSampleNormal::__anon29a6cc071202::__anon29a6cc071402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1353 · function

```
float __anon29a6cc070611::SparseDownSampleNormal::__anon29a6cc071202::__anon29a6cc071402(const openvdb::Vec3f& VecA, const FVector3f& VecB)
```

Лямбда AST · строки 1353–1355

```
1352 Захват лямбды — []
1354 Возвращает VecA[0] * VecB[0] + VecA[1] * VecB[1] + VecA[2] * VecB[2]
```

<a id="sym-177906"></a>

## __anon29a6cc070611::NormalizeLinearColorVectorGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1454 · function

```
void __anon29a6cc070611::NormalizeLinearColorVectorGrid(ProxyLOD::FLinearColorGrid & VectorGrid)
```

AST · строки 1454–1481

```
1456 Объявляет — const FIntPoint GridSize = VectorGrid.Size();
1457 Объявляет — FLinearColor* ColorData = VectorGrid.GetData();
1460 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, GridSize.X * GridSize.Y), [ColorData](const ProxyLOD::FIntRange& Range) { for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { FLinearColor& ColorValue = ColorData[i]; // convert back to vector form openvdb::Vec3f NormVec(ColorValue.R, ColorValue.G, ColorValue.B); NormVec = 2.f * NormVec - openvdb::Vec3f(1.f, 1.f, 1.f); // normalize NormVec.normalize(); // back to linear color form NormVec = 0.5f * (NormVec + openvdb::Vec3f(1.f, 1.f, 1.f)); ColorValue.R = NormVec[0]; ColorValue.G = NormVec[1]; ColorValue.B = NormVec[2]; } })
```

<a id="sym-177907"></a>

## __anon29a6cc070611::NormalizeLinearColorVectorGrid::__anon29a6cc071502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1462 · function

```
__anon29a6cc070611::NormalizeLinearColorVectorGrid::__anon29a6cc071502(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1462–1480

```
1461 Захват лямбды — [ColorData]
1464 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
1466   Объявляет — FLinearColor& ColorValue = ColorData[i];
1468   Объявляет — openvdb::Vec3f NormVec(ColorValue.R, ColorValue.G, ColorValue.B);
1469   Записывает в NormVec значение 2.f * NormVec - openvdb::Vec3f(1.f, 1.f, 1.f)
1471   Вызывает NormVec.normalize()
1473   Записывает в NormVec значение 0.5f * (NormVec + openvdb::Vec3f(1.f, 1.f, 1.f))
1475   Записывает в ColorValue.R значение NormVec[0]
1476   Записывает в ColorValue.G значение NormVec[1]
1477   Записывает в ColorValue.B значение NormVec[2]
```

<a id="sym-177908"></a>

## __anon29a6cc070611::ConstrucTopologyStencilGrid

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1488 · function

```
void __anon29a6cc070611::ConstrucTopologyStencilGrid(const ProxyLOD::FRasterGrid & SuperSampledDstUVGrid,ProxyLOD::TGrid<int32> & TopologyGrid)
```

AST · строки 1488–1522

```
1490 Объявляет — const FIntPoint TargetSize = TopologyGrid.Size();
1491 Объявляет — const FIntPoint SrcSize = SuperSampledDstUVGrid.Size();
1494 Объявляет — const int32 SampleCount = SrcSize.X / TargetSize.X;
1496 Вызывает checkSlow(SampleCount == SrcSize.Y / TargetSize.Y)
1498 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, TargetSize.Y), [TargetSize, &TopologyGrid, &SuperSampledDstUVGrid, SampleCount](const ProxyLOD::FIntRange& Range) { for (int32 j = Range.begin(); j < Range.end(); ++j) { for (int32 i = 0; i < TargetSize.X; ++i) { // will a triangle contribute to this super sampled texel? int32 ResultCounter = 0; for (int32 ii = i * SampleCount; ii < (i + 1) * SampleCount; ++ii) { for (int32 jj = j * SampleCount; jj < (j + 1) * SampleCount; ++jj) { const auto& TexelData = SuperSampledDstUVGrid(ii, jj); if (TexelData.TriangleId > -1) ResultCounter = 1; } } TopologyGrid(i, j) = ResultCounter; } } })
```

<a id="sym-177909"></a>

## __anon29a6cc070611::ConstrucTopologyStencilGrid::__anon29a6cc071602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1500 · function

```
__anon29a6cc070611::ConstrucTopologyStencilGrid::__anon29a6cc071602(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1500–1521

```
1499 Захват лямбды — [TargetSize, &TopologyGrid, &SuperSampledDstUVGrid, SampleCount]
1502 Цикл — for (int32 j = Range.begin(); j < Range.end(); ++j)
1504   Цикл — for (int32 i = 0; i < TargetSize.X; ++i)
1507     Объявляет — int32 ResultCounter = 0;
1509     Цикл — for (int32 ii = i * SampleCount; ii < (i + 1) * SampleCount; ++ii)
1511       Цикл — for (int32 jj = j * SampleCount; jj < (j + 1) * SampleCount; ++jj)
1513         Объявляет — const auto& TexelData = SuperSampledDstUVGrid(ii, jj);
1515         Если (TexelData.TriangleId > -1)
1515           Записывает в ResultCounter значение 1
1518     Записывает в TopologyGrid(i, j) значение ResultCounter
```

<a id="sym-177910"></a>

## __anon29a6cc070611::TMapFlattenMaterial

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1526 · function

```
void __anon29a6cc070611::TMapFlattenMaterial(const FMeshDescription & DstRawMesh,const FMeshDescriptionArrayAdapter & SrcMeshAdapter,const ProxyLOD::FSrcDataGrid & SuperSampledCorrespondenceGrid,const ProxyLOD::FRasterGrid & SuperSampledDstUVGrid,const ProxyLOD::FRasterGrid & DstUVGrid,const TArray<FFlattenMaterial> & InputMaterials,FFlattenMaterial & OutMaterial,const FColor DefaultColor=FColor::Black)
```

AST · строки 1526–1681

```
1531 Объявляет — const FIntPoint OutSize = OutMaterial.GetPropertySize(PropertyType);
1536 Объявляет — const FIntPoint TransferBufferSize = DstUVGrid.Size();
1540 Если (TransferBufferSize == FIntPoint::ZeroValue || OutSize == FIntPoint::ZeroValue)
1542   Завершает вызов без значения
1545 Объявляет — const int32 SampleCount = SuperSampledDstUVGrid.Size().X / DstUVGrid.Size().X;
1547 Вызывает checkSlow(SampleCount == SuperSampledDstUVGrid.Size().Y / DstUVGrid.Size().Y)
1548 Вызывает checkSlow(SuperSampledCorrespondenceGrid.Size() == SuperSampledDstUVGrid.Size())
1556 Объявляет — ProxyLOD::FLinearColorGrid::Ptr LinearColorGrid = ProxyLOD::FLinearColorGrid::Create(TransferBufferSize.X, TransferBufferSize.Y);
1558 Если (PropertyType == EFlattenMaterialProperties::Normal)
1561   Объявляет — TArray<FVector3f> SuperSampleBuffer;
1562   Вызывает SuperSampleWSNormal(SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, InputMaterials, SuperSampleBuffer)
1565   Объявляет — ProxyLOD::TGridWrapper<FVector3f> SuperSampleGrid(SuperSampleBuffer, SuperSampledDstUVGrid.Size());
1566   Вызывает SparseDownSampleNormal(SuperSampleGrid, DstUVGrid, DstRawMesh, *LinearColorGrid)
1568 Иначе
1568   Если (PropertyType == EFlattenMaterialProperties::Diffuse)
1572     Объявляет — const FLinearColor UnresolvedColor(DefaultColor);
1574     Объявляет — TArray<FLinearColor> SuperSampledMaterial;
1575     Вызывает TransferMaterial<PropertyType>(SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, InputMaterials, SuperSampledMaterial, UnresolvedColor)
1578     Объявляет — ProxyLOD::TGridWrapper<FLinearColor> SuperSampleGrid(SuperSampledMaterial, SuperSampledDstUVGrid.Size());
1579     Вызывает SparseDownSampleColor(SuperSampleGrid, *LinearColorGrid)
1581   Иначе
1584     Объявляет — TArray<FLinearColor> SuperSampledMaterial;
1585     Вызывает TransferMaterial<PropertyType>(SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, InputMaterials, SuperSampledMaterial)
1588     Объявляет — ProxyLOD::TGridWrapper<FLinearColor> SuperSampleGrid(SuperSampledMaterial, SuperSampledDstUVGrid.Size());
1589     Вызывает SparseDownSampleMaterial(SuperSampleGrid, *LinearColorGrid)
1596 Объявляет — ProxyLOD::TGrid<int32> TopologyGrid(TransferBufferSize.X, TransferBufferSize.Y);
1597 Вызывает ConstrucTopologyStencilGrid(SuperSampledDstUVGrid, TopologyGrid)
1602 Объявляет — bool bDilationRequired = true;
1603 Цикл с условием — while (bDilationRequired)
1607   Записывает в bDilationRequired значение DilateGrid(*LinearColorGrid, TopologyGrid)
1612 Объявляет — ProxyLOD::FLinearColorGrid::Ptr SmallLinearColorGrid;
1616 Если (OutSize == LinearColorGrid->Size())
1618   Записывает в SmallLinearColorGrid значение LinearColorGrid
1621 Иначе
1623   Записывает в SmallLinearColorGrid значение ProxyLOD::FLinearColorGrid::Create(OutSize.X, OutSize.Y)
1628   Вызывает DownSample2dGrid(*LinearColorGrid, *SmallLinearColorGrid)
1630   Если (PropertyType == EFlattenMaterialProperties::Normal)
1635     Вызывает NormalizeLinearColorVectorGrid(*SmallLinearColorGrid)
1642 Объявляет — TArray<FColor>& OutBuffer = OutMaterial.GetPropertySamples(PropertyType);
1643 Вызывает ResizeArray(OutBuffer, OutSize.X * OutSize.Y)
1648 Если (PropertyType == EFlattenMaterialProperties::Normal)
1650   Объявляет — const FLinearColor* ColorData = SmallLinearColorGrid->GetData();
1652   Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, OutSize.X * OutSize.Y), [ColorData, &OutBuffer](const ProxyLOD::FIntRange& Range) { FColor* OutColorData = OutBuffer.GetData(); for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { OutColorData[i] = ColorData[i].QuantizeRound(); } })
1664 Иначе
1666   Объявляет — const FLinearColor* ColorData = SmallLinearColorGrid->GetData();
1667   Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, OutSize.X * OutSize.Y), [ColorData, &OutBuffer](const ProxyLOD::FIntRange& Range) { FColor* OutColorData = OutBuffer.GetData(); for (int32 i = Range.begin(), I = Range.end(); i < I; ++i) { OutColorData[i] = ColorData[i].ToFColor(true); } })
```

<a id="sym-177911"></a>

## __anon29a6cc070611::TMapFlattenMaterial::__anon29a6cc071702

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1654 · function

```
__anon29a6cc070611::TMapFlattenMaterial::__anon29a6cc071702(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1654–1662

```
1653 Захват лямбды — [ColorData, &OutBuffer]
1655 Объявляет — FColor* OutColorData = OutBuffer.GetData();
1657 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
1659   Записывает в OutColorData[i] значение ColorData[i].QuantizeRound()
```

<a id="sym-177912"></a>

## __anon29a6cc070611::TMapFlattenMaterial::__anon29a6cc071802

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1669 · function

```
__anon29a6cc070611::TMapFlattenMaterial::__anon29a6cc071802(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 1669–1677

```
1668 Захват лямбды — [ColorData, &OutBuffer]
1670 Объявляет — FColor* OutColorData = OutBuffer.GetData();
1672 Цикл — for (int32 i = Range.begin(), I = Range.end(); i < I; ++i)
1674   Записывает в OutColorData[i] значение ColorData[i].ToFColor(true)
```

<a id="sym-177913"></a>

## __anon29a6cc070611::MapFlattenMaterial

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1685 · function

```
void __anon29a6cc070611::MapFlattenMaterial(const EFlattenMaterialProperties PropertyType,const FMeshDescription & DstRawMesh,const FMeshDescriptionArrayAdapter & SrcMeshAdapter,const ProxyLOD::FSrcDataGrid & SuperSampledCorrespondenceGrid,const ProxyLOD::FRasterGrid & SuperSampledDstUVGrid,const ProxyLOD::FRasterGrid & DstUVGrid,const TArray<FFlattenMaterial> & InputMaterials,const FColor UnresolvedSrcColor,FFlattenMaterial & OutMaterial)
```

AST · строки 1685–1725

```
1695 Выбор ветви — switch (PropertyType)
1697   Ветка EFlattenMaterialProperties::Diffuse
1698     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Diffuse>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial, UnresolvedSrcColor)
1699     Выходит из ближайшего цикла или switch — break;
1700   Ветка EFlattenMaterialProperties::Specular
1701     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Specular>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1702     Выходит из ближайшего цикла или switch — break;
1703   Ветка EFlattenMaterialProperties::Metallic
1704     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Metallic>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1705     Выходит из ближайшего цикла или switch — break;
1706   Ветка EFlattenMaterialProperties::Roughness
1707     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Roughness>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1708     Выходит из ближайшего цикла или switch — break;
1709   Ветка EFlattenMaterialProperties::Normal
1710     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Normal>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1711     Выходит из ближайшего цикла или switch — break;
1712   Ветка EFlattenMaterialProperties::Emissive
1713     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Emissive>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1714     Выходит из ближайшего цикла или switch — break;
1715   Ветка EFlattenMaterialProperties::Opacity
1716     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::Opacity>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1717     Выходит из ближайшего цикла или switch — break;
1718   Ветка EFlattenMaterialProperties::OpacityMask
1719     Вызывает TMapFlattenMaterial<EFlattenMaterialProperties::OpacityMask>(DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, OutMaterial)
1720     Выходит из ближайшего цикла или switch — break;
1721   Ветка default
1722     Завершает вызов без значения
1724 Операция — ;
```

<a id="sym-177914"></a>

## ProxyLOD::MapFlattenMaterials

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1728 · function

```
void ProxyLOD::MapFlattenMaterials(const FMeshDescription & DstRawMesh,const FMeshDescriptionArrayAdapter & SrcMeshAdapter,const ProxyLOD::FSrcDataGrid & SuperSampledCorrespondenceGrid,const ProxyLOD::FRasterGrid & SuperSampledDstUVGrid,const ProxyLOD::FRasterGrid & DstUVGrid,const TArray<FFlattenMaterial> & InputMaterials,const FColor UnresolvedSrcColor,FFlattenMaterial & OutMaterial)
```

AST · строки 1728–1760

```
1737 Объявляет — ProxyLOD::FTaskGroup TaskGroup;
1738 Цикл — for (int32 i = 0; i < (int32)EFlattenMaterialProperties::NumFlattenMaterialProperties; ++i)
1740   Объявляет — EFlattenMaterialProperties MaterialProperty = (EFlattenMaterialProperties)i;
1744   Объявляет — auto MapTask = [MaterialProperty, &DstRawMesh, &SrcMeshAdapter, &SuperSampledCorrespondenceGrid, &SuperSampledDstUVGrid, &DstUVGrid, &InputMaterials, UnresolvedSrcColor, &OutMaterial] () { // This is also threaded internally. MapFlattenMaterial(MaterialProperty, DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, UnresolvedSrcColor, OutMaterial); };
1754   Вызывает TaskGroup.Run(MapTask)
1759 Вызывает TaskGroup.Wait()
```

<a id="sym-177915"></a>

## ProxyLOD::MapFlattenMaterials::__anon29a6cc071902

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1746 · function

```
ProxyLOD::MapFlattenMaterials::__anon29a6cc071902()
```

Лямбда AST · строки 1746–1750

```
1744 Захват лямбды — [MaterialProperty, &DstRawMesh, &SrcMeshAdapter, &SuperSampledCorrespondenceGrid, &SuperSampledDstUVGrid, &DstUVGrid, &InputMaterials, UnresolvedSrcColor, &OutMaterial]
1749 Вызывает MapFlattenMaterial(MaterialProperty, DstRawMesh, SrcMeshAdapter, SuperSampledCorrespondenceGrid, SuperSampledDstUVGrid, DstUVGrid, InputMaterials, UnresolvedSrcColor, OutMaterial)
```

<a id="sym-177916"></a>

## ProxyLOD::ColorMapFlattedMaterials

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1763 · function

```
void ProxyLOD::ColorMapFlattedMaterials(const FVertexDataMesh & VertexDataMesh,const FMeshDescriptionArrayAdapter & MeshAdapter,const ProxyLOD::FRasterGrid & UVGrid,const TArray<FFlattenMaterial> & InputMaterials,FFlattenMaterial & OutMaterial)
```

AST · строки 1763–1805

```
1770 Объявляет — FColor Range[13] = { FColor(255, 0, 0), FColor(0, 255, 0), FColor(0, 0, 255), FColor(255, 255, 0), FColor(0, 255, 255), FColor(153, 102, 0), FColor(249, 129, 162), FColor(29, 143, 177), FColor(118, 42, 145), FColor(255, 121, 75), FColor(102, 204, 51), FColor(153, 153, 255), FColor(255, 255, 255) };
1775 Объявляет — TArray<FColor>& ColorBuffer = OutMaterial.GetPropertySamples(EFlattenMaterialProperties::Diffuse);
1776 Объявляет — FIntPoint Size = OutMaterial.GetPropertySize(EFlattenMaterialProperties::Diffuse);
1777 Вызывает ResizeArray(ColorBuffer, Size.X * Size.Y)
1780 Цикл — for (int j = 0; j < Size.Y; ++j)
1782   Цикл — for (int i = 0; i < Size.X; ++i)
1784     Объявляет — const auto& Data = UVGrid(i, j);
1785     Если (Data.TriangleId > -1 || Data.SignedDistance < 0.)
1787       Объявляет — uint32 TriangleId = Data.TriangleId;
1788       Объявляет — FLinearColor TriangleColor(Range[TriangleId % 13]);
1790       Объявляет — ProxyLOD::DArray3d BCoords = Data.BarycentricCoords;
1791       Объявляет — float Scale = (float)FMath::Min(FMath::Min(BCoords[0], BCoords[1]), BCoords[2]);
1792       Обновляет TriangleColor операцией *= с Scale
1793       Записывает в ColorBuffer[i + j * Size.X] значение TriangleColor.ToFColor(true)
1795     Иначе
1797       Записывает в ColorBuffer[i + j * Size.X] значение FColor(0, 0, 0)
1802 Объявляет — TArray<FColor> NormalMap = OutMaterial.GetPropertySamples(EFlattenMaterialProperties::Normal);
1804 Записывает в NormalMap значение InputMaterials[0].GetPropertySamples(EFlattenMaterialProperties::Normal)
```

<a id="sym-177917"></a>

## ProxyLOD::CopyFlattenMaterial

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.cpp, строка 1807 · function

```
void ProxyLOD::CopyFlattenMaterial(const FFlattenMaterial & InMaterial,FFlattenMaterial & OutMaterial)
```

AST · строки 1807–1844

```
1810 Цикл — for (int32 i = 0; i < (int32)EFlattenMaterialProperties::NumFlattenMaterialProperties; ++i)
1812   Объявляет — EFlattenMaterialProperties Property = (EFlattenMaterialProperties)i;
1813   Если (InMaterial.DoesPropertyContainData(Property))
1816     Если (InMaterial.IsPropertyConstant(Property))
1818       Объявляет — TArray<FColor>& OutBuffer = OutMaterial.GetPropertySamples(Property);
1819       Объявляет — FIntPoint Size = OutMaterial.GetPropertySize(Property);
1820       Вызывает ResizeArray(OutBuffer, Size.X * Size.Y)
1822       Объявляет — const TArray<FColor>& InBuffer = InMaterial.GetPropertySamples(Property);
1824       Цикл — for (int32 j = 0; j < Size.X * Size.Y; j++)
1826         Записывает в OutBuffer[j] значение InBuffer[0]
1829     Иначе
1831       Объявляет — TArray<FColor>& OutBuffer = OutMaterial.GetPropertySamples(Property);
1832       Объявляет — FIntPoint Size = OutMaterial.GetPropertySize(Property);
1833       Вызывает ResizeArray(OutBuffer, Size.X * Size.Y)
1835       Объявляет — const TArray<FColor>& InBuffer = InMaterial.GetPropertySamples(Property);
1837       Цикл — for (int32 j = 0; j < Size.X * Size.Y; j++)
1839         Записывает в OutBuffer[j] значение InBuffer[j]
```

<a id="sym-177918"></a>

## ProxyLOD::CreateCorrespondence

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 49 · prototype

```
FSrcDataGrid::Ptr ProxyLOD::CreateCorrespondence(const FMeshDescriptionArrayAdapter & SrcMesh,const FkDOPTree & SrckDOPTree,const FVertexDataMesh & ReducedMesh,const ProxyLOD::FRasterGrid & ReducedMeshUVGrid,const int32 TransferType,float MaxRayLength=3.f)
```

[Разбор связанной реализации](symbols-0178.md#sym-177880)

Комментарий исходника

```
Generate a map between UV locations on the simplified geometry and points on the Src geometry.

This is done by firing rays from locations on the reduced mesh polys that correspond to 
texel centers in a texture atlas grid space and recording the poly and uv-coordinate location 
hit in the SrcMesh along with additional information.

Texels in the resulting FSrcDataGrid that  have MaterialId = -1;

@param SrcMesh             High poly grid that represents the source geometry.
@param SrckDOPTree         kDOPTree of the SrcMesh.
@param ReducedMesh         Low poly Mesh with UVs, that ostensibly represents the same geometry.
@param ReducedMeshUVGrid   A mapping of the UVs on the ReducedMesh to the texture atlas space.
@param TransferType        Controls the logic when a forward and reverse ray both hit high-res geometry.
@param MaxRayLength        The maximum distance a ray is allowed to travel.

@return FSrcDataGrid  - A texel in the SrcDataGrid(i,j) holds hit information that corresponds to a ray fired from
                        the texel in ReducedMeshUVGrid(i,j).

Because some locations in the texture atlas for the Reduced Mesh will fall outside of all the charts (i.e. be dead space),
there will be texels in the SrcDataGrid that correspond to this space and will be given .MaterialId =-1 for quick identification.
```

<a id="sym-177919"></a>

## ProxyLOD::CreateCorrespondence

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 81 · prototype

```
FSrcDataGrid::Ptr ProxyLOD::CreateCorrespondence(const openvdb::Int32Grid & ClosestSrcPolyGrid,const FMeshDescriptionArrayAdapter & SrcMesh,const FkDOPTree & SrckDOPTree,const FVertexDataMesh & ReducedMesh,const ProxyLOD::FRasterGrid & ReducedMeshUVGrid,const int32 TransferType,float MaxRayLength=3.f)
```

[Разбор связанной реализации](symbols-0178.md#sym-177882)

Комментарий исходника

```
Generate a map between UV locations on the simplified geometry and points on the Src geometry.

This is done by using an existing data structure that holds the Id of the closes Src geometry poly in a sparse voxel grid. 
The sparsity of the grid (i.e. only values fairly close the the boundary of the src geomgery are populated) limits the
utility of this functional variant.  In this approach the locations on the the reduced mesh polys that correspond to
texel centers in a texture atlas grid space are projected onto the closest Src geometry poly and a record the Src poly 
and uv-coordinate location within that poly are stored in the resulting grid.

Texels in the resulting FSrcDataGrid that  have MaterialId = -1;

@param ClosestSrcPolyGrid  Sparse 3d grid that holds the Id of the closest poly to a given voxel.
@param SrcMesh             High poly grid that represents the source geometry.
@param SrckDOPTree         kDOPTree of the SrcMesh.
@param ReducedMesh         Low poly Mesh with UVs, that ostensibly represents the same geometry.
@param ReducedMeshUVGrid   A mapping of the UVs on the ReducedMesh to the texture atlas space.
@param TransferType        Controls the logic when a forward and reverse ray both hit high-res geometry.
@param MaxRayLength        The maximum distance a ray is allowed to travel.

@return FSrcDataGrid  - A texel in the SrcDataGrid(i,j) holds hit information that corresponds to a ray fired from
                        the texel in ReducedMeshUVGrid(i,j).

Because some locations in the texture atlas for the Reduced Mesh will fall outside of all the charts (i.e. be dead space),
there will be texels in the SrcDataGrid that correspond to this space and will be given .MaterialId =-1 for quick identification.
```

<a id="sym-177920"></a>

## ProxyLOD::MapFlattenMaterials

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 109 · prototype

```
void ProxyLOD::MapFlattenMaterials(const FMeshDescription & DstRawMesh,const FMeshDescriptionArrayAdapter & SrcMeshAdapter,const ProxyLOD::FSrcDataGrid & SuperSampledCorrespondenceGrid,const ProxyLOD::FRasterGrid & SuperSampledDstUVGrid,const ProxyLOD::FRasterGrid & DstUVGrid,const TArray<FFlattenMaterial> & InMaterials,const FColor UnresolvedSrcColor,FFlattenMaterial & OutMaterial)
```

[Разбор связанной реализации](symbols-0178.md#sym-177914)

Комментарий исходника

```
Utility used generate new Flattened Materials for the DstRawMesh that correspond to the super-sampling
of Flattened materials for the Source Geometry (SrcMeshAdapter).

@param DstRawMesh                       Simplified Geometry
@param SrcMeshAdapter                   High poly source meshes
@param SuperSampledCorrespondenceGrid   High resolution Grid that maps locations in the texture atlas space
                                        ( of the Simplified Geometry ) to locations on the Src Geometry.
@param SuperSampledDstUVGrid            High resolution Grid that maps locations in the texture atlas space 
                                        ( of the Simplified Geometry) to positions on the Simplified Geometry.
@param InMaterials                      Array of flattened materials corresponding to the various meshes in the
                                        Src geometry.
@param UnresolvedSrcColor               Base color to be used when the src geometry can't be identified (e.g. regions where
                                        gap filling has closed doors and windows)
@param OutMaterials                     Flattened materials for the Simplified Geometry.

Map Diffuse, Specular, Metallic, Roughness, Normal, Emissive, Opacity to the correct materials.
NB: EFlattenMaterialProperties: SubSurface, OpacityMask and AmbientOcclusion are not included
```

<a id="sym-177921"></a>

## ProxyLOD::ColorMapFlattedMaterials

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 123 · prototype

```
void ProxyLOD::ColorMapFlattedMaterials(const FVertexDataMesh & VertexDataMesh,const FMeshDescriptionArrayAdapter & MeshAdapter,const ProxyLOD::FRasterGrid & UVGrid,const TArray<FFlattenMaterial> & InputMaterials,FFlattenMaterial & OutMaterial)
```

[Разбор связанной реализации](symbols-0178.md#sym-177916)

Комментарий исходника

```
Testing Utility used generate new Flattened Materials for the DstRawMesh that corresponds to
mapping each triangle id to a color.
```

<a id="sym-177922"></a>

## ProxyLOD::CopyFlattenMaterial

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 132 · prototype

```
void ProxyLOD::CopyFlattenMaterial(const FFlattenMaterial & InMaterial,FFlattenMaterial & OutMaterial)
```

[Разбор связанной реализации](symbols-0178.md#sym-177917)

Комментарий исходника

```
Used for testing - copies a flattened material
```

<a id="sym-177923"></a>

## ProxyLOD::FSrcMeshData::FSrcMeshData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 139 · function

```
ProxyLOD::FSrcMeshData::FSrcMeshData()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-177924"></a>

## ProxyLOD::FSrcMeshData::FSrcMeshData

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 141 · function

```
ProxyLOD::FSrcMeshData::FSrcMeshData(const FSrcMeshData & other)
```

AST · строки 141–151

```
141 Инициализирует — : TriangleId(other.TriangleId), MaterialId(other.MaterialId)
145 Записывает в UV значение other.UV
146 Цикл — for (int32 i = 0; i < 3; ++i)
146   Записывает в BarycentricCoords[i] значение other.BarycentricCoords[i]
148 Записывает в Forward значение other.Forward
149 Записывает в CoAligned значение other.CoAligned
150 Записывает в Handedness значение other.Handedness
```

<a id="sym-177925"></a>

## ProxyLOD::FSrcMeshData::operator =

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMaterialTransferUtilities.h, строка 153 · function

```
void ProxyLOD::FSrcMeshData::operator =(const FSrcMeshData & other)
```

AST · строки 153–164

```
155 Записывает в TriangleId значение other.TriangleId
156 Записывает в MaterialId значение other.MaterialId
157 Записывает в UV значение other.UV
159 Цикл — for (int32 i = 0; i < 3; ++i)
159   Записывает в BarycentricCoords[i] значение other.BarycentricCoords[i]
161 Записывает в Forward значение other.Forward
162 Записывает в CoAligned значение other.CoAligned
163 Записывает в Handedness значение other.Handedness
```

<a id="sym-177926"></a>

## AverageColor

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 8 · function

```
FColor AverageColor(const FColor (& Colors)[Size])
```

AST · строки 8–28

```
11 Объявляет — float Tmp[4] = { 0,0,0,0 };
12 Цикл — for (int i = 0; i < Size; ++i)
14   Обновляет Tmp[0] операцией += с Colors[i].R
15   Обновляет Tmp[1] операцией += с Colors[i].G
16   Обновляет Tmp[2] операцией += с Colors[i].B
17   Обновляет Tmp[3] операцией += с Colors[i].A
19 Цикл — for (int i = 0; i < 4; ++i)
19   Обновляет Tmp[i] операцией *= с 1.f / float(Size)
21 Объявляет — FColor Result;
22 Записывает в Result.R значение IntCastChecked<uint8>( (int)(0.5f + Tmp[0] ) )
23 Записывает в Result.G значение IntCastChecked<uint8>( (int)(0.5f + Tmp[1] ) )
24 Записывает в Result.B значение IntCastChecked<uint8>( (int)(0.5f + Tmp[2] ) )
25 Записывает в Result.A значение IntCastChecked<uint8>( (int)(0.5f + Tmp[3] ) )
27 Возвращает Result
```

<a id="sym-177927"></a>

## AverageUnitVector

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 31 · function

```
FVector3f AverageUnitVector(const FVector3f (& Vectors)[Size])
```

AST · строки 31–43

```
33 Объявляет — FVector3f Result(0.f, 0.f, 0.f);
35 Цикл — for (int i = 0; i < Size; ++i)
37   Обновляет Result операцией += с Vectors[i]
40 Вызывает Result.Normalize()
42 Возвращает Result
```

<a id="sym-177928"></a>

## AverageTexCoord

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 46 · function

```
FVector2D AverageTexCoord(const FVector2D (& TexCoords)[Size])
```

AST · строки 46–58

```
48 Объявляет — FVector2D Result(0.f, 0.f);
50 Цикл — for (int i = 0; i < Size; ++i)
52   Обновляет Result операцией += с TexCoords[i]
55 Обновляет Result операцией *= с 1.f / float(Size)
57 Возвращает Result
```

<a id="sym-177929"></a>

## ProxyLOD::TransferMeshAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 60 · function

```
void ProxyLOD::TransferMeshAttributes(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

AST · строки 60–133

```
62 Объявляет — const int32 NumFaces = InOutMesh.Polygons().Num();
64 Объявляет — FStaticMeshAttributes Attributes(InOutMesh);
66 Объявляет — TArrayView<const FVector3f> VertexPositions = Attributes.GetVertexPositions().GetRawArray();
67 Объявляет — TArrayView<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals().GetRawArray();
68 Объявляет — TArrayView<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents().GetRawArray();
69 Объявляет — TArrayView<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns().GetRawArray();
70 Объявляет — TArrayView<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors().GetRawArray();
72 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
73 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
76 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumFaces), [&InOutMesh, &SrcPolyField, &VertexPositions, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceNormals, &VertexInstanceUVs, &VertexInstanceColors, &PolygonGroupImportedMaterialSlotNames](const ProxyLOD::FIntRange& Range) { FClosestPolyField::FPolyConstAccessor ConstPolyAccessor = SrcPolyField.GetPolyConstAccessor(); // loop over the faces for (int32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange) { FPolygonID PolygonID = FPolygonID(CurrentRange); int32 LastMaterialIndex = -1; for (const FTriangleID TriangleID : InOutMesh.GetPolygonTriangles(PolygonID)) { // get the three corners for this Triangle TArrayView<const FVertexInstanceID> TriangleVerts = InOutMesh.GetTriangleVertexInstances(TriangleID); for (int32 i = 0; i < 3; ++i) { const FVertexInstanceID Idx = TriangleVerts[i]; // world space location const FVector3f& WSPos = VertexPositions[InOutMesh.GetVertexInstanceVertex(Idx)]; bool bFoundPoly; // The closest poly to this point FMeshDescriptionArrayAdapter::FRawPoly RawPoly = ConstPolyAccessor.Get(WSPos, bFoundPoly); LastMaterialIndex = RawPoly.FaceMaterialIndex; // ---- Transfer the face - average values to each wedge --- // // NB: might replace with something more sophisticated later. // Compute the average color VertexInstanceColors[Idx] = FVector4f(FLinearColor(AverageColor(RawPoly.WedgeColors))); // The average Tangent Vectors VertexInstanceTangents[Idx] = AverageUnitVector(RawPoly.WedgeTangentX); VertexInstanceNormals[Idx] = AverageUnitVector(RawPoly.WedgeTangentZ); VertexInstanceBinormalSigns[Idx] = GetBasisDeterminantSign((FVector)VertexInstanceTangents[Idx], (FVector)AverageUnitVector(RawPoly.WedgeTangentY), (FVector)VertexInstanceNormals[Idx]); // Average Texture Coords VertexInstanceUVs.Set(Idx, 0, FVector2f(AverageTexCoord(RawPoly.WedgeTexCoords[0]))); // LWC_TODO: Precision loss } } // Assign the material index that the last vertex of this face sees. if (LastMaterialIndex != -1) { FPolygonGroupID PolygonGroupID(LastMaterialIndex); if (!InOutMesh.IsPolygonGroupValid(PolygonGroupID)) { // @todo: check: this doesn't seem thread-safe to me - RichardTW InOutMesh.CreatePolygonGroupWithID(PolygonGroupID); PolygonGroupImportedMaterialSlotNames[PolygonGroupID] = FName(*FString::Printf(TEXT("ProxyLOD_Material_%d"), FMath::Rand())); } InOutMesh.SetPolygonPolygonGroup(PolygonID, PolygonGroupID); } } } )
```

<a id="sym-177930"></a>

## ProxyLOD::TransferMeshAttributes::__anon611879840102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 78 · function

```
ProxyLOD::TransferMeshAttributes::__anon611879840102(const ProxyLOD::FIntRange& Range)
```

Лямбда AST · строки 78–131

```
77 Захват лямбды — [&InOutMesh, &SrcPolyField, &VertexPositions, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceNormals, &VertexInstanceUVs, &VertexInstanceColors, &PolygonGroupImportedMaterialSlotNames]
79 Объявляет — FClosestPolyField::FPolyConstAccessor ConstPolyAccessor = SrcPolyField.GetPolyConstAccessor();
82 Цикл — for (int32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange)
84   Объявляет — FPolygonID PolygonID = FPolygonID(CurrentRange);
85   Объявляет — int32 LastMaterialIndex = -1;
86   Перебор — for (const FTriangleID TriangleID : InOutMesh.GetPolygonTriangles(PolygonID))
89     Объявляет — TArrayView<const FVertexInstanceID> TriangleVerts = InOutMesh.GetTriangleVertexInstances(TriangleID);
91     Цикл — for (int32 i = 0; i < 3; ++i)
93       Объявляет — const FVertexInstanceID Idx = TriangleVerts[i];
95       Объявляет — const FVector3f& WSPos = VertexPositions[InOutMesh.GetVertexInstanceVertex(Idx)];
97       Объявляет — bool bFoundPoly;
99       Объявляет — FMeshDescriptionArrayAdapter::FRawPoly RawPoly = ConstPolyAccessor.Get(WSPos, bFoundPoly);
101       Записывает в LastMaterialIndex значение RawPoly.FaceMaterialIndex
107       Записывает в VertexInstanceColors[Idx] значение FVector4f(FLinearColor(AverageColor(RawPoly.WedgeColors)))
110       Записывает в VertexInstanceTangents[Idx] значение AverageUnitVector(RawPoly.WedgeTangentX)
111       Записывает в VertexInstanceNormals[Idx] значение AverageUnitVector(RawPoly.WedgeTangentZ)
112       Записывает в VertexInstanceBinormalSigns[Idx] значение GetBasisDeterminantSign((FVector)VertexInstanceTangents[Idx], (FVector)AverageUnitVector(RawPoly.WedgeTangentY), (FVector)VertexInstanceNormals[Idx])
115       Вызывает VertexInstanceUVs.Set(Idx, 0, FVector2f(AverageTexCoord(RawPoly.WedgeTexCoords[0])))
119   Если (LastMaterialIndex != -1)
121     Объявляет — FPolygonGroupID PolygonGroupID(LastMaterialIndex);
122     Если (!InOutMesh.IsPolygonGroupValid(PolygonGroupID))
125       Вызывает InOutMesh.CreatePolygonGroupWithID(PolygonGroupID)
126       Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FString::Printf(TEXT("ProxyLOD_Material_%d"), FMath::Rand()))
128     Вызывает InOutMesh.SetPolygonPolygonGroup(PolygonID, PolygonGroupID)
```

<a id="sym-177931"></a>

## ProxyLOD::TransferSrcNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 137 · function

```
void ProxyLOD::TransferSrcNormals(const FClosestPolyField & SrcPolyField,FAOSMesh & InOutMesh)
```

AST · строки 137–191

```
140 Объявляет — const uint32 NumVertexes = InOutMesh.GetNumVertexes();
141 Объявляет — FPositionNormalVertex* Vertexes = InOutMesh.Vertexes;
143 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [&Vertexes, &SrcPolyField](const ProxyLOD::FUIntRange& Range) { const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor(); for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange) { // Get the closest poly to this vertex. FVector3f& Normal = Vertexes[CurrentRange].Normal; const FVector3f& Pos = Vertexes[CurrentRange].Position; bool bSuccess = false; const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess); if (bSuccess) { bool bValidSizedPoly = true; #if 0 // compute 4 * area * area of raw poly const FVector3f AB = RawPoly.VertexPositions[1] - RawPoly.VertexPositions[0]; const FVector3f AC = RawPoly.VertexPositions[2] - RawPoly.VertexPositions[0]; const float FourAreaSqr = FVector3f::CrossProduct(AB, AC).SizeSquared(); bValidSizedPoly = FourAreaSqr > 0.001; #endif // Compute the barycentric weights of the vertex projected onto the nearest face. const auto Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos); bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0; if (!MissedPoly && bValidSizedPoly) { FVector3f TransferedNormal = ProxyLOD::InterpolateVertexData(Weights, RawPoly.WedgeTangentZ); //bool bNormal = !TransferedNormal.ContainsNaN(); bool bNormal = TransferedNormal.Normalize(0.1f); // assume that the transfered normal is more accurate if it is somewhat aligned with the local geometric normal if (bNormal && FVector3f::DotProduct(TransferedNormal, Normal) > 0.2f) { Normal += 3.f * TransferedNormal; Normal.Normalize(); } } } } })
```

<a id="sym-177932"></a>

## ProxyLOD::TransferSrcNormals::__anon611879840202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 145 · function

```
ProxyLOD::TransferSrcNormals::__anon611879840202(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 145–189

```
144 Захват лямбды — [&Vertexes, &SrcPolyField]
146 Объявляет — const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor();
147 Цикл — for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange)
150   Объявляет — FVector3f& Normal = Vertexes[CurrentRange].Normal;
151   Объявляет — const FVector3f& Pos = Vertexes[CurrentRange].Position;
153   Объявляет — bool bSuccess = false;
154   Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess);
155   Если (bSuccess)
157     Объявляет — bool bValidSizedPoly = true;
158     Ветка препроцессора — #if 0
160       Объявляет — const FVector3f AB = RawPoly.VertexPositions[1] - RawPoly.VertexPositions[0];
161       Объявляет — const FVector3f AC = RawPoly.VertexPositions[2] - RawPoly.VertexPositions[0];
162       Объявляет — const float FourAreaSqr = FVector3f::CrossProduct(AB, AC).SizeSquared();
164       Записывает в bValidSizedPoly значение FourAreaSqr > 0.001
169     Объявляет — const auto Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos);
171     Объявляет — bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0;
173     Если (!MissedPoly && bValidSizedPoly)
175       Объявляет — FVector3f TransferedNormal = ProxyLOD::InterpolateVertexData(Weights, RawPoly.WedgeTangentZ);
177       Объявляет — bool bNormal = TransferedNormal.Normalize(0.1f);
179       Если (bNormal && FVector3f::DotProduct(TransferedNormal, Normal) > 0.2f)
181         Обновляет Normal операцией += с 3.f * TransferedNormal
182         Вызывает Normal.Normalize()
```

<a id="sym-177933"></a>

## ProxyLOD::TransferVertexColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 194 · function

```
void ProxyLOD::TransferVertexColors(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

AST · строки 194–261

```
196 Объявляет — TArrayView<const FVector3f> VertexPositions = InOutMesh.GetVertexPositions().GetRawArray();
198 Объявляет — FStaticMeshAttributes Attributes(InOutMesh);
199 Объявляет — TArrayView<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors().GetRawArray();
201 Объявляет — const uint32 NumWedges = InOutMesh.VertexInstances().Num();
206 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumWedges), [&VertexPositions, &VertexInstanceColors, &InOutMesh, &SrcPolyField](const ProxyLOD::FUIntRange& Range) { const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor(); // loop over wedges. for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange) { // Get the closest poly to this vertex. FVertexInstanceID VertexInstanceID(CurrentRange); const FVector& Pos = (FVector)VertexPositions[InOutMesh.GetVertexInstanceVertex(VertexInstanceID)]; // Find the closest poly to this wedge. // NB: all wedges that share a vert location will end up with the same color this way bool bSuccess = false; const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess); // default to white VertexInstanceColors[VertexInstanceID] = FVector4f(FLinearColor::White); if (bSuccess) { // Compute the barycentric weights of the vertex projected onto the nearest face. // We use these to determine the closest corner of the poly ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, (FVector3f)Pos); bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0; if (!MissedPoly) { FLinearColor WedgeColors[3] = { FLinearColor(RawPoly.WedgeColors[0]), FLinearColor(RawPoly.WedgeColors[1]), FLinearColor(RawPoly.WedgeColors[2]) }; FLinearColor InterpolatedColor = InterpolateVertexData(Weights, WedgeColors); float AveLum = WedgeColors[0].GetLuminance() + WedgeColors[1].GetLuminance() + WedgeColors[2].GetLuminance(); AveLum /= 3.f; float LumTmp = InterpolatedColor.GetLuminance(); if (LumTmp > 1.e-5 && AveLum > 1.e-5) { InterpolatedColor *= AveLum / LumTmp; } // fix up the intensity. VertexInstanceColors[VertexInstanceID] = FVector4f(InterpolatedColor); } } } })
```

<a id="sym-177934"></a>

## ProxyLOD::TransferVertexColors::__anon611879840302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 208 · function

```
ProxyLOD::TransferVertexColors::__anon611879840302(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 208–260

```
207 Захват лямбды — [&VertexPositions, &VertexInstanceColors, &InOutMesh, &SrcPolyField]
209 Объявляет — const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor();
212 Цикл — for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange)
215   Объявляет — FVertexInstanceID VertexInstanceID(CurrentRange);
216   Объявляет — const FVector& Pos = (FVector)VertexPositions[InOutMesh.GetVertexInstanceVertex(VertexInstanceID)];
221   Объявляет — bool bSuccess = false;
222   Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess);
225   Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(FLinearColor::White)
226   Если (bSuccess)
232     Объявляет — ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, (FVector3f)Pos);
234     Объявляет — bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0;
236     Если (!MissedPoly)
238       Объявляет — FLinearColor WedgeColors[3] = { FLinearColor(RawPoly.WedgeColors[0]), FLinearColor(RawPoly.WedgeColors[1]), FLinearColor(RawPoly.WedgeColors[2]) };
242       Объявляет — FLinearColor InterpolatedColor = InterpolateVertexData(Weights, WedgeColors);
244       Объявляет — float AveLum = WedgeColors[0].GetLuminance() + WedgeColors[1].GetLuminance() + WedgeColors[2].GetLuminance();
245       Обновляет AveLum операцией /= с 3.f
247       Объявляет — float LumTmp = InterpolatedColor.GetLuminance();
248       Если (LumTmp > 1.e-5 && AveLum > 1.e-5)
250         Обновляет InterpolatedColor операцией *= с AveLum / LumTmp
255       Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(InterpolatedColor)
```

<a id="sym-177935"></a>

## ProjectVerticiesOntoSrc

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 265 · function

```
void ProjectVerticiesOntoSrc(const ProjectionOperatorType & ProjectionOperator,const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

AST · строки 265–301

```
267 Объявляет — TArrayView<FVector3f> VertexPositions = InOutMesh.GetVertexPositions().GetRawArray();
268 Объявляет — const uint32 NumVertexes = InOutMesh.Vertices().Num();
270 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [VertexPositions, &SrcPolyField, ProjectionOperator](const ProxyLOD::FUIntRange& Range) { const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor(); for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange) { FVertexID VertexID(CurrentRange); // Get the closest poly to this vertex. FVector3f& Pos = VertexPositions[VertexID]; bool bSuccess = false; const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess); if (bSuccess) { // Compute the barycentric weights of the vertex projected onto the nearest face. // We use these to determine the closest corner of the poly ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos); bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0; if (!MissedPoly) { Pos = (FVector3f)ProjectionOperator(Weights, RawPoly.VertexPositions, (FVector)Pos); } } } })
```

<a id="sym-177936"></a>

## ProjectVerticiesOntoSrc::__anon611879840402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 272 · function

```
ProjectVerticiesOntoSrc::__anon611879840402(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 272–300

```
271 Захват лямбды — [VertexPositions, &SrcPolyField, ProjectionOperator]
273 Объявляет — const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor();
275 Цикл — for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange)
277   Объявляет — FVertexID VertexID(CurrentRange);
279   Объявляет — FVector3f& Pos = VertexPositions[VertexID];
281   Объявляет — bool bSuccess = false;
282   Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess);
283   Если (bSuccess)
289     Объявляет — ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos);
291     Объявляет — bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0;
293     Если (!MissedPoly)
296       Записывает в Pos значение (FVector3f)ProjectionOperator(Weights, RawPoly.VertexPositions, (FVector)Pos)
```

<a id="sym-177937"></a>

## ProjectVerticiesOntoSrc

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 304 · function

```
void ProjectVerticiesOntoSrc(const ProjectionOperatorType & ProjectionOperator,const FClosestPolyField & SrcPolyField,FVertexDataMesh & InOutMesh)
```

AST · строки 304–339

```
306 Объявляет — const uint32 NumVertexes = InOutMesh.Points.Num();
307 Объявляет — FVector3f* Vertexes = InOutMesh.Points.GetData();
309 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [Vertexes, &SrcPolyField, ProjectionOperator](const ProxyLOD::FUIntRange& Range) { const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor(); for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange) { // Get the closest poly to this vertex. FVector3f& Pos = Vertexes[CurrentRange]; bool bSuccess = false; const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess); if (bSuccess) { // Compute the barycentric weights of the vertex projected onto the nearest face. // We use these to determine the closest corner of the poly ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos); bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0; if (!MissedPoly) { Pos = (FVector3f)ProjectionOperator(Weights, RawPoly.VertexPositions, (FVector)Pos); } } } })
```

<a id="sym-177938"></a>

## ProjectVerticiesOntoSrc::__anon611879840502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 311 · function

```
ProjectVerticiesOntoSrc::__anon611879840502(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 311–338

```
310 Захват лямбды — [Vertexes, &SrcPolyField, ProjectionOperator]
312 Объявляет — const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor();
314 Цикл — for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange)
317   Объявляет — FVector3f& Pos = Vertexes[CurrentRange];
319   Объявляет — bool bSuccess = false;
320   Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess);
321   Если (bSuccess)
327     Объявляет — ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos);
329     Объявляет — bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0;
331     Если (!MissedPoly)
334       Записывает в Pos значение (FVector3f)ProjectionOperator(Weights, RawPoly.VertexPositions, (FVector)Pos)
```

<a id="sym-177939"></a>

## ProjectVerticiesOntoSrc

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 342 · function

```
void ProjectVerticiesOntoSrc(const ProjectionOperatorType & ProjectionOperator,const FClosestPolyField & SrcPolyField,TAOSMesh<T> & InOutMesh)
```

AST · строки 342–377

```
344 Объявляет — uint32 NumVertexes = InOutMesh.GetNumVertexes();
345 Объявляет — T* Vertexes = InOutMesh.Vertexes;
347 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumVertexes), [Vertexes, &SrcPolyField, ProjectionOperator](const ProxyLOD::FUIntRange& Range) { const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor(); for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange) { // Get the closest poly to this vertex. FVector3f& Pos = Vertexes[CurrentRange].Position; bool bSuccess = false; const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess); if (bSuccess) { // Compute the barycentric weights of the vertex projected onto the nearest face. // We use these to determine the closest corner of the poly ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos); bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0; if (!MissedPoly) { Pos = (FVector3f)ProjectionOperator(Weights, RawPoly.VertexPositions, (FVector)Pos); } } } })
```

<a id="sym-177940"></a>

## ProjectVerticiesOntoSrc::__anon611879840602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 349 · function

```
ProjectVerticiesOntoSrc::__anon611879840602(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 349–376

```
348 Захват лямбды — [Vertexes, &SrcPolyField, ProjectionOperator]
350 Объявляет — const auto PolyAccessor = SrcPolyField.GetPolyConstAccessor();
352 Цикл — for (uint32 CurrentRange = Range.begin(), EndRange = Range.end(); CurrentRange < EndRange; ++CurrentRange)
355   Объявляет — FVector3f& Pos = Vertexes[CurrentRange].Position;
357   Объявляет — bool bSuccess = false;
358   Объявляет — const FMeshDescriptionArrayAdapter::FRawPoly RawPoly = PolyAccessor.Get(openvdb::Vec3d(Pos.X, Pos.Y, Pos.Z), bSuccess);
359   Если (bSuccess)
365     Объявляет — ProxyLOD::DArray3d Weights = ProxyLOD::ComputeBarycentricWeights(RawPoly.VertexPositions, Pos);
367     Объявляет — bool MissedPoly = Weights[0] > 1 || Weights[0] < 0 || Weights[1] > 1 || Weights[1] < 0 || Weights[2] > 1 || Weights[2] < 0;
369     Если (!MissedPoly)
372       Записывает в Pos значение (FVector3f)ProjectionOperator(Weights, RawPoly.VertexPositions, (FVector)Pos)
```

<a id="sym-177941"></a>

## FSnapProjectionOperator::FSnapProjectionOperator

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 382 · function

```
FSnapProjectionOperator::FSnapProjectionOperator(float MaxDistSqr)
```

AST · строки 382–384

```
383 Инициализирует — : MaxCloseDistSqr(MaxDistSqr)
384 Пустое тело функции.
```

<a id="sym-177942"></a>

## FSnapProjectionOperator::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 386 · function

```
FVector FSnapProjectionOperator::operator ()(const ProxyLOD::DArray3d & Weights,const FVector3f (& VertexPos)[3],const FVector & CurrentPos) const
```

AST · строки 386–411

```
390 Объявляет — int MinIdx = 0;
391 Если (Weights[1] > Weights[MinIdx])
391   Записывает в MinIdx значение 1
392 Если (Weights[2] > Weights[MinIdx])
392   Записывает в MinIdx значение 2
396 Объявляет — FVector ToClosestVertex = (FVector)VertexPos[MinIdx] - CurrentPos;
400 Объявляет — FVector ResultPos = 0.1 * (FVector)CurrentPos;
401 Если (ToClosestVertex.SizeSquared() < MaxCloseDistSqr)
403   Обновляет ResultPos операцией += с 0.9f * (FVector)VertexPos[MinIdx]
405 Иначе
407   Обновляет ResultPos операцией += с 0.9f * (FVector)ProxyLOD::InterpolateVertexData(Weights, VertexPos)
410 Возвращает ResultPos
```

<a id="sym-177943"></a>

## ProxyLOD::ProjectVertexWithSnapToNearest

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 417 · function

```
void ProxyLOD::ProjectVertexWithSnapToNearest(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

AST · строки 417–429

```
420 Объявляет — const double VoxelSize = SrcPolyField.GetVoxelSize();
423 Объявляет — float MaxCloseDistSqr = 9.f * VoxelSize * VoxelSize;
427 Вызывает ProjectVerticiesOntoSrc(FSnapProjectionOperator(MaxCloseDistSqr), SrcPolyField, InOutMesh)
```

<a id="sym-177944"></a>

## ProxyLOD::ProjectVertexWithSnapToNearest

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 432 · function

```
void ProxyLOD::ProjectVertexWithSnapToNearest(const FClosestPolyField & SrcPolyField,FAOSMesh & InOutMesh)
```

AST · строки 432–444

```
435 Объявляет — const double VoxelSize = SrcPolyField.GetVoxelSize();
438 Объявляет — float MaxCloseDistSqr = 9.f * VoxelSize * VoxelSize;
442 Вызывает ProjectVerticiesOntoSrc(FSnapProjectionOperator(MaxCloseDistSqr), SrcPolyField, InOutMesh)
```

<a id="sym-177945"></a>

## ProxyLOD::ProjectVertexWithSnapToNearest

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 447 · function

```
void ProxyLOD::ProjectVertexWithSnapToNearest(const FClosestPolyField & SrcPolyField,FVertexDataMesh & InOutMesh)
```

AST · строки 447–459

```
450 Объявляет — const double VoxelSize = SrcPolyField.GetVoxelSize();
453 Объявляет — float MaxCloseDistSqr = 9.f * VoxelSize * VoxelSize;
457 Вызывает ProjectVerticiesOntoSrc(FSnapProjectionOperator(MaxCloseDistSqr), SrcPolyField, InOutMesh)
```

<a id="sym-177946"></a>

## FProjectionOperator::FProjectionOperator

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 464 · function

```
FProjectionOperator::FProjectionOperator(float MaxDistSqr)
```

AST · строки 464–466

```
465 Инициализирует — : MaxCloseDistSqr(MaxDistSqr)
466 Пустое тело функции.
```

<a id="sym-177947"></a>

## FProjectionOperator::operator ()

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 468 · function

```
FVector FProjectionOperator::operator ()(const ProxyLOD::DArray3d & Weights,const FVector3f (& VertexPos)[3],const FVector & CurrentPos) const
```

AST · строки 468–488

```
473 Объявляет — const FVector ProjectedLocation = (FVector)ProxyLOD::InterpolateVertexData(Weights, VertexPos);
477 Объявляет — FVector ToClosestVertex = ProjectedLocation - CurrentPos;
481 Объявляет — FVector ResultPos = CurrentPos;
482 Если (ToClosestVertex.SizeSquared() < MaxCloseDistSqr)
484   Записывает в ResultPos значение 0.25f * CurrentPos + 0.75f * ProjectedLocation
487 Возвращает ResultPos
```

<a id="sym-177948"></a>

## ProxyLOD::ProjectVertexOntoSrcSurface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 494 · function

```
void ProxyLOD::ProjectVertexOntoSrcSurface(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

AST · строки 494–506

```
497 Объявляет — const double VoxelSize = SrcPolyField.GetVoxelSize();
500 Объявляет — float MaxCloseDistSqr = 9.f * VoxelSize * VoxelSize;
504 Вызывает ProjectVerticiesOntoSrc(FProjectionOperator(MaxCloseDistSqr), SrcPolyField, InOutMesh)
```

<a id="sym-177949"></a>

## ProxyLOD::ProjectVertexOntoSrcSurface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 508 · function

```
void ProxyLOD::ProjectVertexOntoSrcSurface(const FClosestPolyField & SrcPolyField,FAOSMesh & InOutMesh)
```

AST · строки 508–520

```
511 Объявляет — const double VoxelSize = SrcPolyField.GetVoxelSize();
514 Объявляет — float MaxCloseDistSqr = 9.f * VoxelSize * VoxelSize;
518 Вызывает ProjectVerticiesOntoSrc(FProjectionOperator(MaxCloseDistSqr), SrcPolyField, InOutMesh)
```

<a id="sym-177950"></a>

## ProxyLOD::ProjectVertexOntoSrcSurface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.cpp, строка 522 · function

```
void ProxyLOD::ProjectVertexOntoSrcSurface(const FClosestPolyField & SrcPolyField,FVertexDataMesh & InOutMesh)
```

AST · строки 522–534

```
525 Объявляет — const double VoxelSize = SrcPolyField.GetVoxelSize();
528 Объявляет — float MaxCloseDistSqr = 9.f * VoxelSize * VoxelSize;
532 Вызывает ProjectVerticiesOntoSrc(FProjectionOperator(MaxCloseDistSqr), SrcPolyField, InOutMesh)
```

<a id="sym-177951"></a>

## ProxyLOD::TransferVertexColors

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 21 · prototype

```
void ProxyLOD::TransferVertexColors(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177933)

Комментарий исходника

```
Transfers the Barycenteric-averaged wedge colors from a high poly mesh to a simplified version  
of the same geometry.  

NB: This is not a general purpose tool as it assumes the simplified geometry is within a small fixed distance
    of the source geometry.    

@param  SrcPolyField  The closest poly field derived from the high poly src mesh
@param  InOutMesh     The target raw mesh.  Only the wedge colors on this target are updated.
```

<a id="sym-177952"></a>

## ProxyLOD::TransferSrcNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 34 · prototype

```
void ProxyLOD::TransferSrcNormals(const FClosestPolyField & SrcPolyField,FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177931)

Комментарий исходника

```
Transfers Barycenteric-averaged vertex normals from a high poly mesh src mesh to a simplified version
of the same geometry.

NB: This is not a general purpose tool as it assumes the simplified geometry is within a small fixed distance
    of the source geometry.

@param  SrcPolyField  The closest poly field derived from the high poly src mesh
@param  InOutMesh     The target Array Of Structs Mesh.  Only the normal is updated.
```

<a id="sym-177953"></a>

## ProxyLOD::TransferSrcNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 45 · function

```
void ProxyLOD::TransferSrcNormals(const FClosestPolyField & SrcPolyField,FPosSimplifierMesh & InOutMesh)
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-177954"></a>

## ProxyLOD::ProjectVertexWithSnapToNearest

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 61 · prototype

```
void ProxyLOD::ProjectVertexWithSnapToNearest(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177943)

Комментарий исходника

```
Update the vertex position of low poly mesh to better align with a high poly src geometry.
This will attempt to snap a low poly vertex to the location of the closest high poly source vertex
if one is close, otherwise it will simply project the vertex 90% of the distance to the source surface.
All other vertex attributes on the InOutMesh (e.g. Tangent Space) are unchanged by this.

NB: This is not a general purpose tool as it assumes the simplified geometry is within a small fixed distance
    of the source geometry.


@param  SrcPolyField  The closest poly field derived from the high poly src mesh
@param  InOutMesh     The target low poly mesh.  Only the position is updated.
```

<a id="sym-177955"></a>

## ProxyLOD::ProjectVertexWithSnapToNearest

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 62 · prototype

```
void ProxyLOD::ProjectVertexWithSnapToNearest(const FClosestPolyField & SrcPolyField,FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177944)

<a id="sym-177956"></a>

## ProxyLOD::ProjectVertexWithSnapToNearest

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 63 · prototype

```
void ProxyLOD::ProjectVertexWithSnapToNearest(const FClosestPolyField & SrcPolyField,FVertexDataMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177945)

<a id="sym-177957"></a>

## ProxyLOD::ProjectVertexOntoSrcSurface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 77 · prototype

```
void ProxyLOD::ProjectVertexOntoSrcSurface(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177948)

Комментарий исходника

```
Update the vertex position of low poly mesh to better align with a high poly src geometry.
This will simply project the vertex 90% of the distance to the source surface.
All other vertex attributes on the InOutMesh (e.g. Tangent Space) are unchanged by this.

NB: This is not a general purpose tool as it assumes the simplified geometry is within a small fixed distance
    of the source geometry.


@param  SrcPolyField  The closest poly field derived from the high poly src mesh
@param  InOutMesh     The target low poly mesh.  Only the position is updated.
```

<a id="sym-177958"></a>

## ProxyLOD::ProjectVertexOntoSrcSurface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 78 · prototype

```
void ProxyLOD::ProjectVertexOntoSrcSurface(const FClosestPolyField & SrcPolyField,FAOSMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177949)

<a id="sym-177959"></a>

## ProxyLOD::ProjectVertexOntoSrcSurface

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 79 · prototype

```
void ProxyLOD::ProjectVertexOntoSrcSurface(const FClosestPolyField & SrcPolyField,FVertexDataMesh & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177950)

<a id="sym-177960"></a>

## ProxyLOD::TransferMeshAttributes

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshAttrTransfer.h, строка 94 · prototype

```
void ProxyLOD::TransferMeshAttributes(const FClosestPolyField & SrcPolyField,FMeshDescription & InOutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177929)

Комментарий исходника

```
Primarily intended as testing code. Update the tangent space, wedge colors, and first texture coords with the face-averaged
value of the closest poly in the high poly SrcPolyField.

NB: This is not a general purpose tool as it assumes the simplified geometry is within a small fixed distance
    of the source geometry.


@param  SrcPolyField  The closest poly field derived from the high poly src mesh
@param  InOutMesh     The target low poly mesh.
```

<a id="sym-177961"></a>

## ResetStaticMeshDescription

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 9 · function

```
void ResetStaticMeshDescription(FMeshDescription & MeshDecription)
```

AST · строки 9–14

```
11 Вызывает MeshDecription.Empty()
12 Объявляет — FStaticMeshAttributes Attributes(MeshDecription);
13 Вызывает Attributes.Register()
```

<a id="sym-177962"></a>

## ProxyLOD::MixedPolyMeshToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 17 · function

```
void ProxyLOD::MixedPolyMeshToRawMesh(const FMixedPolyMesh & SimpleMesh,FMeshDescription & DstRawMesh)
```

AST с фрагментами · строки 17–130

```
19 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::MixedPolyMeshToRawMesh)
21 Вызывает ResetStaticMeshDescription(DstRawMesh)
23 Объявляет — FStaticMeshAttributes Attributes(DstRawMesh);
24 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
25 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
26 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
27 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
28 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
29 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
30 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
31 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
34 Объявляет — const uint32 DstNumVerts = SimpleMesh.Points.size();
36 Объявляет — const uint32 NumQuads = SimpleMesh.Quads.size();
39 Объявляет — const uint32 DstNumTris = 2 * NumQuads + SimpleMesh.Triangles.size();
42 Объявляет — const uint32 DstNumIndexes = 3 * DstNumTris;
44 Если (VertexInstanceUVs.GetNumChannels() < 1)
46   Вызывает VertexInstanceUVs.SetNumChannels(1)
49 Объявляет — FPolygonGroupID PolygonGroupID = INDEX_NONE;
50 Если (DstRawMesh.PolygonGroups().Num() == 0)
52   Записывает в PolygonGroupID значение DstRawMesh.CreatePolygonGroup()
53   Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FString::Printf(TEXT("ProxyLOD_Material_%d"), FMath::Rand()))
55 Иначе
57   Записывает в PolygonGroupID значение DstRawMesh.PolygonGroups().GetFirstValidID()
61 Объявляет — TMap<int32, FVertexID> VertexIDMap;
62 Вызывает VertexIDMap.Reserve(DstNumVerts)
64 Цикл — for (uint32 i = 0, I = DstNumVerts; i < I; ++i)
66   Объявляет — const openvdb::Vec3s& Vertex = SimpleMesh.Points[i];
67   Объявляет — const FVertexID NewVertexID = DstRawMesh.CreateVertex();
68   Записывает в VertexPositions[NewVertexID] значение FVector3f(Vertex[0], Vertex[1], Vertex[2])
69   Вызывает VertexIDMap.Add(i, NewVertexID)
74 Объявляет — auto CreateTriangle = [&DstRawMesh, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses](FVertexID TriangleIndex[3]) { TArray<FVertexInstanceID> VertexInstanceIDs; VertexInstanceIDs.SetNum(3); for (int32 Corner = 0; Corner < 3; ++Corner) { VertexInstanceIDs[Corner] = DstRawMesh.CreateVertexInstance(TriangleIndex[Corner]); VertexInstanceTangents[VertexInstanceIDs[Corner]] = FVector3f(1, 0, 0); VertexInstanceNormals[VertexInstanceIDs[Corner]] = FVector3f(0, 0, 1); VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] = GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal()); VertexInstanceColors[VertexInstanceIDs[Corner]] = FVector4f(0.0f); VertexInstanceUVs.Set(VertexInstanceIDs[Corner], 0, FVector2f(0.0f, 0.0f)); } // Insert a polygon into the mesh DstRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs); };
95 Цикл — for (uint32 q = 0, Q = NumQuads; q < Q; ++q)
97   Объявляет — const openvdb::Vec4I& Quad = SimpleMesh.Quads[q];
99   Объявляет — bool bClockWiseTriangle = true;
100   Ветка препроцессора — #if (PROXYLOD_CLOCKWISE_TRIANGLES != 1)
101     Записывает в bClockWiseTriangle значение false
103   Объявляет — FVertexID VertexIndexes[3];
104   Записывает в VertexIndexes[0] значение VertexIDMap[Quad[0]]
105   Записывает в VertexIndexes[1] значение bClockWiseTriangle ? VertexIDMap[Quad[1]] : VertexIDMap[Quad[3]]
106   Записывает в VertexIndexes[2] значение VertexIDMap[Quad[2]]
107   Вызывает CreateTriangle(VertexIndexes)
108   Записывает в VertexIndexes[0] значение VertexIDMap[Quad[2]]
109   Записывает в VertexIndexes[1] значение bClockWiseTriangle ? VertexIDMap[Quad[3]] : VertexIDMap[Quad[1]]
110   Записывает в VertexIndexes[2] значение VertexIDMap[Quad[0]]
111   Вызывает CreateTriangle(VertexIndexes)
115 Объявляет — uint32 IndexStop = SimpleMesh.Triangles.size();
116 Цикл — for (uint32 t = 0, T = IndexStop; t < T; ++t)
118   Объявляет — const openvdb::Vec3I& Tri = SimpleMesh.Triangles[t];
119   Объявляет — bool bClockWiseTriangle = true;
120   Ветка препроцессора — #if (PROXYLOD_CLOCKWISE_TRIANGLES != 1)
121     Записывает в bClockWiseTriangle значение false
123   Объявляет — FVertexID VertexIndexes[3];
124   Записывает в VertexIndexes[0] значение bClockWiseTriangle ? VertexIDMap[Tri[0]] : VertexIDMap[Tri[2]]
125   Записывает в VertexIndexes[1] значение VertexIDMap[Tri[1]]
126   Записывает в VertexIndexes[2] значение bClockWiseTriangle ? VertexIDMap[Tri[2]] : VertexIDMap[Tri[0]]
127   Вызывает CreateTriangle(VertexIndexes)
```

<a id="sym-177963"></a>

## ProxyLOD::MixedPolyMeshToRawMesh::__anon337a1c960102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 75 · function

```
ProxyLOD::MixedPolyMeshToRawMesh::__anon337a1c960102(FVertexID TriangleIndex[3])
```

Лямбда AST · строки 75–92

```
74 Захват лямбды — [&DstRawMesh, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses]
76 Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
77 Вызывает VertexInstanceIDs.SetNum(3)
78 Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
80   Записывает в VertexInstanceIDs[Corner] значение DstRawMesh.CreateVertexInstance(TriangleIndex[Corner])
81   Записывает в VertexInstanceTangents[VertexInstanceIDs[Corner]] значение FVector3f(1, 0, 0)
82   Записывает в VertexInstanceNormals[VertexInstanceIDs[Corner]] значение FVector3f(0, 0, 1)
83   Записывает в VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] значение GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal())
86   Записывает в VertexInstanceColors[VertexInstanceIDs[Corner]] значение FVector4f(0.0f)
87   Вызывает VertexInstanceUVs.Set(VertexInstanceIDs[Corner], 0, FVector2f(0.0f, 0.0f))
91 Вызывает DstRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs)
```

<a id="sym-177964"></a>

## ProxyLOD::AOSMeshToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 133 · function

```
void ProxyLOD::AOSMeshToRawMesh(const FAOSMesh & AOSMesh,FMeshDescription & OutRawMesh)
```

AST · строки 133–222

```
136 Вызывает ResetStaticMeshDescription(OutRawMesh)
138 Объявляет — FStaticMeshAttributes Attributes(OutRawMesh);
139 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
140 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
141 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
142 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
143 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
144 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
145 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
146 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
148 Объявляет — const uint32 DstNumPositions = AOSMesh.GetNumVertexes();
149 Объявляет — const uint32 DstNumIndexes = AOSMesh.GetNumIndexes();
151 Если (VertexInstanceUVs.GetNumChannels() < 1)
153   Вызывает VertexInstanceUVs.SetNumChannels(1)
156 Объявляет — FPolygonGroupID PolygonGroupID = INDEX_NONE;
157 Если (OutRawMesh.PolygonGroups().Num() == 0)
159   Записывает в PolygonGroupID значение OutRawMesh.CreatePolygonGroup()
160   Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FString::Printf(TEXT("ProxyLOD_Material_%d"), FMath::Rand()))
162 Иначе
164   Записывает в PolygonGroupID значение OutRawMesh.PolygonGroups().GetFirstValidID()
167 Вызывает checkSlow(DstNumIndexes % 3 == 0)
169 Объявляет — TMap<int32, FVertexID> VertexIDMap;
170 Вызывает VertexIDMap.Reserve(DstNumPositions)
172 Объявляет — const auto& AOSVertexes = AOSMesh.Vertexes;
173 Цикл — for (uint32 i = 0, I = DstNumPositions; i < I; ++i)
175   Объявляет — const FVector3f& Position = AOSVertexes[i].GetPos();
176   Объявляет — const FVertexID NewVertexID = OutRawMesh.CreateVertex();
177   Записывает в VertexPositions[NewVertexID] значение Position
178   Вызывает VertexIDMap.Add(i, NewVertexID)
181 Вызывает checkSlow(VertexPositions.GetNumElements() == DstNumPositions)
184 Объявляет — const uint32* AOSIndexes = AOSMesh.Indexes;
187 Объявляет — auto CreateTriangle = [&OutRawMesh, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses](const FVertexID TriangleIndex[3], const FVector3f Normals[3]) { TArray<FVertexInstanceID> VertexInstanceIDs; VertexInstanceIDs.SetNum(3); for (int32 Corner = 0; Corner < 3; ++Corner) { VertexInstanceIDs[Corner] = OutRawMesh.CreateVertexInstance(TriangleIndex[Corner]); VertexInstanceTangents[VertexInstanceIDs[Corner]] = FVector3f(1, 0, 0); VertexInstanceNormals[VertexInstanceIDs[Corner]] = Normals[Corner]; VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] = GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal()); VertexInstanceColors[VertexInstanceIDs[Corner]] = FVector4f(1.0f); VertexInstanceUVs.Set(VertexInstanceIDs[Corner], 0, FVector2f(0.0f, 0.0f)); } // Insert a polygon into the mesh OutRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs); };
208 Объявляет — uint32 IndexStop = DstNumIndexes/3;
209 Цикл — for (uint32 t = 0, T = IndexStop; t < T; ++t)
211   Объявляет — FVertexID VertexIndexes[3];
212   Объявляет — FVector3f Normals[3];
213   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
215     Записывает в VertexIndexes[Corner] значение VertexIDMap[AOSIndexes[(t*3) + Corner]]
216     Объявляет — const auto& AOSVertex = AOSMesh.Vertexes[AOSIndexes[(t*3) + Corner]];
217     Записывает в Normals[Corner] значение AOSVertex.Normal
219   Вызывает CreateTriangle(VertexIndexes, Normals)
```

<a id="sym-177965"></a>

## ProxyLOD::AOSMeshToRawMesh::__anon337a1c960202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 188 · function

```
ProxyLOD::AOSMeshToRawMesh::__anon337a1c960202(const FVertexID TriangleIndex[3], const FVector3f Normals[3])
```

Лямбда AST · строки 188–205

```
187 Захват лямбды — [&OutRawMesh, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses]
189 Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
190 Вызывает VertexInstanceIDs.SetNum(3)
191 Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
193   Записывает в VertexInstanceIDs[Corner] значение OutRawMesh.CreateVertexInstance(TriangleIndex[Corner])
194   Записывает в VertexInstanceTangents[VertexInstanceIDs[Corner]] значение FVector3f(1, 0, 0)
195   Записывает в VertexInstanceNormals[VertexInstanceIDs[Corner]] значение Normals[Corner]
196   Записывает в VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] значение GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal())
199   Записывает в VertexInstanceColors[VertexInstanceIDs[Corner]] значение FVector4f(1.0f)
200   Вызывает VertexInstanceUVs.Set(VertexInstanceIDs[Corner], 0, FVector2f(0.0f, 0.0f))
204 Вызывает OutRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs)
```

<a id="sym-177966"></a>

## ProxyLOD::VertexDataMeshToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 225 · function

```
void ProxyLOD::VertexDataMeshToRawMesh(const FVertexDataMesh & SrcVertexDataMesh,FMeshDescription & OutRawMesh)
```

AST · строки 225–361

```
227 Вызывает ResetStaticMeshDescription(OutRawMesh)
229 Объявляет — FStaticMeshAttributes Attributes(OutRawMesh);
230 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
231 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
232 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
233 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
234 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
235 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
236 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
237 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
239 Объявляет — const uint32 DstNumPositions = SrcVertexDataMesh.Points.Num();
240 Объявляет — const uint32 DstNumIndexes = SrcVertexDataMesh.Indices.Num();
241 Объявляет — const uint32 SrcNumTriangles = DstNumIndexes / 3;
243 Объявляет — FPolygonGroupID PolygonGroupID = INDEX_NONE;
244 Если (OutRawMesh.PolygonGroups().Num() == 0)
246   Записывает в PolygonGroupID значение OutRawMesh.CreatePolygonGroup()
247   Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FString::Printf(TEXT("ProxyLOD_Material_%d"), FMath::Rand()))
249 Иначе
251   Записывает в PolygonGroupID значение OutRawMesh.PolygonGroups().GetFirstValidID()
254 Вызывает checkSlow(DstNumIndexes % 3 == 0)
256 Объявляет — TMap<int32, FVertexID> VertexIDMap;
257 Вызывает VertexIDMap.Reserve(DstNumPositions)
259 Объявляет — const TArray<FVector3f>& SrcPositions = SrcVertexDataMesh.Points;
261 Цикл — for (uint32 i = 0, I = DstNumPositions; i < I; ++i)
263   Объявляет — const FVector3f& Position = SrcPositions[i];
264   Объявляет — const FVertexID NewVertexID = OutRawMesh.CreateVertex();
265   Записывает в VertexPositions[NewVertexID] значение Position
266   Вызывает VertexIDMap.Add(i, NewVertexID)
269 Вызывает checkSlow(VertexPositions.GetNumElements() == DstNumPositions)
272 Объявляет — const bool bSrcHasTangentSpace = SrcVertexDataMesh.Tangent.Num() != 0 && SrcVertexDataMesh.BiTangent.Num() != 0 && SrcVertexDataMesh.Normal.Num() != 0;
275 Объявляет — auto CreateTriangle = [&OutRawMesh, &SrcVertexDataMesh, bSrcHasTangentSpace, &VertexIDMap, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses](const uint32 TriangleIndices[3]) { int32 TriangleIndex = TriangleIndices[0] / 3; FVertexID VertexIndexes[3]; TArray<FVertexInstanceID> VertexInstanceIDs; VertexInstanceIDs.SetNum(3); for (int32 Corner = 0; Corner < 3; ++Corner) { int32 SrcIndex = SrcVertexDataMesh.Indices[TriangleIndices[Corner]]; VertexIndexes[Corner] = VertexIDMap[SrcIndex]; VertexInstanceIDs[Corner] = OutRawMesh.CreateVertexInstance(VertexIndexes[Corner]); //Tangents if (bSrcHasTangentSpace) { FVector3f Tangent = SrcVertexDataMesh.Tangent[SrcIndex]; FVector3f BiTangent = SrcVertexDataMesh.BiTangent[SrcIndex]; FVector3f Normal = SrcVertexDataMesh.Normal[SrcIndex]; VertexInstanceTangents[VertexInstanceIDs[Corner]] = Tangent; VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] = GetBasisDeterminantSign((FVector)Tangent, (FVector)BiTangent, (FVector)Normal); VertexInstanceNormals[VertexInstanceIDs[Corner]] = Normal; } else { VertexInstanceTangents[VertexInstanceIDs[Corner]] = FVector3f(1, 0, 0); VertexInstanceNormals[VertexInstanceIDs[Corner]] = FVector3f(0, 0, 1); VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] = GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal()); } //Color if (SrcVertexDataMesh.FaceColors.Num() == 0) { VertexInstanceColors[VertexInstanceIDs[Corner]] = FVector4f(1.0f); } else { VertexInstanceColors[VertexInstanceIDs[Corner]] = FVector4f(FLinearColor(SrcVertexDataMesh.FaceColors[TriangleIndex])); } //UVs if (SrcVertexDataMesh.UVs.Num() == 0) { VertexInstanceUVs.Set(VertexInstanceIDs[Corner], FVector2f(0.0f, 0.0f)); } else { VertexInstanceUVs.Set(VertexInstanceIDs[Corner], SrcVertexDataMesh.UVs[SrcIndex]); } } // Insert a polygon into the mesh OutRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs); };
334 Объявляет — uint32 RangeStop = DstNumIndexes / 3;
335 Цикл — for (uint32 i = 0, I = RangeStop; i < I; ++i)
337   Объявляет — uint32 SrcIndexes[3];
338   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
340     Записывает в SrcIndexes[Corner] значение (i * 3) + Corner
342   Вызывает CreateTriangle(SrcIndexes)
345 Вызывает checkSlow(OutRawMesh.VertexInstances().Num() == DstNumIndexes)
349 Объявляет — TArray<uint32> FaceSmoothingMasks;
350 Вызывает FaceSmoothingMasks.AddZeroed(SrcNumTriangles)
352 Если (SrcVertexDataMesh.FacePartition.Num() != 0)
354   Цикл — for (uint32 FaceIndex = 0; FaceIndex < SrcNumTriangles; ++FaceIndex)
356     Записывает в FaceSmoothingMasks[FaceIndex] значение (1 << (SrcVertexDataMesh.FacePartition[FaceIndex] % 32))
360 Вызывает FStaticMeshOperations::ConvertSmoothGroupToHardEdges(FaceSmoothingMasks, OutRawMesh)
```

<a id="sym-177967"></a>

## ProxyLOD::VertexDataMeshToRawMesh::__anon337a1c960302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 276 · function

```
ProxyLOD::VertexDataMeshToRawMesh::__anon337a1c960302(const uint32 TriangleIndices[3])
```

Лямбда AST · строки 276–331

```
275 Захват лямбды — [&OutRawMesh, &SrcVertexDataMesh, bSrcHasTangentSpace, &VertexIDMap, PolygonGroupID, &VertexInstanceNormals, &VertexInstanceTangents, &VertexInstanceBinormalSigns, &VertexInstanceColors, &VertexInstanceUVs, &EdgeHardnesses]
277 Объявляет — int32 TriangleIndex = TriangleIndices[0] / 3;
279 Объявляет — FVertexID VertexIndexes[3];
280 Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
281 Вызывает VertexInstanceIDs.SetNum(3)
282 Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
284   Объявляет — int32 SrcIndex = SrcVertexDataMesh.Indices[TriangleIndices[Corner]];
286   Записывает в VertexIndexes[Corner] значение VertexIDMap[SrcIndex]
287   Записывает в VertexInstanceIDs[Corner] значение OutRawMesh.CreateVertexInstance(VertexIndexes[Corner])
290   Если (bSrcHasTangentSpace)
292     Объявляет — FVector3f Tangent = SrcVertexDataMesh.Tangent[SrcIndex];
293     Объявляет — FVector3f BiTangent = SrcVertexDataMesh.BiTangent[SrcIndex];
294     Объявляет — FVector3f Normal = SrcVertexDataMesh.Normal[SrcIndex];
295     Записывает в VertexInstanceTangents[VertexInstanceIDs[Corner]] значение Tangent
296     Записывает в VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] значение GetBasisDeterminantSign((FVector)Tangent, (FVector)BiTangent, (FVector)Normal)
297     Записывает в VertexInstanceNormals[VertexInstanceIDs[Corner]] значение Normal
299   Иначе
301     Записывает в VertexInstanceTangents[VertexInstanceIDs[Corner]] значение FVector3f(1, 0, 0)
302     Записывает в VertexInstanceNormals[VertexInstanceIDs[Corner]] значение FVector3f(0, 0, 1)
303     Записывает в VertexInstanceBinormalSigns[VertexInstanceIDs[Corner]] значение GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceIDs[Corner]].GetSafeNormal(), (FVector)(VertexInstanceNormals[VertexInstanceIDs[Corner]] ^ VertexInstanceTangents[VertexInstanceIDs[Corner]]).GetSafeNormal(), (FVector)VertexInstanceNormals[VertexInstanceIDs[Corner]].GetSafeNormal())
309   Если (SrcVertexDataMesh.FaceColors.Num() == 0)
311     Записывает в VertexInstanceColors[VertexInstanceIDs[Corner]] значение FVector4f(1.0f)
313   Иначе
315     Записывает в VertexInstanceColors[VertexInstanceIDs[Corner]] значение FVector4f(FLinearColor(SrcVertexDataMesh.FaceColors[TriangleIndex]))
319   Если (SrcVertexDataMesh.UVs.Num() == 0)
321     Вызывает VertexInstanceUVs.Set(VertexInstanceIDs[Corner], FVector2f(0.0f, 0.0f))
323   Иначе
325     Вызывает VertexInstanceUVs.Set(VertexInstanceIDs[Corner], SrcVertexDataMesh.UVs[SrcIndex])
330 Вызывает OutRawMesh.CreatePolygon(PolygonGroupID, VertexInstanceIDs)
```

<a id="sym-177968"></a>

## ProxyLOD::RawMeshToVertexDataMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 368 · function

```
void ProxyLOD::RawMeshToVertexDataMesh(const FMeshDescription & SrcRawMesh,FVertexDataMesh & DstVertexDataMesh)
```

AST · строки 368–463

```
370 Объявляет — FStaticMeshConstAttributes Attributes(SrcRawMesh);
371 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
372 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
373 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
374 Объявляет — TVertexInstanceAttributesConstRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
375 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
378 Объявляет — const uint32 DstNumPositions = SrcRawMesh.Vertices().Num();
380 Объявляет — uint32 DstNumIndexes = SrcRawMesh.Triangles().Num() * 3;
383 Объявляет — TMap<FVertexID, uint32> VertexIDToDstVertexIndex;
384 Вызывает VertexIDToDstVertexIndex.Reserve(SrcRawMesh.Vertices().Num())
387 Вызывает ResizeArray(DstVertexDataMesh.Points, DstNumPositions)
388 Объявляет — uint32 VertexCount = 0;
389 Перебор — for (const FVertexID& VertexID : SrcRawMesh.Vertices().GetElementIDs())
391   Записывает в DstVertexDataMesh.Points[VertexCount] значение VertexPositions[VertexID]
392   Вызывает VertexIDToDstVertexIndex.Add(VertexID, VertexCount)
393   Операция — VertexCount++
398 Объявляет — uint32 VertexInstanceCount = 0;
399 Объявляет — TArray<uint32>& DstIndices = DstVertexDataMesh.Indices;
400 Вызывает ResizeArray(DstIndices, DstNumIndexes)
402 Объявляет — TArray<FVector3f>& DstTangentArray = DstVertexDataMesh.Tangent;
403 Вызывает ResizeArray(DstTangentArray, DstNumPositions)
405 Объявляет — TArray<FVector3f>& DstBiTangentArray = DstVertexDataMesh.BiTangent;
406 Вызывает ResizeArray(DstBiTangentArray, DstNumPositions)
408 Объявляет — TArray<FVector3f>& DstNormalArray = DstVertexDataMesh.Normal;
409 Вызывает ResizeArray(DstNormalArray, DstNumPositions)
411 Объявляет — TArray<FVector2f>& DstUVs = DstVertexDataMesh.UVs;
412 Вызывает ResizeArray(DstUVs, DstNumPositions)
415 Перебор — for (const FTriangleID TriangleID : SrcRawMesh.Triangles().GetElementIDs())
417   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
419     Объявляет — const FVertexInstanceID& VertexInstanceID = SrcRawMesh.GetTriangleVertexInstance(TriangleID, Corner);
420     Записывает в DstIndices[VertexInstanceCount] значение VertexIDToDstVertexIndex[SrcRawMesh.GetVertexInstanceVertex(VertexInstanceID)]
425     Записывает в DstTangentArray[DstIndices[VertexInstanceCount]] значение VertexInstanceTangents[VertexInstanceID]
426     Записывает в DstBiTangentArray[DstIndices[VertexInstanceCount]] значение FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceID], VertexInstanceTangents[VertexInstanceID]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceID]
427     Записывает в DstNormalArray[DstIndices[VertexInstanceCount]] значение VertexInstanceNormals[VertexInstanceID]
432     Если (VertexInstanceUVs.GetNumChannels() == 0)
434       Записывает в DstUVs[DstIndices[VertexInstanceCount]] значение FVector2f(0.0f, 0.0f)
436     Иначе
438       Записывает в DstUVs[DstIndices[VertexInstanceCount]] значение VertexInstanceUVs.Get(VertexInstanceID, 0)
441     Операция — VertexInstanceCount++
445 Объявляет — int32 NumTriangles = VertexInstanceCount / 3;
446 Объявляет — TArray<uint32> FaceSmoothingMasks;
447 Вызывает FaceSmoothingMasks.AddZeroed(NumTriangles)
449 Вызывает FStaticMeshOperations::ConvertHardEdgesToSmoothGroup(SrcRawMesh, FaceSmoothingMasks)
451 Объявляет — TArray<uint32>& DstFacePartition = DstVertexDataMesh.FacePartition;
452 Вызывает ResizeArray(DstFacePartition, NumTriangles)
454 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumTriangles; ++FaceIndex)
456   Записывает в DstFacePartition[FaceIndex] значение 0
457   Цикл — for (int32 BitIndex = 0; BitIndex < 32; ++BitIndex)
459     Объявляет — uint32 BitMask = FMath::Pow(2.f, BitIndex);
460     Обновляет DstFacePartition[FaceIndex] операцией += с ((FaceSmoothingMasks[FaceIndex] & BitMask) > 0)
```

<a id="sym-177969"></a>

## CopyIndexAndPos

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 469 · function

```
void CopyIndexAndPos(const TAOSMesh<AOSVertexType> & AOSMesh,FVertexDataMesh & VertexDataMesh)
```

AST · строки 469–514

```
472 Объявляет — const uint32 DstNumPositions = AOSMesh.GetNumVertexes();
473 Объявляет — const uint32 DstNumIndexes = AOSMesh.GetNumIndexes();
475 Вызывает checkSlow(DstNumIndexes % 3 == 0)
477 Объявляет — TArray<uint32>& WedgeIndices = VertexDataMesh.Indices;
478 Вызывает ResizeArray(VertexDataMesh.Points, DstNumPositions)
479 Вызывает ResizeArray(WedgeIndices, DstNumIndexes)
484 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumPositions), [&VertexDataMesh, &AOSMesh](const ProxyLOD::FUIntRange& Range) { FVector3f* Points = VertexDataMesh.Points.GetData(); for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { const FVector3f& Position = AOSMesh.Vertexes[i].GetPos(); Points[i] = Position; } } )
501 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumIndexes), [&AOSMesh, &WedgeIndices](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { WedgeIndices[i] = AOSMesh.Indexes[i]; } } )
511 Вызывает checkSlow(WedgeIndices.Num() == DstNumIndexes)
```

<a id="sym-177970"></a>

## CopyIndexAndPos::__anon337a1c960402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 486 · function

```
CopyIndexAndPos::__anon337a1c960402(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 486–493

```
485 Захват лямбды — [&VertexDataMesh, &AOSMesh]
487 Объявляет — FVector3f* Points = VertexDataMesh.Points.GetData();
488 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
490   Объявляет — const FVector3f& Position = AOSMesh.Vertexes[i].GetPos();
491   Записывает в Points[i] значение Position
```

<a id="sym-177971"></a>

## CopyIndexAndPos::__anon337a1c960502

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 503 · function

```
CopyIndexAndPos::__anon337a1c960502(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 503–508

```
502 Захват лямбды — [&AOSMesh, &WedgeIndices]
504 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
506   Записывает в WedgeIndices[i] значение AOSMesh.Indexes[i]
```

<a id="sym-177972"></a>

## CopyNormals

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 517 · function

```
void CopyNormals(const TAOSMesh<AOSVertexType> & AOSMesh,FVertexDataMesh & VertexDataMesh)
```

AST · строки 517–544

```
522 Объявляет — const uint32 DstNumPositions = AOSMesh.GetNumVertexes();
524 Вызывает checkSlow(AOSMesh.GetNumIndexes() % 3 == 0)
526 Объявляет — TArray<FVector3f>& NormalArray = VertexDataMesh.Normal;
527 Вызывает ResizeArray(NormalArray, DstNumPositions)
533 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumPositions), [&AOSMesh, &NormalArray](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { const auto& AOSVertex = AOSMesh.Vertexes[i]; NormalArray[i] = AOSVertex.Normal; } } )
```

<a id="sym-177973"></a>

## CopyNormals::__anon337a1c960602

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 535 · function

```
CopyNormals::__anon337a1c960602(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 535–541

```
534 Захват лямбды — [&AOSMesh, &NormalArray]
536 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
538   Объявляет — const auto& AOSVertex = AOSMesh.Vertexes[i];
539   Записывает в NormalArray[i] значение AOSVertex.Normal
```

<a id="sym-177974"></a>

## AOSMeshToVertexDataMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 549 · function

```
void AOSMeshToVertexDataMesh(const TAOSMesh<AOSVertexType> & AOSMesh,FVertexDataMesh & VertexDataMesh)
```

AST с фрагментами · строки 549–563

```
551 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AOSMeshToVertexDataMesh)
555 Вызывает CopyIndexAndPos(AOSMesh, VertexDataMesh)
558 Вызывает ProxyLOD::AddDefaultTangentSpace(VertexDataMesh)
562 Вызывает CopyNormals(AOSMesh, VertexDataMesh)
```

<a id="sym-177975"></a>

## AOSMeshToVertexDataMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 568 · function

```
void AOSMeshToVertexDataMesh(const TAOSMesh<FPositionOnlyVertex> & AOSMesh,FVertexDataMesh & VertexDataMesh)
```

AST · строки 568–578

```
573 Вызывает CopyIndexAndPos(AOSMesh, VertexDataMesh)
577 Вызывает ProxyLOD::AddDefaultTangentSpace(VertexDataMesh)
```

<a id="sym-177976"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 581 · function

```
void ProxyLOD::ConvertMesh(const FAOSMesh & InMesh,FVertexDataMesh & OutMesh)
```

Передаёт управление AOSMeshToVertexDataMesh с аргументами InMesh, OutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает AOSMeshToVertexDataMesh(InMesh, OutMesh)
```

<a id="sym-177977"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 587 · function

```
void ProxyLOD::ConvertMesh(const FAOSMesh & InMesh,FMeshDescription & OutMesh)
```

Передаёт управление AOSMeshToRawMesh с аргументами InMesh, OutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает AOSMeshToRawMesh(InMesh, OutMesh)
```

<a id="sym-177978"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 592 · function

```
void ProxyLOD::ConvertMesh(const FVertexDataMesh & InMesh,FMeshDescription & OutMesh)
```

Передаёт управление VertexDataMeshToRawMesh с аргументами InMesh, OutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает VertexDataMeshToRawMesh(InMesh, OutMesh)
```

<a id="sym-177979"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.cpp, строка 597 · function

```
void ProxyLOD::ConvertMesh(const FMeshDescription & InMesh,FVertexDataMesh & OutMesh)
```

Передаёт управление RawMeshToVertexDataMesh с аргументами InMesh, OutMesh. Сам вызов записан как отдельная инструкция.

AST · строки 597–600

```
599 Вызывает RawMeshToVertexDataMesh(InMesh, OutMesh)
```

<a id="sym-177980"></a>

## ProxyLOD::MixedPolyMeshToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 31 · prototype

```
void ProxyLOD::MixedPolyMeshToRawMesh(const FMixedPolyMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177962)

Комментарий исходника

```
Convert a mixed triangle and quad mesh to a triangle mesh type by splitting quads.
No new vertices are created.

NB: Default valued attributes are added to the resulting mesh, e.g. tangent space, colors, etc

@param InMesh   Mesh with a mixture of quads and triangles.
@param OutMesh  Triangle Mesh.
```

<a id="sym-177981"></a>

## ProxyLOD::MixedPolyMeshToAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 45 · prototype

```
void ProxyLOD::MixedPolyMeshToAOSMesh(const FMixedPolyMesh & InMesh,TAOSMesh<T> & OutMesh,const bool bClockWise=true)
```

[Разбор связанной реализации](symbols-0178.md#sym-177990)

Комментарий исходника

```
Convert a mixed triangle and quad mesh to a triangle mesh type by splitting quads.
No new vertices are created.

NB: This does not attempt to add any additional attributes to the result.  Will
    need to separately compute vertex normals if desired.

@param InMesh   Mesh with a mixture of quads and triangles.
@param OutMesh  Triangle Mesh.
@param bClockWise how to order the verts in a triangle
```

<a id="sym-177982"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 59 · prototype

```
void ProxyLOD::ConvertMesh(const FAOSMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177977)

Комментарий исходника

```
Common interface to convert between various triangle-based mesh types.

The conversions will maintain geometry and connectivity, but different mesh types support
different attribute types and possibly different frequenceies even when the same attribute types
exist on both mesh types ( e.g. FMeshDescription has per-wedge data while FVertexDataMesh has per-vertex attributes).

@param InMesh   Source Mesh to convert.
@param OutMesh  The result of the mesh conversion.  Any data already stored in OutMesh will be lost.
```

<a id="sym-177983"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 60 · prototype

```
void ProxyLOD::ConvertMesh(const FAOSMesh & InMesh,FVertexDataMesh & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177976)

<a id="sym-177984"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 61 · prototype

```
void ProxyLOD::ConvertMesh(const FVertexDataMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177978)

<a id="sym-177985"></a>

## ProxyLOD::ConvertMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 62 · prototype

```
void ProxyLOD::ConvertMesh(const FMeshDescription & InMesh,FVertexDataMesh & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177979)

<a id="sym-177986"></a>

## ProxyLOD::AOSMeshToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 75 · prototype

```
void ProxyLOD::AOSMeshToRawMesh(const FAOSMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177964)

Комментарий исходника

```
Convert the simplifier-friendly array-of-structs mesh to a struct of arrays FMeshDescription.

NB: This copies the AOSVertex normal to the wedge FMeshDescription::Tangentz.
    But additional FMeshDescription attributes, including tangent/bitangent are given default values.

@param InMesh   Source Mesh to convert.
@param OutMesh  The result of the mesh conversion.  Any data already stored in OutMesh will be lost.
```

<a id="sym-177987"></a>

## ProxyLOD::VertexDataMeshToRawMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 87 · prototype

```
void ProxyLOD::VertexDataMeshToRawMesh(const FVertexDataMesh & InMesh,FMeshDescription & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177966)

Комментарий исходника

```
Convert the uv-generation-friendly vertex data mesh to a struct of arrays FMeshDescription.
In addition to connectivity and vertex locations, this also transfers tangent space
and UVs.

@param InMesh   Source Mesh to convert.
@param OutMesh  The result of the mesh conversion.  Any data already stored in OutMesh will be lost.
```

<a id="sym-177988"></a>

## ProxyLOD::RawMeshToVertexDataMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 98 · prototype

```
void ProxyLOD::RawMeshToVertexDataMesh(const FMeshDescription & InMesh,FVertexDataMesh & OutMesh)
```

[Разбор связанной реализации](symbols-0178.md#sym-177968)

Комментарий исходника

```
Converts a FMeshDescription to a  uv-generation-friendly vertex data mesh.  This is potentially has some loss since the 
raw mesh is nominally a per-index data structure and the vertex data mesh is a per-vertex structure.
In addition, this only transfers the first texture coordinate and ignores material ids and vertex colors.

@param InMesh   Source Mesh to convert.
@param OutMesh  The result of the mesh conversion.  Any data already stored in OutMesh will be lost.
```

<a id="sym-177989"></a>

## ComputeNormal

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 107 · function

```
FVector3f ComputeNormal(const FVector3f (& Tri)[3])
```

AST · строки 107–117

```
110 Объявляет — FVector3f N = FVector3f::CrossProduct(Tri[1] - Tri[0], Tri[2] - Tri[0]);
111 Вызывает N.Normalize()
112 Ветка препроцессора — #if (PROXYLOD_CLOCKWISE_TRIANGLES == 1)
113   Возвращает -N
114   Ветка препроцессора — #else
115     Возвращает N
```

<a id="sym-177990"></a>

## ProxyLOD::MixedPolyMeshToAOSMesh

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 121 · function

```
void ProxyLOD::MixedPolyMeshToAOSMesh(const FMixedPolyMesh & MixedPolyMesh,TAOSMesh<T> & DstAOSMesh,bool bClockWise)
```

AST · строки 121–222

```
125 Объявляет — const uint32 DstNumVerts = MixedPolyMesh.Points.size();
127 Объявляет — const uint32 NumQuads = MixedPolyMesh.Quads.size();
130 Объявляет — const uint32 DstNumTris = 2 * NumQuads + MixedPolyMesh.Triangles.size();
133 Объявляет — const uint32 DstNumIndexes = 3 * DstNumTris;
137 Вызывает DstAOSMesh.Resize(DstNumVerts, DstNumTris)
143 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, DstNumVerts), [&MixedPolyMesh, &DstAOSMesh](const ProxyLOD::FUIntRange& Range) { for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i) { const openvdb::Vec3s& Point = MixedPolyMesh.Points[i]; DstAOSMesh.Vertexes[i].Position = FVector3f(Point[0], Point[1], Point[2]); DstAOSMesh.Vertexes[i].MaterialIndex = 0; } })
161 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, NumQuads), [&MixedPolyMesh, &DstAOSMesh, bClockWise](const ProxyLOD::FUIntRange& Range) { uint32* Indices = DstAOSMesh.Indexes; for (uint32 q = Range.begin(), Q = Range.end(); q < Q; ++q) { const uint32 Offset = q * 6; const openvdb::Vec4I& Quad = MixedPolyMesh.Quads[q]; // add as two triangles if (bClockWise) { // first triangle Indices[Offset] = Quad[0]; Indices[Offset + 1] = Quad[1]; Indices[Offset + 2] = Quad[2]; // second triangle Indices[Offset + 3] = Quad[2]; Indices[Offset + 4] = Quad[3]; Indices[Offset + 5] = Quad[0]; } else { // first triangle Indices[Offset] = Quad[0]; Indices[Offset + 1] = Quad[3]; Indices[Offset + 2] = Quad[2]; // second triangle Indices[Offset + 3] = Quad[2]; Indices[Offset + 4] = Quad[1]; Indices[Offset + 5] = Quad[0]; } } })
198 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FUIntRange(0, MixedPolyMesh.Triangles.size()), [&MixedPolyMesh, &DstAOSMesh, NumQuads, bClockWise](const ProxyLOD::FUIntRange& Range) { uint32* Indices = DstAOSMesh.Indexes; for (uint32 t = Range.begin(), EndT = Range.end(); t < EndT; ++t) { const uint32 Offset = NumQuads * 6 + t * 3; const openvdb::Vec3I& Tri = MixedPolyMesh.Triangles[t]; // add the triangle if (bClockWise) { Indices[Offset] = Tri[0]; Indices[Offset + 1] = Tri[1]; Indices[Offset + 2] = Tri[2]; } else { Indices[Offset] = Tri[2]; Indices[Offset + 1] = Tri[1]; Indices[Offset + 2] = Tri[0]; } } })
```

<a id="sym-177991"></a>

## ProxyLOD::MixedPolyMeshToAOSMesh::__anon330f283b0102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 145 · function

```
ProxyLOD::MixedPolyMeshToAOSMesh::__anon330f283b0102(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 145–152

```
144 Захват лямбды — [&MixedPolyMesh, &DstAOSMesh]
146 Цикл — for (uint32 i = Range.begin(), I = Range.end(); i < I; ++i)
148   Объявляет — const openvdb::Vec3s& Point = MixedPolyMesh.Points[i];
149   Записывает в DstAOSMesh.Vertexes[i].Position значение FVector3f(Point[0], Point[1], Point[2])
150   Записывает в DstAOSMesh.Vertexes[i].MaterialIndex значение 0
```

<a id="sym-177992"></a>

## ProxyLOD::MixedPolyMeshToAOSMesh::__anon330f283b0202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 163 · function

```
ProxyLOD::MixedPolyMeshToAOSMesh::__anon330f283b0202(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 163–195

```
162 Захват лямбды — [&MixedPolyMesh, &DstAOSMesh, bClockWise]
164 Объявляет — uint32* Indices = DstAOSMesh.Indexes;
165 Цикл — for (uint32 q = Range.begin(), Q = Range.end(); q < Q; ++q)
167   Объявляет — const uint32 Offset = q * 6;
168   Объявляет — const openvdb::Vec4I& Quad = MixedPolyMesh.Quads[q];
170   Если (bClockWise)
173     Записывает в Indices[Offset] значение Quad[0]
174     Записывает в Indices[Offset + 1] значение Quad[1]
175     Записывает в Indices[Offset + 2] значение Quad[2]
177     Записывает в Indices[Offset + 3] значение Quad[2]
178     Записывает в Indices[Offset + 4] значение Quad[3]
179     Записывает в Indices[Offset + 5] значение Quad[0]
181   Иначе
184     Записывает в Indices[Offset] значение Quad[0]
185     Записывает в Indices[Offset + 1] значение Quad[3]
186     Записывает в Indices[Offset + 2] значение Quad[2]
189     Записывает в Indices[Offset + 3] значение Quad[2]
190     Записывает в Indices[Offset + 4] значение Quad[1]
191     Записывает в Indices[Offset + 5] значение Quad[0]
```

<a id="sym-177993"></a>

## ProxyLOD::MixedPolyMeshToAOSMesh::__anon330f283b0302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshConvertUtils.h, строка 200 · function

```
ProxyLOD::MixedPolyMeshToAOSMesh::__anon330f283b0302(const ProxyLOD::FUIntRange& Range)
```

Лямбда AST · строки 200–220

```
199 Захват лямбды — [&MixedPolyMesh, &DstAOSMesh, NumQuads, bClockWise]
201 Объявляет — uint32* Indices = DstAOSMesh.Indexes;
202 Цикл — for (uint32 t = Range.begin(), EndT = Range.end(); t < EndT; ++t)
204   Объявляет — const uint32 Offset = NumQuads * 6 + t * 3;
205   Объявляет — const openvdb::Vec3I& Tri = MixedPolyMesh.Triangles[t];
207   Если (bClockWise)
209     Записывает в Indices[Offset] значение Tri[0]
210     Записывает в Indices[Offset + 1] значение Tri[1]
211     Записывает в Indices[Offset + 2] значение Tri[2]
213   Иначе
215     Записывает в Indices[Offset] значение Tri[2]
216     Записывает в Indices[Offset + 1] значение Tri[1]
217     Записывает в Indices[Offset + 2] значение Tri[0]
```

<a id="sym-177994"></a>

## ProxyLOD::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 16 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END bool ProxyLOD::GenerateUVs(const FTextureAtlasDesc & TextureAtlasDesc,const TArray<FVector3f> & VertexBuffer,const TArray<int32> & IndexBuffer,const TArray<int32> & AdjacencyBuffer,TFunction<bool (float)> & Callback,TArray<FVector2D> & UVVertexBuffer,TArray<int32> & UVIndexBuffer,TArray<int32> & VertexRemapArray,float & MaxStretch,int32 & NumCharts)
```

AST · строки 16–272

```
27 Объявляет — const int32 NumVerts = VertexBuffer.Num();
28 Объявляет — const int32 NumFaces = IndexBuffer.Num() / 3;
32 Объявляет — TArray<DirectX::XMFLOAT3> PosArray;
33 Вызывает PosArray.Empty(NumVerts)
34 Цикл — for (int32 i = 0; i < NumVerts; ++i)
36   Объявляет — const FVector3f& Vertex = VertexBuffer[i];
37   Вызывает PosArray.Emplace(DirectX::XMFLOAT3(Vertex.X, Vertex.Y, Vertex.Z))
40 Объявляет — TArray<uint32_t> Indices;
41 Вызывает Indices.Empty(3 * NumFaces)
42 Цикл — for (int32 i = 0, I = NumFaces * 3; i < I; ++i)
44   Вызывает Indices.Add(IndexBuffer[i])
47 Объявляет — TArray<uint32_t> AdjacencyArray;
48 Вызывает AdjacencyArray.Empty(3 * NumFaces)
49 Цикл — for (int32 i = 0, I = NumFaces * 3; i < I; ++i)
51   Вызывает AdjacencyArray.Add( static_cast<uint32_t>(AdjacencyBuffer[i]) )
59 Объявляет — HRESULT ValidateHR = DirectX::Validate(Indices.GetData(), NumFaces, NumVerts, AdjacencyArray.GetData(), DirectX::VALIDATE_DEFAULT, NULL);
60 Если (FAILED(ValidateHR))
62   Возвращает false
67 Объявляет — auto StatusCallBack = [&Callback](float percentComplete)->HRESULT { //return S_OK; return (Callback(percentComplete)) ? S_OK : S_FALSE; };
76 Объявляет — const size_t NumChartsIn = (size_t)NumCharts;
77 Объявляет — const float MaxStretchIn = MaxStretch;
79 Объявляет — const size_t Width = TextureAtlasDesc.Size.X;
80 Объявляет — const size_t Height = TextureAtlasDesc.Size.Y;
81 Объявляет — const float Gutter = TextureAtlasDesc.Gutter;
84 Объявляет — std::vector<float> IMTArray(NumFaces * 3);
86 Цикл — for (int32 f = 0; f < NumFaces; ++f)
88   Объявляет — int32 offset = 3 * f;
90   Записывает в IMTArray[offset + 0] значение 1.f
91   Записывает в IMTArray[offset + 1] значение 0.f
92   Записывает в IMTArray[offset + 2] значение 1.f
98 Объявляет — size_t NumChartsOut = 0;
99 Объявляет — float MaxStretchOut = 0.f;
102 Объявляет — std::vector<DirectX::UVAtlasVertex> VB;
103 Объявляет — std::vector<uint8> IB;
104 Объявляет — std::vector<uint32> RemapArray;
105 Объявляет — std::vector<uint32> FacePartitioning;
108 Объявляет — constexpr DXGI_FORMAT IndexFormat = DXGI_FORMAT_R32_UINT;
110 Объявляет — std::vector<uint32_t> vPartitionResultAdjacency;
112 Объявляет — HRESULT hr = DirectX::UVAtlasPartition(PosArray.GetData(), NumVerts, Indices.GetData(), IndexFormat, NumFaces, NumChartsIn, MaxStretchIn, AdjacencyArray.GetData(), NULL /*false adj*/, IMTArray.data() /*IMTArray*/, StatusCallBack, DirectX::UVATLAS_DEFAULT_CALLBACK_FREQUENCY, DirectX::UVATLAS_DEFAULT, VB, IB, &FacePartitioning, &RemapArray, vPartitionResultAdjacency, &MaxStretchOut, &NumChartsOut);
120 Если (hr != S_OK)
122   Возвращает false
125 Если (!ensure(vPartitionResultAdjacency.size() == 3 * NumFaces))
127   Возвращает false
136 Объявляет — std::vector<bool> bUsedFace(NumFaces, false);
138 Объявляет — std::vector<DirectX::UVAtlasVertex> NewVertexBuffer;
140 Операция — static_assert(IndexFormat == DXGI_FORMAT_R32_UINT);
141 Вызывает check(IB.size() % sizeof(uint32_t) == 0)
143 Объявляет — std::vector<uint32_t> IndexBufferU32;
144 Вызывает IndexBufferU32.resize(IB.size() / sizeof(uint32_t))
145 Вызывает FMemory::Memcpy(IndexBufferU32.data(), IB.data(), IndexBufferU32.size() * sizeof(uint32_t))
147 Объявляет — std::vector<uint32_t> NewIndexBufferU32;
148 Вызывает NewIndexBufferU32.resize(3 * NumFaces)
150 Объявляет — std::vector<uint32> NewRemapArray;
151 Вызывает NewRemapArray.resize(NumVerts, -1)
155 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; FaceIndex++)
157   Если (!bUsedFace[FaceIndex])
160     Записывает в bUsedFace[FaceIndex] значение true
162     Объявляет — std::vector<uint32_t> CurrentChartTriangles;
163     Вызывает CurrentChartTriangles.push_back(FaceIndex)
165     Объявляет — size_t ChartTriangleIndex = 0;
168     Цикл с условием — while (ChartTriangleIndex < CurrentChartTriangles.size())
170       Цикл — for (uint32_t TriEdgeIndex = 0; TriEdgeIndex < 3; TriEdgeIndex++)
172         Объявляет — const uint32_t TriangleAdjacencyIndex = 3 * CurrentChartTriangles[ChartTriangleIndex] + TriEdgeIndex;
173         Объявляет — const uint32_t AdjacentTriangleIndex = vPartitionResultAdjacency[TriangleAdjacencyIndex];
174         Если (AdjacentTriangleIndex != -1 && !bUsedFace[AdjacentTriangleIndex])
176           Вызывает CurrentChartTriangles.push_back(AdjacentTriangleIndex)
177           Записывает в bUsedFace[AdjacentTriangleIndex] значение true
180       Операция — ChartTriangleIndex++
184     Объявляет — const size_t ChartMinIndex = NewVertexBuffer.size();
185     Объявляет — TMap<uint32_t, uint32_t> VertexMap;
187     Перебор — for (uint32_t CurrentChartFaceIndex : CurrentChartTriangles)
189       Цикл — for (int32 TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
191         Объявляет — const uint32_t TriVert = IndexBufferU32[3 * CurrentChartFaceIndex + TriVertIndex];
193         Объявляет — uint32_t NewVertexIndex;
194         Если (uint32_t* MappedVertex = VertexMap.Find(TriVert))
196           Записывает в NewVertexIndex значение *MappedVertex
198         Иначе
200           Записывает в NewVertexIndex значение (uint32_t)NewVertexBuffer.size()
201           Вызывает NewVertexBuffer.push_back(VB[TriVert])
202           Вызывает VertexMap.Add(TriVert, NewVertexIndex)
205         Если (NewRemapArray.size() <= NewVertexIndex)
207           Вызывает NewRemapArray.resize(NewVertexIndex + 1)
209         Записывает в NewRemapArray[NewVertexIndex] значение RemapArray[TriVert]
211         Вызывает ensure(ChartMinIndex <= NewVertexIndex)
213         Записывает в NewIndexBufferU32[3 * CurrentChartFaceIndex + TriVertIndex] значение NewVertexIndex
219 Объявляет — std::vector<uint8> NewIndexBuffer;
220 Вызывает NewIndexBuffer.resize(NewIndexBufferU32.size() * sizeof(uint32_t))
221 Вызывает FMemory::Memcpy(NewIndexBuffer.data(), NewIndexBufferU32.data(), NewIndexBuffer.size())
223 Записывает в hr значение DirectX::UVAtlasPack(NewVertexBuffer, NewIndexBuffer, DXGI_FORMAT_R32_UINT, Width, Height, Gutter, vPartitionResultAdjacency, StatusCallBack, DirectX::UVATLAS_DEFAULT_CALLBACK_FREQUENCY)
230 Если (hr == S_OK)
232   Объявляет — const int32 NumUVverts = (int32)NewVertexBuffer.size();
233   Объявляет — const int32 NumUVindices = (int32)NewIndexBuffer.size();
234   Объявляет — const int32 NumRemapArray = (int32)NewRemapArray.size();
238   Вызывает UVVertexBuffer.Empty(NumUVverts)
239   Вызывает UVIndexBuffer.Empty(NumUVindices)
240   Вызывает VertexRemapArray.Empty(NumRemapArray)
242   Перебор — for (const DirectX::UVAtlasVertex& UVvertex : NewVertexBuffer)
244     Объявляет — const auto& UV = UVvertex.uv;
245     Вызывает UVVertexBuffer.Emplace(FVector2D(UV.x, UV.y))
250   Объявляет — std::vector<uint32> indices;
251   Вызывает indices.resize(3 * NumFaces)
252   Вызывает std::memcpy(indices.data(), NewIndexBuffer.data(), sizeof(uint32) * 3 * NumFaces)
254   Перебор — for (uint32 i : indices)
256     Вызывает UVIndexBuffer.Add(i)
260   Перебор — for (const uint32 i : NewRemapArray)
262     Объявляет — int32 r = i;
263     Вызывает VertexRemapArray.Add(r)
266   Записывает в MaxStretch значение MaxStretchOut
267   Записывает в NumCharts значение (int32)NumChartsOut
271 Возвращает (hr == S_OK) ? true : false
```

<a id="sym-177995"></a>

## ProxyLOD::GenerateUVs::__anondcace6830102

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 68 · function

```
HRESULT ProxyLOD::GenerateUVs::__anondcace6830102(float percentComplete)
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [&Callback]
70 Возвращает (Callback(percentComplete)) ? S_OK : S_FALSE
```

<a id="sym-177996"></a>

## ProxyLOD::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 275 · function

```
bool ProxyLOD::GenerateUVs(FVertexDataMesh & InOutMesh,const FTextureAtlasDesc & TextureAtlasDesc,const bool VertexColorParts)
```

AST с фрагментами · строки 275–297

```
277 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::GenerateUVs)
287 Объявляет — const float MaxStretch = 0.125f;
291 Объявляет — const bool bComputeIMTFromVertexNormal = false;
294 Объявляет — auto NoOpCallBack = [](float percent)->HRESULT {return S_OK; };
296 Возвращает GenerateUVs(InOutMesh, TextureAtlasDesc, VertexColorParts, MaxStretch, MaxChartNumber, bComputeIMTFromVertexNormal, NoOpCallBack)
```

<a id="sym-177997"></a>

## ProxyLOD::GenerateUVs::__anondcace6830202

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 294 · function

```
HRESULT ProxyLOD::GenerateUVs::__anondcace6830202(float percent)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает S_OK
```

<a id="sym-177998"></a>

## ProxyLOD::GenerateUVs

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 299 · function

```
bool ProxyLOD::GenerateUVs(FVertexDataMesh & InOutMesh,const FTextureAtlasDesc & TextureAtlasDesc,const bool VertexColorParts,const float MaxStretch,const size_t MaxChartNumber,const bool bComputeIMTFromVertexNormal,std::function<HRESULT __cdecl (float percentComplete)> StatusCallBack,float * MaxStretchOut,size_t * NumChartsOut)
```

AST с фрагментами · строки 299–543

```
303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyLOD::GenerateUVs)
305 Объявляет — std::vector<uint32> DirextXAdjacency;
307 Объявляет — const bool bValidMesh = GenerateAdjacenyAndCleanMesh(InOutMesh, DirextXAdjacency);
309 Если (!bValidMesh)
309   Возвращает false
314 Объявляет — const DirectX::XMFLOAT3* Pos = (DirectX::XMFLOAT3*) (InOutMesh.Points.GetData());
315 Объявляет — const size_t NumVerts = InOutMesh.Points.Num();
316 Объявляет — const size_t NumFaces = InOutMesh.Indices.Num() / 3;
317 Объявляет — uint32* indices = InOutMesh.Indices.GetData();
323 Объявляет — const uint32* adjacency = DirextXAdjacency.data();
328 Объявляет — const size_t width = TextureAtlasDesc.Size.X;
329 Объявляет — const size_t height = TextureAtlasDesc.Size.Y;
330 Объявляет — const float gutter = TextureAtlasDesc.Gutter;
335 Объявляет — std::vector<DirectX::UVAtlasVertex> vb;
336 Объявляет — std::vector<uint8> ib;
337 Объявляет — std::vector<uint32> vertexRemapArray;
338 Объявляет — std::vector<uint32> facePartitioning;
341 Объявляет — float maxStretchUsed = 0.f;
342 Объявляет — size_t numChartsUsed = 0;
344 Объявляет — TArray<float> IMTArray;
345 Вызывает IMTArray.SetNumUninitialized(NumFaces * 3)
346 Объявляет — float* pIMTArray = IMTArray.GetData();
348 Если (!bComputeIMTFromVertexNormal)
350   Цикл — for (int32 f = 0; f < NumFaces; ++f)
352     Объявляет — int32 offset = 3 * f;
354     Записывает в pIMTArray[offset] значение 1.f
355     Записывает в pIMTArray[offset + 1] значение 0.f
356     Записывает в pIMTArray[offset + 2] значение 1.f
360 Иначе
364   Объявляет — const TArray<FVector3f>& Normals = InOutMesh.Normal;
365   Объявляет — const float* PerVertSignal = (float*)Normals.GetData();
366   Объявляет — size_t SignalStride = 3 * sizeof(float);
367   Объявляет — HRESULT IMTResult = UVAtlasComputeIMTFromPerVertexSignal(Pos, NumVerts, indices, DXGI_FORMAT_R32_UINT, NumFaces, PerVertSignal, 3, SignalStride, StatusCallBack, pIMTArray);
369   Если (FAILED(IMTResult))
371     Возвращает false
375 Объявляет — std::vector<uint32_t> vPartitionResultAdjacency;
376 Объявляет — HRESULT hr;
378 Обновляет TRACE_CPUPROFILER_EVENT_SCOPE(DirectX::UVAtlasPartition) операцией hr = с DirectX::UVAtlasPartition(Pos, NumVerts, indices, DXGI_FORMAT_R32_UINT, NumFaces, MaxChartNumber, MaxStretch, adjacency, NULL /*false adj*/, pIMTArray, StatusCallBack, DirectX::UVATLAS_DEFAULT_CALLBACK_FREQUENCY, DirectX::UVATLAS_DEFAULT, vb, ib, &facePartitioning, &vertexRemapArray, vPartitionResultAdjacency, &maxStretchUsed, &numChartsUsed)
390 Если (SUCCEEDED(hr))
392   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DirectX::UVAtlasPack)
393   Записывает в hr значение DirectX::UVAtlasPack( vb, ib, DXGI_FORMAT_R32_UINT, width, height, gutter, vPartitionResultAdjacency, StatusCallBack, DirectX::UVATLAS_DEFAULT_CALLBACK_FREQUENCY)
401 Если (MaxStretchOut)
403   Записывает в *MaxStretchOut значение maxStretchUsed
405 Если (NumChartsOut)
407   Записывает в *NumChartsOut значение numChartsUsed
410 Если (FAILED(hr))
412   Возвращает false
416 Вызывает check(ib.size() / sizeof(uint32) == NumFaces * 3)
417 Вызывает check(facePartitioning.size() == NumFaces)
418 Вызывает check(vertexRemapArray.size() == vb.size())
424 Вызывает std::memcpy(indices, ib.data(), sizeof(uint32) * 3 * NumFaces)
429 Объявляет — const size_t NumNewVerts = vb.size();
430 Вызывает ResizeArray(InOutMesh.UVs, NumNewVerts)
432 Объявляет — FVector2f* UVCoords = InOutMesh.UVs.GetData();
433 Объявляет — size_t j = 0;
434 Цикл — for (auto it = vb.cbegin(); it != vb.cend() && j < NumNewVerts; ++it, ++j)
436   Объявляет — const auto& UV = it->uv;
437   Записывает в UVCoords[j] значение FVector2f(UV.x, UV.y)
442 Объявляет — ProxyLOD::FTaskGroup TaskGroup;
445 Вызывает TaskGroup.Run([&]() { const size_t NumNewVerts = vb.size(); bool bReducedVertCount = NumNewVerts < NumVerts; check(!bReducedVertCount); // Copy the New Verts into a TArray so we can do a swap. TArray<FVector3f> NewVertArray; ResizeArray(NewVertArray, NumNewVerts); // re-order the verts DirectX::UVAtlasApplyRemap(InOutMesh.Points.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewVertArray.GetData()); // swap the data into the raw mesh Swap(NewVertArray, InOutMesh.Points); })
463 Вызывает TaskGroup.Run([&]() { const size_t NumNewVerts = vb.size(); TArray<FVector3f> NewNormalsArray; ResizeArray(NewNormalsArray, NumNewVerts); // re-order the verts DirectX::UVAtlasApplyRemap(InOutMesh.Normal.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewNormalsArray.GetData()); // swap the data into the raw mesh Swap(NewNormalsArray, InOutMesh.Normal); })
478 Вызывает TaskGroup.Run([&]() { const size_t NumNewVerts = vb.size(); TArray<FVector3f> NewTransferNormalsArray; ResizeArray(NewTransferNormalsArray, NumNewVerts); // re-order the verts DirectX::UVAtlasApplyRemap(InOutMesh.TransferNormal.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewTransferNormalsArray.GetData()); // swap the data into the raw mesh Swap(NewTransferNormalsArray, InOutMesh.TransferNormal); })
493 Вызывает TaskGroup.Run([&]() { const size_t NumNewVerts = vb.size(); TArray<FVector3f> NewTangentArray; ResizeArray(NewTangentArray, NumNewVerts); // re-order the verts DirectX::UVAtlasApplyRemap(InOutMesh.Tangent.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewTangentArray.GetData()); // swap the data into the raw mesh Swap(NewTangentArray, InOutMesh.Tangent); })
507 Вызывает TaskGroup.Run([&]() { const size_t NumNewVerts = vb.size(); TArray<FVector3f> NewBiTangentArray; ResizeArray(NewBiTangentArray, NumNewVerts); // re-order the verts DirectX::UVAtlasApplyRemap(InOutMesh.BiTangent.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewBiTangentArray.GetData()); // swap the data into the raw mesh Swap(NewBiTangentArray, InOutMesh.BiTangent); })
521 Вызывает TaskGroup.Wait()
523 Вызывает ResizeArray(InOutMesh.FacePartition, NumFaces)
525 Вызывает ProxyLOD::Parallel_For(ProxyLOD::FIntRange(0, NumFaces), [&InOutMesh, &facePartitioning](const ProxyLOD::FIntRange& Range) { auto& FacePartition = InOutMesh.FacePartition; for (int32 f = Range.begin(), F = Range.end(); f < F; ++f) { FacePartition[f] = facePartitioning[f]; } })
535 Если (VertexColorParts)
539   Вызывает ColorPartitions(InOutMesh, facePartitioning)
542 Возвращает true
```

<a id="sym-177999"></a>

## ProxyLOD::GenerateUVs::__anondcace6830302

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 446 · function

```
ProxyLOD::GenerateUVs::__anondcace6830302()
```

Лямбда AST · строки 446–460

```
445 Захват лямбды — [&]
447 Объявляет — const size_t NumNewVerts = vb.size();
448 Объявляет — bool bReducedVertCount = NumNewVerts < NumVerts;
449 Вызывает check(!bReducedVertCount)
452 Объявляет — TArray<FVector3f> NewVertArray;
453 Вызывает ResizeArray(NewVertArray, NumNewVerts)
456 Вызывает DirectX::UVAtlasApplyRemap(InOutMesh.Points.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewVertArray.GetData())
459 Вызывает Swap(NewVertArray, InOutMesh.Points)
```

<a id="sym-178000"></a>

## ProxyLOD::GenerateUVs::__anondcace6830402

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/Private/ProxyLODMeshParameterization.cpp, строка 464 · function

```
ProxyLOD::GenerateUVs::__anondcace6830402()
```

Лямбда AST · строки 464–475

```
463 Захват лямбды — [&]
465 Объявляет — const size_t NumNewVerts = vb.size();
466 Объявляет — TArray<FVector3f> NewNormalsArray;
467 Вызывает ResizeArray(NewNormalsArray, NumNewVerts)
470 Вызывает DirectX::UVAtlasApplyRemap(InOutMesh.Normal.GetData(), sizeof(FVector3f), NumVerts, NumNewVerts, vertexRemapArray.data(), NewNormalsArray.GetData())
473 Вызывает Swap(NewNormalsArray, InOutMesh.Normal)
```

