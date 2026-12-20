# Записи 1074001–1075000

[По модулям](README.md) · [Предыдущий том](symbols-1074.md) · [Следующий том](symbols-1076.md)

<a id="sym-1074001"></a>

## FSkinWeightProfileHelpers::ReimportSkinWeightProfileLOD::__anone740d8be0102

Source/Editor/Persona/Private/SkinWeightProfileHelpers.cpp, строка 137 · function

```
FSkinWeightProfileHelpers::ReimportSkinWeightProfileLOD::__anone740d8be0102(FSkinWeightProfileInfo Profile)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [InProfileName]
137 Возвращает Profile.Name == InProfileName
```

<a id="sym-1074002"></a>

## FSkinWeightProfileHelpers::RemoveSkinWeightProfile

Source/Editor/Persona/Private/SkinWeightProfileHelpers.cpp, строка 187 · function

```
void FSkinWeightProfileHelpers::RemoveSkinWeightProfile(USkeletalMesh * InSkeletalMesh,const FName & InProfileName)
```

AST · строки 187–231

```
189 Объявляет — const int32 NumRemoved = InSkeletalMesh->GetSkinWeightProfiles().RemoveAll([InProfileName](FSkinWeightProfileInfo Profile) { return Profile.Name == InProfileName; });
195 Если (NumRemoved)
197   Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(InSkeletalMesh);
198   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(InSkeletalMesh);
199   Объявляет — FSkeletalMeshUpdateContext UpdateContext;
200   Записывает в UpdateContext.SkeletalMesh значение InSkeletalMesh
202   Объявляет — FSkeletalMeshModel* ImportModel = InSkeletalMesh->GetImportedModel();
203   Цикл — for (int32 LODIndex = 0; LODIndex < ImportModel->LODModels.Num(); ++LODIndex)
205     Объявляет — FSkeletalMeshLODModel& LODModel = ImportModel->LODModels[LODIndex];
206     Объявляет — const FSkeletalMeshLODInfo* LODInfo = InSkeletalMesh->GetLODInfo(LODIndex);
207     Если (LODInfo && LODInfo->bHasBeenSimplified)
210       Вызывает LODModel.SkinWeightProfiles.Remove(InProfileName)
211       Если (!InSkeletalMesh->HasMeshDescription(LODIndex))
214         Вызывает FLODUtilities::SimplifySkeletalMeshLOD(UpdateContext, LODIndex, GetTargetPlatformManagerRef().GetRunningTargetPlatform())
217       Переходит к следующей итерации — continue;
221     Если (!FSkinWeightsUtilities::RemoveSkinnedWeightProfileData(InSkeletalMesh, InProfileName, LODIndex))
223       Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
224       Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("FailedToRemoveLODWeights", "Failed to remove Skin Weights for LOD {0}!"), FText::AsNumber(LODIndex))
225       Записывает в NotificationInfo.ExpireDuration значение 2.5f
226       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
228     Вызывает LODModel.SkinWeightProfiles.Remove(InProfileName)
```

<a id="sym-1074003"></a>

## FSkinWeightProfileHelpers::RemoveSkinWeightProfile::__anone740d8be0202

Source/Editor/Persona/Private/SkinWeightProfileHelpers.cpp, строка 190 · function

```
FSkinWeightProfileHelpers::RemoveSkinWeightProfile::__anone740d8be0202(FSkinWeightProfileInfo Profile)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [InProfileName]
191 Возвращает Profile.Name == InProfileName
```

<a id="sym-1074004"></a>

## FSkinWeightProfileHelpers::RemoveSkinWeightProfileLOD

Source/Editor/Persona/Private/SkinWeightProfileHelpers.cpp, строка 233 · function

```
void FSkinWeightProfileHelpers::RemoveSkinWeightProfileLOD(USkeletalMesh * InSkeletalMesh,const FName & InProfileName,const int32 LODIndex)
```

AST · строки 233–275

```
235 Объявляет — FSkinWeightProfileInfo* Profile = InSkeletalMesh->GetSkinWeightProfiles().FindByPredicate([InProfileName](FSkinWeightProfileInfo Profile) { return Profile.Name == InProfileName; });
236 Если (Profile)
239   Вызывает Profile->PerLODSourceFiles.Remove(LODIndex)
241   Объявляет — FSkeletalMeshModel* ImportModel = InSkeletalMesh->GetImportedModel();
242   Объявляет — const FSkeletalMeshLODInfo* LODInfo = InSkeletalMesh->GetLODInfo(LODIndex);
243   Если (LODInfo && LODInfo->bHasBeenSimplified)
247     Завершает вызов без значения
249   Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(InSkeletalMesh);
250   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(InSkeletalMesh);
252   Если (FSkinWeightsUtilities::RemoveSkinnedWeightProfileData(InSkeletalMesh, InProfileName, LODIndex))
254     Вызывает FSkinWeightProfileHelpers::ClearSkinWeightProfileInstanceOverrides(InSkeletalMesh, InProfileName)
256     Если (!InSkeletalMesh->HasMeshDescription(LODIndex))
259       Вызывает FLODUtilities::RegenerateDependentLODs(InSkeletalMesh, LODIndex, GetTargetPlatformManagerRef().GetRunningTargetPlatform())
262     Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
263     Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("RemovedLODWeights", "Removed Skin Weights for LOD {0}!"), FText::AsNumber(LODIndex))
264     Записывает в NotificationInfo.ExpireDuration значение 2.5f
265     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
267   Иначе
269     Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
270     Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("FailedToRemoveLODWeights", "Failed to remove Skin Weights for LOD {0}!"), FText::AsNumber(LODIndex))
271     Записывает в NotificationInfo.ExpireDuration значение 2.5f
272     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-1074005"></a>

## FSkinWeightProfileHelpers::RemoveSkinWeightProfileLOD::__anone740d8be0302

Source/Editor/Persona/Private/SkinWeightProfileHelpers.cpp, строка 235 · function

```
FSkinWeightProfileHelpers::RemoveSkinWeightProfileLOD::__anone740d8be0302(FSkinWeightProfileInfo Profile)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [InProfileName]
235 Возвращает Profile.Name == InProfileName
```

<a id="sym-1074006"></a>

## FSkinWeightProfileHelpers::ClearSkinWeightProfileInstanceOverrides

Source/Editor/Persona/Private/SkinWeightProfileHelpers.cpp, строка 277 · function

```
void FSkinWeightProfileHelpers::ClearSkinWeightProfileInstanceOverrides(USkeletalMesh * InSkeletalMesh,FName InProfileName)
```

AST · строки 277–294

```
280 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(InSkeletalMesh);
281 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(InSkeletalMesh, false, true);
282 Цикл — for (TObjectIterator<USkinnedMeshComponent> It; It; ++It)
284   Если (Cast<USkeletalMesh>(It->GetSkinnedAsset()) == InSkeletalMesh)
286     Вызывает checkf(!It->IsUnreachable(), TEXT("%s"), *It->GetFullName())
288     Если (It->GetCurrentSkinWeightProfileName() == InProfileName)
290       Вызывает It->ClearSkinWeightProfile()
```

<a id="sym-1074007"></a>

## FPersonaModeSharedData::FPersonaModeSharedData

Source/Editor/Persona/Private/TabSpawners.cpp, строка 98 · function

```
FPersonaModeSharedData::FPersonaModeSharedData()
```

AST · строки 98–111

```
99 Инициализирует — : OrthoZoom(1.0f) , bCameraLock(true) , CameraFollowMode(EAnimationViewportCameraFollowMode::None) , CameraFollowBoneName(NAME_None) , bShowReferencePose(false) , bShowBones(false) , bShowBoneNames(false) , bShowSockets(false) , bShowBound(false) , ViewportType(0) , PlaybackSpeedMode(EAnimationPlaybackSpeeds::Normal) , LocalAxesMode(0)
111 Пустое тело функции.
```

<a id="sym-1074008"></a>

## FPersonaModeSharedData::Save

Source/Editor/Persona/Private/TabSpawners.cpp, строка 113 · function

```
void FPersonaModeSharedData::Save(const TSharedRef<FAnimationViewportClient> & InFromViewport)
```

AST · строки 113–129

```
115 Записывает в ViewLocation значение InFromViewport->GetViewLocation()
116 Записывает в ViewRotation значение InFromViewport->GetViewRotation()
117 Записывает в LookAtLocation значение InFromViewport->GetLookAtLocation()
118 Записывает в OrthoZoom значение InFromViewport->GetOrthoZoom()
119 Записывает в bCameraLock значение InFromViewport->IsCameraLocked()
120 Записывает в CameraFollowMode значение InFromViewport->GetCameraFollowMode()
121 Записывает в CameraFollowBoneName значение InFromViewport->GetCameraFollowBoneName()
122 Записывает в bShowBound значение InFromViewport->IsSetShowBoundsChecked()
123 Записывает в LocalAxesMode значение InFromViewport->GetLocalAxesMode()
124 Записывает в ViewportType значение InFromViewport->ViewportType
126 Объявляет — const TSharedRef<FAnimationEditorPreviewScene> AnimationEditorPreviewScene = StaticCastSharedRef<FAnimationEditorPreviewScene>(InFromViewport->GetPreviewScene());
128 Записывает в PlaybackSpeedMode значение AnimationEditorPreviewScene->GetAnimationPlaybackSpeedMode()
```

<a id="sym-1074009"></a>

## FPersonaModeSharedData::Restore

Source/Editor/Persona/Private/TabSpawners.cpp, строка 131 · function

```
void FPersonaModeSharedData::Restore(const TSharedRef<FAnimationViewportClient> & InToViewport)
```

AST · строки 131–152

```
133 Вызывает InToViewport->SetViewportType((ELevelViewportType)ViewportType)
134 Вызывает InToViewport->SetViewLocation(ViewLocation)
135 Вызывает InToViewport->SetViewRotation(ViewRotation)
136 Вызывает InToViewport->SetShowBounds(bShowBound)
137 Вызывает InToViewport->SetLocalAxesMode((ELocalAxesMode::Type)LocalAxesMode)
138 Вызывает InToViewport->SetOrthoZoom(OrthoZoom)
140 Объявляет — const TSharedRef<FAnimationEditorPreviewScene> AnimationEditorPreviewScene = StaticCastSharedRef<FAnimationEditorPreviewScene>(InToViewport->GetPreviewScene());
142 Вызывает AnimationEditorPreviewScene->SetAnimationPlaybackSpeedMode(PlaybackSpeedMode)
144 Если (bCameraLock)
146   Вызывает InToViewport->SetLookAtLocation(LookAtLocation)
148 Иначе
148   Если (CameraFollowMode != EAnimationViewportCameraFollowMode::None)
150     Вызывает InToViewport->SetCameraFollowMode(CameraFollowMode, CameraFollowBoneName)
```

<a id="sym-1074010"></a>

## FMorphTargetTabSummoner::FMorphTargetTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 157 · function

```
FMorphTargetTabSummoner::FMorphTargetTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,TSharedRef<IMorphTargetViewer> InViewerWidget)
```

AST · строки 157–169

```
158 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::MorphTargetsID, InHostingApp) , ViewerWidget(InViewerWidget)
161 Записывает в TabLabel значение LOCTEXT("MorphTargetTabTitle", "Morph Targets")
162 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.MorphTargetPreviewer")
164 Вызывает EnableTabPadding()
165 Записывает в bIsSingleton значение true
167 Записывает в ViewMenuDescription значение LOCTEXT("MorphTargetTabView", "Morph Targets")
168 Записывает в ViewMenuTooltip значение LOCTEXT("MorphTargetTabView_ToolTip", "Shows the morph target viewer")
```

<a id="sym-1074011"></a>

## FMorphTargetTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 171 · function

```
TSharedRef<SWidget> FMorphTargetTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат ViewerWidget->AsWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает ViewerWidget->AsWidget()
```

<a id="sym-1074012"></a>

## FAnimCurveViewerTabSummoner::FAnimCurveViewerTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 178 · function

```
FAnimCurveViewerTabSummoner::FAnimCurveViewerTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedPtr<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected,bool bInSetCurveViewerReadOnly)
```

AST · строки 178–193

```
179 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimCurveViewID, InHostingApp) , EditableSkeleton(InEditableSkeleton) , PreviewScene(InPreviewScene) , OnObjectsSelected(InOnObjectsSelected) , bSetCurveViewerReadOnly(bInSetCurveViewerReadOnly)
185 Записывает в TabLabel значение LOCTEXT("AnimCurveViewerTabTitle", "Curve Debugger")
186 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.AnimCurveDebugger")
188 Вызывает EnableTabPadding()
189 Записывает в bIsSingleton значение true
191 Записывает в ViewMenuDescription значение LOCTEXT("AnimCurveTabView", "Curve Debugger")
192 Записывает в ViewMenuTooltip значение LOCTEXT("AnimCurveTabView_ToolTip", "Shows the animation curve debugger. This shows the state of animation curves.")
```

<a id="sym-1074013"></a>

## FAnimCurveViewerTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 195 · function

```
TSharedRef<SWidget> FAnimCurveViewerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 195–200

```
197 Возвращает SNew(SAnimCurveViewer, PreviewScene.Pin().ToSharedRef(), OnObjectsSelected) .EditableSkeleton(EditableSkeleton.Pin()) .bIsReadOnly(bSetCurveViewerReadOnly)
```

<a id="sym-1074014"></a>

## FAnimCurveMetadataEditorTabSummoner::FAnimCurveMetadataEditorTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 205 · function

```
FAnimCurveMetadataEditorTabSummoner::FAnimCurveMetadataEditorTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,UObject * InMetadataHost,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected)
```

AST · строки 205–219

```
206 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimCurveMetadataEditorID, InHostingApp) , MetadataHost(InMetadataHost) , PreviewScene(InPreviewScene) , OnObjectsSelected(InOnObjectsSelected)
211 Записывает в TabLabel значение LOCTEXT("AnimCurveMetadataEditorTabTitle", "Curves")
212 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.AnimCurveMetadataEditor")
214 Вызывает EnableTabPadding()
215 Записывает в bIsSingleton значение true
217 Записывает в ViewMenuDescription значение LOCTEXT("AnimCurveMetadataEditorTab", "Animation Curves")
218 Записывает в ViewMenuTooltip значение LOCTEXT("AnimCurveMetadataEditorTab_ToolTip", "Shows the animation curve editor. This lets you add, remove, rename and edit curve metadata.")
```

<a id="sym-1074015"></a>

## FAnimCurveMetadataEditorTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 221 · function

```
TSharedRef<SWidget> FAnimCurveMetadataEditorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 221–224

```
223 Возвращает SNew(SAnimCurveMetadataEditor, MetadataHost.Get(), PreviewScene.Pin().ToSharedRef(), OnObjectsSelected)
```

<a id="sym-1074016"></a>

## FAnimationAssetBrowserSummoner::FAnimationAssetBrowserSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 230 · function

```
FAnimationAssetBrowserSummoner::FAnimationAssetBrowserSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FOnOpenNewAsset InOnOpenNewAsset,FOnAnimationSequenceBrowserCreated InOnAnimationSequenceBrowserCreated,bool bInShowHistory)
```

AST · строки 230–244

```
231 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AssetBrowserID, InHostingApp) , PersonaToolkit(InPersonaToolkit) , OnOpenNewAsset(InOnOpenNewAsset) , OnAnimationSequenceBrowserCreated(InOnAnimationSequenceBrowserCreated) , bShowHistory(bInShowHistory)
237 Записывает в TabLabel значение LOCTEXT("AssetBrowserTabTitle", "Asset Browser")
238 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.TabIcon")
240 Записывает в bIsSingleton значение true
242 Записывает в ViewMenuDescription значение LOCTEXT("AssetBrowser", "Asset Browser")
243 Записывает в ViewMenuTooltip значение LOCTEXT("AssetBrowser_ToolTip", "Shows the animation asset browser")
```

<a id="sym-1074017"></a>

## FAnimationAssetBrowserSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 246 · function

```
TSharedRef<SWidget> FAnimationAssetBrowserSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 246–255

```
248 Объявляет — TSharedRef<SAnimationSequenceBrowser> Widget = SNew(SAnimationSequenceBrowser, PersonaToolkit.Pin().ToSharedRef()) .OnOpenNewAsset(OnOpenNewAsset) .ShowHistory(bShowHistory);
252 Вызывает OnAnimationSequenceBrowserCreated.ExecuteIfBound(Widget)
254 Возвращает Widget
```

<a id="sym-1074018"></a>

## ViewportInstanceToTabName

Source/Editor/Persona/Private/TabSpawners.cpp, строка 260 · function

```
FName ViewportInstanceToTabName(int32 InViewportIndex)
```

AST · строки 260–274

```
262 Выбор ветви — switch(InViewportIndex)
264   Ветка default
265   Ветка 0
266     Возвращает FPersonaTabs::PreviewViewportID
267   Ветка 1
268     Возвращает FPersonaTabs::PreviewViewport1ID
269   Ветка 2
270     Возвращает FPersonaTabs::PreviewViewport2ID
271   Ветка 3
272     Возвращает FPersonaTabs::PreviewViewport3ID
```

<a id="sym-1074019"></a>

## MakeViewportContextName

Source/Editor/Persona/Private/TabSpawners.cpp, строка 277 · function

```
FName MakeViewportContextName(FName InContext,int32 InViewportIndex)
```

AST · строки 277–280

```
279 Возвращает *FString::Printf(TEXT("%s%d"), *InContext.ToString(), InViewportIndex)
```

<a id="sym-1074020"></a>

## FPreviewViewportSummoner::FPreviewViewportSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 282 · function

```
FPreviewViewportSummoner::FPreviewViewportSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const FPersonaViewportArgs & InArgs,int32 InViewportIndex)
```

AST · строки 282–309

```
283 Инициализирует — : FWorkflowTabFactory(ViewportInstanceToTabName(InViewportIndex), InHostingApp) , PreviewScene(InArgs.PreviewScene) , BlueprintEditor(InArgs.BlueprintEditor) , OnViewportCreated(InArgs.OnViewportCreated) , OnGetViewportText(InArgs.OnGetViewportText) , Extenders(InArgs.Extenders) , ContextName(MakeViewportContextName(InArgs.ContextName, InViewportIndex)) , ViewportIndex(InViewportIndex) , bShowShowMenu(InArgs.bShowShowMenu) , bShowLODMenu(InArgs.bShowLODMenu) , bShowPlaySpeedMenu(InArgs.bShowPlaySpeedMenu) , bShowTimeline(InArgs.bShowTimeline) , bShowStats(InArgs.bShowStats) , bAlwaysShowTransformToolbar(InArgs.bAlwaysShowTransformToolbar) , bShowFloorOptions(InArgs.bShowFloorOptions) , bShowTurnTable(InArgs.bShowTurnTable) , bShowPhysicsMenu(InArgs.bShowPhysicsMenu) , TimelineDelegates(InArgs.TimelineDelegates)
302 Записывает в TabLabel значение FText::Format(LOCTEXT("ViewportTabTitle", "Viewport {0}"), FText::AsNumber(InViewportIndex + 1))
303 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")
305 Записывает в bIsSingleton значение true
307 Записывает в ViewMenuDescription значение FText::Format(LOCTEXT("ViewportViewFormat", "Viewport {0}"), FText::AsNumber(InViewportIndex + 1))
308 Записывает в ViewMenuTooltip значение LOCTEXT("ViewportView_ToolTip", "Shows the viewport")
```

<a id="sym-1074021"></a>

## FPreviewViewportSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 311 · function

```
TSharedRef<SWidget> FPreviewViewportSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 311–334

```
313 Объявляет — TSharedRef<SAnimationEditorViewportTabBody> NewViewport = SNew(SAnimationEditorViewportTabBody, PreviewScene.Pin().ToSharedRef(), HostingApp.Pin().ToSharedRef(), ViewportIndex) .BlueprintEditor(BlueprintEditor.Pin()) .OnInvokeTab(FOnInvokeTab::CreateSP(HostingApp.Pin().Get(), &FAssetEditorToolkit::InvokeTab)) .AddMetaData<FTagMetaData>(TEXT("Persona.Viewport")) .Extenders(Extenders) .ContextName(ContextName) .OnGetViewportText(OnGetViewportText) .ShowShowMenu(bShowShowMenu) .ShowLODMenu(bShowLODMenu) .ShowPlaySpeedMenu(bShowPlaySpeedMenu) .ShowTimeline(bShowTimeline) .ShowStats(bShowStats) .AlwaysShowTransformToolbar(bAlwaysShowTransformToolbar) .ShowFloorOptions(bShowFloorOptions) .ShowTurnTable(bShowTurnTable) .ShowPhysicsMenu(bShowPhysicsMenu) .TimelineDelegates(TimelineDelegates);
331 Вызывает OnViewportCreated.ExecuteIfBound(NewViewport)
333 Возвращает NewViewport
```

<a id="sym-1074022"></a>

## FPreviewViewportSummoner::RegisterTabSpawner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 336 · function

```
FTabSpawnerEntry & FPreviewViewportSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

Границы Ctags · строки 336–363

```
338 Объявляет — FTabSpawnerEntry& SpawnerEntry = FWorkflowTabFactory::RegisterTabSpawner(TabManager, nullptr);
340 Если (CurrentApplicationMode)
343   Объявляет — TSharedPtr<FWorkspaceItem> GroupItem = nullptr;
345   Перебор — for(const TSharedRef<FWorkspaceItem>& Item : CurrentApplicationMode->GetWorkspaceMenuCategory()->GetChildItems())
347     Если (Item->GetDisplayName().ToString() == LOCTEXT("ViewportsSubMenu", "Viewports").ToString())
349       Записывает в GroupItem значение Item
350       Выходит из ближайшего цикла или switch — break;
354   Если (!GroupItem.IsValid())
356     Записывает в GroupItem значение CurrentApplicationMode->GetWorkspaceMenuCategory()->AddGroup(LOCTEXT("ViewportsSubMenu", "Viewports"), LOCTEXT("ViewportsSubMenu_Tooltip", "Open a new viewport on the scene"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
359   Вызывает SpawnerEntry.SetGroup(GroupItem.ToSharedRef())
362 Возвращает SpawnerEntry
```

<a id="sym-1074023"></a>

## FRetargetSourcesTabSummoner::FRetargetSourcesTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 368 · function

```
FRetargetSourcesTabSummoner::FRetargetSourcesTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,FSimpleMulticastDelegate & InOnPostUndo)
```

AST · строки 368–384

```
372 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::RetargetManagerID, InHostingApp) , EditableSkeleton(InEditableSkeleton) , OnPostUndo(InOnPostUndo)
376 Записывает в TabLabel значение LOCTEXT("RetargetingTabTitle", "Retargeting")
377 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.RetargetManager")
379 Вызывает EnableTabPadding()
380 Записывает в bIsSingleton значение true
382 Записывает в ViewMenuDescription значение LOCTEXT("RetargetingTabView", "Retargeting")
383 Записывает в ViewMenuTooltip значение LOCTEXT("RetargetSourcesTabView_ToolTip", "Specify Retarget Sources and Compatible Skeletons.")
```

<a id="sym-1074024"></a>

## FRetargetSourcesTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 386 · function

```
TSharedRef<SWidget> FRetargetSourcesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 386–389

```
388 Возвращает SNew(SRetargetSources, EditableSkeleton.Pin().ToSharedRef(), OnPostUndo)
```

<a id="sym-1074025"></a>

## SPersonaPreviewPropertyEditor::Construct

Source/Editor/Persona/Private/TabSpawners.cpp, строка 395 · function

```
void SPersonaPreviewPropertyEditor::Construct(const FArguments & InArgs,TSharedRef<IPersonaPreviewScene> InPreviewScene,TSharedRef<FBlueprintEditor> InBPEditor)
```

AST · строки 395–406

```
397 Записывает в PreviewScene значение InPreviewScene
398 Записывает в BPEditor значение InBPEditor
400 Записывает в bPropertyEdited значение false
402 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments(), /*bAutomaticallyObserveViaGetObjectToObserve*/ true, /*bAllowSearch*/ true)
404 Вызывает PropertyView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([] { return !GIntraFrameDebuggingGameThread; }))
405 Вызывает PropertyView->OnFinishedChangingProperties().Add(FOnFinishedChangingProperties::FDelegate::CreateSP(this, &SPersonaPreviewPropertyEditor::HandlePropertyChanged))
```

<a id="sym-1074026"></a>

## SPersonaPreviewPropertyEditor::Construct::__anona5f585670102

Source/Editor/Persona/Private/TabSpawners.cpp, строка 404 · function

```
SPersonaPreviewPropertyEditor::Construct::__anona5f585670102
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — []
404 Возвращает !GIntraFrameDebuggingGameThread
```

<a id="sym-1074027"></a>

## SPersonaPreviewPropertyEditor::GetObjectToObserve

Source/Editor/Persona/Private/TabSpawners.cpp, строка 408 · function

```
UObject * SPersonaPreviewPropertyEditor::GetObjectToObserve() const
```

AST · строки 408–429

```
411 Если (UBlueprint* Blueprint = BPEditor.Pin()->GetBlueprintObj())
413   Если (UObject* DebugObject = Blueprint->GetObjectBeingDebugged())
415     Возвращает DebugObject
420 Если (UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScene.Pin()->GetPreviewMeshComponent())
422   Если (PreviewMeshComponent->GetAnimInstance() != nullptr)
424     Возвращает PreviewMeshComponent->GetAnimInstance()
428 Возвращает nullptr
```

<a id="sym-1074028"></a>

## SPersonaPreviewPropertyEditor::PopulateSlot

Source/Editor/Persona/Private/TabSpawners.cpp, строка 431 · function

```
TSharedRef<SWidget> SPersonaPreviewPropertyEditor::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

AST · строки 431–474

```
433 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ PropertyEditorWidget ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) .Visibility_Lambda([this]() { return bPropertyEdited ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("AnimBlueprintEditPreviewText", "Changes made to the selected instance only. Changes will not be saved!")) .ColorAndOpacity(FLinearColor::Yellow) .ShadowOffset(FVector2D::UnitVector) .AutoWrapText(true) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SButton) .OnClicked(this, &SPersonaPreviewPropertyEditor::HandleApplyChanges) .ToolTipText(LOCTEXT("AnimBlueprintEditApplyChanges_Tooltip", "Apply the selected instance's current property values to the defaults.")) [ SNew(STextBlock) .Text(LOCTEXT("AnimBlueprintEditApplyChanges", "Apply")) ] ] ] ]
```

<a id="sym-1074029"></a>

## SPersonaPreviewPropertyEditor::PopulateSlot::__anona5f585670202

Source/Editor/Persona/Private/TabSpawners.cpp, строка 444 · function

```
SPersonaPreviewPropertyEditor::PopulateSlot::__anona5f585670202()
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [this]
444 Возвращает bPropertyEdited ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1074030"></a>

## SPersonaPreviewPropertyEditor::HandlePropertyChanged

Source/Editor/Persona/Private/TabSpawners.cpp, строка 476 · function

```
void SPersonaPreviewPropertyEditor::HandlePropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 476–500

```
478 Объявляет — UAnimInstance* AnimInstance = nullptr;
480 Если (UBlueprint* Blueprint = BPEditor.Pin()->GetBlueprintObj())
482   Если (UAnimInstance* DebugInstance = Cast<UAnimInstance>(Blueprint->GetObjectBeingDebugged()))
485     Записывает в AnimInstance значение DebugInstance
487   Иначе
487     Если (UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScene.Pin()->GetPreviewMeshComponent())
490       Записывает в AnimInstance значение PreviewMeshComponent->GetAnimInstance()
494 Если (AnimInstance != nullptr)
497   Объявляет — const int32 NumChangedProperties = PersonaUtils::CopyPropertiesToCDO(AnimInstance, PersonaUtils::FCopyOptions(PersonaUtils::ECopyOptions::PreviewOnly));
498   Записывает в bPropertyEdited значение (NumChangedProperties > 0)
```

<a id="sym-1074031"></a>

## SPersonaPreviewPropertyEditor::HandleApplyChanges

Source/Editor/Persona/Private/TabSpawners.cpp, строка 502 · function

```
FReply SPersonaPreviewPropertyEditor::HandleApplyChanges()
```

AST · строки 502–516

```
505 Если (UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScene.Pin()->GetPreviewMeshComponent())
507   Если (UAnimInstance* AnimInstance = PreviewMeshComponent->GetAnimInstance())
509     Вызывает PersonaUtils::CopyPropertiesToCDO(AnimInstance)
511     Записывает в bPropertyEdited значение false
515 Возвращает FReply::Handled()
```

<a id="sym-1074032"></a>

## FAnimBlueprintPreviewEditorSummoner::FAnimBlueprintPreviewEditorSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 521 · function

```
FAnimBlueprintPreviewEditorSummoner::FAnimBlueprintPreviewEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 521–534

```
522 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimBlueprintPreviewEditorID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor) , PreviewScene(InPreviewScene)
526 Записывает в TabLabel значение LOCTEXT("AnimBlueprintPreviewTabTitle", "Anim Preview Editor")
528 Записывает в bIsSingleton значение true
530 Записывает в CurrentMode значение EAnimBlueprintEditorMode::PreviewMode
532 Записывает в ViewMenuDescription значение LOCTEXT("AnimBlueprintPreviewView", "Preview")
533 Записывает в ViewMenuTooltip значение LOCTEXT("AnimBlueprintPreviewView_ToolTip", "Shows the animation preview editor view (as well as class defaults)")
```

<a id="sym-1074033"></a>

## FAnimBlueprintPreviewEditorSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 536 · function

```
TSharedRef<SWidget> FAnimBlueprintPreviewEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 536–602

```
538 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin( 5.f, 0.f, 2.f, 0.f )) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &FAnimBlueprintPreviewEditorSummoner::IsChecked, EAnimBlueprintEditorMode::PreviewMode) .OnCheckStateChanged(const_cast<FAnimBlueprintPreviewEditorSummoner*>(this), &FAnimBlueprintPreviewEditorSummoner::OnCheckedChanged, EAnimBlueprintEditorMode::PreviewMode) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("AnimBlueprintPropertyEditorPreviewMode", "Switch to editing the preview instance properties"), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimBlueprintPropertyEditorPreviewMode"))) [ SNew( STextBlock ) .Text( LOCTEXT("AnimBlueprintDefaultsPreviewMode", "Edit Selected Instance") ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin( 2.f, 0.f, 0.f, 0.f )) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked(this, &FAnimBlueprintPreviewEditorSummoner::IsChecked, EAnimBlueprintEditorMode::DefaultsMode) .OnCheckStateChanged(const_cast<FAnimBlueprintPreviewEditorSummoner*>(this), &FAnimBlueprintPreviewEditorSummoner::OnCheckedChanged, EAnimBlueprintEditorMode::DefaultsMode) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("AnimBlueprintPropertyEditorDefaultMode", "Switch to editing the class defaults"), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimBlueprintPropertyEditorDefaultMode"))) [ SNew( STextBlock ) .Text( LOCTEXT("AnimBlueprintDefaultsDefaultsMode", "Edit Defaults") ) ] ] ] +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .Padding(0) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Visibility(this, &FAnimBlueprintPreviewEditorSummoner::IsEditorVisible, EAnimBlueprintEditorMode::PreviewMode) [ SNew(SPersonaPreviewPropertyEditor, PreviewScene.Pin().ToSharedRef(), BlueprintEditor.Pin().ToSharedRef()) ] ] +SOverlay::Slot() [ SNew(SBorder) .Padding(FMargin(3.0f, 2.0f)) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Visibility(this, &FAnimBlueprintPreviewEditorSummoner::IsEditorVisible, EAnimBlueprintEditorMode::DefaultsMode) [ BlueprintEditor.Pin()->GetDefaultEditor() ] ] ]
```

<a id="sym-1074034"></a>

## FAnimBlueprintPreviewEditorSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.cpp, строка 604 · function

```
FText FAnimBlueprintPreviewEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "AnimBlueprintPreviewEditorTooltip", "The editor lets you change the values of the selected instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает LOCTEXT("AnimBlueprintPreviewEditorTooltip", "The editor lets you change the values of the selected instance")
```

<a id="sym-1074035"></a>

## FAnimBlueprintPreviewEditorSummoner::IsEditorVisible

Source/Editor/Persona/Private/TabSpawners.cpp, строка 609 · function

```
EVisibility FAnimBlueprintPreviewEditorSummoner::IsEditorVisible(EAnimBlueprintEditorMode::Type Mode) const
```

AST · строки 609–612

```
611 Возвращает CurrentMode == Mode ? EVisibility::Visible: EVisibility::Hidden
```

<a id="sym-1074036"></a>

## FAnimBlueprintPreviewEditorSummoner::IsChecked

Source/Editor/Persona/Private/TabSpawners.cpp, строка 614 · function

```
ECheckBoxState FAnimBlueprintPreviewEditorSummoner::IsChecked(EAnimBlueprintEditorMode::Type Mode) const
```

AST · строки 614–617

```
616 Возвращает CurrentMode == Mode ? ECheckBoxState::Checked: ECheckBoxState::Unchecked
```

<a id="sym-1074037"></a>

## FAnimBlueprintPreviewEditorSummoner::OnCheckedChanged

Source/Editor/Persona/Private/TabSpawners.cpp, строка 620 · function

```
void FAnimBlueprintPreviewEditorSummoner::OnCheckedChanged(ECheckBoxState NewType,EAnimBlueprintEditorMode::Type Mode)
```

AST · строки 620–626

```
622 Если (NewType == ECheckBoxState::Checked)
624   Записывает в CurrentMode значение Mode
```

<a id="sym-1074038"></a>

## FAnimBlueprintParentPlayerEditorSummoner::FAnimBlueprintParentPlayerEditorSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 631 · function

```
FAnimBlueprintParentPlayerEditorSummoner::FAnimBlueprintParentPlayerEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FSimpleMulticastDelegate & InOnPostUndo)
```

AST · строки 631–638

```
632 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimBlueprintParentPlayerEditorID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor) , OnPostUndo(InOnPostUndo)
636 Записывает в TabLabel значение LOCTEXT("ParentPlayerOverrideEditor", "Asset Override Editor")
637 Записывает в bIsSingleton значение true
```

<a id="sym-1074039"></a>

## FAnimBlueprintParentPlayerEditorSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 640 · function

```
TSharedRef<SWidget> FAnimBlueprintParentPlayerEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 640–643

```
642 Возвращает SNew(SAnimBlueprintParentPlayerList, BlueprintEditor.Pin().ToSharedRef(), OnPostUndo)
```

<a id="sym-1074040"></a>

## FAnimBlueprintParentPlayerEditorSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.cpp, строка 645 · function

```
FText FAnimBlueprintParentPlayerEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "AnimSubClassTabToolTip", "Editor for overriding the animation assets referenced by the parent animation graph.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает LOCTEXT("AnimSubClassTabToolTip", "Editor for overriding the animation assets referenced by the parent animation graph.")
```

<a id="sym-1074041"></a>

## FPoseWatchManagerSummoner::FPoseWatchManagerSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 653 · function

```
FPoseWatchManagerSummoner::FPoseWatchManagerSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

AST · строки 653–660

```
654 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::PoseWatchManagerID, InBlueprintEditor) , BlueprintEditor(InBlueprintEditor)
657 Записывает в TabLabel значение LOCTEXT("PoseWatchManager", "Pose Watch Manager")
658 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimGraph.PoseWatch.Icon")
659 Записывает в bIsSingleton значение true
```

<a id="sym-1074042"></a>

## FPoseWatchManagerSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 662 · function

```
TSharedRef<SWidget> FPoseWatchManagerSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 662–669

```
664 Объявляет — FPoseWatchManagerInitializationOptions Options;
665 Записывает в Options.BlueprintEditor значение BlueprintEditor
667 Возвращает SNew(SPoseWatchManager, Options) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
```

<a id="sym-1074043"></a>

## FPoseWatchManagerSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.cpp, строка 671 · function

```
FText FPoseWatchManagerSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "PoseWatchTabToolTip", "Shows all active pose watches.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает LOCTEXT("PoseWatchTabToolTip", "Shows all active pose watches.")
```

<a id="sym-1074044"></a>

## FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 679 · function

```
FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 679–689

```
680 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AdvancedPreviewSceneSettingsID, InHostingApp) , PreviewScene(InPreviewScene)
683 Записывает в TabLabel значение LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")
684 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
685 Записывает в bIsSingleton значение true
687 Записывает в ViewMenuDescription значение LOCTEXT("AdvancedPreviewScene", "Preview Scene Settings")
688 Записывает в ViewMenuTooltip значение LOCTEXT("AdvancedPreviewScene_ToolTip", "Shows the advanced preview scene settings")
```

<a id="sym-1074045"></a>

## FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 691 · function

```
FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const FPersonaAdvancedPreviewSceneTabSettings & InDetailCustomizationSettings)
```

AST · строки 691–695

```
692 Инициализирует — : FAdvancedPreviewSceneTabSummoner(InHostingApp, InPreviewScene)
694 Записывает в DetailCustomizationSettings значение InDetailCustomizationSettings
```

<a id="sym-1074046"></a>

## FAdvancedPreviewSceneTabSummoner::CustomizePreviewSceneDescription

Source/Editor/Persona/Private/TabSpawners.cpp, строка 697 · function

```
TSharedRef<class IDetailCustomization> FAdvancedPreviewSceneTabSummoner::CustomizePreviewSceneDescription()
```

AST · строки 697–707

```
699 Объявляет — TSharedRef<IPersonaPreviewScene> PreviewSceneRef = PreviewScene.Pin().ToSharedRef();
700 Объявляет — FString SkeletonName;
701 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = PreviewSceneRef->GetPersonaToolkit()->GetEditableSkeleton();
702 Если (EditableSkeleton.IsValid())
704   Записывает в SkeletonName значение FAssetData(&EditableSkeleton->GetSkeleton()).GetExportTextName()
706 Возвращает MakeShareable(new FPreviewSceneDescriptionCustomization(SkeletonName, PreviewSceneRef->GetPersonaToolkit(), DetailCustomizationSettings))
```

<a id="sym-1074047"></a>

## FAdvancedPreviewSceneTabSummoner::CustomizePreviewMeshCollectionEntry

Source/Editor/Persona/Private/TabSpawners.cpp, строка 709 · function

```
TSharedRef<class IPropertyTypeCustomization> FAdvancedPreviewSceneTabSummoner::CustomizePreviewMeshCollectionEntry()
```

AST · строки 709–712

```
711 Возвращает MakeShareable(new FPreviewMeshCollectionEntryCustomization(PreviewScene.Pin().ToSharedRef()))
```

<a id="sym-1074048"></a>

## FAdvancedPreviewSceneTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 714 · function

```
TSharedRef<SWidget> FAdvancedPreviewSceneTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 714–726

```
716 Объявляет — TSharedRef<FAnimationEditorPreviewScene> PreviewSceneRef = StaticCastSharedRef<FAnimationEditorPreviewScene>(PreviewScene.Pin().ToSharedRef());
718 Объявляет — TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo> DetailsCustomizations;
719 Объявляет — TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo> PropertyTypeCustomizations;
721 Вызывает DetailsCustomizations.Add({ UPersonaPreviewSceneDescription::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(const_cast<FAdvancedPreviewSceneTabSummoner*>(this), &FAdvancedPreviewSceneTabSummoner::CustomizePreviewSceneDescription) })
722 Вызывает PropertyTypeCustomizations.Add({ FPreviewMeshCollectionEntry::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateSP(const_cast<FAdvancedPreviewSceneTabSummoner*>(this), &FAdvancedPreviewSceneTabSummoner::CustomizePreviewMeshCollectionEntry) })
724 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
725 Возвращает AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewSceneRef, PreviewSceneRef->GetPreviewSceneDescription(), DetailsCustomizations, PropertyTypeCustomizations)
```

<a id="sym-1074049"></a>

## FAdvancedPreviewSceneTabSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.cpp, строка 728 · function

```
FText FAdvancedPreviewSceneTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "AdvancedPreviewSettingsToolTip", "The Advanced Preview Settings tab will let you alter the preview scene's settings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает LOCTEXT("AdvancedPreviewSettingsToolTip", "The Advanced Preview Settings tab will let you alter the preview scene's settings.")
```

<a id="sym-1074050"></a>

## FPersonaDetailsTabSummoner::FPersonaDetailsTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 736 · function

```
FPersonaDetailsTabSummoner::FPersonaDetailsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,FOnDetailsCreated InOnDetailsCreated)
```

AST · строки 736–750

```
737 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::DetailsID, InHostingApp) , OnDetailsCreated(InOnDetailsCreated)
740 Записывает в TabLabel значение LOCTEXT("PersonaDetailsTab", "Details")
741 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
742 Записывает в bIsSingleton значение true
744 Записывает в ViewMenuDescription значение LOCTEXT("DetailsDescription", "Details")
745 Записывает в ViewMenuTooltip значение LOCTEXT("DetailsToolTip", "Shows the details tab for selected objects.")
747 Записывает в PersonaDetails значение SNew(SPersonaDetails)
749 Вызывает OnDetailsCreated.ExecuteIfBound(PersonaDetails->DetailsView.ToSharedRef())
```

<a id="sym-1074051"></a>

## FPersonaDetailsTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 752 · function

```
TSharedRef<SWidget> FPersonaDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат PersonaDetails.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает PersonaDetails.ToSharedRef()
```

<a id="sym-1074052"></a>

## FPersonaDetailsTabSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.cpp, строка 757 · function

```
FText FPersonaDetailsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "PersonaDetailsToolTip", "Edit the details of selected objects.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–760

```
759 Возвращает LOCTEXT("PersonaDetailsToolTip", "Edit the details of selected objects.")
```

<a id="sym-1074053"></a>

## SAssetPropertiesTabBody::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/TabSpawners.cpp, строка 769 · function

```
SAssetPropertiesTabBody::SLATE_BEGIN_ARGS(SAssetPropertiesTabBody)
```

AST · строки 769–769

```
769 Пустое тело функции.
```

<a id="sym-1074054"></a>

## SAssetPropertiesTabBody::Construct

Source/Editor/Persona/Private/TabSpawners.cpp, строка 781 · function

```
void SAssetPropertiesTabBody::Construct(const FArguments & InArgs)
```

AST · строки 781–788

```
783 Записывает в OnGetAsset значение InArgs._OnGetAsset
785 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments(), true, true)
787 Вызывает InArgs._OnDetailsCreated.ExecuteIfBound(PropertyView.ToSharedRef())
```

<a id="sym-1074055"></a>

## SAssetPropertiesTabBody::GetAssetDisplayNameVisibility

Source/Editor/Persona/Private/TabSpawners.cpp, строка 790 · function

```
EVisibility SAssetPropertiesTabBody::GetAssetDisplayNameVisibility() const
```

AST · строки 790–793

```
792 Возвращает (GetObjectToObserve() != NULL) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1074056"></a>

## SAssetPropertiesTabBody::GetAssetDisplayName

Source/Editor/Persona/Private/TabSpawners.cpp, строка 795 · function

```
FText SAssetPropertiesTabBody::GetAssetDisplayName() const
```

AST · строки 795–805

```
797 Если (UObject* Object = GetObjectToObserve())
799   Возвращает FText::FromString(Object->GetName())
801 Иначе
803   Возвращает FText::GetEmpty()
```

<a id="sym-1074057"></a>

## SAssetPropertiesTabBody::GetObjectToObserve

Source/Editor/Persona/Private/TabSpawners.cpp, строка 808 · function

```
UObject * SAssetPropertiesTabBody::GetObjectToObserve() const
```

AST · строки 808–815

```
810 Если (OnGetAsset.IsBound())
812   Возвращает OnGetAsset.Execute()
814 Возвращает nullptr
```

<a id="sym-1074058"></a>

## FAssetPropertiesSummoner::FAssetPropertiesSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 819 · function

```
FAssetPropertiesSummoner::FAssetPropertiesSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,FOnGetAsset InOnGetAsset,FOnDetailsCreated InOnDetailsCreated)
```

AST · строки 819–831

```
820 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimAssetPropertiesID, InHostingApp) , OnGetAsset(InOnGetAsset) , OnDetailsCreated(InOnDetailsCreated)
824 Записывает в TabLabel значение LOCTEXT("AssetProperties_TabTitle", "Asset Details")
825 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.AnimAssetDetails")
827 Записывает в bIsSingleton значение true
829 Записывает в ViewMenuDescription значение LOCTEXT("AssetProperties_MenuTitle", "Asset Details")
830 Записывает в ViewMenuTooltip значение LOCTEXT("AssetProperties_MenuToolTip", "Shows the asset properties")
```

<a id="sym-1074059"></a>

## FAssetPropertiesSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.cpp, строка 833 · function

```
TSharedPtr<SToolTip> FAssetPropertiesSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 833–836

```
835 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("AssetPropertiesTooltip", "The Asset Details tab lets you edit properties of the current asset (animation, blend space etc)."), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimationAssetDetail_Window"))
```

<a id="sym-1074060"></a>

## FAssetPropertiesSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 838 · function

```
TSharedRef<SWidget> FAssetPropertiesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 838–843

```
840 Возвращает SNew(SAssetPropertiesTabBody) .OnGetAsset(OnGetAsset) .OnDetailsCreated(OnDetailsCreated)
```

<a id="sym-1074061"></a>

## FAnimAttributeViewerTabSummoner::FAnimAttributeViewerTabSummoner

Source/Editor/Persona/Private/TabSpawners.cpp, строка 848 · function

```
FAnimAttributeViewerTabSummoner::FAnimAttributeViewerTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 848–860

```
849 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimAttributeViewID, InHostingApp) , PreviewScene(InPreviewScene)
852 Записывает в TabLabel значение LOCTEXT("AnimAttributeViewTabTitle", "Animation Attributes")
853 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimGraph.Attribute.Attributes.Icon")
855 Вызывает EnableTabPadding()
856 Записывает в bIsSingleton значение true
858 Записывает в ViewMenuDescription значение LOCTEXT("AnimAttributeTabView", "Animation Attributes")
859 Записывает в ViewMenuTooltip значение LOCTEXT("AnimAttributeTabView_ToolTip", "Shows the animation attribute viewer")
```

<a id="sym-1074062"></a>

## FAnimAttributeViewerTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.cpp, строка 862 · function

```
TSharedRef<SWidget> FAnimAttributeViewerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 862–865

```
864 Возвращает SNew(SAnimAttributeViewer, PreviewScene.Pin().ToSharedRef())
```

<a id="sym-1074063"></a>

## FPersonaModes::GetLocalizedMode

Source/Editor/Persona/Private/TabSpawners.h, строка 42 · function

```
FText FPersonaModes::GetLocalizedMode(const FName InMode)
```

AST · строки 42–59

```
44 Объявляет — static TMap< FName, FText > LocModes;
46 Если (LocModes.Num() == 0)
48   Вызывает LocModes.Add( SkeletonDisplayMode, NSLOCTEXT("PersonaModes", "SkeletonDisplayMode", "Skeleton") )
49   Вызывает LocModes.Add( MeshEditMode, NSLOCTEXT("PersonaModes", "MeshEditMode", "Mesh") )
50   Вызывает LocModes.Add( PhysicsEditMode, NSLOCTEXT("PersonaModes", "PhysicsEditMode", "Physics") )
51   Вызывает LocModes.Add( AnimationEditMode, NSLOCTEXT("PersonaModes", "AnimationEditMode", "Animation") )
52   Вызывает LocModes.Add( AnimBlueprintEditMode, NSLOCTEXT("PersonaModes", "AnimBlueprintEditMode", "Graph") )
55 Вызывает check( InMode != NAME_None )
56 Объявляет — const FText* OutDesc = LocModes.Find( InMode );
57 Вызывает check( OutDesc )
58 Возвращает *OutDesc
```

<a id="sym-1074064"></a>

## FPersonaModes::FPersonaModes

Source/Editor/Persona/Private/TabSpawners.h, строка 61 · function

```
FPersonaModes::FPersonaModes()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1074065"></a>

## FPersonaModeSharedData::FPersonaModeSharedData

Source/Editor/Persona/Private/TabSpawners.h, строка 69 · prototype

```
FPersonaModeSharedData::FPersonaModeSharedData()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074007)

<a id="sym-1074066"></a>

## FPersonaModeSharedData::Save

Source/Editor/Persona/Private/TabSpawners.h, строка 71 · prototype

```
void FPersonaModeSharedData::Save(const TSharedRef<FAnimationViewportClient> & InFromViewport)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074008)

<a id="sym-1074067"></a>

## FPersonaModeSharedData::Restore

Source/Editor/Persona/Private/TabSpawners.h, строка 72 · prototype

```
void FPersonaModeSharedData::Restore(const TSharedRef<FAnimationViewportClient> & InToViewport)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074009)

<a id="sym-1074068"></a>

## FPersonaAppMode::FPersonaAppMode

Source/Editor/Persona/Private/TabSpawners.h, строка 105 · prototype

```
FPersonaAppMode::FPersonaAppMode(TSharedPtr<class FPersona> InPersona,FName InModeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1074069"></a>

## FPersonaAppMode::RegisterTabFactories

Source/Editor/Persona/Private/TabSpawners.h, строка 109 · prototype

```
void FPersonaAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1074070"></a>

## FPersonaAppMode::PostActivateMode

Source/Editor/Persona/Private/TabSpawners.h, строка 110 · prototype

```
void FPersonaAppMode::PostActivateMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1074071"></a>

## FMorphTargetTabSummoner::FMorphTargetTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 126 · prototype

```
FMorphTargetTabSummoner::FMorphTargetTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,TSharedRef<IMorphTargetViewer> InViewerWidget)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074010)

<a id="sym-1074072"></a>

## FMorphTargetTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 128 · prototype

```
TSharedRef<SWidget> FMorphTargetTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074011)

<a id="sym-1074073"></a>

## FMorphTargetTabSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 131 · function

```
TSharedPtr<SToolTip> FMorphTargetTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 131–134

```
133 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("MorphTargetTooltip", "The Morph Target tab lets you preview any morph targets (aka blend shapes) available for the current mesh."), NULL, TEXT("Shared/Editors/Persona"), TEXT("MorphTarget_Window"))
```

<a id="sym-1074074"></a>

## FAnimCurveViewerTabSummoner::FAnimCurveViewerTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 146 · prototype

```
FAnimCurveViewerTabSummoner::FAnimCurveViewerTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedPtr<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected,bool bInSetCurveViewerReadOnly=true)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074012)

<a id="sym-1074075"></a>

## FAnimCurveViewerTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 148 · prototype

```
TSharedRef<SWidget> FAnimCurveViewerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074013)

<a id="sym-1074076"></a>

## FAnimCurveViewerTabSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 151 · function

```
TSharedPtr<SToolTip> FAnimCurveViewerTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 151–154

```
153 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("AnimCurveViewTooltip", "The Anim Curve Viewer tab lets you preview any animation curves available for the current mesh from preview asset."), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimCurveView_Window"))
```

<a id="sym-1074077"></a>

## FAnimCurveMetadataEditorTabSummoner::FAnimCurveMetadataEditorTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 169 · prototype

```
FAnimCurveMetadataEditorTabSummoner::FAnimCurveMetadataEditorTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,UObject * InMetadataHost,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074014)

<a id="sym-1074078"></a>

## FAnimCurveMetadataEditorTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 171 · prototype

```
TSharedRef<SWidget> FAnimCurveMetadataEditorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074015)

<a id="sym-1074079"></a>

## FAnimCurveMetadataEditorTabSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 173 · function

```
TSharedPtr<SToolTip> FAnimCurveMetadataEditorTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 173–176

```
175 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("AnimCurveMetadataEditorTooltip", "The Anim Curve Metadata Editor tab lets you add, remove, rename and edit curve metadata."), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimCurveMetadataEditor_Window"))
```

<a id="sym-1074080"></a>

## FAnimCurveMetadataEditorTabSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.h, строка 178 · function

```
FText FAnimCurveMetadataEditorTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "AnimCurveTabView_ToolTip", "Shows the animation curve debugger. This shows the state of animation curves.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LOCTEXT("AnimCurveTabView_ToolTip", "Shows the animation curve debugger. This shows the state of animation curves.")
```

<a id="sym-1074081"></a>

## FAnimationAssetBrowserSummoner::FAnimationAssetBrowserSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 194 · prototype

```
FAnimationAssetBrowserSummoner::FAnimationAssetBrowserSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FOnOpenNewAsset InOnOpenNewAsset,FOnAnimationSequenceBrowserCreated InOnAnimationSequenceBrowserCreated,bool bInShowHistory)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074016)

<a id="sym-1074082"></a>

## FAnimationAssetBrowserSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 196 · prototype

```
TSharedRef<SWidget> FAnimationAssetBrowserSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074017)

<a id="sym-1074083"></a>

## FAnimationAssetBrowserSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 199 · function

```
TSharedPtr<SToolTip> FAnimationAssetBrowserSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 199–202

```
201 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("AnimAssetBrowserTooltip", "The Asset Browser lets you browse all animation-related assets (animations, blend spaces etc)."), NULL, TEXT("Shared/Editors/Persona"), TEXT("AssetBrowser_Window"))
```

<a id="sym-1074084"></a>

## FPreviewViewportSummoner::FPreviewViewportSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 216 · prototype

```
FPreviewViewportSummoner::FPreviewViewportSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const FPersonaViewportArgs & InArgs,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074020)

<a id="sym-1074085"></a>

## FPreviewViewportSummoner::RegisterTabSpawner

Source/Editor/Persona/Private/TabSpawners.h, строка 218 · prototype

```
FTabSpawnerEntry & FPreviewViewportSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074022)

<a id="sym-1074086"></a>

## FPreviewViewportSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 219 · prototype

```
TSharedRef<SWidget> FPreviewViewportSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074021)

<a id="sym-1074087"></a>

## FRetargetSourcesTabSummoner::FRetargetSourcesTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 247 · prototype

```
FRetargetSourcesTabSummoner::FRetargetSourcesTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,FSimpleMulticastDelegate & InOnPostUndo)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074023)

<a id="sym-1074088"></a>

## FRetargetSourcesTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 252 · prototype

```
TSharedRef<SWidget> FRetargetSourcesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074024)

<a id="sym-1074089"></a>

## FRetargetSourcesTabSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 255 · function

```
TSharedPtr<SToolTip> FRetargetSourcesTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 255–258

```
257 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("RetargetSourceTooltip", "In this panel, you can manage Retarget Sources (for playing animations authored with varying proportions) and Compatible Skeletons (for playing animations from other skeletal meshes)."), NULL, TEXT("Shared/Editors/Persona"), TEXT("RetargetSources"))
```

<a id="sym-1074090"></a>

## SPersonaPreviewPropertyEditor::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/TabSpawners.h, строка 271 · function

```
SPersonaPreviewPropertyEditor::SLATE_BEGIN_ARGS(SPersonaPreviewPropertyEditor)
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-1074091"></a>

## SPersonaPreviewPropertyEditor::Construct

Source/Editor/Persona/Private/TabSpawners.h, строка 281 · prototype

```
void SPersonaPreviewPropertyEditor::Construct(const FArguments & InArgs,TSharedRef<IPersonaPreviewScene> InPreviewScene,TSharedRef<FBlueprintEditor> InBPEditor)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074025)

<a id="sym-1074092"></a>

## SPersonaPreviewPropertyEditor::GetObjectToObserve

Source/Editor/Persona/Private/TabSpawners.h, строка 284 · prototype

```
UObject * SPersonaPreviewPropertyEditor::GetObjectToObserve() const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074027)

Комментарий исходника

```
SSingleObjectDetailsPanel interface
```

<a id="sym-1074093"></a>

## SPersonaPreviewPropertyEditor::PopulateSlot

Source/Editor/Persona/Private/TabSpawners.h, строка 285 · prototype

```
TSharedRef<SWidget> SPersonaPreviewPropertyEditor::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074028)

<a id="sym-1074094"></a>

## SPersonaPreviewPropertyEditor::HandlePropertyChanged

Source/Editor/Persona/Private/TabSpawners.h, строка 289 · prototype

```
void SPersonaPreviewPropertyEditor::HandlePropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074030)

<a id="sym-1074095"></a>

## SPersonaPreviewPropertyEditor::HandleApplyChanges

Source/Editor/Persona/Private/TabSpawners.h, строка 290 · prototype

```
FReply SPersonaPreviewPropertyEditor::HandleApplyChanges()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074031)

<a id="sym-1074096"></a>

## FAnimBlueprintPreviewEditorSummoner::FAnimBlueprintPreviewEditorSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 311 · prototype

```
FAnimBlueprintPreviewEditorSummoner::FAnimBlueprintPreviewEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074032)

<a id="sym-1074097"></a>

## FAnimBlueprintPreviewEditorSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 313 · prototype

```
TSharedRef<SWidget> FAnimBlueprintPreviewEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074033)

<a id="sym-1074098"></a>

## FAnimBlueprintPreviewEditorSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.h, строка 315 · prototype

```
FText FAnimBlueprintPreviewEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074034)

<a id="sym-1074099"></a>

## FAnimBlueprintPreviewEditorSummoner::IsEditorVisible

Source/Editor/Persona/Private/TabSpawners.h, строка 319 · prototype

```
EVisibility FAnimBlueprintPreviewEditorSummoner::IsEditorVisible(EAnimBlueprintEditorMode::Type Mode) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074035)

Комментарий исходника

```
Delegates to customize tab look based on selected mode
```

<a id="sym-1074100"></a>

## FAnimBlueprintPreviewEditorSummoner::IsChecked

Source/Editor/Persona/Private/TabSpawners.h, строка 320 · prototype

```
ECheckBoxState FAnimBlueprintPreviewEditorSummoner::IsChecked(EAnimBlueprintEditorMode::Type Mode) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074036)

<a id="sym-1074101"></a>

## FAnimBlueprintPreviewEditorSummoner::OnCheckedChanged

Source/Editor/Persona/Private/TabSpawners.h, строка 323 · prototype

```
void FAnimBlueprintPreviewEditorSummoner::OnCheckedChanged(ECheckBoxState NewType,EAnimBlueprintEditorMode::Type Mode)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074037)

Комментарий исходника

```
Handle changing of editor mode
```

<a id="sym-1074102"></a>

## FAnimBlueprintParentPlayerEditorSummoner::FAnimBlueprintParentPlayerEditorSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 335 · prototype

```
FAnimBlueprintParentPlayerEditorSummoner::FAnimBlueprintParentPlayerEditorSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditor,FSimpleMulticastDelegate & InOnPostUndo)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074038)

<a id="sym-1074103"></a>

## FAnimBlueprintParentPlayerEditorSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 337 · prototype

```
TSharedRef<SWidget> FAnimBlueprintParentPlayerEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074039)

<a id="sym-1074104"></a>

## FAnimBlueprintParentPlayerEditorSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.h, строка 338 · prototype

```
FText FAnimBlueprintParentPlayerEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074040)

<a id="sym-1074105"></a>

## FPoseWatchManagerSummoner::FPoseWatchManagerSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 350 · prototype

```
FPoseWatchManagerSummoner::FPoseWatchManagerSummoner(TSharedPtr<class FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074041)

<a id="sym-1074106"></a>

## FPoseWatchManagerSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 352 · prototype

```
TSharedRef<SWidget> FPoseWatchManagerSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074042)

<a id="sym-1074107"></a>

## FPoseWatchManagerSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.h, строка 353 · prototype

```
FText FPoseWatchManagerSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074043)

<a id="sym-1074108"></a>

## FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 366 · prototype

```
FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074044)

<a id="sym-1074109"></a>

## FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 367 · prototype

```
FAdvancedPreviewSceneTabSummoner::FAdvancedPreviewSceneTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const FPersonaAdvancedPreviewSceneTabSettings & InDetailCustomizationSettings)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074045)

<a id="sym-1074110"></a>

## FAdvancedPreviewSceneTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 369 · prototype

```
TSharedRef<SWidget> FAdvancedPreviewSceneTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074048)

<a id="sym-1074111"></a>

## FAdvancedPreviewSceneTabSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.h, строка 370 · prototype

```
FText FAdvancedPreviewSceneTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074049)

<a id="sym-1074112"></a>

## FAdvancedPreviewSceneTabSummoner::CustomizePreviewSceneDescription

Source/Editor/Persona/Private/TabSpawners.h, строка 374 · prototype

```
TSharedRef<class IDetailCustomization> FAdvancedPreviewSceneTabSummoner::CustomizePreviewSceneDescription()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074046)

Комментарий исходника

```
Customize the details of the scene setup object
```

<a id="sym-1074113"></a>

## FAdvancedPreviewSceneTabSummoner::CustomizePreviewMeshCollectionEntry

Source/Editor/Persona/Private/TabSpawners.h, строка 377 · prototype

```
TSharedRef<class IPropertyTypeCustomization> FAdvancedPreviewSceneTabSummoner::CustomizePreviewMeshCollectionEntry()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074047)

Комментарий исходника

```
Customize a preview mesh collection entry
```

<a id="sym-1074114"></a>

## FPersonaDetailsTabSummoner::FPersonaDetailsTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 390 · prototype

```
FPersonaDetailsTabSummoner::FPersonaDetailsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,FOnDetailsCreated InOnDetailsCreated)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074050)

<a id="sym-1074115"></a>

## FPersonaDetailsTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 391 · prototype

```
TSharedRef<SWidget> FPersonaDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074051)

<a id="sym-1074116"></a>

## FPersonaDetailsTabSummoner::GetTabToolTipText

Source/Editor/Persona/Private/TabSpawners.h, строка 392 · prototype

```
FText FPersonaDetailsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074052)

<a id="sym-1074117"></a>

## FAssetPropertiesSummoner::FAssetPropertiesSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 404 · prototype

```
FAssetPropertiesSummoner::FAssetPropertiesSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,FOnGetAsset InOnGetAsset,FOnDetailsCreated InOnDetailsCreated)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074058)

<a id="sym-1074118"></a>

## FAssetPropertiesSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 407 · prototype

```
TSharedRef<SWidget> FAssetPropertiesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074060)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1074119"></a>

## FAssetPropertiesSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 408 · prototype

```
TSharedPtr<SToolTip> FAssetPropertiesSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074059)

<a id="sym-1074120"></a>

## FAnimAttributeViewerTabSummoner::FAnimAttributeViewerTabSummoner

Source/Editor/Persona/Private/TabSpawners.h, строка 422 · prototype

```
FAnimAttributeViewerTabSummoner::FAnimAttributeViewerTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074061)

<a id="sym-1074121"></a>

## FAnimAttributeViewerTabSummoner::CreateTabBody

Source/Editor/Persona/Private/TabSpawners.h, строка 424 · prototype

```
TSharedRef<SWidget> FAnimAttributeViewerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074062)

<a id="sym-1074122"></a>

## FAnimAttributeViewerTabSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/TabSpawners.h, строка 427 · function

```
TSharedPtr<SToolTip> FAnimAttributeViewerTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 427–430

```
429 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("AnimAttributeViewTooltip", "The Animation Attribute Viewer tab lets you preview any Animation Attributes resulting from evaluating the current preview asset."), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimAttributeView_Window"))
```

<a id="sym-1074123"></a>

## UE::Persona::ViewportToolbar::MakeShowBonesMenuSection

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMakeShowBonesMenuSection.cpp, строка 16 · function

```
void UE::Persona::ViewportToolbar::MakeShowBonesMenuSection(UToolMenu * ToolMenu,const EShowBonesMenuEntryFlags Flags)
```

AST · строки 16–103

```
18 Если (!ensureMsgf(FAnimViewportShowCommands::IsRegistered(), TEXT("FAnimViewportShowCommands needs to be registered for it to MakeShowBonesMenuSection")))
20   Завершает вызов без значения
23 Если (!ToolMenu)
25   Завершает вызов без значения
28 Объявляет — const TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = [ToolMenu]() -> TSharedPtr<SAnimationEditorViewportTabBody> { if (UAnimViewportContext* const AnimViewportContext = ToolMenu->FindContext<UAnimViewportContext>()) { return AnimViewportContext->ViewportTabBody.Pin(); } return nullptr; }();
38 Если (!AnimEditorViewportTab.IsValid())
40   Завершает вызов без значения
43 Объявляет — FToolMenuSection& Section = ToolMenu->AddSection( "AnimViewportPreviewHierarchyBoneDraw", LOCTEXT("CharacterMenu_Actions_BoneDrawing", "Bone Drawing") );
47 Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::BoneSize))
50   Объявляет — TSharedPtr<SWidget> BoneSizeWidget = SNew(UE::AnimationEditor::SBoneDrawSizeSetting) .AnimEditorViewport(AnimEditorViewportTab);
54   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "BoneDrawSize", BoneSizeWidget.ToSharedRef(), LOCTEXT("CharacterMenu_Actions_BoneDrawSize", "Bone Draw Size:") ))
59 Если (Flags == (EShowBonesMenuEntryFlags::DrawAll | EShowBonesMenuEntryFlags::DrawNone) || Flags == (EShowBonesMenuEntryFlags::DrawAll | EShowBonesMenuEntryFlags::DrawNone | EShowBonesMenuEntryFlags::BoneSize))
63   Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ToggleShowBoneDrawAll)
65 Иначе
67   Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::DrawAll))
70     Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneDrawAll)
73   Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::DrawSelected))
76     Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneDrawSelected)
79   Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::DrawSelectedAndParents))
82     Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneDrawSelectedAndParents)
85   Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::DrawSelectedAndChildren))
88     Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneDrawSelectedAndChildren)
91   Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::DrawSelectedAndParentsAndChildren))
94     Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneDrawSelectedAndParentsAndChildren)
97   Если (Flags == EShowBonesMenuEntryFlags::AllFlags || EnumHasAnyFlags(Flags, EShowBonesMenuEntryFlags::DrawNone))
100     Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneDrawNone)
```

<a id="sym-1074124"></a>

## UE::Persona::ViewportToolbar::MakeShowBonesMenuSection::__anone5cbc6c60102

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMakeShowBonesMenuSection.cpp, строка 29 · function

```
TSharedPtr<SAnimationEditorViewportTabBody> UE::Persona::ViewportToolbar::MakeShowBonesMenuSection::__anone5cbc6c60102()
```

Лямбда AST · строки 29–36

```
28 Захват лямбды — [ToolMenu]
30 Если (UAnimViewportContext* const AnimViewportContext = ToolMenu->FindContext<UAnimViewportContext>())
32   Возвращает AnimViewportContext->ViewportTabBody.Pin()
35 Возвращает nullptr
```

<a id="sym-1074125"></a>

## UE::Persona::ViewportToolbar::ENUM_CLASS_FLAGS

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMakeShowBonesMenuSection.h, строка 25 · prototype

```
UE::Persona::ViewportToolbar::ENUM_CLASS_FLAGS(EShowBonesMenuEntryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1074126"></a>

## UE::Persona::ViewportToolbar::MakeShowBonesMenuSection

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMakeShowBonesMenuSection.h, строка 28 · prototype

```
void UE::Persona::ViewportToolbar::MakeShowBonesMenuSection(UToolMenu * ToolMenu,const EShowBonesMenuEntryFlags Flags=EShowBonesMenuEntryFlags::AllFlags)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074123)

Комментарий исходника

```
Creates the Show Bones section in a tool menu, optionally with flags what to show
```

<a id="sym-1074127"></a>

## UE::AnimationEditor::Private::MakeBoneAsCameraWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 40 · function

```
TSharedRef<SWidget> UE::AnimationEditor::Private::MakeBoneAsCameraWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InViewport,const TWeakPtr<SComboButton> & InWeakComboButton)
```

AST · строки 40–110

```
42 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> Viewport = InViewport.Pin();
44 Если (!Viewport)
46   Возвращает SNullWidget::NullWidget
49 Объявляет — TSharedPtr<SEditorViewport> ViewportWidget = Viewport->GetViewportWidget();
51 Если (!ViewportWidget || !ViewportWidget->GetViewportClient())
53   Возвращает SNullWidget::NullWidget
56 Объявляет — TSharedPtr<SBoneTreeMenu> BoneTreeMenu;
60 Объявляет — TSharedRef<SWidget> MenuWidget = SNew(SBox) .MaxDesiredHeight(400.0f) [ SAssignNew(BoneTreeMenu, SBoneTreeMenu) .bShowVirtualBones(true) .OnBoneSelectionChanged_Lambda( [ViewportWeak = Viewport.ToWeakPtr()](FName InBoneName) { TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin(); if (!Viewport) { return; } Viewport->SetCameraFollowMode(EAnimationViewportCameraFollowMode::BoneAsCamera, InBoneName); FSlateApplication::Get().DismissAllMenus(); if (const TSharedPtr<IPinnedCommandList>& PinnedCommands = Viewport->GetPinnedCommands()) { PinnedCommands->SetStyle(&FAppStyle::Get(), TEXT("ViewportPinnedCommandList")); PinnedCommands->AddCustomWidget(TEXT("BoneAsCameraWidget")); } }) .SelectedBone(Viewport->GetCameraFollowBoneName()) .OnGetReferenceSkeleton_Lambda( [ViewportWeak = Viewport.ToWeakPtr()]() -> const FReferenceSkeleton& { static FReferenceSkeleton EmptySkeleton; if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { if (USkeletalMesh* PreviewMesh = Viewport->GetPreviewScene()->GetPreviewMesh()) { return PreviewMesh->GetRefSkeleton(); } } return EmptySkeleton; }) ];
104 Если (TSharedPtr<SComboButton> ComboButton = InWeakComboButton.Pin())
106   Вызывает ComboButton->SetMenuContentWidgetToFocus(BoneTreeMenu->GetFilterTextWidget())
109 Возвращает MenuWidget
```

<a id="sym-1074128"></a>

## UE::AnimationEditor::Private::MakeBoneAsCameraWidget::__anonc8bc0e4e0102

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 68 · function

```
UE::AnimationEditor::Private::MakeBoneAsCameraWidget::__anonc8bc0e4e0102(FName InBoneName)
```

Лямбда AST · строки 68–84

```
67 Захват лямбды — [ViewportWeak = Viewport.ToWeakPtr()]
69 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin();
70 Если (!Viewport)
72   Завершает вызов без значения
75 Вызывает Viewport->SetCameraFollowMode(EAnimationViewportCameraFollowMode::BoneAsCamera, InBoneName)
77 Вызывает FSlateApplication::Get().DismissAllMenus()
79 Если (const TSharedPtr<IPinnedCommandList>& PinnedCommands = Viewport->GetPinnedCommands())
81   Вызывает PinnedCommands->SetStyle(&FAppStyle::Get(), TEXT("ViewportPinnedCommandList"))
82   Вызывает PinnedCommands->AddCustomWidget(TEXT("BoneAsCameraWidget"))
```

<a id="sym-1074129"></a>

## UE::AnimationEditor::Private::MakeBoneAsCameraWidget::__anonc8bc0e4e0202

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 88 · function

```
const FReferenceSkeleton & UE::AnimationEditor::Private::MakeBoneAsCameraWidget::__anonc8bc0e4e0202()
```

Лямбда AST · строки 88–100

```
87 Захват лямбды — [ViewportWeak = Viewport.ToWeakPtr()]
89 Объявляет — static FReferenceSkeleton EmptySkeleton;
91 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
93   Если (USkeletalMesh* PreviewMesh = Viewport->GetPreviewScene()->GetPreviewMesh())
95     Возвращает PreviewMesh->GetRefSkeleton()
99 Возвращает EmptySkeleton
```

<a id="sym-1074130"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraAxisRadioButton

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 113 · function

```
TSharedRef<SWidget> UE::AnimationEditor::Private::SetupBoneAsCameraAxisRadioButton(TSharedPtr<SAnimationEditorViewportTabBody> & ViewportTab,const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,FAnimationViewportClient::EDirection Direction,EAxis::Type Axis)
```

AST · строки 113–149

```
120 Объявляет — auto IsCheckedLambda = [ViewportWeak = ViewportTab.ToWeakPtr(), Direction, Axis]() //IsChecked { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { const bool bIsSameAxis = Viewport->GetBoneAsCameraAxis(Direction) == Axis; return bIsSameAxis ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; };
131 Объявляет — auto OnStateChangedLambda = [ViewportWeak = ViewportTab.ToWeakPtr(), Direction, Axis](ECheckBoxState State) //Exec { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { Viewport->SetBoneAsCameraAxis(Direction, Axis); } };
139 Объявляет — const ISlateStyle* StyleSet = FSlateStyleRegistry::FindSlateStyle("CoreStyle");
141 Объявляет — TSharedRef<SWidget> Button = SNew(SCheckBox) .Visibility(EVisibility::Visible) .Style(StyleSet, "Menu.RadioButton") .IsChecked_Lambda(IsCheckedLambda) .OnCheckStateChanged_Lambda(OnStateChangedLambda);
148 Возвращает Button
```

<a id="sym-1074131"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraAxisRadioButton::__anonc8bc0e4e0302

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 121 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraAxisRadioButton::__anonc8bc0e4e0302()
```

Лямбда AST · строки 121–129

```
120 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr(), Direction, Axis]
122 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
124   Объявляет — const bool bIsSameAxis = Viewport->GetBoneAsCameraAxis(Direction) == Axis;
125   Возвращает bIsSameAxis ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
128 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1074132"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraAxisRadioButton::__anonc8bc0e4e0402

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 132 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraAxisRadioButton::__anonc8bc0e4e0402(ECheckBoxState State)
```

Лямбда AST · строки 132–137

```
131 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr(), Direction, Axis]
133 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
135   Вызывает Viewport->SetBoneAsCameraAxis(Direction, Axis)
```

<a id="sym-1074133"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraForward

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 151 · function

```
void UE::AnimationEditor::Private::SetupBoneAsCameraForward(FToolMenuSection & Section,TSharedPtr<SAnimationEditorViewportTabBody> & ViewportTab)
```

AST · строки 151–229

```
153 Объявляет — TSharedRef<SWidget> XRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraForwardX", LOCTEXT("BoneAsCameraForwardSectionX_Label", "X"), LOCTEXT("BoneAsCameraForwardSectionX_ToolTip", "Select X bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Forward, EAxis::Type::X);
160 Объявляет — TSharedRef<SWidget> YRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraForwardY", LOCTEXT("BoneAsCameraForwardSectionY_Label", "Y"), LOCTEXT("BoneAsCameraForwardSectionY_ToolTip", "Select Y bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Forward, EAxis::Type::Y);
167 Объявляет — TSharedRef<SWidget> ZRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraForwardZ", LOCTEXT("BoneAsCameraForwardSectionZ_Label", "Z"), LOCTEXT("BoneAsCameraForwardSectionZ_ToolTip", "Select Z bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Forward, EAxis::Type::Z);
174 Объявляет — TSharedRef<SWidget> CheckboxRow = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ XRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraForwardRadioButtonTextX", "X")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ YRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraForwardRadioButtonTextY", "Y")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ ZRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraForwardRadioButtonTextZ", "Z")) ];
227 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("BoneAsCameraForwardAxisWidget", CheckboxRow, FText()))
```

<a id="sym-1074134"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraRight

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 231 · function

```
void UE::AnimationEditor::Private::SetupBoneAsCameraRight(FToolMenuSection & Section,TSharedPtr<SAnimationEditorViewportTabBody> & ViewportTab)
```

AST · строки 231–308

```
233 Объявляет — TSharedRef<SWidget> XRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraRightX", LOCTEXT("BoneAsCameraRightSectionX_Label", "X"), LOCTEXT("BoneAsCameraRightSectionX_ToolTip", "Select X bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Right, EAxis::Type::X);
240 Объявляет — TSharedRef<SWidget> YRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraRightY", LOCTEXT("BoneAsCameraRightSectionY_Label", "Y"), LOCTEXT("BoneAsCameraRightSectionY_ToolTip", "Select Y bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Right, EAxis::Type::Y);
247 Объявляет — TSharedRef<SWidget> ZRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraRightZ", LOCTEXT("BoneAsCameraRightSectionZ_Label", "Z"), LOCTEXT("BoneAsCameraRightSectionZ_ToolTip", "Select Z bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Right, EAxis::Type::Z);
254 Объявляет — TSharedRef<SWidget> CheckboxRow = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ XRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraRightRadioButtonTextX", "X")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ YRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraRightRadioButtonTextY", "Y")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ ZRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraRightRadioButtonTextZ", "Z")) ];
307 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("BoneAsCameraRightAxisWidget", CheckboxRow, FText()))
```

<a id="sym-1074135"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraUp

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 310 · function

```
void UE::AnimationEditor::Private::SetupBoneAsCameraUp(FToolMenuSection & Section,TSharedPtr<SAnimationEditorViewportTabBody> & ViewportTab)
```

AST · строки 310–387

```
312 Объявляет — TSharedRef<SWidget> XRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraUpX", LOCTEXT("BoneAsCameraUpSectionX_Label", "X"), LOCTEXT("BoneAsCameraUpSectionX_ToolTip", "Select X bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Up, EAxis::Type::X);
319 Объявляет — TSharedRef<SWidget> YRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraUpY", LOCTEXT("BoneAsCameraUpSectionY_Label", "Y"), LOCTEXT("BoneAsCameraUpSectionY_ToolTip", "Select Y bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Up, EAxis::Type::Y);
326 Объявляет — TSharedRef<SWidget> ZRadioButton = SetupBoneAsCameraAxisRadioButton(ViewportTab, "CameraUpZ", LOCTEXT("BoneAsCameraUpSectionZ_Label", "Z"), LOCTEXT("BoneAsCameraUpSectionZ_ToolTip", "Select Z bone axis to use as camera forward"), FAnimationViewportClient::EDirection::Up, EAxis::Type::Z);
333 Объявляет — TSharedRef<SWidget> CheckboxRow = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ XRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraUpRadioButtonTextX", "X")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ YRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraUpRadioButtonTextY", "Y")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 0, 0)) [ ZRadioButton ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(10, 0, 50, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CameraUpRadioButtonTextZ", "Z")) ];
386 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("BoneAsCameraUpAxisWidget", CheckboxRow, FText()))
```

<a id="sym-1074136"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 389 · function

```
void UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset(FToolMenuSection & Section,TSharedPtr<SAnimationEditorViewportTabBody> & ViewportTab)
```

AST · строки 389–440

```
391 Объявляет — const TSharedRef<SWidget> CameraOffsets = SNew(SNumericVectorInputBox<double>) .IsEnabled(true) .Vector_Lambda([ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { return Viewport->GetBoneAsCameraPositionOffset(); } return UE::Math::TVector<double>::Zero(); } ) .OnXChanged_Lambda( [ViewportWeak = ViewportTab.ToWeakPtr()](double Value) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { UE::Math::TVector<double> Offset = Viewport->GetBoneAsCameraPositionOffset(); Offset.SetComponentForAxis(EAxis::Type::X, Value); Viewport->SetBoneAsCameraPositionOffset(Offset); } } ) .OnYChanged_Lambda( [ViewportWeak = ViewportTab.ToWeakPtr()](double Value) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { UE::Math::TVector<double> Offset = Viewport->GetBoneAsCameraPositionOffset(); Offset.SetComponentForAxis(EAxis::Type::Y, Value); Viewport->SetBoneAsCameraPositionOffset(Offset); } } ) .OnZChanged_Lambda( [ViewportWeak = ViewportTab.ToWeakPtr()](double Value) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { UE::Math::TVector<double> Offset = Viewport->GetBoneAsCameraPositionOffset(); Offset.SetComponentForAxis(EAxis::Type::Z, Value); Viewport->SetBoneAsCameraPositionOffset(Offset); } } ) .AllowSpin(true);
439 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("BoneAsCameraPositionOffsetWidget", CameraOffsets, FText()))
```

<a id="sym-1074137"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0502

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 395 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0502()
```

Лямбда AST · строки 395–402

```
394 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
396 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
398   Возвращает Viewport->GetBoneAsCameraPositionOffset()
401 Возвращает UE::Math::TVector<double>::Zero()
```

<a id="sym-1074138"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0602

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 406 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0602(double Value)
```

Лямбда AST · строки 406–413

```
405 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
407 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
409   Объявляет — UE::Math::TVector<double> Offset = Viewport->GetBoneAsCameraPositionOffset();
410   Вызывает Offset.SetComponentForAxis(EAxis::Type::X, Value)
411   Вызывает Viewport->SetBoneAsCameraPositionOffset(Offset)
```

<a id="sym-1074139"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0702

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 417 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0702(double Value)
```

Лямбда AST · строки 417–424

```
416 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
418 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
420   Объявляет — UE::Math::TVector<double> Offset = Viewport->GetBoneAsCameraPositionOffset();
421   Вызывает Offset.SetComponentForAxis(EAxis::Type::Y, Value)
422   Вызывает Viewport->SetBoneAsCameraPositionOffset(Offset)
```

<a id="sym-1074140"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0802

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 428 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset::__anonc8bc0e4e0802(double Value)
```

Лямбда AST · строки 428–435

```
427 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
429 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
431   Объявляет — UE::Math::TVector<double> Offset = Viewport->GetBoneAsCameraPositionOffset();
432   Вызывает Offset.SetComponentForAxis(EAxis::Type::Z, Value)
433   Вызывает Viewport->SetBoneAsCameraPositionOffset(Offset)
```

<a id="sym-1074141"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 442 · function

```
void UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset(FToolMenuSection & Section,TSharedPtr<SAnimationEditorViewportTabBody> & ViewportTab)
```

AST · строки 442–494

```
444 Объявляет — const TSharedRef<SWidget> CameraOffsets = SNew(SNumericVectorInputBox<double>) .IsEnabled(true) .Vector_Lambda([ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { const FRotator Offset = Viewport->GetBoneAsCameraRotationOffset(); return FVector(Offset.Roll, Offset.Pitch, Offset.Yaw); } return UE::Math::TVector<double>::Zero(); } ) .OnXChanged_Lambda( [ViewportWeak = ViewportTab.ToWeakPtr()](double Value) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { FRotator Offset = Viewport->GetBoneAsCameraRotationOffset(); Offset.SetComponentForAxis(EAxis::Type::X, Value); Viewport->SetBoneAsCameraRotationOffset(Offset); } } ) .OnYChanged_Lambda( [ViewportWeak = ViewportTab.ToWeakPtr()](double Value) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { FRotator Offset = Viewport->GetBoneAsCameraRotationOffset(); Offset.SetComponentForAxis(EAxis::Type::Y, Value); Viewport->SetBoneAsCameraRotationOffset(Offset); } } ) .OnZChanged_Lambda( [ViewportWeak = ViewportTab.ToWeakPtr()](double Value) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { FRotator Offset = Viewport->GetBoneAsCameraRotationOffset(); Offset.SetComponentForAxis(EAxis::Type::Z, Value); Viewport->SetBoneAsCameraRotationOffset(Offset); } } ) .AllowSpin(true);
493 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("BoneAsCameraRotationOffsetWidget", CameraOffsets, FText()))
```

<a id="sym-1074142"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0902

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 448 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0902()
```

Лямбда AST · строки 448–456

```
447 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
449 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
451   Объявляет — const FRotator Offset = Viewport->GetBoneAsCameraRotationOffset();
452   Возвращает FVector(Offset.Roll, Offset.Pitch, Offset.Yaw)
455 Возвращает UE::Math::TVector<double>::Zero()
```

<a id="sym-1074143"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0a02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 460 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0a02(double Value)
```

Лямбда AST · строки 460–467

```
459 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
461 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
463   Объявляет — FRotator Offset = Viewport->GetBoneAsCameraRotationOffset();
464   Вызывает Offset.SetComponentForAxis(EAxis::Type::X, Value)
465   Вызывает Viewport->SetBoneAsCameraRotationOffset(Offset)
```

<a id="sym-1074144"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0b02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 471 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0b02(double Value)
```

Лямбда AST · строки 471–478

```
470 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
472 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
474   Объявляет — FRotator Offset = Viewport->GetBoneAsCameraRotationOffset();
475   Вызывает Offset.SetComponentForAxis(EAxis::Type::Y, Value)
476   Вызывает Viewport->SetBoneAsCameraRotationOffset(Offset)
```

<a id="sym-1074145"></a>

## UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0c02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 482 · function

```
UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset::__anonc8bc0e4e0c02(double Value)
```

Лямбда AST · строки 482–489

```
481 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
483 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
485   Объявляет — FRotator Offset = Viewport->GetBoneAsCameraRotationOffset();
486   Вызывает Offset.SetComponentForAxis(EAxis::Type::Z, Value)
487   Вызывает Viewport->SetBoneAsCameraRotationOffset(Offset)
```

<a id="sym-1074146"></a>

## UE::AnimationEditor::Private::GetAnimationEditorViewportTab

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 496 · function

```
TSharedPtr<SAnimationEditorViewportTabBody> UE::AnimationEditor::Private::GetAnimationEditorViewportTab(const UToolMenu * InMenu)
```

AST · строки 496–507

```
498 Если (InMenu)
500   Если (UAnimViewportContext* const AnimViewportContext = InMenu->FindContext<UAnimViewportContext>())
502     Возвращает AnimViewportContext->ViewportTabBody.Pin()
506 Возвращает nullptr
```

<a id="sym-1074147"></a>

## UE::AnimationEditor::Private::GetAnimationEditorViewportTab

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 510 · function

```
TSharedPtr<SAnimationEditorViewportTabBody> UE::AnimationEditor::Private::GetAnimationEditorViewportTab(const FToolMenuSection & InDynamicSection)
```

AST · строки 510–518

```
512 Если (UAnimViewportContext* const AnimViewportContext = InDynamicSection.FindContext<UAnimViewportContext>())
514   Возвращает AnimViewportContext->ViewportTabBody.Pin()
517 Возвращает nullptr
```

<a id="sym-1074148"></a>

## UE::AnimationEditor::Private::PopulateLODSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 520 · function

```
void UE::AnimationEditor::Private::PopulateLODSubmenu(UToolMenu * InMenu)
```

AST · строки 520–615

```
522 Если (!InMenu)
524   Завершает вызов без значения
527 Объявляет — const TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = GetAnimationEditorViewportTab(InMenu);
528 Если (!AnimEditorViewportTab)
530   Завершает вызов без значения
533 Объявляет — const FAnimViewportLODCommands& Actions = FAnimViewportLODCommands::Get();
535 Объявляет — const TWeakObjectPtr<const USkeletalMesh> PreviewMeshWeak = AnimEditorViewportTab->GetPreviewScene()->GetPreviewMesh();
537 Объявляет — auto IsLODSimplified = [PreviewMeshWeak](const int32 InLODId) -> bool { if (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin()) { return !PreviewMeshPinned->IsCompiling() && PreviewMeshPinned->IsValidLODIndex(InLODId) && PreviewMeshPinned->GetLODInfo(InLODId)->bHasBeenSimplified; } return false; };
548 Объявляет — auto GetLODStatusExtraLabel = [IsLODSimplified, PreviewMeshWeak](const int32 InLODId) -> FText { if (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin()) { if (IsLODSimplified(InLODId)) { if (PreviewMeshPinned->HasMeshDescription(InLODId)) { return LOCTEXT("LODStatus_Inline", " (Inline Reduced)"); } return LOCTEXT("LODStatus_Generated", " (Generated)"); } } return FText::GetEmpty(); };
565 Объявляет — auto GetLODStatusExtraTooltip = [IsLODSimplified, PreviewMeshWeak](const int32 InLODId) -> FText { if (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin()) { if (IsLODSimplified(InLODId)) { if (PreviewMeshPinned->HasMeshDescription(InLODId)) { return LOCTEXT("LODStatusTooltip_Inline", "Generated from the editable geometry stored on this LOD but has been simplified in place."); } const int32 BaseLOD = PreviewMeshPinned->GetLODInfo(InLODId)->ReductionSettings.BaseLOD; return FText::Format(LOCTEXT("LODStatusTooltip_Generated", "Generated from a reduced version of LOD {0}.\nIt contains no editable geometry."), FText::AsNumber(BaseLOD)); } } return LOCTEXT("LODStatusTooltip_Default", "Generated from the editable geometry stored on this LOD with no simplification applied."); };
585 Объявляет — FToolMenuSection& LODSection = InMenu->AddSection("AnimViewportPreviewLODs", LOCTEXT("ShowLOD_PreviewLabel", "Preview LODs"));
588 Вызывает LODSection.AddMenuEntry(Actions.LODDebug)
589 Вызывает LODSection.AddMenuEntry(Actions.LODAuto)
590 Вызывает LODSection.AddMenuEntry(Actions.LOD0)
592 Объявляет — const int32 LODCount = AnimEditorViewportTab->GetLODModelCount();
593 Цикл — for (int32 LODId = 1; LODId < LODCount; ++LODId)
595   Объявляет — const FText LODNumber = FText::AsNumber(LODId);
596   Объявляет — const FText TitleLabel = FText::Format(LOCTEXT("LODFmt", "LOD {0}{1}"), LODNumber, GetLODStatusExtraLabel(LODId));
597   Объявляет — const FText TooltipText = FText::Format(LOCTEXT("LODTooltip", "Force select LOD {0}.\n\n{1}"), LODNumber, GetLODStatusExtraTooltip(LODId));
599   Объявляет — FUIAction Action( FExecuteAction::CreateSP( AnimEditorViewportTab.ToSharedRef(), &SAnimationEditorViewportTabBody::OnSetLODModel, LODId + 1 ), FCanExecuteAction(), FIsActionChecked::CreateSP( AnimEditorViewportTab.ToSharedRef(), &SAnimationEditorViewportTabBody::IsLODModelSelected, LODId + 1 ) );
609   Вызывает LODSection.AddMenuEntry( FName(TitleLabel.ToString()), TitleLabel, TooltipText, FSlateIcon(), Action, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1074149"></a>

## UE::AnimationEditor::Private::PopulateLODSubmenu::__anonc8bc0e4e0d02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 538 · function

```
bool UE::AnimationEditor::Private::PopulateLODSubmenu::__anonc8bc0e4e0d02(const int32 InLODId)
```

Лямбда AST · строки 538–546

```
537 Захват лямбды — [PreviewMeshWeak]
539 Если (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin())
541   Возвращает !PreviewMeshPinned->IsCompiling() && PreviewMeshPinned->IsValidLODIndex(InLODId) && PreviewMeshPinned->GetLODInfo(InLODId)->bHasBeenSimplified
545 Возвращает false
```

<a id="sym-1074150"></a>

## UE::AnimationEditor::Private::PopulateLODSubmenu::__anonc8bc0e4e0e02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 549 · function

```
FText UE::AnimationEditor::Private::PopulateLODSubmenu::__anonc8bc0e4e0e02(const int32 InLODId)
```

Лямбда AST · строки 549–563

```
548 Захват лямбды — [IsLODSimplified, PreviewMeshWeak]
550 Если (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin())
552   Если (IsLODSimplified(InLODId))
554     Если (PreviewMeshPinned->HasMeshDescription(InLODId))
556       Возвращает LOCTEXT("LODStatus_Inline", " (Inline Reduced)")
559     Возвращает LOCTEXT("LODStatus_Generated", " (Generated)")
562 Возвращает FText::GetEmpty()
```

<a id="sym-1074151"></a>

## UE::AnimationEditor::Private::PopulateLODSubmenu::__anonc8bc0e4e0f02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 566 · function

```
FText UE::AnimationEditor::Private::PopulateLODSubmenu::__anonc8bc0e4e0f02(const int32 InLODId)
```

Лямбда AST · строки 566–581

```
565 Захват лямбды — [IsLODSimplified, PreviewMeshWeak]
567 Если (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin())
569   Если (IsLODSimplified(InLODId))
571     Если (PreviewMeshPinned->HasMeshDescription(InLODId))
573       Возвращает LOCTEXT("LODStatusTooltip_Inline", "Generated from the editable geometry stored on this LOD but has been simplified in place.")
576     Объявляет — const int32 BaseLOD = PreviewMeshPinned->GetLODInfo(InLODId)->ReductionSettings.BaseLOD;
577     Возвращает FText::Format(LOCTEXT("LODStatusTooltip_Generated", "Generated from a reduced version of LOD {0}.\nIt contains no editable geometry."), FText::AsNumber(BaseLOD))
580 Возвращает LOCTEXT("LODStatusTooltip_Default", "Generated from the editable geometry stored on this LOD with no simplification applied.")
```

<a id="sym-1074152"></a>

## UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 617 · function

```
void UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu(UToolMenu * InMenu)
```

AST · строки 617–668

```
619 Если (!InMenu)
621   Завершает вызов без значения
624 Объявляет — const TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = GetAnimationEditorViewportTab(InMenu);
625 Если (!AnimEditorViewportTab)
627   Завершает вызов без значения
630 Объявляет — FText NoProfileLabel = LOCTEXT("SkinWeightProfileMenu_NoProfile", "No Profile");
632 Объявляет — const TWeakObjectPtr<const USkeletalMesh> PreviewMeshWeak = AnimEditorViewportTab->GetPreviewScene()->GetPreviewMesh();
634 Если (const TStrongObjectPtr<const USkeletalMesh>& PreviewMeshPinned = PreviewMeshWeak.Pin())
636   Объявляет — const TArray<FSkinWeightProfileInfo>& SkinWeightProfiles = PreviewMeshPinned->GetSkinWeightProfiles();
638   Объявляет — FToolMenuSection& ProfilesSection = InMenu->AddSection("SkinWeightActiveProfile", LOCTEXT("SkinWeightProfileMenu_ActiveProfile", "Active Profile"));
640   Объявляет — auto AddProfileEntries = [Viewport=AnimEditorViewportTab, NoProfileLabel, &SkinWeightProfiles](FToolMenuSection& InSection, ESkinWeightProfileLayer InLayer) { FName NoneProfile; FUIAction ActionSetBaseProfile(FExecuteAction::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::OnSetSkinWeightProfile, NoneProfile, InLayer), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected, NoneProfile, InLayer)); InSection.AddMenuEntry(FName(NoProfileLabel.ToString()), NoProfileLabel, FText::GetEmpty(), FSlateIcon(), ActionSetBaseProfile, EUserInterfaceActionType::RadioButton); // Retrieve all possible skin weight profiles from the component for (const FSkinWeightProfileInfo& Profile : SkinWeightProfiles) { FUIAction Action(FExecuteAction::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::OnSetSkinWeightProfile, Profile.Name, InLayer), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected, Profile.Name, InLayer)); InSection.AddMenuEntry(Profile.Name, FText::FromName(Profile.Name), FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton); } };
660   Вызывает AddProfileEntries(ProfilesSection, ESkinWeightProfileLayer::Primary)
662   Если (SkinWeightProfiles.Num() > 1)
664     Объявляет — FToolMenuSection& SecondaryProfilesSection = InMenu->AddSection("SkinWeightActiveSecondaryProfiles", LOCTEXT("SkinWeightProfileMenu_ActiveSecondaryProfile", "Active Secondary Profile"));
665     Вызывает AddProfileEntries(SecondaryProfilesSection, ESkinWeightProfileLayer::Secondary)
```

<a id="sym-1074153"></a>

## UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu::__anonc8bc0e4e1002

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 641 · function

```
UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu::__anonc8bc0e4e1002(FToolMenuSection& InSection, ESkinWeightProfileLayer InLayer)
```

Лямбда AST · строки 641–658

```
640 Захват лямбды — [Viewport=AnimEditorViewportTab, NoProfileLabel, &SkinWeightProfiles]
642 Объявляет — FName NoneProfile;
643 Объявляет — FUIAction ActionSetBaseProfile(FExecuteAction::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::OnSetSkinWeightProfile, NoneProfile, InLayer), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected, NoneProfile, InLayer));
647 Вызывает InSection.AddMenuEntry(FName(NoProfileLabel.ToString()), NoProfileLabel, FText::GetEmpty(), FSlateIcon(), ActionSetBaseProfile, EUserInterfaceActionType::RadioButton)
650 Перебор — for (const FSkinWeightProfileInfo& Profile : SkinWeightProfiles)
652   Объявляет — FUIAction Action(FExecuteAction::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::OnSetSkinWeightProfile, Profile.Name, InLayer), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.ToSharedRef(), &SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected, Profile.Name, InLayer));
656   Вызывает InSection.AddMenuEntry(Profile.Name, FText::FromName(Profile.Name), FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1074154"></a>

## UE::AnimationEditor::Private::FillCharacterMirrorMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 670 · function

```
void UE::AnimationEditor::Private::FillCharacterMirrorMenu(UToolMenu * InMenu)
```

AST · строки 670–726

```
672 Если (!InMenu)
674   Завершает вызов без значения
677 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = GetAnimationEditorViewportTab(InMenu);
678 Если (!ViewportTab)
680   Завершает вызов без значения
683 Объявляет — UDebugSkelMeshComponent* PreviewComp = ViewportTab->GetPreviewScene()->GetPreviewMeshComponent();
684 Объявляет — USkeletalMesh* Mesh = PreviewComp->GetSkeletalMeshAsset();
685 Объявляет — UAnimPreviewInstance* PreviewInstance = PreviewComp->PreviewInstance;
686 Если (Mesh && PreviewInstance)
688   Объявляет — USkeleton* Skeleton = Mesh->GetSkeleton();
690   Объявляет — FAssetPickerConfig AssetPickerConfig;
691   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMirrorDataTable::StaticClass()->GetClassPathName())
692   Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение false
693   Записывает в AssetPickerConfig.bAllowNullSelection значение true
694   Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateUObject(Skeleton, &USkeleton::ShouldFilterAsset, TEXT("Skeleton"))
696   Записывает в AssetPickerConfig.InitialAssetSelection значение FAssetData(PreviewInstance->GetMirrorDataTable())
697   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda( [ViewportTabWeak = ViewportTab.ToWeakPtr()](const FAssetData& InSelectedMirrorTableData) { if (const TSharedPtr<SAnimationEditorViewportTabBody>& ViewportTabPinned = ViewportTabWeak.Pin()) { UDebugSkelMeshComponent* PreviewComp = ViewportTabPinned->GetPreviewScene()->GetPreviewMeshComponent(); USkeletalMesh* Mesh = PreviewComp->GetSkeletalMeshAsset(); UAnimPreviewInstance* PreviewInstance = PreviewComp->PreviewInstance; if (Mesh && PreviewInstance) { UMirrorDataTable* MirrorDataTable = Cast<UMirrorDataTable>(InSelectedMirrorTableData.GetAsset()); PreviewInstance->SetMirrorDataTable(MirrorDataTable); PreviewComp->OnMirrorDataTableChanged(); } } } )
714   Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
715   Записывает в AssetPickerConfig.ThumbnailScale значение 0.1f
716   Записывает в AssetPickerConfig.bAddFilterUI значение false
718   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
721   Объявляет — FToolMenuEntry CharacterMirrorMenu = FToolMenuEntry::InitWidget("", ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig), FText());
724   Вызывает InMenu->AddMenuEntry("CharacterMirrorMenu", CharacterMirrorMenu)
```

<a id="sym-1074155"></a>

## UE::AnimationEditor::Private::FillCharacterMirrorMenu::__anonc8bc0e4e1102

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 699 · function

```
UE::AnimationEditor::Private::FillCharacterMirrorMenu::__anonc8bc0e4e1102(const FAssetData& InSelectedMirrorTableData)
```

Лямбда AST · строки 699–712

```
698 Захват лямбды — [ViewportTabWeak = ViewportTab.ToWeakPtr()]
700 Если (const TSharedPtr<SAnimationEditorViewportTabBody>& ViewportTabPinned = ViewportTabWeak.Pin())
702   Объявляет — UDebugSkelMeshComponent* PreviewComp = ViewportTabPinned->GetPreviewScene()->GetPreviewMeshComponent();
703   Объявляет — USkeletalMesh* Mesh = PreviewComp->GetSkeletalMeshAsset();
704   Объявляет — UAnimPreviewInstance* PreviewInstance = PreviewComp->PreviewInstance;
705   Если (Mesh && PreviewInstance)
707     Объявляет — UMirrorDataTable* MirrorDataTable = Cast<UMirrorDataTable>(InSelectedMirrorTableData.GetAsset());
708     Вызывает PreviewInstance->SetMirrorDataTable(MirrorDataTable)
709     Вызывает PreviewComp->OnMirrorDataTableChanged()
```

<a id="sym-1074156"></a>

## UE::AnimationEditor::Private::FillCharacterClothingMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 728 · function

```
void UE::AnimationEditor::Private::FillCharacterClothingMenu(UToolMenu * InMenu)
```

AST · строки 728–837

```
730 Если (!InMenu)
732   Завершает вызов без значения
736 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = GetAnimationEditorViewportTab(InMenu);
737 Если (!AnimEditorViewportTab)
739   Завершает вызов без значения
742 Объявляет — const FAnimViewportShowCommands& Actions = FAnimViewportShowCommands::Get();
744 Объявляет — FToolMenuSection& ClothPreviewSection = InMenu->AddSection("ClothPreview", LOCTEXT("ClothPreview_Label", "Simulation"));
746 Вызывает ClothPreviewSection.AddMenuEntry(Actions.EnableClothSimulation)
747 Вызывает ClothPreviewSection.AddMenuEntry(Actions.ResetClothSimulation)
749 Объявляет — TSharedPtr<SWidget> WindWidget = SNew(UE::AnimationEditor::SClothWindSettings).AnimEditorViewport(AnimEditorViewportTab);
751 Вызывает ClothPreviewSection.AddEntry(FToolMenuEntry::InitWidget( "", WindWidget.ToSharedRef(), LOCTEXT("ClothPreview_WindStrength", "Wind Strength:") ))
755 Объявляет — TSharedPtr<SWidget> GravityWidget = SNew(UE::AnimationEditor::SGravitySettings).AnimEditorViewport(AnimEditorViewportTab);
757 Вызывает ClothPreviewSection.AddEntry(FToolMenuEntry::InitWidget( "", GravityWidget.ToSharedRef(), LOCTEXT("ClothPreview_GravityScale", "Gravity Scale:") ))
761 Вызывает ClothPreviewSection.AddMenuEntry(Actions.PauseClothWithAnim)
764 Объявляет — FToolMenuSection& ClothAdditionalVisualizationSection = InMenu->AddSection( "ClothAdditionalVisualization", LOCTEXT("ClothAdditionalVisualization_Label", "Sections Display Mode") );
768 Вызывает ClothAdditionalVisualizationSection.AddMenuEntry(Actions.ShowAllSections)
769 Вызывает ClothAdditionalVisualizationSection.AddMenuEntry(Actions.ShowOnlyClothSections)
770 Вызывает ClothAdditionalVisualizationSection.AddMenuEntry(Actions.HideOnlyClothSections)
774 Если (const TSharedPtr<FAnimationViewportClient>& AnimationViewportClient = AnimEditorViewportTab->GetAnimationViewportClient())
777   Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = AnimationViewportClient->GetPreviewScene();
778   Если (UDebugSkelMeshComponent* PreviewComponent = PreviewScene->GetPreviewMeshComponent())
780     Если (PreviewComponent->GetClothingSimulationInstances().Num())
785       Объявляет — FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None);
786       Вызывает UnnamedSection.AddDynamicEntry( "SimulationEditorExtender", FNewToolMenuDelegateLegacy::CreateLambda( [](FMenuBuilder& InMenuBuilder, UToolMenu* InMenu) { TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = GetAnimationEditorViewportTab(InMenu); if (!AnimEditorViewportTab) { return; } TSharedRef<FAnimationEditorPreviewScene> PreviewScene = AnimEditorViewportTab->GetPreviewScene(); UDebugSkelMeshComponent* PreviewComponent = PreviewScene->GetPreviewMeshComponent(); if (!PreviewComponent) { return; } FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>( TEXT("ClothingSystemEditorInterface") ); bool bHasExtender = false; for (const FClothingSimulationInstance& ClothingSimulationInstance : PreviewComponent->GetClothingSimulationInstances()) { UClothingSimulationFactory* const ClothingSimulationFactory = ClothingSimulationInstance.GetClothingSimulationFactory(); if (ClothingSimulationFactory && ClothingSimulationFactory->GetClass()) { if (ISimulationEditorExtender* const Extender = ClothingEditorModule.GetSimulationEditorExtender( ClothingSimulationFactory->GetClass()->GetFName())) { if (!bHasExtender) { // Calling end section will set bSectionNeedsToBeApplied to false. // Without doing so, calling ExtendViewportShowMenu will end up triggering an ensure InMenuBuilder.EndSection(); bHasExtender = true; } Extender->ExtendViewportShowMenu(InMenuBuilder, PreviewScene); } } } } ) )
```

<a id="sym-1074157"></a>

## UE::AnimationEditor::Private::FillCharacterClothingMenu::__anonc8bc0e4e1202

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 790 · function

```
UE::AnimationEditor::Private::FillCharacterClothingMenu::__anonc8bc0e4e1202(FMenuBuilder& InMenuBuilder, UToolMenu* InMenu)
```

Лямбда AST · строки 790–831

```
789 Захват лямбды — []
791 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = GetAnimationEditorViewportTab(InMenu);
793 Если (!AnimEditorViewportTab)
795   Завершает вызов без значения
798 Объявляет — TSharedRef<FAnimationEditorPreviewScene> PreviewScene = AnimEditorViewportTab->GetPreviewScene();
801 Объявляет — UDebugSkelMeshComponent* PreviewComponent = PreviewScene->GetPreviewMeshComponent();
802 Если (!PreviewComponent)
804   Завершает вызов без значения
807 Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>( TEXT("ClothingSystemEditorInterface") );
811 Объявляет — bool bHasExtender = false;
812 Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : PreviewComponent->GetClothingSimulationInstances())
814   Объявляет — UClothingSimulationFactory* const ClothingSimulationFactory = ClothingSimulationInstance.GetClothingSimulationFactory();
815   Если (ClothingSimulationFactory && ClothingSimulationFactory->GetClass())
817     Если (ISimulationEditorExtender* const Extender = ClothingEditorModule.GetSimulationEditorExtender( ClothingSimulationFactory->GetClass()->GetFName()))
820       Если (!bHasExtender)
824         Вызывает InMenuBuilder.EndSection()
825         Записывает в bHasExtender значение true
827       Вызывает Extender->ExtendViewportShowMenu(InMenuBuilder, PreviewScene)
```

<a id="sym-1074158"></a>

## UE::AnimationEditor::Private::FillCharacterAdvancedMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 839 · function

```
void UE::AnimationEditor::Private::FillCharacterAdvancedMenu(UToolMenu * InMenu)
```

AST · строки 839–892

```
841 Если (!InMenu)
843   Завершает вызов без значения
846 Объявляет — const FAnimViewportShowCommands& Actions = FAnimViewportShowCommands::Get();
848 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = GetAnimationEditorViewportTab(InMenu);
849 Если (!AnimEditorViewportTab)
851   Завершает вызов без значения
856 Объявляет — FToolMenuSection& UVSection = InMenu->AddSection("UVVisualization", LOCTEXT("UVVisualization_Label", "UV Visualization"));
859 Если (TSharedPtr<STextComboBox> UVChannelComboBox = AnimEditorViewportTab->UVChannelCombo)
861   Вызывает UVSection.AddEntry(FToolMenuEntry::InitWidget("", UVChannelComboBox.ToSharedRef(), FText()))
867 Объявляет — FToolMenuSection& SkinningSection = InMenu->AddSection("Skinning", LOCTEXT("Skinning_Label", "Skinning"));
868 Вызывает SkinningSection.AddMenuEntry(FAnimViewportMenuCommands::Get().SetCPUSkinning)
873 Объявляет — FToolMenuSection& ShowVertexSection = InMenu->AddSection("ShowVertex", LOCTEXT("ShowVertex_Label", "Vertex Normal Visualization"));
877 Вызывает ShowVertexSection.AddMenuEntry(FAnimViewportMenuCommands::Get().SetShowNormals)
878 Вызывает ShowVertexSection.AddMenuEntry(FAnimViewportMenuCommands::Get().SetShowTangents)
879 Вызывает ShowVertexSection.AddMenuEntry(FAnimViewportMenuCommands::Get().SetShowBinormals)
884 Объявляет — FToolMenuSection& LocalAxesSection = InMenu->AddSection( "AnimViewportPreviewHierarchyLocalAxes", LOCTEXT("ShowMenu_Actions_HierarchyAxes", "Hierarchy Local Axes") );
888 Вызывает LocalAxesSection.AddMenuEntry(Actions.ShowLocalAxesAll)
889 Вызывает LocalAxesSection.AddMenuEntry(Actions.ShowLocalAxesSelected)
890 Вызывает LocalAxesSection.AddMenuEntry(Actions.ShowLocalAxesNone)
```

<a id="sym-1074159"></a>

## UE::AnimationEditor::Private::FillCharacterTimecodeMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 894 · function

```
void UE::AnimationEditor::Private::FillCharacterTimecodeMenu(UToolMenu * InMenu)
```

AST · строки 894–904

```
896 Если (!InMenu)
898   Завершает вызов без значения
901 Объявляет — const FAnimViewportShowCommands& Actions = FAnimViewportShowCommands::Get();
902 Объявляет — FToolMenuSection& TimecodeSection = InMenu->AddSection("Timecode", LOCTEXT("Timecode_Label", "Timecode"));
903 Вызывает TimecodeSection.AddMenuEntry(Actions.ShowTimecode)
```

<a id="sym-1074160"></a>

## UE::AnimationEditor::Private::FillPlaybackMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 906 · function

```
void UE::AnimationEditor::Private::FillPlaybackMenu(UToolMenu * InMenu)
```

AST · строки 906–957

```
908 Если (!InMenu)
910   Завершает вызов без значения
913 Объявляет — FToolMenuSection& PlaybackSpeedSection = InMenu->FindOrAddSection("AnimViewportPlaybackSpeed", LOCTEXT("PlaybackMenu_SpeedLabel", "Playback Speed"));
916 Объявляет — const FAnimViewportPlaybackCommands& Actions = FAnimViewportPlaybackCommands::Get();
917 Цикл — for (int32 PlaybackSpeedIndex = 0; PlaybackSpeedIndex < EAnimationPlaybackSpeeds::NumPlaybackSpeeds; ++PlaybackSpeedIndex)
919   Вызывает PlaybackSpeedSection.AddMenuEntry(Actions.PlaybackSpeedCommands[PlaybackSpeedIndex])
922 Если (UAnimViewportContext* const AnimViewportContext = InMenu->FindContext<UAnimViewportContext>())
924   Если (TSharedPtr<IPersonaPreviewScene> PreviewScenePinned = AnimViewportContext->PersonaPreviewScene.Pin())
927     Объявляет — TSharedPtr<SWidget> AnimSpeedWidget = SNew(UE::AnimationEditor::SCustomAnimationSpeedSetting) .CustomSpeed_Lambda( [PreviewSceneWeak = PreviewScenePinned.ToWeakPtr()]() { if (TSharedPtr<IPersonaPreviewScene> PreviewScenePinned = PreviewSceneWeak.Pin()) { return PreviewScenePinned->GetCustomAnimationSpeed(); } return 0.0f; } ) .OnCustomSpeedChanged_Lambda( [PreviewSceneWeak = PreviewScenePinned.ToWeakPtr()](float InCustomSpeed) { if (TSharedPtr<IPersonaPreviewScene> PreviewScenePinned = PreviewSceneWeak.Pin()) { return PreviewScenePinned->SetCustomAnimationSpeed(InCustomSpeed); } } );
950     Вызывает PlaybackSpeedSection.AddEntry( FToolMenuEntry::InitWidget( "PlaybackSpeed", AnimSpeedWidget.ToSharedRef(), LOCTEXT("PlaybackMenu_Speed_Custom", "Custom Speed:") ) )
```

<a id="sym-1074161"></a>

## UE::AnimationEditor::Private::FillPlaybackMenu::__anonc8bc0e4e1302

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 931 · function

```
UE::AnimationEditor::Private::FillPlaybackMenu::__anonc8bc0e4e1302()
```

Лямбда AST · строки 931–938

```
930 Захват лямбды — [PreviewSceneWeak = PreviewScenePinned.ToWeakPtr()]
932 Если (TSharedPtr<IPersonaPreviewScene> PreviewScenePinned = PreviewSceneWeak.Pin())
934   Возвращает PreviewScenePinned->GetCustomAnimationSpeed()
937 Возвращает 0.0f
```

<a id="sym-1074162"></a>

## UE::AnimationEditor::Private::FillPlaybackMenu::__anonc8bc0e4e1402

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 942 · function

```
UE::AnimationEditor::Private::FillPlaybackMenu::__anonc8bc0e4e1402(float InCustomSpeed)
```

Лямбда AST · строки 942–947

```
941 Захват лямбды — [PreviewSceneWeak = PreviewScenePinned.ToWeakPtr()]
943 Если (TSharedPtr<IPersonaPreviewScene> PreviewScenePinned = PreviewSceneWeak.Pin())
945   Возвращает PreviewScenePinned->SetCustomAnimationSpeed(InCustomSpeed)
```

<a id="sym-1074163"></a>

## UE::AnimationEditor::MakeFollowBoneWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 960 · function

```
TSharedRef<SWidget> UE::AnimationEditor::MakeFollowBoneWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InViewport,const TWeakPtr<SComboButton> & InWeakComboButton)
```

Границы Ctags · строки 960–1030

```
964 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> Viewport = InViewport.Pin();
966 Если (!Viewport)
968   Возвращает SNullWidget::NullWidget
971 Объявляет — TSharedPtr<SEditorViewport> ViewportWidget = Viewport->GetViewportWidget();
973 Если (!ViewportWidget || !ViewportWidget->GetViewportClient())
975   Возвращает SNullWidget::NullWidget
978 Объявляет — TSharedPtr<SBoneTreeMenu> BoneTreeMenu;
981 Объявляет — TSharedRef<SWidget> MenuWidget = SNew(SBox) .MaxDesiredHeight(400.0f) [ SAssignNew(BoneTreeMenu, SBoneTreeMenu) .bShowVirtualBones(true) .OnBoneSelectionChanged_Lambda( [ViewportWeak = Viewport.ToWeakPtr()](FName InBoneName) { TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin(); if (!Viewport) { return; } Viewport->SetCameraFollowMode(EAnimationViewportCameraFollowMode::Bone, InBoneName); FSlateApplication::Get().DismissAllMenus(); if (const TSharedPtr<IPinnedCommandList>& PinnedCommands = Viewport->GetPinnedCommands()) { PinnedCommands->SetStyle(&FAppStyle::Get(), TEXT("ViewportPinnedCommandList")); PinnedCommands->AddCustomWidget(TEXT("FollowBoneWidget")); } }) .SelectedBone(Viewport->GetCameraFollowBoneName()) .OnGetReferenceSkeleton_Lambda( [ViewportWeak = Viewport.ToWeakPtr()]() -> const FReferenceSkeleton& { static FReferenceSkeleton EmptySkeleton; if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { if (USkeletalMesh* PreviewMesh = Viewport->GetPreviewScene()->GetPreviewMesh()) { return PreviewMesh->GetRefSkeleton(); } } return EmptySkeleton; }) ];
1024 Если (TSharedPtr<SComboButton> ComboButton = InWeakComboButton.Pin())
1026   Вызывает ComboButton->SetMenuContentWidgetToFocus(BoneTreeMenu->GetFilterTextWidget())
1029 Возвращает MenuWidget
```

<a id="sym-1074164"></a>

## UE::AnimationEditor::MakeFollowBoneWidget::__anonc8bc0e4e1502

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 989 · function

```
UE::AnimationEditor::MakeFollowBoneWidget::__anonc8bc0e4e1502(FName InBoneName)
```

Лямбда AST · строки 989–1004

```
988 Захват лямбды — [ViewportWeak = Viewport.ToWeakPtr()]
990 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin();
991 Если (!Viewport)
993   Завершает вызов без значения
996 Вызывает Viewport->SetCameraFollowMode(EAnimationViewportCameraFollowMode::Bone, InBoneName)
997 Вызывает FSlateApplication::Get().DismissAllMenus()
999 Если (const TSharedPtr<IPinnedCommandList>& PinnedCommands = Viewport->GetPinnedCommands())
1001   Вызывает PinnedCommands->SetStyle(&FAppStyle::Get(), TEXT("ViewportPinnedCommandList"))
1002   Вызывает PinnedCommands->AddCustomWidget(TEXT("FollowBoneWidget"))
```

<a id="sym-1074165"></a>

## UE::AnimationEditor::MakeFollowBoneWidget::__anonc8bc0e4e1602

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1008 · function

```
const FReferenceSkeleton & UE::AnimationEditor::MakeFollowBoneWidget::__anonc8bc0e4e1602()
```

Лямбда AST · строки 1008–1020

```
1007 Захват лямбды — [ViewportWeak = Viewport.ToWeakPtr()]
1009 Объявляет — static FReferenceSkeleton EmptySkeleton;
1011 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
1013   Если (USkeletalMesh* PreviewMesh = Viewport->GetPreviewScene()->GetPreviewMesh())
1015     Возвращает PreviewMesh->GetRefSkeleton()
1019 Возвращает EmptySkeleton
```

<a id="sym-1074166"></a>

## UE::AnimationEditor::CreateShowSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1032 · function

```
FToolMenuEntry UE::AnimationEditor::CreateShowSubmenu()
```

Границы Ctags · строки 1032–1041

```
1034 Возвращает UE::UnrealEd::CreateShowSubmenu(FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { AddSceneElementsSection(Submenu); UE::AnimationEditor::FillShowSubmenu(Submenu); } ))
```

<a id="sym-1074167"></a>

## UE::AnimationEditor::CreateShowSubmenu::__anonc8bc0e4e1702

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1036 · function

```
void UE::AnimationEditor::CreateShowSubmenu::__anonc8bc0e4e1702(UToolMenu* Submenu)
```

Лямбда AST · строки 1036–1039

```
1035 Захват лямбды — []
1037 Вызывает AddSceneElementsSection(Submenu)
1038 Вызывает UE::AnimationEditor::FillShowSubmenu(Submenu)
```

<a id="sym-1074168"></a>

## UE::AnimationEditor::FillShowSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1043 · function

```
void UE::AnimationEditor::FillShowSubmenu(UToolMenu * InMenu,bool bInShowViewportStatsToggle)
```

Границы Ctags · строки 1043–1113

```
1045 Если (!InMenu)
1047   Завершает вызов без значения
1050 Вызывает InMenu->AddDynamicSection( "AnimSection", FNewToolMenuDelegate::CreateLambda( [bInShowViewportStatsToggle](UToolMenu* InMenu) { FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None); UnnamedSection.AddMenuEntry(FAnimViewportShowCommands::Get().ShowNaniteFallback); if (bInShowViewportStatsToggle) { UnnamedSection.AddSeparator(NAME_None); UnnamedSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleStats, LOCTEXT("ViewportStatsLabel", "Viewport Stats") ); } UnnamedSection.AddSeparator(NAME_None); // Only include helpful show flags. static const FShowFlagFilter ShowFlagFilter = FShowFlagFilter(FShowFlagFilter::ExcludeAllFlagsByDefault) // General .IncludeFlag(FEngineShowFlags::SF_AntiAliasing) .IncludeFlag(FEngineShowFlags::SF_Collision) .IncludeFlag(FEngineShowFlags::SF_Particles) .IncludeFlag(FEngineShowFlags::SF_Translucency) .IncludeFlag(FEngineShowFlags::SF_Grid) // Post Processing .IncludeFlag(FEngineShowFlags::SF_Bloom) .IncludeFlag(FEngineShowFlags::SF_DepthOfField) .IncludeFlag(FEngineShowFlags::SF_EyeAdaptation) .IncludeFlag(FEngineShowFlags::SF_HMDDistortion) .IncludeFlag(FEngineShowFlags::SF_MotionBlur) .IncludeFlag(FEngineShowFlags::SF_Tonemapper) // Lighting Components .IncludeGroup(SFG_LightingComponents) // Lighting Features .IncludeFlag(FEngineShowFlags::SF_AmbientCubemap) .IncludeFlag(FEngineShowFlags::SF_DistanceFieldAO) .IncludeFlag(FEngineShowFlags::SF_IndirectLightingCache) .IncludeFlag(FEngineShowFlags::SF_LightFunctions) .IncludeFlag(FEngineShowFlags::SF_LightShafts) .IncludeFlag(FEngineShowFlags::SF_ReflectionEnvironment) .IncludeFlag(FEngineShowFlags::SF_ScreenSpaceAO) .IncludeFlag(FEngineShowFlags::SF_ContactShadows) .IncludeFlag(FEngineShowFlags::SF_ScreenSpaceReflections) .IncludeFlag(FEngineShowFlags::SF_SubsurfaceScattering) .IncludeFlag(FEngineShowFlags::SF_TexturedLightProfiles) // Developer .IncludeFlag(FEngineShowFlags::SF_Refraction) // Advanced .IncludeFlag(FEngineShowFlags::SF_DeferredLighting) .IncludeFlag(FEngineShowFlags::SF_Selection) .IncludeFlag(FEngineShowFlags::SF_SeparateTranslucency) .IncludeFlag(FEngineShowFlags::SF_TemporalAA) .IncludeFlag(FEngineShowFlags::SF_VertexColors) .IncludeFlag(FEngineShowFlags::SF_MeshEdges); FShowFlagMenuCommands::Get().BuildShowFlagsMenu(InMenu, ShowFlagFilter); } ) )
```

<a id="sym-1074169"></a>

## UE::AnimationEditor::FillShowSubmenu::__anonc8bc0e4e1802

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1054 · function

```
UE::AnimationEditor::FillShowSubmenu::__anonc8bc0e4e1802(UToolMenu* InMenu)
```

Лямбда AST · строки 1054–1110

```
1053 Захват лямбды — [bInShowViewportStatsToggle]
1055 Объявляет — FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None);
1057 Вызывает UnnamedSection.AddMenuEntry(FAnimViewportShowCommands::Get().ShowNaniteFallback)
1059 Если (bInShowViewportStatsToggle)
1061   Вызывает UnnamedSection.AddSeparator(NAME_None)
1062   Вызывает UnnamedSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleStats, LOCTEXT("ViewportStatsLabel", "Viewport Stats") )
1067 Вызывает UnnamedSection.AddSeparator(NAME_None)
1070 Объявляет — static const FShowFlagFilter ShowFlagFilter = FShowFlagFilter(FShowFlagFilter::ExcludeAllFlagsByDefault) // General .IncludeFlag(FEngineShowFlags::SF_AntiAliasing) .IncludeFlag(FEngineShowFlags::SF_Collision) .IncludeFlag(FEngineShowFlags::SF_Particles) .IncludeFlag(FEngineShowFlags::SF_Translucency) .IncludeFlag(FEngineShowFlags::SF_Grid) // Post Processing .IncludeFlag(FEngineShowFlags::SF_Bloom) .IncludeFlag(FEngineShowFlags::SF_DepthOfField) .IncludeFlag(FEngineShowFlags::SF_EyeAdaptation) .IncludeFlag(FEngineShowFlags::SF_HMDDistortion) .IncludeFlag(FEngineShowFlags::SF_MotionBlur) .IncludeFlag(FEngineShowFlags::SF_Tonemapper) // Lighting Components .IncludeGroup(SFG_LightingComponents) // Lighting Features .IncludeFlag(FEngineShowFlags::SF_AmbientCubemap) .IncludeFlag(FEngineShowFlags::SF_DistanceFieldAO) .IncludeFlag(FEngineShowFlags::SF_IndirectLightingCache) .IncludeFlag(FEngineShowFlags::SF_LightFunctions) .IncludeFlag(FEngineShowFlags::SF_LightShafts) .IncludeFlag(FEngineShowFlags::SF_ReflectionEnvironment) .IncludeFlag(FEngineShowFlags::SF_ScreenSpaceAO) .IncludeFlag(FEngineShowFlags::SF_ContactShadows) .IncludeFlag(FEngineShowFlags::SF_ScreenSpaceReflections) .IncludeFlag(FEngineShowFlags::SF_SubsurfaceScattering) .IncludeFlag(FEngineShowFlags::SF_TexturedLightProfiles) // Developer .IncludeFlag(FEngineShowFlags::SF_Refraction) // Advanced .IncludeFlag(FEngineShowFlags::SF_DeferredLighting) .IncludeFlag(FEngineShowFlags::SF_Selection) .IncludeFlag(FEngineShowFlags::SF_SeparateTranslucency) .IncludeFlag(FEngineShowFlags::SF_TemporalAA) .IncludeFlag(FEngineShowFlags::SF_VertexColors) .IncludeFlag(FEngineShowFlags::SF_MeshEdges);
1109 Вызывает FShowFlagMenuCommands::Get().BuildShowFlagsMenu(InMenu, ShowFlagFilter)
```

<a id="sym-1074170"></a>

## UE::AnimationEditor::CreateTurnTableMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1115 · function

```
FToolMenuEntry UE::AnimationEditor::CreateTurnTableMenu()
```

Границы Ctags · строки 1115–1130

```
1117 Возвращает FToolMenuEntry::InitSubMenu( "TurnTable", LOCTEXT("TurnTableLabel", "Turn Table"), LOCTEXT("TurnTableTooltip", "Set up auto-rotation of preview."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::FillTurnTableSubmenu(Submenu); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimViewportMenu.TurnTableSpeed") )
```

<a id="sym-1074171"></a>

## UE::AnimationEditor::CreateTurnTableMenu::__anonc8bc0e4e1902

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1123 · function

```
void UE::AnimationEditor::CreateTurnTableMenu::__anonc8bc0e4e1902(UToolMenu* Submenu)
```

Лямбда AST · строки 1123–1125

```
1122 Захват лямбды — []
1124 Вызывает UE::AnimationEditor::FillTurnTableSubmenu(Submenu)
```

<a id="sym-1074172"></a>

## UE::AnimationEditor::FillTurnTableSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1132 · function

```
void UE::AnimationEditor::FillTurnTableSubmenu(UToolMenu * InMenu)
```

Границы Ctags · строки 1132–1187

```
1134 Если (!InMenu)
1136   Завершает вызов без значения
1139 Объявляет — const FAnimViewportPlaybackCommands& Actions = FAnimViewportPlaybackCommands::Get();
1141 Объявляет — FToolMenuSection& TurnTableModeSection = InMenu->FindOrAddSection("AnimViewportTurnTableMode", LOCTEXT("TurnTableMenu_ModeLabel", "Turn Table Mode"));
1144 Вызывает TurnTableModeSection.AddMenuEntry(Actions.PersonaTurnTablePlay)
1145 Вызывает TurnTableModeSection.AddMenuEntry(Actions.PersonaTurnTablePause)
1146 Вызывает TurnTableModeSection.AddMenuEntry(Actions.PersonaTurnTableStop)
1150 Объявляет — FToolMenuSection& TurnTableSpeedSection = InMenu->FindOrAddSection("AnimViewportTurnTableSpeed", LOCTEXT("TurnTableMenu_SpeedLabel", "Turn Table Speed"));
1152 Цикл — for (int i = 0; i < EAnimationPlaybackSpeeds::NumPlaybackSpeeds; ++i)
1154   Вызывает TurnTableSpeedSection.AddMenuEntry(Actions.TurnTableSpeeds[i])
1157 Объявляет — const TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InMenu);
1161 Объявляет — TSharedPtr<SWidget> AnimSpeedWidget = SNew(UE::AnimationEditor::SCustomAnimationSpeedSetting) .CustomSpeed_Lambda( [ViewportWeak = AnimEditorViewportTab.ToWeakPtr()]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { return Viewport->GetCustomTurnTableSpeed(); } return 1.0f; }) .OnCustomSpeedChanged_Lambda( [ViewportWeak = AnimEditorViewportTab.ToWeakPtr()](float CustomSpeed) { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { Viewport->SetCustomTurnTableSpeed(CustomSpeed); } });
1183 Вызывает TurnTableSpeedSection.AddEntry(FToolMenuEntry::InitWidget( "AnimSpeed", AnimSpeedWidget.ToSharedRef(), LOCTEXT("PlaybackMenu_Speed_Custom", "Custom Speed:") ))
```

<a id="sym-1074173"></a>

## UE::AnimationEditor::FillTurnTableSubmenu::__anonc8bc0e4e1a02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1165 · function

```
UE::AnimationEditor::FillTurnTableSubmenu::__anonc8bc0e4e1a02()
```

Лямбда AST · строки 1165–1172

```
1164 Захват лямбды — [ViewportWeak = AnimEditorViewportTab.ToWeakPtr()]
1166 Если (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
1168   Возвращает Viewport->GetCustomTurnTableSpeed()
1171 Возвращает 1.0f
```

<a id="sym-1074174"></a>

## UE::AnimationEditor::FillTurnTableSubmenu::__anonc8bc0e4e1b02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1175 · function

```
UE::AnimationEditor::FillTurnTableSubmenu::__anonc8bc0e4e1b02(float CustomSpeed)
```

Лямбда AST · строки 1175–1180

```
1174 Захват лямбды — [ViewportWeak = AnimEditorViewportTab.ToWeakPtr()]
1176 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
1178   Вызывает Viewport->SetCustomTurnTableSpeed(CustomSpeed)
```

<a id="sym-1074175"></a>

## UE::AnimationEditor::AddSceneElementsSection

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1189 · function

```
void UE::AnimationEditor::AddSceneElementsSection(UToolMenu * InMenu)
```

Границы Ctags · строки 1189–1455

```
1191 Если (!InMenu)
1193   Завершает вызов без значения
1196 Объявляет — FToolMenuSection& Section = InMenu->AddSection("AnimViewportSceneElements", LOCTEXT("CharacterMenu_SceneElements", "Scene Elements"));
1199 Вызывает Section.AddSubMenu( TEXT("MeshSubMenu"), LOCTEXT("CharacterMenu_MeshSubMenu", "Mesh"), LOCTEXT("CharacterMenu_MeshSubMenuToolTip", "Mesh-related options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { { FToolMenuSection& Section = InSubMenu->AddSection("AnimViewportMesh", LOCTEXT("CharacterMenu_Actions_Mesh", "Mesh")); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBound); Section.AddMenuEntry(FAnimViewportShowCommands::Get().UseInGameBound); Section.AddMenuEntry(FAnimViewportShowCommands::Get().UseFixedBounds); Section.AddMenuEntry(FAnimViewportShowCommands::Get().UsePreSkinnedBounds); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowPreviewMesh); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowMorphTargets); } { FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportMeshInfo", LOCTEXT("CharacterMenu_Actions_MeshInfo", "Mesh Info") ); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowDisplayInfoBasic); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowDisplayInfoDetailed); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowDisplayInfoSkelControls); Section.AddMenuEntry(FAnimViewportShowCommands::Get().HideDisplayInfo); } { FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportPreviewOverlayDraw", LOCTEXT("CharacterMenu_Actions_Overlay", "Mesh Overlay Drawing") ); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowOverlayNone); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneWeight); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowMorphTargetVerts); } } ) )
1237 Вызывает Section.AddSubMenu( "AnimationSubMenu", LOCTEXT("CharacterMenu_AnimationSubMenu", "Animation"), LOCTEXT("CharacterMenu_AnimationSubMenuToolTip", "Animation-related options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { const TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InSubMenu); if (!AnimEditorViewportTab) { return; } { FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportRootMotion", LOCTEXT("CharacterMenu_RootMotionLabel", "Root Motion") ); Section.AddMenuEntry(FAnimViewportShowCommands::Get().DoNotProcessRootMotion); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ProcessRootMotionLoop); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ProcessRootMotionLoopAndReset); } { FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportVisualization", LOCTEXT("CharacterMenu_VisualizationsLabel", "Visualizations") ); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowNotificationVisualizations); Section.AddMenuEntry(FAnimViewportShowCommands::Get().DoNotVisualizeRootMotion); Section.AddMenuEntry(FAnimViewportShowCommands::Get().VisualizeRootMotionTrajectory); Section.AddMenuEntry(FAnimViewportShowCommands::Get().VisualizeRootMotionTrajectoryAndOrientation); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowAssetUserDataVisualizations); } { FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportAnimation", LOCTEXT("CharacterMenu_Actions_AnimationAsset", "Animation") ); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowRawAnimation); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowNonRetargetedAnimation); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowAdditiveBaseBones); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowSourceRawAnimation); TSharedPtr<SEditorViewport> ViewportWidget = AnimEditorViewportTab->GetViewportWidget(); if (ViewportWidget && ViewportWidget->GetViewportClient()) { if (UDebugSkelMeshComponent* PreviewComponent = AnimEditorViewportTab->GetPreviewScene()->GetPreviewMeshComponent()) { FUIAction DisableUnlessPreviewInstance; DisableUnlessPreviewInstance.CanExecuteAction = FCanExecuteAction::CreateLambda( [PreviewComponentWeak = TWeakObjectPtr<UDebugSkelMeshComponent>(PreviewComponent)]() { if (UDebugSkelMeshComponent* PreviewComponent = PreviewComponentWeak.Get()) { return ( PreviewComponent->PreviewInstance && (PreviewComponent->PreviewInstance == PreviewComponent->GetAnimInstance()) ); } return false; } ); Section.AddSubMenu( "MirrorSubMenu", LOCTEXT("CharacterMenu_AnimationSubMenu_MirrorSubMenu", "Mirror"), LOCTEXT( "CharacterMenu_AnimationSubMenu_MirrorSubMenuToolTip", "Mirror the animation using the selected mirror data table" ), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic( &UE::AnimationEditor::Private::FillCharacterMirrorMenu )), DisableUnlessPreviewInstance, EUserInterfaceActionType::Button, false, FSlateIcon(), false ); } } Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBakedAnimation); Section.AddMenuEntry(FAnimViewportShowCommands::Get().DisablePostProcessBlueprint); } } ) )
1327 Вызывает Section.AddSubMenu( "BonesSubMenu", LOCTEXT("CharacterMenu_BoneDrawSubMenu", "Bones"), LOCTEXT("CharacterMenu_BoneDrawSubMenuToolTip", "Bone Drawing Options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InSubMenu); if (!AnimEditorViewportTab) { return; } { FToolMenuSection& Section = InSubMenu->AddSection("BonesAndSockets", LOCTEXT("CharacterMenu_BonesAndSocketsLabel", "Show")); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowSockets); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowAttributes); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneNames); Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneColors); } { UE::Persona::ViewportToolbar::MakeShowBonesMenuSection(InSubMenu); } } ) )
1357 Вызывает Section.AddDynamicEntry( "ClothingSubMenu", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InSection); if (!AnimEditorViewportTab) { return; } TSharedPtr<FAnimationEditorPreviewScene> PreviewScene = AnimEditorViewportTab->GetPreviewScene(); if (!PreviewScene) { return; } UDebugSkelMeshComponent* PreviewComp = PreviewScene->GetPreviewMeshComponent(); if (PreviewComp && GetDefault<UPersonaOptions>()->bExposeClothingSceneElementMenu) { constexpr bool bInOpenSubMenuOnClick = false; constexpr bool bShouldCloseWindowAfterMenuSelection = false; InSection.AddSubMenu( "ClothingSubMenu", LOCTEXT("CharacterMenu_ClothingSubMenu", "Clothing"), LOCTEXT("CharacterMenu_ClothingSubMenuToolTip", "Options relating to clothing"), FNewToolMenuChoice( FNewToolMenuDelegate::CreateStatic(&UE::AnimationEditor::Private::FillCharacterClothingMenu) ), bInOpenSubMenuOnClick, TAttribute<FSlateIcon>(), bShouldCloseWindowAfterMenuSelection ); } } ) )
1396 Вызывает Section.AddSubMenu( TEXT("AudioSubMenu"), LOCTEXT("CharacterMenu_AudioSubMenu", "Audio"), LOCTEXT("CharacterMenu_AudioSubMenuToolTip", "Audio options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->AddSection("AnimViewportAudio", LOCTEXT("CharacterMenu_Audio", "Audio")); Section.AddMenuEntry(FAnimViewportShowCommands::Get().MuteAudio); Section.AddMenuEntry(FAnimViewportShowCommands::Get().UseAudioAttenuation); } ) )
1410 Вызывает Section.AddDynamicEntry( "Timecode", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { InSection.AddSubMenu( TEXT("TimecodeSubMenu"), LOCTEXT("CharacterMenu_TimecodeSubMenu", "Timecode"), LOCTEXT("CharacterMenu_TimecodeSubMenuToolTip", "Timecode options"), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&UE::AnimationEditor::Private::FillCharacterTimecodeMenu )) ); } ) )
1426 Вызывает Section.AddDynamicEntry( "AdvancedSubMenu", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { InSection.AddSubMenu( TEXT("AdvancedSubMenu"), LOCTEXT("CharacterMenu_AdvancedSubMenu", "Advanced"), LOCTEXT("CharacterMenu_AdvancedSubMenuToolTip", "Advanced options"), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&UE::AnimationEditor::Private::FillCharacterAdvancedMenu )) ); } ) )
1442 Вызывает Section.Sorter.BindLambda([](const FToolMenuEntry& A, const FToolMenuEntry& B, const FToolMenuContext& Context) { if (A.Name == "AdvancedSubMenu") { return false; } if (B.Name == "AdvancedSubMenu") { return true; } return A.Label.Get().CompareTo(B.Label.Get()) < 0; })
```

<a id="sym-1074176"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1c02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1205 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1c02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1205–1233

```
1204 Захват лямбды — []
1207 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("AnimViewportMesh", LOCTEXT("CharacterMenu_Actions_Mesh", "Mesh"));
1209 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBound)
1210 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().UseInGameBound)
1211 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().UseFixedBounds)
1212 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().UsePreSkinnedBounds)
1213 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowPreviewMesh)
1214 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowMorphTargets)
1217 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportMeshInfo", LOCTEXT("CharacterMenu_Actions_MeshInfo", "Mesh Info") );
1220 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowDisplayInfoBasic)
1221 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowDisplayInfoDetailed)
1222 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowDisplayInfoSkelControls)
1223 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().HideDisplayInfo)
1226 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportPreviewOverlayDraw", LOCTEXT("CharacterMenu_Actions_Overlay", "Mesh Overlay Drawing") );
1229 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowOverlayNone)
1230 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneWeight)
1231 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowMorphTargetVerts)
```

<a id="sym-1074177"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1d02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1243 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1d02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1243–1323

```
1242 Захват лямбды — []
1244 Объявляет — const TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InSubMenu);
1246 Если (!AnimEditorViewportTab)
1248   Завершает вызов без значения
1252 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportRootMotion", LOCTEXT("CharacterMenu_RootMotionLabel", "Root Motion") );
1255 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().DoNotProcessRootMotion)
1256 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ProcessRootMotionLoop)
1257 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ProcessRootMotionLoopAndReset)
1261 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportVisualization", LOCTEXT("CharacterMenu_VisualizationsLabel", "Visualizations") );
1264 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowNotificationVisualizations)
1265 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().DoNotVisualizeRootMotion)
1266 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().VisualizeRootMotionTrajectory)
1267 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().VisualizeRootMotionTrajectoryAndOrientation)
1268 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowAssetUserDataVisualizations)
1272 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "AnimViewportAnimation", LOCTEXT("CharacterMenu_Actions_AnimationAsset", "Animation") );
1275 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowRawAnimation)
1276 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowNonRetargetedAnimation)
1277 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowAdditiveBaseBones)
1278 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowSourceRawAnimation)
1280 Объявляет — TSharedPtr<SEditorViewport> ViewportWidget = AnimEditorViewportTab->GetViewportWidget();
1281 Если (ViewportWidget && ViewportWidget->GetViewportClient())
1283   Если (UDebugSkelMeshComponent* PreviewComponent = AnimEditorViewportTab->GetPreviewScene()->GetPreviewMeshComponent())
1286     Объявляет — FUIAction DisableUnlessPreviewInstance;
1287     Записывает в DisableUnlessPreviewInstance.CanExecuteAction значение FCanExecuteAction::CreateLambda( [PreviewComponentWeak = TWeakObjectPtr<UDebugSkelMeshComponent>(PreviewComponent)]() { if (UDebugSkelMeshComponent* PreviewComponent = PreviewComponentWeak.Get()) { return ( PreviewComponent->PreviewInstance && (PreviewComponent->PreviewInstance == PreviewComponent->GetAnimInstance()) ); } return false; } )
1302     Вызывает Section.AddSubMenu( "MirrorSubMenu", LOCTEXT("CharacterMenu_AnimationSubMenu_MirrorSubMenu", "Mirror"), LOCTEXT( "CharacterMenu_AnimationSubMenu_MirrorSubMenuToolTip", "Mirror the animation using the selected mirror data table" ), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic( &UE::AnimationEditor::Private::FillCharacterMirrorMenu )), DisableUnlessPreviewInstance, EUserInterfaceActionType::Button, false, FSlateIcon(), false )
1320 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBakedAnimation)
1321 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().DisablePostProcessBlueprint)
```

<a id="sym-1074178"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1d02::__anonc8bc0e4e1e02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1289 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1d02::__anonc8bc0e4e1e02()
```

Лямбда AST · строки 1289–1299

```
1288 Захват лямбды — [PreviewComponentWeak = TWeakObjectPtr<UDebugSkelMeshComponent>(PreviewComponent)]
1290 Если (UDebugSkelMeshComponent* PreviewComponent = PreviewComponentWeak.Get())
1292   Возвращает ( PreviewComponent->PreviewInstance && (PreviewComponent->PreviewInstance == PreviewComponent->GetAnimInstance()) )
1298 Возвращает false
```

<a id="sym-1074179"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1f02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1333 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e1f02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1333–1353

```
1332 Захват лямбды — []
1334 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InSubMenu);
1336 Если (!AnimEditorViewportTab)
1338   Завершает вызов без значения
1342 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("BonesAndSockets", LOCTEXT("CharacterMenu_BonesAndSocketsLabel", "Show"));
1344 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowSockets)
1345 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowAttributes)
1346 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneNames)
1347 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().ShowBoneColors)
1351 Вызывает UE::Persona::ViewportToolbar::MakeShowBonesMenuSection(InSubMenu)
```

<a id="sym-1074180"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2002

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1361 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2002(FToolMenuSection& InSection)
```

Лямбда AST · строки 1361–1392

```
1360 Захват лямбды — []
1362 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InSection);
1364 Если (!AnimEditorViewportTab)
1366   Завершает вызов без значения
1369 Объявляет — TSharedPtr<FAnimationEditorPreviewScene> PreviewScene = AnimEditorViewportTab->GetPreviewScene();
1370 Если (!PreviewScene)
1372   Завершает вызов без значения
1375 Объявляет — UDebugSkelMeshComponent* PreviewComp = PreviewScene->GetPreviewMeshComponent();
1376 Если (PreviewComp && GetDefault<UPersonaOptions>()->bExposeClothingSceneElementMenu)
1378   Объявляет — constexpr bool bInOpenSubMenuOnClick = false;
1379   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = false;
1380   Вызывает InSection.AddSubMenu( "ClothingSubMenu", LOCTEXT("CharacterMenu_ClothingSubMenu", "Clothing"), LOCTEXT("CharacterMenu_ClothingSubMenuToolTip", "Options relating to clothing"), FNewToolMenuChoice( FNewToolMenuDelegate::CreateStatic(&UE::AnimationEditor::Private::FillCharacterClothingMenu) ), bInOpenSubMenuOnClick, TAttribute<FSlateIcon>(), bShouldCloseWindowAfterMenuSelection )
```

<a id="sym-1074181"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2102

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1402 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2102(UToolMenu* InSubMenu)
```

Лямбда AST · строки 1402–1407

```
1401 Захват лямбды — []
1403 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("AnimViewportAudio", LOCTEXT("CharacterMenu_Audio", "Audio"));
1405 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().MuteAudio)
1406 Вызывает Section.AddMenuEntry(FAnimViewportShowCommands::Get().UseAudioAttenuation)
```

<a id="sym-1074182"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2202

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1414 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2202(FToolMenuSection& InSection)
```

Лямбда AST · строки 1414–1422

```
1413 Захват лямбды — []
1415 Вызывает InSection.AddSubMenu( TEXT("TimecodeSubMenu"), LOCTEXT("CharacterMenu_TimecodeSubMenu", "Timecode"), LOCTEXT("CharacterMenu_TimecodeSubMenuToolTip", "Timecode options"), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&UE::AnimationEditor::Private::FillCharacterTimecodeMenu )) )
```

<a id="sym-1074183"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2302

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1430 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2302(FToolMenuSection& InSection)
```

Лямбда AST · строки 1430–1438

```
1429 Захват лямбды — []
1431 Вызывает InSection.AddSubMenu( TEXT("AdvancedSubMenu"), LOCTEXT("CharacterMenu_AdvancedSubMenu", "Advanced"), LOCTEXT("CharacterMenu_AdvancedSubMenuToolTip", "Advanced options"), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&UE::AnimationEditor::Private::FillCharacterAdvancedMenu )) )
```

<a id="sym-1074184"></a>

## UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2402

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1443 · function

```
UE::AnimationEditor::AddSceneElementsSection::__anonc8bc0e4e2402(const FToolMenuEntry& A, const FToolMenuEntry& B, const FToolMenuContext& Context)
```

Лямбда AST · строки 1443–1454

```
1442 Захват лямбды — []
1444 Если (A.Name == "AdvancedSubMenu")
1446   Возвращает false
1448 Если (B.Name == "AdvancedSubMenu")
1450   Возвращает true
1453 Возвращает A.Label.Get().CompareTo(B.Label.Get()) < 0
```

<a id="sym-1074185"></a>

## UE::AnimationEditor::CreateLODSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1457 · function

```
FToolMenuEntry UE::AnimationEditor::CreateLODSubmenu()
```

Границы Ctags · строки 1457–1503

```
1459 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitDynamicEntry( "DynamicLODOptions", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InDynamicSection); if (!AnimEditorViewportTab) { return; } // Label updates based on currently selected LOD const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakTab = AnimEditorViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin()) { return GetLODMenuLabel(ViewportTab); } return LOCTEXT("LODSubmenuLabel", "LOD"); } ); FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "LOD", Label, LOCTEXT( "LODMenuTooltip", "LOD Options. Control how LODs are displayed.\nShift-clicking items will 'pin' them to the toolbar." ), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::Private::PopulateLODSubmenu(Submenu); } ) ); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } ) );
1502 Возвращает Entry
```

<a id="sym-1074186"></a>

## UE::AnimationEditor::CreateLODSubmenu::__anonc8bc0e4e2502

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1463 · function

```
void UE::AnimationEditor::CreateLODSubmenu::__anonc8bc0e4e2502(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 1463–1498

```
1462 Захват лямбды — []
1464 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InDynamicSection);
1466 Если (!AnimEditorViewportTab)
1468   Завершает вызов без значения
1472 Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakTab = AnimEditorViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin()) { return GetLODMenuLabel(ViewportTab); } return LOCTEXT("LODSubmenuLabel", "LOD"); } );
1484 Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "LOD", Label, LOCTEXT( "LODMenuTooltip", "LOD Options. Control how LODs are displayed.\nShift-clicking items will 'pin' them to the toolbar." ), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::Private::PopulateLODSubmenu(Submenu); } ) );
1497 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-1074187"></a>

## UE::AnimationEditor::CreateLODSubmenu::__anonc8bc0e4e2502::__anonc8bc0e4e2602

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1474 · function

```
UE::AnimationEditor::CreateLODSubmenu::__anonc8bc0e4e2502::__anonc8bc0e4e2602()
```

Лямбда AST · строки 1474–1481

```
1473 Захват лямбды — [WeakTab = AnimEditorViewportTab.ToWeakPtr()]
1475 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin())
1477   Возвращает GetLODMenuLabel(ViewportTab)
1480 Возвращает LOCTEXT("LODSubmenuLabel", "LOD")
```

<a id="sym-1074188"></a>

## UE::AnimationEditor::CreateLODSubmenu::__anonc8bc0e4e2502::__anonc8bc0e4e2702

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1492 · function

```
void UE::AnimationEditor::CreateLODSubmenu::__anonc8bc0e4e2502::__anonc8bc0e4e2702(UToolMenu* Submenu)
```

Лямбда AST · строки 1492–1494

```
1491 Захват лямбды — []
1493 Вызывает UE::AnimationEditor::Private::PopulateLODSubmenu(Submenu)
```

<a id="sym-1074189"></a>

## UE::AnimationEditor::GetLODMenuLabel

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1505 · function

```
FText UE::AnimationEditor::GetLODMenuLabel(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

Границы Ctags · строки 1505–1524

```
1507 Объявляет — FText Label = LOCTEXT("LODMenu_AutoLabel", "LOD Auto");
1509 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = InAnimEditorViewportTab.Pin())
1511   Объявляет — int32 LODSelectionType = ViewportTab->GetLODSelection();
1513   Если (ViewportTab->IsTrackingAttachedMeshLOD())
1515     Записывает в Label значение FText::Format(LOCTEXT("LODMenu_DebugLabel", "LOD Debug ({0})"), FText::AsNumber(LODSelectionType - 1))
1517   Иначе
1517     Если (LODSelectionType > 0)
1519       Объявляет — FString TitleLabel = FString::Printf(TEXT("LOD %d"), LODSelectionType - 1);
1520       Записывает в Label значение FText::FromString(TitleLabel)
1523 Возвращает Label
```

<a id="sym-1074190"></a>

## UE::AnimationEditor::MakeFloorOffsetWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1526 · function

```
TSharedRef<SWidget> UE::AnimationEditor::MakeFloorOffsetWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTabWeak)
```

Границы Ctags · строки 1526–1592

```
1529 Объявляет — constexpr float FOVMin = -100.0f;
1530 Объявляет — constexpr float FOVMax = 100.0f;
1532 Возвращает // clang-format off SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(FOVMin) .MaxValue(FOVMax) .Value_Lambda( [InAnimEditorViewportTabWeak]() { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin()) { if (ViewportClient->GetViewportWidget() && ViewportClient->GetViewportWidget()->GetViewportClient()) { FAnimationViewportClient& AnimViewportClient = (FAnimationViewportClient&)ViewportClient->GetLevelViewportClient(); return AnimViewportClient.GetFloorOffset(); } } return 0.0f; }) .OnBeginSliderMovement_Lambda( [InAnimEditorViewportTabWeak]() { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin()) { ViewportClient->OnBeginSliderMovementFloorOffset(); } }) .OnValueChanged_Lambda( [InAnimEditorViewportTabWeak](float InNewValue) { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin()) { ViewportClient->OnFloorOffsetChanged(InNewValue); } }) .OnValueCommitted_Lambda( [InAnimEditorViewportTabWeak](float InNewValue, ETextCommit::Type InCommitType) { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin()) { ViewportClient->OnFloorOffsetCommitted(InNewValue, InCommitType); } }) .ToolTipText(LOCTEXT("FloorOffsetToolTip", "Height offset for the floor mesh (stored per-mesh)")) ] ] ]
```

<a id="sym-1074191"></a>

## UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2802

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1552 · function

```
UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2802()
```

Лямбда AST · строки 1552–1562

```
1551 Захват лямбды — [InAnimEditorViewportTabWeak]
1553 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin())
1555   Если (ViewportClient->GetViewportWidget() && ViewportClient->GetViewportWidget()->GetViewportClient())
1557     Объявляет — FAnimationViewportClient& AnimViewportClient = (FAnimationViewportClient&)ViewportClient->GetLevelViewportClient();
1558     Возвращает AnimViewportClient.GetFloorOffset()
1561 Возвращает 0.0f
```

<a id="sym-1074192"></a>

## UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2902

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1565 · function

```
UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2902()
```

Лямбда AST · строки 1565–1570

```
1564 Захват лямбды — [InAnimEditorViewportTabWeak]
1566 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin())
1568   Вызывает ViewportClient->OnBeginSliderMovementFloorOffset()
```

<a id="sym-1074193"></a>

## UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2a02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1573 · function

```
UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2a02(float InNewValue)
```

Лямбда AST · строки 1573–1578

```
1572 Захват лямбды — [InAnimEditorViewportTabWeak]
1574 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin())
1576   Вызывает ViewportClient->OnFloorOffsetChanged(InNewValue)
```

<a id="sym-1074194"></a>

## UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2b02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1581 · function

```
UE::AnimationEditor::MakeFloorOffsetWidget::__anonc8bc0e4e2b02(float InNewValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1581–1586

```
1580 Захват лямбды — [InAnimEditorViewportTabWeak]
1582 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportClient = InAnimEditorViewportTabWeak.Pin())
1584   Вызывает ViewportClient->OnFloorOffsetCommitted(InNewValue, InCommitType)
```

<a id="sym-1074195"></a>

## UE::AnimationEditor::ExtendCameraMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1594 · function

```
void UE::AnimationEditor::ExtendCameraMenu(FName InCameraOptionsMenuName)
```

Границы Ctags · строки 1594–1649

```
1596 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(InCameraOptionsMenuName);
1597 Если (!Menu)
1599   Завершает вызов без значения
1602 Вызывает Menu->AddDynamicSection( "AnimEditorCameraExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { UUnrealEdViewportToolbarContext* const EditorViewportContext = InDynamicMenu->FindContext<UUnrealEdViewportToolbarContext>(); if (!EditorViewportContext) { return; } const TSharedPtr<SEditorViewport> EditorViewport = EditorViewportContext->Viewport.Pin(); if (!EditorViewport) { return; } FToolMenuSection& MovementSection = InDynamicMenu->FindOrAddSection("Movement"); MovementSection.AddSeparator("PositioningSeparator_1"); MovementSection.AddSubMenu( "FollowMode", LOCTEXT("CameraFollowModeLabel", "Follow Mode"), LOCTEXT("CameraFollowModeTooltip", "Set various camera follow modes"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UE::AnimationEditor::FillFollowModeSubmenu(InMenu); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimViewportMenu.CameraFollow") ); MovementSection.AddMenuEntry(FAnimViewportMenuCommands::Get().TogglePauseAnimationOnCameraMove); FToolMenuSection& DefaultCameraSection = InDynamicMenu->FindOrAddSection("DefaultCamera", LOCTEXT("DefaultCameraLabel", "Default Camera")); DefaultCameraSection.AddMenuEntry(FAnimViewportMenuCommands::Get().JumpToDefaultCamera); DefaultCameraSection.AddMenuEntry(FAnimViewportMenuCommands::Get().SaveCameraAsDefault); DefaultCameraSection.AddMenuEntry(FAnimViewportMenuCommands::Get().ClearDefaultCamera); } ) )
```

<a id="sym-1074196"></a>

## UE::AnimationEditor::ExtendCameraMenu::__anonc8bc0e4e2c02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1606 · function

```
UE::AnimationEditor::ExtendCameraMenu::__anonc8bc0e4e2c02(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 1606–1646

```
1605 Захват лямбды — []
1607 Объявляет — UUnrealEdViewportToolbarContext* const EditorViewportContext = InDynamicMenu->FindContext<UUnrealEdViewportToolbarContext>();
1609 Если (!EditorViewportContext)
1611   Завершает вызов без значения
1614 Объявляет — const TSharedPtr<SEditorViewport> EditorViewport = EditorViewportContext->Viewport.Pin();
1615 Если (!EditorViewport)
1617   Завершает вызов без значения
1620 Объявляет — FToolMenuSection& MovementSection = InDynamicMenu->FindOrAddSection("Movement");
1622 Вызывает MovementSection.AddSeparator("PositioningSeparator_1")
1624 Вызывает MovementSection.AddSubMenu( "FollowMode", LOCTEXT("CameraFollowModeLabel", "Follow Mode"), LOCTEXT("CameraFollowModeTooltip", "Set various camera follow modes"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UE::AnimationEditor::FillFollowModeSubmenu(InMenu); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimViewportMenu.CameraFollow") )
1638 Вызывает MovementSection.AddMenuEntry(FAnimViewportMenuCommands::Get().TogglePauseAnimationOnCameraMove)
1640 Объявляет — FToolMenuSection& DefaultCameraSection = InDynamicMenu->FindOrAddSection("DefaultCamera", LOCTEXT("DefaultCameraLabel", "Default Camera"));
1643 Вызывает DefaultCameraSection.AddMenuEntry(FAnimViewportMenuCommands::Get().JumpToDefaultCamera)
1644 Вызывает DefaultCameraSection.AddMenuEntry(FAnimViewportMenuCommands::Get().SaveCameraAsDefault)
1645 Вызывает DefaultCameraSection.AddMenuEntry(FAnimViewportMenuCommands::Get().ClearDefaultCamera)
```

<a id="sym-1074197"></a>

## UE::AnimationEditor::ExtendCameraMenu::__anonc8bc0e4e2c02::__anonc8bc0e4e2d02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1630 · function

```
UE::AnimationEditor::ExtendCameraMenu::__anonc8bc0e4e2c02::__anonc8bc0e4e2d02(UToolMenu* InMenu)
```

Лямбда AST · строки 1630–1632

```
1629 Захват лямбды — []
1631 Вызывает UE::AnimationEditor::FillFollowModeSubmenu(InMenu)
```

<a id="sym-1074198"></a>

## UE::AnimationEditor::FillFollowModeSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1651 · function

```
void UE::AnimationEditor::FillFollowModeSubmenu(UToolMenu * InMenu)
```

Границы Ctags · строки 1651–1800

```
1653 Если (!InMenu)
1655   Завершает вызов без значения
1658 Объявляет — FToolMenuSection& CameraFollowModeSection = InMenu->FindOrAddSection( "AnimViewportCameraFollowMode", LOCTEXT("ViewMenu_CameraFollowModeLabel", "Camera Follow Mode") );
1662 Вызывает CameraFollowModeSection.AddMenuEntry(FAnimViewportMenuCommands::Get().CameraFollowNone)
1663 Вызывает CameraFollowModeSection.AddMenuEntry(FAnimViewportMenuCommands::Get().CameraFollowRoot)
1664 Вызывает CameraFollowModeSection.AddMenuEntry(FAnimViewportMenuCommands::Get().CameraFollowBounds)
1666 Вызывает CameraFollowModeSection.AddSubMenu( "CameraFollowBone", LOCTEXT("CameraFollowBone_DisplayName", "Orbit Bone"), LOCTEXT("CameraFollowBone_ToolTip", "Select a bone for the camera to follow and orbit around"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubmenu) { InSubmenu->AddDynamicSection( "CameraFollowModeBoneSubmenu", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSectionMenu) { TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSectionMenu); if (!ViewportTab) { return; } FToolMenuSection& FollowModeBoneSection = InSectionMenu->FindOrAddSection( "CameraFollowModeBoneSection", LOCTEXT("CameraFollowModeBoneSection_Label", "Follow Bone Options") ); FollowModeBoneSection.AddEntry(FToolMenuEntry::InitWidget( "FollowBoneWidget", UE::AnimationEditor::MakeFollowBoneWidget(ViewportTab, nullptr), FText() )); FollowModeBoneSection.AddMenuEntry( "LockRotation", LOCTEXT("LockRotation_DisplayName", "Lock Rotation"), LOCTEXT("LockRotation_ToolTip", "Keep viewport camera rotation aligned to the orbited bone."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { Viewport->ToggleRotateCameraToFollowBone(); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { return Viewport->GetShouldRotateCameraToFollowBone(); } return false; } ) ), EUserInterfaceActionType::ToggleButton ); } ) ); } ) )
1730 Вызывает CameraFollowModeSection.AddSubMenu( "BoneAsCamera", LOCTEXT("BoneAsCamera_DisplayName", "Bone As Camera"), LOCTEXT("BoneAsCamera_ToolTip", "Select a bone for the camera to look out of"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSubmenu) { InSubmenu->AddDynamicSection( "BoneAsCameraSubmenu", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSectionMenu) { TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSectionMenu); if (!ViewportTab) { return; } FToolMenuSection& BoneAsCameraModeSelection = InSectionMenu->FindOrAddSection( "BoneAsCameraSection", LOCTEXT("BoneAsCameraSection_Label", "Bone Selector") ); BoneAsCameraModeSelection.AddEntry(FToolMenuEntry::InitWidget( "BoneAsCameraWidget", UE::AnimationEditor::Private::MakeBoneAsCameraWidget(ViewportTab, nullptr), FText() )); FToolMenuSection& BoneAsCameraForwardAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraForwardAxisSection", LOCTEXT("BoneAsCameraForwardSection_Label", "Forward Axis Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraForward(BoneAsCameraForwardAxisSection, ViewportTab); FToolMenuSection& BoneAsCameraRightAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraRightAxisSection", LOCTEXT("BoneAsCameraRightSection_Label", "Right Axis Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraRight(BoneAsCameraRightAxisSection, ViewportTab); FToolMenuSection& BoneAsCameraUpAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraAxisUpSection", LOCTEXT("BoneAsCameraUpSection_Label", "Up Axis Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraUp(BoneAsCameraUpAxisSection, ViewportTab); FToolMenuSection& BoneAsCameraPositionOffsetSection = InSectionMenu->FindOrAddSection( "BoneAsCameraPositionOffset", LOCTEXT("BoneAsCameraPositoinOffsetSection_Label", "Position Offset Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset(BoneAsCameraPositionOffsetSection, ViewportTab); FToolMenuSection& BoneAsCameraRotationOffsetSection = InSectionMenu->FindOrAddSection( "BoneAsCameraRotationOffset", LOCTEXT("BoneAsCameraRotationOffsetSection_Label", "Rotation Offset Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset(BoneAsCameraRotationOffsetSection, ViewportTab); } ) ); } ), false //ShouldCloseWindowAfterSelection )
```

<a id="sym-1074199"></a>

## UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1672 · function

```
UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02(UToolMenu* InSubmenu)
```

Лямбда AST · строки 1672–1726

```
1671 Захват лямбды — []
1673 Вызывает InSubmenu->AddDynamicSection( "CameraFollowModeBoneSubmenu", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSectionMenu) { TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSectionMenu); if (!ViewportTab) { return; } FToolMenuSection& FollowModeBoneSection = InSectionMenu->FindOrAddSection( "CameraFollowModeBoneSection", LOCTEXT("CameraFollowModeBoneSection_Label", "Follow Bone Options") ); FollowModeBoneSection.AddEntry(FToolMenuEntry::InitWidget( "FollowBoneWidget", UE::AnimationEditor::MakeFollowBoneWidget(ViewportTab, nullptr), FText() )); FollowModeBoneSection.AddMenuEntry( "LockRotation", LOCTEXT("LockRotation_DisplayName", "Lock Rotation"), LOCTEXT("LockRotation_ToolTip", "Keep viewport camera rotation aligned to the orbited bone."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { Viewport->ToggleRotateCameraToFollowBone(); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { return Viewport->GetShouldRotateCameraToFollowBone(); } return false; } ) ), EUserInterfaceActionType::ToggleButton ); } ) )
```

<a id="sym-1074200"></a>

## UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02::__anonc8bc0e4e2f02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1677 · function

```
UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02::__anonc8bc0e4e2f02(UToolMenu* InSectionMenu)
```

Лямбда AST · строки 1677–1723

```
1676 Захват лямбды — []
1678 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSectionMenu);
1680 Если (!ViewportTab)
1682   Завершает вызов без значения
1685 Объявляет — FToolMenuSection& FollowModeBoneSection = InSectionMenu->FindOrAddSection( "CameraFollowModeBoneSection", LOCTEXT("CameraFollowModeBoneSection_Label", "Follow Bone Options") );
1689 Вызывает FollowModeBoneSection.AddEntry(FToolMenuEntry::InitWidget( "FollowBoneWidget", UE::AnimationEditor::MakeFollowBoneWidget(ViewportTab, nullptr), FText() ))
1693 Вызывает FollowModeBoneSection.AddMenuEntry( "LockRotation", LOCTEXT("LockRotation_DisplayName", "Lock Rotation"), LOCTEXT("LockRotation_ToolTip", "Keep viewport camera rotation aligned to the orbited bone."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { Viewport->ToggleRotateCameraToFollowBone(); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [ViewportWeak = ViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin()) { return Viewport->GetShouldRotateCameraToFollowBone(); } return false; } ) ), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1074201"></a>

## UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02::__anonc8bc0e4e2f02::__anonc8bc0e4e3002

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1701 · function

```
UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02::__anonc8bc0e4e2f02::__anonc8bc0e4e3002()
```

Лямбда AST · строки 1701–1706

```
1700 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
1702 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
1704   Вызывает Viewport->ToggleRotateCameraToFollowBone()
```

<a id="sym-1074202"></a>

## UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02::__anonc8bc0e4e2f02::__anonc8bc0e4e3102

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1711 · function

```
UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e2e02::__anonc8bc0e4e2f02::__anonc8bc0e4e3102()
```

Лямбда AST · строки 1711–1718

```
1710 Захват лямбды — [ViewportWeak = ViewportTab.ToWeakPtr()]
1712 Если (TSharedPtr<SAnimationEditorViewportTabBody> Viewport = ViewportWeak.Pin())
1714   Возвращает Viewport->GetShouldRotateCameraToFollowBone()
1717 Возвращает false
```

<a id="sym-1074203"></a>

## UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e3202

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1736 · function

```
UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e3202(UToolMenu* InSubmenu)
```

Лямбда AST · строки 1736–1796

```
1735 Захват лямбды — []
1737 Вызывает InSubmenu->AddDynamicSection( "BoneAsCameraSubmenu", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InSectionMenu) { TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSectionMenu); if (!ViewportTab) { return; } FToolMenuSection& BoneAsCameraModeSelection = InSectionMenu->FindOrAddSection( "BoneAsCameraSection", LOCTEXT("BoneAsCameraSection_Label", "Bone Selector") ); BoneAsCameraModeSelection.AddEntry(FToolMenuEntry::InitWidget( "BoneAsCameraWidget", UE::AnimationEditor::Private::MakeBoneAsCameraWidget(ViewportTab, nullptr), FText() )); FToolMenuSection& BoneAsCameraForwardAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraForwardAxisSection", LOCTEXT("BoneAsCameraForwardSection_Label", "Forward Axis Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraForward(BoneAsCameraForwardAxisSection, ViewportTab); FToolMenuSection& BoneAsCameraRightAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraRightAxisSection", LOCTEXT("BoneAsCameraRightSection_Label", "Right Axis Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraRight(BoneAsCameraRightAxisSection, ViewportTab); FToolMenuSection& BoneAsCameraUpAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraAxisUpSection", LOCTEXT("BoneAsCameraUpSection_Label", "Up Axis Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraUp(BoneAsCameraUpAxisSection, ViewportTab); FToolMenuSection& BoneAsCameraPositionOffsetSection = InSectionMenu->FindOrAddSection( "BoneAsCameraPositionOffset", LOCTEXT("BoneAsCameraPositoinOffsetSection_Label", "Position Offset Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset(BoneAsCameraPositionOffsetSection, ViewportTab); FToolMenuSection& BoneAsCameraRotationOffsetSection = InSectionMenu->FindOrAddSection( "BoneAsCameraRotationOffset", LOCTEXT("BoneAsCameraRotationOffsetSection_Label", "Rotation Offset Selector") ); UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset(BoneAsCameraRotationOffsetSection, ViewportTab); } ) )
```

<a id="sym-1074204"></a>

## UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e3202::__anonc8bc0e4e3302

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1741 · function

```
UE::AnimationEditor::FillFollowModeSubmenu::__anonc8bc0e4e3202::__anonc8bc0e4e3302(UToolMenu* InSectionMenu)
```

Лямбда AST · строки 1741–1793

```
1740 Захват лямбды — []
1742 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSectionMenu);
1745 Если (!ViewportTab)
1747   Завершает вызов без значения
1750 Объявляет — FToolMenuSection& BoneAsCameraModeSelection = InSectionMenu->FindOrAddSection( "BoneAsCameraSection", LOCTEXT("BoneAsCameraSection_Label", "Bone Selector") );
1755 Вызывает BoneAsCameraModeSelection.AddEntry(FToolMenuEntry::InitWidget( "BoneAsCameraWidget", UE::AnimationEditor::Private::MakeBoneAsCameraWidget(ViewportTab, nullptr), FText() ))
1759 Объявляет — FToolMenuSection& BoneAsCameraForwardAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraForwardAxisSection", LOCTEXT("BoneAsCameraForwardSection_Label", "Forward Axis Selector") );
1764 Вызывает UE::AnimationEditor::Private::SetupBoneAsCameraForward(BoneAsCameraForwardAxisSection, ViewportTab)
1766 Объявляет — FToolMenuSection& BoneAsCameraRightAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraRightAxisSection", LOCTEXT("BoneAsCameraRightSection_Label", "Right Axis Selector") );
1771 Вызывает UE::AnimationEditor::Private::SetupBoneAsCameraRight(BoneAsCameraRightAxisSection, ViewportTab)
1773 Объявляет — FToolMenuSection& BoneAsCameraUpAxisSection = InSectionMenu->FindOrAddSection( "BoneAsCameraAxisUpSection", LOCTEXT("BoneAsCameraUpSection_Label", "Up Axis Selector") );
1778 Вызывает UE::AnimationEditor::Private::SetupBoneAsCameraUp(BoneAsCameraUpAxisSection, ViewportTab)
1780 Объявляет — FToolMenuSection& BoneAsCameraPositionOffsetSection = InSectionMenu->FindOrAddSection( "BoneAsCameraPositionOffset", LOCTEXT("BoneAsCameraPositoinOffsetSection_Label", "Position Offset Selector") );
1785 Вызывает UE::AnimationEditor::Private::SetupBoneAsCameraPositionOffset(BoneAsCameraPositionOffsetSection, ViewportTab)
1787 Объявляет — FToolMenuSection& BoneAsCameraRotationOffsetSection = InSectionMenu->FindOrAddSection( "BoneAsCameraRotationOffset", LOCTEXT("BoneAsCameraRotationOffsetSection_Label", "Rotation Offset Selector") );
1792 Вызывает UE::AnimationEditor::Private::SetupBoneAsCameraRotationOffset(BoneAsCameraRotationOffsetSection, ViewportTab)
```

<a id="sym-1074205"></a>

## UE::AnimationEditor::ExtendViewModesSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1802 · function

```
void UE::AnimationEditor::ExtendViewModesSubmenu(FName InViewModesSubmenuName)
```

Границы Ctags · строки 1802–1873

```
1804 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InViewModesSubmenuName);
1806 Вызывает Submenu->AddDynamicSection( "LevelEditorViewModesExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InDynamicMenu); if (!ViewportTab) { return; } FToolMenuSection& Section = InDynamicMenu->FindOrAddSection("ViewMode"); Section.AddSubMenu( "VisualizeBufferViewMode", LOCTEXT("VisualizeBufferViewModeDisplayName", "Buffer Visualization"), LOCTEXT("BufferVisualizationMenu_ToolTip", "Select a mode for buffer visualization"), FNewMenuDelegate::CreateStatic(&FBufferVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakTab = ViewportTab.ToWeakPtr()]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = WeakTab.Pin()) { const FEditorViewportClient& ViewportClient = Viewport->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer); } return false; } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeBufferMode") ); Section.AddSubMenu( "VisualizeNanite", LOCTEXT("VisualizeNaniteDisplayName", "Nanite Visualization"), LOCTEXT("NaniteVisualizationMenu_ToolTip", "Select a mode for Nanite visualization"), FNewMenuDelegate::CreateStatic(&FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakTab = ViewportTab.ToWeakPtr()]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = WeakTab.Pin()) { FEditorViewportClient& ViewportClient = Viewport->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeNanite); } return false; } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeNaniteMode") ); } ) )
```

<a id="sym-1074206"></a>

## UE::AnimationEditor::ExtendViewModesSubmenu::__anonc8bc0e4e3402

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1810 · function

```
UE::AnimationEditor::ExtendViewModesSubmenu::__anonc8bc0e4e3402(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 1810–1870

```
1809 Захват лямбды — []
1811 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InDynamicMenu);
1814 Если (!ViewportTab)
1816   Завершает вызов без значения
1819 Объявляет — FToolMenuSection& Section = InDynamicMenu->FindOrAddSection("ViewMode");
1820 Вызывает Section.AddSubMenu( "VisualizeBufferViewMode", LOCTEXT("VisualizeBufferViewModeDisplayName", "Buffer Visualization"), LOCTEXT("BufferVisualizationMenu_ToolTip", "Select a mode for buffer visualization"), FNewMenuDelegate::CreateStatic(&FBufferVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakTab = ViewportTab.ToWeakPtr()]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = WeakTab.Pin()) { const FEditorViewportClient& ViewportClient = Viewport->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer); } return false; } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeBufferMode") )
1845 Вызывает Section.AddSubMenu( "VisualizeNanite", LOCTEXT("VisualizeNaniteDisplayName", "Nanite Visualization"), LOCTEXT("NaniteVisualizationMenu_ToolTip", "Select a mode for Nanite visualization"), FNewMenuDelegate::CreateStatic(&FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakTab = ViewportTab.ToWeakPtr()]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = WeakTab.Pin()) { FEditorViewportClient& ViewportClient = Viewport->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeNanite); } return false; } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeNaniteMode") )
```

<a id="sym-1074207"></a>

## UE::AnimationEditor::ExtendViewModesSubmenu::__anonc8bc0e4e3402::__anonc8bc0e4e3502

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1830 · function

```
UE::AnimationEditor::ExtendViewModesSubmenu::__anonc8bc0e4e3402::__anonc8bc0e4e3502()
```

Лямбда AST · строки 1830–1838

```
1829 Захват лямбды — [WeakTab = ViewportTab.ToWeakPtr()]
1831 Если (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = WeakTab.Pin())
1833   Объявляет — const FEditorViewportClient& ViewportClient = Viewport->GetViewportClient();
1834   Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer)
1837 Возвращает false
```

<a id="sym-1074208"></a>

## UE::AnimationEditor::ExtendViewModesSubmenu::__anonc8bc0e4e3402::__anonc8bc0e4e3602

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1855 · function

```
UE::AnimationEditor::ExtendViewModesSubmenu::__anonc8bc0e4e3402::__anonc8bc0e4e3602()
```

Лямбда AST · строки 1855–1863

```
1854 Захват лямбды — [WeakTab = ViewportTab.ToWeakPtr()]
1856 Если (const TSharedPtr<SAnimationEditorViewportTabBody> Viewport = WeakTab.Pin())
1858   Объявляет — FEditorViewportClient& ViewportClient = Viewport->GetViewportClient();
1859   Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeNanite)
1862 Возвращает false
```

<a id="sym-1074209"></a>

## UE::AnimationEditor::GetViewModesLegacyExtenders

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1875 · function

```
TSharedRef<FExtender> UE::AnimationEditor::GetViewModesLegacyExtenders(const TWeakPtr<SAnimationEditorViewportTabBody> & InViewport)
```

Границы Ctags · строки 1875–1927

```
1877 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
1879 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTabPinned = InViewport.Pin();
1880 Если (!ViewportTabPinned)
1882   Возвращает Extender
1885 Объявляет — TSharedPtr<SEditorViewport> EditorViewport = ViewportTabPinned->GetViewportWidget();
1886 Если (!EditorViewport)
1888   Возвращает Extender
1891 Вызывает Extender->AddMenuExtension( TEXT("ViewMode"), EExtensionHook::After, EditorViewport->GetCommandList(), FMenuExtensionDelegate::CreateLambda( [InViewportWeak = InViewport](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddSubMenu( LOCTEXT("VisualizeBufferViewModeDisplayName", "Buffer Visualization"), LOCTEXT("BufferVisualizationMenu_ToolTip", "Select a mode for buffer visualization"), FNewMenuDelegate::CreateStatic(&FBufferVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [InViewportWeak]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> ViewportPtr = InViewportWeak.Pin()) { const FEditorViewportClient& ViewportClient = ViewportPtr->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer); } return false; } ) ), "VisualizeBufferViewMode", EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeBufferMode") ); } ) )
1926 Возвращает Extender
```

<a id="sym-1074210"></a>

## UE::AnimationEditor::GetViewModesLegacyExtenders::__anonc8bc0e4e3702

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1897 · function

```
UE::AnimationEditor::GetViewModesLegacyExtenders::__anonc8bc0e4e3702(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1897–1922

```
1896 Захват лямбды — [InViewportWeak = InViewport]
1898 Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("VisualizeBufferViewModeDisplayName", "Buffer Visualization"), LOCTEXT("BufferVisualizationMenu_ToolTip", "Select a mode for buffer visualization"), FNewMenuDelegate::CreateStatic(&FBufferVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [InViewportWeak]() { if (const TSharedPtr<SAnimationEditorViewportTabBody> ViewportPtr = InViewportWeak.Pin()) { const FEditorViewportClient& ViewportClient = ViewportPtr->GetViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer); } return false; } ) ), "VisualizeBufferViewMode", EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeBufferMode") )
```

<a id="sym-1074211"></a>

## UE::AnimationEditor::GetViewModesLegacyExtenders::__anonc8bc0e4e3702::__anonc8bc0e4e3802

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1907 · function

```
UE::AnimationEditor::GetViewModesLegacyExtenders::__anonc8bc0e4e3702::__anonc8bc0e4e3802()
```

Лямбда AST · строки 1907–1914

```
1906 Захват лямбды — [InViewportWeak]
1908 Если (const TSharedPtr<SAnimationEditorViewportTabBody> ViewportPtr = InViewportWeak.Pin())
1910   Объявляет — const FEditorViewportClient& ViewportClient = ViewportPtr->GetViewportClient();
1911   Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer)
1913 Возвращает false
```

<a id="sym-1074212"></a>

## UE::AnimationEditor::AddPhysicsMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1929 · function

```
void UE::AnimationEditor::AddPhysicsMenu(FName InPhysicsSubmenuName,FToolMenuInsert InInsertPosition)
```

Границы Ctags · строки 1929–1980

```
1931 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InPhysicsSubmenuName);
1932 Если (!Submenu)
1934   Завершает вызов без значения
1937 Если (FToolMenuSection* RightSection = Submenu->FindSection("Right"))
1939   Вызывает RightSection->AddDynamicEntry( "PhysicsDynamic", FNewToolMenuSectionDelegate::CreateLambda( [InInsertPosition](FToolMenuSection& InSection) { TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSection); if (!ViewportTab) { return; } if (TSharedPtr<SAnimationEditorViewport> ViewportWidget = StaticCastSharedPtr<SAnimationEditorViewport>(ViewportTab->GetViewportWidget())) { // Only show physics sub menu when needed if (ViewportWidget->IsPhysicsEditor()) { FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Physics", LOCTEXT("PhysicsLabel", "Physics"), LOCTEXT("PhysicsTooltip", "Physics Options. Use this to control the physics of the scene."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::FillPhysicsSubmenu(Submenu); } ) ); Entry.Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetClass.Physics"); Entry.ToolBarData.LabelOverride = FText(); Entry.InsertPosition = InInsertPosition; InSection.AddEntry(Entry); } } } ) )
```

<a id="sym-1074213"></a>

## UE::AnimationEditor::AddPhysicsMenu::__anonc8bc0e4e3902

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1943 · function

```
UE::AnimationEditor::AddPhysicsMenu::__anonc8bc0e4e3902(FToolMenuSection& InSection)
```

Лямбда AST · строки 1943–1976

```
1942 Захват лямбды — [InInsertPosition]
1944 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InSection);
1946 Если (!ViewportTab)
1948   Завершает вызов без значения
1951 Если (TSharedPtr<SAnimationEditorViewport> ViewportWidget = StaticCastSharedPtr<SAnimationEditorViewport>(ViewportTab->GetViewportWidget()))
1955   Если (ViewportWidget->IsPhysicsEditor())
1957     Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Physics", LOCTEXT("PhysicsLabel", "Physics"), LOCTEXT("PhysicsTooltip", "Physics Options. Use this to control the physics of the scene."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::FillPhysicsSubmenu(Submenu); } ) );
1969     Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.AssetClass.Physics")
1970     Записывает в Entry.ToolBarData.LabelOverride значение FText()
1971     Записывает в Entry.InsertPosition значение InInsertPosition
1973     Вызывает InSection.AddEntry(Entry)
```

<a id="sym-1074214"></a>

## UE::AnimationEditor::AddPhysicsMenu::__anonc8bc0e4e3902::__anonc8bc0e4e3a02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1963 · function

```
void UE::AnimationEditor::AddPhysicsMenu::__anonc8bc0e4e3902::__anonc8bc0e4e3a02(UToolMenu* Submenu)
```

Лямбда AST · строки 1963–1965

```
1962 Захват лямбды — []
1964 Вызывает UE::AnimationEditor::FillPhysicsSubmenu(Submenu)
```

<a id="sym-1074215"></a>

## UE::AnimationEditor::FillPhysicsSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1982 · function

```
void UE::AnimationEditor::FillPhysicsSubmenu(UToolMenu * InMenu)
```

Границы Ctags · строки 1982–1993

```
1984 Если (!InMenu)
1986   Завершает вызов без значения
1989 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = Private::GetAnimationEditorViewportTab(InMenu);
1990 Объявляет — TSharedRef<SWidget> PhysicsMenuWidget = GeneratePhysicsMenuWidget(ViewportTab, InMenu->Context.GetAllExtenders());
1992 Вызывает InMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitWidget("Physics", PhysicsMenuWidget, FText()))
```

<a id="sym-1074216"></a>

## UE::AnimationEditor::GeneratePhysicsMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 1995 · function

```
TSharedRef<SWidget> UE::AnimationEditor::GeneratePhysicsMenuWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab,const TSharedPtr<FExtender> & MenuExtender)
```

Границы Ctags · строки 1995–2014

```
1999 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTabPinned = InAnimEditorViewportTab.Pin())
2001   Объявляет — static const FName MenuName("Persona.AnimViewportPhysicsMenu");
2002   Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
2004     Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
2005     Вызывает Menu->AddSection("AnimViewportPhysicsMenu", LOCTEXT("ViewMenu_AnimViewportPhysicsMenu", "Physics Menu"))
2008   Объявляет — FToolMenuContext MenuContext(ViewportTabPinned->GetCommandList(), MenuExtender);
2009   Вызывает ViewportTabPinned->GetAssetEditorToolkit()->InitToolMenuContext(MenuContext)
2010   Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
2013 Возвращает SNullWidget::NullWidget
```

<a id="sym-1074217"></a>

## UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2016 · function

```
void UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu(FName InSubmenuName)
```

Границы Ctags · строки 2016–2052

```
2018 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InSubmenuName);
2019 Если (!Submenu)
2021   Завершает вызов без значения
2024 Вызывает Submenu->AddDynamicSection( "StaticMeshEditorPreviewSceneDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InDynamicMenu); if (!AnimEditorViewportTab) { return; } // Scene Setup { FToolMenuSection& SceneSetupSection = InDynamicMenu->FindOrAddSection("PreviewSceneSettings"); FToolMenuEntry FloorOffsetEntry = FToolMenuEntry::InitWidget( "FloorOffset", MakeFloorOffsetWidget(AnimEditorViewportTab), LOCTEXT("FloorHeightOffset", "Floor Height Offset") ); SceneSetupSection.AddEntry(FloorOffsetEntry); SceneSetupSection.AddMenuEntry(FAnimViewportShowCommands::Get().AutoAlignFloorToMesh); SceneSetupSection.AddEntry(UE::AnimationEditor::CreateTurnTableMenu()); } } ) )
```

<a id="sym-1074218"></a>

## UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu::__anonc8bc0e4e3b02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2028 · function

```
UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu::__anonc8bc0e4e3b02(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 2028–2049

```
2027 Захват лямбды — []
2029 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InDynamicMenu);
2032 Если (!AnimEditorViewportTab)
2034   Завершает вызов без значения
2039 Объявляет — FToolMenuSection& SceneSetupSection = InDynamicMenu->FindOrAddSection("PreviewSceneSettings");
2040 Объявляет — FToolMenuEntry FloorOffsetEntry = FToolMenuEntry::InitWidget( "FloorOffset", MakeFloorOffsetWidget(AnimEditorViewportTab), LOCTEXT("FloorHeightOffset", "Floor Height Offset") );
2045 Вызывает SceneSetupSection.AddEntry(FloorOffsetEntry)
2046 Вызывает SceneSetupSection.AddMenuEntry(FAnimViewportShowCommands::Get().AutoAlignFloorToMesh)
2047 Вызывает SceneSetupSection.AddEntry(UE::AnimationEditor::CreateTurnTableMenu())
```

<a id="sym-1074219"></a>

## UE::AnimationEditor::GetPlaybackMenuLabel

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2054 · function

```
FText UE::AnimationEditor::GetPlaybackMenuLabel(const TWeakPtr<IPersonaPreviewScene> & InPersonaPreviewScene)
```

Границы Ctags · строки 2054–2080

```
2056 Объявляет — FText Label = LOCTEXT("PlaybackError", "Error");
2057 Если (const TSharedPtr<IPersonaPreviewScene>& AnimationEditorPreviewScene = InPersonaPreviewScene.Pin())
2059   Цикл — for (int i = 0; i < EAnimationPlaybackSpeeds::NumPlaybackSpeeds; ++i)
2061     Если (AnimationEditorPreviewScene->IsPlaybackSpeedSelected(i))
2063       Объявляет — const int32 NumFractionalDigits = (i == EAnimationPlaybackSpeeds::Quarter || i == EAnimationPlaybackSpeeds::ThreeQuarters) ? 2 : 1;
2066       Объявляет — const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(NumFractionalDigits) .SetMaximumFractionalDigits(NumFractionalDigits);
2070       Объявляет — float CurrentValue = i == EAnimationPlaybackSpeeds::Type::Custom ? AnimationEditorPreviewScene->GetCustomAnimationSpeed() : EAnimationPlaybackSpeeds::Values[i];
2073       Записывает в Label значение FText::Format( LOCTEXT("AnimViewportPlaybackMenuLabel", "x{0}"), FText::AsNumber(CurrentValue, &FormatOptions) )
2079 Возвращает Label
```

<a id="sym-1074220"></a>

## UE::AnimationEditor::CreatePlaybackSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2082 · function

```
FToolMenuEntry UE::AnimationEditor::CreatePlaybackSubmenu()
```

Границы Ctags · строки 2082–2118

```
2084 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitDynamicEntry( "PlaybackMenu", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { if (UAnimViewportContext* const AnimViewportContext = InDynamicSection.FindContext<UAnimViewportContext>()) { // Label updates based on currently selected LOD const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [PreviewSceneWeak = AnimViewportContext->PersonaPreviewScene]() { return GetPlaybackMenuLabel(PreviewSceneWeak); } ); FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "Playback", Label, LOCTEXT("PlaybackMenuTooltip", "Playback Speed Options. Control the time dilation of the scene's update."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::Private::FillPlaybackMenu(Submenu); } ) ); Entry.ToolBarData.ResizeParams.AllowClipping = false; } } ) );
2117 Возвращает Entry
```

<a id="sym-1074221"></a>

## UE::AnimationEditor::CreatePlaybackSubmenu::__anonc8bc0e4e3c02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2088 · function

```
void UE::AnimationEditor::CreatePlaybackSubmenu::__anonc8bc0e4e3c02(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 2088–2113

```
2087 Захват лямбды — []
2089 Если (UAnimViewportContext* const AnimViewportContext = InDynamicSection.FindContext<UAnimViewportContext>())
2092   Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [PreviewSceneWeak = AnimViewportContext->PersonaPreviewScene]() { return GetPlaybackMenuLabel(PreviewSceneWeak); } );
2099   Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "Playback", Label, LOCTEXT("PlaybackMenuTooltip", "Playback Speed Options. Control the time dilation of the scene's update."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::Private::FillPlaybackMenu(Submenu); } ) );
2111   Записывает в Entry.ToolBarData.ResizeParams.AllowClipping значение false
```

<a id="sym-1074222"></a>

## UE::AnimationEditor::CreatePlaybackSubmenu::__anonc8bc0e4e3c02::__anonc8bc0e4e3d02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2094 · function

```
UE::AnimationEditor::CreatePlaybackSubmenu::__anonc8bc0e4e3c02::__anonc8bc0e4e3d02()
```

Лямбда AST · строки 2094–2096

```
2093 Захват лямбды — [PreviewSceneWeak = AnimViewportContext->PersonaPreviewScene]
2095 Возвращает GetPlaybackMenuLabel(PreviewSceneWeak)
```

<a id="sym-1074223"></a>

## UE::AnimationEditor::CreatePlaybackSubmenu::__anonc8bc0e4e3c02::__anonc8bc0e4e3e02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2105 · function

```
void UE::AnimationEditor::CreatePlaybackSubmenu::__anonc8bc0e4e3c02::__anonc8bc0e4e3e02(UToolMenu* Submenu)
```

Лямбда AST · строки 2105–2107

```
2104 Захват лямбды — []
2106 Вызывает UE::AnimationEditor::Private::FillPlaybackMenu(Submenu)
```

<a id="sym-1074224"></a>

## UE::AnimationEditor::GeneratePlaybackMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2120 · function

```
TSharedRef<SWidget> UE::AnimationEditor::GeneratePlaybackMenu(const TWeakPtr<FAnimationEditorPreviewScene> & InAnimationEditorPreviewScene,const TArray<TSharedPtr<FExtender>> & InExtenders)
```

Границы Ctags · строки 2120–2157

```
2125 Объявляет — FName OldPlaybackMenuName = "AnimationEditor.OldViewportToolbar.PlaybackMenu";
2126 Если (!UToolMenus::Get()->IsMenuRegistered(OldPlaybackMenuName))
2128   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldPlaybackMenuName, NAME_None, EMultiBoxType::Menu, false))
2130     Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UE::AnimationEditor::Private::FillPlaybackMenu(InMenu); } ) )
2142 Объявляет — FToolMenuContext MenuContext;
2144 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(InExtenders);
2145 Вызывает MenuContext.AddExtender(MenuExtender)
2146 Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
2147 Вызывает MenuContext.AddObject(ContextObject)
2149 Если (TSharedPtr<FAnimationEditorPreviewScene> AnimationPreviewScenePinned = InAnimationEditorPreviewScene.Pin())
2151   Вызывает MenuContext.AppendCommandList(AnimationPreviewScenePinned->GetCommandList())
2152   Записывает в ContextObject->PersonaPreviewScene значение AnimationPreviewScenePinned
2156 Возвращает UToolMenus::Get()->GenerateWidget(OldPlaybackMenuName, MenuContext)
```

<a id="sym-1074225"></a>

## UE::AnimationEditor::GeneratePlaybackMenu::__anonc8bc0e4e3f02

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2134 · function

```
UE::AnimationEditor::GeneratePlaybackMenu::__anonc8bc0e4e3f02(UToolMenu* InMenu)
```

Лямбда AST · строки 2134–2136

```
2133 Захват лямбды — []
2135 Вызывает UE::AnimationEditor::Private::FillPlaybackMenu(InMenu)
```

<a id="sym-1074226"></a>

## UE::AnimationEditor::CreateFollowModeMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2159 · function

```
TSharedRef<SWidget> UE::AnimationEditor::CreateFollowModeMenuWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

Границы Ctags · строки 2159–2192

```
2162 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = InAnimEditorViewportTab.Pin();
2163 Если (!AnimEditorViewportTab)
2165   Возвращает SNullWidget::NullWidget
2168 Объявляет — FName OldFollowModeMenuName = "AnimationEditor.OldViewportToolbar.FollowMode";
2169 Если (!UToolMenus::Get()->IsMenuRegistered(OldFollowModeMenuName))
2171   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldFollowModeMenuName, NAME_None, EMultiBoxType::Menu, false))
2173     Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UE::AnimationEditor::FillFollowModeSubmenu(InMenu); } ) )
2184 Объявляет — FToolMenuContext MenuContext;
2186 Вызывает MenuContext.AppendCommandList(AnimEditorViewportTab->GetCommandList())
2187 Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
2188 Записывает в ContextObject->ViewportTabBody значение AnimEditorViewportTab
2189 Вызывает MenuContext.AddObject(ContextObject)
2191 Возвращает UToolMenus::Get()->GenerateWidget(OldFollowModeMenuName, MenuContext)
```

<a id="sym-1074227"></a>

## UE::AnimationEditor::CreateFollowModeMenuWidget::__anonc8bc0e4e4002

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2177 · function

```
UE::AnimationEditor::CreateFollowModeMenuWidget::__anonc8bc0e4e4002(UToolMenu* InMenu)
```

Лямбда AST · строки 2177–2179

```
2176 Захват лямбды — []
2178 Вызывает UE::AnimationEditor::FillFollowModeSubmenu(InMenu)
```

<a id="sym-1074228"></a>

## UE::AnimationEditor::GenerateTurnTableMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2194 · function

```
TSharedRef<SWidget> UE::AnimationEditor::GenerateTurnTableMenu(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

Границы Ctags · строки 2194–2227

```
2197 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = InAnimEditorViewportTab.Pin();
2198 Если (!AnimEditorViewportTab)
2200   Возвращает SNullWidget::NullWidget
2203 Объявляет — FName OldShowMenuName = "AnimationEditor.OldViewportToolbar.TurnTable";
2204 Если (!UToolMenus::Get()->IsMenuRegistered(OldShowMenuName))
2206   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldShowMenuName, NAME_None, EMultiBoxType::Menu, false))
2208     Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UE::AnimationEditor::FillTurnTableSubmenu(InMenu); } ) )
2219 Объявляет — FToolMenuContext MenuContext;
2221 Вызывает MenuContext.AppendCommandList(AnimEditorViewportTab->GetCommandList())
2222 Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
2223 Записывает в ContextObject->ViewportTabBody значение AnimEditorViewportTab
2224 Вызывает MenuContext.AddObject(ContextObject)
2226 Возвращает UToolMenus::Get()->GenerateWidget(OldShowMenuName, MenuContext)
```

<a id="sym-1074229"></a>

## UE::AnimationEditor::GenerateTurnTableMenu::__anonc8bc0e4e4102

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2212 · function

```
UE::AnimationEditor::GenerateTurnTableMenu::__anonc8bc0e4e4102(UToolMenu* InMenu)
```

Лямбда AST · строки 2212–2214

```
2211 Захват лямбды — []
2213 Вызывает UE::AnimationEditor::FillTurnTableSubmenu(InMenu)
```

<a id="sym-1074230"></a>

## UE::AnimationEditor::GenerateLODMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2229 · function

```
TSharedRef<SWidget> UE::AnimationEditor::GenerateLODMenuWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

Границы Ctags · строки 2229–2262

```
2232 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = InAnimEditorViewportTab.Pin();
2233 Если (!AnimEditorViewportTab)
2235   Возвращает SNullWidget::NullWidget
2238 Объявляет — FName OldShowMenuName = "AnimationEditor.OldViewportToolbar.LODMenu";
2239 Если (!UToolMenus::Get()->IsMenuRegistered(OldShowMenuName))
2241   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldShowMenuName, NAME_None, EMultiBoxType::Menu, false))
2243     Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { UE::AnimationEditor::Private::PopulateLODSubmenu(InMenu); } ) )
2254 Объявляет — FToolMenuContext MenuContext;
2256 Вызывает MenuContext.AppendCommandList(AnimEditorViewportTab->GetCommandList())
2257 Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
2258 Записывает в ContextObject->ViewportTabBody значение AnimEditorViewportTab
2259 Вызывает MenuContext.AddObject(ContextObject)
2261 Возвращает UToolMenus::Get()->GenerateWidget(OldShowMenuName, MenuContext)
```

<a id="sym-1074231"></a>

## UE::AnimationEditor::GenerateLODMenuWidget::__anonc8bc0e4e4202

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2247 · function

```
UE::AnimationEditor::GenerateLODMenuWidget::__anonc8bc0e4e4202(UToolMenu* InMenu)
```

Лямбда AST · строки 2247–2249

```
2246 Захват лямбды — []
2248 Вызывает UE::AnimationEditor::Private::PopulateLODSubmenu(InMenu)
```

<a id="sym-1074232"></a>

## UE::AnimationEditor::CreateSkinWeightProfileMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2264 · function

```
FToolMenuEntry UE::AnimationEditor::CreateSkinWeightProfileMenu()
```

Границы Ctags · строки 2264–2330

```
2266 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitDynamicEntry( "DynamicSkinWeightProfileOptions", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InDynamicSection); if (!AnimEditorViewportTab) { return; } // Label updates based on currently selected skin weight profile const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakTab = AnimEditorViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin()) { return GetSkinWeightProfileMenuLabel(ViewportTab); } return LOCTEXT("SkinWeightProfileMenu_NoProfile", "No Profile"); } ); FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "SkinWeightProfile", Label, LOCTEXT( "SkinWeightProfileMenuTooltip", "Control how skin weight profiles are displayed." ), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu(Submenu); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimViewportMenu.SkinWeightProfiles") ); Entry.Visibility = [WeakTab = AnimEditorViewportTab.ToWeakPtr()]() -> bool { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin()) { if (const USkeletalMesh* SkeletalMesh = ViewportTab->GetPreviewScene()->GetPreviewMesh()) { if (!SkeletalMesh->IsCompiling()) { return SkeletalMesh->GetNumSkinWeightProfiles() > 0; } } } return false; }; // Profiles are a lower priority than other menus. Entry.ToolBarData.ResizeParams.ClippingPriority = 200; } ) );
2329 Возвращает Entry
```

<a id="sym-1074233"></a>

## UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2270 · function

```
void UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 2270–2325

```
2269 Захват лямбды — []
2271 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimEditorViewportTab = Private::GetAnimationEditorViewportTab(InDynamicSection);
2273 Если (!AnimEditorViewportTab)
2275   Завершает вызов без значения
2279 Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakTab = AnimEditorViewportTab.ToWeakPtr()]() { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin()) { return GetSkinWeightProfileMenuLabel(ViewportTab); } return LOCTEXT("SkinWeightProfileMenu_NoProfile", "No Profile"); } );
2291 Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "SkinWeightProfile", Label, LOCTEXT( "SkinWeightProfileMenuTooltip", "Control how skin weight profiles are displayed." ), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu(Submenu); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimViewportMenu.SkinWeightProfiles") );
2308 Записывает в Entry.Visibility значение [WeakTab = AnimEditorViewportTab.ToWeakPtr()]() -> bool { if (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin()) { if (const USkeletalMesh* SkeletalMesh = ViewportTab->GetPreviewScene()->GetPreviewMesh()) { if (!SkeletalMesh->IsCompiling()) { return SkeletalMesh->GetNumSkinWeightProfiles() > 0; } } } return false; }
2324 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 200
```

<a id="sym-1074234"></a>

## UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302::__anonc8bc0e4e4402

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2281 · function

```
UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302::__anonc8bc0e4e4402()
```

Лямбда AST · строки 2281–2288

```
2280 Захват лямбды — [WeakTab = AnimEditorViewportTab.ToWeakPtr()]
2282 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin())
2284   Возвращает GetSkinWeightProfileMenuLabel(ViewportTab)
2287 Возвращает LOCTEXT("SkinWeightProfileMenu_NoProfile", "No Profile")
```

<a id="sym-1074235"></a>

## UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302::__anonc8bc0e4e4502

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2299 · function

```
void UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302::__anonc8bc0e4e4502(UToolMenu* Submenu)
```

Лямбда AST · строки 2299–2301

```
2298 Захват лямбды — []
2300 Вызывает UE::AnimationEditor::Private::PopulateSkinWeightProfileMenu(Submenu)
```

<a id="sym-1074236"></a>

## UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302::__anonc8bc0e4e4602

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2309 · function

```
bool UE::AnimationEditor::CreateSkinWeightProfileMenu::__anonc8bc0e4e4302::__anonc8bc0e4e4602()
```

Лямбда AST · строки 2309–2321

```
2308 Захват лямбды — [WeakTab = AnimEditorViewportTab.ToWeakPtr()]
2310 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = WeakTab.Pin())
2312   Если (const USkeletalMesh* SkeletalMesh = ViewportTab->GetPreviewScene()->GetPreviewMesh())
2314     Если (!SkeletalMesh->IsCompiling())
2316       Возвращает SkeletalMesh->GetNumSkinWeightProfiles() > 0
2320 Возвращает false
```

<a id="sym-1074237"></a>

## UE::AnimationEditor::GetSkinWeightProfileMenuLabel

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2332 · function

```
FText UE::AnimationEditor::GetSkinWeightProfileMenuLabel(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

Границы Ctags · строки 2332–2357

```
2334 Объявляет — FText NoProfileLabel = LOCTEXT("SkinWeightProfileMenu_NoProfile", "No Profile");
2336 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = InAnimEditorViewportTab.Pin())
2338   Объявляет — TArray<FName> ProfileNames = ViewportTab->GetSelectedProfileNames();
2340   Вызывает ProfileNames.RemoveAll([](FName InName) { return InName.IsNone(); })
2342   Если (ProfileNames.IsEmpty())
2344     Возвращает NoProfileLabel
2347   Объявляет — TArray<FText> ProfileTextNames;
2348   Перебор — for (FName Name: ProfileNames)
2350     Вызывает ProfileTextNames.Add(FText::FromName(Name))
2353   Возвращает FText::Join(LOCTEXT("SkinWeightProfileMenu_LabelJoin", " / "), ProfileTextNames)
2356 Возвращает NoProfileLabel
```

<a id="sym-1074238"></a>

## UE::AnimationEditor::GetSkinWeightProfileMenuLabel::__anonc8bc0e4e4702

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2340 · function

```
UE::AnimationEditor::GetSkinWeightProfileMenuLabel::__anonc8bc0e4e4702(FName InName)
```

Лямбда AST · строки 2340–2340

```
2340 Захват лямбды — []
2340 Возвращает InName.IsNone()
```

<a id="sym-1074239"></a>

## UE::AnimationEditor::CreateShowMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.cpp, строка 2360 · function

```
TSharedRef<SWidget> UE::AnimationEditor::CreateShowMenuWidget(const TSharedRef<SEditorViewport> & InViewport,const TArray<TSharedPtr<FExtender>> & InExtenders,bool bInShowViewportStatsToggle)
```

Границы Ctags · строки 2360–2377

```
2364 Объявляет — static const FName MenuName("Persona.AnimViewportToolBar");
2365 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
2367   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
2368   Вызывает FillShowSubmenu(Menu, bInShowViewportStatsToggle)
2370 Объявляет — FToolMenuContext MenuContext;
2372 Вызывает MenuContext.AppendCommandList(InViewport->GetCommandList())
2373 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(InExtenders);
2374 Вызывает MenuContext.AddExtender(MenuExtender)
2376 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-1074240"></a>

## UE::AnimationEditor::ExtendCameraMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 20 · prototype

```
void UE::AnimationEditor::ExtendCameraMenu(FName InCameraOptionsMenuName)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074195)

<a id="sym-1074241"></a>

## UE::AnimationEditor::FillFollowModeSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 22 · prototype

```
void UE::AnimationEditor::FillFollowModeSubmenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074198)

<a id="sym-1074242"></a>

## UE::AnimationEditor::CreateFollowModeMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::CreateFollowModeMenuWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074226)

<a id="sym-1074243"></a>

## UE::AnimationEditor::MakeFollowBoneWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::MakeFollowBoneWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InViewport,const TWeakPtr<SComboButton> & InWeakComboButton)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074163)

<a id="sym-1074244"></a>

## UE::AnimationEditor::CreateShowSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 29 · prototype

```
FToolMenuEntry UE::AnimationEditor::CreateShowSubmenu()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074166)

<a id="sym-1074245"></a>

## UE::AnimationEditor::FillShowSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 30 · prototype

```
void UE::AnimationEditor::FillShowSubmenu(UToolMenu * InMenu,bool bInShowViewportStatsToggle=true)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074168)

<a id="sym-1074246"></a>

## UE::AnimationEditor::CreateShowMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::CreateShowMenuWidget(const TSharedRef<SEditorViewport> & InViewport,const TArray<TSharedPtr<FExtender>> & InExtenders,bool bInShowViewportStatsToggle)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074239)

<a id="sym-1074247"></a>

## UE::AnimationEditor::CreateTurnTableMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 35 · prototype

```
FToolMenuEntry UE::AnimationEditor::CreateTurnTableMenu()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074170)

<a id="sym-1074248"></a>

## UE::AnimationEditor::FillTurnTableSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 36 · prototype

```
void UE::AnimationEditor::FillTurnTableSubmenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074172)

<a id="sym-1074249"></a>

## UE::AnimationEditor::GenerateTurnTableMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::GenerateTurnTableMenu(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074228)

<a id="sym-1074250"></a>

## UE::AnimationEditor::AddSceneElementsSection

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 39 · prototype

```
void UE::AnimationEditor::AddSceneElementsSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074175)

<a id="sym-1074251"></a>

## UE::AnimationEditor::CreateLODSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 41 · prototype

```
FToolMenuEntry UE::AnimationEditor::CreateLODSubmenu()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074185)

<a id="sym-1074252"></a>

## UE::AnimationEditor::GetLODMenuLabel

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 42 · prototype

```
FText UE::AnimationEditor::GetLODMenuLabel(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074189)

<a id="sym-1074253"></a>

## UE::AnimationEditor::GenerateLODMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::GenerateLODMenuWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074230)

<a id="sym-1074254"></a>

## UE::AnimationEditor::CreateSkinWeightProfileMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 46 · prototype

```
FToolMenuEntry UE::AnimationEditor::CreateSkinWeightProfileMenu()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074232)

<a id="sym-1074255"></a>

## UE::AnimationEditor::GetSkinWeightProfileMenuLabel

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 47 · prototype

```
FText UE::AnimationEditor::GetSkinWeightProfileMenuLabel(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074237)

<a id="sym-1074256"></a>

## UE::AnimationEditor::MakeFloorOffsetWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::MakeFloorOffsetWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTabWeak)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074190)

<a id="sym-1074257"></a>

## UE::AnimationEditor::ExtendViewModesSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 51 · prototype

```
void UE::AnimationEditor::ExtendViewModesSubmenu(FName InViewModesSubmenuName)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074205)

<a id="sym-1074258"></a>

## UE::AnimationEditor::GetViewModesLegacyExtenders

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 52 · prototype

```
TSharedRef<FExtender> UE::AnimationEditor::GetViewModesLegacyExtenders(const TWeakPtr<SAnimationEditorViewportTabBody> & InViewport)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074209)

<a id="sym-1074259"></a>

## UE::AnimationEditor::AddPhysicsMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 54 · prototype

```
void UE::AnimationEditor::AddPhysicsMenu(FName InPhysicsSubmenuName,FToolMenuInsert InInsertPosition)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074212)

<a id="sym-1074260"></a>

## UE::AnimationEditor::FillPhysicsSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 55 · prototype

```
void UE::AnimationEditor::FillPhysicsSubmenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074215)

<a id="sym-1074261"></a>

## UE::AnimationEditor::GeneratePhysicsMenuWidget

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::GeneratePhysicsMenuWidget(const TWeakPtr<SAnimationEditorViewportTabBody> & InAnimEditorViewportTab,const TSharedPtr<FExtender> & MenuExtender)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074216)

<a id="sym-1074262"></a>

## UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 58 · prototype

```
void UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu(FName InSubmenuName)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074217)

<a id="sym-1074263"></a>

## UE::AnimationEditor::CreatePlaybackSubmenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 60 · prototype

```
FToolMenuEntry UE::AnimationEditor::CreatePlaybackSubmenu()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074220)

<a id="sym-1074264"></a>

## UE::AnimationEditor::GeneratePlaybackMenu

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 61 · prototype

```
TSharedRef<SWidget> UE::AnimationEditor::GeneratePlaybackMenu(const TWeakPtr<FAnimationEditorPreviewScene> & InAnimationEditorPreviewScene,const TArray<TSharedPtr<FExtender>> & InExtenders)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074224)

<a id="sym-1074265"></a>

## UE::AnimationEditor::GetPlaybackMenuLabel

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorMenus.h, строка 62 · prototype

```
FText UE::AnimationEditor::GetPlaybackMenuLabel(const TWeakPtr<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-1075.md#sym-1074219)

<a id="sym-1074266"></a>

## UE::AnimationEditor::SCustomAnimationSpeedSetting::Construct

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 11 · function

```
void UE::AnimationEditor::SCustomAnimationSpeedSetting::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 11–38

```
13 Записывает в CustomSpeed значение InArgs._CustomSpeed
14 Записывает в OnCustomSpeedChanged значение InArgs._OnCustomSpeedChanged
17 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ToolTipText(LOCTEXT("AnimationCustomSpeed", "Set Custom Speed.")) .MinValue(0.f) .MaxSliderValue(10.f) .SupportDynamicSliderMaxValue(true) .Value(CustomSpeed) .OnValueChanged(OnCustomSpeedChanged) ] ] ]
```

<a id="sym-1074267"></a>

## UE::AnimationEditor::SBoneDrawSizeSetting::Construct

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 40 · function

```
void UE::AnimationEditor::SBoneDrawSizeSetting::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 40–72

```
42 Записывает в AnimViewportPtr значение InArgs._AnimEditorViewport
44 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimViewport = AnimViewportPtr.Pin();
45 Если (!AnimViewport)
47   Завершает вызов без значения
51 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ToolTipText(LOCTEXT("BoneDrawSize_ToolTip", "Change bone size in viewport.")) .MinValue(0.f) .MaxSliderValue(10.f) .SupportDynamicSliderMaxValue(true) .Value(AnimViewport.ToSharedRef(), &SAnimationEditorViewportTabBody::GetBoneDrawSize) .OnValueChanged(SSpinBox<float>::FOnValueChanged::CreateSP(AnimViewport.ToSharedRef(), &SAnimationEditorViewportTabBody::SetBoneDrawSize)) ] ] ]
```

<a id="sym-1074268"></a>

## UE::AnimationEditor::SClothWindSettings::Construct

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 74 · function

```
void UE::AnimationEditor::SClothWindSettings::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 74–107

```
76 Записывает в AnimViewportPtr значение InArgs._AnimEditorViewport
78 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimViewport = AnimViewportPtr.Pin();
79 Если (!AnimViewport)
81   Завершает вызов без значения
85 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ToolTipText(LOCTEXT("WindStrength_ToolTip", "Change wind strength")) .MinValue(0.f) .AllowSpin(true) .MinSliderValue(0.f) .MaxSliderValue(10.f) .Value(AnimViewport.ToSharedRef(), &SAnimationEditorViewportTabBody::GetWindStrengthSliderValue) .OnValueChanged(SSpinBox<float>::FOnValueChanged::CreateSP(AnimViewport.ToSharedRef(), &SAnimationEditorViewportTabBody::SetWindStrength)) ] ] ]
```

<a id="sym-1074269"></a>

## UE::AnimationEditor::SClothWindSettings::IsWindEnabled

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 109 · function

```
bool UE::AnimationEditor::SClothWindSettings::IsWindEnabled() const
```

Границы Ctags · строки 109–117

```
111 Если (TSharedPtr<SAnimationEditorViewportTabBody> AnimViewport = AnimViewportPtr.Pin())
113   Возвращает AnimViewport->IsApplyingClothWind()
116 Возвращает false
```

<a id="sym-1074270"></a>

## UE::AnimationEditor::SGravitySettings::Construct

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 119 · function

```
void UE::AnimationEditor::SGravitySettings::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 119–150

```
121 Записывает в AnimViewportPtr значение InArgs._AnimEditorViewport
123 Объявляет — TSharedPtr<SAnimationEditorViewportTabBody> AnimViewport = AnimViewportPtr.Pin();
124 Если (!AnimViewport)
126   Завершает вызов без значения
130 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ToolTipText(LOCTEXT("GravityScale_ToolTip", "Change gravity scale")) .MinValue(0.f) .MaxValue(4.f) .Value(AnimViewport.ToSharedRef(), &SAnimationEditorViewportTabBody::GetGravityScaleSliderValue) .OnValueChanged(SSpinBox<float>::FOnValueChanged::CreateSP(AnimViewport.ToSharedRef(), &SAnimationEditorViewportTabBody::SetGravityScale)) ] ] ]
```

<a id="sym-1074271"></a>

## UE::AnimationEditor::SGravitySettings::OnDecreaseGravityScale

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 152 · function

```
FReply UE::AnimationEditor::SGravitySettings::OnDecreaseGravityScale() const
```

Границы Ctags · строки 152–161

```
154 Если (TSharedPtr<SAnimationEditorViewportTabBody> AnimViewport = AnimViewportPtr.Pin())
156   Объявляет — constexpr float DeltaValue = 0.025f;
157   Вызывает AnimViewport->SetGravityScale(AnimViewport->GetGravityScaleSliderValue() - DeltaValue)
160 Возвращает FReply::Handled()
```

<a id="sym-1074272"></a>

## UE::AnimationEditor::SGravitySettings::OnIncreaseGravityScale

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.cpp, строка 163 · function

```
FReply UE::AnimationEditor::SGravitySettings::OnIncreaseGravityScale() const
```

Границы Ctags · строки 163–172

```
165 Если (TSharedPtr<SAnimationEditorViewportTabBody> AnimViewport = AnimViewportPtr.Pin())
167   Объявляет — constexpr float DeltaValue = 0.025f;
168   Вызывает AnimViewport->SetGravityScale(AnimViewport->GetGravityScaleSliderValue() + DeltaValue)
171 Возвращает FReply::Handled()
```

<a id="sym-1074273"></a>

## UE::AnimationEditor::SCustomAnimationSpeedSetting::DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 16 · prototype

```
UE::AnimationEditor::SCustomAnimationSpeedSetting::DECLARE_DELEGATE_OneParam(FOnCustomSpeedChanged,float)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomSpeedChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074274"></a>

## UE::AnimationEditor::SCustomAnimationSpeedSetting::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 18 · function

```
UE::AnimationEditor::SCustomAnimationSpeedSetting::SLATE_BEGIN_ARGS(SCustomAnimationSpeedSetting)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1074275"></a>

## UE::AnimationEditor::SCustomAnimationSpeedSetting::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 21 · prototype

```
UE::AnimationEditor::SCustomAnimationSpeedSetting::SLATE_ATTRIBUTE(float,CustomSpeed)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1074276"></a>

## UE::AnimationEditor::SBoneDrawSizeSetting::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 37 · function

```
UE::AnimationEditor::SBoneDrawSizeSetting::SLATE_BEGIN_ARGS(SBoneDrawSizeSetting)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1074277"></a>

## UE::AnimationEditor::SBoneDrawSizeSetting::SLATE_ARGUMENT

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 40 · prototype

```
UE::AnimationEditor::SBoneDrawSizeSetting::SLATE_ARGUMENT(TWeakPtr<SAnimationEditorViewportTabBody>,AnimEditorViewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1074278"></a>

## UE::AnimationEditor::SClothWindSettings::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 54 · function

```
UE::AnimationEditor::SClothWindSettings::SLATE_BEGIN_ARGS(SClothWindSettings)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1074279"></a>

## UE::AnimationEditor::SClothWindSettings::SLATE_ARGUMENT

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 58 · prototype

```
UE::AnimationEditor::SClothWindSettings::SLATE_ARGUMENT(TWeakPtr<SAnimationEditorViewportTabBody>,AnimEditorViewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1074280"></a>

## UE::AnimationEditor::SClothWindSettings::IsWindEnabled

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 66 · prototype

```
bool UE::AnimationEditor::SClothWindSettings::IsWindEnabled() const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074269)

Комментарий исходника

```
Callback function which determines whether this widget is enabled
```

<a id="sym-1074281"></a>

## UE::AnimationEditor::SGravitySettings::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 77 · function

```
UE::AnimationEditor::SGravitySettings::SLATE_BEGIN_ARGS(SGravitySettings)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1074282"></a>

## UE::AnimationEditor::SGravitySettings::SLATE_ARGUMENT

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 81 · prototype

```
UE::AnimationEditor::SGravitySettings::SLATE_ARGUMENT(TWeakPtr<SAnimationEditorViewportTabBody>,AnimEditorViewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1074283"></a>

## UE::AnimationEditor::SGravitySettings::OnDecreaseGravityScale

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 87 · prototype

```
FReply UE::AnimationEditor::SGravitySettings::OnDecreaseGravityScale() const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074271)

<a id="sym-1074284"></a>

## UE::AnimationEditor::SGravitySettings::OnIncreaseGravityScale

Source/Editor/Persona/Private/ViewportToolbar/AnimationEditorWidgets.h, строка 89 · prototype

```
FReply UE::AnimationEditor::SGravitySettings::OnIncreaseGravityScale() const
```

[Разбор связанной реализации](symbols-1075.md#sym-1074272)

<a id="sym-1074285"></a>

## UAnimAssetFindReplaceProcessor::Initialize

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 46 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor::Initialize(TSharedRef<SAnimAssetFindReplace> InWidget)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067508)

Комментарий исходника

```
Initially setup the processor, binding it to the specified widget
```

<a id="sym-1074286"></a>

## UAnimAssetFindReplaceProcessor::SupportsMode

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 50 · prototype

```
bool UAnimAssetFindReplaceProcessor::SupportsMode(EAnimAssetFindReplaceMode InMode) const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074287"></a>

## UAnimAssetFindReplaceProcessor::GetFindResultStringFromAssetData

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 53 · prototype

```
FString UAnimAssetFindReplaceProcessor::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074288"></a>

## UAnimAssetFindReplaceProcessor::GetSupportedAssetTypes

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 56 · prototype

```
TConstArrayView<UClass * > UAnimAssetFindReplaceProcessor::GetSupportedAssetTypes() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074289"></a>

## UAnimAssetFindReplaceProcessor::ShouldFilterOutAsset

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 65 · prototype

```
bool UAnimAssetFindReplaceProcessor::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074290"></a>

## UAnimAssetFindReplaceProcessor::ReplaceInAsset

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 68 · prototype

```
void UAnimAssetFindReplaceProcessor::ReplaceInAsset(const FAssetData & InAssetData) const
```

Явное объявление · строки 68–68

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074291"></a>

## UAnimAssetFindReplaceProcessor::RemoveInAsset

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 71 · prototype

```
void UAnimAssetFindReplaceProcessor::RemoveInAsset(const FAssetData & InAssetData) const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074292"></a>

## UAnimAssetFindReplaceProcessor::ExtendToolbar

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 74 · function

```
void UAnimAssetFindReplaceProcessor::ExtendToolbar(FToolMenuSection & InSection)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1074293"></a>

## UAnimAssetFindReplaceProcessor::MakeFindReplaceWidget

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 77 · prototype

```
TSharedRef<SWidget> UAnimAssetFindReplaceProcessor::MakeFindReplaceWidget()
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074294"></a>

## UAnimAssetFindReplaceProcessor::FocusInitialWidget

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 80 · function

```
void UAnimAssetFindReplaceProcessor::FocusInitialWidget()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1074295"></a>

## UAnimAssetFindReplaceProcessor::CanCurrentlyReplace

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 83 · prototype

```
bool UAnimAssetFindReplaceProcessor::CanCurrentlyReplace() const
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074296"></a>

## UAnimAssetFindReplaceProcessor::CanCurrentlyRemove

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 86 · prototype

```
bool UAnimAssetFindReplaceProcessor::CanCurrentlyRemove() const
```

Явное объявление · строки 86–86

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074297"></a>

## UAnimAssetFindReplaceProcessor::RefreshCachedData

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 89 · function

```
void UAnimAssetFindReplaceProcessor::RefreshCachedData()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1074298"></a>

## UAnimAssetFindReplaceProcessor::RequestRefreshUI

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 93 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor::RequestRefreshUI()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067509)

Комментарий исходника

```
Requests the entire find UI to be refreshed
```

<a id="sym-1074299"></a>

## UAnimAssetFindReplaceProcessor::RequestRefreshCachedData

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 96 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor::RequestRefreshCachedData()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067510)

Комментарий исходника

```
Requests cached data and search results
```

<a id="sym-1074300"></a>

## UAnimAssetFindReplaceProcessor::RequestRefreshSearchResults

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 99 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor::RequestRefreshSearchResults()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067511)

Комментарий исходника

```
Requests search results to be refreshed
```

<a id="sym-1074301"></a>

## UAnimAssetFindReplaceProcessor_StringBase::UAnimAssetFindReplaceProcessor_StringBase

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 113 · function

```
UAnimAssetFindReplaceProcessor_StringBase::UAnimAssetFindReplaceProcessor_StringBase()
```

AST · строки 113–115

```
114 Инициализирует — : AutoCompleteItems(MakeShared<TArray<TSharedPtr<FString>>>())
115 Пустое тело функции.
```

<a id="sym-1074302"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetFindString

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 118 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::SetFindString(const FString & InString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067512)

Комментарий исходника

```
Set the current find string
```

<a id="sym-1074303"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetFindString

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 121 · function

```
FStringView UAnimAssetFindReplaceProcessor_StringBase::GetFindString() const
```

AST · строки 121–121

```
121 Возвращает FindString
```

<a id="sym-1074304"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetFindStringRef

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 124 · function

```
const FString & UAnimAssetFindReplaceProcessor_StringBase::GetFindStringRef() const
```

Границы Ctags · строки 124–124

```
124 Возвращает FindString
```

<a id="sym-1074305"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetReplaceString

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 127 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::SetReplaceString(const FString & InString)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067513)

Комментарий исходника

```
Set the current replace string
```

<a id="sym-1074306"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetReplaceString

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 130 · function

```
FStringView UAnimAssetFindReplaceProcessor_StringBase::GetReplaceString() const
```

AST · строки 130–130

```
130 Возвращает ReplaceString
```

<a id="sym-1074307"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetReplaceStringRef

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 133 · function

```
const FString & UAnimAssetFindReplaceProcessor_StringBase::GetReplaceStringRef() const
```

Границы Ctags · строки 133–133

```
133 Возвращает ReplaceString
```

<a id="sym-1074308"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetSkeletonFilter

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 136 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::SetSkeletonFilter(const FAssetData & InSkeletonFilter)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067514)

Комментарий исходника

```
Set the current skeleton filter
```

<a id="sym-1074309"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetSkeletonFilter

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 139 · function

```
const FAssetData & UAnimAssetFindReplaceProcessor_StringBase::GetSkeletonFilter() const
```

Границы Ctags · строки 139–139

```
139 Возвращает SkeletonFilter
```

<a id="sym-1074310"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetFindWholeWord

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 142 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::SetFindWholeWord(bool bInFindWholeWord)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067515)

Комментарий исходника

```
Sets whether to match whole words when searching strings
```

<a id="sym-1074311"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetFindWholeWord

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 145 · function

```
bool UAnimAssetFindReplaceProcessor_StringBase::GetFindWholeWord() const
```

AST · строки 145–145

```
145 Возвращает bFindWholeWord
```

<a id="sym-1074312"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SetSearchCase

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 148 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::SetSearchCase(ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067516)

Комментарий исходника

```
Sets case comparison to use when searching
```

<a id="sym-1074313"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetSearchCase

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 151 · function

```
ESearchCase::Type UAnimAssetFindReplaceProcessor_StringBase::GetSearchCase() const
```

AST · строки 151–151

```
151 Возвращает SearchCase
```

<a id="sym-1074314"></a>

## UAnimAssetFindReplaceProcessor_StringBase::GetAutoCompleteNames

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 154 · function

```
void UAnimAssetFindReplaceProcessor_StringBase::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1074315"></a>

## UAnimAssetFindReplaceProcessor_StringBase::SupportsMode

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 158 · function

```
bool UAnimAssetFindReplaceProcessor_StringBase::SupportsMode(EAnimAssetFindReplaceMode InMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–158

```
158 Возвращает true
```

<a id="sym-1074316"></a>

## UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 159 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::ExtendToolbar(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067517)

<a id="sym-1074317"></a>

## UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 160 · prototype

```
UE_API TSharedRef<SWidget> UAnimAssetFindReplaceProcessor_StringBase::MakeFindReplaceWidget()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067525)

<a id="sym-1074318"></a>

## UAnimAssetFindReplaceProcessor_StringBase::FocusInitialWidget

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 161 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::FocusInitialWidget()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067530)

<a id="sym-1074319"></a>

## UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyReplace

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 162 · prototype

```
UE_API bool UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyReplace() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067531)

<a id="sym-1074320"></a>

## UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyRemove

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 163 · prototype

```
UE_API bool UAnimAssetFindReplaceProcessor_StringBase::CanCurrentlyRemove() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067532)

<a id="sym-1074321"></a>

## UAnimAssetFindReplaceProcessor_StringBase::RefreshCachedData

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 164 · prototype

```
UE_API void UAnimAssetFindReplaceProcessor_StringBase::RefreshCachedData()
```

[Разбор связанной реализации](symbols-1068.md#sym-1067533)

<a id="sym-1074322"></a>

## UAnimAssetFindReplaceProcessor_StringBase::NameMatches

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 168 · prototype

```
UE_API bool UAnimAssetFindReplaceProcessor_StringBase::NameMatches(FStringView InNameStringView) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067535)

Комментарий исходника

```
Check if the supplied string matches the find parameters
```

<a id="sym-1074323"></a>

## IAnimAssetFindReplace::SetCurrentProcessor

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 211 · prototype

```
void IAnimAssetFindReplace::SetCurrentProcessor(TSubclassOf<UAnimAssetFindReplaceProcessor> InProcessorClass)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074324"></a>

## IAnimAssetFindReplace::GetCurrentProcessor

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 214 · prototype

```
UAnimAssetFindReplaceProcessor * IAnimAssetFindReplace::GetCurrentProcessor() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074325"></a>

## IAnimAssetFindReplace::GetProcessor

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 217 · prototype

```
UAnimAssetFindReplaceProcessor * IAnimAssetFindReplace::GetProcessor(TSubclassOf<UAnimAssetFindReplaceProcessor> InProcessorClass) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074326"></a>

## IAnimAssetFindReplace::GetProcessor

Source/Editor/Persona/Public/AnimAssetFindReplace.h, строка 221 · function

```
ProcessorType * IAnimAssetFindReplace::GetProcessor() const
```

AST · строки 221–224

```
223 Возвращает Cast<ProcessorType>(GetProcessor(ProcessorType::StaticClass()))
```

<a id="sym-1074327"></a>

## UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 16 · prototype

```
FString UAnimAssetFindReplaceCurves::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067538)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor interface
```

<a id="sym-1074328"></a>

## UAnimAssetFindReplaceCurves::GetSupportedAssetTypes

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 17 · prototype

```
TConstArrayView<UClass * > UAnimAssetFindReplaceCurves::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067541)

<a id="sym-1074329"></a>

## UAnimAssetFindReplaceCurves::ShouldFilterOutAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 18 · prototype

```
bool UAnimAssetFindReplaceCurves::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067542)

<a id="sym-1074330"></a>

## UAnimAssetFindReplaceCurves::ReplaceInAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 19 · prototype

```
void UAnimAssetFindReplaceCurves::ReplaceInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067546)

<a id="sym-1074331"></a>

## UAnimAssetFindReplaceCurves::RemoveInAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 20 · prototype

```
void UAnimAssetFindReplaceCurves::RemoveInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067549)

<a id="sym-1074332"></a>

## UAnimAssetFindReplaceCurves::ExtendToolbar

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 21 · prototype

```
void UAnimAssetFindReplaceCurves::ExtendToolbar(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067552)

<a id="sym-1074333"></a>

## UAnimAssetFindReplaceCurves::GetAutoCompleteNames

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 24 · prototype

```
void UAnimAssetFindReplaceCurves::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067558)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor_StringBase interface
```

<a id="sym-1074334"></a>

## UAnimAssetFindReplaceCurves::SetSearchMorphTargets

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 28 · prototype

```
void UAnimAssetFindReplaceCurves::SetSearchMorphTargets(bool bInSearchMorphTargets)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067561)

Комментарий исходника

```
Set whether to search morph targets when searching for curves
```

<a id="sym-1074335"></a>

## UAnimAssetFindReplaceCurves::GetSearchMorphTargets

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 31 · function

```
bool UAnimAssetFindReplaceCurves::GetSearchMorphTargets() const
```

AST · строки 31–31

```
31 Возвращает bSearchMorphTargets
```

<a id="sym-1074336"></a>

## UAnimAssetFindReplaceCurves::SetSearchMaterials

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 34 · prototype

```
void UAnimAssetFindReplaceCurves::SetSearchMaterials(bool bInSearchMaterials)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067562)

Комментарий исходника

```
Set whether to search material parameters when searching for curves
```

<a id="sym-1074337"></a>

## UAnimAssetFindReplaceCurves::GetSearchMaterials

Source/Editor/Persona/Public/AnimAssetFindReplaceCurves.h, строка 37 · function

```
bool UAnimAssetFindReplaceCurves::GetSearchMaterials() const
```

AST · строки 37–37

```
37 Возвращает bSearchMaterials
```

<a id="sym-1074338"></a>

## UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData

Source/Editor/Persona/Public/AnimAssetFindReplaceNotifies.h, строка 16 · prototype

```
FString UAnimAssetFindReplaceNotifies::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067563)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor interface
```

<a id="sym-1074339"></a>

## UAnimAssetFindReplaceNotifies::GetSupportedAssetTypes

Source/Editor/Persona/Public/AnimAssetFindReplaceNotifies.h, строка 17 · prototype

```
TConstArrayView<UClass * > UAnimAssetFindReplaceNotifies::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067566)

<a id="sym-1074340"></a>

## UAnimAssetFindReplaceNotifies::ShouldFilterOutAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceNotifies.h, строка 18 · prototype

```
bool UAnimAssetFindReplaceNotifies::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067567)

<a id="sym-1074341"></a>

## UAnimAssetFindReplaceNotifies::ReplaceInAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceNotifies.h, строка 19 · prototype

```
void UAnimAssetFindReplaceNotifies::ReplaceInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067569)

<a id="sym-1074342"></a>

## UAnimAssetFindReplaceNotifies::RemoveInAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceNotifies.h, строка 20 · prototype

```
void UAnimAssetFindReplaceNotifies::RemoveInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067570)

<a id="sym-1074343"></a>

## UAnimAssetFindReplaceNotifies::GetAutoCompleteNames

Source/Editor/Persona/Public/AnimAssetFindReplaceNotifies.h, строка 23 · prototype

```
void UAnimAssetFindReplaceNotifies::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067571)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor_StringBase interface
```

<a id="sym-1074344"></a>

## UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData

Source/Editor/Persona/Public/AnimAssetFindReplaceSyncMarkers.h, строка 16 · prototype

```
FString UAnimAssetFindReplaceSyncMarkers::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067573)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor interface
```

<a id="sym-1074345"></a>

## UAnimAssetFindReplaceSyncMarkers::GetSupportedAssetTypes

Source/Editor/Persona/Public/AnimAssetFindReplaceSyncMarkers.h, строка 17 · prototype

```
TConstArrayView<UClass * > UAnimAssetFindReplaceSyncMarkers::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067576)

<a id="sym-1074346"></a>

## UAnimAssetFindReplaceSyncMarkers::ShouldFilterOutAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceSyncMarkers.h, строка 18 · prototype

```
bool UAnimAssetFindReplaceSyncMarkers::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067577)

<a id="sym-1074347"></a>

## UAnimAssetFindReplaceSyncMarkers::ReplaceInAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceSyncMarkers.h, строка 19 · prototype

```
void UAnimAssetFindReplaceSyncMarkers::ReplaceInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067579)

<a id="sym-1074348"></a>

## UAnimAssetFindReplaceSyncMarkers::RemoveInAsset

Source/Editor/Persona/Public/AnimAssetFindReplaceSyncMarkers.h, строка 20 · prototype

```
void UAnimAssetFindReplaceSyncMarkers::RemoveInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067580)

<a id="sym-1074349"></a>

## UAnimAssetFindReplaceSyncMarkers::GetAutoCompleteNames

Source/Editor/Persona/Public/AnimAssetFindReplaceSyncMarkers.h, строка 23 · prototype

```
void UAnimAssetFindReplaceSyncMarkers::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067581)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor_StringBase interface
```

<a id="sym-1074350"></a>

## FAnimNotifyNodeFactory::RegisterFactory

Source/Editor/Persona/Public/AnimNotifyNodeFactory.h, строка 23 · prototype

```
UE_API FDelegateHandle FAnimNotifyNodeFactory::RegisterFactory(FAnimNotifyNodeFactoryFunction InFactory)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067747)

Комментарий исходника

```
Allow others to register custom node types for custom notifies.
```

<a id="sym-1074351"></a>

## FAnimNotifyNodeFactory::UnregisterFactory

Source/Editor/Persona/Public/AnimNotifyNodeFactory.h, строка 26 · prototype

```
UE_API void FAnimNotifyNodeFactory::UnregisterFactory(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067748)

Комментарий исходника

```
Unregister the Factory
```

<a id="sym-1074352"></a>

## FAnimNotifyNodeFactory::GetRegisteredFactories

Source/Editor/Persona/Public/AnimNotifyNodeFactory.h, строка 29 · function

```
UE_API const TArray<FAnimNotifyNodeFactoryFunction> & FAnimNotifyNodeFactory::GetRegisteredFactories()
```

Границы Ctags · строки 29–29

```
29 Возвращает RegisteredFactories
```

<a id="sym-1074353"></a>

## AAnimationEditorPreviewActor::K2_DestroyActor

Source/Editor/Persona/Public/AnimationEditorPreviewActor.h, строка 17 · prototype

```
UE_API void AAnimationEditorPreviewActor::K2_DestroyActor()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068819)

Комментарий исходника

```
AActor interface
```

<a id="sym-1074354"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBoneSizeSet,float)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneSizeSet,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074355"></a>

## FAnimationViewportClient::ShowBoneNames

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 38 · prototype

```
UE_API void FAnimationViewportClient::ShowBoneNames(FCanvas * Canvas,FSceneView * View,UDebugSkelMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069080)

Комментарий исходника

```
Function to display bone names
```

<a id="sym-1074356"></a>

## FAnimationViewportClient::ShowAttributeNames

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 41 · prototype

```
UE_API void FAnimationViewportClient::ShowAttributeNames(FCanvas * Canvas,FSceneView * View,UDebugSkelMeshComponent * MeshComponent) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069081)

Комментарий исходника

```
Function to display transform attribute names
```

<a id="sym-1074357"></a>

## FAnimationViewportClient::DrawNodeDebugLines

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 44 · prototype

```
UE_API void FAnimationViewportClient::DrawNodeDebugLines(TArray<FText> & Lines,FCanvas * Canvas,FSceneView * View)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069086)

Комментарий исходника

```
Function to display debug lines generated from skeletal controls in animBP mode
```

<a id="sym-1074358"></a>

## FAnimationViewportClient::FAnimationViewportClient

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 47 · prototype

```
UE_API FAnimationViewportClient::FAnimationViewportClient(const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class SAnimationEditorViewport> & InAnimationEditorViewport,const TSharedRef<class FAssetEditorToolkit> & InAssetEditorToolkit,int32 InViewportIndex,bool bInShowStats)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069042)

<a id="sym-1074359"></a>

## FAnimationViewportClient::~FAnimationViewportClient

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 48 · prototype

```
UE_API FAnimationViewportClient::~FAnimationViewportClient()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069043)

<a id="sym-1074360"></a>

## FAnimationViewportClient::Initialize

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 50 · prototype

```
UE_API void FAnimationViewportClient::Initialize()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069044)

<a id="sym-1074361"></a>

## FAnimationViewportClient::Tick

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 53 · prototype

```
UE_API void FAnimationViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069076)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1074362"></a>

## FAnimationViewportClient::Draw

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 54 · prototype

```
UE_API void FAnimationViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069073)

<a id="sym-1074363"></a>

## FAnimationViewportClient::DrawCanvas

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 55 · prototype

```
UE_API void FAnimationViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069074)

<a id="sym-1074364"></a>

## FAnimationViewportClient::InputKey

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 56 · prototype

```
UE_API bool FAnimationViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069096)

<a id="sym-1074365"></a>

## FAnimationViewportClient::InputAxis

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 57 · prototype

```
UE_API bool FAnimationViewportClient::InputAxis(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069097)

<a id="sym-1074366"></a>

## FAnimationViewportClient::ReceivedFocus

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 58 · prototype

```
UE_API void FAnimationViewportClient::ReceivedFocus(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069098)

<a id="sym-1074367"></a>

## FAnimationViewportClient::LostFocus

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 59 · prototype

```
UE_API void FAnimationViewportClient::LostFocus(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069099)

<a id="sym-1074368"></a>

## FAnimationViewportClient::SetCameraSpeedSettings

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 60 · prototype

```
UE_API void FAnimationViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069103)

<a id="sym-1074369"></a>

## FAnimationViewportClient::UpdateBonesToDraw

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 63 · prototype

```
UE_API void FAnimationViewportClient::UpdateBonesToDraw()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069119)

Комментарий исходника

```
Sets what bones are drawn by DrawMeshBones and ShowBoneNames
```

<a id="sym-1074370"></a>

## FAnimationViewportClient::TrackingStarted

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 67 · prototype

```
UE_API void FAnimationViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDragging,bool bNudge)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069087)

Комментарий исходника

```
virtual void ProcessClick(class FSceneView& View, class HHitProxy* HitProxy, FKey Key, EInputEvent Event, uint32 HitX, uint32 HitY) override;
virtual bool InputWidgetDelta( FViewport* Viewport, EAxisList::Type CurrentAxis, FVector& Drag, FRotator& Rot, FVector& Scale ) override;
```

<a id="sym-1074371"></a>

## FAnimationViewportClient::TrackingStopped

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 68 · prototype

```
UE_API void FAnimationViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069088)

<a id="sym-1074372"></a>

## FAnimationViewportClient::GetWidgetLocation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 72 · prototype

```
UE_API FVector FAnimationViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069089)

Комментарий исходника

```
virtual UE::Widget::EWidgetMode GetWidgetMode() const override;
virtual void SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode) override;
virtual bool CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const override;
```

<a id="sym-1074373"></a>

## FAnimationViewportClient::GetWidgetCoordSystem

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 73 · prototype

```
UE_API FMatrix FAnimationViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069090)

<a id="sym-1074374"></a>

## FAnimationViewportClient::GetWidgetCoordSystemSpace

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 74 · prototype

```
UE_API ECoordSystem FAnimationViewportClient::GetWidgetCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069091)

<a id="sym-1074375"></a>

## FAnimationViewportClient::SetWidgetCoordSystemSpace

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 75 · prototype

```
UE_API void FAnimationViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069092)

<a id="sym-1074376"></a>

## FAnimationViewportClient::SetViewMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 76 · prototype

```
UE_API void FAnimationViewportClient::SetViewMode(EViewModeIndex InViewModeIndex)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069093)

<a id="sym-1074377"></a>

## FAnimationViewportClient::SetViewportType

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 77 · prototype

```
UE_API void FAnimationViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069094)

<a id="sym-1074378"></a>

## FAnimationViewportClient::RotateViewportType

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 78 · prototype

```
UE_API void FAnimationViewportClient::RotateViewportType()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069095)

<a id="sym-1074379"></a>

## FAnimationViewportClient::CanCycleWidgetMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 79 · prototype

```
UE_API bool FAnimationViewportClient::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069163)

<a id="sym-1074380"></a>

## FAnimationViewportClient::SetupViewForRendering

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 80 · prototype

```
UE_API void FAnimationViewportClient::SetupViewForRendering(FSceneViewFamily & ViewFamily,FSceneView & View)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069166)

<a id="sym-1074381"></a>

## FAnimationViewportClient::HandleToggleShowFlag

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 81 · prototype

```
UE_API void FAnimationViewportClient::HandleToggleShowFlag(FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069167)

<a id="sym-1074382"></a>

## FAnimationViewportClient::CalcViewRotationMatrix

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 82 · prototype

```
UE_API FMatrix FAnimationViewportClient::CalcViewRotationMatrix(const FRotator & InViewRotation) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069170)

<a id="sym-1074383"></a>

## FAnimationViewportClient::DrawUVsForMesh

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 86 · prototype

```
UE_API void FAnimationViewportClient::DrawUVsForMesh(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos,UDebugSkelMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069075)

Комментарий исходника

```
Draw call to render UV overlay
```

<a id="sym-1074384"></a>

## FAnimationViewportClient::SetCameraFollowMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 89 · prototype

```
UE_API void FAnimationViewportClient::SetCameraFollowMode(EAnimationViewportCameraFollowMode Mode,FName InBoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069054)

Комментарий исходника

```
Set the camera follow mode
```

<a id="sym-1074385"></a>

## FAnimationViewportClient::OnFocusViewportToSelection

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 92 · prototype

```
UE_API void FAnimationViewportClient::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069055)

Комментарий исходника

```
Called when viewport focuses on a selection
```

<a id="sym-1074386"></a>

## FAnimationViewportClient::GetCameraFollowMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 95 · prototype

```
UE_API EAnimationViewportCameraFollowMode FAnimationViewportClient::GetCameraFollowMode() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069056)

Комментарий исходника

```
Get the camera follow mode
```

<a id="sym-1074387"></a>

## FAnimationViewportClient::GetCameraFollowBoneName

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 98 · prototype

```
UE_API FName FAnimationViewportClient::GetCameraFollowBoneName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069057)

Комментарий исходника

```
Get the bone name to use when CameraFollowMode is EAnimationViewportCameraFollowMode::Bone
```

<a id="sym-1074388"></a>

## FAnimationViewportClient::GetBoneAsCameraAxis

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 108 · prototype

```
EAxis::Type FAnimationViewportClient::GetBoneAsCameraAxis(EDirection Direction) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069058)

Комментарий исходника

```
Gets the axis for a direction when using the Bone As Camera follow mode
```

<a id="sym-1074389"></a>

## FAnimationViewportClient::GetBoneAsCameraPositionOffset

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 111 · prototype

```
UE::Math::TVector<double> FAnimationViewportClient::GetBoneAsCameraPositionOffset() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069059)

Комментарий исходника

```
Gets the position offset from the bone origin in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1074390"></a>

## FAnimationViewportClient::GetBoneAsCameraRotationOffset

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 114 · prototype

```
FRotator FAnimationViewportClient::GetBoneAsCameraRotationOffset() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069060)

Комментарий исходника

```
Gets the rotation offset from the bone in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1074391"></a>

## FAnimationViewportClient::SetBoneAsCameraAxis

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 117 · prototype

```
void FAnimationViewportClient::SetBoneAsCameraAxis(EDirection Direction,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069061)

Комментарий исходника

```
Sets the axis for a direction when using the Bone As Camera follow mode
```

<a id="sym-1074392"></a>

## FAnimationViewportClient::SetBoneAsCameraPositionOffset

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 120 · prototype

```
void FAnimationViewportClient::SetBoneAsCameraPositionOffset(UE::Math::TVector<double> Offset)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069062)

Комментарий исходника

```
Sets the position offset from the bone origin in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1074393"></a>

## FAnimationViewportClient::SetBoneAsCameraRotationOffset

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 123 · prototype

```
void FAnimationViewportClient::SetBoneAsCameraRotationOffset(const FRotator & Offset)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069063)

Комментарий исходника

```
Sets the rotation offset from the bone in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1074394"></a>

## FAnimationViewportClient::JumpToDefaultCamera

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 126 · prototype

```
UE_API void FAnimationViewportClient::JumpToDefaultCamera()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069064)

Комментарий исходника

```
Jump to the meshes default camera
```

<a id="sym-1074395"></a>

## FAnimationViewportClient::SaveCameraAsDefault

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 129 · prototype

```
UE_API void FAnimationViewportClient::SaveCameraAsDefault()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069065)

Комментарий исходника

```
Save current camera as default for mesh
```

<a id="sym-1074396"></a>

## FAnimationViewportClient::CanSaveCameraAsDefault

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 132 · prototype

```
UE_API bool FAnimationViewportClient::CanSaveCameraAsDefault() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069066)

Комментарий исходника

```
Check whether we can save this camera as default
```

<a id="sym-1074397"></a>

## FAnimationViewportClient::ClearDefaultCamera

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 135 · prototype

```
UE_API void FAnimationViewportClient::ClearDefaultCamera()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069067)

Комментарий исходника

```
Clear any default camera for mesh
```

<a id="sym-1074398"></a>

## FAnimationViewportClient::HasDefaultCameraSet

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 138 · prototype

```
UE_API bool FAnimationViewportClient::HasDefaultCameraSet() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069068)

Комментарий исходника

```
Returns whether we have a default camera set for this mesh
```

<a id="sym-1074399"></a>

## FAnimationViewportClient::HandleSkeletalMeshChanged

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 141 · prototype

```
UE_API void FAnimationViewportClient::HandleSkeletalMeshChanged(class USkeletalMesh * OldSkeletalMesh,class USkeletalMesh * NewSkeletalMesh)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069070)

Комментарий исходника

```
Handle the skeletal mesh mesh component being used for preview changing
```

<a id="sym-1074400"></a>

## FAnimationViewportClient::HandleOnMeshChanged

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 144 · prototype

```
UE_API void FAnimationViewportClient::HandleOnMeshChanged()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069071)

Комментарий исходника

```
Handle a change in the skeletal mesh mesh component being used for preview changing
```

<a id="sym-1074401"></a>

## FAnimationViewportClient::HandleOnSkelMeshPhysicsCreated

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 147 · prototype

```
UE_API void FAnimationViewportClient::HandleOnSkelMeshPhysicsCreated()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069072)

Комментарий исходника

```
Handle a change in the skeletal mesh phusics component being used for preview changing
```

<a id="sym-1074402"></a>

## FAnimationViewportClient::ShowBoneNames

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 150 · prototype

```
UE_API void FAnimationViewportClient::ShowBoneNames(FViewport * Viewport,FCanvas * Canvas,UDebugSkelMeshComponent * MeshComponent)
```

Комментарий исходника

```
Function to display bone names
```

<a id="sym-1074403"></a>

## FAnimationViewportClient::OnToggleAutoAlignFloor

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 153 · prototype

```
UE_API void FAnimationViewportClient::OnToggleAutoAlignFloor()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069046)

Комментарий исходника

```
Function to enable/disable floor auto align
```

<a id="sym-1074404"></a>

## FAnimationViewportClient::IsAutoAlignFloor

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 156 · prototype

```
UE_API bool FAnimationViewportClient::IsAutoAlignFloor() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069047)

Комментарий исходника

```
Function to check whether floor is auto align or not
```

<a id="sym-1074405"></a>

## FAnimationViewportClient::OnToggleMuteAudio

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 159 · prototype

```
UE_API void FAnimationViewportClient::OnToggleMuteAudio()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069048)

Комментарий исходника

```
Function to mute/unmute audio in the viewport
```

<a id="sym-1074406"></a>

## FAnimationViewportClient::IsAudioMuted

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 162 · prototype

```
UE_API bool FAnimationViewportClient::IsAudioMuted() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069049)

Комментарий исходника

```
Function to check whether audio is muted or not
```

<a id="sym-1074407"></a>

## FAnimationViewportClient::OnToggleUseAudioAttenuation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 165 · prototype

```
UE_API void FAnimationViewportClient::OnToggleUseAudioAttenuation()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069050)

Комментарий исходника

```
Set whether to use audio attenuation
```

<a id="sym-1074408"></a>

## FAnimationViewportClient::IsUsingAudioAttenuation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 168 · prototype

```
UE_API bool FAnimationViewportClient::IsUsingAudioAttenuation() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069051)

Комментарий исходника

```
Check whether we are using audio attenuation
```

<a id="sym-1074409"></a>

## FAnimationViewportClient::SetBackgroundColor

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 171 · prototype

```
UE_API void FAnimationViewportClient::SetBackgroundColor(FLinearColor InColor)
```

Комментарий исходника

```
Function to set background color
```

<a id="sym-1074410"></a>

## FAnimationViewportClient::GetBrightnessValue

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 174 · prototype

```
UE_API float FAnimationViewportClient::GetBrightnessValue() const
```

Комментарий исходника

```
Function to get current brightness value
```

<a id="sym-1074411"></a>

## FAnimationViewportClient::SetBrightnessValue

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 177 · prototype

```
UE_API void FAnimationViewportClient::SetBrightnessValue(float Value)
```

Комментарий исходника

```
Function to set brightness value
```

<a id="sym-1074412"></a>

## FAnimationViewportClient::SetLocalAxesMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 180 · prototype

```
UE_API void FAnimationViewportClient::SetLocalAxesMode(ELocalAxesMode::Type AxesMode)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069100)

Комментарий исходника

```
Function to set Local axes mode for the ELocalAxesType
```

<a id="sym-1074413"></a>

## FAnimationViewportClient::IsLocalAxesModeSet

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 183 · prototype

```
UE_API bool FAnimationViewportClient::IsLocalAxesModeSet(ELocalAxesMode::Type AxesMode) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069101)

Комментарий исходника

```
Local axes mode checking function for the ELocalAxesType
```

<a id="sym-1074414"></a>

## FAnimationViewportClient::GetLocalAxesMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 186 · prototype

```
UE_API ELocalAxesMode::Type FAnimationViewportClient::GetLocalAxesMode() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069102)

Комментарий исходника

```
Get the Bone local axis mode
```

<a id="sym-1074415"></a>

## FAnimationViewportClient::SetBoneDrawSize

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 189 · prototype

```
UE_API void FAnimationViewportClient::SetBoneDrawSize(const float InBoneDrawSize)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069104)

Комментарий исходника

```
Access Bone Draw size config option
```

<a id="sym-1074416"></a>

## FAnimationViewportClient::GetBoneDrawSize

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 190 · prototype

```
UE_API float FAnimationViewportClient::GetBoneDrawSize() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069105)

<a id="sym-1074417"></a>

## FAnimationViewportClient::SetBoneDrawMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 193 · prototype

```
UE_API void FAnimationViewportClient::SetBoneDrawMode(EBoneDrawMode::Type AxesMode)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069106)

Комментарий исходника

```
Function to set Bone Draw  mode for the EBoneDrawType
```

<a id="sym-1074418"></a>

## FAnimationViewportClient::IsBoneDrawModeSet

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 196 · prototype

```
UE_API bool FAnimationViewportClient::IsBoneDrawModeSet(EBoneDrawMode::Type AxesMode) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069107)

Комментарий исходника

```
Bone Draw  mode checking function for the EBoneDrawType
```

<a id="sym-1074419"></a>

## FAnimationViewportClient::GetBoneDrawMode

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 199 · prototype

```
UE_API EBoneDrawMode::Type FAnimationViewportClient::GetBoneDrawMode() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069108)

Комментарий исходника

```
Get the Bone local axis mode
```

<a id="sym-1074420"></a>

## FAnimationViewportClient::GetCameraTarget

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 202 · prototype

```
UE_API FSphere FAnimationViewportClient::GetCameraTarget()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069130)

Комментарий исходника

```
Returns the desired target of the camera
```

<a id="sym-1074421"></a>

## FAnimationViewportClient::UpdateCameraSetup

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 205 · prototype

```
UE_API void FAnimationViewportClient::UpdateCameraSetup()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069131)

Комментарий исходника

```
Sets up the viewports camera (look-at etc) based on the current preview target
```

<a id="sym-1074422"></a>

## FAnimationViewportClient::FocusViewportOnSphere

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 208 · prototype

```
UE_API void FAnimationViewportClient::FocusViewportOnSphere(FSphere & Sphere,bool bInstant=true)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069132)

Комментарий исходника

```
Places the viewport camera at a good location to view the supplied sphere
```

<a id="sym-1074423"></a>

## FAnimationViewportClient::FocusViewportOnPreviewMesh

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 211 · prototype

```
UE_API void FAnimationViewportClient::FocusViewportOnPreviewMesh(bool bUseCustomCamera)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069136)

Комментарий исходника

```
Places the viewport camera at a good location to view the preview target
```

<a id="sym-1074424"></a>

## FAnimationViewportClient::ToggleCPUSkinning

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 214 · prototype

```
UE_API void FAnimationViewportClient::ToggleCPUSkinning()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069139)

Комментарий исходника

```
Callback for toggling the normals show flag.
```

<a id="sym-1074425"></a>

## FAnimationViewportClient::IsSetCPUSkinningChecked

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 217 · prototype

```
UE_API bool FAnimationViewportClient::IsSetCPUSkinningChecked() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069141)

Комментарий исходника

```
Callback for checking the normals show flag.
```

<a id="sym-1074426"></a>

## FAnimationViewportClient::ToggleRotateCameraToFollowBone

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 220 · prototype

```
UE_API void FAnimationViewportClient::ToggleRotateCameraToFollowBone()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069052)

Комментарий исходника

```
Toggles whether to lock the camera's rotation to a specified bone's orientation
```

<a id="sym-1074427"></a>

## FAnimationViewportClient::GetShouldRotateCameraToFollowBone

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 223 · prototype

```
UE_API bool FAnimationViewportClient::GetShouldRotateCameraToFollowBone() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069053)

Комментарий исходника

```
Whether or not to lock the camera's rotation to a specified bone's orientation
```

<a id="sym-1074428"></a>

## FAnimationViewportClient::ToggleShowNormals

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 226 · prototype

```
UE_API void FAnimationViewportClient::ToggleShowNormals()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069142)

Комментарий исходника

```
Callback for toggling the normals show flag.
```

<a id="sym-1074429"></a>

## FAnimationViewportClient::IsSetShowNormalsChecked

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 229 · prototype

```
UE_API bool FAnimationViewportClient::IsSetShowNormalsChecked() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069144)

Комментарий исходника

```
Callback for checking the normals show flag.
```

<a id="sym-1074430"></a>

## FAnimationViewportClient::ToggleShowTangents

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 232 · prototype

```
UE_API void FAnimationViewportClient::ToggleShowTangents()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069145)

Комментарий исходника

```
Callback for toggling the tangents show flag.
```

<a id="sym-1074431"></a>

## FAnimationViewportClient::IsSetShowTangentsChecked

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 235 · prototype

```
UE_API bool FAnimationViewportClient::IsSetShowTangentsChecked() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069147)

Комментарий исходника

```
Callback for checking the tangents show flag.
```

<a id="sym-1074432"></a>

## FAnimationViewportClient::ToggleShowBinormals

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 238 · prototype

```
UE_API void FAnimationViewportClient::ToggleShowBinormals()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069148)

Комментарий исходника

```
Callback for toggling the binormals show flag.
```

<a id="sym-1074433"></a>

## FAnimationViewportClient::IsSetShowBinormalsChecked

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 241 · prototype

```
UE_API bool FAnimationViewportClient::IsSetShowBinormalsChecked() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069150)

Комментарий исходника

```
Callback for checking the binormals show flag.
```

<a id="sym-1074434"></a>

## FAnimationViewportClient::SetDrawUVOverlay

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 244 · prototype

```
UE_API void FAnimationViewportClient::SetDrawUVOverlay(bool bInDrawUVs)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069151)

Комментарий исходника

```
Callback for toggling UV drawing in the viewport
```

<a id="sym-1074435"></a>

## FAnimationViewportClient::IsSetDrawUVOverlayChecked

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 247 · prototype

```
UE_API bool FAnimationViewportClient::IsSetDrawUVOverlayChecked() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069152)

Комментарий исходника

```
Callback for checking whether the UV drawing is switched on.
```

<a id="sym-1074436"></a>

## FAnimationViewportClient::GetUVChannelToDraw

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 250 · function

```
int32 FAnimationViewportClient::GetUVChannelToDraw() const
```

AST · строки 250–250

```
250 Возвращает UVChannelToDraw
```

<a id="sym-1074437"></a>

## FAnimationViewportClient::SetUVChannelToDraw

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 253 · function

```
void FAnimationViewportClient::SetUVChannelToDraw(int32 UVChannel)
```

Выполняет присваивание UVChannelToDraw из UVChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–253

```
253 Записывает в UVChannelToDraw значение UVChannel
```

<a id="sym-1074438"></a>

## FAnimationViewportClient::GetFloorOffset

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 256 · prototype

```
UE_API float FAnimationViewportClient::GetFloorOffset() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069137)

Комментарий исходника

```
Returns the floor height offset
```

<a id="sym-1074439"></a>

## FAnimationViewportClient::SetFloorOffset

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 259 · prototype

```
UE_API void FAnimationViewportClient::SetFloorOffset(float NewValue)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069138)

Комментарий исходника

```
Sets the floor height offset, saves it to config and invalidates the viewport so it shows up immediately
```

<a id="sym-1074440"></a>

## FAnimationViewportClient::OnSetShowMeshStats

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 262 · prototype

```
UE_API void FAnimationViewportClient::OnSetShowMeshStats(int32 ShowMode)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069153)

Комментарий исходника

```
Function to set mesh stat drawing state
```

<a id="sym-1074441"></a>

## FAnimationViewportClient::IsShowingMeshStats

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 264 · prototype

```
UE_API bool FAnimationViewportClient::IsShowingMeshStats() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069154)

Комментарий исходника

```
Whether or not mesh stats are being displayed
```

<a id="sym-1074442"></a>

## FAnimationViewportClient::IsShowingSelectedNodeStats

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 266 · prototype

```
UE_API bool FAnimationViewportClient::IsShowingSelectedNodeStats() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069155)

Комментарий исходника

```
Whether or not selected node stats are being displayed
```

<a id="sym-1074443"></a>

## FAnimationViewportClient::IsDetailedMeshStats

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 268 · prototype

```
UE_API bool FAnimationViewportClient::IsDetailedMeshStats() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069156)

Комментарий исходника

```
Whether detailed mesh stats are being displayed or basic mesh stats
```

<a id="sym-1074444"></a>

## FAnimationViewportClient::GetShowMeshStats

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 270 · prototype

```
UE_API int32 FAnimationViewportClient::GetShowMeshStats() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069157)

<a id="sym-1074445"></a>

## FAnimationViewportClient::GetPreviewScene

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 273 · function

```
TSharedRef<class IPersonaPreviewScene> FAnimationViewportClient::GetPreviewScene() const
```

Возвращает результат PreviewScenePtr.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает PreviewScenePtr.ToSharedRef()
```

<a id="sym-1074446"></a>

## FAnimationViewportClient::GetAssetEditorToolkit

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 276 · function

```
TSharedRef<class FAssetEditorToolkit> FAnimationViewportClient::GetAssetEditorToolkit() const
```

AST · строки 276–276

```
276 Возвращает AssetEditorToolkitPtr.Pin().ToSharedRef()
```

<a id="sym-1074447"></a>

## FAnimationViewportClient::ShouldDisplayAdditiveScaleErrorMessage

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 279 · prototype

```
UE_API bool FAnimationViewportClient::ShouldDisplayAdditiveScaleErrorMessage() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069082)

Комментарий исходника

```
Handle error checking for additive base pose
```

<a id="sym-1074448"></a>

## FAnimationViewportClient::DrawSockets

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 282 · prototype

```
UE_API void FAnimationViewportClient::DrawSockets(const UDebugSkelMeshComponent * InPreviewMeshComponent,TArray<USkeletalMeshSocket * > & InSockets,FSelectedSocketInfo InSelectedSocket,FPrimitiveDrawInterface * PDI,bool bUseSkeletonSocketColor)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069129)

Комментарий исходника

```
Draws Mesh Sockets in foreground - bUseSkeletonSocketColor = true for grey (skeleton), false for red (mesh) *
```

<a id="sym-1074449"></a>

## FAnimationViewportClient::RenderGizmo

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 285 · prototype

```
UE_API void FAnimationViewportClient::RenderGizmo(const FTransform & Transform,FPrimitiveDrawInterface * PDI)
```

Комментарий исходника

```
Draws Gizmo for the Transform in foreground *
```

<a id="sym-1074450"></a>

## FAnimationViewportClient::GetDisplayInfo

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 288 · prototype

```
UE_API FText FAnimationViewportClient::GetDisplayInfo(bool bDisplayAllInfo) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069084)

Комментарий исходника

```
Function to display warning and info text on the viewport when outside of animBP mode
```

<a id="sym-1074451"></a>

## FAnimationViewportClient::GetViewportIndex

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 291 · function

```
int32 FAnimationViewportClient::GetViewportIndex() const
```

AST · строки 291–291

```
291 Возвращает ViewportIndex
```

<a id="sym-1074452"></a>

## FAnimationViewportClient::PerspectiveCameraMoved

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 294 · prototype

```
void FAnimationViewportClient::PerspectiveCameraMoved()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069160)

<a id="sym-1074453"></a>

## FAnimationViewportClient::UpdateAudioListener

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 302 · prototype

```
UE_API void FAnimationViewportClient::UpdateAudioListener(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069164)

Комментарий исходника

```
Updates the audio listener for this viewport 

@param View	The scene view to use when calculate the listener position
```

<a id="sym-1074454"></a>

## FAnimationViewportClient::UpdateAudioListener

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 307 · prototype

```
void FAnimationViewportClient::UpdateAudioListener() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069165)

Комментарий исходника

```
Updates the audio listener for this viewport
```

<a id="sym-1074455"></a>

## FAnimationViewportClient::SetCameraTargetLocation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 400 · prototype

```
UE_API void FAnimationViewportClient::SetCameraTargetLocation(const FSphere & BoundSphere,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069079)

<a id="sym-1074456"></a>

## FAnimationViewportClient::DrawMeshBones

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 403 · prototype

```
UE_API void FAnimationViewportClient::DrawMeshBones(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069120)

Комментарий исходника

```
Draws Mesh Bones in foreground *
```

<a id="sym-1074457"></a>

## FAnimationViewportClient::DrawBonesFromTransforms

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 405 · prototype

```
UE_API void FAnimationViewportClient::DrawBonesFromTransforms(TArray<FTransform> & Transforms,UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI,FLinearColor BoneColour,FLinearColor RootBoneColour) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069109)

Комментарий исходника

```
Draws the given array of transforms as bones
```

<a id="sym-1074458"></a>

## FAnimationViewportClient::DrawBonesFromCompactPose

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 407 · prototype

```
UE_API void FAnimationViewportClient::DrawBonesFromCompactPose(const FCompactHeapPose & Pose,UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI,const FLinearColor & DrawColor) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069110)

Комментарий исходника

```
Draws Bones for a compact pose
```

<a id="sym-1074459"></a>

## FAnimationViewportClient::DrawMeshBonesUncompressedAnimation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 409 · prototype

```
UE_API void FAnimationViewportClient::DrawMeshBonesUncompressedAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069111)

Комментарий исходника

```
Draws Bones for uncompressed animation *
```

<a id="sym-1074460"></a>

## FAnimationViewportClient::DrawMeshBonesNonRetargetedAnimation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 411 · prototype

```
UE_API void FAnimationViewportClient::DrawMeshBonesNonRetargetedAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069112)

Комментарий исходника

```
Draw Bones for non retargeted animation.
```

<a id="sym-1074461"></a>

## FAnimationViewportClient::DrawMeshBonesAdditiveBasePose

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 413 · prototype

```
UE_API void FAnimationViewportClient::DrawMeshBonesAdditiveBasePose(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069113)

Комментарий исходника

```
Draws Bones for Additive Base Pose
```

<a id="sym-1074462"></a>

## FAnimationViewportClient::DrawMeshBonesSourceRawAnimation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 415 · prototype

```
UE_API void FAnimationViewportClient::DrawMeshBonesSourceRawAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069114)

Комментарий исходника

```
Draw Bones for non retargeted animation.
```

<a id="sym-1074463"></a>

## FAnimationViewportClient::DrawMeshBonesBakedAnimation

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 417 · prototype

```
UE_API void FAnimationViewportClient::DrawMeshBonesBakedAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069117)

Комментарий исходника

```
Draw Bones for non retargeted animation.
```

<a id="sym-1074464"></a>

## FAnimationViewportClient::DrawBonesFromSkeleton

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 419 · prototype

```
UE_API void FAnimationViewportClient::DrawBonesFromSkeleton(UDebugSkelMeshComponent * MeshComponent,const USkeleton * Skeleton,const TArray<int32> & InSelectedBones,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069118)

Комментарий исходника

```
Draw Bones from skeleton reference pose.
```

<a id="sym-1074465"></a>

## FAnimationViewportClient::DrawBones

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 421 · prototype

```
UE_API void FAnimationViewportClient::DrawBones(const FVector & ComponentOrigin,const TArray<FBoneIndexType> & RequiredBones,const FReferenceSkeleton & RefSkeleton,const TArray<FTransform> & WorldTransforms,const TArray<int32> & InSelectedBones,const TArray<FLinearColor> & BoneColors,FPrimitiveDrawInterface * PDI,bool bForceDraw,bool bAddHitProxy,bool bUseMultiColors) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069121)

Комментарий исходника

```
Draws Bones for RequiredBones with WorldTransform *
```

<a id="sym-1074466"></a>

## FAnimationViewportClient::DrawAttributes

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 434 · prototype

```
UE_API void FAnimationViewportClient::DrawAttributes(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069122)

Комментарий исходника

```
Draws active transform attributes
```

<a id="sym-1074467"></a>

## FAnimationViewportClient::DrawNotifies

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 437 · prototype

```
UE_API void FAnimationViewportClient::DrawNotifies(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069123)

Комментарий исходника

```
Draws visualization from animation notifies into viewport.
```

<a id="sym-1074468"></a>

## FAnimationViewportClient::DrawCanvasNotifies

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 440 · prototype

```
UE_API void FAnimationViewportClient::DrawCanvasNotifies(UDebugSkelMeshComponent * MeshComponent,FCanvas & Canvas,FSceneView & View) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069124)

Комментарий исходника

```
Draws visualization from animation notifies into canvas.
```

<a id="sym-1074469"></a>

## FAnimationViewportClient::DrawAssetUserData

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 443 · prototype

```
UE_API void FAnimationViewportClient::DrawAssetUserData(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069126)

Комментарий исходника

```
Draws visualization from Asset User Data into viewport.
```

<a id="sym-1074470"></a>

## FAnimationViewportClient::DrawCanvasAssetUserData

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 446 · prototype

```
UE_API void FAnimationViewportClient::DrawCanvasAssetUserData(FCanvas & Canvas,FSceneView & View) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069127)

Комментарий исходника

```
Draws visualization from Asset User Data into canvas.
```

<a id="sym-1074471"></a>

## FAnimationViewportClient::DrawRootMotionTrajectory

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 449 · prototype

```
UE_API void FAnimationViewportClient::DrawRootMotionTrajectory(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069128)

Комментарий исходника

```
Draws root motion trajectory
```

<a id="sym-1074472"></a>

## FAnimationViewportClient::DrawWatchedPoses

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 452 · prototype

```
UE_API void FAnimationViewportClient::DrawWatchedPoses(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069115)

Комментарий исходника

```
Draws bones from watched poses
```

<a id="sym-1074473"></a>

## FAnimationViewportClient::GetAnimPreviewScenePtr

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 455 · prototype

```
UE_API TSharedPtr<class FAnimationEditorPreviewScene> FAnimationViewportClient::GetAnimPreviewScenePtr() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069158)

Комментарий исходника

```
Get the typed anim preview scene shared ptr
```

<a id="sym-1074474"></a>

## FAnimationViewportClient::GetAnimPreviewScene

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 458 · prototype

```
UE_API TSharedRef<class FAnimationEditorPreviewScene> FAnimationViewportClient::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069159)

Комментарий исходника

```
Get the typed anim preview scene
```

<a id="sym-1074475"></a>

## FAnimationViewportClient::HandleInvalidateViews

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 461 · prototype

```
UE_API void FAnimationViewportClient::HandleInvalidateViews()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069161)

Комментарий исходника

```
Invalidate this view in response to a preview scene change
```

<a id="sym-1074476"></a>

## FAnimationViewportClient::HandleFocusViews

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 464 · prototype

```
UE_API void FAnimationViewportClient::HandleFocusViews()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069162)

Комментарий исходника

```
Handle the view being focused from the preview scene
```

<a id="sym-1074477"></a>

## FAnimationViewportClient::ComputeBoundingBoxForSelectedEditorSection

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 468 · prototype

```
UE_API FBox FAnimationViewportClient::ComputeBoundingBoxForSelectedEditorSection() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069135)

Комментарий исходника

```
Computes a bounding box for the selected section of the preview mesh component.
If there is no selected section, returns an empty box.
```

<a id="sym-1074478"></a>

## FAnimationViewportClient::TransformVertexPositionsToWorld

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 471 · prototype

```
UE_API void FAnimationViewportClient::TransformVertexPositionsToWorld(TArray<FFinalSkinVertex> & LocalVertices) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069133)

Комментарий исходника

```
Converts all local vertex positions to world positions.
```

<a id="sym-1074479"></a>

## FAnimationViewportClient::GetAllVertexIndicesUsedInSection

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 474 · prototype

```
UE_API void FAnimationViewportClient::GetAllVertexIndicesUsedInSection(const FRawStaticIndexBuffer16or32Interface & IndexBuffer,const FSkelMeshRenderSection & SkelMeshSection,TArray<int32> & OutIndices) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069134)

Комментарий исходника

```
Gets all vertex indices that the given section references.
```

<a id="sym-1074480"></a>

## FAnimationViewportClient::HandlePreviewScenePreTick

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 479 · prototype

```
UE_API void FAnimationViewportClient::HandlePreviewScenePreTick()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069077)

Комментарий исходника

```
Used for camera tracking - store data about the scene pre-tick
```

<a id="sym-1074481"></a>

## FAnimationViewportClient::HandlePreviewScenePostTick

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 482 · prototype

```
UE_API void FAnimationViewportClient::HandlePreviewScenePostTick()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069078)

Комментарий исходника

```
Used for camera tracking - use stored data about the scene post-tick
```

<a id="sym-1074482"></a>

## FAnimationViewportClient::GetEditedObjectsWithAssetUserData

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 492 · prototype

```
UE_API TArray<IInterface_AssetUserData * > FAnimationViewportClient::GetEditedObjectsWithAssetUserData() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069125)

Комментарий исходника

```
@return array of AssetUserData interfaces from editable objects on associated asset toolkit.
```

<a id="sym-1074483"></a>

## FAnimationViewportClient::OnCameraControllerChanged

Source/Editor/Persona/Public/AnimationEditorViewportClient.h, строка 516 · prototype

```
UE_API void FAnimationViewportClient::OnCameraControllerChanged()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069169)

Комментарий исходника

```
Delegate Handler to allow changing of camera controller
```

<a id="sym-1074484"></a>

## IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamily

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 15 · prototype

```
bool IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamily(const TObjectPtr<UClass> InClass) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074485"></a>

## IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamily

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 18 · function

```
bool IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamily() const
```

AST · строки 18–21

```
20 Возвращает IsAssetTypeInFamily(T::StaticClass())
```

<a id="sym-1074486"></a>

## IAnimationEditorsAssetFamilyInterface::GetAssetOfType

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 23 · prototype

```
TWeakObjectPtr<const UObject> IAnimationEditorsAssetFamilyInterface::GetAssetOfType(const TObjectPtr<UClass> InClass) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074487"></a>

## IAnimationEditorsAssetFamilyInterface::GetAssetOfType

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 26 · function

```
TObjectPtr<const T> IAnimationEditorsAssetFamilyInterface::GetAssetOfType() const
```

AST · строки 26–34

```
28 Объявляет — TWeakObjectPtr<const UObject> WeakAsset = GetAssetOfType(T::StaticClass());
29 Если (TStrongObjectPtr<const UObject> StrongAsset = WeakAsset.Pin())
31   Возвращает CastChecked<T>(StrongAsset.Get())
33 Возвращает nullptr
```

<a id="sym-1074488"></a>

## IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamilyAndUnassigned

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 36 · function

```
bool IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamilyAndUnassigned(const TObjectPtr<UClass> InClass) const
```

AST · строки 36–43

```
38 Если (IsAssetTypeInFamily(InClass))
40   Возвращает !GetAssetOfType(InClass).IsValid()
42 Возвращает false
```

<a id="sym-1074489"></a>

## IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamilyAndUnassigned

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 46 · function

```
bool IAnimationEditorsAssetFamilyInterface::IsAssetTypeInFamilyAndUnassigned() const
```

AST · строки 46–49

```
48 Возвращает IsAssetTypeInFamilyAndUnassigned(T::StaticClass())
```

<a id="sym-1074490"></a>

## IAnimationEditorsAssetFamilyInterface::SetAssetOfType

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 51 · prototype

```
bool IAnimationEditorsAssetFamilyInterface::SetAssetOfType(const TObjectPtr<UClass> InClass,TWeakObjectPtr<const UObject> InObject)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074491"></a>

## IAnimationEditorsAssetFamilyInterface::SetAssetOfType

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 54 · function

```
bool IAnimationEditorsAssetFamilyInterface::SetAssetOfType(TWeakObjectPtr<const UObject> InObject)
```

AST · строки 54–57

```
56 Возвращает SetAssetOfType(T::StaticClass(), InObject)
```

<a id="sym-1074492"></a>

## UAnimationEditorsAssetFamilyExtension::GetAssetClass

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 67 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension::GetAssetClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–67

```
67 Возвращает nullptr
```

<a id="sym-1074493"></a>

## UAnimationEditorsAssetFamilyExtension::GetAssetTypeDisplayName

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 70 · function

```
FText UAnimationEditorsAssetFamilyExtension::GetAssetTypeDisplayName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает FText()
```

<a id="sym-1074494"></a>

## UAnimationEditorsAssetFamilyExtension::GetAssetTypeDisplayIcon

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 73 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension::GetAssetTypeDisplayIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–73

```
73 Возвращает nullptr
```

<a id="sym-1074495"></a>

## UAnimationEditorsAssetFamilyExtension::FindAssetsOfType

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 76 · function

```
void UAnimationEditorsAssetFamilyExtension::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

Границы Ctags · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1074496"></a>

## UAnimationEditorsAssetFamilyExtension::IsAssetCompatible

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 79 · function

```
bool UAnimationEditorsAssetFamilyExtension::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1074497"></a>

## UAnimationEditorsAssetFamilyExtension::FindCounterpartAssets

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 82 · function

```
void UAnimationEditorsAssetFamilyExtension::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

Границы Ctags · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1074498"></a>

## UAnimationEditorsAssetFamilyExtension::GetPosition

Source/Editor/Persona/Public/AnimationEditorsAssetFamilyExtension.h, строка 85 · function

```
void UAnimationEditorsAssetFamilyExtension::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

Границы Ctags · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1074499"></a>

## UAnimationSequenceBrowserContextMenuContext::GetSelectedObjects

Source/Editor/Persona/Public/AnimationSequenceBrowserMenuContexts.h, строка 25 · function

```
TArray<UObject * > UAnimationSequenceBrowserContextMenuContext::GetSelectedObjects() const
```

AST · строки 25–34

```
27 Объявляет — TArray<UObject*> Result;
28 Вызывает Result.Reserve(SelectedObjects.Num())
29 Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjects)
31   Вызывает Result.Add(Object.Get())
33 Возвращает Result
```

<a id="sym-1074500"></a>

## IBlendSpaceAnalysisFeature::GetModuleFeatureName

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 29 · function

```
FName IBlendSpaceAnalysisFeature::GetModuleFeatureName()
```

AST · строки 29–29

```
29 Возвращает "BlendSpaceAnalysis"
```

<a id="sym-1074501"></a>

## IBlendSpaceAnalysisFeature::CalculateSampleValue

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 32 · prototype

```
bool IBlendSpaceAnalysisFeature::CalculateSampleValue(float & Result,const UBlendSpace & BlendSpace,const UAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074502"></a>

## IBlendSpaceAnalysisFeature::MakeAnalysisProperties

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 41 · prototype

```
UAnalysisProperties * IBlendSpaceAnalysisFeature::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074503"></a>

## IBlendSpaceAnalysisFeature::GetAnalysisFunctions

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 44 · prototype

```
TArray<FString> IBlendSpaceAnalysisFeature::GetAnalysisFunctions() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074504"></a>

## UCachedAnalysisProperties::CopyFrom

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 93 · prototype

```
UE_API void UCachedAnalysisProperties::CopyFrom(const UCachedAnalysisProperties & Other)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069585)

<a id="sym-1074505"></a>

## ULinearAnalysisProperties::InitializeFromCache

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 145 · prototype

```
UE_API void ULinearAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069597)

<a id="sym-1074506"></a>

## ULinearAnalysisProperties::MakeCache

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 146 · prototype

```
UE_API void ULinearAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069598)

<a id="sym-1074507"></a>

## UEulerAnalysisProperties::InitializeFromCache

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 159 · prototype

```
UE_API void UEulerAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069599)

<a id="sym-1074508"></a>

## UEulerAnalysisProperties::MakeCache

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 160 · prototype

```
UE_API void UEulerAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069600)

<a id="sym-1074509"></a>

## BlendSpaceAnalysis::GetBoneInfo

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 221 · prototype

```
bool BlendSpaceAnalysis::GetBoneInfo(const UAnimSequence & Animation,const FBoneSocketTarget & BoneSocket,FTransform & BoneOffset,FName & BoneName)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069595)

Комментарий исходника

```
======================================================================================================================
Retrieves the bone index and transform offset given the BoneSocketTarget. Returns true if found
```

<a id="sym-1074510"></a>

## BlendSpaceAnalysis::GetBoneTransform

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 227 · prototype

```
FTransform BlendSpaceAnalysis::GetBoneTransform(const UAnimSequence & Animation,int32 Key,const FName & BoneName)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069596)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074511"></a>

## BlendSpaceAnalysis::CalculateFrameTM

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 231 · function

```
void BlendSpaceAnalysis::CalculateFrameTM(bool & bNeedToUpdateFrameTM,FTransform & FrameTM,const int32 SampleKey,const T & AnalysisProperties,const UAnimSequence & Animation)
```

AST · строки 231–253

```
235 Если (bNeedToUpdateFrameTM)
237   Вызывает FrameTM.SetIdentity()
238   Если (AnalysisProperties->Space != EAnalysisSpace::World)
240     Объявляет — FTransform SpaceBoneOffset;
241     Объявляет — FName SpaceBoneName;
242     Если (GetBoneInfo(Animation, AnalysisProperties->SpaceBoneSocket, SpaceBoneOffset, SpaceBoneName))
244       Объявляет — FTransform SpaceBoneTM = GetBoneTransform(Animation, SampleKey, SpaceBoneName);
245       Записывает в FrameTM значение SpaceBoneOffset * SpaceBoneTM
249   Записывает в bNeedToUpdateFrameTM значение ( AnalysisProperties->Space == EAnalysisSpace::Changing || AnalysisProperties->Space == EAnalysisSpace::Moving)
```

<a id="sym-1074512"></a>

## BlendSpaceAnalysis::GetAxisFromTM

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 256 · prototype

```
FVector BlendSpaceAnalysis::GetAxisFromTM(const FTransform & TM,EAnalysisLinearAxis Axis)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069586)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074513"></a>

## BlendSpaceAnalysis::GetFrameDirs

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 260 · function

```
void BlendSpaceAnalysis::GetFrameDirs(FVector & FrameFacingDir,FVector & FrameUpDir,FVector & FrameRightDir,const FTransform & FrameTM,const T & AnalysisProperties)
```

AST · строки 260–267

```
264 Записывает в FrameFacingDir значение GetAxisFromTM(FrameTM, AnalysisProperties->CharacterFacingAxis)
265 Записывает в FrameUpDir значение GetAxisFromTM(FrameTM, AnalysisProperties->CharacterUpAxis)
266 Записывает в FrameRightDir значение FVector::CrossProduct(FrameUpDir, FrameFacingDir)
```

<a id="sym-1074514"></a>

## BlendSpaceAnalysis::CalculateComponentSampleValue

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 274 · function

```
bool BlendSpaceAnalysis::CalculateComponentSampleValue(double & Result,const FunctionType & Fn,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 274–290

```
282 Объявляет — FVector Value = FVector::ZeroVector;
283 Объявляет — int32 ComponentIndex = (int32)AnalysisProperties->FunctionAxis;
284 Если (Fn(Value, BlendSpace, AnalysisProperties, Animation, RateScale))
286   Записывает в Result значение Value | BlendSpaceAnalysis::GetAxisFromTM(FTransform::Identity, AnalysisProperties->FunctionAxis)
287   Возвращает true
289 Возвращает false
```

<a id="sym-1074515"></a>

## BlendSpaceAnalysis::CalculateComponentSampleValue

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 297 · function

```
bool BlendSpaceAnalysis::CalculateComponentSampleValue(double & Result,const FunctionType & Fn,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 297–313

```
305 Объявляет — FVector Value;
306 Объявляет — int32 ComponentIndex = (int32)AnalysisProperties->FunctionAxis;
307 Если (Fn(Value, BlendSpace, AnalysisProperties, Animation, RateScale))
309   Записывает в Result значение Value[ComponentIndex]
310   Возвращает true
312 Возвращает false
```

<a id="sym-1074516"></a>

## BlendSpaceAnalysis::CalculateComponentSampleValue

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 320 · function

```
bool BlendSpaceAnalysis::CalculateComponentSampleValue(float & Result,const FunctionType & Fn,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 320–332

```
328 Объявляет — double DoubleResult = Result;
329 Объявляет — bool bResult = CalculateComponentSampleValue(DoubleResult, Fn, BlendSpace, AnalysisProperties, Animation, RateScale);
330 Записывает в Result значение float(DoubleResult)
331 Возвращает bResult
```

<a id="sym-1074517"></a>

## BlendSpaceAnalysis::CalculateComponentSampleValue

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 339 · function

```
bool BlendSpaceAnalysis::CalculateComponentSampleValue(float & Result,const FunctionType & Fn,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 339–351

```
347 Объявляет — double DoubleResult = Result;
348 Объявляет — bool bResult = CalculateComponentSampleValue(DoubleResult, Fn, BlendSpace, AnalysisProperties, Animation, RateScale);
349 Записывает в Result значение float(DoubleResult)
350 Возвращает bResult
```

<a id="sym-1074518"></a>

## BlendSpaceAnalysis::CalculatePosition

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 354 · prototype

```
bool BlendSpaceAnalysis::CalculatePosition(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069587)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074519"></a>

## BlendSpaceAnalysis::CalculateDeltaPosition

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 362 · prototype

```
bool BlendSpaceAnalysis::CalculateDeltaPosition(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069588)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074520"></a>

## BlendSpaceAnalysis::CalculateVelocity

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 370 · prototype

```
bool BlendSpaceAnalysis::CalculateVelocity(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisPropertiesBase * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069589)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074521"></a>

## BlendSpaceAnalysis::CalculateBoneOrientation

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 378 · prototype

```
void BlendSpaceAnalysis::CalculateBoneOrientation(FVector & RollPitchYaw,const UAnimSequence & Animation,const int32 Key,const FName BoneName,const FTransform & BoneOffset,const UEulerAnalysisProperties * AnalysisProperties,const FVector & FrameFacingDir,const FVector & FrameRightDir,const FVector & FrameUpDir)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069590)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074522"></a>

## BlendSpaceAnalysis::CalculateOrientation

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 392 · prototype

```
bool BlendSpaceAnalysis::CalculateOrientation(FVector & Result,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069591)

Комментарий исходника

```
======================================================================================================================
Note that if a looping animation has 56 keys, then its first key is 0 and last is 55, but these will be identical poses.
Thus it has one fewer intervals/unique keys
```

<a id="sym-1074523"></a>

## BlendSpaceAnalysis::CalculateDeltaOrientation

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 402 · prototype

```
bool BlendSpaceAnalysis::CalculateDeltaOrientation(FVector & Result,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069592)

Комментарий исходника

```
======================================================================================================================
Note that if a looping animation has 56 keys, then its first key is 0 and last is 55, but these will be identical poses.
Thus it has one fewer intervals/unique keys
```

<a id="sym-1074524"></a>

## BlendSpaceAnalysis::CalculateAngularVelocity

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 410 · prototype

```
bool BlendSpaceAnalysis::CalculateAngularVelocity(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069593)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074525"></a>

## BlendSpaceAnalysis::CalculateOrientationRate

Source/Editor/Persona/Public/BlendSpaceAnalysis.h, строка 418 · prototype

```
bool BlendSpaceAnalysis::CalculateOrientationRate(FVector & Result,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069594)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-1074526"></a>

## FBoneDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Persona/Public/BoneDragDropOp.h, строка 20 · prototype

```
FBoneDragDropOp::DRAG_DROP_OPERATOR_TYPE(FBoneDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1074527"></a>

## FBoneDragDropOp::GetDefaultDecorator

Source/Editor/Persona/Public/BoneDragDropOp.h, строка 26 · function

```
TSharedPtr<SWidget> FBoneDragDropOp::GetDefaultDecorator() const
```

AST · строки 26–47

```
28 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(this, &FBoneDragDropOp::GetIcon) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &FBoneDragDropOp::GetHoverText ) ] ]
```

<a id="sym-1074528"></a>

## FBoneDragDropOp::GetHoverText

Source/Editor/Persona/Public/BoneDragDropOp.h, строка 49 · function

```
FText FBoneDragDropOp::GetHoverText() const
```

AST · строки 49–52

```
51 Возвращает FText::Format(NSLOCTEXT("BoneDragDropOp", "BoneHoverTextFmt", "Bone {0}"), FText::FromString(BoneName.GetPlainNameString()))
```

<a id="sym-1074529"></a>

## FBoneDragDropOp::GetIcon

Source/Editor/Persona/Public/BoneDragDropOp.h, строка 54 · function

```
const FSlateBrush * FBoneDragDropOp::GetIcon() const
```

AST · строки 54–57

```
56 Возвращает CurrentIconBrush
```

<a id="sym-1074530"></a>

## FBoneDragDropOp::SetIcon

Source/Editor/Persona/Public/BoneDragDropOp.h, строка 59 · function

```
void FBoneDragDropOp::SetIcon(const FSlateBrush * InIcon)
```

Выполняет присваивание CurrentIconBrush из InIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в CurrentIconBrush значение InIcon
```

<a id="sym-1074531"></a>

## FBoneDragDropOp::New

Source/Editor/Persona/Public/BoneDragDropOp.h, строка 64 · function

```
TSharedRef<FBoneDragDropOp> FBoneDragDropOp::New(TSharedRef<class IEditableSkeleton> EditableSkeleton,const FName & InBoneName)
```

AST · строки 64–72

```
66 Объявляет — TSharedRef<FBoneDragDropOp> Operation = MakeShareable(new FBoneDragDropOp);
67 Записывает в Operation->BoneName значение InBoneName
68 Записывает в Operation->EditableSkeleton значение EditableSkeleton
69 Вызывает Operation->SetIcon( FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")) )
70 Вызывает Operation->Construct()
71 Возвращает Operation
```

<a id="sym-1074532"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBoneSelectionChanged,FName)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneSelectionChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074533"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FName,FGetSelectedBone,bool &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FGetSelectedBone,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074534"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal(const struct FReferenceSkeleton &,FGetReferenceSkeleton)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (const struct FReferenceSkeleton &,FGetReferenceSkeleton). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074535"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal(const TArray<class USkeletalMeshSocket * > &,FGetSocketList)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<class USkeletalMeshSocket * > &,FGetSocketList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074536"></a>

## SBoneTreeMenu::FBoneNameInfo::FBoneNameInfo

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 30 · function

```
SBoneTreeMenu::FBoneNameInfo::FBoneNameInfo(FName Name)
```

AST · строки 30–30

```
30 Инициализирует — : BoneName(Name)
30 Пустое тело функции.
```

<a id="sym-1074537"></a>

## SBoneTreeMenu::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 36 · function

```
SBoneTreeMenu::SLATE_BEGIN_ARGS(SBoneTreeMenu)
```

AST · строки 36–43

```
37 Инициализирует — : _bShowVirtualBones(true) , _bShowSocket(false) , _bShowNone(false) , _OnGetReferenceSkeleton() , _OnBoneSelectionChanged() , _OnGetSocketList()
43 Пустое тело функции.
```

<a id="sym-1074538"></a>

## SBoneTreeMenu::SLATE_ARGUMENT

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 45 · prototype

```
SBoneTreeMenu::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1074539"></a>

## SBoneTreeMenu::Construct

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 61 · prototype

```
UE_API void SBoneTreeMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073884)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1074540"></a>

## SBoneTreeMenu::GetFilterTextWidget

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 64 · prototype

```
UE_API TSharedPtr<SWidget> SBoneTreeMenu::GetFilterTextWidget()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073885)

Комментарий исходника

```
Get the filter text widget, e.g. for focus
```

<a id="sym-1074541"></a>

## SBoneTreeMenu::OnKeyDown

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 68 · prototype

```
UE_API FReply SBoneTreeMenu::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073891)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1074542"></a>

## SBoneTreeMenu::RebuildBoneList

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 71 · prototype

```
UE_API void SBoneTreeMenu::RebuildBoneList(const FName & SelectedBone)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073892)

Комментарий исходника

```
Using the current filter, repopulate the tree view
```

<a id="sym-1074543"></a>

## SBoneTreeMenu::MakeTreeRowWidget

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 74 · prototype

```
UE_API TSharedRef<ITableRow> SBoneTreeMenu::MakeTreeRowWidget(TSharedPtr<FBoneNameInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073886)

Комментарий исходника

```
Make a single tree row widget
```

<a id="sym-1074544"></a>

## SBoneTreeMenu::GetChildrenForInfo

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 77 · prototype

```
UE_API void SBoneTreeMenu::GetChildrenForInfo(TSharedPtr<FBoneNameInfo> InInfo,TArray<TSharedPtr<FBoneNameInfo>> & OutChildren)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073887)

Комментарий исходника

```
Get the children for the provided bone info
```

<a id="sym-1074545"></a>

## SBoneTreeMenu::OnFilterTextChanged

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 80 · prototype

```
UE_API void SBoneTreeMenu::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073888)

Комментарий исходника

```
Called when the user changes the search filter
```

<a id="sym-1074546"></a>

## SBoneTreeMenu::OnSelectionChanged

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 83 · prototype

```
UE_API void SBoneTreeMenu::OnSelectionChanged(TSharedPtr<SBoneTreeMenu::FBoneNameInfo> BoneInfo,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073889)

Комментарий исходника

```
Handle the tree view selection changing
```

<a id="sym-1074547"></a>

## SBoneTreeMenu::SelectBone

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 86 · prototype

```
UE_API void SBoneTreeMenu::SelectBone(TSharedPtr<SBoneTreeMenu::FBoneNameInfo> BoneInfo)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073890)

Комментарий исходника

```
Select a specific bone, helper for UI handler functions
```

<a id="sym-1074548"></a>

## SBoneSelectionWidget::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 115 · function

```
SBoneSelectionWidget::SLATE_BEGIN_ARGS(SBoneSelectionWidget)
```

AST · строки 115–123

```
116 Инициализирует — : _bShowSocket(false) , _bShowVirtualBones(true) , _bShowNone(false) , _OnBoneSelectionChanged() , _OnGetSelectedBone() , _OnGetReferenceSkeleton() , _OnGetSocketList()
123 Пустое тело функции.
```

<a id="sym-1074549"></a>

## SBoneSelectionWidget::SLATE_ARGUMENT

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 125 · prototype

```
SBoneSelectionWidget::SLATE_ARGUMENT(bool,bShowSocket)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1074550"></a>

## SBoneSelectionWidget::SLATE_EVENT

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 137 · prototype

```
SBoneSelectionWidget::SLATE_EVENT(FGetSelectedBone,OnGetSelectedBone)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
get selected bone name *
```

<a id="sym-1074551"></a>

## SBoneSelectionWidget::SLATE_EVENT

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 140 · prototype

```
SBoneSelectionWidget::SLATE_EVENT(FGetReferenceSkeleton,OnGetReferenceSkeleton)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Get Reference skeleton
```

<a id="sym-1074552"></a>

## SBoneSelectionWidget::Construct

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 152 · prototype

```
UE_API void SBoneSelectionWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073893)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1074553"></a>

## SBoneSelectionWidget::CreateSkeletonWidgetMenu

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 157 · prototype

```
UE_API TSharedRef<SWidget> SBoneSelectionWidget::CreateSkeletonWidgetMenu()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073894)

Комментарий исходника

```
Creates the combo button menu when clicked
```

<a id="sym-1074554"></a>

## SBoneSelectionWidget::OnSelectionChanged

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 159 · prototype

```
UE_API void SBoneSelectionWidget::OnSelectionChanged(FName BoneName)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073895)

Комментарий исходника

```
Called when the user selects a bone name
```

<a id="sym-1074555"></a>

## SBoneSelectionWidget::GetCurrentBoneName

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 162 · prototype

```
UE_API FText SBoneSelectionWidget::GetCurrentBoneName() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073896)

Комментарий исходника

```
Gets the current bone name, used to get the right name for the combo button
```

<a id="sym-1074556"></a>

## SBoneSelectionWidget::GetFinalToolTip

Source/Editor/Persona/Public/BoneSelectionWidget.h, строка 164 · prototype

```
UE_API FText SBoneSelectionWidget::GetFinalToolTip() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073897)

<a id="sym-1074557"></a>

## IAnimSequenceCurveEditor::ResetCurves

Source/Editor/Persona/Public/IAnimSequenceCurveEditor.h, строка 16 · prototype

```
void IAnimSequenceCurveEditor::ResetCurves()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074558"></a>

## IAnimSequenceCurveEditor::AddCurve

Source/Editor/Persona/Public/IAnimSequenceCurveEditor.h, строка 19 · prototype

```
void IAnimSequenceCurveEditor::AddCurve(const FText & InCurveDisplayName,const FLinearColor & InCurveColor,const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,FSimpleDelegate InOnCurveModified)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074559"></a>

## IAnimSequenceCurveEditor::RemoveCurve

Source/Editor/Persona/Public/IAnimSequenceCurveEditor.h, строка 22 · prototype

```
void IAnimSequenceCurveEditor::RemoveCurve(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074560"></a>

## IAnimSequenceCurveEditor::ZoomToFit

Source/Editor/Persona/Public/IAnimSequenceCurveEditor.h, строка 25 · prototype

```
void IAnimSequenceCurveEditor::ZoomToFit()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074561"></a>

## IAnimationSequenceBrowser::SelectAsset

Source/Editor/Persona/Public/IAnimationSequenceBrowser.h, строка 14 · prototype

```
void IAnimationSequenceBrowser::SelectAsset(UAnimationAsset * InAsset)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074562"></a>

## IAnimationSequenceBrowser::AddToHistory

Source/Editor/Persona/Public/IAnimationSequenceBrowser.h, строка 17 · prototype

```
void IAnimationSequenceBrowser::AddToHistory(UAnimationAsset * AnimAsset)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074563"></a>

## IAnimationSequenceBrowser::FilterBySkeletonNotify

Source/Editor/Persona/Public/IAnimationSequenceBrowser.h, строка 20 · prototype

```
void IAnimationSequenceBrowser::FilterBySkeletonNotify(const FName & InNotifyName)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074564"></a>

## IAssetFamily::~IAssetFamily

Source/Editor/Persona/Public/IAssetFamily.h, строка 16 · prototype

```
IAssetFamily::~IAssetFamily()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1074565"></a>

## IAssetFamily::GetAssetTypes

Source/Editor/Persona/Public/IAssetFamily.h, строка 19 · prototype

```
void IAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074566"></a>

## IAssetFamily::FindAssetOfType

Source/Editor/Persona/Public/IAssetFamily.h, строка 22 · prototype

```
FAssetData IAssetFamily::FindAssetOfType(UClass * AssetType) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074567"></a>

## IAssetFamily::GetAsset

Source/Editor/Persona/Public/IAssetFamily.h, строка 26 · function

```
FAssetData IAssetFamily::GetAsset()
```

AST · строки 26–29

```
28 Возвращает FindAssetOfType(AssetType::StaticClass())
```

<a id="sym-1074568"></a>

## IAssetFamily::FindAssetsOfType

Source/Editor/Persona/Public/IAssetFamily.h, строка 32 · prototype

```
void IAssetFamily::FindAssetsOfType(UClass * AssetType,TArray<FAssetData> & OutAssets) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074569"></a>

## IAssetFamily::GetAssets

Source/Editor/Persona/Public/IAssetFamily.h, строка 36 · function

```
void IAssetFamily::GetAssets(TArray<FAssetData> & OutAssets)
```

AST · строки 36–39

```
38 Вызывает FindAssetsOfType(AssetType::StaticClass(), OutAssets)
```

<a id="sym-1074570"></a>

## IAssetFamily::GetAssetTypeDisplayName

Source/Editor/Persona/Public/IAssetFamily.h, строка 42 · prototype

```
FText IAssetFamily::GetAssetTypeDisplayName(UClass * InAssetClass) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074571"></a>

## IAssetFamily::GetAssetTypeDisplayIcon

Source/Editor/Persona/Public/IAssetFamily.h, строка 45 · prototype

```
const FSlateBrush * IAssetFamily::GetAssetTypeDisplayIcon(UClass * InAssetClass) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074572"></a>

## IAssetFamily::GetAssetTypeDisplayTint

Source/Editor/Persona/Public/IAssetFamily.h, строка 48 · prototype

```
FSlateColor IAssetFamily::GetAssetTypeDisplayTint(UClass * InAssetClass) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074573"></a>

## IAssetFamily::IsAssetCompatible

Source/Editor/Persona/Public/IAssetFamily.h, строка 51 · prototype

```
bool IAssetFamily::IsAssetCompatible(const FAssetData & InAssetData) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074574"></a>

## IAssetFamily::GetAssetFamilyClass

Source/Editor/Persona/Public/IAssetFamily.h, строка 54 · prototype

```
UClass * IAssetFamily::GetAssetFamilyClass(UClass * InClass) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074575"></a>

## IAssetFamily::DECLARE_EVENT_OneParam

Source/Editor/Persona/Public/IAssetFamily.h, строка 57 · prototype

```
IAssetFamily::DECLARE_EVENT_OneParam(IAssetFamily,FOnAssetOpened,UObject *)
```

Явное объявление · строки 57–57

```
Объявляет событие. Аргументы объявления — (IAssetFamily,FOnAssetOpened,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1074576"></a>

## IAssetFamily::DECLARE_EVENT

Source/Editor/Persona/Public/IAssetFamily.h, строка 61 · prototype

```
IAssetFamily::DECLARE_EVENT(IAssetFamily,FOnAssetFamilyChanged)
```

Явное объявление · строки 61–61

```
Объявляет событие. Аргументы объявления — (IAssetFamily,FOnAssetFamilyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1074577"></a>

## IBlendProfilePickerExtender::FPickerWidgetArgs::FPickerWidgetArgs

Source/Editor/Persona/Public/IBlendProfilePickerExtender.h, строка 19 · function

```
IBlendProfilePickerExtender::FPickerWidgetArgs::FPickerWidgetArgs()
```

AST · строки 19–23

```
20 Инициализирует — : Outer(nullptr) , SupportedBlendProfileModes(EBlendProfilePickerMode::AllModes)
22 Пустое тело функции.
```

<a id="sym-1074578"></a>

## IBlendProfilePickerExtender::FPickerWidgetArgs::DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/IBlendProfilePickerExtender.h, строка 25 · prototype

```
IBlendProfilePickerExtender::FPickerWidgetArgs::DECLARE_DELEGATE_TwoParams(FOnBlendProfileProviderChanged,TObjectPtr<UObject>,IBlendProfileProviderInterface *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendProfileProviderChanged,TObjectPtr<UObject>,IBlendProfileProviderInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074579"></a>

## IBlendProfilePickerExtender::GetId

Source/Editor/Persona/Public/IBlendProfilePickerExtender.h, строка 44 · prototype

```
FName IBlendProfilePickerExtender::GetId() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074580"></a>

## IBlendProfilePickerExtender::GetDisplayName

Source/Editor/Persona/Public/IBlendProfilePickerExtender.h, строка 47 · prototype

```
FText IBlendProfilePickerExtender::GetDisplayName() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074581"></a>

## IBlendProfilePickerExtender::ConstructPickerWidget

Source/Editor/Persona/Public/IBlendProfilePickerExtender.h, строка 50 · prototype

```
TSharedRef<SWidget> IBlendProfilePickerExtender::ConstructPickerWidget(const FPickerWidgetArgs & InWidgetArgs) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074582"></a>

## IBlendProfilePickerExtender::OwnsBlendProfileProvider

Source/Editor/Persona/Public/IBlendProfilePickerExtender.h, строка 53 · prototype

```
bool IBlendProfilePickerExtender::OwnsBlendProfileProvider(const TObjectPtr<const UObject> InProviderObject) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074583"></a>

## IHasPersonaToolkit::GetPersonaToolkit

Source/Editor/Persona/Public/IHasPersonaToolkit.h, строка 12 · prototype

```
TSharedRef<class IPersonaToolkit> IHasPersonaToolkit::GetPersonaToolkit() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074584"></a>

## IMorphTargetViewer::GetSelectedMorphTargetNames

Source/Editor/Persona/Public/IMorphTargetViewer.h, строка 13 · prototype

```
TArray<FName> IMorphTargetViewer::GetSelectedMorphTargetNames() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074585"></a>

## IMorphTargetViewer::AsWidget

Source/Editor/Persona/Public/IMorphTargetViewer.h, строка 14 · prototype

```
TSharedRef<SWidget> IMorphTargetViewer::AsWidget()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074586"></a>

## IMorphTargetViewer::~IMorphTargetViewer

Source/Editor/Persona/Public/IMorphTargetViewer.h, строка 16 · prototype

```
IMorphTargetViewer::~IMorphTargetViewer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1074587"></a>

## IPersonaEditMode::IPersonaEditMode

Source/Editor/Persona/Public/IPersonaEditMode.h, строка 14 · prototype

```
UE_API IPersonaEditMode::IPersonaEditMode()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069385)

<a id="sym-1074588"></a>

## IPersonaEditMode::~IPersonaEditMode

Source/Editor/Persona/Public/IPersonaEditMode.h, строка 15 · prototype

```
UE_API IPersonaEditMode::~IPersonaEditMode()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069386)

<a id="sym-1074589"></a>

## IPersonaEditMode::Enter

Source/Editor/Persona/Public/IPersonaEditMode.h, строка 16 · prototype

```
UE_API void IPersonaEditMode::Enter()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069387)

<a id="sym-1074590"></a>

## IPersonaEditMode::Exit

Source/Editor/Persona/Public/IPersonaEditMode.h, строка 17 · prototype

```
UE_API void IPersonaEditMode::Exit()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069388)

<a id="sym-1074591"></a>

## IPersonaEditMode::AddReferencedObjects

Source/Editor/Persona/Public/IPersonaEditMode.h, строка 18 · prototype

```
UE_API void IPersonaEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069389)

<a id="sym-1074592"></a>

## IPersonaManagerContext::GetCameraTarget

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 28 · prototype

```
bool IPersonaManagerContext::GetCameraTarget(FSphere & OutTarget) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074593"></a>

## IPersonaManagerContext::GetOnScreenDebugInfo

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 34 · prototype

```
void IPersonaManagerContext::GetOnScreenDebugInfo(TArray<FText> & OutDebugText) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074594"></a>

## UPersonaEditorModeManagerContext::GetPersonaEditorModeManager

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 45 · prototype

```
UE_API IPersonaEditorModeManager * UPersonaEditorModeManagerContext::GetPersonaEditorModeManager() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069390)

Комментарий исходника

```
Only for use by FAnimationViewportClient::GetPersonaModeManager for compatibility
```

<a id="sym-1074595"></a>

## UPersonaEditorModeManagerContext::GetCameraTarget

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 46 · prototype

```
UE_API bool UPersonaEditorModeManagerContext::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069391)

<a id="sym-1074596"></a>

## UPersonaEditorModeManagerContext::GetOnScreenDebugInfo

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 47 · prototype

```
UE_API void UPersonaEditorModeManagerContext::GetOnScreenDebugInfo(TArray<FText> & OutDebugText) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069392)

<a id="sym-1074597"></a>

## UPersonaEditorModeManagerContext::SetFocusInViewport

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 48 · prototype

```
UE_API void UPersonaEditorModeManagerContext::SetFocusInViewport()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069393)

<a id="sym-1074598"></a>

## UPersonaEditorModeManagerContext::CreateFor

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 51 · function

```
UPersonaEditorModeManagerContext * UPersonaEditorModeManagerContext::CreateFor(IPersonaEditorModeManager * InModeManager)
```

AST · строки 51–56

```
53 Объявляет — UPersonaEditorModeManagerContext* NewPersonaContext = NewObject<UPersonaEditorModeManagerContext>();
54 Записывает в NewPersonaContext->ModeManager значение InModeManager
55 Возвращает NewPersonaContext
```

<a id="sym-1074599"></a>

## IPersonaEditorModeManager::IPersonaEditorModeManager

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 63 · prototype

```
IPersonaEditorModeManager::IPersonaEditorModeManager()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069395)

<a id="sym-1074600"></a>

## IPersonaEditorModeManager::AddReferencedObjects

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 65 · prototype

```
void IPersonaEditorModeManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069397)

<a id="sym-1074601"></a>

## IPersonaEditorModeManager::GetEditorSelectionSet

Source/Editor/Persona/Public/IPersonaEditorModeManager.h, строка 66 · prototype

```
UTypedElementSelectionSet * IPersonaEditorModeManager::GetEditorSelectionSet() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069398)

<a id="sym-1074602"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAnimChangedMulticaster,UAnimationAsset *)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimChangedMulticaster,UAnimationAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074603"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPreviewMeshChangedMulticaster,USkeletalMesh *,USkeletalMesh *)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewMeshChangedMulticaster,USkeletalMesh *,USkeletalMesh *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074604"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMeshClickMulticaster,HActor *,const FViewportClick &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMeshClickMulticaster,HActor *,const FViewportClick &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074605"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 40 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSelectedLODChangedMulticaster)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectedLODChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1074606"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectedBoneChangedMulticaster,const FName &,ESelectInfo::Type)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectedBoneChangedMulticaster,const FName &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074607"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 48 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectedBonesChangedMulticaster,const TArray<FName> &,ESelectInfo::Type)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectedBonesChangedMulticaster,const TArray<FName> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074608"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 52 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectedSocketChangedMulticaster,const FSelectedSocketInfo &)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectedSocketChangedMulticaster,const FSelectedSocketInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074609"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 56 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnRemoveAttachedComponentFilter,const USceneComponent *)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRemoveAttachedComponentFilter,const USceneComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074610"></a>

## IPersonaPreviewScene::IPersonaPreviewScene

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 75 · function

```
IPersonaPreviewScene::IPersonaPreviewScene(ConstructionValues CVS)
```

AST · строки 75–77

```
76 Инициализирует — : FAdvancedPreviewScene(CVS)
77 Пустое тело функции.
```

<a id="sym-1074611"></a>

## IPersonaPreviewScene::UnregisterForUndo

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 80 · prototype

```
void IPersonaPreviewScene::UnregisterForUndo()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074612"></a>

## IPersonaPreviewScene::GetPersonaToolkit

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 83 · prototype

```
TSharedRef<class IPersonaToolkit> IPersonaPreviewScene::GetPersonaToolkit() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074613"></a>

## IPersonaPreviewScene::InvalidateViews

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 86 · prototype

```
void IPersonaPreviewScene::InvalidateViews()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074614"></a>

## IPersonaPreviewScene::FocusViews

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 89 · prototype

```
void IPersonaPreviewScene::FocusViews()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074615"></a>

## IPersonaPreviewScene::GetPreviewMeshComponent

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 92 · prototype

```
UDebugSkelMeshComponent * IPersonaPreviewScene::GetPreviewMeshComponent() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074616"></a>

## IPersonaPreviewScene::GetAllPreviewMeshComponents

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 95 · prototype

```
TArray<UDebugSkelMeshComponent * > IPersonaPreviewScene::GetAllPreviewMeshComponents() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074617"></a>

## IPersonaPreviewScene::ForEachPreviewMesh

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 98 · prototype

```
void IPersonaPreviewScene::ForEachPreviewMesh(TFunction<void (UDebugSkelMeshComponent *)> PerMeshFunction)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074618"></a>

## IPersonaPreviewScene::SetPreviewMeshComponent

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 101 · prototype

```
void IPersonaPreviewScene::SetPreviewMeshComponent(UDebugSkelMeshComponent * InSkeletalMeshComponent)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074619"></a>

## IPersonaPreviewScene::SetAdditionalMeshes

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 104 · prototype

```
void IPersonaPreviewScene::SetAdditionalMeshes(class UDataAsset * InAdditionalMeshes)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074620"></a>

## IPersonaPreviewScene::SetAdditionalMeshesSelectable

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 107 · prototype

```
void IPersonaPreviewScene::SetAdditionalMeshesSelectable(bool bSelectable)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074621"></a>

## IPersonaPreviewScene::RefreshAdditionalMeshes

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 110 · prototype

```
void IPersonaPreviewScene::RefreshAdditionalMeshes(bool bAllowOverrideBaseMesh)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074622"></a>

## IPersonaPreviewScene::SetPreviewAnimationAsset

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 113 · prototype

```
void IPersonaPreviewScene::SetPreviewAnimationAsset(UAnimationAsset * AnimAsset,bool bEnablePreview=true)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074623"></a>

## IPersonaPreviewScene::GetPreviewAnimationAsset

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 116 · prototype

```
UAnimationAsset * IPersonaPreviewScene::GetPreviewAnimationAsset() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074624"></a>

## IPersonaPreviewScene::SetPreviewMesh

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 119 · prototype

```
void IPersonaPreviewScene::SetPreviewMesh(USkeletalMesh * NewPreviewMesh,bool bAllowOverrideBaseMesh=true)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074625"></a>

## IPersonaPreviewScene::GetPreviewMesh

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 122 · prototype

```
USkeletalMesh * IPersonaPreviewScene::GetPreviewMesh() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074626"></a>

## IPersonaPreviewScene::SetPreviewAnimationBlueprint

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 125 · prototype

```
void IPersonaPreviewScene::SetPreviewAnimationBlueprint(UAnimBlueprint * InAnimBlueprint,UAnimBlueprint * InOverlayOrSubAnimBlueprint)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074627"></a>

## IPersonaPreviewScene::ShowReferencePose

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 128 · prototype

```
void IPersonaPreviewScene::ShowReferencePose(bool bShowRefPose,bool bResetBoneTransforms=false)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074628"></a>

## IPersonaPreviewScene::IsShowReferencePoseEnabled

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 131 · prototype

```
bool IPersonaPreviewScene::IsShowReferencePoseEnabled() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074629"></a>

## IPersonaPreviewScene::AttachObjectToPreviewComponent

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 134 · prototype

```
bool IPersonaPreviewScene::AttachObjectToPreviewComponent(UObject * Object,FName AttachTo)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074630"></a>

## IPersonaPreviewScene::RemoveAttachedObjectFromPreviewComponent

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 137 · prototype

```
void IPersonaPreviewScene::RemoveAttachedObjectFromPreviewComponent(UObject * Object,FName AttachedTo)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074631"></a>

## IPersonaPreviewScene::SetSelectedBone

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 141 · function

```
void IPersonaPreviewScene::SetSelectedBone(const FName & BoneName)
```

Передаёт управление SetSelectedBone с аргументами BoneName, ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает SetSelectedBone(BoneName, ESelectInfo::Direct)
```

<a id="sym-1074632"></a>

## IPersonaPreviewScene::SetSelectedBone

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 144 · prototype

```
void IPersonaPreviewScene::SetSelectedBone(const FName & BoneName,ESelectInfo::Type InSelectInfo)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074633"></a>

## IPersonaPreviewScene::SetSelectedBones

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 147 · prototype

```
void IPersonaPreviewScene::SetSelectedBones(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074634"></a>

## IPersonaPreviewScene::ClearSelectedBone

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 150 · prototype

```
void IPersonaPreviewScene::ClearSelectedBone()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074635"></a>

## IPersonaPreviewScene::SetSelectedSocket

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 153 · prototype

```
void IPersonaPreviewScene::SetSelectedSocket(const FSelectedSocketInfo & SocketInfo)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074636"></a>

## IPersonaPreviewScene::ClearSelectedSocket

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 156 · prototype

```
void IPersonaPreviewScene::ClearSelectedSocket()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074637"></a>

## IPersonaPreviewScene::SetSelectedActor

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 159 · prototype

```
void IPersonaPreviewScene::SetSelectedActor(AActor * InActor)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074638"></a>

## IPersonaPreviewScene::ClearSelectedActor

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 162 · prototype

```
void IPersonaPreviewScene::ClearSelectedActor()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074639"></a>

## IPersonaPreviewScene::DeselectAll

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 165 · prototype

```
void IPersonaPreviewScene::DeselectAll()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074640"></a>

## IPersonaPreviewScene::RegisterOnAnimChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 168 · prototype

```
void IPersonaPreviewScene::RegisterOnAnimChanged(const FOnAnimChanged & Delegate)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074641"></a>

## IPersonaPreviewScene::UnregisterOnAnimChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 171 · prototype

```
void IPersonaPreviewScene::UnregisterOnAnimChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074642"></a>

## IPersonaPreviewScene::RegisterOnPreviewMeshChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 174 · prototype

```
void IPersonaPreviewScene::RegisterOnPreviewMeshChanged(const FOnPreviewMeshChanged & Delegate)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074643"></a>

## IPersonaPreviewScene::UnregisterOnPreviewMeshChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 177 · prototype

```
void IPersonaPreviewScene::UnregisterOnPreviewMeshChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074644"></a>

## IPersonaPreviewScene::RegisterOnLODChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 180 · prototype

```
void IPersonaPreviewScene::RegisterOnLODChanged(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074645"></a>

## IPersonaPreviewScene::UnregisterOnLODChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 183 · prototype

```
void IPersonaPreviewScene::UnregisterOnLODChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074646"></a>

## IPersonaPreviewScene::BroadcastOnLODChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 186 · prototype

```
void IPersonaPreviewScene::BroadcastOnLODChanged()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074647"></a>

## IPersonaPreviewScene::RegisterOnMorphTargetsChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 189 · prototype

```
void IPersonaPreviewScene::RegisterOnMorphTargetsChanged(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074648"></a>

## IPersonaPreviewScene::UnregisterOnMorphTargetsChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 192 · prototype

```
void IPersonaPreviewScene::UnregisterOnMorphTargetsChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074649"></a>

## IPersonaPreviewScene::BroadcastOnMorphTargetsChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 195 · prototype

```
void IPersonaPreviewScene::BroadcastOnMorphTargetsChanged()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074650"></a>

## IPersonaPreviewScene::RegisterOnInvalidateViews

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 198 · prototype

```
void IPersonaPreviewScene::RegisterOnInvalidateViews(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074651"></a>

## IPersonaPreviewScene::UnregisterOnInvalidateViews

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 201 · prototype

```
void IPersonaPreviewScene::UnregisterOnInvalidateViews(FDelegateUserObject Thing)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074652"></a>

## IPersonaPreviewScene::RegisterOnFocusViews

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 204 · prototype

```
void IPersonaPreviewScene::RegisterOnFocusViews(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074653"></a>

## IPersonaPreviewScene::UnregisterOnFocusViews

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 207 · prototype

```
void IPersonaPreviewScene::UnregisterOnFocusViews(FDelegateUserObject Thing)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074654"></a>

## IPersonaPreviewScene::RegisterOnMeshClick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 210 · prototype

```
void IPersonaPreviewScene::RegisterOnMeshClick(const FOnMeshClick & Delegate)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074655"></a>

## IPersonaPreviewScene::UnregisterOnMeshClick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 213 · prototype

```
void IPersonaPreviewScene::UnregisterOnMeshClick(FDelegateUserObject Thing)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074656"></a>

## IPersonaPreviewScene::RegisterOnSelectedBonesChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 216 · prototype

```
FDelegateHandle IPersonaPreviewScene::RegisterOnSelectedBonesChanged(const FOnSelectedBonesChanged & InDelegate)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074657"></a>

## IPersonaPreviewScene::UnregisterOnSelectedBonesChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 219 · prototype

```
void IPersonaPreviewScene::UnregisterOnSelectedBonesChanged(FDelegateHandle InHandle)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074658"></a>

## IPersonaPreviewScene::RegisterOnSelectedSocketChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 222 · prototype

```
FDelegateHandle IPersonaPreviewScene::RegisterOnSelectedSocketChanged(const FOnSelectedSocketChanged & Delegate)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074659"></a>

## IPersonaPreviewScene::UnregisterOnSelectedSocketChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 225 · prototype

```
void IPersonaPreviewScene::UnregisterOnSelectedSocketChanged(FDelegateHandle InHandle)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074660"></a>

## IPersonaPreviewScene::RegisterOnDeselectAll

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 228 · prototype

```
FDelegateHandle IPersonaPreviewScene::RegisterOnDeselectAll(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074661"></a>

## IPersonaPreviewScene::UnregisterOnDeselectAll

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 231 · prototype

```
void IPersonaPreviewScene::UnregisterOnDeselectAll(FDelegateHandle InHandle)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074662"></a>

## IPersonaPreviewScene::BroadcastMeshClick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 234 · prototype

```
bool IPersonaPreviewScene::BroadcastMeshClick(HActor * HitProxy,const FViewportClick & Click)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074663"></a>

## IPersonaPreviewScene::SetDefaultAnimationMode

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 237 · prototype

```
void IPersonaPreviewScene::SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode Mode,bool bShowNow=true)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074664"></a>

## IPersonaPreviewScene::ShowDefaultMode

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 240 · prototype

```
void IPersonaPreviewScene::ShowDefaultMode()
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074665"></a>

## IPersonaPreviewScene::EnableWind

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 243 · prototype

```
void IPersonaPreviewScene::EnableWind(bool bEnableWind)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074666"></a>

## IPersonaPreviewScene::IsWindEnabled

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 246 · prototype

```
bool IPersonaPreviewScene::IsWindEnabled() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074667"></a>

## IPersonaPreviewScene::SetWindStrength

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 249 · prototype

```
void IPersonaPreviewScene::SetWindStrength(float InWindStrength)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074668"></a>

## IPersonaPreviewScene::GetWindStrength

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 252 · prototype

```
float IPersonaPreviewScene::GetWindStrength() const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074669"></a>

## IPersonaPreviewScene::SetGravityScale

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 255 · prototype

```
void IPersonaPreviewScene::SetGravityScale(float InGravityScale)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074670"></a>

## IPersonaPreviewScene::GetGravityScale

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 258 · prototype

```
float IPersonaPreviewScene::GetGravityScale() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074671"></a>

## IPersonaPreviewScene::GetSelectedActor

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 261 · prototype

```
AActor * IPersonaPreviewScene::GetSelectedActor() const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074672"></a>

## IPersonaPreviewScene::GetSelectedSocket

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 264 · prototype

```
FSelectedSocketInfo IPersonaPreviewScene::GetSelectedSocket() const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074673"></a>

## IPersonaPreviewScene::GetSelectedBoneIndex

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 267 · prototype

```
int32 IPersonaPreviewScene::GetSelectedBoneIndex() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074674"></a>

## IPersonaPreviewScene::TogglePlayback

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 270 · prototype

```
void IPersonaPreviewScene::TogglePlayback()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074675"></a>

## IPersonaPreviewScene::GetActor

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 273 · prototype

```
AActor * IPersonaPreviewScene::GetActor() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074676"></a>

## IPersonaPreviewScene::SetActor

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 276 · prototype

```
void IPersonaPreviewScene::SetActor(AActor * InActor)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074677"></a>

## IPersonaPreviewScene::AllowMeshHitProxies

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 279 · prototype

```
bool IPersonaPreviewScene::AllowMeshHitProxies() const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074678"></a>

## IPersonaPreviewScene::SetAllowMeshHitProxies

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 282 · prototype

```
void IPersonaPreviewScene::SetAllowMeshHitProxies(bool bState)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074679"></a>

## IPersonaPreviewScene::RegisterOnSelectedLODChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 285 · prototype

```
void IPersonaPreviewScene::RegisterOnSelectedLODChanged(const FOnSelectedLODChanged & Delegate)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074680"></a>

## IPersonaPreviewScene::UnRegisterOnSelectedLODChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 287 · prototype

```
void IPersonaPreviewScene::UnRegisterOnSelectedLODChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074681"></a>

## IPersonaPreviewScene::BroadcastOnSelectedLODChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 289 · prototype

```
void IPersonaPreviewScene::BroadcastOnSelectedLODChanged()
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074682"></a>

## IPersonaPreviewScene::RegisterOnCameraOverrideChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 292 · prototype

```
void IPersonaPreviewScene::RegisterOnCameraOverrideChanged(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074683"></a>

## IPersonaPreviewScene::UnregisterOnCameraOverrideChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 295 · prototype

```
void IPersonaPreviewScene::UnregisterOnCameraOverrideChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074684"></a>

## IPersonaPreviewScene::SetCameraOverride

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 298 · prototype

```
void IPersonaPreviewScene::SetCameraOverride(TSharedPtr<FEditorCameraController> NewCamera)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074685"></a>

## IPersonaPreviewScene::GetCurrentCameraOverride

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 301 · prototype

```
TSharedPtr<FEditorCameraController> IPersonaPreviewScene::GetCurrentCameraOverride() const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074686"></a>

## IPersonaPreviewScene::RegisterOnPreTick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 304 · prototype

```
void IPersonaPreviewScene::RegisterOnPreTick(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074687"></a>

## IPersonaPreviewScene::UnregisterOnPreTick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 307 · prototype

```
void IPersonaPreviewScene::UnregisterOnPreTick(FDelegateUserObject Thing)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074688"></a>

## IPersonaPreviewScene::RegisterOnPostTick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 310 · prototype

```
void IPersonaPreviewScene::RegisterOnPostTick(const FSimpleDelegate & Delegate)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074689"></a>

## IPersonaPreviewScene::UnregisterOnPostTick

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 313 · prototype

```
void IPersonaPreviewScene::UnregisterOnPostTick(FDelegateUserObject Thing)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074690"></a>

## IPersonaPreviewScene::SetRemoveAttachedComponentFilter

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 316 · prototype

```
void IPersonaPreviewScene::SetRemoveAttachedComponentFilter(const FOnRemoveAttachedComponentFilter & Delegate)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074691"></a>

## IPersonaPreviewScene::ClearRemoveAttachedComponentFilter

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 317 · prototype

```
void IPersonaPreviewScene::ClearRemoveAttachedComponentFilter()
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074692"></a>

## IPersonaPreviewScene::FlagTickable

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 320 · prototype

```
void IPersonaPreviewScene::FlagTickable()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074693"></a>

## IPersonaPreviewScene::HandleSkeletonTreeSelectionChanged

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 322 · prototype

```
void IPersonaPreviewScene::HandleSkeletonTreeSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074694"></a>

## IPersonaPreviewScene::SetEditableSkeleton

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 327 · prototype

```
void IPersonaPreviewScene::SetEditableSkeleton(TSharedPtr<IEditableSkeleton> InEditableSkeleton)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074695"></a>

## IPersonaPreviewScene::SetCustomAnimationSpeed

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 330 · prototype

```
void IPersonaPreviewScene::SetCustomAnimationSpeed(float InAnimationSpeed)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074696"></a>

## IPersonaPreviewScene::GetCustomAnimationSpeed

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 333 · prototype

```
float IPersonaPreviewScene::GetCustomAnimationSpeed() const
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074697"></a>

## IPersonaPreviewScene::GetAnimationPlaybackSpeedMode

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 336 · prototype

```
EAnimationPlaybackSpeeds::Type IPersonaPreviewScene::GetAnimationPlaybackSpeedMode() const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074698"></a>

## IPersonaPreviewScene::SetAnimationPlaybackSpeedMode

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 339 · prototype

```
void IPersonaPreviewScene::SetAnimationPlaybackSpeedMode(EAnimationPlaybackSpeeds::Type InMode)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074699"></a>

## IPersonaPreviewScene::IsPlaybackSpeedSelected

Source/Editor/Persona/Public/IPersonaPreviewScene.h, строка 342 · prototype

```
bool IPersonaPreviewScene::IsPlaybackSpeedSelected(int32 InPlaybackSpeedMode) const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074700"></a>

## IPersonaToolkit::~IPersonaToolkit

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 24 · prototype

```
IPersonaToolkit::~IPersonaToolkit()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1074701"></a>

## IPersonaToolkit::GetSkeleton

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 27 · prototype

```
USkeleton * IPersonaToolkit::GetSkeleton() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074702"></a>

## IPersonaToolkit::GetEditableSkeleton

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 30 · prototype

```
TSharedPtr<IEditableSkeleton> IPersonaToolkit::GetEditableSkeleton() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074703"></a>

## IPersonaToolkit::GetPreviewMeshComponent

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 33 · prototype

```
UDebugSkelMeshComponent * IPersonaToolkit::GetPreviewMeshComponent() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074704"></a>

## IPersonaToolkit::GetMesh

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 36 · prototype

```
USkeletalMesh * IPersonaToolkit::GetMesh() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074705"></a>

## IPersonaToolkit::SetMesh

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 39 · prototype

```
void IPersonaToolkit::SetMesh(USkeletalMesh * InSkeletalMesh)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074706"></a>

## IPersonaToolkit::GetAnimBlueprint

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 42 · prototype

```
UAnimBlueprint * IPersonaToolkit::GetAnimBlueprint() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074707"></a>

## IPersonaToolkit::GetAnimationAsset

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 45 · prototype

```
UAnimationAsset * IPersonaToolkit::GetAnimationAsset() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074708"></a>

## IPersonaToolkit::SetAnimationAsset

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 48 · prototype

```
void IPersonaToolkit::SetAnimationAsset(UAnimationAsset * InAnimationAsset)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074709"></a>

## IPersonaToolkit::GetPreviewScene

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 51 · prototype

```
TSharedRef<IPersonaPreviewScene> IPersonaToolkit::GetPreviewScene() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074710"></a>

## IPersonaToolkit::GetPreviewMesh

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 58 · prototype

```
USkeletalMesh * IPersonaToolkit::GetPreviewMesh() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074711"></a>

## IPersonaToolkit::SetPreviewMesh

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 67 · prototype

```
void IPersonaToolkit::SetPreviewMesh(USkeletalMesh * InSkeletalMesh,bool bSetPreviewMeshInAsset=true)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074712"></a>

## IPersonaToolkit::SetPreviewAnimationBlueprint

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 70 · prototype

```
void IPersonaToolkit::SetPreviewAnimationBlueprint(UAnimBlueprint * InAnimBlueprint)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074713"></a>

## IPersonaToolkit::GetPreviewAnimationBlueprint

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 73 · prototype

```
UAnimBlueprint * IPersonaToolkit::GetPreviewAnimationBlueprint() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074714"></a>

## IPersonaToolkit::GetCustomData

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 76 · function

```
int32 IPersonaToolkit::GetCustomData(const int32 Key) const
```

AST · строки 76–76

```
76 Возвращает INDEX_NONE
```

<a id="sym-1074715"></a>

## IPersonaToolkit::SetCustomData

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 84 · function

```
void IPersonaToolkit::SetCustomData(const int32 Key,const int32 CustomData)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1074716"></a>

## IPersonaToolkit::CustomizeSceneSettings

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 87 · function

```
void IPersonaToolkit::CustomizeSceneSettings(IDetailLayoutBuilder & DetailBuilder)
```

Границы Ctags · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1074717"></a>

## IPersonaToolkit::GetContext

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 90 · prototype

```
FName IPersonaToolkit::GetContext() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074718"></a>

## IPersonaToolkit::CanPreviewMeshUseDifferentSkeleton

Source/Editor/Persona/Public/IPersonaToolkit.h, строка 93 · prototype

```
bool IPersonaToolkit::CanPreviewMeshUseDifferentSkeleton() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074719"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Persona/Public/IPersonaViewport.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FPersonaViewportKeyDownDelegate,const FGeometry &,const FKeyEvent &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FPersonaViewportKeyDownDelegate,const FGeometry &,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1074720"></a>

## FPersonaViewportNotificationOptions::FPersonaViewportNotificationOptions

Source/Editor/Persona/Public/IPersonaViewport.h, строка 22 · prototype

```
FPersonaViewportNotificationOptions::FPersonaViewportNotificationOptions()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1074721"></a>

## FPersonaViewportNotificationOptions::FPersonaViewportNotificationOptions

Source/Editor/Persona/Public/IPersonaViewport.h, строка 25 · function

```
FPersonaViewportNotificationOptions::FPersonaViewportNotificationOptions(const TAttribute<EVisibility> InOnGetVisibility)
```

AST · строки 25–26

```
26 Инициализирует — :OnGetVisibility(InOnGetVisibility)
26 Пустое тело функции.
```

<a id="sym-1074722"></a>

## IPersonaViewport::SaveState

Source/Editor/Persona/Public/IPersonaViewport.h, строка 37 · prototype

```
TSharedRef<IPersonaViewportState> IPersonaViewport::SaveState() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074723"></a>

## IPersonaViewport::RestoreState

Source/Editor/Persona/Public/IPersonaViewport.h, строка 40 · prototype

```
void IPersonaViewport::RestoreState(TSharedRef<IPersonaViewportState> InState)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074724"></a>

## IPersonaViewport::GetViewportClient

Source/Editor/Persona/Public/IPersonaViewport.h, строка 43 · prototype

```
FEditorViewportClient & IPersonaViewport::GetViewportClient() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074725"></a>

## IPersonaViewport::GetPinnedCommandList

Source/Editor/Persona/Public/IPersonaViewport.h, строка 46 · prototype

```
TSharedRef<IPinnedCommandList> IPersonaViewport::GetPinnedCommandList() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074726"></a>

## IPersonaViewport::AddNotification

Source/Editor/Persona/Public/IPersonaViewport.h, строка 56 · prototype

```
TWeakPtr<SWidget> IPersonaViewport::AddNotification(TAttribute<EMessageSeverity::Type> InSeverity,TAttribute<bool> InCanBeDismissed,const TSharedRef<SWidget> & InNotificationWidget,FPersonaViewportNotificationOptions InOptions)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074727"></a>

## IPersonaViewport::RemoveNotification

Source/Editor/Persona/Public/IPersonaViewport.h, строка 62 · prototype

```
void IPersonaViewport::RemoveNotification(const TWeakPtr<SWidget> & InContainingWidget)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074728"></a>

## IPersonaViewport::AddToolbarExtender

Source/Editor/Persona/Public/IPersonaViewport.h, строка 70 · function

```
void IPersonaViewport::AddToolbarExtender(FName MenuToExtend,FMenuExtensionDelegate MenuBuilderDelegate)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1074729"></a>

## IPersonaViewport::GetKeyDownDelegate

Source/Editor/Persona/Public/IPersonaViewport.h, строка 75 · prototype

```
FPersonaViewportKeyDownDelegate & IPersonaViewport::GetKeyDownDelegate()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074730"></a>

## IPersonaViewport::AddOverlayWidget

Source/Editor/Persona/Public/IPersonaViewport.h, строка 78 · prototype

```
void IPersonaViewport::AddOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074731"></a>

## IPersonaViewport::RemoveOverlayWidget

Source/Editor/Persona/Public/IPersonaViewport.h, строка 81 · prototype

```
void IPersonaViewport::RemoveOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074732"></a>

## IPhysicsAssetRenderInterface::GetModularFeatureName

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 16 · function

```
FName IPhysicsAssetRenderInterface::GetModularFeatureName()
```

AST · строки 16–20

```
18 Объявляет — static FName FeatureName = FName(TEXT("PhysicsAssetRenderInterface"));
19 Возвращает FeatureName
```

<a id="sym-1074733"></a>

## IPhysicsAssetRenderInterface::DebugDraw

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 22 · prototype

```
void IPhysicsAssetRenderInterface::DebugDraw(class USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,class FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074734"></a>

## IPhysicsAssetRenderInterface::DebugDrawBodies

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 23 · prototype

```
void IPhysicsAssetRenderInterface::DebugDrawBodies(class USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI,const FColor & PrimitiveColorOverride)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074735"></a>

## IPhysicsAssetRenderInterface::DebugDrawConstraints

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 24 · prototype

```
void IPhysicsAssetRenderInterface::DebugDrawConstraints(class USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074736"></a>

## IPhysicsAssetRenderInterface::SaveConfig

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 26 · prototype

```
void IPhysicsAssetRenderInterface::SaveConfig()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074737"></a>

## IPhysicsAssetRenderInterface::ToggleShowAllBodies

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 28 · prototype

```
void IPhysicsAssetRenderInterface::ToggleShowAllBodies(class UPhysicsAsset * const PhysicsAsset)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074738"></a>

## IPhysicsAssetRenderInterface::ToggleShowAllConstraints

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 29 · prototype

```
void IPhysicsAssetRenderInterface::ToggleShowAllConstraints(class UPhysicsAsset * const PhysicsAsset)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074739"></a>

## IPhysicsAssetRenderInterface::AreAnyBodiesHidden

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 30 · prototype

```
bool IPhysicsAssetRenderInterface::AreAnyBodiesHidden(class UPhysicsAsset * const PhysicsAsset)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074740"></a>

## IPhysicsAssetRenderInterface::AreAnyConstraintsHidden

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 31 · prototype

```
bool IPhysicsAssetRenderInterface::AreAnyConstraintsHidden(class UPhysicsAsset * const PhysicsAsset)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074741"></a>

## IPhysicsAssetRenderInterface::GetConstraintViewportManipulationFlags

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 33 · prototype

```
EConstraintTransformComponentFlags IPhysicsAssetRenderInterface::GetConstraintViewportManipulationFlags(class UPhysicsAsset * const PhysicsAsset)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074742"></a>

## IPhysicsAssetRenderInterface::IsDisplayingConstraintTransformComponentRelativeToDefault

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 34 · prototype

```
bool IPhysicsAssetRenderInterface::IsDisplayingConstraintTransformComponentRelativeToDefault(class UPhysicsAsset * const PhysicsAsset,const EConstraintTransformComponentFlags ComponentFlags)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074743"></a>

## IPhysicsAssetRenderInterface::SetDisplayConstraintTransformComponentRelativeToDefault

Source/Editor/Persona/Public/IPhysicsAssetRenderInterface.h, строка 35 · prototype

```
void IPhysicsAssetRenderInterface::SetDisplayConstraintTransformComponentRelativeToDefault(class UPhysicsAsset * const PhysicsAsset,const EConstraintTransformComponentFlags ComponentFlags,const bool bShouldDisplayRelativeToDefault)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1074744"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAttachToolkit,const TSharedRef<IToolkit> &)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAttachToolkit,const TSharedRef<IToolkit> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074745"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDetachToolkit,const TSharedRef<IToolkit> &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDetachToolkit,const TSharedRef<IToolkit> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074746"></a>

## FPersonaAssetEditorToolkit::CreateEditorModeManager

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 21 · prototype

```
UE_API void FPersonaAssetEditorToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069453)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1074747"></a>

## FPersonaAssetEditorToolkit::OnToolkitHostingStarted

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 24 · prototype

```
UE_API void FPersonaAssetEditorToolkit::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069456)

Комментарий исходника

```
IToolkitHost Interface
```

<a id="sym-1074748"></a>

## FPersonaAssetEditorToolkit::OnToolkitHostingFinished

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 25 · prototype

```
UE_API void FPersonaAssetEditorToolkit::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069457)

<a id="sym-1074749"></a>

## FPersonaAssetEditorToolkit::GetHostedToolkit

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 28 · function

```
TSharedPtr<IToolkit> FPersonaAssetEditorToolkit::GetHostedToolkit() const
```

AST · строки 28–28

```
28 Возвращает HostedToolkit
```

<a id="sym-1074750"></a>

## FPersonaAssetEditorToolkit::GetOnAttachToolkit

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 29 · function

```
FOnAttachToolkit & FPersonaAssetEditorToolkit::GetOnAttachToolkit()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnAttachToolkit
```

<a id="sym-1074751"></a>

## FPersonaAssetEditorToolkit::GetOnDetachToolkit

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 30 · function

```
FOnDetachToolkit & FPersonaAssetEditorToolkit::GetOnDetachToolkit()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnDetachToolkit
```

<a id="sym-1074752"></a>

## FPersonaAssetEditorToolkit::OnClose

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 32 · prototype

```
UE_API void FPersonaAssetEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069454)

<a id="sym-1074753"></a>

## FPersonaAssetEditorToolkit::OnEditorModeIdChanged

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 35 · prototype

```
UE_API void FPersonaAssetEditorToolkit::OnEditorModeIdChanged(const FEditorModeID & ModeChangedID,bool bIsEnteringMode)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069458)

<a id="sym-1074754"></a>

## FPersonaAssetEditorToolkit::RouteTreeSelectionToModeManager

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 37 · prototype

```
UE_API void FPersonaAssetEditorToolkit::RouteTreeSelectionToModeManager(const TConstArrayView<TSharedPtr<ISkeletonTreeItem>> & InItems)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069459)

<a id="sym-1074755"></a>

## FPersonaAssetEditorToolkit::OnSelectionSetChanged

Source/Editor/Persona/Public/PersonaAssetEditorToolkit.h, строка 40 · prototype

```
UE_API void FPersonaAssetEditorToolkit::OnSelectionSetChanged(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069455)

Комментарий исходника

```
Called when the editor's TypedElementSelectionSet changes. Override to update details views, etc.
```

<a id="sym-1074756"></a>

## FPersonaCommonCommands::RegisterCommands

Source/Editor/Persona/Public/PersonaCommonCommands.cpp, строка 11 · function

```
void FPersonaCommonCommands::RegisterCommands()
```

AST · строки 11–14

```
13 Вызывает UI_COMMAND(TogglePlay, "Play/Pause", "Play or pause the current animation", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::SpaceBar))
```

<a id="sym-1074757"></a>

## FPersonaCommonCommands::Get

Source/Editor/Persona/Public/PersonaCommonCommands.cpp, строка 16 · function

```
const FPersonaCommonCommands & FPersonaCommonCommands::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает TCommands<FPersonaCommonCommands>::Get()
```

<a id="sym-1074758"></a>

## FPersonaCommonCommands::FPersonaCommonCommands

Source/Editor/Persona/Public/PersonaCommonCommands.h, строка 19 · function

```
FPersonaCommonCommands::FPersonaCommonCommands()
```

AST · строки 19–22

```
20 Инициализирует — : TCommands<FPersonaCommonCommands>(TEXT("PersonaCommon"), NSLOCTEXT("Contexts", "PersonaCommon", "Persona Common"), NAME_None, FAppStyle::GetAppStyleSetName())
21 Пустое тело функции.
```

<a id="sym-1074759"></a>

## FPersonaCommonCommands::RegisterCommands

Source/Editor/Persona/Public/PersonaCommonCommands.h, строка 24 · prototype

```
void FPersonaCommonCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1075.md#sym-1074756)

<a id="sym-1074760"></a>

## FPersonaCommonCommands::Get

Source/Editor/Persona/Public/PersonaCommonCommands.h, строка 25 · prototype

```
FORCENOINLINE const FPersonaCommonCommands & FPersonaCommonCommands::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1074761"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectBlendProfile,class UBlendProfile *)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectBlendProfile,class UBlendProfile *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074762"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCreateViewport,TWeakPtr<class SAnimationEditorViewportTabBody>)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCreateViewport,TWeakPtr<class SAnimationEditorViewportTabBody>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074763"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnInvokeTab,const FTabId &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInvokeTab,const FTabId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074764"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectsSelected,const TArray<UObject * > &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectsSelected,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074765"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectSelected,UObject *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectSelected,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074766"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOpenNewAsset,UObject *)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOpenNewAsset,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074767"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaDelegates.h, строка 33 · prototype

```
DECLARE_DELEGATE_RetVal(UObject *,FOnGetAsset)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (UObject *,FOnGetAsset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074768"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/Persona/Public/PersonaDelegates.h, строка 36 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnEditCurves,UAnimSequenceBase *,const TArray<IAnimationEditor::FCurveEditInfo> &,const TSharedPtr<ITimeSliderController> &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEditCurves,UAnimSequenceBase *,const TArray<IAnimationEditor::FCurveEditInfo> &,const TSharedPtr<ITimeSliderController> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1074769"></a>

## DECLARE_DELEGATE

Source/Editor/Persona/Public/PersonaDelegates.h, строка 39 · prototype

```
DECLARE_DELEGATE(FOnBlendSpaceNavigateUp)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceNavigateUp). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1074770"></a>

## DECLARE_DELEGATE

Source/Editor/Persona/Public/PersonaDelegates.h, строка 42 · prototype

```
DECLARE_DELEGATE(FOnBlendSpaceNavigateDown)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceNavigateDown). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1074771"></a>

## DECLARE_DELEGATE

Source/Editor/Persona/Public/PersonaDelegates.h, строка 45 · prototype

```
DECLARE_DELEGATE(FOnBlendSpaceCanvasDoubleClicked)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceCanvasDoubleClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1074772"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBlendSpaceSampleDoubleClicked,int32)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceSampleDoubleClicked,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074773"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 51 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBlendSpaceSampleRemoved,const int32)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceSampleRemoved,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074774"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/Persona/Public/PersonaDelegates.h, строка 54 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(int32,FOnBlendSpaceSampleAdded,UAnimSequence *,const FVector &,bool)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnBlendSpaceSampleAdded,UAnimSequence *,const FVector &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1074775"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/Persona/Public/PersonaDelegates.h, строка 57 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnBlendSpaceSampleDuplicated,int32,const FVector &,bool)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceSampleDuplicated,int32,const FVector &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1074776"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaDelegates.h, строка 60 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnBlendSpaceSampleReplaced,const int32,UAnimSequence *)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendSpaceSampleReplaced,const int32,UAnimSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074777"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 63 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FName,FOnGetBlendSpaceSampleName,int32)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FOnGetBlendSpaceSampleName,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074778"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 66 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnExtendBlendSpaceSampleTooltip,int32)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnExtendBlendSpaceSampleTooltip,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074779"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 69 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetBlendSpacePreviewPosition,FVector)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetBlendSpacePreviewPosition,FVector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074780"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 72 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCurvePicked,const FName &)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCurvePicked,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074781"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 75 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsCurveNameMarkedForExclusion,const FName &)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsCurveNameMarkedForExclusion,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074782"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 78 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNotifyPicked,const FName &)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNotifyPicked,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074783"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 81 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCurvesPicked,const TConstArrayView<FName>)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCurvesPicked,const TConstArrayView<FName>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074784"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaDelegates.h, строка 84 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAttributesPicked,const TConstArrayView<FAnimationAttributeIdentifier>)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAttributesPicked,const TConstArrayView<FAnimationAttributeIdentifier>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074785"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 47 · prototype

```
DECLARE_DELEGATE_TwoParams(FIsRecordingActive,USkeletalMeshComponent *,bool &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FIsRecordingActive,USkeletalMeshComponent *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074786"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FRecord,USkeletalMeshComponent *)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FRecord,USkeletalMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074787"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 49 · prototype

```
DECLARE_DELEGATE_OneParam(FStopRecording,USkeletalMeshComponent *)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FStopRecording,USkeletalMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074788"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 50 · prototype

```
DECLARE_DELEGATE_TwoParams(FGetCurrentRecording,USkeletalMeshComponent *,class UAnimSequence * &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetCurrentRecording,USkeletalMeshComponent *,class UAnimSequence * &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074789"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 51 · prototype

```
DECLARE_DELEGATE_TwoParams(FGetCurrentRecordingTime,USkeletalMeshComponent *,float &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetCurrentRecordingTime,USkeletalMeshComponent *,float &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074790"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 52 · prototype

```
DECLARE_DELEGATE_TwoParams(FTickRecording,USkeletalMeshComponent *,float)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FTickRecording,USkeletalMeshComponent *,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074791"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 55 · prototype

```
DECLARE_DELEGATE_OneParam(FOnViewportCreated,const TSharedRef<class IPersonaViewport> &)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnViewportCreated,const TSharedRef<class IPersonaViewport> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074792"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 58 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDetailsCreated,const TSharedRef<IDetailsView> &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDetailsCreated,const TSharedRef<IDetailsView> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074793"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 61 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAnimationSequenceBrowserCreated,const TSharedRef<IAnimationSequenceBrowser> &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAnimationSequenceBrowserCreated,const TSharedRef<IAnimationSequenceBrowser> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074794"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 64 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreviewSceneCreated,const TSharedRef<IPersonaPreviewScene> &)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewSceneCreated,const TSharedRef<IPersonaPreviewScene> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074795"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreviewSceneSettingsCustomized,IDetailLayoutBuilder & DetailBuilder)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewSceneSettingsCustomized,IDetailLayoutBuilder & DetailBuilder). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074796"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 70 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRegisterTabs,FWorkflowAllowedTabSet &,TSharedPtr<FAssetEditorToolkit>)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterTabs,FWorkflowAllowedTabSet &,TSharedPtr<FAssetEditorToolkit>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074797"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 73 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074798"></a>

## FPersonaToolkitArgs::FPersonaToolkitArgs

Source/Editor/Persona/Public/PersonaModule.h, строка 98 · prototype

```
FPersonaToolkitArgs::FPersonaToolkitArgs()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1074799"></a>

## FAnimDocumentArgs::FAnimDocumentArgs

Source/Editor/Persona/Public/PersonaModule.h, строка 103 · function

```
FAnimDocumentArgs::FAnimDocumentArgs(const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class IPersonaToolkit> & InPersonaToolkit,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,FSimpleMulticastDelegate & InOnSectionsChanged)
```

AST · строки 103–108

```
104 Инициализирует — : PreviewScene(InPreviewScene) , PersonaToolkit(InPersonaToolkit) , EditableSkeleton(InEditableSkeleton) , OnSectionsChanged(InOnSectionsChanged)
108 Пустое тело функции.
```

<a id="sym-1074800"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 188 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FOnGetViewportText,EViewportCorner)
```

Явное объявление · строки 188–188

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetViewportText,EViewportCorner). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074801"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 190 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<bool>,FAnimationScrubPanel_IsRecordingActive)
```

Явное объявление · строки 190–190

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<bool>,FAnimationScrubPanel_IsRecordingActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074802"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 191 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<EVisibility>,FAnimationScrubPanel_GetRecordingVisibility)
```

Явное объявление · строки 191–191

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EVisibility>,FAnimationScrubPanel_GetRecordingVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074803"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 192 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FAnimationScrubPanel_StartRecording)
```

Явное объявление · строки 192–192

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimationScrubPanel_StartRecording). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074804"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 194 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<int32>,FAnimationScrubPanel_GetPlaybackMode)
```

Явное объявление · строки 194–194

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<int32>,FAnimationScrubPanel_GetPlaybackMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074805"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 195 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAnimationScrubPanel_SetPlaybackMode,int32)
```

Явное объявление · строки 195–195

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimationScrubPanel_SetPlaybackMode,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074806"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 196 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<float>,FAnimationScrubPanel_GetPlaybackTime)
```

Явное объявление · строки 196–196

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<float>,FAnimationScrubPanel_GetPlaybackTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074807"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 197 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FAnimationScrubPanel_SetPlaybackTime,float,bool)
```

Явное объявление · строки 197–197

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimationScrubPanel_SetPlaybackTime,float,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1074808"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 198 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FAnimationScrubPanel_StepForward)
```

Явное объявление · строки 198–198

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimationScrubPanel_StepForward). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074809"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 199 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FAnimationScrubPanel_StepBackward)
```

Явное объявление · строки 199–199

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimationScrubPanel_StepBackward). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074810"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 200 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<bool>,FAnimationScrubPanel_GetIsLooping)
```

Явное объявление · строки 200–200

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<bool>,FAnimationScrubPanel_GetIsLooping). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074811"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/PersonaModule.h, строка 201 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAnimationScrubPanel_SetIsLooping,bool)
```

Явное объявление · строки 201–201

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimationScrubPanel_SetIsLooping,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074812"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 202 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<FVector2f>,FAnimationScrubPanel_GetPlaybackTimeRange)
```

Явное объявление · строки 202–202

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FVector2f>,FAnimationScrubPanel_GetPlaybackTimeRange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074813"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/PersonaModule.h, строка 203 · prototype

```
DECLARE_DELEGATE_RetVal(TOptional<uint32>,FAnimationScrubPanel_GetNumberOfKeys)
```

Явное объявление · строки 203–203

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<uint32>,FAnimationScrubPanel_GetNumberOfKeys). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074814"></a>

## FPersonaViewportArgs::FPersonaViewportArgs

Source/Editor/Persona/Public/PersonaModule.h, строка 254 · function

```
FPersonaViewportArgs::FPersonaViewportArgs(const TSharedRef<class IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 254–266

```
255 Инициализирует — : PreviewScene(InPreviewScene) , ContextName(NAME_None) , bShowShowMenu(true) , bShowLODMenu(true) , bShowPlaySpeedMenu(true) , bShowTimeline(true) , bShowStats(true) , bAlwaysShowTransformToolbar(false) , bShowFloorOptions(true) , bShowTurnTable(true) , bShowPhysicsMenu(false)
266 Пустое тело функции.
```

<a id="sym-1074815"></a>

## FPersonaModule::StartupModule

Source/Editor/Persona/Public/PersonaModule.h, строка 340 · prototype

```
void FPersonaModule::StartupModule()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070232)

Комментарий исходника

```
Called right after the module's DLL has been loaded and the module object has been created
```

<a id="sym-1074816"></a>

## FPersonaModule::ShutdownModule

Source/Editor/Persona/Public/PersonaModule.h, строка 345 · prototype

```
void FPersonaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070233)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1074817"></a>

## FPersonaModule::CreatePersonaToolkit

Source/Editor/Persona/Public/PersonaModule.h, строка 348 · prototype

```
TSharedRef<IPersonaToolkit> FPersonaModule::CreatePersonaToolkit(UObject * InAsset,const FPersonaToolkitArgs & PersonaToolkitArgs,USkeleton * InSkeleton=nullptr) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070234)

Комментарий исходника

```
Create a re-usable toolkit that multiple asset editors that are concerned with USkeleton-related data can use
```

<a id="sym-1074818"></a>

## FPersonaModule::CreatePersonaToolkit

Source/Editor/Persona/Public/PersonaModule.h, строка 349 · prototype

```
TSharedRef<IPersonaToolkit> FPersonaModule::CreatePersonaToolkit(USkeleton * InSkeleton,const FPersonaToolkitArgs & PersonaToolkitArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070235)

<a id="sym-1074819"></a>

## FPersonaModule::CreatePersonaToolkit

Source/Editor/Persona/Public/PersonaModule.h, строка 350 · prototype

```
TSharedRef<IPersonaToolkit> FPersonaModule::CreatePersonaToolkit(UAnimationAsset * InAnimationAsset,const FPersonaToolkitArgs & PersonaToolkitArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070236)

<a id="sym-1074820"></a>

## FPersonaModule::CreatePersonaToolkit

Source/Editor/Persona/Public/PersonaModule.h, строка 351 · prototype

```
TSharedRef<IPersonaToolkit> FPersonaModule::CreatePersonaToolkit(USkeletalMesh * InSkeletalMesh,const FPersonaToolkitArgs & PersonaToolkitArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070237)

<a id="sym-1074821"></a>

## FPersonaModule::CreatePersonaToolkit

Source/Editor/Persona/Public/PersonaModule.h, строка 352 · prototype

```
TSharedRef<IPersonaToolkit> FPersonaModule::CreatePersonaToolkit(UAnimBlueprint * InAnimBlueprint,const FPersonaToolkitArgs & PersonaToolkitArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070238)

<a id="sym-1074822"></a>

## FPersonaModule::CreatePersonaToolkit

Source/Editor/Persona/Public/PersonaModule.h, строка 353 · prototype

```
TSharedRef<IPersonaToolkit> FPersonaModule::CreatePersonaToolkit(UPhysicsAsset * InPhysicsAsset,const FPersonaToolkitArgs & PersonaToolkitArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070239)

<a id="sym-1074823"></a>

## FPersonaModule::CreatePersonaAssetFamily

Source/Editor/Persona/Public/PersonaModule.h, строка 356 · prototype

```
TSharedRef<IAssetFamily> FPersonaModule::CreatePersonaAssetFamily(const UObject * InAsset) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070240)

Комментарий исходника

```
Create an asset family for the supplied persona asset
```

<a id="sym-1074824"></a>

## FPersonaModule::BroadcastAssetFamilyChange

Source/Editor/Persona/Public/PersonaModule.h, строка 359 · prototype

```
void FPersonaModule::BroadcastAssetFamilyChange() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070241)

Комментарий исходника

```
Broadcast event that all asset families need to change
```

<a id="sym-1074825"></a>

## FPersonaModule::RecordAssetOpened

Source/Editor/Persona/Public/PersonaModule.h, строка 362 · prototype

```
void FPersonaModule::RecordAssetOpened(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070242)

Комментарий исходника

```
Record that an asset was opened (forward to relevant asset families)
```

<a id="sym-1074826"></a>

## FPersonaModule::CreateAssetFamilyShortcutWidget

Source/Editor/Persona/Public/PersonaModule.h, строка 365 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateAssetFamilyShortcutWidget(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<class IAssetFamily> & InAssetFamily) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070243)

Комментарий исходника

```
Create a shortcut widget for an asset family
```

<a id="sym-1074827"></a>

## FPersonaModule::CreateDetailsTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 368 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateDetailsTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,FOnDetailsCreated InOnDetailsCreated) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070244)

Комментарий исходника

```
Create a details panel tab factory
```

<a id="sym-1074828"></a>

## FPersonaModule::CreatePersonaViewportTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 371 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreatePersonaViewportTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const FPersonaViewportArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070245)

Комментарий исходника

```
Create a persona viewport tab factory
```

<a id="sym-1074829"></a>

## FPersonaModule::RegisterPersonaViewportTabFactories

Source/Editor/Persona/Public/PersonaModule.h, строка 374 · prototype

```
void FPersonaModule::RegisterPersonaViewportTabFactories(FWorkflowAllowedTabSet & TabSet,const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const FPersonaViewportArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070246)

Комментарий исходника

```
Register 4 Persona viewport tab factories
```

<a id="sym-1074830"></a>

## FPersonaModule::CreateAnimNotifiesTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 377 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAnimNotifiesTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,FOnObjectsSelected InOnObjectsSelected) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070247)

Комментарий исходника

```
Create an anim notifies tab factory
```

<a id="sym-1074831"></a>

## FPersonaModule::CreateCurveViewerTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 380 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateCurveViewerTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedPtr<class IEditableSkeleton> & InEditableSkeleton,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected,bool bInReadOnlyCurveViewer=true) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070248)

Комментарий исходника

```
Create a skeleton curve viewer tab factory
```

<a id="sym-1074832"></a>

## FPersonaModule::CreateCurveMetadataEditorTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 383 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateCurveMetadataEditorTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,UObject * InMetadataHost,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070249)

Комментарий исходника

```
Create a skeleton curve metadata editor tab factory
```

<a id="sym-1074833"></a>

## FPersonaModule::CreateRetargetSourcesTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 386 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateRetargetSourcesTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,FSimpleMulticastDelegate & InOnPostUndo) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070250)

Комментарий исходника

```
Create a retarget sources tab factory
```

<a id="sym-1074834"></a>

## FPersonaModule::CreateAdvancedPreviewSceneTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 389 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAdvancedPreviewSceneTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070251)

Комментарий исходника

```
Create a tab factory used to configure preview scene settings
```

<a id="sym-1074835"></a>

## FPersonaModule::CreateAdvancedPreviewSceneTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 390 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAdvancedPreviewSceneTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const FPersonaAdvancedPreviewSceneTabSettings & DetailCustomizationSettings) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070252)

<a id="sym-1074836"></a>

## FPersonaModule::CreateAnimationAssetBrowserTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 393 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAnimationAssetBrowserTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FOnOpenNewAsset InOnOpenNewAsset,FOnAnimationSequenceBrowserCreated InOnAnimationSequenceBrowserCreated,bool bInShowHistory) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070253)

Комментарий исходника

```
Create a tab factory for the animation asset browser
```

<a id="sym-1074837"></a>

## FPersonaModule::CreateAssetDetailsTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 396 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAssetDetailsTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,FOnGetAsset InOnGetAsset,FOnDetailsCreated InOnDetailsCreated) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070254)

Комментарий исходника

```
Create a tab factory for editing a single object (like an animation asset)
```

<a id="sym-1074838"></a>

## FPersonaModule::CreateMorphTargetTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 399 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateMorphTargetTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FSimpleMulticastDelegate & OnPostUndo) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070255)

Комментарий исходника

```
Create a tab factory for previewing morph targets
```

<a id="sym-1074839"></a>

## FPersonaModule::CreateMorphTargetTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 402 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateMorphTargetTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,TSharedRef<IMorphTargetViewer> InViewerWidget) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070256)

Комментарий исходника

```
Create a tab factory for previewing morph targets
```

<a id="sym-1074840"></a>

## FPersonaModule::CreateDefaultMorphTargetViewerWidget

Source/Editor/Persona/Public/PersonaModule.h, строка 405 · prototype

```
TSharedRef<IMorphTargetViewer> FPersonaModule::CreateDefaultMorphTargetViewerWidget(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FSimpleMulticastDelegate & OnPostUndo) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070257)

Комментарий исходника

```
Create the default morph target viewer widget
```

<a id="sym-1074841"></a>

## FPersonaModule::CreateAnimBlueprintPreviewTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 408 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAnimBlueprintPreviewTabFactory(const TSharedRef<class FBlueprintEditor> & InBlueprintEditor,const TSharedRef<IPersonaPreviewScene> & InPreviewScene) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070258)

Комментарий исходника

```
Create a tab factory for editing anim blueprint preview & defaults
```

<a id="sym-1074842"></a>

## FPersonaModule::CreatePoseWatchTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 411 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreatePoseWatchTabFactory(const TSharedRef<class FBlueprintEditor> & InBlueprintEditor) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070259)

Комментарий исходника

```
Create a tab factory for the pose watch manager
```

<a id="sym-1074843"></a>

## FPersonaModule::CreateAnimBlueprintAssetOverridesTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 414 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAnimBlueprintAssetOverridesTabFactory(const TSharedRef<class FBlueprintEditor> & InBlueprintEditor,UAnimBlueprint * InAnimBlueprint,FSimpleMulticastDelegate & InOnPostUndo) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070260)

Комментарий исходника

```
Create a tab factory for editing anim blueprint parent overrides
```

<a id="sym-1074844"></a>

## FPersonaModule::CreateSkeletonSlotNamesTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 417 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateSkeletonSlotNamesTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,FOnObjectSelected InOnObjectSelected) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070261)

Комментарий исходника

```
Create a tab factory for editing slot names and groups
```

<a id="sym-1074845"></a>

## FPersonaModule::CreatePersonaToolboxTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 420 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreatePersonaToolboxTabFactory(const TSharedRef<class FPersonaAssetEditorToolkit> & InHostingApp) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070263)

Комментарий исходника

```
Create a toolbox tab factory
```

<a id="sym-1074846"></a>

## FPersonaModule::CreateAttributeViewerTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 423 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAttributeViewerTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070264)

Комментарий исходника

```
Create a attributes viewer tab factory
```

<a id="sym-1074847"></a>

## FPersonaModule::CreateBlendSpacePreviewWidget

Source/Editor/Persona/Public/PersonaModule.h, строка 426 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateBlendSpacePreviewWidget(const FBlendSpacePreviewArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070262)

Комментарий исходника

```
Create a widget to preview a blendspace
```

<a id="sym-1074848"></a>

## FPersonaModule::CreateBlendSpaceEditWidget

Source/Editor/Persona/Public/PersonaModule.h, строка 429 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateBlendSpaceEditWidget(UBlendSpace * InBlendSpace,const FBlendSpaceEditorArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070313)

Комментарий исходника

```
Create a widget to edit a blendspace
```

<a id="sym-1074849"></a>

## FPersonaModule::CreateAnimMontageSectionsTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 432 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAnimMontageSectionsTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FSimpleMulticastDelegate & InOnSectionsChanged) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070265)

Комментарий исходника

```
Create a tab factory for editing montage sections
```

<a id="sym-1074850"></a>

## FPersonaModule::CreateAnimAssetFindReplaceTabFactory

Source/Editor/Persona/Public/PersonaModule.h, строка 435 · prototype

```
TSharedRef<FWorkflowTabFactory> FPersonaModule::CreateAnimAssetFindReplaceTabFactory(const TSharedRef<FWorkflowCentricApplication> & InHostingApp,const FAnimAssetFindReplaceConfig & InConfig) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070266)

Комментарий исходника

```
Create a tab factory for finding and replacing in anim data
```

<a id="sym-1074851"></a>

## FPersonaModule::CreateFindReplaceWidget

Source/Editor/Persona/Public/PersonaModule.h, строка 438 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateFindReplaceWidget(const FAnimAssetFindReplaceConfig & InConfig) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070267)

Комментарий исходника

```
Create a widget for finding and replacing in anim data
```

<a id="sym-1074852"></a>

## FPersonaModule::CreateEditorWidgetForAnimDocument

Source/Editor/Persona/Public/PersonaModule.h, строка 441 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateEditorWidgetForAnimDocument(const TSharedRef<IAnimationEditor> & InHostingApp,UObject * InAnimAsset,const FAnimDocumentArgs & InArgs,FString & OutDocumentLink)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070268)

Комментарий исходника

```
Create a widget that acts as a document for an animation asset
```

<a id="sym-1074853"></a>

## FPersonaModule::CreateCurveWidgetForAnimDocument

Source/Editor/Persona/Public/PersonaModule.h, строка 444 · prototype

```
TSharedRef<IAnimSequenceCurveEditor> FPersonaModule::CreateCurveWidgetForAnimDocument(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,UAnimSequenceBase * InAnimSequence,const TSharedPtr<ITimeSliderController> & InExternalTimeSliderController,const TSharedPtr<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070270)

Комментарий исходника

```
Create a widget that acts as a curve document for an animation asset
```

<a id="sym-1074854"></a>

## FPersonaModule::CustomizeMeshDetails

Source/Editor/Persona/Public/PersonaModule.h, строка 447 · prototype

```
void FPersonaModule::CustomizeMeshDetails(const TSharedRef<IDetailsView> & InDetailsView,const TSharedRef<IPersonaToolkit> & InPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070271)

Комментарий исходника

```
Customize a skeletal mesh details panel
```

<a id="sym-1074855"></a>

## FPersonaModule::GetMenuExtensibilityManager

Source/Editor/Persona/Public/PersonaModule.h, строка 450 · function

```
TSharedPtr<FExtensibilityManager> FPersonaModule::GetMenuExtensibilityManager()
```

AST · строки 450–450

```
450 Возвращает MenuExtensibilityManager
```

<a id="sym-1074856"></a>

## FPersonaModule::GetToolBarExtensibilityManager

Source/Editor/Persona/Public/PersonaModule.h, строка 451 · function

```
TSharedPtr<FExtensibilityManager> FPersonaModule::GetToolBarExtensibilityManager()
```

AST · строки 451–451

```
451 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1074857"></a>

## FPersonaModule::ImportNewAsset

Source/Editor/Persona/Public/PersonaModule.h, строка 454 · prototype

```
void FPersonaModule::ImportNewAsset(USkeleton * InSkeleton,EFBXImportType DefaultImportType)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070272)

Комментарий исходника

```
Import a new asset using the supplied skeleton
```

<a id="sym-1074858"></a>

## FPersonaModule::TestSkeletonCurveMetaDataForUse

Source/Editor/Persona/Public/PersonaModule.h, строка 457 · prototype

```
void FPersonaModule::TestSkeletonCurveMetaDataForUse(const TSharedRef<IEditableSkeleton> & InEditableSkeleton) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070274)

Комментарий исходника

```
Check all animations & skeletal meshes for curve metadata usage
```

<a id="sym-1074859"></a>

## FPersonaModule::ApplyCompression

Source/Editor/Persona/Public/PersonaModule.h, строка 460 · prototype

```
void FPersonaModule::ApplyCompression(TArray<TWeakObjectPtr<class UAnimSequence>> & AnimSequences,bool bPickBoneSettingsOverride)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070275)

Комментарий исходника

```
Apply Compression to list of animations and optionally asks to pick an overrides to the bone compression settings
```

<a id="sym-1074860"></a>

## FPersonaModule::ExportToFBX

Source/Editor/Persona/Public/PersonaModule.h, строка 463 · prototype

```
bool FPersonaModule::ExportToFBX(TArray<TWeakObjectPtr<class UAnimSequence>> & AnimSequences,USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070276)

Комментарий исходника

```
Export to FBX files of the list of animations
```

<a id="sym-1074861"></a>

## FPersonaModule::AddLoopingInterpolation

Source/Editor/Persona/Public/PersonaModule.h, строка 466 · prototype

```
void FPersonaModule::AddLoopingInterpolation(TArray<TWeakObjectPtr<class UAnimSequence>> & AnimSequences)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070277)

Комментарий исходника

```
Add looping interpolation to the list of animations
```

<a id="sym-1074862"></a>

## FPersonaModule::CustomizeSlotNodeDetails

Source/Editor/Persona/Public/PersonaModule.h, строка 469 · function

```
void FPersonaModule::CustomizeSlotNodeDetails(const TSharedRef<class IDetailsView> & InDetailsView,FOnInvokeTab InOnInvokeTab)
```

Передаёт управление CustomizeBlueprintEditorDetails с аргументами InDetailsView, InOnInvokeTab. Сам вызов записан как отдельная инструкция.

AST · строки 469–469

```
469 Вызывает CustomizeBlueprintEditorDetails(InDetailsView, InOnInvokeTab)
```

<a id="sym-1074863"></a>

## FPersonaModule::CustomizeBlueprintEditorDetails

Source/Editor/Persona/Public/PersonaModule.h, строка 472 · prototype

```
void FPersonaModule::CustomizeBlueprintEditorDetails(const TSharedRef<class IDetailsView> & InDetailsView,FOnInvokeTab InOnInvokeTab)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070278)

Комментарий исходника

```
Customize the details of a slot node for the specified details view
```

<a id="sym-1074864"></a>

## FPersonaModule::CreatePersonaEditorModeManager

Source/Editor/Persona/Public/PersonaModule.h, строка 475 · prototype

```
class:IPersonaEditorModeManager * FPersonaModule::CreatePersonaEditorModeManager()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070279)

Комментарий исходника

```
Create a Persona editor mode manager. Should be destroyed using plain ol' delete. Note: Only FPersonaEditMode-derived modes should be used with this manager!
```

<a id="sym-1074865"></a>

## FPersonaModule::OnIsRecordingActive

Source/Editor/Persona/Public/PersonaModule.h, строка 478 · function

```
FIsRecordingActive & FPersonaModule::OnIsRecordingActive()
```

Границы Ctags · строки 478–478

```
478 Возвращает IsRecordingActiveDelegate
```

<a id="sym-1074866"></a>

## FPersonaModule::OnRecord

Source/Editor/Persona/Public/PersonaModule.h, строка 481 · function

```
FRecord & FPersonaModule::OnRecord()
```

Границы Ctags · строки 481–481

```
481 Возвращает RecordDelegate
```

<a id="sym-1074867"></a>

## FPersonaModule::OnStopRecording

Source/Editor/Persona/Public/PersonaModule.h, строка 484 · function

```
FStopRecording & FPersonaModule::OnStopRecording()
```

Границы Ctags · строки 484–484

```
484 Возвращает StopRecordingDelegate
```

<a id="sym-1074868"></a>

## FPersonaModule::OnGetCurrentRecording

Source/Editor/Persona/Public/PersonaModule.h, строка 487 · function

```
FGetCurrentRecording & FPersonaModule::OnGetCurrentRecording()
```

Границы Ctags · строки 487–487

```
487 Возвращает GetCurrentRecordingDelegate
```

<a id="sym-1074869"></a>

## FPersonaModule::OnGetCurrentRecordingTime

Source/Editor/Persona/Public/PersonaModule.h, строка 490 · function

```
FGetCurrentRecordingTime & FPersonaModule::OnGetCurrentRecordingTime()
```

Границы Ctags · строки 490–490

```
490 Возвращает GetCurrentRecordingTimeDelegate
```

<a id="sym-1074870"></a>

## FPersonaModule::OnPreviewSceneCreated

Source/Editor/Persona/Public/PersonaModule.h, строка 493 · function

```
FOnPreviewSceneCreated & FPersonaModule::OnPreviewSceneCreated()
```

Границы Ctags · строки 493–493

```
493 Возвращает OnPreviewSceneCreatedDelegate
```

<a id="sym-1074871"></a>

## FPersonaModule::DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Public/PersonaModule.h, строка 496 · prototype

```
FPersonaModule::DECLARE_DELEGATE_TwoParams(FOnCustomizeMeshDetails,IDetailLayoutBuilder & DetailLayout,TWeakObjectPtr<USkeletalMesh> SkeletalMesh)
```

Явное объявление · строки 496–496

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomizeMeshDetails,IDetailLayoutBuilder & DetailLayout,TWeakObjectPtr<USkeletalMesh> SkeletalMesh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1074872"></a>

## FPersonaModule::GetCustomizeMeshDetailsDelegates

Source/Editor/Persona/Public/PersonaModule.h, строка 497 · function

```
TArray<FOnCustomizeMeshDetails> & FPersonaModule::GetCustomizeMeshDetailsDelegates()
```

Границы Ctags · строки 497–497

```
497 Возвращает CustomizeMeshDetailLayoutDelegates
```

<a id="sym-1074873"></a>

## FPersonaModule::FCommonToolMenuExtensionArgs::FCommonToolMenuExtensionArgs

Source/Editor/Persona/Public/PersonaModule.h, строка 502 · function

```
FPersonaModule::FCommonToolMenuExtensionArgs::FCommonToolMenuExtensionArgs()
```

AST · строки 502–507

```
503 Инициализирует — : bPreviewMesh(true) , bPreviewAnimation(true) , bReferencePose(false) , bCreateAsset(true)
507 Пустое тело функции.
```

<a id="sym-1074874"></a>

## FPersonaModule::AddCommonMenuExtensions

Source/Editor/Persona/Public/PersonaModule.h, строка 525 · prototype

```
void FPersonaModule::AddCommonMenuExtensions(UToolMenu * InToolMenu,const FCommonToolMenuExtensionArgs & InArgs=FCommonToolMenuExtensionArgs ())
```

[Разбор связанной реализации](symbols-1071.md#sym-1070300)

Комментарий исходника

```
Add common menu extensions
```

<a id="sym-1074875"></a>

## FPersonaModule::AddCommonToolbarExtensions

Source/Editor/Persona/Public/PersonaModule.h, строка 528 · prototype

```
void FPersonaModule::AddCommonToolbarExtensions(UToolMenu * InToolMenu,const FCommonToolMenuExtensionArgs & InArgs=FCommonToolMenuExtensionArgs ())
```

[Разбор связанной реализации](symbols-1071.md#sym-1070301)

Комментарий исходника

```
Add common toolbar extensions
```

<a id="sym-1074876"></a>

## FPersonaModule::AddCommonToolbarExtensions

Source/Editor/Persona/Public/PersonaModule.h, строка 531 · prototype

```
void FPersonaModule::AddCommonToolbarExtensions(FToolBarBuilder & InToolbarBuilder,TSharedRef<IPersonaToolkit> PersonaToolkit,const FCommonToolbarExtensionArgs & InArgs=FCommonToolbarExtensionArgs ())
```

[Разбор связанной реализации](symbols-1071.md#sym-1070289)

Комментарий исходника

```
Add common toobar extensions (legacy support) - DEPRECATED
```

<a id="sym-1074877"></a>

## FPersonaModule::OnRegisterLayoutExtensions

Source/Editor/Persona/Public/PersonaModule.h, строка 534 · function

```
FOnRegisterLayoutExtensions & FPersonaModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 534–534

```
534 Возвращает OnRegisterLayoutExtensionsDelegate
```

<a id="sym-1074878"></a>

## FPersonaModule::OnRegisterTabs

Source/Editor/Persona/Public/PersonaModule.h, строка 537 · function

```
FOnRegisterTabs & FPersonaModule::OnRegisterTabs()
```

Границы Ctags · строки 537–537

```
537 Возвращает OnRegisterTabsDelegate
```

<a id="sym-1074879"></a>

## FPersonaModule::CreateMultiCurvePicker

Source/Editor/Persona/Public/PersonaModule.h, строка 540 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateMultiCurvePicker(const USkeleton * InSkeleton,FOnCurvesPicked InOnCurvesPicked,FIsCurveNameMarkedForExclusion InIsCurveNameMarkedForExclusion=FIsCurveNameMarkedForExclusion ())
```

[Разбор связанной реализации](symbols-1071.md#sym-1070290)

Комментарий исходника

```
Create a widget that can choose multiple curve names. Derives available names from the asset registry list of assets that use the specified skeleton.
```

<a id="sym-1074880"></a>

## FPersonaModule::CreateCurvePicker

Source/Editor/Persona/Public/PersonaModule.h, строка 543 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateCurvePicker(const USkeleton * InSkeleton,FOnCurvePicked InOnCurvePicked,FIsCurveNameMarkedForExclusion InIsCurveNameMarkedForExclusion=FIsCurveNameMarkedForExclusion ())
```

[Разбор связанной реализации](symbols-1071.md#sym-1070291)

Комментарий исходника

```
Create a widget that can choose a curve name. Derives available names from the asset registry list of assets that use the specified skeleton.
```

<a id="sym-1074881"></a>

## FPersonaModule::CreateAttributePicker

Source/Editor/Persona/Public/PersonaModule.h, строка 546 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateAttributePicker(const TObjectPtr<const USkeleton> InSkeleton,FOnAttributesPicked InOnAttributesPicked,const bool bEnableMultiSelect,const bool bCanShowOtherSkeletonAttributes)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070293)

Комментарий исходника

```
Create a widget that can choose an attribute. Derives available attributes from the asset registry list of assets that use the specified skeleton.
```

<a id="sym-1074882"></a>

## FPersonaModule::CreateSkeletonNotifyPicker

Source/Editor/Persona/Public/PersonaModule.h, строка 553 · prototype

```
TSharedRef<SWidget> FPersonaModule::CreateSkeletonNotifyPicker(FOnNotifyPicked InOnNotifyPicked,TSharedPtr<IEditableSkeleton> InEditableSkeleton=nullptr,TSharedPtr<FAssetEditorToolkit> InHostingApp=nullptr,bool bInShowSyncMarkers=false,bool bInShowNotifies=true,bool bInShowCompatibleSkeletonAssets=true,bool bInShowOtherAssets=true)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070294)

Комментарий исходника

```
Create a widget that can choose a notify name. @see SSkeletonAnimNotifies.
```

<a id="sym-1074883"></a>

## FPersonaModule::RegisterNotifyHostAsset

Source/Editor/Persona/Public/PersonaModule.h, строка 568 · prototype

```
void FPersonaModule::RegisterNotifyHostAsset(const FTopLevelAssetPath & InAssetClassPath,const FNotifyHostAssetParameters & InParameters)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070295)

Комментарий исходника

```
Register an asset type that can contain named anim notifies
```

<a id="sym-1074884"></a>

## FPersonaModule::UnregisterNotifyHostAsset

Source/Editor/Persona/Public/PersonaModule.h, строка 571 · prototype

```
void FPersonaModule::UnregisterNotifyHostAsset(const FTopLevelAssetPath & InAssetClassPath)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070296)

Комментарий исходника

```
Unregister an asset type that can contain named anim notifies
```

<a id="sym-1074885"></a>

## FPersonaModule::FindNotifyHostAsset

Source/Editor/Persona/Public/PersonaModule.h, строка 574 · prototype

```
const FNotifyHostAssetParameters * FPersonaModule::FindNotifyHostAsset(UObject * InAsset)
```

Комментарий исходника

```
Find registered notify host parameters by asset class
```

<a id="sym-1074886"></a>

## FPersonaModule::GetAllNotifyHostAssetClassPaths

Source/Editor/Persona/Public/PersonaModule.h, строка 577 · prototype

```
TArray<FTopLevelAssetPath> FPersonaModule::GetAllNotifyHostAssetClassPaths() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070298)

Комментарий исходника

```
Get all the registered notify host class paths
```

<a id="sym-1074887"></a>

## FPersonaModule::GetNotifyHostAssetVersion

Source/Editor/Persona/Public/PersonaModule.h, строка 580 · prototype

```
uint32 FPersonaModule::GetNotifyHostAssetVersion() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070299)

Комментарий исходника

```
Get the version information for the notify host asset registry
```

<a id="sym-1074888"></a>

## FPersonaModule::RegisterBlendProfilePickerExtender

Source/Editor/Persona/Public/PersonaModule.h, строка 584 · prototype

```
void FPersonaModule::RegisterBlendProfilePickerExtender(TSharedPtr<IBlendProfilePickerExtender> Extender)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070319)

Комментарий исходника

```
Register a new blend provider in the editor picker for FBlendProfileInterfaceWrapper
```

<a id="sym-1074889"></a>

## FPersonaModule::UnregisterBlendProfilePickerExtender

Source/Editor/Persona/Public/PersonaModule.h, строка 586 · prototype

```
void FPersonaModule::UnregisterBlendProfilePickerExtender(const FName ExtenderId)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070320)

<a id="sym-1074890"></a>

## FPersonaModule::GetCustomBlendProfiles

Source/Editor/Persona/Public/PersonaModule.h, строка 588 · prototype

```
const TArray<TSharedPtr<IBlendProfilePickerExtender>> & FPersonaModule::GetCustomBlendProfiles() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070322)

<a id="sym-1074891"></a>

## FPersonaModule::HandleNewAnimNotifyBlueprintCreated

Source/Editor/Persona/Public/PersonaModule.h, строка 594 · prototype

```
void FPersonaModule::HandleNewAnimNotifyBlueprintCreated(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070311)

Комментарий исходника

```
When a new anim notify blueprint is created, this will handle post creation work such as adding non-event default nodes
```

<a id="sym-1074892"></a>

## FPersonaModule::HandleNewAnimNotifyStateBlueprintCreated

Source/Editor/Persona/Public/PersonaModule.h, строка 597 · prototype

```
void FPersonaModule::HandleNewAnimNotifyStateBlueprintCreated(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070312)

Комментарий исходника

```
When a new anim notify state blueprint is created, this will handle post creation work such as adding non-event default nodes
```

<a id="sym-1074893"></a>

## FPersonaModule::GenerateCreateAssetMenu

Source/Editor/Persona/Public/PersonaModule.h, строка 609 · prototype

```
TSharedRef<SWidget> FPersonaModule::GenerateCreateAssetMenu(TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070302)

<a id="sym-1074894"></a>

## FPersonaModule::FillCreateAnimationMenu

Source/Editor/Persona/Public/PersonaModule.h, строка 611 · prototype

```
void FPersonaModule::FillCreateAnimationMenu(FMenuBuilder & MenuBuilder,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070303)

<a id="sym-1074895"></a>

## FPersonaModule::FillCreateAnimationFromCurrentAnimationMenu

Source/Editor/Persona/Public/PersonaModule.h, строка 613 · prototype

```
void FPersonaModule::FillCreateAnimationFromCurrentAnimationMenu(FMenuBuilder & MenuBuilder,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070304)

<a id="sym-1074896"></a>

## FPersonaModule::FillCreatePoseAssetMenu

Source/Editor/Persona/Public/PersonaModule.h, строка 615 · prototype

```
void FPersonaModule::FillCreatePoseAssetMenu(FMenuBuilder & MenuBuilder,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070305)

<a id="sym-1074897"></a>

## FPersonaModule::FillInsertPoseMenu

Source/Editor/Persona/Public/PersonaModule.h, строка 617 · prototype

```
void FPersonaModule::FillInsertPoseMenu(FMenuBuilder & MenuBuilder,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070306)

<a id="sym-1074898"></a>

## FPersonaModule::InsertCurrentPoseToAsset

Source/Editor/Persona/Public/PersonaModule.h, строка 619 · prototype

```
void FPersonaModule::InsertCurrentPoseToAsset(const FAssetData & NewPoseAssetData,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070307)

<a id="sym-1074899"></a>

## FPersonaModule::CreateAnimation

Source/Editor/Persona/Public/PersonaModule.h, строка 621 · prototype

```
bool FPersonaModule::CreateAnimation(const TArray<UObject * > NewAssets,const EPoseSourceOption Option,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070308)

<a id="sym-1074900"></a>

## FPersonaModule::CreatePoseAsset

Source/Editor/Persona/Public/PersonaModule.h, строка 623 · prototype

```
bool FPersonaModule::CreatePoseAsset(const TArray<UObject * > NewAssets,const EPoseSourceOption Option,TWeakPtr<IPersonaToolkit> InWeakPersonaToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070309)

<a id="sym-1074901"></a>

## FPersonaModule::HandleAssetCreated

Source/Editor/Persona/Public/PersonaModule.h, строка 625 · prototype

```
bool FPersonaModule::HandleAssetCreated(const TArray<UObject * > NewAssets)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070310)

<a id="sym-1074902"></a>

## FPersonaModule::RegisterToolMenuExtensions

Source/Editor/Persona/Public/PersonaModule.h, строка 627 · prototype

```
void FPersonaModule::RegisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070314)

<a id="sym-1074903"></a>

## UPersonaPreviewSceneController::InitializeView

Source/Editor/Persona/Public/PersonaPreviewSceneController.h, строка 25 · prototype

```
void UPersonaPreviewSceneController::InitializeView(UPersonaPreviewSceneDescription * SceneDescription,IPersonaPreviewScene * PreviewScene) const
```

Явное объявление · строки 25–25

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074904"></a>

## UPersonaPreviewSceneController::UninitializeView

Source/Editor/Persona/Public/PersonaPreviewSceneController.h, строка 27 · prototype

```
void UPersonaPreviewSceneController::UninitializeView(UPersonaPreviewSceneDescription * SceneDescription,IPersonaPreviewScene * PreviewScene) const
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1074905"></a>

## UPersonaPreviewSceneController::AddPreviewControllerPropertyToDetails

Source/Editor/Persona/Public/PersonaPreviewSceneController.h, строка 30 · prototype

```
UE_API IDetailPropertyRow * UPersonaPreviewSceneController::AddPreviewControllerPropertyToDetails(const TSharedRef<class IPersonaToolkit> & PersonaToolkit,IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & Category,const FProperty * Property,const EPropertyLocation::Type PropertyLocation)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070331)

Комментарий исходника

```
Called when populating the preview scene settings details panel to allow customization of the controllers properties
```

<a id="sym-1074906"></a>

## HPersonaBoneHitProxy::DECLARE_HIT_PROXY

Source/Editor/Persona/Public/PersonaSelectionProxies.h, строка 17 · prototype

```
HPersonaBoneHitProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1074907"></a>

## HPersonaBoneHitProxy::HPersonaBoneHitProxy

Source/Editor/Persona/Public/PersonaSelectionProxies.h, строка 22 · function

```
HPersonaBoneHitProxy::HPersonaBoneHitProxy(int32 InBoneIndex,FName InBoneName)
```

AST · строки 22–26

```
23 Инициализирует — : HHitProxy(HPP_Foreground) , BoneIndex(InBoneIndex) , BoneName(InBoneName)
26 Пустое тело функции.
```

<a id="sym-1074908"></a>

## HPersonaBoneHitProxy::GetMouseCursor

Source/Editor/Persona/Public/PersonaSelectionProxies.h, строка 29 · function

```
EMouseCursor::Type HPersonaBoneHitProxy::GetMouseCursor()
```

AST · строки 29–29

```
29 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1074909"></a>

## HPersonaSocketHitProxy::DECLARE_HIT_PROXY

Source/Editor/Persona/Public/PersonaSelectionProxies.h, строка 35 · prototype

```
HPersonaSocketHitProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1074910"></a>

## HPersonaSocketHitProxy::HPersonaSocketHitProxy

Source/Editor/Persona/Public/PersonaSelectionProxies.h, строка 39 · function

```
HPersonaSocketHitProxy::HPersonaSocketHitProxy(USkeletalMeshSocket * InSocket)
```

AST · строки 39–43

```
40 Инициализирует — : HHitProxy(HPP_Foreground)
42 Записывает в Socket значение InSocket
```

<a id="sym-1074911"></a>

## HPersonaSocketHitProxy::GetMouseCursor

Source/Editor/Persona/Public/PersonaSelectionProxies.h, строка 46 · function

```
EMouseCursor::Type HPersonaSocketHitProxy::GetMouseCursor()
```

AST · строки 46–46

```
46 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1074912"></a>

## FPersonaTabs::FPersonaTabs

Source/Editor/Persona/Public/PersonaTabs.h, строка 56 · function

```
FPersonaTabs::FPersonaTabs()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1074913"></a>

## UPersonaToolMenuContext::GetSkeleton

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 32 · prototype

```
UE_API USkeleton * UPersonaToolMenuContext::GetSkeleton() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070389)

Комментарий исходника

```
Get the skeleton that we are editing
```

<a id="sym-1074914"></a>

## UPersonaToolMenuContext::GetPreviewMeshComponent

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 36 · prototype

```
UE_API UDebugSkelMeshComponent * UPersonaToolMenuContext::GetPreviewMeshComponent() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070390)

Комментарий исходника

```
Get the preview component that we are using
```

<a id="sym-1074915"></a>

## UPersonaToolMenuContext::GetMesh

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 40 · prototype

```
UE_API USkeletalMesh * UPersonaToolMenuContext::GetMesh() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070391)

Комментарий исходника

```
Get the skeletal mesh that we are editing
```

<a id="sym-1074916"></a>

## UPersonaToolMenuContext::GetAnimBlueprint

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 44 · prototype

```
UE_API UAnimBlueprint * UPersonaToolMenuContext::GetAnimBlueprint() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070392)

Комментарий исходника

```
Get the anim blueprint that we are editing
```

<a id="sym-1074917"></a>

## UPersonaToolMenuContext::GetAnimationAsset

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 48 · prototype

```
UE_API UAnimationAsset * UPersonaToolMenuContext::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070393)

Комментарий исходника

```
Get the animation asset that we are editing
```

<a id="sym-1074918"></a>

## UPersonaToolMenuContext::SetToolkit

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 51 · prototype

```
UE_API void UPersonaToolMenuContext::SetToolkit(TSharedRef<IPersonaToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070394)

Комментарий исходника

```
Get the persona toolkit
```

<a id="sym-1074919"></a>

## UPersonaToolMenuContext::GetToolkit

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 54 · function

```
TWeakPtr<IPersonaToolkit> UPersonaToolMenuContext::GetToolkit() const
```

AST · строки 54–54

```
54 Возвращает WeakToolkit
```

<a id="sym-1074920"></a>

## UPersonaToolMenuContext::HasValidToolkit

Source/Editor/Persona/Public/PersonaToolMenuContext.h, строка 57 · prototype

```
UE_API bool UPersonaToolMenuContext::HasValidToolkit() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070395)

<a id="sym-1074921"></a>

## PersonaUtils::GetComponentForAttachedObject

Source/Editor/Persona/Public/PersonaUtils.h, строка 19 · prototype

```
USceneComponent * PersonaUtils::GetComponentForAttachedObject(USceneComponent * PreviewComponent,class UObject * Object,const FName & AttachedTo)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070453)

Комментарий исходника

```
Get the viewport scene component for the specified attached asset
```

<a id="sym-1074922"></a>

## PersonaUtils::FCopyOptions::FCopyOptions

Source/Editor/Persona/Public/PersonaUtils.h, строка 44 · function

```
PersonaUtils::FCopyOptions::FCopyOptions(const ECopyOptions InFlags)
```

AST · строки 44–44

```
44 Инициализирует — : Flags(InFlags)
44 Пустое тело функции.
```

<a id="sym-1074923"></a>

## PersonaUtils::FCopyOptions::CanCopyProperty

Source/Editor/Persona/Public/PersonaUtils.h, строка 47 · function

```
bool PersonaUtils::FCopyOptions::CanCopyProperty(FProperty & Property,UObject & Object) const
```

AST · строки 47–50

```
49 Возвращает !PropertyFilter || PropertyFilter(Property, Object)
```

<a id="sym-1074924"></a>

## PersonaUtils::CopyPropertiesToCDO

Source/Editor/Persona/Public/PersonaUtils.h, строка 60 · prototype

```
int32 PersonaUtils::CopyPropertiesToCDO(UAnimInstance * InAnimInstance,const FCopyOptions & Options=FCopyOptions (ECopyOptions::Default))
```

[Разбор связанной реализации](symbols-1071.md#sym-1070454)

Комментарий исходника

```
Copy modified properties from the specified anim instance back to its CDO
```

<a id="sym-1074925"></a>

## PersonaUtils::SetObjectBeingDebugged

Source/Editor/Persona/Public/PersonaUtils.h, строка 63 · prototype

```
void PersonaUtils::SetObjectBeingDebugged(UAnimBlueprint * InAnimBlueprint,UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070455)

Комментарий исходника

```
Set the correct object to debug depending on whether we are running a sub-layer etc.
```

<a id="sym-1074926"></a>

## PersonaUtils::MakeTrackButton

Source/Editor/Persona/Public/PersonaUtils.h, строка 66 · prototype

```
TSharedRef<SWidget> PersonaUtils::MakeTrackButton(FText HoverText,FOnGetContent MenuContent,const TAttribute<bool> & HoverState)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070456)

Комментарий исходника

```
Make an add button widget, as seen in the animation timeline
```

<a id="sym-1074927"></a>

## PersonaUtils::MakeAnimNotifyPicker

Source/Editor/Persona/Public/PersonaUtils.h, строка 69 · prototype

```
TSharedRef<SWidget> PersonaUtils::MakeAnimNotifyPicker(UAnimSequenceBase * Sequence,const FOnClassPicked & OnClassPicked)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070462)

Комментарий исходника

```
Make AnimNotify class picker widget
```

<a id="sym-1074928"></a>

## PersonaUtils::MakeAnimNotifyStatePicker

Source/Editor/Persona/Public/PersonaUtils.h, строка 72 · prototype

```
TSharedRef<SWidget> PersonaUtils::MakeAnimNotifyStatePicker(UAnimSequenceBase * Sequence,const FOnClassPicked & OnClassPicked)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070463)

Комментарий исходника

```
Make AnimNotifyState class picker widget
```

<a id="sym-1074929"></a>

## FPhysicsAssetRenderSettings::FPhysicsAssetRenderSettings

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 42 · prototype

```
UE_API FPhysicsAssetRenderSettings::FPhysicsAssetRenderSettings()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070466)

<a id="sym-1074930"></a>

## FPhysicsAssetRenderSettings::InitPhysicsAssetRenderSettings

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 43 · prototype

```
UE_API void FPhysicsAssetRenderSettings::InitPhysicsAssetRenderSettings(class UMaterialInterface * InBoneUnselectedMaterial,class UMaterialInterface * InBoneNoCollisionMaterial)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070467)

<a id="sym-1074931"></a>

## FPhysicsAssetRenderSettings::IsBodyHidden

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 46 · prototype

```
UE_API bool FPhysicsAssetRenderSettings::IsBodyHidden(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070468)

Комментарий исходника

```
Accessors/helper methods
```

<a id="sym-1074932"></a>

## FPhysicsAssetRenderSettings::IsConstraintHidden

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 47 · prototype

```
UE_API bool FPhysicsAssetRenderSettings::IsConstraintHidden(const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070469)

<a id="sym-1074933"></a>

## FPhysicsAssetRenderSettings::AreAnyBodiesHidden

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 48 · prototype

```
UE_API bool FPhysicsAssetRenderSettings::AreAnyBodiesHidden() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070470)

<a id="sym-1074934"></a>

## FPhysicsAssetRenderSettings::AreAnyConstraintsHidden

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 49 · prototype

```
UE_API bool FPhysicsAssetRenderSettings::AreAnyConstraintsHidden() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070471)

<a id="sym-1074935"></a>

## FPhysicsAssetRenderSettings::HideBody

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 50 · prototype

```
UE_API void FPhysicsAssetRenderSettings::HideBody(const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070472)

<a id="sym-1074936"></a>

## FPhysicsAssetRenderSettings::ShowBody

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 51 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ShowBody(const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070473)

<a id="sym-1074937"></a>

## FPhysicsAssetRenderSettings::HideConstraint

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 52 · prototype

```
UE_API void FPhysicsAssetRenderSettings::HideConstraint(const int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070484)

<a id="sym-1074938"></a>

## FPhysicsAssetRenderSettings::ShowConstraint

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 53 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ShowConstraint(const int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070485)

<a id="sym-1074939"></a>

## FPhysicsAssetRenderSettings::ShowAllBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 54 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ShowAllBodies()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070474)

<a id="sym-1074940"></a>

## FPhysicsAssetRenderSettings::ShowAllConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 55 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ShowAllConstraints()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070475)

<a id="sym-1074941"></a>

## FPhysicsAssetRenderSettings::ShowAll

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 56 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ShowAll()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070476)

<a id="sym-1074942"></a>

## FPhysicsAssetRenderSettings::HideAllBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 57 · prototype

```
UE_API void FPhysicsAssetRenderSettings::HideAllBodies(const UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070477)

<a id="sym-1074943"></a>

## FPhysicsAssetRenderSettings::HideAllConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 58 · prototype

```
UE_API void FPhysicsAssetRenderSettings::HideAllConstraints(const UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070478)

<a id="sym-1074944"></a>

## FPhysicsAssetRenderSettings::HideAll

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 59 · prototype

```
UE_API void FPhysicsAssetRenderSettings::HideAll(const UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070479)

<a id="sym-1074945"></a>

## FPhysicsAssetRenderSettings::ToggleShowBody

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 60 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ToggleShowBody(const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070480)

<a id="sym-1074946"></a>

## FPhysicsAssetRenderSettings::ToggleShowConstraint

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 61 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ToggleShowConstraint(const int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070481)

<a id="sym-1074947"></a>

## FPhysicsAssetRenderSettings::ToggleShowAllBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 62 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ToggleShowAllBodies(const UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070482)

<a id="sym-1074948"></a>

## FPhysicsAssetRenderSettings::ToggleShowAllConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 63 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ToggleShowAllConstraints(const UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070483)

<a id="sym-1074949"></a>

## FPhysicsAssetRenderSettings::SetHiddenBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 65 · prototype

```
UE_API void FPhysicsAssetRenderSettings::SetHiddenBodies(const TArray<int32> & InHiddenBodies)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070486)

<a id="sym-1074950"></a>

## FPhysicsAssetRenderSettings::SetHiddenConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 66 · prototype

```
UE_API void FPhysicsAssetRenderSettings::SetHiddenConstraints(const TArray<int32> & InHiddenConstraints)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070487)

<a id="sym-1074951"></a>

## FPhysicsAssetRenderSettings::GetConstraintViewportManipulationFlags

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 69 · prototype

```
UE_API EConstraintTransformComponentFlags FPhysicsAssetRenderSettings::GetConstraintViewportManipulationFlags() const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070488)

Комментарий исходника

```
Returns a set of flags describing which components of the selected constraint's transforms are being manipulated in the view port.
```

<a id="sym-1074952"></a>

## FPhysicsAssetRenderSettings::IsDisplayingConstraintTransformComponentRelativeToDefault

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 72 · prototype

```
UE_API bool FPhysicsAssetRenderSettings::IsDisplayingConstraintTransformComponentRelativeToDefault(const EConstraintTransformComponentFlags ComponentFlags) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070489)

Комментарий исходника

```
Returns true if all the constraint transform components specified by the flags should be displayed as an offset from the default (snapped) transforms.
```

<a id="sym-1074953"></a>

## FPhysicsAssetRenderSettings::SetDisplayConstraintTransformComponentRelativeToDefault

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 75 · prototype

```
UE_API void FPhysicsAssetRenderSettings::SetDisplayConstraintTransformComponentRelativeToDefault(const EConstraintTransformComponentFlags ComponentFlags,const bool bShouldDisplayRelativeToDefault)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070490)

Комментарий исходника

```
Set how the constraint transform components specified by the flags should be displayed, in the frame of their associated physics body (false) or as an offset from the default (snapped) transforms (true).
```

<a id="sym-1074954"></a>

## FPhysicsAssetRenderSettings::ResetEditorViewportOptions

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 77 · prototype

```
UE_API void FPhysicsAssetRenderSettings::ResetEditorViewportOptions()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070491)

<a id="sym-1074955"></a>

## UPhysicsAssetRenderUtilities::UPhysicsAssetRenderUtilities

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 178 · prototype

```
UE_API UPhysicsAssetRenderUtilities::UPhysicsAssetRenderUtilities()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070507)

<a id="sym-1074956"></a>

## UPhysicsAssetRenderUtilities::~UPhysicsAssetRenderUtilities

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 179 · prototype

```
UE_API UPhysicsAssetRenderUtilities::~UPhysicsAssetRenderUtilities()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070508)

<a id="sym-1074957"></a>

## UPhysicsAssetRenderUtilities::Initialise

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 181 · prototype

```
UE_API void UPhysicsAssetRenderUtilities::Initialise()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070509)

<a id="sym-1074958"></a>

## UPhysicsAssetRenderUtilities::GetSettings

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 184 · prototype

```
UE_API FPhysicsAssetRenderSettings * UPhysicsAssetRenderUtilities::GetSettings(const UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070512)

Комментарий исходника

```
Returns an existing render settings object or creates and returns a new one if none exists.
```

<a id="sym-1074959"></a>

## UPhysicsAssetRenderUtilities::GetSettings

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 185 · prototype

```
UE_API FPhysicsAssetRenderSettings * UPhysicsAssetRenderUtilities::GetSettings(const FString & InPhysicsAssetPathName)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070513)

<a id="sym-1074960"></a>

## UPhysicsAssetRenderUtilities::GetSettings

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 186 · prototype

```
UE_API FPhysicsAssetRenderSettings * UPhysicsAssetRenderUtilities::GetSettings(const uint32 InPhysicsAssetPathNameHash)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070514)

<a id="sym-1074961"></a>

## UPhysicsAssetRenderUtilities::GetPathNameHash

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 188 · prototype

```
UE_API uint32 UPhysicsAssetRenderUtilities::GetPathNameHash(const UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070517)

<a id="sym-1074962"></a>

## UPhysicsAssetRenderUtilities::GetPathNameHash

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 189 · prototype

```
UE_API uint32 UPhysicsAssetRenderUtilities::GetPathNameHash(const FString & InPhysicsAssetPathName)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070518)

<a id="sym-1074963"></a>

## UPhysicsAssetRenderUtilities::OnAssetRenamed

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 191 · prototype

```
UE_API void UPhysicsAssetRenderUtilities::OnAssetRenamed(FAssetData const & AssetInfo,const FString & InOldPhysicsAssetPathName)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070510)

<a id="sym-1074964"></a>

## UPhysicsAssetRenderUtilities::OnAssetRemoved

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 192 · prototype

```
UE_API void UPhysicsAssetRenderUtilities::OnAssetRemoved(UObject * Object)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070511)

<a id="sym-1074965"></a>

## UPhysicsAssetRenderUtilities::InitialiseImpl

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 196 · prototype

```
UE_API void UPhysicsAssetRenderUtilities::InitialiseImpl()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070515)

<a id="sym-1074966"></a>

## UPhysicsAssetRenderUtilities::GetSettingsImpl

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 197 · prototype

```
UE_API FPhysicsAssetRenderSettings * UPhysicsAssetRenderUtilities::GetSettingsImpl(const uint32 InPhysicsAssetPathNameHash)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070516)

<a id="sym-1074967"></a>

## PhysicsAssetRender::DebugDraw

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 228 · prototype

```
void PhysicsAssetRender::DebugDraw(class USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070492)

Комментарий исходника

```
Debug draw Physics Asset bodies and constraints using the default callbacks
```

<a id="sym-1074968"></a>

## PhysicsAssetRender::DebugDrawBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 231 · prototype

```
void PhysicsAssetRender::DebugDrawBodies(class USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI,GetPrimitiveRef<FColor> GetPrimitiveColor,GetPrimitiveRef<class UMaterialInterface * > GetPrimitiveMaterial,GetPrimitiveTransformRef GetPrimitiveTransform,CreateBodyHitProxyFn CreateHitProxy)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070500)

Комментарий исходника

```
Debug draw Physics Asset bodies using the supplied custom callbacks
```

<a id="sym-1074969"></a>

## PhysicsAssetRender::DebugDrawCenterOfMass

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 234 · prototype

```
void PhysicsAssetRender::DebugDrawCenterOfMass(USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI,TFunctionRef<FVector (const uint32)> GetCoMPosition,TFunctionRef<bool (const uint32)> IsSelected,TFunctionRef<bool (const uint32)> IsHidden,CreateCoMHitProxyFn CreateHitProxy)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070502)

Комментарий исходника

```
Debug draw the Center of Masses for all bodies in the supplied Skeletal Mesh
```

<a id="sym-1074970"></a>

## PhysicsAssetRender::DebugDrawConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 237 · prototype

```
void PhysicsAssetRender::DebugDrawConstraints(class USkeletalMeshComponent * const SkeletalMeshComponent,class UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI,IsSelectedFn IsSelected,const bool bRunningSimulation,CreateConstraintHitProxyFn CreateHitProxy)
```

Комментарий исходника

```
Debug draw Physics Asset constraints using the supplied custom callbacks
```

<a id="sym-1074971"></a>

## PhysicsAssetRender::GetPrimitiveTransform

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 240 · prototype

```
FTransform PhysicsAssetRender::GetPrimitiveTransform(const UPhysicsAsset * PhysicsAsset,const FTransform & BoneTM,const int32 BodyIndex,const EAggCollisionShape::Type PrimType,const int32 PrimIndex,const float Scale)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070504)

Комментарий исходника

```
Default callbacks used by DebugDraw
```

<a id="sym-1074972"></a>

## PhysicsAssetRender::GetPrimitiveColor

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 241 · prototype

```
FColor PhysicsAssetRender::GetPrimitiveColor(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex,const FPhysicsAssetRenderSettings & Settings)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070505)

<a id="sym-1074973"></a>

## PhysicsAssetRender::GetPrimitiveMaterial

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 242 · prototype

```
class:UMaterialInterface * PhysicsAssetRender::GetPrimitiveMaterial(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex,const FPhysicsAssetRenderSettings & Settings)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070506)

<a id="sym-1074974"></a>

## FPhysicsAssetRenderInterface::DebugDraw

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 248 · prototype

```
void FPhysicsAssetRenderInterface::DebugDraw(USkeletalMeshComponent * const SkeletalMeshComponent,UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070519)

<a id="sym-1074975"></a>

## FPhysicsAssetRenderInterface::DebugDrawBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 249 · prototype

```
void FPhysicsAssetRenderInterface::DebugDrawBodies(USkeletalMeshComponent * const SkeletalMeshComponent,UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI,const FColor & PrimitiveColorOverride)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070520)

<a id="sym-1074976"></a>

## FPhysicsAssetRenderInterface::DebugDrawConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 250 · prototype

```
void FPhysicsAssetRenderInterface::DebugDrawConstraints(USkeletalMeshComponent * const SkeletalMeshComponent,UPhysicsAsset * const PhysicsAsset,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070525)

<a id="sym-1074977"></a>

## FPhysicsAssetRenderInterface::SaveConfig

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 252 · prototype

```
void FPhysicsAssetRenderInterface::SaveConfig()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070527)

<a id="sym-1074978"></a>

## FPhysicsAssetRenderInterface::ToggleShowAllBodies

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 254 · prototype

```
void FPhysicsAssetRenderInterface::ToggleShowAllBodies(UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070528)

<a id="sym-1074979"></a>

## FPhysicsAssetRenderInterface::ToggleShowAllConstraints

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 255 · prototype

```
void FPhysicsAssetRenderInterface::ToggleShowAllConstraints(UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070529)

<a id="sym-1074980"></a>

## FPhysicsAssetRenderInterface::AreAnyBodiesHidden

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 256 · prototype

```
bool FPhysicsAssetRenderInterface::AreAnyBodiesHidden(UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070530)

<a id="sym-1074981"></a>

## FPhysicsAssetRenderInterface::AreAnyConstraintsHidden

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 257 · prototype

```
bool FPhysicsAssetRenderInterface::AreAnyConstraintsHidden(UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070531)

<a id="sym-1074982"></a>

## FPhysicsAssetRenderInterface::GetConstraintViewportManipulationFlags

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 260 · prototype

```
EConstraintTransformComponentFlags FPhysicsAssetRenderInterface::GetConstraintViewportManipulationFlags(class UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070532)

Комментарий исходника

```
Returns a set of flags describing which components of the selected constraint's transforms are being manipulated in the viewport.
```

<a id="sym-1074983"></a>

## FPhysicsAssetRenderInterface::IsDisplayingConstraintTransformComponentRelativeToDefault

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 263 · prototype

```
bool FPhysicsAssetRenderInterface::IsDisplayingConstraintTransformComponentRelativeToDefault(class UPhysicsAsset * const PhysicsAsset,const EConstraintTransformComponentFlags ComponentFlags)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070533)

Комментарий исходника

```
Returns true if the constraint transform component specified by the flags should be displayed as an offset from the default (snapped) transforms.
```

<a id="sym-1074984"></a>

## FPhysicsAssetRenderInterface::SetDisplayConstraintTransformComponentRelativeToDefault

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 266 · prototype

```
void FPhysicsAssetRenderInterface::SetDisplayConstraintTransformComponentRelativeToDefault(class UPhysicsAsset * const PhysicsAsset,const EConstraintTransformComponentFlags ComponentFlags,const bool bShouldDisplayRelativeToDefault)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070534)

Комментарий исходника

```
Change how the constraint transform component specified by the flags should be displayed, in the frame of their associated physics body or as an offset from the default (snapped) transforms.
```

<a id="sym-1074985"></a>

## IsBodyKinematic

Source/Editor/Persona/Public/PhysicsAssetRenderUtils.h, строка 269 · prototype

```
bool IsBodyKinematic(const UPhysicsAsset * const PhysicsAsset,const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070535)

<a id="sym-1074986"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSectionSelectionChanged,int32)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSectionSelectionChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1074987"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FGetSelectedSection,bool &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FGetSelectedSection,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1074988"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 24 · prototype

```
DECLARE_DELEGATE_RetVal(const FSkeletalMeshLODModel &,FGetLodModel)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSkeletalMeshLODModel &,FGetLodModel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1074989"></a>

## SReferenceSectionSelectionWidget::SLATE_BEGIN_ARGS

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 30 · function

```
SReferenceSectionSelectionWidget::SLATE_BEGIN_ARGS(SReferenceSectionSelectionWidget)
```

AST · строки 30–34

```
31 Инициализирует — : _OnSectionSelectionChanged() , _OnGetSelectedSection() , _OnGetLodModel()
34 Пустое тело функции.
```

<a id="sym-1074990"></a>

## SReferenceSectionSelectionWidget::SLATE_ARGUMENT

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 37 · prototype

```
SReferenceSectionSelectionWidget::SLATE_ARGUMENT(bool,bHideChunkedSections)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Should we hide chunked sections when showing the sections list we can select
```

<a id="sym-1074991"></a>

## SReferenceSectionSelectionWidget::SLATE_EVENT

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 43 · prototype

```
SReferenceSectionSelectionWidget::SLATE_EVENT(FGetSelectedSection,OnGetSelectedSection)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
get selected section index *
```

<a id="sym-1074992"></a>

## SReferenceSectionSelectionWidget::SLATE_EVENT

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 45 · prototype

```
SReferenceSectionSelectionWidget::SLATE_EVENT(FGetLodModel,OnGetLodModel)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1074993"></a>

## SReferenceSectionSelectionWidget::Construct

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 54 · prototype

```
UE_API void SReferenceSectionSelectionWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073898)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1074994"></a>

## SReferenceSectionSelectionWidget::CreateSectionListWidgetMenu

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 59 · prototype

```
UE_API TSharedRef<SWidget> SReferenceSectionSelectionWidget::CreateSectionListWidgetMenu()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073901)

Комментарий исходника

```
Creates the combo button menu when clicked
```

<a id="sym-1074995"></a>

## SReferenceSectionSelectionWidget::MakeIntegerDisplayWidget

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 60 · prototype

```
UE_API TSharedRef<ITableRow> SReferenceSectionSelectionWidget::MakeIntegerDisplayWidget(const TSharedPtr<int32> SectionIndex,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073900)

<a id="sym-1074996"></a>

## SReferenceSectionSelectionWidget::OnSelectionChanged

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 64 · prototype

```
UE_API void SReferenceSectionSelectionWidget::OnSelectionChanged(TSharedPtr<int32> NewSectionIndex,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073902)

Комментарий исходника

```
Called when the user selects a bone name
```

<a id="sym-1074997"></a>

## SReferenceSectionSelectionWidget::GetSections

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 66 · prototype

```
UE_API const TArray<TSharedPtr<int32>> * SReferenceSectionSelectionWidget::GetSections() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073899)

<a id="sym-1074998"></a>

## SReferenceSectionSelectionWidget::GetCurrentSectionIndex

Source/Editor/Persona/Public/ReferenceSectionSelectionWidget.h, строка 68 · prototype

```
UE_API FText SReferenceSectionSelectionWidget::GetCurrentSectionIndex() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073903)

<a id="sym-1074999"></a>

## FAnimAttributeEntry::MakeEntry

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 35 · prototype

```
TSharedRef<FAnimAttributeEntry> FAnimAttributeEntry::MakeEntry(const FAnimationAttributeIdentifier & InIdentifier,const FName & InSnapshotDisplayName)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070925)

<a id="sym-1075000"></a>

## FAnimAttributeEntry::FAnimAttributeEntry

Source/Editor/Persona/Public/SAnimAttributeView.h, строка 37 · prototype

```
FAnimAttributeEntry::FAnimAttributeEntry()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

