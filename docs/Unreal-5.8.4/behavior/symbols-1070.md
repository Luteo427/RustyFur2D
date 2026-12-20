# Записи 1069001–1070000

[По модулям](README.md) · [Предыдущий том](symbols-1069.md) · [Следующий том](symbols-1071.md)

<a id="sym-1069001"></a>

## FAnimationEditorPreviewScene::GetRecordStatusTooltip

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 291 · prototype

```
FText FAnimationEditorPreviewScene::GetRecordStatusTooltip() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068863)

Комментарий исходника

```
Get a tooltip to display while recording
```

<a id="sym-1069002"></a>

## FAnimationEditorPreviewScene::GetRecordStatusLabel

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 294 · prototype

```
FText FAnimationEditorPreviewScene::GetRecordStatusLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068862)

Комментарий исходника

```
Get a the label to display while recording
```

<a id="sym-1069003"></a>

## FAnimationEditorPreviewScene::GetRecordMenuLabel

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 297 · prototype

```
FText FAnimationEditorPreviewScene::GetRecordMenuLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068861)

Комментарий исходника

```
Get a the menu label to display while recording
```

<a id="sym-1069004"></a>

## FAnimationEditorPreviewScene::IsRecording

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 300 · prototype

```
bool FAnimationEditorPreviewScene::IsRecording() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068865)

Комментарий исходника

```
Check whether this Persona instance is recording
```

<a id="sym-1069005"></a>

## FAnimationEditorPreviewScene::StopRecording

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 303 · prototype

```
void FAnimationEditorPreviewScene::StopRecording()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068866)

Комментарий исходника

```
Stop recording in this Persona instance
```

<a id="sym-1069006"></a>

## FAnimationEditorPreviewScene::OnRecordingStateChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 306 · function

```
FSimpleMulticastDelegate & FAnimationEditorPreviewScene::OnRecordingStateChanged()
```

Границы Ctags · строки 306–306

```
306 Возвращает OnRecordingStateChangedDelegate
```

<a id="sym-1069007"></a>

## FAnimationEditorPreviewScene::GetCurrentRecording

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 309 · prototype

```
UAnimSequence * FAnimationEditorPreviewScene::GetCurrentRecording() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068867)

Комментарий исходника

```
Get the currently recording animation
```

<a id="sym-1069008"></a>

## FAnimationEditorPreviewScene::GetCurrentRecordingTime

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 312 · prototype

```
float FAnimationEditorPreviewScene::GetCurrentRecordingTime() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068868)

Комментарий исходника

```
Get the currently recording animation time
```

<a id="sym-1069009"></a>

## FAnimationEditorPreviewScene::GetSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 315 · function

```
AActor * FAnimationEditorPreviewScene::GetSelectedActor()
```

Возвращает результат SelectedActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает SelectedActor.Get()
```

<a id="sym-1069010"></a>

## FAnimationEditorPreviewScene::GetSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 318 · function

```
FSelectedSocketInfo FAnimationEditorPreviewScene::GetSelectedSocket()
```

AST · строки 318–318

```
318 Возвращает SelectedSocket
```

<a id="sym-1069011"></a>

## FAnimationEditorPreviewScene::GetSelectedBoneIndex

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 321 · function

```
int32 FAnimationEditorPreviewScene::GetSelectedBoneIndex()
```

AST · строки 321–321

```
321 Возвращает SelectedBoneIndex
```

<a id="sym-1069012"></a>

## FAnimationEditorPreviewScene::BroadcastMeshClick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 324 · function

```
bool FAnimationEditorPreviewScene::BroadcastMeshClick(HActor * HitProxy,const FViewportClick & Click)
```

AST · строки 324–325

```
325 Вызывает OnMeshClick.Broadcast(HitProxy, Click)
325 Возвращает OnMeshClick.IsBound()
```

<a id="sym-1069013"></a>

## FAnimationEditorPreviewScene::PreviewComponentSelectionOverride

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 328 · prototype

```
bool FAnimationEditorPreviewScene::PreviewComponentSelectionOverride(const UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068869)

Комментарий исходника

```
Override for preview component selection to inform the editor we consider it selected
```

<a id="sym-1069014"></a>

## FAnimationEditorPreviewScene::SetAllowAdditionalMeshes

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 330 · function

```
void FAnimationEditorPreviewScene::SetAllowAdditionalMeshes(bool bAllow)
```

Выполняет присваивание bAllowAdditionalMeshes из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в bAllowAdditionalMeshes значение bAllow
```

<a id="sym-1069015"></a>

## FAnimationEditorPreviewScene::SetEditableSkeleton

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 335 · function

```
void FAnimationEditorPreviewScene::SetEditableSkeleton(TSharedPtr<IEditableSkeleton> InEditableSkeleton)
```

Выполняет присваивание EditableSkeletonPtr из InEditableSkeleton. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в EditableSkeletonPtr значение InEditableSkeleton
```

<a id="sym-1069016"></a>

## FAnimationEditorPreviewScene::SetIsBeingConstructed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 340 · function

```
void FAnimationEditorPreviewScene::SetIsBeingConstructed(bool bInIsBeingConstructed)
```

Выполняет присваивание bIsBeingConstructed из bInIsBeingConstructed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в bIsBeingConstructed значение bInIsBeingConstructed
```

<a id="sym-1069017"></a>

## FAnimationEditorPreviewScene::IsBeingConstructed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 345 · function

```
bool FAnimationEditorPreviewScene::IsBeingConstructed() const
```

AST · строки 345–348

```
347 Возвращает bIsBeingConstructed
```

<a id="sym-1069018"></a>

## FAnimationEditorPreviewScene::ToggleShowTimecode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 351 · function

```
void FAnimationEditorPreviewScene::ToggleShowTimecode()
```

AST · строки 351–354

```
353 Записывает в bShowTimecode значение !bShowTimecode
```

<a id="sym-1069019"></a>

## FAnimationEditorPreviewScene::IsShowTimecode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 357 · function

```
bool FAnimationEditorPreviewScene::IsShowTimecode() const
```

AST · строки 357–360

```
359 Возвращает bShowTimecode
```

<a id="sym-1069020"></a>

## FAnimationEditorPreviewScene::GetCurrentTime

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 363 · prototype

```
TOptional<float> FAnimationEditorPreviewScene::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068898)

Комментарий исходника

```
Get the current time of the preview instance for the current animation sequence.
```

<a id="sym-1069021"></a>

## FAnimationEditorPreviewScene::SetCustomAnimationSpeed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 366 · prototype

```
void FAnimationEditorPreviewScene::SetCustomAnimationSpeed(float InAnimationSpeed)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068899)

Комментарий исходника

```
Set the current custom animation playback speed
```

<a id="sym-1069022"></a>

## FAnimationEditorPreviewScene::GetCustomAnimationSpeed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 369 · prototype

```
float FAnimationEditorPreviewScene::GetCustomAnimationSpeed() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068900)

Комментарий исходника

```
Get the current custom animation playback speed
```

<a id="sym-1069023"></a>

## FAnimationEditorPreviewScene::GetAnimationPlaybackSpeedMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 372 · prototype

```
EAnimationPlaybackSpeeds::Type FAnimationEditorPreviewScene::GetAnimationPlaybackSpeedMode() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068901)

Комментарий исходника

```
Retrieve the current animation playback speed mode
```

<a id="sym-1069024"></a>

## FAnimationEditorPreviewScene::SetAnimationPlaybackSpeedMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 375 · prototype

```
void FAnimationEditorPreviewScene::SetAnimationPlaybackSpeedMode(EAnimationPlaybackSpeeds::Type InMode)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068902)

Комментарий исходника

```
Set the playback speed mode
```

<a id="sym-1069025"></a>

## FAnimationEditorPreviewScene::IsPlaybackSpeedSelected

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 378 · prototype

```
bool FAnimationEditorPreviewScene::IsPlaybackSpeedSelected(int32 InPlaybackSpeedMode) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068903)

Комментарий исходника

```
Function to return whether the supplied playback speed is the current active one
```

<a id="sym-1069026"></a>

## FAnimationEditorPreviewScene::GetPinnedCommandList

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 381 · prototype

```
TSharedPtr<FUICommandList_Pinnable> FAnimationEditorPreviewScene::GetPinnedCommandList() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068874)

Комментарий исходника

```
Return the list of commands of the preview scene which are bound to delegates
```

<a id="sym-1069027"></a>

## FAnimationEditorPreviewScene::BindCommands

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 384 · prototype

```
void FAnimationEditorPreviewScene::BindCommands()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068872)

<a id="sym-1069028"></a>

## FAnimationEditorPreviewScene::CreateCommandList

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 385 · prototype

```
TSharedRef<FUICommandList> FAnimationEditorPreviewScene::CreateCommandList()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068873)

<a id="sym-1069029"></a>

## FAnimationEditorPreviewScene::SetPreviewMeshInternal

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 389 · prototype

```
void FAnimationEditorPreviewScene::SetPreviewMeshInternal(USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068830)

Комментарий исходника

```
Set preview mesh internal use only. The mesh should be verified by now.
```

<a id="sym-1069030"></a>

## FAnimationEditorPreviewScene::AddPreviewAttachedObjects

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 392 · prototype

```
void FAnimationEditorPreviewScene::AddPreviewAttachedObjects()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068835)

Комментарий исходника

```
Adds to the viewport all the attached preview objects that the current skeleton and mesh contains
```

<a id="sym-1069031"></a>

## FAnimationEditorPreviewScene::CleanupComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 395 · prototype

```
void FAnimationEditorPreviewScene::CleanupComponent(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068841)

Комментарий исходника

```
Destroy the supplied component (and its children)
```

<a id="sym-1069032"></a>

## FAnimationEditorPreviewScene::RemoveAttachedComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 404 · prototype

```
void FAnimationEditorPreviewScene::RemoveAttachedComponent(bool bRemovePreviewAttached=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068840)

Комментарий исходника

```
Removes attached components from the preview component. (WARNING: There is a possibility that this function will
remove the wrong component if 2 of the same type (same UObject) are attached at the same location!

@param bRemovePreviewAttached	Specifies whether all attached components are removed or just the ones
								that haven't come from the target skeleton.
```

<a id="sym-1069033"></a>

## FAnimationEditorPreviewScene::CreateWindActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 407 · prototype

```
TWeakObjectPtr<class AWindDirectionalSource> FAnimationEditorPreviewScene::CreateWindActor(UWorld * World)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068870)

Комментарий исходника

```
Create an actor used to simulate wind (useful for cloth)
```

<a id="sym-1069034"></a>

## FAnimationEditorPreviewScene::GetEditableSkeleton

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 409 · function

```
TSharedPtr<class IEditableSkeleton> FAnimationEditorPreviewScene::GetEditableSkeleton() const
```

Возвращает результат EditableSkeletonPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–409

```
409 Возвращает EditableSkeletonPtr.Pin()
```

<a id="sym-1069035"></a>

## FAnimationEditorPreviewScene::SetRemoveAttachedComponentFilter

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 412 · function

```
void FAnimationEditorPreviewScene::SetRemoveAttachedComponentFilter(const FOnRemoveAttachedComponentFilter & Delegate)
```

Выполняет присваивание OnRemoveAttachedComponentFilter из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–415

```
414 Записывает в OnRemoveAttachedComponentFilter значение Delegate
```

<a id="sym-1069036"></a>

## FAnimationEditorPreviewScene::ClearRemoveAttachedComponentFilter

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 416 · function

```
void FAnimationEditorPreviewScene::ClearRemoveAttachedComponentFilter()
```

AST · строки 416–422

```
418 Если (OnRemoveAttachedComponentFilter.IsBound())
420   Вызывает OnRemoveAttachedComponentFilter.Unbind()
```

<a id="sym-1069037"></a>

## FAnimationEditorPreviewScene::OnSetPlaybackSpeed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 424 · prototype

```
void FAnimationEditorPreviewScene::OnSetPlaybackSpeed(int32 InPlaybackSpeedMode)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068871)

<a id="sym-1069038"></a>

## UE::Private::CanDrawPreviewComponents

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 78 · function

```
bool UE::Private::CanDrawPreviewComponents(TArray<UDebugSkelMeshComponent * > PreviewComponents)
```

AST · строки 78–89

```
81 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewComponents)
83   Если (PreviewMeshComponent && PreviewMeshComponent->GetSkinnedAsset() && PreviewMeshComponent->GetSkinnedAsset()->IsCompiling())
85     Возвращает false
88 Возвращает true
```

<a id="sym-1069039"></a>

## UE::Private::DrawCoordinateSystem

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 91 · function

```
void UE::Private::DrawCoordinateSystem(FPrimitiveDrawInterface * PDI,const FTransform & Transform,const float Thickness,const float Length,const float DepthBias,const bool bScreenSpace,uint8 Alpha)
```

AST · строки 91–100

```
93 Объявляет — const FVector Location = Transform.GetLocation();
94 Объявляет — const FVector AxisX = Transform.GetUnitAxis(EAxis::X) * Length;
95 Объявляет — const FVector AxisY = Transform.GetUnitAxis(EAxis::Y) * Length;
96 Объявляет — const FVector AxisZ = Transform.GetUnitAxis(EAxis::Z) * Length;
97 Вызывает PDI->DrawTranslucentLine(Location, Location + AxisX, FColor::Red.WithAlpha(Alpha), SDPG_World, 1.0f, DepthBias, bScreenSpace)
98 Вызывает PDI->DrawTranslucentLine(Location, Location + AxisY, FColor::Green.WithAlpha(Alpha), SDPG_World, 1.0f, DepthBias, bScreenSpace)
99 Вызывает PDI->DrawTranslucentLine(Location, Location + AxisZ, FColor::Blue.WithAlpha(Alpha), SDPG_World, 1.0f, DepthBias, bScreenSpace)
```

<a id="sym-1069040"></a>

## UE::Private::GetColorForAxis

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 102 · function

```
FColor UE::Private::GetColorForAxis(EAxis::Type InAxis)
```

AST · строки 102–106

```
105 Возвращает FColor::Black
```

<a id="sym-1069041"></a>

## UE::Private::DrawFlatArrow

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 108 · function

```
void UE::Private::DrawFlatArrow(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,FColor Color,float Length,int32 Width,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,float Thickness=0.0f)
```

AST · строки 108–171

```
110 Объявляет — float DistanceFromBaseToHead = Length/3.0f;
111 Объявляет — float DistanceFromBaseToTip = DistanceFromBaseToHead*2.0f;
112 Объявляет — float WidthOfBase = Width;
113 Объявляет — float WidthOfHead = 2*Width;
115 Объявляет — FVector ArrowPoints[7];
117 Записывает в ArrowPoints[0] значение Base - YAxis*(WidthOfBase*.5f)
118 Записывает в ArrowPoints[1] значение Base + YAxis*(WidthOfBase*.5f)
120 Записывает в ArrowPoints[2] значение ArrowPoints[0] + XAxis*DistanceFromBaseToHead
121 Записывает в ArrowPoints[3] значение ArrowPoints[1] + XAxis*DistanceFromBaseToHead
123 Записывает в ArrowPoints[4] значение ArrowPoints[2] - YAxis*(WidthOfBase*.5f)
124 Записывает в ArrowPoints[5] значение ArrowPoints[3] + YAxis*(WidthOfBase*.5f)
126 Записывает в ArrowPoints[6] значение Base + XAxis*Length
131 Вызывает PDI->DrawTranslucentLine(ArrowPoints[0], ArrowPoints[1], Color, DepthPriority, Thickness)
133 Вызывает PDI->DrawTranslucentLine(ArrowPoints[0], ArrowPoints[2], Color, DepthPriority, Thickness)
134 Вызывает PDI->DrawTranslucentLine(ArrowPoints[1], ArrowPoints[3], Color, DepthPriority, Thickness)
136 Вызывает PDI->DrawTranslucentLine(ArrowPoints[2], ArrowPoints[4], Color, DepthPriority, Thickness)
137 Вызывает PDI->DrawTranslucentLine(ArrowPoints[3], ArrowPoints[5], Color, DepthPriority, Thickness)
139 Вызывает PDI->DrawTranslucentLine(ArrowPoints[4], ArrowPoints[6], Color, DepthPriority, Thickness)
140 Вызывает PDI->DrawTranslucentLine(ArrowPoints[5], ArrowPoints[6], Color, DepthPriority, Thickness)
144 Если (MaterialRenderProxy != nullptr)
146   Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
149   Цикл — for(int32 i = 0; i< 7; ++i)
151     Объявляет — FDynamicMeshVertex MeshVertex;
152     Записывает в MeshVertex.Position значение (FVector3f)ArrowPoints[i]
153     Записывает в MeshVertex.Color значение Color
154     Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(0.0f, 0.0f)
154     Операция — ;
155     Вызывает MeshVertex.SetTangents(FVector3f(XAxis^YAxis), (FVector3f)YAxis, (FVector3f)XAxis)
156     Вызывает MeshBuilder.AddVertex(MeshVertex)
161   Вызывает MeshBuilder.AddTriangle(0, 2, 1)
162   Вызывает MeshBuilder.AddTriangle(0, 1, 2)
163   Вызывает MeshBuilder.AddTriangle(1, 2, 3)
164   Вызывает MeshBuilder.AddTriangle(1, 3, 2)
165   Вызывает MeshBuilder.AddTriangle(4, 5, 6)
166   Вызывает MeshBuilder.AddTriangle(4, 6, 5)
169   Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialRenderProxy, DepthPriority, 0.0f)
```

<a id="sym-1069042"></a>

## FAnimationViewportClient::FAnimationViewportClient

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 179 · function

```
FAnimationViewportClient::FAnimationViewportClient(const TSharedRef<IPersonaPreviewScene> & InPreviewScene,const TSharedRef<SAnimationEditorViewport> & InAnimationEditorViewport,const TSharedRef<FAssetEditorToolkit> & InAssetEditorToolkit,int32 InViewportIndex,bool bInShowStats)
```

AST · строки 179–259

```
180 Инициализирует — : FEditorViewportClient(&InAssetEditorToolkit->GetEditorModeManager(), &InPreviewScene.Get(), StaticCastSharedRef<SEditorViewport>(InAnimationEditorViewport)) , PreviewScenePtr(InPreviewScene) , AssetEditorToolkitPtr(InAssetEditorToolkit) , bRotateCameraToFollowBone(false) , bFocusOnDraw(false) , bFocusUsingCustomCamera(false) , CachedScreenSize(0.0f) , bShowMeshStats(bInShowStats) , bInitiallyFocused(false) , OrbitRotation(FQuat::Identity) , ViewportIndex(InViewportIndex) , LastLookAtLocation(FVector::ZeroVector) , bResumeAfterTracking(false)
194 Записывает в CachedDefaultCameraController значение CameraController
196 Вызывает OnCameraControllerChanged()
198 Вызывает Widget->SetUsesEditorModeTools(ModeTools.Get())
199 Вызывает ((FAssetEditorModeManager*)ModeTools.Get())->SetPreviewScene(&InPreviewScene.Get())
200 Вызывает ModeTools->SetDefaultMode(FPersonaEditModes::SkeletonSelection)
203 Вызывает SetWidgetCoordSystemSpace(COORD_Local)
206 Записывает в ConfigOption значение UPersonaOptions::StaticClass()->GetDefaultObject<UPersonaOptions>()
207 Вызывает check (ConfigOption)
210 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
211 Записывает в DrawHelper.AxesLineThickness значение ConfigOption->bHighlightOrigin ? 1.0f : 0.0f
212 Записывает в DrawHelper.bDrawGrid значение true
214 Записывает в WidgetMode значение UE::Widget::WM_Rotate
215 Вызывает ModeTools->SetWidgetMode(WidgetMode)
217 Записывает в EngineShowFlags.Game значение 0
218 Записывает в EngineShowFlags.ScreenSpaceReflections значение 1
219 Записывает в EngineShowFlags.AmbientOcclusion значение 1
220 Вызывает EngineShowFlags.SetSnap(0)
221 Записывает в EngineShowFlags.Grid значение ConfigOption->bShowGrid
223 Вызывает SetRealtime(true)
224 Если (GEditor->PlayWorld)
226   Объявляет — const bool bShouldBeRealtime = false;
227   Вызывает AddRealtimeOverride(bShouldBeRealtime, LOCTEXT("RealtimeOverride_PIE", "Play in Editor"))
231 Объявляет — const float FOVMin = 5.f;
232 Объявляет — const float FOVMax = 170.f;
234 Записывает в ViewFOV значение FMath::Clamp<float>(ConfigOption->GetAssetEditorOptions(InAssetEditorToolkit->GetEditorName()).ViewportConfigs[ViewportIndex].ViewFOV, FOVMin, FOVMax)
235 Записывает в CameraSpeedSettings значение ConfigOption->GetAssetEditorOptions(InAssetEditorToolkit->GetEditorName()).ViewportConfigs[ViewportIndex].CameraSpeedSettings
237 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
238 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
240 Вызывает EngineShowFlags.SetSelectionOutline(true)
242 Записывает в bDrawUVs значение false
243 Записывает в UVChannelToDraw значение 0
245 Записывает в bAutoAlignFloor значение ConfigOption->bAutoAlignFloorToMesh
248 Объявляет — UWorld* World = PreviewScene->GetWorld();
249 Если (World)
251   Записывает в World->bAllowAudioPlayback значение !ConfigOption->bMuteAudio
253   Объявляет — UAudioEditorSettings* AudioConfigOption = GetMutableDefault<UAudioEditorSettings>();
254   Вызывает check(AudioConfigOption)
255   Вызывает AudioConfigOption->SetUseAudioAttenuation(true)
258 Вызывает SetAudioFocus()
```

<a id="sym-1069043"></a>

## FAnimationViewportClient::~FAnimationViewportClient

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 261 · function

```
FAnimationViewportClient::~FAnimationViewportClient()
```

AST · строки 261–294

```
263 Записывает в CameraController значение CachedDefaultCameraController
266 Если (FAnimationEditorPreviewScene* AnimationEditorPreviewScene = GetAnimPreviewScenePtr().Get())
268   Вызывает AnimationEditorPreviewScene->UnregisterOnPreviewMeshChanged(this)
269   Вызывает AnimationEditorPreviewScene->UnregisterOnInvalidateViews(this)
270   Вызывает AnimationEditorPreviewScene->UnregisterOnCameraOverrideChanged(this)
271   Вызывает AnimationEditorPreviewScene->UnregisterOnPreTick(this)
272   Вызывает AnimationEditorPreviewScene->UnregisterOnPostTick(this)
274   Если (UDebugSkelMeshComponent* PreviewMeshComponent = AnimationEditorPreviewScene->GetPreviewMeshComponent())
276     Если (OnPhysicsCreatedDelegateHandle.IsValid())
278       Вызывает PreviewMeshComponent->UnregisterOnPhysicsCreatedDelegate(OnPhysicsCreatedDelegateHandle)
281     Если (OnMeshChangedDelegateHandle.IsValid())
283       Если (USkeletalMesh* SkelMesh = PreviewMeshComponent->GetSkeletalMeshAsset())
285         Вызывает SkelMesh->GetOnMeshChanged().Remove(OnMeshChangedDelegateHandle)
290   Вызывает AnimationEditorPreviewScene->UnregisterOnSelectedBonesChanged(OnSelectedBonesChangedHandle)
292 Вызывает OnPhysicsCreatedDelegateHandle.Reset()
293 Вызывает OnMeshChangedDelegateHandle.Reset()
```

<a id="sym-1069044"></a>

## FAnimationViewportClient::Initialize

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 296 · function

```
void FAnimationViewportClient::Initialize()
```

AST · строки 296–319

```
298 Если (FAnimationEditorPreviewScene* AnimationEditorPreviewScene = GetAnimPreviewScenePtr().Get())
300   Вызывает AnimationEditorPreviewScene->RegisterOnCameraOverrideChanged(FSimpleDelegate::CreateSP(this, &FAnimationViewportClient::OnCameraControllerChanged))
301   Вызывает AnimationEditorPreviewScene->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &FAnimationViewportClient::HandleSkeletalMeshChanged))
302   Если (AnimationEditorPreviewScene->GetPreviewMeshComponent())
304     Вызывает HandleSkeletalMeshChanged(nullptr, AnimationEditorPreviewScene->GetPreviewMeshComponent()->GetSkeletalMeshAsset())
306   Вызывает AnimationEditorPreviewScene->RegisterOnInvalidateViews(FSimpleDelegate::CreateSP(this, &FAnimationViewportClient::HandleInvalidateViews))
307   Вызывает AnimationEditorPreviewScene->RegisterOnFocusViews(FSimpleDelegate::CreateSP(this, &FAnimationViewportClient::HandleFocusViews))
308   Вызывает AnimationEditorPreviewScene->RegisterOnPreTick(FSimpleDelegate::CreateSP(this, &FAnimationViewportClient::HandlePreviewScenePreTick))
309   Вызывает AnimationEditorPreviewScene->RegisterOnPostTick(FSimpleDelegate::CreateSP(this, &FAnimationViewportClient::HandlePreviewScenePostTick))
311   Записывает в OnSelectedBonesChangedHandle значение AnimationEditorPreviewScene->RegisterOnSelectedBonesChanged(FOnSelectedBonesChanged::CreateLambda([this](const TArray<FName>&, ESelectInfo::Type) { UpdateBonesToDraw(); }))
318 Вызывает UpdateBonesToDraw()
```

<a id="sym-1069045"></a>

## FAnimationViewportClient::Initialize::__anon0ea2dae30202

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 312 · function

```
FAnimationViewportClient::Initialize::__anon0ea2dae30202(const TArray<FName>&, ESelectInfo::Type)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Вызывает UpdateBonesToDraw()
```

<a id="sym-1069046"></a>

## FAnimationViewportClient::OnToggleAutoAlignFloor

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 321 · function

```
void FAnimationViewportClient::OnToggleAutoAlignFloor()
```

AST · строки 321–327

```
323 Записывает в bAutoAlignFloor значение !bAutoAlignFloor
324 Вызывает UpdateCameraSetup()
326 Вызывает ConfigOption->SetAutoAlignFloorToMesh(bAutoAlignFloor)
```

<a id="sym-1069047"></a>

## FAnimationViewportClient::IsAutoAlignFloor

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 329 · function

```
bool FAnimationViewportClient::IsAutoAlignFloor() const
```

AST · строки 329–332

```
331 Возвращает bAutoAlignFloor
```

<a id="sym-1069048"></a>

## FAnimationViewportClient::OnToggleMuteAudio

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 334 · function

```
void FAnimationViewportClient::OnToggleMuteAudio()
```

AST · строки 334–345

```
336 Объявляет — UWorld* World = PreviewScene->GetWorld();
338 Если (World)
340   Объявляет — bool bNewAllowAudioPlayback = !World->AllowAudioPlayback();
341   Записывает в World->bAllowAudioPlayback значение bNewAllowAudioPlayback
343   Вызывает ConfigOption->SetMuteAudio(!bNewAllowAudioPlayback)
```

<a id="sym-1069049"></a>

## FAnimationViewportClient::IsAudioMuted

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 347 · function

```
bool FAnimationViewportClient::IsAudioMuted() const
```

AST · строки 347–352

```
349 Объявляет — UWorld* World = PreviewScene->GetWorld();
351 Возвращает (World) ? !World->AllowAudioPlayback() : false
```

<a id="sym-1069050"></a>

## FAnimationViewportClient::OnToggleUseAudioAttenuation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 354 · function

```
void FAnimationViewportClient::OnToggleUseAudioAttenuation()
```

AST · строки 354–359

```
356 Объявляет — UAudioEditorSettings* AudioConfigOption = GetMutableDefault<UAudioEditorSettings>();
357 Вызывает check(AudioConfigOption)
358 Вызывает AudioConfigOption->SetUseAudioAttenuation(!AudioConfigOption->IsUsingAudioAttenuation())
```

<a id="sym-1069051"></a>

## FAnimationViewportClient::IsUsingAudioAttenuation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 361 · function

```
bool FAnimationViewportClient::IsUsingAudioAttenuation() const
```

AST · строки 361–366

```
363 Объявляет — const UAudioEditorSettings* AudioConfigOption = GetDefault<UAudioEditorSettings>();
364 Вызывает check(AudioConfigOption)
365 Возвращает AudioConfigOption->IsUsingAudioAttenuation()
```

<a id="sym-1069052"></a>

## FAnimationViewportClient::ToggleRotateCameraToFollowBone

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 368 · function

```
void FAnimationViewportClient::ToggleRotateCameraToFollowBone()
```

AST · строки 368–376

```
370 Записывает в bRotateCameraToFollowBone значение !bRotateCameraToFollowBone
372 Если (!bRotateCameraToFollowBone && GetCameraFollowMode() == EAnimationViewportCameraFollowMode::Bone)
374   Записывает в OrbitRotation значение FQuat::Identity
```

<a id="sym-1069053"></a>

## FAnimationViewportClient::GetShouldRotateCameraToFollowBone

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 378 · function

```
bool FAnimationViewportClient::GetShouldRotateCameraToFollowBone() const
```

AST · строки 378–381

```
380 Возвращает bRotateCameraToFollowBone
```

<a id="sym-1069054"></a>

## FAnimationViewportClient::SetCameraFollowMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 383 · function

```
void FAnimationViewportClient::SetCameraFollowMode(EAnimationViewportCameraFollowMode InCameraFollowMode,FName InBoneName)
```

AST · строки 383–459

```
385 Объявляет — bool bCanFollow = true;
386 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
387 Если (InCameraFollowMode == EAnimationViewportCameraFollowMode::Bone && PreviewMeshComponent)
389   Записывает в bCanFollow значение PreviewMeshComponent->GetBoneIndex(InBoneName) != INDEX_NONE
393 Если (InCameraFollowMode != EAnimationViewportCameraFollowMode::BoneAsCamera && CameraFollowMode == EAnimationViewportCameraFollowMode::BoneAsCamera)
395   Вызывает EnableCameraLock(true)
398 Если (bCanFollow && InCameraFollowMode != EAnimationViewportCameraFollowMode::None)
400   Вызывает ConfigOption->SetViewCameraFollow(AssetEditorToolkitPtr.Pin()->GetEditorName(), InCameraFollowMode, InBoneName, ViewportIndex)
402   Записывает в CameraFollowMode значение InCameraFollowMode
403   Записывает в CameraFollowBoneName значение InBoneName
405   Записывает в bCameraLock значение true
406   Записывает в bUsingOrbitCamera значение InCameraFollowMode != EAnimationViewportCameraFollowMode::BoneAsCamera
407   Записывает в bDisableInput значение InCameraFollowMode == EAnimationViewportCameraFollowMode::BoneAsCamera
409   Если (PreviewMeshComponent != nullptr)
411     Объявляет — FVector LookAtLocation = LastLookAtLocation;
413     Выбор ветви — switch (CameraFollowMode)
415       Ветка EAnimationViewportCameraFollowMode::Bounds
417         Объявляет — const FBoxSphereBounds Bounds = PreviewMeshComponent->CalcGameBounds(PreviewMeshComponent->GetComponentTransform());
418         Записывает в LookAtLocation значение Bounds.Origin
420         Выходит из ближайшего цикла или switch — break;
421       Ветка EAnimationViewportCameraFollowMode::Root
423         Записывает в LookAtLocation значение PreviewMeshComponent->GetBoneTransform(0).GetLocation()
424         Записывает в LookAtLocation.Z значение PreviewMeshComponent->CalcGameBounds(PreviewMeshComponent->GetComponentTransform()).Origin.Z
426         Выходит из ближайшего цикла или switch — break;
427       Ветка EAnimationViewportCameraFollowMode::Bone
429         Записывает в LookAtLocation значение PreviewMeshComponent->GetBoneLocation(InBoneName)
431         Выходит из ближайшего цикла или switch — break;
432       Ветка EAnimationViewportCameraFollowMode::BoneAsCamera
434         Вызывает SetViewLocation(PreviewMeshComponent->GetBoneLocation(CameraFollowBoneName))
435         Вызывает SetViewRotation(PreviewMeshComponent->GetBoneQuaternion(CameraFollowBoneName).Rotator())
437         Выходит из ближайшего цикла или switch — break;
440     Записывает в OrbitRotation значение FQuat::Identity
441     Вызывает SetLookAtLocation(LookAtLocation, bUsingOrbitCamera)
442     Записывает в LastLookAtLocation значение LookAtLocation
446 Иначе
448   Вызывает ConfigOption->SetViewCameraFollow(AssetEditorToolkitPtr.Pin()->GetEditorName(), EAnimationViewportCameraFollowMode::None, NAME_None, ViewportIndex)
450   Записывает в CameraFollowMode значение EAnimationViewportCameraFollowMode::None
451   Записывает в CameraFollowBoneName значение NAME_None
453   Записывает в OrbitRotation значение FQuat::Identity
454   Записывает в bDisableInput значение false
455   Вызывает EnableCameraLock(false)
456   Вызывает FocusViewportOnPreviewMesh(false)
457   Вызывает Invalidate()
```

<a id="sym-1069055"></a>

## FAnimationViewportClient::OnFocusViewportToSelection

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 461 · function

```
void FAnimationViewportClient::OnFocusViewportToSelection()
```

AST · строки 461–488

```
464 Если (CameraFollowMode == EAnimationViewportCameraFollowMode::Root || CameraFollowMode == EAnimationViewportCameraFollowMode::Bone || CameraFollowMode == EAnimationViewportCameraFollowMode::Bounds )
468   Объявляет — int32 SelectedBoneIndex = GetAnimPreviewScene()->GetSelectedBoneIndex();
469   Если (SelectedBoneIndex != INDEX_NONE)
471     Объявляет — const FReferenceSkeleton& ReferenceSkeleton = GetAnimPreviewScene()->GetPreviewMeshComponent()->GetReferenceSkeleton();
472     Объявляет — const FName SelectedBoneName = ReferenceSkeleton.GetBoneName(SelectedBoneIndex);
473     Вызывает check(SelectedBoneName != NAME_None)
474     Записывает в bRotateCameraToFollowBone значение false
475     Вызывает SetCameraFollowMode(EAnimationViewportCameraFollowMode::Bone, SelectedBoneName)
477   Иначе
479     Вызывает SetCameraFollowMode(EAnimationViewportCameraFollowMode::Root, FName())
482 Иначе
484   Вызывает SetCameraFollowMode(EAnimationViewportCameraFollowMode::None)
485   Вызывает FocusViewportOnPreviewMesh(false)
```

<a id="sym-1069056"></a>

## FAnimationViewportClient::GetCameraFollowMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 490 · function

```
EAnimationViewportCameraFollowMode FAnimationViewportClient::GetCameraFollowMode() const
```

AST · строки 490–493

```
492 Возвращает CameraFollowMode
```

<a id="sym-1069057"></a>

## FAnimationViewportClient::GetCameraFollowBoneName

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 495 · function

```
FName FAnimationViewportClient::GetCameraFollowBoneName() const
```

AST · строки 495–498

```
497 Возвращает CameraFollowBoneName
```

<a id="sym-1069058"></a>

## FAnimationViewportClient::GetBoneAsCameraAxis

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 500 · function

```
EAxis::Type FAnimationViewportClient::GetBoneAsCameraAxis(EDirection Direction) const
```

AST · строки 500–511

```
502 Если (Direction == EDirection::Forward)
504   Возвращает BoneAsCameraForward
506 Если (Direction == EDirection::Right)
508   Возвращает BoneAsCameraRight
510 Возвращает BoneAsCameraUp
```

<a id="sym-1069059"></a>

## FAnimationViewportClient::GetBoneAsCameraPositionOffset

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 513 · function

```
UE::Math::TVector<double> FAnimationViewportClient::GetBoneAsCameraPositionOffset() const
```

AST · строки 513–516

```
515 Возвращает BoneAsCameraPositionOffset
```

<a id="sym-1069060"></a>

## FAnimationViewportClient::GetBoneAsCameraRotationOffset

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 518 · function

```
FRotator FAnimationViewportClient::GetBoneAsCameraRotationOffset() const
```

AST · строки 518–521

```
520 Возвращает BoneAsCameraRotationOffset
```

<a id="sym-1069061"></a>

## FAnimationViewportClient::SetBoneAsCameraAxis

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 523 · function

```
void FAnimationViewportClient::SetBoneAsCameraAxis(EDirection Direction,EAxis::Type Axis)
```

AST · строки 523–537

```
525 Если (Direction == EDirection::Forward)
527   Записывает в BoneAsCameraForward значение Axis
529 Иначе
529   Если (Direction == EDirection::Right)
531     Записывает в BoneAsCameraRight значение Axis
533   Иначе
535     Записывает в BoneAsCameraUp значение Axis
```

<a id="sym-1069062"></a>

## FAnimationViewportClient::SetBoneAsCameraPositionOffset

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 539 · function

```
void FAnimationViewportClient::SetBoneAsCameraPositionOffset(UE::Math::TVector<double> Offset)
```

Выполняет присваивание BoneAsCameraPositionOffset из Offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 539–542

```
541 Записывает в BoneAsCameraPositionOffset значение Offset
```

<a id="sym-1069063"></a>

## FAnimationViewportClient::SetBoneAsCameraRotationOffset

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 544 · function

```
void FAnimationViewportClient::SetBoneAsCameraRotationOffset(const FRotator & Offset)
```

Выполняет присваивание BoneAsCameraRotationOffset из Offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в BoneAsCameraRotationOffset значение Offset
```

<a id="sym-1069064"></a>

## FAnimationViewportClient::JumpToDefaultCamera

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 549 · function

```
void FAnimationViewportClient::JumpToDefaultCamera()
```

Передаёт управление FocusViewportOnPreviewMesh с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает FocusViewportOnPreviewMesh(true)
```

<a id="sym-1069065"></a>

## FAnimationViewportClient::SaveCameraAsDefault

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 555 · function

```
void FAnimationViewportClient::SaveCameraAsDefault()
```

AST · строки 555–576

```
557 Объявляет — USkeletalMesh* SkelMesh = GetAnimPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
558 Если (SkelMesh)
560   Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveCameraAsDefault", "Save Camera As Default"));
562   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
563   Вызывает SkelMesh->Modify()
564   Вызывает SkelMesh->SetDefaultEditorCameraLocation(ViewTransform.GetLocation())
565   Вызывает SkelMesh->SetDefaultEditorCameraRotation(ViewTransform.GetRotation())
566   Вызывает SkelMesh->SetDefaultEditorCameraLookAt(ViewTransform.GetLookAt())
567   Вызывает SkelMesh->SetDefaultEditorCameraOrthoZoom(ViewTransform.GetOrthoZoom())
568   Вызывает SkelMesh->SetHasCustomDefaultEditorCamera(true)
571   Объявляет — const FText NotificationText = FText::Format(LOCTEXT("SavedDefaultCamera", "Saved default camera for {0}"), FText::AsCultureInvariant(SkelMesh->GetName()));
572   Объявляет — FNotificationInfo Info(NotificationText);
573   Записывает в Info.ExpireDuration значение 2.0f
574   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1069066"></a>

## FAnimationViewportClient::CanSaveCameraAsDefault

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 578 · function

```
bool FAnimationViewportClient::CanSaveCameraAsDefault() const
```

Результат определяет оператор == для левого операнда CameraFollowMode и правого операнда EAnimationViewportCameraFollowMode::None.

AST · строки 578–581

```
580 Возвращает CameraFollowMode == EAnimationViewportCameraFollowMode::None
```

<a id="sym-1069067"></a>

## FAnimationViewportClient::ClearDefaultCamera

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 583 · function

```
void FAnimationViewportClient::ClearDefaultCamera()
```

AST · строки 583–599

```
585 Объявляет — USkeletalMesh* SkelMesh = GetAnimPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
586 Если (SkelMesh)
588   Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearDefaultCamera", "Clear Default Camera"));
590   Вызывает SkelMesh->Modify()
591   Вызывает SkelMesh->SetHasCustomDefaultEditorCamera(false)
594   Объявляет — const FText NotificationText = FText::Format(LOCTEXT("ClearedDefaultCamera", "Cleared default camera for {0}"), FText::AsCultureInvariant(SkelMesh->GetName()));
595   Объявляет — FNotificationInfo Info(NotificationText);
596   Записывает в Info.ExpireDuration значение 2.0f
597   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1069068"></a>

## FAnimationViewportClient::HasDefaultCameraSet

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 601 · function

```
bool FAnimationViewportClient::HasDefaultCameraSet() const
```

AST · строки 601–605

```
603 Объявляет — USkeletalMesh* SkelMesh = GetAnimPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
604 Возвращает (SkelMesh && SkelMesh->GetHasCustomDefaultEditorCamera())
```

<a id="sym-1069069"></a>

## DisableAllBodiesSimulatePhysics

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 607 · function

```
void DisableAllBodiesSimulatePhysics(UDebugSkelMeshComponent * PreviewMeshComponent)
```

AST · строки 607–617

```
610 Цикл — for (int32 BodyIdx = 0; BodyIdx < PreviewMeshComponent->Bodies.Num(); ++BodyIdx)
612   Если (FBodyInstance* BodyInst = PreviewMeshComponent->Bodies[BodyIdx])
614     Вызывает BodyInst->SetInstanceSimulatePhysics(false)
```

<a id="sym-1069070"></a>

## FAnimationViewportClient::HandleSkeletalMeshChanged

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 619 · function

```
void FAnimationViewportClient::HandleSkeletalMeshChanged(USkeletalMesh * OldSkeletalMesh,USkeletalMesh * NewSkeletalMesh)
```

AST · строки 619–672

```
622 Если (OldSkeletalMesh)
624   Вызывает OldSkeletalMesh->GetOnMeshChanged().Remove(OnMeshChangedDelegateHandle)
627 Если (NewSkeletalMesh)
629   Записывает в OnMeshChangedDelegateHandle значение NewSkeletalMesh->GetOnMeshChanged().AddSP(this, &FAnimationViewportClient::HandleOnMeshChanged)
632 Если (OldSkeletalMesh != NewSkeletalMesh || NewSkeletalMesh == nullptr)
634   Если (!bInitiallyFocused)
636     Вызывает FocusViewportOnPreviewMesh(true)
637     Записывает в bInitiallyFocused значение true
640   Вызывает UpdateCameraSetup()
644 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
645 Объявляет — UPhysicsAsset* PhysAsset = PreviewMeshComponent->GetPhysicsAsset();
646 Если (PhysAsset)
648   Вызывает PhysAsset->InvalidateAllPhysicsMeshes()
650   Если (OnPhysicsCreatedDelegateHandle.IsValid())
652     Вызывает PreviewMeshComponent->UnregisterOnPhysicsCreatedDelegate(OnPhysicsCreatedDelegateHandle)
653     Вызывает OnPhysicsCreatedDelegateHandle.Reset()
657   Записывает в OnPhysicsCreatedDelegateHandle значение PreviewMeshComponent->RegisterOnPhysicsCreatedDelegate(FOnSkelMeshPhysicsCreated::CreateSP(this, &FAnimationViewportClient::HandleOnSkelMeshPhysicsCreated))
659   Вызывает PreviewMeshComponent->TermArticulated()
660   Вызывает PreviewMeshComponent->InitArticulated(GetWorld()->GetPhysicsScene())
661   Если (PreviewMeshComponent->CanOverrideCollisionProfile())
664     Объявляет — static FName CollisionProfileName(TEXT("PhysicsActor"));
665     Вызывает PreviewMeshComponent->SetCollisionProfileName(CollisionProfileName)
669 Вызывает UpdateBonesToDraw()
671 Вызывает Invalidate()
```

<a id="sym-1069071"></a>

## FAnimationViewportClient::HandleOnMeshChanged

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 674 · function

```
void FAnimationViewportClient::HandleOnMeshChanged()
```

AST · строки 674–679

```
676 Вызывает UpdateCameraSetup()
677 Вызывает UpdateBonesToDraw()
678 Вызывает Invalidate()
```

<a id="sym-1069072"></a>

## FAnimationViewportClient::HandleOnSkelMeshPhysicsCreated

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 681 · function

```
void FAnimationViewportClient::HandleOnSkelMeshPhysicsCreated()
```

AST · строки 681–688

```
683 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
685 Вызывает PreviewMeshComponent->SetPhysicsBlendWeight(0.f)
686 Вызывает PreviewMeshComponent->SetSimulatePhysics(false)
687 Вызывает DisableAllBodiesSimulatePhysics(PreviewMeshComponent)
```

<a id="sym-1069073"></a>

## FAnimationViewportClient::Draw

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 690 · function

```
void FAnimationViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST с фрагментами · строки 690–794

```
692 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
693 Если (!UE::Private::CanDrawPreviewComponents(PreviewMeshComponents))
695   Завершает вызов без значения
698 Вызывает UpdateBonesToDraw()
700 Вызывает FEditorViewportClient::Draw(View, PDI)
703 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
705   Объявляет — const bool bValidComponent = PreviewMeshComponent != nullptr;
706   Объявляет — const bool bValidSkeletalMesh = bValidComponent && PreviewMeshComponent->GetSkeletalMeshAsset() != nullptr;
708   Если (bValidComponent && bValidSkeletalMesh && !PreviewMeshComponent->GetSkeletalMeshAsset()->IsCompiling())
711     Вызывает check( !(GetAnimPreviewScene()->GetSelectedBoneIndex() != INDEX_NONE && GetAnimPreviewScene()->GetSelectedSocket().IsValid() ) )
713     Объявляет — const FReferenceSkeleton& RefSkeleton = PreviewMeshComponent->GetReferenceSkeleton();
714     Объявляет — const TArray<FBoneIndexType>& DrawBoneIndices = PreviewMeshComponent->GetDrawBoneIndices();
717     Если ( GetBoneDrawMode() != EBoneDrawMode::None )
719       Вызывает DrawMeshBones(PreviewMeshComponent, PDI)
723     Если (PreviewMeshComponent->bDisplayRawAnimation )
725       Вызывает DrawMeshBonesUncompressedAnimation(PreviewMeshComponent, PDI)
727     Если (PreviewMeshComponent->NonRetargetedSpaceBases.Num() > 0 )
729       Вызывает DrawMeshBonesNonRetargetedAnimation(PreviewMeshComponent, PDI)
731     Если (PreviewMeshComponent->bDisplayAdditiveBasePose )
733       Вызывает DrawMeshBonesAdditiveBasePose(PreviewMeshComponent, PDI)
735     Если (PreviewMeshComponent->bDisplayBakedAnimation)
737       Вызывает DrawMeshBonesBakedAnimation(PreviewMeshComponent, PDI)
739     Если (PreviewMeshComponent->bDisplaySourceAnimation)
741       Вызывает DrawMeshBonesSourceRawAnimation(PreviewMeshComponent, PDI)
744     Вызывает DrawWatchedPoses(PreviewMeshComponent, PDI)
746     Вызывает PreviewMeshComponent->DebugDrawClothing(PDI)
749     Если (PreviewMeshComponent->bDrawSockets )
751       Если (PreviewMeshComponent->bSkeletonSocketsVisible && PreviewMeshComponent->GetSkeletalMeshAsset()->GetSkeleton() )
753         Вызывает DrawSockets(PreviewMeshComponent, MutableView(PreviewMeshComponent->GetSkeletalMeshAsset()->GetSkeleton()->Sockets), GetAnimPreviewScene()->GetSelectedSocket(), PDI, true)
756       Если ( PreviewMeshComponent->bMeshSocketsVisible )
758         Вызывает DrawSockets(PreviewMeshComponent, MutableView(PreviewMeshComponent->GetSkeletalMeshAsset()->GetMeshOnlySocketList()), GetAnimPreviewScene()->GetSelectedSocket(), PDI, false)
762     Если (PreviewMeshComponent->bDrawAttributes)
764       Вызывает DrawAttributes(PreviewMeshComponent, PDI)
767     Вызывает DrawNotifies(PreviewMeshComponent, PDI)
769     Вызывает DrawRootMotionTrajectory(PreviewMeshComponent, PDI)
771     Вызывает DrawAssetUserData(PDI)
773   Иначе
773     Если (bValidComponent && !bValidSkeletalMesh)
775       Если (const USkeleton* Skeleton = GetPreviewScene()->GetPersonaToolkit()->GetSkeleton())
777         Вызывает DrawBonesFromSkeleton(PreviewMeshComponent, Skeleton, PreviewMeshComponent->BonesOfInterest, PDI)
782 Если (bFocusOnDraw)
784   Записывает в bFocusOnDraw значение false
785   Вызывает FocusViewportOnPreviewMesh(bFocusUsingCustomCamera)
789 Объявляет — FAssetEditorOptions& Options = ConfigOption->GetAssetEditorOptions(AssetEditorToolkitPtr.Pin()->GetEditorName());
790 Если (Options.ViewportConfigs[ViewportIndex].CameraFollowMode != CameraFollowMode)
792   Вызывает SetCameraFollowMode(Options.ViewportConfigs[ViewportIndex].CameraFollowMode, Options.ViewportConfigs[ViewportIndex].CameraFollowBoneName)
```

<a id="sym-1069074"></a>

## FAnimationViewportClient::DrawCanvas

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 796 · function

```
void FAnimationViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 796–853

```
798 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
799 Если (!UE::Private::CanDrawPreviewComponents(PreviewMeshComponents))
801   Завершает вызов без значения
804 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
806 Объявляет — UWorld* World = nullptr;
808 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
810   Если (!PreviewMeshComponent)
812     Переходит к следующей итерации — continue;
816   Если (PreviewMeshComponent->bShowBoneNames)
818     Вызывает ShowBoneNames(&Canvas, &View, PreviewMeshComponent)
822   Если (PreviewMeshComponent->bDrawAttributes)
824     Вызывает ShowAttributeNames(&Canvas, &View, PreviewMeshComponent)
827   Вызывает DrawCanvasNotifies(PreviewMeshComponent, Canvas, View)
829   Вызывает DrawCanvasAssetUserData(Canvas, View)
831   Если (bDrawUVs)
833     Вызывает DrawUVsForMesh(Viewport, &Canvas, 1, PreviewMeshComponent)
837   Вызывает PreviewMeshComponent->DebugDrawClothingTexts(&Canvas, &View)
839   Если (World == nullptr)
841     Записывает в World значение PreviewMeshComponent->GetWorld()
845 Ветка препроцессора — #if !(UE_BUILD_TEST)
846   Если (World && GEngine->bEnableOnScreenDebugMessagesDisplay && GEngine->bEnableOnScreenDebugMessages && CVarShowEngineDebugMessageOnAnimViewport->GetBool())
848     Объявляет — constexpr int32 MessageX = 20;
849     Объявляет — constexpr int32 MessageY = 65;
850     Вызывает GEngine->DrawOnscreenDebugMessages(World, Viewport, &Canvas, nullptr, MessageX, MessageY)
```

<a id="sym-1069075"></a>

## FAnimationViewportClient::DrawUVsForMesh

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 855 · function

```
void FAnimationViewportClient::DrawUVsForMesh(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos,UDebugSkelMeshComponent * PreviewMeshComponent)
```

AST · строки 855–868

```
857 Если (!PreviewMeshComponent || !PreviewMeshComponent->GetSkeletalMeshAsset() || PreviewMeshComponent->GetSkeletalMeshAsset()->IsCompiling())
859   Завершает вызов без значения
863 Объявляет — const uint32 LODLevel = FMath::Clamp(PreviewMeshComponent->GetForcedLOD() - 1, 0, PreviewMeshComponent->GetSkeletalMeshAsset()->GetLODNum() - 1);
865 Объявляет — TArray<FVector2D> SelectedEdgeTexCoords;
867 Вызывает DrawUVs(InViewport, InCanvas, InTextYPos, LODLevel, UVChannelToDraw, SelectedEdgeTexCoords, nullptr, &PreviewMeshComponent->GetSkeletalMeshRenderData()->LODRenderData[LODLevel] )
```

<a id="sym-1069076"></a>

## FAnimationViewportClient::Tick

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 870 · function

```
void FAnimationViewportClient::Tick(float DeltaSeconds)
```

AST · строки 870–901

```
873 Если (GetAnimPreviewScene()->GetPreviewMeshComponent() && GetAnimPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset() && GetAnimPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()->IsCompiling())
877   Завершает вызов без значения
880 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
882 Вызывает GetAnimPreviewScene()->FlagTickable()
884 Вызывает TimecodeDisplay.Reset()
885 Если (GetAnimPreviewScene()->IsShowTimecode())
887   Объявляет — UAnimationAsset* AnimationAsset = GetAnimPreviewScene()->GetPreviewAnimationAsset();
888   Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset))
890     Объявляет — FName BoneName = UAnimationBlueprintLibrary::FindBoneNameWithTimecodeAttributes(AnimSequence);
892     Объявляет — FString SlateName;
893     Объявляет — FQualifiedFrameTime QualifiedFrameTime;
894     Объявляет — TOptional<float> PlayPosition = GetAnimPreviewScene()->GetCurrentTime();
895     Если (PlayPosition && UAnimationBlueprintLibrary::EvaluateBoneTimecodeAndSlateAttributesAtTime(BoneName, AnimSequence, *PlayPosition, QualifiedFrameTime, SlateName))
897       Записывает в TimecodeDisplay значение {QualifiedFrameTime, SlateName}
```

<a id="sym-1069077"></a>

## FAnimationViewportClient::HandlePreviewScenePreTick

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 903 · function

```
void FAnimationViewportClient::HandlePreviewScenePreTick()
```

AST · строки 903–905

```
904 Пустое тело функции.
```

<a id="sym-1069078"></a>

## FAnimationViewportClient::HandlePreviewScenePostTick

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 907 · function

```
void FAnimationViewportClient::HandlePreviewScenePostTick()
```

AST · строки 907–995

```
909 Если (UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent())
911   Объявляет — const bool bInBoneOrbitMode = CameraFollowMode != EAnimationViewportCameraFollowMode::None;
912   Если (IsTracking())
914     Если (const UAnimSingleNodeInstance* SingleNodeInstance = PreviewMeshComponent->GetSingleNodeInstance())
916       Если (SingleNodeInstance->IsPlaying() && GetDefault<UPersonaOptions>()->bPauseAnimationOnCameraMove)
918         Вызывает PreviewMeshComponent->Stop()
919         Записывает в bResumeAfterTracking значение true
920         Завершает вызов без значения
924   Иначе
924     Если (bResumeAfterTracking)
926       Вызывает PreviewMeshComponent->Play(true)
927       Записывает в bResumeAfterTracking значение false
930   Если (CameraFollowMode != EAnimationViewportCameraFollowMode::None)
932     Объявляет — FVector LookAtLocation = LastLookAtLocation;
934     Выбор ветви — switch(CameraFollowMode)
936       Ветка EAnimationViewportCameraFollowMode::Bounds
938         Объявляет — const FBoxSphereBounds Bounds = PreviewMeshComponent->CalcGameBounds(PreviewMeshComponent->GetComponentTransform());
939         Записывает в LookAtLocation значение Bounds.Origin
941         Выходит из ближайшего цикла или switch — break;
942       Ветка EAnimationViewportCameraFollowMode::Root
944         Записывает в LookAtLocation значение PreviewMeshComponent->GetBoneTransform(0).GetLocation()
945         Записывает в LookAtLocation.Z значение PreviewMeshComponent->CalcGameBounds(PreviewMeshComponent->GetComponentTransform()).Origin.Z
947         Выходит из ближайшего цикла или switch — break;
948       Ветка EAnimationViewportCameraFollowMode::Bone
950         Объявляет — const int32 BoneIndex = PreviewMeshComponent->GetBoneIndex(CameraFollowBoneName);
951         Если (BoneIndex != INDEX_NONE)
953           Записывает в LookAtLocation значение PreviewMeshComponent->GetBoneTransform(BoneIndex).GetLocation()
955           Если (GetShouldRotateCameraToFollowBone())
957             Записывает в OrbitRotation значение PreviewMeshComponent->GetBoneQuaternion(CameraFollowBoneName) * FQuat(FVector(0.0f, 1.0f, 0.0f), PI * 0.5f)
960         Иначе
962           Вызывает SetCameraFollowMode(EAnimationViewportCameraFollowMode::None)
963           Завершает вызов без значения
966         Выходит из ближайшего цикла или switch — break;
967       Ветка EAnimationViewportCameraFollowMode::BoneAsCamera
969         Объявляет — const int32 BoneIndex = PreviewMeshComponent->GetBoneIndex(CameraFollowBoneName);
970         Если (BoneIndex != INDEX_NONE)
972           Объявляет — FTransform BoneTransform = PreviewMeshComponent->GetBoneTransform(CameraFollowBoneName);
974           Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
976           Объявляет — const FVector Forward = BoneTransform.GetUnitAxis(BoneAsCameraForward);
977           Объявляет — const FVector Right = BoneTransform.GetUnitAxis(BoneAsCameraRight);
978           Объявляет — const FVector Up = BoneTransform.GetUnitAxis(BoneAsCameraUp);
979           Объявляет — const FVector Origin = BoneTransform.GetTranslation() + BoneAsCameraPositionOffset;
980           Объявляет — FTransform NewViewTransform = FTransform(Forward, Right, Up, Origin);
981           Вызывает NewViewTransform.SetRotation(BoneAsCameraRotationOffset.Quaternion() * NewViewTransform.Rotator().Quaternion())
983           Вызывает ViewTransform.SetLocation(NewViewTransform.GetLocation())
984           Вызывает ViewTransform.SetRotation(NewViewTransform.GetRotation().Rotator())
987         Выходит из ближайшего цикла или switch — break;
990     Объявляет — const FVector Offset = LookAtLocation - LastLookAtLocation;
991     Вызывает SetLookAtLocation(GetLookAtLocation() + Offset)
992     Записывает в LastLookAtLocation значение LookAtLocation
```

<a id="sym-1069079"></a>

## FAnimationViewportClient::SetCameraTargetLocation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 997 · function

```
void FAnimationViewportClient::SetCameraTargetLocation(const FSphere & BoundSphere,float DeltaSeconds)
```

AST · строки 997–1011

```
999 Объявляет — FVector OldViewLoc = GetViewLocation();
1000 Объявляет — FMatrix EpicMat = FTranslationMatrix(-GetViewLocation());
1001 Записывает в EpicMat значение EpicMat * FInverseRotationMatrix(GetViewRotation())
1002 Объявляет — FMatrix CamRotMat = EpicMat.InverseFast();
1003 Объявляет — FVector CamDir = FVector(CamRotMat.M[0][0],CamRotMat.M[0][1],CamRotMat.M[0][2]);
1004 Объявляет — FVector NewViewLocation = BoundSphere.Center - BoundSphere.W * 2 * CamDir;
1006 Записывает в NewViewLocation.X значение FMath::FInterpTo(OldViewLoc.X, NewViewLocation.X, (FVector::FReal)DeltaSeconds, FollowCamera_InterpSpeed)
1007 Записывает в NewViewLocation.Y значение FMath::FInterpTo(OldViewLoc.Y, NewViewLocation.Y, (FVector::FReal)DeltaSeconds, FollowCamera_InterpSpeed)
1008 Записывает в NewViewLocation.Z значение FMath::FInterpTo(OldViewLoc.Z, NewViewLocation.Z, (FVector::FReal)DeltaSeconds, FollowCamera_InterpSpeed_Z)
1010 Вызывает SetViewLocation( NewViewLocation )
```

<a id="sym-1069080"></a>

## FAnimationViewportClient::ShowBoneNames

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1013 · function

```
void FAnimationViewportClient::ShowBoneNames(FCanvas * Canvas,FSceneView * View,UDebugSkelMeshComponent * PreviewMeshComponent)
```

AST · строки 1013–1104

```
1015 Если (!(PreviewMeshComponent && PreviewMeshComponent->MeshObject))
1017   Завершает вызов без значения
1021 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = PreviewMeshComponent->GetSkeletalMeshRenderData();
1022 Вызывает check(SkelMeshRenderData)
1023 Объявляет — const int32 LODIndex = FMath::Clamp(PreviewMeshComponent->GetPredictedLODLevel(), 0, SkelMeshRenderData->LODRenderData.Num()-1);
1024 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[ LODIndex ];
1027 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = PreviewMeshComponent->GetReferenceSkeleton();
1028 Если (ReferenceSkeleton.GetNum() < LODData.RequiredBones.Num())
1030   Завершает вызов без значения
1033 Объявляет — const int32 HalfX = static_cast<int32>(Viewport->GetSizeXY().X / 2 / GetDPIScale());
1034 Объявляет — const int32 HalfY = static_cast<int32>(Viewport->GetSizeXY().Y / 2 / GetDPIScale());
1036 Цикл — for (int32 i=0; i< LODData.RequiredBones.Num(); i++)
1038   Объявляет — const int32 BoneIndex = LODData.RequiredBones[i];
1040   Если (!BonesToDraw.IsValidIndex(BoneIndex) || !BonesToDraw[BoneIndex])
1042     Переходит к следующей итерации — continue;
1046   Если (PreviewMeshComponent == GetAnimPreviewScene()->GetPreviewMeshComponent() && GetAnimPreviewScene()->GetSelectedBoneIndex() == BoneIndex)
1048     Переходит к следующей итерации — continue;
1052   Если ((PreviewMeshComponent->GetSectionPreview() >= 0) && !LODData.RenderSections[PreviewMeshComponent->GetSectionPreview()].BoneMap.Contains(BoneIndex))
1054     Переходит к следующей итерации — continue;
1056   Если ((PreviewMeshComponent->GetMaterialPreview() >= 0))
1058     Объявляет — TArray<int32> FoundSectionIndex;
1059     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); ++SectionIndex)
1061       Если (LODData.RenderSections[SectionIndex].MaterialIndex == PreviewMeshComponent->GetMaterialPreview())
1063         Вызывает FoundSectionIndex.Add(SectionIndex)
1064         Выходит из ближайшего цикла или switch — break;
1067     Если (FoundSectionIndex.Num() > 0)
1069       Объявляет — bool PreviewSectionContainBoneIndex = false;
1070       Перебор — for (int32 SectionIndex : FoundSectionIndex)
1072         Если (LODData.RenderSections[SectionIndex].BoneMap.Contains(BoneIndex))
1074           Записывает в PreviewSectionContainBoneIndex значение true
1075           Выходит из ближайшего цикла или switch — break;
1078       Если (!PreviewSectionContainBoneIndex)
1080         Переходит к следующей итерации — continue;
1085   Объявляет — const FColor BoneColor = FColor::White;
1086   Если (BoneColor.A != 0)
1088     Объявляет — const FVector BonePos = PreviewMeshComponent->GetComponentTransform().TransformPosition(PreviewMeshComponent->GetDrawTransform(BoneIndex).GetLocation());
1090     Объявляет — const FPlane proj = View->Project(BonePos);
1091     Если (proj.W > 0.f)
1093       Объявляет — const int32 XPos = static_cast<int32>(HalfX + ( HalfX * proj.X ));
1094       Объявляет — const int32 YPos = static_cast<int32>(HalfY + ( HalfY * (proj.Y * -1) ));
1096       Объявляет — const FName BoneName = ReferenceSkeleton.GetBoneName(BoneIndex);
1097       Объявляет — const FString BoneString = FString::Printf( TEXT("%d: %s"), BoneIndex, *BoneName.ToString() );
1098       Объявляет — FCanvasTextItem TextItem( FVector2D( XPos, YPos), FText::FromString( BoneString ), GEngine->GetSmallFont(), BoneColor );
1099       Вызывает TextItem.EnableShadow(FLinearColor::Black)
1100       Вызывает Canvas->DrawItem( TextItem )
```

<a id="sym-1069081"></a>

## FAnimationViewportClient::ShowAttributeNames

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1106 · function

```
void FAnimationViewportClient::ShowAttributeNames(FCanvas * Canvas,FSceneView * View,UDebugSkelMeshComponent * MeshComponent) const
```

AST · строки 1106–1147

```
1108 Если (!MeshComponent || !MeshComponent->GetSkeletalMeshAsset())
1110   Завершает вызов без значения
1113 Объявляет — const int32 HalfX = static_cast<int32>(Viewport->GetSizeXY().X / 2 / GetDPIScale());
1114 Объявляет — const int32 HalfY = static_cast<int32>(Viewport->GetSizeXY().Y / 2 / GetDPIScale());
1116 Объявляет — const UE::Anim::FMeshAttributeContainer& Attributes = MeshComponent->GetCustomAttributes();
1118 Объявляет — const int32 TransformAnimationAttributeTypeIndex = Attributes.FindTypeIndex(FTransformAnimationAttribute::StaticStruct());
1119 Если (TransformAnimationAttributeTypeIndex != INDEX_NONE)
1121   Объявляет — const TArray<UE::Anim::FAttributeId, FDefaultAllocator>& AttributeIdentifiers = Attributes.GetKeys(TransformAnimationAttributeTypeIndex);
1122   Объявляет — const TArray<UE::Anim::TWrappedAttribute<FDefaultAllocator>>& AttributeValues = Attributes.GetValues(TransformAnimationAttributeTypeIndex);
1123   Вызывает check(AttributeIdentifiers.Num() == AttributeValues.Num())
1125   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeValues.Num(); ++AttributeIndex)
1127     Если (const FTransformAnimationAttribute* AttributeValue = AttributeValues[AttributeIndex].GetPtr<FTransformAnimationAttribute>())
1129       Объявляет — const UE::Anim::FAttributeId& AttributeIdentifier = AttributeIdentifiers[AttributeIndex];
1131       Объявляет — const FTransform AttributeParentTransform = MeshComponent->GetDrawTransform(AttributeIdentifier.GetIndex()) * MeshComponent->GetComponentTransform();
1132       Объявляет — const FTransform AttributeTransform = AttributeValue->Value * AttributeParentTransform;
1134       Объявляет — const FPlane proj = View->Project(AttributeTransform.GetLocation());
1135       Если (proj.W > 0.f)
1137         Объявляет — const int32 XPos = HalfX + static_cast<int32>(HalfX * proj.X);
1138         Объявляет — const int32 YPos = HalfY + static_cast<int32>(HalfY * (proj.Y * -1));
1140         Объявляет — FCanvasTextItem TextItem(FVector2D(XPos, YPos), FText::FromName(AttributeIdentifier.GetName()), GEngine->GetSmallFont(), FLinearColor(0.0f, 1.0f, 1.0f));
1141         Вызывает TextItem.EnableShadow(FLinearColor::Black)
1142         Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-1069082"></a>

## FAnimationViewportClient::ShouldDisplayAdditiveScaleErrorMessage

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1149 · function

```
bool FAnimationViewportClient::ShouldDisplayAdditiveScaleErrorMessage() const
```

AST · строки 1149–1168

```
1151 Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(GetAnimPreviewScene()->GetPreviewAnimationAsset());
1152 Если (AnimSequence)
1154   Если (AnimSequence->IsValidAdditive() && AnimSequence->RefPoseSeq)
1156     Объявляет — FGuid AnimSeqGuid = AnimSequence->RefPoseSeq->GetDataModel()->GenerateGuid();
1157     Если (RefPoseGuid != AnimSeqGuid)
1159       Записывает в RefPoseGuid значение AnimSeqGuid
1160       Записывает в bDoesAdditiveRefPoseHaveZeroScale значение AnimSequence->DoesSequenceContainZeroScale()
1162     Возвращает bDoesAdditiveRefPoseHaveZeroScale
1166 Вызывает RefPoseGuid.Invalidate()
1167 Возвращает false
```

<a id="sym-1069083"></a>

## ConcatenateLine

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1170 · prototype

```
FText ConcatenateLine(const FText & InText,const FText & InNewLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1069084"></a>

## FAnimationViewportClient::GetDisplayInfo

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1172 · function

```
FText FAnimationViewportClient::GetDisplayInfo(bool bDisplayAllInfo) const
```

AST · строки 1172–1555

```
1174 Объявляет — FText TextValue;
1176 Объявляет — const UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
1177 Объявляет — const UEditorPerProjectUserSettings* PerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
1178 Объявляет — const int32 ProfileIndex = Settings->Profiles.IsValidIndex(PerProjectUserSettings->AssetViewerProfileIndex) ? PerProjectUserSettings->AssetViewerProfileIndex : 0;
1181 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
1182 Если (PreviewMeshComponent == nullptr || PreviewMeshComponent->GetSkeletalMeshAsset() == nullptr || PreviewMeshComponent->GetSkeletalMeshAsset()->IsCompiling())
1184   Возвращает FText()
1187 Если (ShouldDisplayAdditiveScaleErrorMessage())
1189   Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("AdditiveRefPoseWarning", "<AnimViewport.WarningText>Additive ref pose contains scales of 0.0, this can cause additive animations to not give the desired results</>"))
1192 Если (PreviewMeshComponent->GetSkeletalMeshAsset()->GetMorphTargets().Num() > 0)
1194   Объявляет — TArray<UMaterial*> ProcessedMaterials;
1195   Объявляет — TArray<UMaterial*> MaterialsThatNeedMorphFlagOn;
1196   Объявляет — TArray<UMaterial*> MaterialsThatNeedSaving;
1198   Объявляет — const TIndirectArray<FSkeletalMeshLODModel>& LODModels = PreviewMeshComponent->GetSkeletalMeshAsset()->GetImportedModel()->LODModels;
1199   Объявляет — const TArray<FSkeletalMaterial>& SkeletalMeshMaterials = PreviewMeshComponent->GetSkeletalMeshAsset()->GetMaterials();
1200   Объявляет — int32 LodNumber = LODModels.Num();
1201   Объявляет — TArray<UMaterialInterface*> MaterialUsingMorphTarget;
1202   Перебор — for (UMorphTarget *MorphTarget : PreviewMeshComponent->GetSkeletalMeshAsset()->GetMorphTargets())
1204     Если (MorphTarget == nullptr)
1206       Переходит к следующей итерации — continue;
1208     Перебор — for (const FMorphTargetLODModel& MorphTargetLODModel : MorphTarget->GetMorphLODModels())
1210       Перебор — for (int32 SectionIndex : MorphTargetLODModel.SectionIndices)
1212         Цикл — for (int32 LodIdx = 0; LodIdx < LodNumber; LodIdx++)
1214           Объявляет — const TArray<int32>& LODMaterialMap = PreviewMeshComponent->GetSkeletalMeshAsset()->GetLODInfo(LodIdx)->LODMaterialMap;
1215           Объявляет — const FSkeletalMeshLODModel& LODModel = LODModels[LodIdx];
1216           Если (LODModel.Sections.IsValidIndex(SectionIndex))
1218             Объявляет — int32 SectionMaterialIndex = LODModel.Sections[SectionIndex].MaterialIndex;
1219             Если (LODMaterialMap.IsValidIndex(SectionIndex) && LODMaterialMap[SectionIndex] != INDEX_NONE)
1221               Записывает в SectionMaterialIndex значение LODMaterialMap[SectionIndex]
1223             Если (SkeletalMeshMaterials.IsValidIndex(SectionMaterialIndex))
1225               Вызывает MaterialUsingMorphTarget.AddUnique(SkeletalMeshMaterials[SectionMaterialIndex].MaterialInterface)
1233   Цикл — for (int i = 0; i < PreviewMeshComponent->GetNumMaterials(); ++i)
1235     Если (UMaterialInterface* MaterialInterface = PreviewMeshComponent->GetMaterial(i))
1237       Объявляет — UMaterial* Material = MaterialInterface->GetMaterial();
1238       Если ((Material != nullptr) && !ProcessedMaterials.Contains(Material))
1240         Вызывает ProcessedMaterials.Add(Material)
1241         Если (MaterialUsingMorphTarget.Contains(MaterialInterface) && !Material->GetUsageByFlag(MATUSAGE_MorphTargets))
1243           Вызывает MaterialsThatNeedMorphFlagOn.Add(Material)
1245         Иначе
1245           Если (Material->IsUsageFlagDirty(MATUSAGE_MorphTargets))
1247             Вызывает MaterialsThatNeedSaving.Add(Material)
1253   Если (MaterialsThatNeedMorphFlagOn.Num() > 0)
1255     Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("MorphSupportNeeded", "<AnimViewport.WarningText>The following materials need morph support ('Used with Morph Targets' in material editor):</>"))
1257     Цикл — for(auto Iter = MaterialsThatNeedMorphFlagOn.CreateIterator(); Iter; ++Iter)
1259       Записывает в TextValue значение ConcatenateLine(TextValue,FText::FromString((*Iter)->GetPathName()))
1263   Если (MaterialsThatNeedSaving.Num() > 0)
1265     Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("MaterialsNeedSaving", "<AnimViewport.WarningText>The following materials need saving to fully support morph targets:</>"))
1267     Цикл — for(auto Iter = MaterialsThatNeedSaving.CreateIterator(); Iter; ++Iter)
1269       Записывает в TextValue значение ConcatenateLine(TextValue, FText::FromString((*Iter)->GetPathName()))
1274 Объявляет — UAnimPreviewInstance* PreviewInstance = PreviewMeshComponent->PreviewInstance;
1275 Если ( PreviewInstance )
1278   Если (UAnimSequence* Sequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset()))
1280     Если (Sequence->IsCompressedDataOutOfDate())
1282       Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("ApplyToCompressedDataWarning", "<AnimViewport.WarningText>Animation is being edited. To apply to compressed data (and recalculate baked additives), click \"Apply\"</>"))
1286   Объявляет — UAnimCompositeBase* CompositeBase = Cast<UAnimCompositeBase>(PreviewInstance->GetCurrentAsset());
1287   Если (CompositeBase && !CompositeBase->GetCommonTargetFrameRate().IsValid())
1289     Объявляет — FString AssetString;
1290     Объявляет — TArray<UAnimationAsset*> Assets;
1291     Если (CompositeBase->GetAllAnimationSequencesReferred(Assets, false))
1293       Перебор — for (const UAnimationAsset* AnimAsset : Assets)
1295         Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(AnimAsset))
1297           Вызывает AssetString.Append(FString::Printf(TEXT("\n\t<AnimViewport.WarningText>%s - %s</>"), *AnimSequenceBase->GetName(), *AnimSequenceBase->GetSamplingFrameRate().ToPrettyText().ToString()))
1302     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("IncompatibleFrameRatesCompositeWarning", "<AnimViewport.WarningText>{0} is composed of assets with incompatible framerates:</>{1}"), CompositeBase->GetClass()->GetDisplayNameText(), FText::FromString(AssetString)))
1306 Если (PreviewMeshComponent->IsUsingInGameBounds())
1308   Если (!PreviewMeshComponent->CheckIfBoundsAreCorrrect())
1310     Если ( PreviewMeshComponent->GetPhysicsAsset() == nullptr )
1312       Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("NeedToSetupPhysicsAssetForAccurateBounds", "<AnimViewport.WarningText>You may need to setup Physics Asset to use more accurate bounds</>"))
1314     Иначе
1316       Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("NeedToSetupBoundsInPhysicsAsset", "<AnimViewport.WarningText>You need to setup bounds in Physics Asset to include whole mesh</>"))
1321 Если (PreviewMeshComponent != nullptr && PreviewMeshComponent->MeshObject != nullptr)
1323   Если (bDisplayAllInfo)
1325     Объявляет — FSkeletalMeshRenderData* SkelMeshResource = PreviewMeshComponent->GetSkeletalMeshRenderData();
1326     Вызывает check(SkelMeshResource)
1329     Объявляет — int32 NumBonesInUse;
1330     Объявляет — int32 NumBonesMappedToVerts;
1331     Объявляет — int32 NumSectionsInUse;
1333     Объявляет — const int32 LODIndex = FMath::Clamp(PreviewMeshComponent->GetPredictedLODLevel(), 0, SkelMeshResource->LODRenderData.Num() - 1);
1334     Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[LODIndex];
1336     Записывает в NumBonesInUse значение LODData.RequiredBones.Num()
1337     Записывает в NumBonesMappedToVerts значение LODData.ActiveBoneIndices.Num()
1338     Записывает в NumSectionsInUse значение LODData.RenderSections.Num()
1341     Объявляет — uint32 NumTotalTriangles = 0;
1342     Объявляет — int32 NumSections = LODData.RenderSections.Num();
1343     Цикл — for(int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
1345       Обновляет NumTotalTriangles операцией += с LODData.RenderSections[SectionIndex].NumTriangles
1348     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("MeshInfoFormat", "LOD: {0}, Bones: {1} (Mapped to Vertices: {2}), Polys: {3}"), FText::AsNumber(LODIndex), FText::AsNumber(NumBonesInUse), FText::AsNumber(NumBonesMappedToVerts), FText::AsNumber(NumTotalTriangles)))
1354     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("ScreenSizeFOVFormat", "Current Screen Size: {0}, FOV: {1}"), FText::AsNumber(CachedScreenSize), FText::AsNumber(ViewFOV)))
1355     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); SectionIndex++)
1357       Объявляет — int32 SectionVerts = LODData.RenderSections[SectionIndex].GetNumVertices();
1359       Объявляет — FText SectionDisabledText = LODData.RenderSections[SectionIndex].bDisabled ? LOCTEXT("SectionIsDisbable", " Disabled") : FText::GetEmpty();
1360       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("SectionFormat", " [Section {0}]{1} Verts: {2}, Bones: {3}, Max Influences: {4}"), FText::AsNumber(SectionIndex), SectionDisabledText, FText::AsNumber(SectionVerts), FText::AsNumber(LODData.RenderSections[SectionIndex].BoneMap.Num()), FText::AsNumber(LODData.RenderSections[SectionIndex].MaxBoneInfluences) ))
1369     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("TotalVerts", "TOTAL Verts: {0}"), FText::AsNumber(LODData.GetNumVertices())))
1372     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("Sections", "Sections: {0}"), NumSectionsInUse ))
1376     Объявляет — TArray<FTransform> LocalBoneTransforms = PreviewMeshComponent->GetBoneSpaceTransforms();
1377     Если (PreviewMeshComponent->BonesOfInterest.Num() > 0)
1379       Объявляет — int32 BoneIndex = PreviewMeshComponent->BonesOfInterest[0];
1380       Объявляет — FTransform ReferenceTransform = PreviewMeshComponent->GetReferenceSkeleton().GetRefBonePose()[BoneIndex];
1381       Объявляет — FTransform LocalTransform = LocalBoneTransforms[BoneIndex];
1382       Объявляет — FTransform ComponentTransform = PreviewMeshComponent->GetDrawTransform(BoneIndex);
1384       Объявляет — auto GetDisplayTransform = [](const FTransform& InTransform) -> FText { FRotator R(InTransform.GetRotation()); FVector T(InTransform.GetTranslation()); FVector S(InTransform.GetScale3D()); FString Output = FString::Printf(TEXT("Rotation: X(Roll) %f Y(Pitch)  %f Z(Yaw) %f\r\n"), R.Roll, R.Pitch, R.Yaw); Output += FString::Printf(TEXT("Translation: %f %f %f\r\n"), T.X, T.Y, T.Z); Output += FString::Printf(TEXT("Scale3D: %f %f %f\r\n"), S.X, S.Y, S.Z); return FText::FromString(Output); };
1397       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("LocalTransform", "Local: {0}"), GetDisplayTransform(LocalTransform)))
1399       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("ComponentTransform", "Component: {0}"), GetDisplayTransform(ComponentTransform)))
1401       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("ReferenceTransform", "Reference: {0}"), GetDisplayTransform(ReferenceTransform)))
1404     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("ApproximateSize", "Approximate Size: {0}x{1}x{2}"), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.X * 2.0f)), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.Y * 2.0f)), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.Z * 2.0f))))
1409     Объявляет — uint32 NumNotiesWithErrors = PreviewMeshComponent->AnimNotifyErrors.Num();
1410     Цикл — for (uint32 i = 0; i < NumNotiesWithErrors; ++i)
1412       Объявляет — uint32 NumErrors = PreviewMeshComponent->AnimNotifyErrors[i].Errors.Num();
1413       Цикл — for (uint32 ErrorIdx = 0; ErrorIdx < NumErrors; ++ErrorIdx)
1415         Записывает в TextValue значение ConcatenateLine(TextValue, FText::FromString(PreviewMeshComponent->AnimNotifyErrors[i].Errors[ErrorIdx]))
1419   Иначе
1421     Объявляет — FSkeletalMeshRenderData* SkelMeshResource = PreviewMeshComponent->GetSkeletalMeshRenderData();
1422     Вызывает check(SkelMeshResource)
1424     Объявляет — const int32 LODIndex = FMath::Clamp(PreviewMeshComponent->GetPredictedLODLevel(), 0, SkelMeshResource->LODRenderData.Num() - 1);
1425     Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[LODIndex];
1428     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("LODFormat", "LOD: {0}"), FText::AsNumber(LODIndex)))
1431     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("ScreenSizeFormat", "Current Screen Size: {0}"), FText::AsNumber(CachedScreenSize)))
1434     Объявляет — uint32 NumTotalTriangles = 0;
1435     Объявляет — int32 NumSections = LODData.RenderSections.Num();
1436     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
1438       Обновляет NumTotalTriangles операцией += с LODData.RenderSections[SectionIndex].NumTriangles
1441     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("TrianglesFormat", "Triangles: {0}"), FText::AsNumber(NumTotalTriangles)))
1444     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("VerticesFormat", "Vertices: {0}"), FText::AsNumber(LODData.GetNumVertices())))
1447     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("UVChannelsFormat", "UV Channels: {0}"), FText::AsNumber(LODData.GetNumTexCoords())))
1450     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("ApproxSize", "Approx Size: {0}x{1}x{2}"), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.X * 2.0f)), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.Y * 2.0f)), FText::AsNumber(FMath::RoundToInt(PreviewMeshComponent->Bounds.BoxExtent.Z * 2.0f))))
1457   Если (PreviewMeshComponent->IsUsingSkinWeightProfile())
1459     Объявляет — const FSkeletalMeshRenderData* SkelMeshResource = PreviewMeshComponent->GetSkeletalMeshRenderData();
1460     Вызывает check(SkelMeshResource)
1462     Объявляет — const int32 LODIndex = FMath::Clamp(PreviewMeshComponent->GetPredictedLODLevel(), 0, SkelMeshResource->LODRenderData.Num() - 1);
1463     Объявляет — const FSkeletalMeshLODRenderData& LODData = SkelMeshResource->LODRenderData[LODIndex];
1465     Объявляет — const FName ProfileName = PreviewMeshComponent->GetCurrentSkinWeightProfileName();
1466     Объявляет — const FRuntimeSkinWeightProfileData* OverrideData = LODData.SkinWeightProfilesData.GetOverrideData(ProfileName);
1467     Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("NumSkinWeightOverrides", "Skin Weight Profile Weights: {0}"), (OverrideData && OverrideData->NumWeightsPerVertex > 0) ? FText::AsNumber(OverrideData->BoneWeights.Num() / OverrideData->NumWeightsPerVertex) : LOCTEXT("NoSkinWeightsOverridesForLOD", "no data for LOD")))
1470   Объявляет — const bool bMirroring = PreviewMeshComponent->PreviewInstance && PreviewMeshComponent->PreviewInstance->GetMirrorDataTable();
1471   Если (bMirroring)
1473     Записывает в TextValue значение ConcatenateLine(TextValue,FText::Format(LOCTEXT("Preview_mirrored", "Mirrored with {0} "), FText::FromString(PreviewMeshComponent->PreviewInstance->GetMirrorDataTable()->GetName())))
1477 Объявляет — const TArray<FClothingSimulationInstance>& ClothingSimulationInstances = PreviewMeshComponent->GetClothingSimulationInstances();
1478 Цикл — for (int32 Index = 0; Index < ClothingSimulationInstances.Num(); ++Index)
1480   Объявляет — const FClothingSimulationInstance& ClothingSimulationInstance = ClothingSimulationInstances[Index];
1482   Если (const IClothingSimulationInterface* const ClothingSimulation = ClothingSimulationInstance.GetClothingSimulation())
1485     Если (ClothingSimulationInstances.Num() > 1)
1487       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("SimulationInstance", "--- Simulation #{0} ---"), Index))
1489     Если (const int32 NumActiveCloths = ClothingSimulation->GetNumCloths())
1491       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("NumActiveCloths", "Active Cloths: {0}"), NumActiveCloths))
1493     Если (const int32 NumKinematicParticles = ClothingSimulation->GetNumKinematicParticles())
1495       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("NumKinematicParticles", "Kinematic Particles: {0}"), NumKinematicParticles))
1497     Если (const int32 NumDynamicParticles = ClothingSimulation->GetNumDynamicParticles())
1499       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("NumDynamicParticles", "Dynamic Particles : {0}"), NumDynamicParticles))
1501     Если (const int32 NumIterations = ClothingSimulation->GetNumIterations())
1503       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("NumIterations", "Iterations: {0}"), NumIterations))
1505     Если (const float SimulationTime = ClothingSimulation->GetSimulationTime())
1507       Объявляет — FNumberFormattingOptions NumberFormatOptions;
1508       Записывает в NumberFormatOptions.AlwaysSign значение false
1509       Записывает в NumberFormatOptions.UseGrouping значение false
1510       Записывает в NumberFormatOptions.RoundingMode значение ERoundingMode::HalfFromZero
1511       Записывает в NumberFormatOptions.MinimumIntegralDigits значение 1
1512       Записывает в NumberFormatOptions.MaximumIntegralDigits значение 6
1513       Записывает в NumberFormatOptions.MinimumFractionalDigits значение 2
1514       Записывает в NumberFormatOptions.MaximumFractionalDigits значение 2
1515       Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("SimulationTime", "Simulation Time: {0}ms"), FText::AsNumber(SimulationTime, &NumberFormatOptions)))
1517     Если (ClothingSimulation->IsTeleported())
1519       Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("IsTeleported", "Simulation Teleport Activated"))
1524 Если (PreviewMeshComponent->GetSectionPreview() != INDEX_NONE)
1527   Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("MeshSectionsHiddenWarning", "Mesh Sections Hidden"))
1529 Если (PreviewMeshComponent->GetMaterialPreview() != INDEX_NONE)
1532   Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("MeshMaterialHiddenWarning", "Mesh Materials Hidden"))
1535 Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(GetAnimPreviewScene()->GetPreviewAnimationAsset()))
1537   Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("FramerateFormat", "Framerate: {0}"), AnimSequenceBase->GetSamplingFrameRate().ToPrettyText()))
1540 Если (const UPoseAsset* PoseAsset = Cast<UPoseAsset>(GetAnimPreviewScene()->GetPreviewAnimationAsset()))
1542   Если (PoseAsset->GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::PoseAssetRawDataGUIDUpdate && PoseAsset->SourceAnimation && PoseAsset->SourceAnimationRawDataGUID.IsValid() && PoseAsset->GetSourceAnimationGuid() != PoseAsset->SourceAnimationRawDataGUID)
1544     Записывает в TextValue значение ConcatenateLine(TextValue, LOCTEXT("PoseAssetOutOfDateWarning", "<AnimViewport.WarningText>Poses are out-of-sync with the source animation. To update them click \"Update Source\"</>"))
1548 Если (TimecodeDisplay)
1550   Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("TimecodeInfo", "Timecode: {0}"), FText::FromString(TimecodeDisplay->QualifiedTime.ToTimecode().ToString())))
1551   Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("SlateName", "Slate: {0}"), FText::FromString(TimecodeDisplay->Slate)))
1552   Записывает в TextValue значение ConcatenateLine(TextValue, FText::Format(LOCTEXT("Rate", "Rate: {0}"), FText::AsNumber(TimecodeDisplay->QualifiedTime.Rate.AsDecimal())))
1554 Возвращает TextValue
```

<a id="sym-1069085"></a>

## FAnimationViewportClient::GetDisplayInfo::__anon0ea2dae30302

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1385 · function

```
FText FAnimationViewportClient::GetDisplayInfo::__anon0ea2dae30302(const FTransform& InTransform)
```

Лямбда AST · строки 1385–1395

```
1384 Захват лямбды — []
1386 Объявляет — FRotator R(InTransform.GetRotation());
1387 Объявляет — FVector T(InTransform.GetTranslation());
1388 Объявляет — FVector S(InTransform.GetScale3D());
1390 Объявляет — FString Output = FString::Printf(TEXT("Rotation: X(Roll) %f Y(Pitch)  %f Z(Yaw) %f\r\n"), R.Roll, R.Pitch, R.Yaw);
1391 Обновляет Output операцией += с FString::Printf(TEXT("Translation: %f %f %f\r\n"), T.X, T.Y, T.Z)
1392 Обновляет Output операцией += с FString::Printf(TEXT("Scale3D: %f %f %f\r\n"), S.X, S.Y, S.Z)
1394 Возвращает FText::FromString(Output)
```

<a id="sym-1069086"></a>

## FAnimationViewportClient::DrawNodeDebugLines

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1556 · function

```
void FAnimationViewportClient::DrawNodeDebugLines(TArray<FText> & Lines,FCanvas * Canvas,FSceneView * View)
```

AST · строки 1556–1579

```
1558 Если (Lines.Num() > 0)
1560   Объявляет — int32 CurrentXOffset = 5;
1561   Объявляет — int32 CurrentYOffset = 60;
1563   Объявляет — int32 CharWidth;
1564   Объявляет — int32 CharHeight;
1565   Вызывает StringSize(GEngine->GetSmallFont(), CharWidth, CharHeight, TEXT("0"))
1567   Объявляет — const int32 LineHeight = CharHeight + 2;
1569   Перебор — for(FText& Line : Lines)
1571     Объявляет — FCanvasTextItem TextItem(FVector2D(CurrentXOffset, CurrentYOffset), Line, GEngine->GetSmallFont(), FLinearColor::White);
1572     Вызывает TextItem.EnableShadow(FLinearColor::Black)
1574     Вызывает Canvas->DrawItem(TextItem)
1576     Обновляет CurrentYOffset операцией += с LineHeight
```

<a id="sym-1069087"></a>

## FAnimationViewportClient::TrackingStarted

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1581 · function

```
void FAnimationViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

Передаёт управление ModeTools->StartTracking с аргументами this, Viewport. Сам вызов записан как отдельная инструкция.

AST · строки 1581–1584

```
1583 Вызывает ModeTools->StartTracking(this, Viewport)
```

<a id="sym-1069088"></a>

## FAnimationViewportClient::TrackingStopped

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1586 · function

```
void FAnimationViewportClient::TrackingStopped()
```

AST · строки 1586–1591

```
1588 Вызывает ModeTools->EndTracking(this, Viewport)
1590 Вызывает Invalidate()
```

<a id="sym-1069089"></a>

## FAnimationViewportClient::GetWidgetLocation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1593 · function

```
FVector FAnimationViewportClient::GetWidgetLocation() const
```

Возвращает результат ModeTools->GetWidgetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1593–1596

```
1595 Возвращает ModeTools->GetWidgetLocation()
```

<a id="sym-1069090"></a>

## FAnimationViewportClient::GetWidgetCoordSystem

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1598 · function

```
FMatrix FAnimationViewportClient::GetWidgetCoordSystem() const
```

AST · строки 1598–1609

```
1600 Объявляет — const ECoordSystem Space = GetWidgetCoordSystemSpace();
1602 Объявляет — const bool bComputeOrientation = Space == COORD_Local || Space == COORD_Parent || Space == COORD_Explicit;
1603 Если (bComputeOrientation)
1605   Возвращает ModeTools->GetCustomInputCoordinateSystem()
1608 Возвращает FMatrix::Identity
```

<a id="sym-1069091"></a>

## FAnimationViewportClient::GetWidgetCoordSystemSpace

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1611 · function

```
ECoordSystem FAnimationViewportClient::GetWidgetCoordSystemSpace() const
```

Возвращает результат ModeTools->GetCoordSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1611–1614

```
1613 Возвращает ModeTools->GetCoordSystem()
```

<a id="sym-1069092"></a>

## FAnimationViewportClient::SetWidgetCoordSystemSpace

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1616 · function

```
void FAnimationViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

AST · строки 1616–1620

```
1618 Вызывает ModeTools->SetCoordSystem(NewCoordSystem)
1619 Вызывает Invalidate()
```

<a id="sym-1069093"></a>

## FAnimationViewportClient::SetViewMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1622 · function

```
void FAnimationViewportClient::SetViewMode(EViewModeIndex InViewModeIndex)
```

AST · строки 1622–1627

```
1624 Вызывает FEditorViewportClient::SetViewMode(InViewModeIndex)
1626 Вызывает ConfigOption->SetViewModeIndex(AssetEditorToolkitPtr.Pin()->GetEditorName(), InViewModeIndex, ViewportIndex)
```

<a id="sym-1069094"></a>

## FAnimationViewportClient::SetViewportType

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1629 · function

```
void FAnimationViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

AST · строки 1629–1643

```
1631 Вызывает FEditorViewportClient::SetViewportType(InViewportType)
1632 Вызывает FocusViewportOnPreviewMesh(true)
1634 Если (CameraFollowMode != EAnimationViewportCameraFollowMode::None)
1636   Записывает в bUsingOrbitCamera значение true
1639 Если (InViewportType != ELevelViewportType::LVT_Perspective)
1641   Вызывает SetCameraFollowMode(EAnimationViewportCameraFollowMode::None)
```

<a id="sym-1069095"></a>

## FAnimationViewportClient::RotateViewportType

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1645 · function

```
void FAnimationViewportClient::RotateViewportType()
```

AST · строки 1645–1654

```
1647 Вызывает FEditorViewportClient::RotateViewportType()
1648 Вызывает FocusViewportOnPreviewMesh(true)
1650 Если (CameraFollowMode != EAnimationViewportCameraFollowMode::None)
1652   Записывает в bUsingOrbitCamera значение true
```

<a id="sym-1069096"></a>

## FAnimationViewportClient::InputKey

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1655 · function

```
bool FAnimationViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 1655–1666

```
1657 Объявляет — bool bHandled = false;
1659 Объявляет — FAdvancedPreviewScene* AdvancedScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
1660 Обновляет bHandled операцией |= с AdvancedScene->HandleInputKey(EventArgs)
1663 Возвращает (bHandled) ? true : FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-1069097"></a>

## FAnimationViewportClient::InputAxis

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1668 · function

```
bool FAnimationViewportClient::InputAxis(const FInputKeyEventArgs & EventArgs)
```

AST · строки 1668–1687

```
1670 Объявляет — bool bResult = true;
1672 Если (!bDisableInput)
1674   Объявляет — FAdvancedPreviewScene* AdvancedScene = (FAdvancedPreviewScene*)PreviewScene;
1675   Записывает в bResult значение AdvancedScene->HandleViewportInput(EventArgs.Viewport, EventArgs.InputDevice, EventArgs.Key, EventArgs.AmountDepressed, EventArgs.DeltaTime, EventArgs.NumSamples, EventArgs.IsGamepad())
1676   Если (bResult)
1678     Вызывает Invalidate()
1680   Иначе
1682     Записывает в bResult значение FEditorViewportClient::InputAxis(EventArgs)
1686 Возвращает bResult
```

<a id="sym-1069098"></a>

## FAnimationViewportClient::ReceivedFocus

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1689 · function

```
void FAnimationViewportClient::ReceivedFocus(FViewport * InViewport)
```

AST · строки 1689–1695

```
1691 Вызывает FEditorViewportClient::ReceivedFocus(InViewport)
1693 Вызывает UpdateAudioListener()
1694 Вызывает SetAudioFocus()
```

<a id="sym-1069099"></a>

## FAnimationViewportClient::LostFocus

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1697 · function

```
void FAnimationViewportClient::LostFocus(FViewport * InViewport)
```

AST · строки 1697–1701

```
1699 Вызывает ClearAudioFocus()
1700 Вызывает FEditorViewportClient::LostFocus(InViewport)
```

<a id="sym-1069100"></a>

## FAnimationViewportClient::SetLocalAxesMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1703 · function

```
void FAnimationViewportClient::SetLocalAxesMode(ELocalAxesMode::Type AxesMode)
```

Передаёт управление ConfigOption->SetDefaultLocalAxesSelection с аргументами  AxesMode . Сам вызов записан как отдельная инструкция.

AST · строки 1703–1706

```
1705 Вызывает ConfigOption->SetDefaultLocalAxesSelection( AxesMode )
```

<a id="sym-1069101"></a>

## FAnimationViewportClient::IsLocalAxesModeSet

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1708 · function

```
bool FAnimationViewportClient::IsLocalAxesModeSet(ELocalAxesMode::Type AxesMode) const
```

AST · строки 1708–1711

```
1710 Возвращает (ELocalAxesMode::Type)ConfigOption->DefaultLocalAxesSelection == AxesMode
```

<a id="sym-1069102"></a>

## FAnimationViewportClient::GetLocalAxesMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1713 · function

```
ELocalAxesMode::Type FAnimationViewportClient::GetLocalAxesMode() const
```

AST · строки 1713–1716

```
1715 Возвращает (ELocalAxesMode::Type)ConfigOption->DefaultLocalAxesSelection
```

<a id="sym-1069103"></a>

## FAnimationViewportClient::SetCameraSpeedSettings

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1718 · function

```
void FAnimationViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

AST · строки 1718–1722

```
1720 Вызывает FEditorViewportClient::SetCameraSpeedSettings(InCameraSpeedSettings)
1721 Вызывает ConfigOption->SetCameraSpeedSettings(GetAssetEditorToolkit()->GetEditorName(), GetCameraSpeedSettings(), ViewportIndex)
```

<a id="sym-1069104"></a>

## FAnimationViewportClient::SetBoneDrawSize

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1724 · function

```
void FAnimationViewportClient::SetBoneDrawSize(const float InBoneDrawSize)
```

AST · строки 1724–1735

```
1726 Записывает в BoneDrawSize значение FMath::Max(0.001f,InBoneDrawSize)
1729 Если (OnSetBoneSize.IsBound())
1731   Вызывает OnSetBoneSize.Execute(BoneDrawSize)
1734 Вызывает RedrawRequested(nullptr)
```

<a id="sym-1069105"></a>

## FAnimationViewportClient::GetBoneDrawSize

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1737 · function

```
float FAnimationViewportClient::GetBoneDrawSize() const
```

AST · строки 1737–1746

```
1740 Если (OnGetBoneSize.IsBound())
1742   Возвращает OnGetBoneSize.Execute()
1745 Возвращает BoneDrawSize
```

<a id="sym-1069106"></a>

## FAnimationViewportClient::SetBoneDrawMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1748 · function

```
void FAnimationViewportClient::SetBoneDrawMode(EBoneDrawMode::Type AxesMode)
```

AST · строки 1748–1754

```
1750 Вызывает ConfigOption->SetDefaultBoneDrawSelection(AxesMode)
1751 Вызывает RedrawRequested(Viewport)
1753 Вызывает UpdateBonesToDraw()
```

<a id="sym-1069107"></a>

## FAnimationViewportClient::IsBoneDrawModeSet

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1756 · function

```
bool FAnimationViewportClient::IsBoneDrawModeSet(EBoneDrawMode::Type AxesMode) const
```

AST · строки 1756–1759

```
1758 Возвращает (EBoneDrawMode::Type)ConfigOption->DefaultBoneDrawSelection == AxesMode
```

<a id="sym-1069108"></a>

## FAnimationViewportClient::GetBoneDrawMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1761 · function

```
EBoneDrawMode::Type FAnimationViewportClient::GetBoneDrawMode() const
```

AST · строки 1761–1764

```
1763 Возвращает (EBoneDrawMode::Type)ConfigOption->DefaultBoneDrawSelection
```

<a id="sym-1069109"></a>

## FAnimationViewportClient::DrawBonesFromTransforms

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1766 · function

```
void FAnimationViewportClient::DrawBonesFromTransforms(TArray<FTransform> & Transforms,UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI,FLinearColor BoneColour,FLinearColor RootBoneColour) const
```

AST · строки 1766–1817

```
1773 Если (Transforms.IsEmpty() || !MeshComponent->GetSkeletalMeshAsset() || MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::Hidden)
1777   Завершает вызов без значения
1780 Если (MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::GreyedOut)
1782   Записывает в BoneColour значение GetDefault<UPersonaOptions>()->DisabledBoneColor
1785 Объявляет — TArray<FTransform> WorldTransforms;
1786 Вызывает WorldTransforms.AddUninitialized(Transforms.Num())
1788 Объявляет — TArray<FLinearColor> BoneColours;
1789 Вызывает BoneColours.AddUninitialized(Transforms.Num())
1792 Объявляет — const TArray<FBoneIndexType>& DrawBoneIndices = MeshComponent->GetDrawBoneIndices();
1793 Цикл — for ( int32 Index=0; Index < MeshComponent->GetDrawBoneIndices().Num(); ++Index )
1795   Объявляет — const int32 BoneIndex = DrawBoneIndices[Index];
1796   Объявляет — const int32 ParentIndex = MeshComponent->GetReferenceSkeleton().GetParentIndex(BoneIndex);
1798   Записывает в WorldTransforms[BoneIndex] значение Transforms[BoneIndex] * MeshComponent->GetComponentTransform()
1799   Записывает в BoneColours[BoneIndex] значение (ParentIndex >= 0) ? BoneColour : RootBoneColour
1802 Объявляет — constexpr bool bForceDraw = false;
1803 Объявляет — const bool bAddHitProxy = MeshComponent->SkeletonDrawMode != ESkeletonDrawMode::GreyedOut;
1804 Объявляет — const bool bUseMuliColors = GetDefault<UPersonaOptions>()->bShowBoneColors;
1806 Вызывает DrawBones( MeshComponent->GetComponentLocation(), DrawBoneIndices, MeshComponent->GetReferenceSkeleton(), WorldTransforms, MeshComponent->BonesOfInterest, BoneColours, PDI, bForceDraw, bAddHitProxy, bUseMuliColors)
```

<a id="sym-1069110"></a>

## FAnimationViewportClient::DrawBonesFromCompactPose

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1819 · function

```
void FAnimationViewportClient::DrawBonesFromCompactPose(const FCompactHeapPose & Pose,UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI,const FLinearColor & DrawColor) const
```

AST · строки 1819–1868

```
1825 Если (Pose.GetNumBones() == 0 || !MeshComponent || !MeshComponent->GetSkeletalMeshAsset() || MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::Hidden)
1830   Завершает вызов без значения
1833 Объявляет — TArray<FTransform> WorldTransforms;
1834 Вызывает WorldTransforms.AddUninitialized(Pose.GetBoneContainer().GetNumBones())
1837 Перебор — for (FCompactPoseBoneIndex BoneIndex : Pose.ForEachBoneIndex())
1839   Объявляет — FMeshPoseBoneIndex MeshBoneIndex = Pose.GetBoneContainer().MakeMeshPoseIndex(BoneIndex);
1841   Объявляет — int32 ParentIndex = Pose.GetBoneContainer().GetParentBoneIndex(MeshBoneIndex.GetInt());
1843   Если (ParentIndex == INDEX_NONE)
1845     Записывает в WorldTransforms[MeshBoneIndex.GetInt()] значение Pose[BoneIndex] * MeshComponent->GetComponentTransform()
1847   Иначе
1849     Записывает в WorldTransforms[MeshBoneIndex.GetInt()] значение Pose[BoneIndex] * WorldTransforms[ParentIndex]
1853 Объявляет — constexpr bool bForceDraw = true;
1854 Объявляет — const bool bAddHitProxy = MeshComponent->SkeletonDrawMode != ESkeletonDrawMode::GreyedOut;
1855 Объявляет — const bool bUseMultiColor = GetDefault<UPersonaOptions>()->bShowBoneColors;
1857 Вызывает DrawBones( MeshComponent->GetComponentLocation(), MeshComponent->GetDrawBoneIndices(), MeshComponent->GetReferenceSkeleton(), WorldTransforms, MeshComponent->BonesOfInterest, TArray<FLinearColor>(), PDI, bForceDraw, bAddHitProxy, bUseMultiColor)
```

<a id="sym-1069111"></a>

## FAnimationViewportClient::DrawMeshBonesUncompressedAnimation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1870 · function

```
void FAnimationViewportClient::DrawMeshBonesUncompressedAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 1870–1876

```
1872 Если ( MeshComponent && MeshComponent->GetSkeletalMeshAsset())
1874   Вызывает DrawBonesFromTransforms(MeshComponent->UncompressedSpaceBases, MeshComponent, PDI, FColor(255, 127, 39, 255), FColor(255, 127, 39, 255))
```

<a id="sym-1069112"></a>

## FAnimationViewportClient::DrawMeshBonesNonRetargetedAnimation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1878 · function

```
void FAnimationViewportClient::DrawMeshBonesNonRetargetedAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 1878–1884

```
1880 Если ( MeshComponent && MeshComponent->GetSkeletalMeshAsset())
1882   Вызывает DrawBonesFromTransforms(MeshComponent->NonRetargetedSpaceBases, MeshComponent, PDI, FColor(159, 159, 39, 255), FColor(159, 159, 39, 255))
```

<a id="sym-1069113"></a>

## FAnimationViewportClient::DrawMeshBonesAdditiveBasePose

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1886 · function

```
void FAnimationViewportClient::DrawMeshBonesAdditiveBasePose(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 1886–1892

```
1888 Если ( MeshComponent && MeshComponent->GetSkeletalMeshAsset())
1890   Вызывает DrawBonesFromTransforms(MeshComponent->AdditiveBasePoses, MeshComponent, PDI, FColor(0, 159, 0, 255), FColor(0, 159, 0, 255))
```

<a id="sym-1069114"></a>

## FAnimationViewportClient::DrawMeshBonesSourceRawAnimation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1894 · function

```
void FAnimationViewportClient::DrawMeshBonesSourceRawAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 1894–1900

```
1896 Если (MeshComponent && MeshComponent->GetSkeletalMeshAsset())
1898   Вызывает DrawBonesFromTransforms(MeshComponent->SourceAnimationPoses, MeshComponent, PDI, FColor(195, 195, 195, 255), FColor(195, 159, 195, 255))
```

<a id="sym-1069115"></a>

## FAnimationViewportClient::DrawWatchedPoses

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1902 · function

```
void FAnimationViewportClient::DrawWatchedPoses(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI)
```

AST · строки 1902–1925

```
1904 Если (UAnimBlueprintGeneratedClass* AnimBPGenClass = Cast<UAnimBlueprintGeneratedClass>(MeshComponent->AnimClass))
1906   Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(AnimBPGenClass->ClassGeneratedBy))
1908     Если (const UAnimInstance* DebuggedAnimInstance = Cast<UAnimInstance>(Blueprint->GetObjectBeingDebugged()))
1910       Если (const USkeletalMeshComponent* DebuggedSkeletalMeshComponent = DebuggedAnimInstance->GetSkelMeshComponent())
1912         Если (const USkeletalMesh* SkeletalMesh = DebuggedSkeletalMeshComponent->GetSkeletalMeshAsset())
1914           Объявляет — FAnimBlueprintDebugData& DebugData = AnimBPGenClass->GetAnimBlueprintDebugData();
1915           Вызывает DebugData.ForEachActiveVisiblePoseWatchPoseElement([PDI, SkeletalMesh](FAnimNodePoseWatch& PoseWatch) { PoseWatch.CopyPoseWatchData(SkeletalMesh->GetRefSkeleton()); SkeletalDebugRendering::DrawBonesFromPoseWatch(PDI, PoseWatch, /*bUseWorldTransform*/false); })
```

<a id="sym-1069116"></a>

## FAnimationViewportClient::DrawWatchedPoses::__anon0ea2dae30402

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1916 · function

```
FAnimationViewportClient::DrawWatchedPoses::__anon0ea2dae30402(FAnimNodePoseWatch& PoseWatch)
```

Лямбда AST · строки 1916–1919

```
1915 Захват лямбды — [PDI, SkeletalMesh]
1917 Вызывает PoseWatch.CopyPoseWatchData(SkeletalMesh->GetRefSkeleton())
1918 Вызывает SkeletalDebugRendering::DrawBonesFromPoseWatch(PDI, PoseWatch, /*bUseWorldTransform*/false)
```

<a id="sym-1069117"></a>

## FAnimationViewportClient::DrawMeshBonesBakedAnimation

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1927 · function

```
void FAnimationViewportClient::DrawMeshBonesBakedAnimation(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 1927–1933

```
1929 Если (MeshComponent && MeshComponent->GetSkeletalMeshAsset())
1931   Вызывает DrawBonesFromTransforms(MeshComponent->BakedAnimationPoses, MeshComponent, PDI, FColor(0, 128, 192, 255), FColor(0, 128, 192, 255))
```

<a id="sym-1069118"></a>

## FAnimationViewportClient::DrawBonesFromSkeleton

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1935 · function

```
void FAnimationViewportClient::DrawBonesFromSkeleton(UDebugSkelMeshComponent * MeshComponent,const USkeleton * Skeleton,const TArray<int32> & InSelectedBones,FPrimitiveDrawInterface * PDI) const
```

AST · строки 1935–1993

```
1937 Вызывает check(Skeleton)
1940 Объявляет — const TArray<FTransform>& SkeletonRefPose = Skeleton->GetRefLocalPoses(NAME_None);
1941 Объявляет — TArray<FTransform> WorldTransforms;
1942 Вызывает WorldTransforms.AddUninitialized(SkeletonRefPose.Num())
1944 Объявляет — TArray<FLinearColor> BoneColours;
1945 Вызывает BoneColours.AddUninitialized(SkeletonRefPose.Num())
1947 Объявляет — TArray<FBoneIndexType> RequiredBones;
1949 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
1952 Цикл — for (FBoneIndexType BoneIndex = 0; BoneIndex < SkeletonRefPose.Num(); ++BoneIndex)
1954   Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
1957   Вызывает RequiredBones.AddUnique(BoneIndex)
1959   Если (ParentIndex >= 0)
1961     Записывает в WorldTransforms[BoneIndex] значение SkeletonRefPose[BoneIndex] * WorldTransforms[ParentIndex]
1963   Иначе
1965     Записывает в WorldTransforms[BoneIndex] значение SkeletonRefPose[BoneIndex]
1968   Записывает в BoneColours[BoneIndex] значение MeshComponent->GetBoneColor(BoneIndex)
1972 Объявляет — const FLinearColor VirtualBoneColor = GetDefault<UPersonaOptions>()->VirtualBoneColor;
1973 Перебор — for (const int16 VirtualBoneIndex : RefSkeleton.GetRequiredVirtualBones())
1975   Записывает в BoneColours[VirtualBoneIndex] значение VirtualBoneColor
1978 Объявляет — constexpr bool bForceDraw = false;
1979 Объявляет — constexpr bool bAddHitProxy = true;
1980 Объявляет — const bool bUseMultiColor = GetDefault<UPersonaOptions>()->bShowBoneColors;
1982 Вызывает DrawBones( FVector::ZeroVector, RequiredBones, RefSkeleton, WorldTransforms, InSelectedBones, BoneColours, PDI, bForceDraw, bAddHitProxy, bUseMultiColor)
```

<a id="sym-1069119"></a>

## FAnimationViewportClient::UpdateBonesToDraw

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 1995 · function

```
void FAnimationViewportClient::UpdateBonesToDraw()
```

AST · строки 1995–2014

```
1997 Если (UDebugSkelMeshComponent* MeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent())
1999   Объявляет — const FReferenceSkeleton& RefSkeleton = MeshComponent->GetReferenceSkeleton();
2001   Объявляет — TArray<int32> ParentIndices;
2002   Вызывает ParentIndices.AddUninitialized(RefSkeleton.GetNum())
2003   Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
2005     Записывает в ParentIndices[BoneIndex] значение RefSkeleton.GetParentIndex(BoneIndex)
2008   Вызывает SkeletalDebugRendering::CalculateBonesToDraw( ParentIndices, MeshComponent->BonesOfInterest, GetBoneDrawMode(), BonesToDraw)
```

<a id="sym-1069120"></a>

## FAnimationViewportClient::DrawMeshBones

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2016 · function

```
void FAnimationViewportClient::DrawMeshBones(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 2016–2067

```
2018 Если (!MeshComponent || !MeshComponent->GetSkeletalMeshAsset() || MeshComponent->GetNumDrawTransform() == 0 || MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::Hidden)
2023   Завершает вызов без значения
2026 Объявляет — TArray<FTransform> WorldTransforms;
2027 Вызывает WorldTransforms.AddUninitialized(MeshComponent->GetNumDrawTransform())
2029 Объявляет — TArray<FLinearColor> BoneColours;
2030 Вызывает BoneColours.AddUninitialized(MeshComponent->GetNumDrawTransform())
2033 Объявляет — const FLinearColor BoneColor = MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::GreyedOut ? GetDefault<UPersonaOptions>()->DisabledBoneColor : GetDefault<UPersonaOptions>()->DefaultBoneColor;
2034 Объявляет — const FLinearColor VirtualBoneColor = MeshComponent->SkeletonDrawMode == ESkeletonDrawMode::GreyedOut ? GetDefault<UPersonaOptions>()->DisabledBoneColor : GetDefault<UPersonaOptions>()->VirtualBoneColor;
2037 Объявляет — const TArray<FBoneIndexType>& DrawBoneIndices = MeshComponent->GetDrawBoneIndices();
2038 Цикл — for ( int32 Index=0; Index<DrawBoneIndices.Num(); ++Index )
2040   Объявляет — const int32 BoneIndex = DrawBoneIndices[Index];
2041   Записывает в WorldTransforms[BoneIndex] значение MeshComponent->GetDrawTransform(BoneIndex) * MeshComponent->GetComponentTransform()
2042   Записывает в BoneColours[BoneIndex] значение MeshComponent->GetBoneColor(BoneIndex)
2046 Перебор — for (int16 VirtualBoneIndex : MeshComponent->GetReferenceSkeleton().GetRequiredVirtualBones())
2048   Записывает в BoneColours[VirtualBoneIndex] значение VirtualBoneColor
2051 Объявляет — constexpr bool bForceDraw = false;
2053 Объявляет — const bool bAddHitProxy = MeshComponent->SkeletonDrawMode != ESkeletonDrawMode::GreyedOut;
2054 Объявляет — const bool bUseMultiColors = GetDefault<UPersonaOptions>()->bShowBoneColors;
2056 Вызывает DrawBones( MeshComponent->GetComponentLocation(), DrawBoneIndices, MeshComponent->GetReferenceSkeleton(), WorldTransforms, MeshComponent->BonesOfInterest, BoneColours, PDI, bForceDraw, bAddHitProxy, bUseMultiColors)
```

<a id="sym-1069121"></a>

## FAnimationViewportClient::DrawBones

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2069 · function

```
void FAnimationViewportClient::DrawBones(const FVector & ComponentOrigin,const TArray<FBoneIndexType> & RequiredBones,const FReferenceSkeleton & RefSkeleton,const TArray<FTransform> & WorldTransforms,const TArray<int32> & InSelectedBones,const TArray<FLinearColor> & BoneColors,FPrimitiveDrawInterface * PDI,bool bForceDraw,bool bAddHitProxy,bool bUseMultiColors) const
```

AST · строки 2069–2115

```
2081 Объявляет — FSkelDebugDrawConfig DrawConfig;
2082 Записывает в DrawConfig.BoneDrawMode значение GetBoneDrawMode()
2083 Записывает в DrawConfig.BoneDrawSize значение GetBoneDrawSize()
2084 Записывает в DrawConfig.bAddHitProxy значение bAddHitProxy
2085 Записывает в DrawConfig.bForceDraw значение bForceDraw
2086 Записывает в DrawConfig.bUseMultiColorAsDefaultColor значение bUseMultiColors
2087 Записывает в DrawConfig.DefaultBoneColor значение GetMutableDefault<UPersonaOptions>()->DefaultBoneColor
2088 Записывает в DrawConfig.AffectedBoneColor значение GetMutableDefault<UPersonaOptions>()->AffectedBoneColor
2089 Записывает в DrawConfig.SelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->SelectedBoneColor
2090 Записывает в DrawConfig.ParentOfSelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->ParentOfSelectedBoneColor
2092 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
2094 Если (bAddHitProxy)
2096   Вызывает HitProxies.Reserve(RefSkeleton.GetNum())
2097   Цикл — for (int32 Index = 0; Index < RefSkeleton.GetNum(); ++Index)
2099     Вызывает HitProxies.Add(new HPersonaBoneHitProxy(Index, RefSkeleton.GetBoneName(Index)))
2103 Вызывает SkeletalDebugRendering::DrawBones( PDI, ComponentOrigin, RequiredBones, RefSkeleton, WorldTransforms, InSelectedBones, BoneColors, HitProxies, DrawConfig, BonesToDraw )
```

<a id="sym-1069122"></a>

## FAnimationViewportClient::DrawAttributes

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2117 · function

```
void FAnimationViewportClient::DrawAttributes(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 2117–2146

```
2119 Если (MeshComponent && MeshComponent->GetSkeletalMeshAsset())
2121   Объявляет — const UE::Anim::FMeshAttributeContainer& Attributes = MeshComponent->GetCustomAttributes();
2123   Объявляет — const int32 TransformAnimationAttributeTypeIndex = Attributes.FindTypeIndex(FTransformAnimationAttribute::StaticStruct());
2124   Если (TransformAnimationAttributeTypeIndex != INDEX_NONE)
2126     Объявляет — const TArray<UE::Anim::FAttributeId, FDefaultAllocator>& AttributeIdentifiers = Attributes.GetKeys(TransformAnimationAttributeTypeIndex);
2127     Объявляет — const TArray<UE::Anim::TWrappedAttribute<FDefaultAllocator>>& AttributeValues = Attributes.GetValues(TransformAnimationAttributeTypeIndex);
2128     Вызывает check(AttributeIdentifiers.Num() == AttributeValues.Num())
2130     Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeValues.Num(); ++AttributeIndex)
2132       Если (const FTransformAnimationAttribute* AttributeValue = AttributeValues[AttributeIndex].GetPtr<FTransformAnimationAttribute>())
2134         Объявляет — const UE::Anim::FAttributeId& AttributeIdentifier = AttributeIdentifiers[AttributeIndex];
2136         Объявляет — const FTransform AttributeParentTransform = MeshComponent->GetDrawTransform(AttributeIdentifier.GetIndex()) * MeshComponent->GetComponentTransform();
2137         Объявляет — const FTransform AttributeTransform = AttributeValue->Value * AttributeParentTransform;
2139         Вызывает DrawWireDiamond(PDI, AttributeTransform.ToMatrixNoScale(), 2.0f, FLinearColor(0.0f, 1.0f, 1.0f), SDPG_Foreground)
2140         Вызывает SkeletalDebugRendering::DrawAxes(PDI, AttributeTransform, SDPG_Foreground, 0.0f, 10.0f)
```

<a id="sym-1069123"></a>

## FAnimationViewportClient::DrawNotifies

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2148 · function

```
void FAnimationViewportClient::DrawNotifies(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 2148–2169

```
2150 Если (MeshComponent && MeshComponent->IsNotificationVisualizationsEnabled() && MeshComponent->GetSkeletalMeshAsset())
2154   Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(GetAnimPreviewScene()->GetPreviewAnimationAsset()))
2156     Перебор — for (const FAnimNotifyEvent& Notify : AnimSequenceBase->Notifies)
2158       Если (Notify.Notify)
2160         Вызывает Notify.Notify->DrawInEditor(PDI, MeshComponent, AnimSequenceBase, Notify)
2162       Если (Notify.NotifyStateClass)
2164         Вызывает Notify.NotifyStateClass->DrawInEditor(PDI, MeshComponent, AnimSequenceBase, Notify)
```

<a id="sym-1069124"></a>

## FAnimationViewportClient::DrawCanvasNotifies

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2171 · function

```
void FAnimationViewportClient::DrawCanvasNotifies(UDebugSkelMeshComponent * MeshComponent,FCanvas & Canvas,FSceneView & View) const
```

AST · строки 2171–2192

```
2173 Если (MeshComponent && MeshComponent->IsNotificationVisualizationsEnabled() && MeshComponent->GetSkeletalMeshAsset())
2177   Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(GetAnimPreviewScene()->GetPreviewAnimationAsset()))
2179     Перебор — for (const FAnimNotifyEvent& Notify : AnimSequenceBase->Notifies)
2181       Если (Notify.Notify)
2183         Вызывает Notify.Notify->DrawCanvasInEditor(Canvas, View, MeshComponent, AnimSequenceBase, Notify)
2185       Если (Notify.NotifyStateClass)
2187         Вызывает Notify.NotifyStateClass->DrawCanvasInEditor(Canvas, View, MeshComponent, AnimSequenceBase, Notify)
```

<a id="sym-1069125"></a>

## FAnimationViewportClient::GetEditedObjectsWithAssetUserData

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2194 · function

```
TArray<IInterface_AssetUserData * > FAnimationViewportClient::GetEditedObjectsWithAssetUserData() const
```

AST · строки 2194–2212

```
2196 Объявляет — TArray<IInterface_AssetUserData*> Result;
2197 Если (const TSharedPtr<FAssetEditorToolkit> AssetEditorToolkit = AssetEditorToolkitPtr.Pin())
2199   Если (const TArray<UObject*>* ObjectsCurrentlyBeingEdited = AssetEditorToolkit->GetObjectsCurrentlyBeingEdited())
2201     Перебор — for (UObject* Object : *ObjectsCurrentlyBeingEdited)
2203       Если (IInterface_AssetUserData* AssetUserDataInterface = Cast<IInterface_AssetUserData>(Object))
2205         Вызывает Result.Add(AssetUserDataInterface)
2211 Возвращает Result
```

<a id="sym-1069126"></a>

## FAnimationViewportClient::DrawAssetUserData

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2214 · function

```
void FAnimationViewportClient::DrawAssetUserData(FPrimitiveDrawInterface * PDI) const
```

AST · строки 2214–2230

```
2216 Объявляет — TArray<IInterface_AssetUserData*> AssetsWithUserData = GetEditedObjectsWithAssetUserData();
2217 Перебор — for (const IInterface_AssetUserData* AssetUserDataInterface : AssetsWithUserData)
2219   Если (const TArray<UAssetUserData*>* AssetUserDataArray = AssetUserDataInterface->GetAssetUserDataArray())
2221     Перебор — for (const UAssetUserData* AssetUserData : *AssetUserDataArray)
2223       Если (AssetUserData)
2225         Вызывает AssetUserData->Draw(PDI, PDI->View)
```

<a id="sym-1069127"></a>

## FAnimationViewportClient::DrawCanvasAssetUserData

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2232 · function

```
void FAnimationViewportClient::DrawCanvasAssetUserData(FCanvas & Canvas,FSceneView & View) const
```

AST · строки 2232–2248

```
2234 Объявляет — TArray<IInterface_AssetUserData*> AssetsWithUserData = GetEditedObjectsWithAssetUserData();
2235 Перебор — for (const IInterface_AssetUserData* AssetUserDataInterface : AssetsWithUserData)
2237   Если (const TArray<UAssetUserData*>* AssetUserDataArray = AssetUserDataInterface->GetAssetUserDataArray())
2239     Перебор — for (const UAssetUserData* AssetUserData : *AssetUserDataArray)
2241       Если (AssetUserData)
2243         Вызывает AssetUserData->DrawCanvas(Canvas, View)
```

<a id="sym-1069128"></a>

## FAnimationViewportClient::DrawRootMotionTrajectory

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2250 · function

```
void FAnimationViewportClient::DrawRootMotionTrajectory(UDebugSkelMeshComponent * MeshComponent,FPrimitiveDrawInterface * PDI) const
```

AST · строки 2250–2328

```
2252 Объявляет — constexpr float DepthBias = 2.0f;
2253 Объявляет — constexpr bool bScreenSpace = true;
2255 Если (MeshComponent && !MeshComponent->IsVisualizeRootMotionMode(EVisualizeRootMotionMode::None) && MeshComponent->GetSkeletalMeshAsset() && MeshComponent->DoesCurrentAssetHaveRootMotion())
2260   Объявляет — const EVisualizeRootMotionMode VisMode = MeshComponent->GetVisualizeRootMotionMode();
2262   Объявляет — const FTransform& ReferenceTransform = MeshComponent->RootMotionReferenceTransform;
2263   Объявляет — const UMirrorDataTable* MirrorTable = MeshComponent->PreviewInstance ? MeshComponent->PreviewInstance->GetMirrorDataTable() : nullptr;
2265   Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(GetAnimPreviewScene()->GetPreviewAnimationAsset()))
2268     Объявляет — const int32 NumFrames = AnimSequenceBase->GetNumberOfSampledKeys();
2269     Объявляет — const FFrameRate FrameRate = AnimSequenceBase->GetSamplingFrameRate();
2270     Объявляет — const float CurrentTime = MeshComponent->GetPosition();
2271     Объявляет — const USkeleton* Skeleton = AnimSequenceBase->GetSkeleton();
2272     Вызывает check(Skeleton)
2273     Объявляет — EAxis::Type SkeletonForwardAxis = Skeleton->GetPreviewForwardAxis();
2275     Объявляет — const FColor TrajectoryColor = FColor::Black.WithAlpha(64);
2277     Объявляет — FVector PrevLocation;
2278     Объявляет — float PlayLength = AnimSequenceBase->GetPlayLength();
2279     Записывает в PlayLength значение AnimSequenceBase->GetPlayLength()
2280     Цикл — for (int32 Frame = 0; Frame <= NumFrames; Frame++)
2282       Объявляет — const double Time = FMath::Clamp(FrameRate.AsSeconds(Frame), 0., (double)PlayLength);
2283       Объявляет — const FTransform Transform = UE::Anim::ExtractRootMotionFromAnimationAsset(AnimSequenceBase, MirrorTable, 0.0, Time) * ReferenceTransform;
2284       Объявляет — const FVector Location = Transform.GetLocation();
2286       Объявляет — const bool bFirstOrLastPoint = Frame == 0 || Frame == NumFrames;
2288       Вызывает PDI->DrawPoint(Location, TrajectoryColor, bFirstOrLastPoint ? 2.5f : 1.25f, SDPG_World)
2290       Если (VisMode == EVisualizeRootMotionMode::TrajectoryAndOrientation)
2292         Если (bFirstOrLastPoint || (Frame % 3 == 0))
2294           Объявляет — const FVector XAxis = Transform.GetUnitAxis(SkeletonForwardAxis);
2295           Объявляет — const FColor AxisColor = UE::Private::GetColorForAxis(SkeletonForwardAxis);
2297           Объявляет — FVector YAxis, ZAxis;
2298           Вызывает XAxis.FindBestAxisVectors(YAxis,ZAxis)
2299           Вызывает UE::Private::DrawFlatArrow(PDI, Transform.GetLocation(), XAxis, ZAxis, AxisColor.WithAlpha(64), 15.0f, 8, nullptr, SDPG_World, 1.0f)
2303       Если (Frame > 0)
2305         Вызывает PDI->DrawTranslucentLine(PrevLocation, Location, TrajectoryColor, SDPG_World, 1.0f, DepthBias, bScreenSpace)
2307       Записывает в PrevLocation значение Location
2312     Объявляет — const FTransform Transform = UE::Anim::ExtractRootMotionFromAnimationAsset(AnimSequenceBase, MirrorTable, 0.0, CurrentTime) * ReferenceTransform;
2314     Объявляет — const FVector XAxis = Transform.GetUnitAxis(SkeletonForwardAxis);
2315     Объявляет — const FColor AxisColor = UE::Private::GetColorForAxis(SkeletonForwardAxis);
2317     Объявляет — FVector YAxis, ZAxis;
2318     Вызывает XAxis.FindBestAxisVectors(YAxis,ZAxis)
2320     Если (VisMode == EVisualizeRootMotionMode::TrajectoryAndOrientation)
2322       Вызывает UE::Private::DrawFlatArrow(PDI, Transform.GetLocation(), XAxis, ZAxis, AxisColor, 30.0f, 15, GEngine->ArrowMaterialYellow->GetRenderProxy(), SDPG_Foreground, 1.0f)
2324     Вызывает UE::Private::DrawCoordinateSystem(PDI, Transform, 10.0f, 20.0f, DepthBias, bScreenSpace, 200)
```

<a id="sym-1069129"></a>

## FAnimationViewportClient::DrawSockets

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2330 · function

```
void FAnimationViewportClient::DrawSockets(const UDebugSkelMeshComponent * InPreviewMeshComponent,TArray<USkeletalMeshSocket * > & InSockets,FSelectedSocketInfo InSelectedSocket,FPrimitiveDrawInterface * PDI,bool bUseSkeletonSocketColor)
```

AST · строки 2330–2387

```
2332 Если (InPreviewMeshComponent && InPreviewMeshComponent->GetSkeletalMeshAsset())
2334   Объявляет — ELocalAxesMode::Type LocalAxesMode = (ELocalAxesMode::Type)GetDefault<UPersonaOptions>()->DefaultLocalAxesSelection;
2336   Цикл — for ( auto SocketIt = InSockets.CreateConstIterator(); SocketIt; ++SocketIt )
2338     Объявляет — USkeletalMeshSocket* Socket = *(SocketIt);
2339     Объявляет — const FReferenceSkeleton& RefSkeleton = InPreviewMeshComponent->GetReferenceSkeleton();
2341     Объявляет — const int32 ParentIndex = RefSkeleton.FindBoneIndex(Socket->BoneName);
2343     Объявляет — FTransform WorldTransformSocket = Socket->GetSocketTransform(InPreviewMeshComponent);
2345     Объявляет — FLinearColor SocketColor;
2346     Объявляет — FVector Start, End;
2347     Если (ParentIndex >=0)
2349       Объявляет — FTransform WorldTransformParent = InPreviewMeshComponent->GetDrawTransform(ParentIndex) * InPreviewMeshComponent->GetComponentTransform();
2350       Записывает в Start значение WorldTransformParent.GetLocation()
2351       Записывает в End значение WorldTransformSocket.GetLocation()
2353     Иначе
2355       Записывает в Start значение FVector::ZeroVector
2356       Записывает в End значение WorldTransformSocket.GetLocation()
2359     Объявляет — const bool bSelectedSocket = (InSelectedSocket.Socket == Socket);
2361     Если ( bSelectedSocket )
2363       Записывает в SocketColor значение FLinearColor(1.0f, 0.34f, 0.0f, 1.0f)
2365     Иначе
2367       Записывает в SocketColor значение (bUseSkeletonSocketColor) ? FLinearColor::White : FLinearColor::Red
2371     Вызывает PDI->DrawLine( Start, End, SocketColor, SDPG_Foreground )
2374     Если ( (LocalAxesMode == ELocalAxesMode::All) || bSelectedSocket )
2376       Объявляет — FMatrix SocketMatrix;
2377       Вызывает Socket->GetSocketMatrix( SocketMatrix, InPreviewMeshComponent)
2379       Вызывает PDI->SetHitProxy(new HPersonaSocketHitProxy(Socket))
2380       Вызывает DrawWireDiamond( PDI, SocketMatrix, 2.f, SocketColor, SDPG_Foreground )
2381       Вызывает PDI->SetHitProxy(nullptr)
2383       Вызывает SkeletalDebugRendering::DrawAxes(PDI, FTransform(SocketMatrix), SDPG_Foreground)
```

<a id="sym-1069130"></a>

## FAnimationViewportClient::GetCameraTarget

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2389 · function

```
FSphere FAnimationViewportClient::GetCameraTarget()
```

AST · строки 2389–2418

```
2392 Если (IPersonaManagerContext* PersonaModeManagerContext = GetModeTools()->GetInteractiveToolsContext()->ContextObjectStore->FindContext<UPersonaEditorModeManagerContext>())
2394   Объявляет — FSphere Target;
2395   Если (PersonaModeManagerContext->GetCameraTarget(Target))
2397     Возвращает Target
2401 Объявляет — const FSphere DefaultSphere(FVector(0,0,0), 100.0f);
2403 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2404 Если ( !PreviewMeshComponent )
2406   Возвращает DefaultSphere
2409 Объявляет — AActor* Actor = PreviewMeshComponent->GetOwner();
2410 Объявляет — FBox LocalBox(ForceInit);
2411 Если (GetModeTools()->ComputeBoundingBoxForViewportFocus(Actor, PreviewMeshComponent, LocalBox))
2413   Возвращает FBoxSphereBounds(LocalBox).GetSphere()
2416 Объявляет — FBoxSphereBounds Bounds = PreviewMeshComponent->CalcGameBounds(FTransform::Identity);
2417 Возвращает Bounds.GetSphere()
```

<a id="sym-1069131"></a>

## FAnimationViewportClient::UpdateCameraSetup

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2420 · function

```
void FAnimationViewportClient::UpdateCameraSetup()
```

AST · строки 2420–2442

```
2422 Объявляет — static FRotator CustomOrbitRotation(-33.75, -135, 0);
2423 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2424 Если (PreviewMeshComponent != nullptr && PreviewMeshComponent->GetSkeletalMeshAsset())
2426   Объявляет — FSphere BoundSphere = GetCameraTarget();
2427   Объявляет — FVector CustomOrbitZoom(0, BoundSphere.W / (75.0f * (float)PI / 360.0f), 0);
2428   Объявляет — FVector CustomOrbitLookAt = BoundSphere.Center;
2430   Вызывает SetCameraSetup(CustomOrbitLookAt, CustomOrbitRotation, CustomOrbitZoom, CustomOrbitLookAt, GetViewLocation(), GetViewRotation() )
2433   Объявляет — FVector Bottom = PreviewMeshComponent->Bounds.GetBoxExtrema(0);
2435   Объявляет — FVector FloorPos(0.f, 0.f, GetFloorOffset());
2436   Если (bAutoAlignFloor)
2438     Обновляет FloorPos.Z операцией += с Bottom.Z
2440   Вызывает GetAnimPreviewScene()->SetFloorLocation(FloorPos)
```

<a id="sym-1069132"></a>

## FAnimationViewportClient::FocusViewportOnSphere

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2444 · function

```
void FAnimationViewportClient::FocusViewportOnSphere(FSphere & Sphere,bool bInstant)
```

AST · строки 2444–2451

```
2446 Объявляет — FBox Box( Sphere.Center - FVector(Sphere.W, 0.0f, 0.0f), Sphere.Center + FVector(Sphere.W, 0.0f, 0.0f) );
2448 Вызывает FocusViewportOnBox( Box, bInstant )
2450 Вызывает Invalidate()
```

<a id="sym-1069133"></a>

## FAnimationViewportClient::TransformVertexPositionsToWorld

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2453 · function

```
void FAnimationViewportClient::TransformVertexPositionsToWorld(TArray<FFinalSkinVertex> & LocalVertices) const
```

AST · строки 2453–2468

```
2455 Объявляет — const UDebugSkelMeshComponent* const PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2456 Если ( !PreviewMeshComponent )
2458   Завершает вызов без значения
2461 Объявляет — const FTransform& LocalToWorldTransform = PreviewMeshComponent->GetComponentTransform();
2463 Цикл — for ( int32 VertexIndex = 0; VertexIndex < LocalVertices.Num(); ++VertexIndex )
2465   Объявляет — FVector3f& VertexPosition = LocalVertices[VertexIndex].Position;
2466   Записывает в VertexPosition значение (FVector3f)LocalToWorldTransform.TransformPosition((FVector)VertexPosition)
```

<a id="sym-1069134"></a>

## FAnimationViewportClient::GetAllVertexIndicesUsedInSection

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2470 · function

```
void FAnimationViewportClient::GetAllVertexIndicesUsedInSection(const FRawStaticIndexBuffer16or32Interface & IndexBuffer,const FSkelMeshRenderSection & SkelMeshSection,TArray<int32> & OutIndices) const
```

AST · строки 2470–2483

```
2475 Объявляет — const uint32 BaseIndex = SkelMeshSection.BaseIndex;
2476 Объявляет — const int32 NumWedges = SkelMeshSection.NumTriangles * 3;
2478 Цикл — for (int32 WedgeIndex = 0; WedgeIndex < NumWedges; ++WedgeIndex)
2480   Объявляет — const int32 VertexIndexForWedge = IndexBuffer.Get(SkelMeshSection.BaseIndex + WedgeIndex);
2481   Вызывает OutIndices.Add(VertexIndexForWedge)
```

<a id="sym-1069135"></a>

## FAnimationViewportClient::ComputeBoundingBoxForSelectedEditorSection

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2485 · function

```
FBox FAnimationViewportClient::ComputeBoundingBoxForSelectedEditorSection() const
```

AST · строки 2485–2525

```
2487 Объявляет — UDebugSkelMeshComponent* const PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2488 Если ( !PreviewMeshComponent )
2490   Возвращает FBox(ForceInitToZero)
2493 Объявляет — USkeletalMesh* const SkeletalMesh = PreviewMeshComponent->GetSkeletalMeshAsset();
2494 Объявляет — FSkeletalMeshObject* const MeshObject = PreviewMeshComponent->MeshObject;
2495 Если ( !SkeletalMesh || !MeshObject )
2497   Возвращает FBox(ForceInitToZero)
2500 Объявляет — const int32 LODLevel = PreviewMeshComponent->GetPredictedLODLevel();
2501 Объявляет — const int32 SelectedEditorSection = PreviewMeshComponent->GetSelectedEditorSection();
2502 Объявляет — const FSkeletalMeshRenderData& SkelMeshRenderData = MeshObject->GetSkeletalMeshRenderData();
2504 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData.LODRenderData[LODLevel];
2505 Объявляет — const FSkelMeshRenderSection& SelectedSectionSkelMesh = LODData.RenderSections[SelectedEditorSection];
2508 Объявляет — TArray<FFinalSkinVertex> SkinnedVertices;
2509 Вызывает PreviewMeshComponent->GetCPUSkinnedVertices(SkinnedVertices, LODLevel)
2510 Вызывает TransformVertexPositionsToWorld(SkinnedVertices)
2513 Объявляет — TArray<int32> VertexIndices;
2514 Вызывает GetAllVertexIndicesUsedInSection(*LODData.MultiSizeIndexContainer.GetIndexBuffer(), SelectedSectionSkelMesh, VertexIndices)
2517 Объявляет — FBox BoundingBox(ForceInitToZero);
2518 Цикл — for ( int32 Index = 0; Index < VertexIndices.Num(); ++Index )
2520   Объявляет — const int32 VertexIndex = VertexIndices[Index];
2521   Обновляет BoundingBox операцией += с (FVector)SkinnedVertices[VertexIndex].Position
2524 Возвращает BoundingBox
```

<a id="sym-1069136"></a>

## FAnimationViewportClient::FocusViewportOnPreviewMesh

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2527 · function

```
void FAnimationViewportClient::FocusViewportOnPreviewMesh(bool bUseCustomCamera)
```

AST · строки 2527–2582

```
2529 Объявляет — FIntPoint ViewportSize(FIntPoint::ZeroValue);
2530 Если (Viewport != nullptr)
2532   Записывает в ViewportSize значение Viewport->GetSizeXY()
2535 Если (!(ViewportSize.SizeSquared() > 0))
2539   Записывает в bFocusOnDraw значение true
2540   Записывает в bFocusUsingCustomCamera значение bUseCustomCamera
2541   Завершает вызов без значения
2544 Если (bHasAudioFocus)
2546   Вызывает UpdateAudioListener()
2549 Если (UDebugSkelMeshComponent* const PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent())
2551   Если (USkeletalMesh* const SkelMesh = PreviewMeshComponent->GetSkeletalMeshAsset())
2553     Если (bUseCustomCamera && SkelMesh->GetHasCustomDefaultEditorCamera())
2555       Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
2557       Вызывает ViewTransform.SetLocation(SkelMesh->GetDefaultEditorCameraLocation())
2558       Вызывает ViewTransform.SetRotation(SkelMesh->GetDefaultEditorCameraRotation())
2559       Вызывает ViewTransform.SetLookAt(SkelMesh->GetDefaultEditorCameraLookAt())
2560       Вызывает ViewTransform.SetOrthoZoom(SkelMesh->GetDefaultEditorCameraOrthoZoom())
2562       Вызывает Invalidate()
2563       Завершает вызов без значения
2566     Если (PreviewMeshComponent->GetSelectedEditorSection() != INDEX_NONE)
2568       Объявляет — const FBox SelectedSectionBounds = ComputeBoundingBoxForSelectedEditorSection();
2570       Если (SelectedSectionBounds.IsValid)
2572         Вызывает FocusViewportOnBox(SelectedSectionBounds)
2575       Завершает вызов без значения
2580 Объявляет — FSphere Sphere = GetCameraTarget();
2581 Вызывает FocusViewportOnSphere(Sphere)
```

<a id="sym-1069137"></a>

## FAnimationViewportClient::GetFloorOffset

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2584 · function

```
float FAnimationViewportClient::GetFloorOffset() const
```

AST · строки 2584–2594

```
2586 Объявляет — const USkeletalMeshComponent* SkelMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
2587 Объявляет — USkeletalMesh* Mesh = SkelMeshComponent ? SkelMeshComponent->GetSkeletalMeshAsset() : nullptr;
2588 Если ( Mesh )
2590   Возвращает Mesh->GetFloorOffset()
2593 Возвращает 0.0f
```

<a id="sym-1069138"></a>

## FAnimationViewportClient::SetFloorOffset

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2596 · function

```
void FAnimationViewportClient::SetFloorOffset(float NewValue)
```

AST · строки 2596–2608

```
2598 Объявляет — const USkeletalMeshComponent* SkelMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
2599 Объявляет — USkeletalMesh* Mesh = SkelMeshComponent ? SkelMeshComponent->GetSkeletalMeshAsset() : nullptr;
2601 Если ( Mesh )
2603   Вызывает Mesh->Modify()
2604   Вызывает Mesh->SetFloorOffset(NewValue)
2605   Вызывает UpdateCameraSetup()
2606   Вызывает Invalidate()
```

<a id="sym-1069139"></a>

## FAnimationViewportClient::ToggleCPUSkinning

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2610 · function

```
void FAnimationViewportClient::ToggleCPUSkinning()
```

AST · строки 2610–2618

```
2612 Вызывает GetPreviewScene()->ForEachPreviewMesh([this](UDebugSkelMeshComponent* PreviewMeshComponent) { const bool bCurVal = PreviewMeshComponent->GetCPUSkinningEnabled(); PreviewMeshComponent->SetCPUSkinningEnabled(!bCurVal); })
2617 Вызывает Invalidate()
```

<a id="sym-1069140"></a>

## FAnimationViewportClient::ToggleCPUSkinning::__anon0ea2dae30502

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2613 · function

```
FAnimationViewportClient::ToggleCPUSkinning::__anon0ea2dae30502(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 2613–2616

```
2612 Захват лямбды — [this]
2614 Объявляет — const bool bCurVal = PreviewMeshComponent->GetCPUSkinningEnabled();
2615 Вызывает PreviewMeshComponent->SetCPUSkinningEnabled(!bCurVal)
```

<a id="sym-1069141"></a>

## FAnimationViewportClient::IsSetCPUSkinningChecked

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2620 · function

```
bool FAnimationViewportClient::IsSetCPUSkinningChecked() const
```

AST · строки 2620–2628

```
2622 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2623 Если (PreviewMeshComponent != nullptr)
2625   Возвращает PreviewMeshComponent->GetCPUSkinningEnabled()
2627 Возвращает false
```

<a id="sym-1069142"></a>

## FAnimationViewportClient::ToggleShowNormals

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2630 · function

```
void FAnimationViewportClient::ToggleShowNormals()
```

AST · строки 2630–2639

```
2632 Вызывает GetPreviewScene()->ForEachPreviewMesh([this](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->bDrawNormals = !PreviewMeshComponent->bDrawNormals; PreviewMeshComponent->MarkRenderStateDirty(); })
2638 Вызывает Invalidate()
```

<a id="sym-1069143"></a>

## FAnimationViewportClient::ToggleShowNormals::__anon0ea2dae30602

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2633 · function

```
FAnimationViewportClient::ToggleShowNormals::__anon0ea2dae30602(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 2633–2636

```
2632 Захват лямбды — [this]
2634 Записывает в PreviewMeshComponent->bDrawNormals значение !PreviewMeshComponent->bDrawNormals
2635 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1069144"></a>

## FAnimationViewportClient::IsSetShowNormalsChecked

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2641 · function

```
bool FAnimationViewportClient::IsSetShowNormalsChecked() const
```

AST · строки 2641–2649

```
2643 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2644 Если (PreviewMeshComponent != nullptr)
2646   Возвращает PreviewMeshComponent->bDrawNormals
2648 Возвращает false
```

<a id="sym-1069145"></a>

## FAnimationViewportClient::ToggleShowTangents

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2651 · function

```
void FAnimationViewportClient::ToggleShowTangents()
```

AST · строки 2651–2660

```
2653 Вызывает GetPreviewScene()->ForEachPreviewMesh([this](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->bDrawTangents = !PreviewMeshComponent->bDrawTangents; PreviewMeshComponent->MarkRenderStateDirty(); })
2659 Вызывает Invalidate()
```

<a id="sym-1069146"></a>

## FAnimationViewportClient::ToggleShowTangents::__anon0ea2dae30702

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2654 · function

```
FAnimationViewportClient::ToggleShowTangents::__anon0ea2dae30702(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 2654–2657

```
2653 Захват лямбды — [this]
2655 Записывает в PreviewMeshComponent->bDrawTangents значение !PreviewMeshComponent->bDrawTangents
2656 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1069147"></a>

## FAnimationViewportClient::IsSetShowTangentsChecked

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2662 · function

```
bool FAnimationViewportClient::IsSetShowTangentsChecked() const
```

AST · строки 2662–2670

```
2664 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2665 Если (PreviewMeshComponent != nullptr)
2667   Возвращает PreviewMeshComponent->bDrawTangents
2669 Возвращает false
```

<a id="sym-1069148"></a>

## FAnimationViewportClient::ToggleShowBinormals

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2672 · function

```
void FAnimationViewportClient::ToggleShowBinormals()
```

AST · строки 2672–2681

```
2674 Вызывает GetPreviewScene()->ForEachPreviewMesh([this](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->bDrawBinormals = !PreviewMeshComponent->bDrawBinormals; PreviewMeshComponent->MarkRenderStateDirty(); })
2680 Вызывает Invalidate()
```

<a id="sym-1069149"></a>

## FAnimationViewportClient::ToggleShowBinormals::__anon0ea2dae30802

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2675 · function

```
FAnimationViewportClient::ToggleShowBinormals::__anon0ea2dae30802(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 2675–2678

```
2674 Захват лямбды — [this]
2676 Записывает в PreviewMeshComponent->bDrawBinormals значение !PreviewMeshComponent->bDrawBinormals
2677 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1069150"></a>

## FAnimationViewportClient::IsSetShowBinormalsChecked

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2683 · function

```
bool FAnimationViewportClient::IsSetShowBinormalsChecked() const
```

AST · строки 2683–2691

```
2685 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2686 Если (PreviewMeshComponent != nullptr)
2688   Возвращает PreviewMeshComponent->bDrawBinormals
2690 Возвращает false
```

<a id="sym-1069151"></a>

## FAnimationViewportClient::SetDrawUVOverlay

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2693 · function

```
void FAnimationViewportClient::SetDrawUVOverlay(bool bInDrawUVs)
```

AST · строки 2693–2697

```
2695 Записывает в bDrawUVs значение bInDrawUVs
2696 Вызывает Invalidate()
```

<a id="sym-1069152"></a>

## FAnimationViewportClient::IsSetDrawUVOverlayChecked

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2699 · function

```
bool FAnimationViewportClient::IsSetDrawUVOverlayChecked() const
```

AST · строки 2699–2702

```
2701 Возвращает bDrawUVs
```

<a id="sym-1069153"></a>

## FAnimationViewportClient::OnSetShowMeshStats

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2704 · function

```
void FAnimationViewportClient::OnSetShowMeshStats(int32 ShowMode)
```

Передаёт управление ConfigOption->SetShowMeshStats с аргументами ShowMode. Сам вызов записан как отдельная инструкция.

AST · строки 2704–2707

```
2706 Вызывает ConfigOption->SetShowMeshStats(ShowMode)
```

<a id="sym-1069154"></a>

## FAnimationViewportClient::IsShowingMeshStats

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2709 · function

```
bool FAnimationViewportClient::IsShowingMeshStats() const
```

AST · строки 2709–2714

```
2711 Объявляет — const bool bShouldBeEnabled = ConfigOption->ShowMeshStats != EDisplayInfoMode::None;
2713 Возвращает bShouldBeEnabled && bShowMeshStats
```

<a id="sym-1069155"></a>

## FAnimationViewportClient::IsShowingSelectedNodeStats

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2716 · function

```
bool FAnimationViewportClient::IsShowingSelectedNodeStats() const
```

Результат определяет оператор == для левого операнда ConfigOption->ShowMeshStats и правого операнда EDisplayInfoMode::SkeletalControls.

AST · строки 2716–2719

```
2718 Возвращает ConfigOption->ShowMeshStats == EDisplayInfoMode::SkeletalControls
```

<a id="sym-1069156"></a>

## FAnimationViewportClient::IsDetailedMeshStats

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2721 · function

```
bool FAnimationViewportClient::IsDetailedMeshStats() const
```

Результат определяет оператор == для левого операнда ConfigOption->ShowMeshStats и правого операнда EDisplayInfoMode::Detailed.

AST · строки 2721–2724

```
2723 Возвращает ConfigOption->ShowMeshStats == EDisplayInfoMode::Detailed
```

<a id="sym-1069157"></a>

## FAnimationViewportClient::GetShowMeshStats

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2726 · function

```
int32 FAnimationViewportClient::GetShowMeshStats() const
```

AST · строки 2726–2729

```
2728 Возвращает ConfigOption->ShowMeshStats
```

<a id="sym-1069158"></a>

## FAnimationViewportClient::GetAnimPreviewScenePtr

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2731 · function

```
TSharedPtr<class FAnimationEditorPreviewScene> FAnimationViewportClient::GetAnimPreviewScenePtr() const
```

AST · строки 2731–2734

```
2733 Возвращает StaticCastSharedPtr<FAnimationEditorPreviewScene>(PreviewScenePtr)
```

<a id="sym-1069159"></a>

## FAnimationViewportClient::GetAnimPreviewScene

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2736 · function

```
TSharedRef<FAnimationEditorPreviewScene> FAnimationViewportClient::GetAnimPreviewScene() const
```

AST · строки 2736–2739

```
2738 Возвращает StaticCastSharedRef<FAnimationEditorPreviewScene>(GetPreviewScene())
```

<a id="sym-1069160"></a>

## FAnimationViewportClient::PerspectiveCameraMoved

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2741 · function

```
void FAnimationViewportClient::PerspectiveCameraMoved()
```

AST · строки 2741–2749

```
2743 Вызывает FEditorViewportClient::PerspectiveCameraMoved()
2745 Если (bHasAudioFocus)
2747   Вызывает UpdateAudioListener()
```

<a id="sym-1069161"></a>

## FAnimationViewportClient::HandleInvalidateViews

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2751 · function

```
void FAnimationViewportClient::HandleInvalidateViews()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2751–2754

```
2753 Вызывает Invalidate()
```

<a id="sym-1069162"></a>

## FAnimationViewportClient::HandleFocusViews

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2756 · function

```
void FAnimationViewportClient::HandleFocusViews()
```

AST · строки 2756–2760

```
2758 Вызывает SetCameraFollowMode(EAnimationViewportCameraFollowMode::None)
2759 Вызывает FocusViewportOnPreviewMesh(false)
```

<a id="sym-1069163"></a>

## FAnimationViewportClient::CanCycleWidgetMode

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2762 · function

```
bool FAnimationViewportClient::CanCycleWidgetMode() const
```

AST · строки 2762–2765

```
2764 Возвращает ModeTools ? ModeTools->CanCycleWidgetMode() : false
```

<a id="sym-1069164"></a>

## FAnimationViewportClient::UpdateAudioListener

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2767 · function

```
void FAnimationViewportClient::UpdateAudioListener(const FSceneView & View)
```

Передаёт управление UpdateAudioListener без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2767–2770

```
2769 Вызывает UpdateAudioListener()
```

<a id="sym-1069165"></a>

## FAnimationViewportClient::UpdateAudioListener

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2772 · function

```
void FAnimationViewportClient::UpdateAudioListener() const
```

AST · строки 2772–2789

```
2774 Объявляет — UWorld* ViewportWorld = GetWorld();
2776 Если (ViewportWorld)
2778   Если (FAudioDevice* AudioDevice = ViewportWorld->GetAudioDeviceRaw())
2780     Объявляет — const FVector& ViewLocation = GetViewLocation();
2781     Объявляет — const FRotator& ViewRotation = GetViewRotation();
2783     Объявляет — FTransform ListenerTransform(ViewRotation);
2784     Вызывает ListenerTransform.SetLocation(ViewLocation)
2786     Вызывает AudioDevice->SetListener(ViewportWorld, 0, ListenerTransform, 0.0f)
```

<a id="sym-1069166"></a>

## FAnimationViewportClient::SetupViewForRendering

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2791 · function

```
void FAnimationViewportClient::SetupViewForRendering(FSceneViewFamily & ViewFamily,FSceneView & View)
```

AST · строки 2791–2802

```
2793 Вызывает FEditorViewportClient::SetupViewForRendering( ViewFamily, View )
2796 Объявляет — const UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene()->GetPreviewMeshComponent();
2797 Если (PreviewMeshComponent != nullptr && PreviewMeshComponent->MeshObject != nullptr)
2799   Объявляет — const FBoxSphereBounds& SkelBounds = PreviewMeshComponent->Bounds;
2800   Записывает в CachedScreenSize значение ComputeBoundsScreenSize(SkelBounds.Origin, static_cast<float>(SkelBounds.SphereRadius), View)
```

<a id="sym-1069167"></a>

## FAnimationViewportClient::HandleToggleShowFlag

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2804 · function

```
void FAnimationViewportClient::HandleToggleShowFlag(FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

AST · строки 2804–2815

```
2806 Вызывает FEditorViewportClient::HandleToggleShowFlag(EngineShowFlagIndex)
2808 Вызывает GetPreviewScene()->ForEachPreviewMesh([this](UDebugSkelMeshComponent* InMesh) { InMesh->bDisplayVertexColors = EngineShowFlags.VertexColors; InMesh->MarkRenderStateDirty(); })
2814 Вызывает ConfigOption->SetShowGrid(EngineShowFlags.Grid)
```

<a id="sym-1069168"></a>

## FAnimationViewportClient::HandleToggleShowFlag::__anon0ea2dae30902

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2809 · function

```
FAnimationViewportClient::HandleToggleShowFlag::__anon0ea2dae30902(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 2809–2812

```
2808 Захват лямбды — [this]
2810 Записывает в InMesh->bDisplayVertexColors значение EngineShowFlags.VertexColors
2811 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1069169"></a>

## FAnimationViewportClient::OnCameraControllerChanged

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2817 · function

```
void FAnimationViewportClient::OnCameraControllerChanged()
```

AST · строки 2817–2821

```
2819 Объявляет — TSharedPtr<FEditorCameraController> Override = GetAnimPreviewScene()->GetCurrentCameraOverride();
2820 Записывает в CameraController значение Override.IsValid() ? Override.Get() : CachedDefaultCameraController
```

<a id="sym-1069170"></a>

## FAnimationViewportClient::CalcViewRotationMatrix

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2823 · function

```
FMatrix FAnimationViewportClient::CalcViewRotationMatrix(const FRotator & InViewRotation) const
```

AST · строки 2823–2849

```
2825 Объявляет — auto ComputeOrbitMatrix = [this](const FViewportCameraTransform& InViewTransform) { FTransform Transform = FTransform( -InViewTransform.GetLookAt() ) * FTransform( OrbitRotation.Inverse() ) * FTransform( FRotator(0, InViewTransform.GetRotation().Yaw,0) ) * FTransform( FRotator(0, 0, InViewTransform.GetRotation().Pitch) ) * FTransform( FVector(0, (InViewTransform.GetLocation() - InViewTransform.GetLookAt()).Size(), 0) ); return Transform.ToMatrixNoScale() * FInverseRotationMatrix( FRotator(0,90.f,0) ); };
2837 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
2839 Если (bUsingOrbitCamera)
2842   Возвращает FTranslationMatrix(ViewTransform.GetLocation()) * ComputeOrbitMatrix(ViewTransform)
2844 Иначе
2847   Возвращает FInverseRotationMatrix(InViewRotation)
```

<a id="sym-1069171"></a>

## FAnimationViewportClient::CalcViewRotationMatrix::__anon0ea2dae30a02

Source/Editor/Persona/Private/AnimationEditorViewportClient.cpp, строка 2826 · function

```
FAnimationViewportClient::CalcViewRotationMatrix::__anon0ea2dae30a02(const FViewportCameraTransform& InViewTransform)
```

Лямбда AST · строки 2826–2835

```
2825 Захват лямбды — [this]
2827 Объявляет — FTransform Transform = FTransform( -InViewTransform.GetLookAt() ) * FTransform( OrbitRotation.Inverse() ) * FTransform( FRotator(0, InViewTransform.GetRotation().Yaw,0) ) * FTransform( FRotator(0, 0, InViewTransform.GetRotation().Pitch) ) * FTransform( FVector(0, (InViewTransform.GetLocation() - InViewTransform.GetLookAt()).Size(), 0) );
2834 Возвращает Transform.ToMatrixNoScale() * FInverseRotationMatrix( FRotator(0,90.f,0) )
```

<a id="sym-1069172"></a>

## SApexClothingOptionWindow::Construct

Source/Editor/Persona/Private/ApexClothingOptionWindow.cpp, строка 19 · function

```
void SApexClothingOptionWindow::Construct(const FArguments & InArgs)
```

AST · строки 19–63

```
21 Записывает в WidgetWindow значение InArgs._WidgetWindow
23 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot().AutoHeight() .Padding(5) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text( FText::Format( LOCTEXT("MultiLODsExplanation", "This asset has {0} LODs.\nYou can enable or diable clothing LOD by \"Enable Clothing LOD\" check box in Materials section."), FText::AsNumber( InArgs._NumLODs ) ) ) ] +SVerticalBox::Slot().AutoHeight() .Padding(5) .HAlign(HAlign_Center) [ InArgs._ApexDetails->AsShared() ] +SVerticalBox::Slot().AutoHeight() .Padding(5) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ApexClothingOption_Import", "Import")) .OnClicked(this, &SApexClothingOptionWindow::OnImport) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ApexClothingOption_Cancel", "Cancel")) .OnClicked(this, &SApexClothingOptionWindow::OnCancel) ] ] ] ]
```

<a id="sym-1069173"></a>

## SApexClothingOptionWindow::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 18 · function

```
SApexClothingOptionWindow::SLATE_BEGIN_ARGS(SApexClothingOptionWindow)
```

AST · строки 18–22

```
19 Инициализирует — : _WidgetWindow() , _NumLODs() , _ApexDetails()
22 Пустое тело функции.
```

<a id="sym-1069174"></a>

## SApexClothingOptionWindow::Construct

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 30 · prototype

```
void SApexClothingOptionWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069172)

<a id="sym-1069175"></a>

## SApexClothingOptionWindow::OnImport

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 32 · function

```
FReply SApexClothingOptionWindow::OnImport()
```

AST · строки 32–40

```
34 Записывает в bCanImport значение true
35 Если ( WidgetWindow.IsValid() )
37   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
39 Возвращает FReply::Handled()
```

<a id="sym-1069176"></a>

## SApexClothingOptionWindow::OnCancel

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 42 · function

```
FReply SApexClothingOptionWindow::OnCancel()
```

AST · строки 42–50

```
44 Записывает в bCanImport значение false
45 Если ( WidgetWindow.IsValid() )
47   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
49 Возвращает FReply::Handled()
```

<a id="sym-1069177"></a>

## SApexClothingOptionWindow::IsCheckedLOD

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 52 · function

```
ECheckBoxState SApexClothingOptionWindow::IsCheckedLOD() const
```

Выбирает возвращаемое выражение по условию bUseLOD. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 52–55

```
54 Возвращает bUseLOD ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069178"></a>

## SApexClothingOptionWindow::OnUseLOD

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 57 · function

```
void SApexClothingOptionWindow::OnUseLOD(ECheckBoxState CheckState)
```

AST · строки 57–60

```
59 Записывает в bUseLOD значение (CheckState == ECheckBoxState::Checked)
```

<a id="sym-1069179"></a>

## SApexClothingOptionWindow::CanImport

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 62 · function

```
bool SApexClothingOptionWindow::CanImport() const
```

AST · строки 62–65

```
64 Возвращает bCanImport
```

<a id="sym-1069180"></a>

## SApexClothingOptionWindow::IsUsingLOD

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 67 · function

```
bool SApexClothingOptionWindow::IsUsingLOD()
```

AST · строки 67–70

```
69 Возвращает bUseLOD
```

<a id="sym-1069181"></a>

## SApexClothingOptionWindow::SApexClothingOptionWindow

Source/Editor/Persona/Private/ApexClothingOptionWindow.h, строка 72 · function

```
SApexClothingOptionWindow::SApexClothingOptionWindow()
```

AST · строки 72–75

```
73 Инициализирует — : bCanImport(false) , bUseLOD(true)
75 Пустое тело функции.
```

<a id="sym-1069182"></a>

## SAssetSearchBoxForBones::SAssetSearchBoxForBones

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 12 · function

```
SAssetSearchBoxForBones::SAssetSearchBoxForBones()
```

AST · строки 12–18

```
14 Если (GEditor)
16   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1069183"></a>

## SAssetSearchBoxForBones::~SAssetSearchBoxForBones

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 20 · function

```
SAssetSearchBoxForBones::~SAssetSearchBoxForBones()
```

AST · строки 20–26

```
22 Если (GEditor)
24   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1069184"></a>

## SAssetSearchBoxForBones::Construct

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 28 · function

```
void SAssetSearchBoxForBones::Construct(const FArguments & InArgs,const class UObject * Outer,TSharedPtr<class IPropertyHandle> BoneNameProperty)
```

AST · строки 28–83

```
30 Вызывает check(Outer)
32 Записывает в BonePropertyHandle значение BoneNameProperty
35 Вызывает BonePropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SAssetSearchBoxForBones::RefreshName))
37 Объявляет — const USkeleton* Skeleton = NULL;
39 Объявляет — TArray<FAssetSearchBoxSuggestion> PossibleSuggestions;
40 Если ( const USkeletalMesh* SkeletalMesh = Cast<const USkeletalMesh>(Outer) )
42   Если ( InArgs._IncludeSocketsForSuggestions.Get() )
44     Цикл — for( auto SocketIt=const_cast<USkeletalMesh*>(SkeletalMesh)->GetMeshOnlySocketList().CreateConstIterator(); SocketIt; ++SocketIt )
46       Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion::MakeSimpleSuggestion((*SocketIt)->SocketName.ToString()))
49   Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
51 Иначе
53   Записывает в Skeleton значение Cast<const USkeleton>(Outer)
55 Если ( Skeleton )
57   Если (InArgs._IncludeSocketsForSuggestions.Get())
59     Цикл — for( auto SocketIt=Skeleton->Sockets.CreateConstIterator(); SocketIt; ++SocketIt )
61       Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion::MakeSimpleSuggestion((*SocketIt)->SocketName.ToString()))
65   Объявляет — const TArray<FMeshBoneInfo>& Bones = Skeleton->GetReferenceSkeleton().GetRefBoneInfo();
66   Цикл — for( auto BoneIt=Bones.CreateConstIterator(); BoneIt; ++BoneIt )
68     Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion::MakeSimpleSuggestion(BoneIt->Name.ToString()))
73 Операция — ChildSlot [ SAssignNew(SearchBox, SAssetSearchBox) .InitialText(GetBoneName()) .HintText(InArgs._HintText) .OnTextCommitted(InArgs._OnTextCommitted) .PossibleSuggestions(PossibleSuggestions) .DelayChangeNotificationsWhileTyping( true ) .MustMatchPossibleSuggestions(InArgs._MustMatchPossibleSuggestions) ]
```

<a id="sym-1069185"></a>

## SAssetSearchBoxForBones::RefreshName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 85 · function

```
void SAssetSearchBoxForBones::RefreshName()
```

AST · строки 85–91

```
87 Если (SearchBox.IsValid())
89   Вызывает SearchBox->SetText(GetBoneName())
```

<a id="sym-1069186"></a>

## SAssetSearchBoxForBones::GetBoneName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 93 · function

```
FText SAssetSearchBoxForBones::GetBoneName() const
```

AST · строки 93–101

```
95 Объявляет — FName CurValue;
96 Если (BonePropertyHandle.IsValid())
98   Вызывает BonePropertyHandle->GetValue(CurValue)
100 Возвращает CurValue.IsNone() ? FText::GetEmpty() : FText::FromName(CurValue)
```

<a id="sym-1069187"></a>

## SAssetSearchBoxForCurves::SAssetSearchBoxForCurves

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 103 · function

```
SAssetSearchBoxForCurves::SAssetSearchBoxForCurves()
```

AST · строки 103–109

```
105 Если (GEditor)
107   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1069188"></a>

## SAssetSearchBoxForCurves::~SAssetSearchBoxForCurves

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 111 · function

```
SAssetSearchBoxForCurves::~SAssetSearchBoxForCurves()
```

AST · строки 111–117

```
113 Если (GEditor)
115   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1069189"></a>

## SAssetSearchBoxForCurves::Construct

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 119 · function

```
void SAssetSearchBoxForCurves::Construct(const FArguments & InArgs,const class USkeleton * InSkeleton,TSharedPtr<class IPropertyHandle> CurveNameProperty)
```

AST · строки 119–138

```
121 Вызывает check(InSkeleton)
123 Записывает в CurveNamePropertyHandle значение CurveNameProperty
125 Записывает в Skeleton значение MakeWeakObjectPtr(const_cast<USkeleton*>(InSkeleton))
128 Операция — ChildSlot [ SAssignNew(SearchBox, SAssetSearchBox) .InitialText(GetCurveName()) .HintText(InArgs._HintText) .OnTextCommitted(InArgs._OnTextCommitted) .PossibleSuggestions(this, &SAssetSearchBoxForCurves::GetCurveSearchSuggestions) .DelayChangeNotificationsWhileTyping(true) .MustMatchPossibleSuggestions(InArgs._MustMatchPossibleSuggestions) ]
```

<a id="sym-1069190"></a>

## SAssetSearchBoxForCurves::GetCurveName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 140 · function

```
FText SAssetSearchBoxForCurves::GetCurveName() const
```

AST · строки 140–148

```
142 Объявляет — FName CurValue;
143 Если (CurveNamePropertyHandle.IsValid())
145   Вызывает CurveNamePropertyHandle->GetValue(CurValue)
147 Возвращает CurValue.IsNone() ? FText::GetEmpty() : FText::FromName(CurValue)
```

<a id="sym-1069191"></a>

## SAssetSearchBoxForCurves::RefreshName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 150 · function

```
void SAssetSearchBoxForCurves::RefreshName()
```

AST · строки 150–156

```
152 Если (SearchBox.IsValid())
154   Вызывает SearchBox->SetText(GetCurveName())
```

<a id="sym-1069192"></a>

## SAssetSearchBoxForCurves::GetCurveSearchSuggestions

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.cpp, строка 158 · function

```
TArray<FAssetSearchBoxSuggestion> SAssetSearchBoxForCurves::GetCurveSearchSuggestions() const
```

AST · строки 158–192

```
160 Объявляет — TArray<FAssetSearchBoxSuggestion> PossibleSuggestions;
161 Если (USkeleton* Skel = Skeleton.Get())
164   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
166   Объявляет — FARFilter Filter;
167   Записывает в Filter.bRecursiveClasses значение true
168   Вызывает Filter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
169   Вызывает Filter.TagsAndValues.Add(TEXT("Skeleton"), FAssetData(Skel).GetExportTextName())
171   Объявляет — TArray<FAssetData> Assets;
172   Вызывает AssetRegistryModule.Get().GetAssets(Filter, Assets)
174   Перебор — for(const FAssetData& AssetData : Assets)
176     Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(USkeleton::CurveNameTag);
177     Если (!TagValue.IsEmpty())
179       Объявляет — TArray<FString> ParsedCurveNames;
180       Если (TagValue.ParseIntoArray(ParsedCurveNames, *USkeleton::CurveTagDelimiter, true))
182         Перебор — for (const FString& CurveString : ParsedCurveNames)
184           Вызывает PossibleSuggestions.Add(FAssetSearchBoxSuggestion::MakeSimpleSuggestion(CurveString))
191 Возвращает PossibleSuggestions
```

<a id="sym-1069193"></a>

## SAssetSearchBoxForBones::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 18 · function

```
SAssetSearchBoxForBones::SLATE_BEGIN_ARGS(SAssetSearchBoxForBones)
```

AST · строки 18–23

```
19 Инициализирует — : _OnTextCommitted() , _HintText() , _MustMatchPossibleSuggestions( false ) , _IncludeSocketsForSuggestions( false )
23 Пустое тело функции.
```

<a id="sym-1069194"></a>

## SAssetSearchBoxForBones::SLATE_ARGUMENT

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 26 · prototype

```
SAssetSearchBoxForBones::SLATE_ARGUMENT(EMenuPlacement,SuggestionListPlacement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Where to place the suggestion list
```

<a id="sym-1069195"></a>

## SAssetSearchBoxForBones::~SAssetSearchBoxForBones

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 43 · prototype

```
SAssetSearchBoxForBones::~SAssetSearchBoxForBones()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069183)

<a id="sym-1069196"></a>

## SAssetSearchBoxForBones::Construct

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 46 · prototype

```
void SAssetSearchBoxForBones::Construct(const FArguments & InArgs,const class UObject * Outer,TSharedPtr<class IPropertyHandle> ParentBoneProperty)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069184)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1069197"></a>

## SAssetSearchBoxForBones::RefreshName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 49 · prototype

```
void SAssetSearchBoxForBones::RefreshName()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069185)

Комментарий исходника

```
Refresh bone name
```

<a id="sym-1069198"></a>

## SAssetSearchBoxForBones::PostUndo

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 51 · function

```
void SAssetSearchBoxForBones::PostUndo(bool bSuccess)
```

Передаёт управление RefreshName без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает RefreshName()
```

<a id="sym-1069199"></a>

## SAssetSearchBoxForBones::PostRedo

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 52 · function

```
void SAssetSearchBoxForBones::PostRedo(bool bSuccess)
```

Передаёт управление RefreshName без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает RefreshName()
```

<a id="sym-1069200"></a>

## SAssetSearchBoxForBones::GetBoneName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 59 · prototype

```
FText SAssetSearchBoxForBones::GetBoneName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069186)

Комментарий исходника

```
Get the bone name to display
```

<a id="sym-1069201"></a>

## SAssetSearchBoxForCurves::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 66 · function

```
SAssetSearchBoxForCurves::SLATE_BEGIN_ARGS(SAssetSearchBoxForCurves)
```

AST · строки 66–71

```
67 Инициализирует — : _OnTextCommitted() , _HintText() , _MustMatchPossibleSuggestions(false) , _IncludeSocketsForSuggestions(false)
71 Пустое тело функции.
```

<a id="sym-1069202"></a>

## SAssetSearchBoxForCurves::SLATE_ARGUMENT

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 74 · prototype

```
SAssetSearchBoxForCurves::SLATE_ARGUMENT(EMenuPlacement,SuggestionListPlacement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Where to place the suggestion list
```

<a id="sym-1069203"></a>

## SAssetSearchBoxForCurves::~SAssetSearchBoxForCurves

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 91 · prototype

```
SAssetSearchBoxForCurves::~SAssetSearchBoxForCurves()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069188)

<a id="sym-1069204"></a>

## SAssetSearchBoxForCurves::Construct

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 94 · prototype

```
void SAssetSearchBoxForCurves::Construct(const FArguments & InArgs,const class USkeleton * InSkeleton,TSharedPtr<class IPropertyHandle> ParentCurveProperty)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069189)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1069205"></a>

## SAssetSearchBoxForCurves::RefreshName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 97 · prototype

```
void SAssetSearchBoxForCurves::RefreshName()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069191)

Комментарий исходника

```
Refresh curve name
```

<a id="sym-1069206"></a>

## SAssetSearchBoxForCurves::PostUndo

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 99 · function

```
void SAssetSearchBoxForCurves::PostUndo(bool bSuccess)
```

Передаёт управление RefreshName без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает RefreshName()
```

<a id="sym-1069207"></a>

## SAssetSearchBoxForCurves::PostRedo

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 100 · function

```
void SAssetSearchBoxForCurves::PostRedo(bool bSuccess)
```

Передаёт управление RefreshName без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает RefreshName()
```

<a id="sym-1069208"></a>

## SAssetSearchBoxForCurves::GetCurveSearchSuggestions

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 108 · prototype

```
TArray<FAssetSearchBoxSuggestion> SAssetSearchBoxForCurves::GetCurveSearchSuggestions() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069192)

Комментарий исходника

```
Get the search suggestions
```

<a id="sym-1069209"></a>

## SAssetSearchBoxForCurves::GetCurveName

Source/Editor/Persona/Private/AssetSearchBoxUtilPersona.h, строка 111 · prototype

```
FText SAssetSearchBoxForCurves::GetCurveName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069190)

Комментарий исходника

```
Get the curve name to display
```

<a id="sym-1069210"></a>

## FBlendProfileCustomization::MakeInstance

Source/Editor/Persona/Private/BlendProfileCustomization.cpp, строка 26 · function

```
TSharedRef<IPropertyTypeCustomization> FBlendProfileCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBlendProfileCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MakeShareable(new FBlendProfileCustomization)
```

<a id="sym-1069211"></a>

## FBlendProfileCustomization::CustomizeHeader

Source/Editor/Persona/Private/BlendProfileCustomization.cpp, строка 31 · function

```
void FBlendProfileCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 31–90

```
33 Объявляет — TSharedRef<SWidget> ValueCustomWidget = SNullWidget::NullWidget;
35 Объявляет — TArray<UObject*> OuterObjects;
36 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
38 Если (OuterObjects.Num() > 0)
41   Если (USkeleton* TargetSkeleton = GetSkeletonFromOuter(OuterObjects[0]))
43     Объявляет — TWeakPtr<IPropertyHandle> PropertyPtr(InStructPropertyHandle);
45     Объявляет — UObject* PropertyValue = nullptr;
46     Вызывает InStructPropertyHandle->GetValue(PropertyValue)
47     Объявляет — UBlendProfile* CurrentProfile = Cast<UBlendProfile>(PropertyValue);
49     Объявляет — const bool bUseAsBlendMask = InStructPropertyHandle->GetBoolMetaData(BlendProfileCustomizationNames::UseAsBlendMaskName);
50     Объявляет — const bool bUseAsBlendProfile = InStructPropertyHandle->GetBoolMetaData(BlendProfileCustomizationNames::UseAsBlendProfileName);
53     Объявляет — EBlendProfilePickerMode SupportedBlendProfileModes = (bUseAsBlendMask || bUseAsBlendProfile) ? EBlendProfilePickerMode(0) : EBlendProfilePickerMode::AllModes;
55     Если (bUseAsBlendProfile)
57       Обновляет SupportedBlendProfileModes операцией |= с EBlendProfilePickerMode::BlendProfile
59     Если (bUseAsBlendMask)
61       Обновляет SupportedBlendProfileModes операцией |= с EBlendProfilePickerMode::BlendMask
65     Объявляет — FBlendProfilePickerArgs Args;
66     Записывает в Args.bAllowNew значение false
67     Записывает в Args.bAllowModify значение false
68     Записывает в Args.bAllowClear значение true
69     Записывает в Args.OnBlendProfileSelected значение FOnBlendProfileSelected::CreateSP(this, &FBlendProfileCustomization::OnBlendProfileChanged, PropertyPtr)
70     Записывает в Args.InitialProfile значение CurrentProfile
71     Записывает в Args.SupportedBlendProfileModes значение SupportedBlendProfileModes
72     Записывает в Args.PropertyHandle значение InStructPropertyHandle
74     Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::Get().LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
75     Записывает в ValueCustomWidget значение SkeletonEditorModule.CreateBlendProfilePicker(TargetSkeleton, Args)
79 Операция — HeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(400.f) //Slightly wider since expected names are a bit longer if users use BlendProfileModes as suffix [ // If we can't find a skeleton, we can't use custom SWidget. Default to regular one. ValueCustomWidget != SNullWidget::NullWidget ? ValueCustomWidget : InStructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1069212"></a>

## FBlendProfileCustomization::OnBlendProfileChanged

Source/Editor/Persona/Private/BlendProfileCustomization.cpp, строка 92 · function

```
void FBlendProfileCustomization::OnBlendProfileChanged(UBlendProfile * NewProfile,TWeakPtr<IPropertyHandle> WeakPropertyHandle)
```

AST · строки 92–101

```
94 Если (!GIsTransacting)
96   Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
98     Вызывает PropertyHandle->SetValue(NewProfile)
```

<a id="sym-1069213"></a>

## FBlendProfileCustomization::GetSkeletonFromOuter

Source/Editor/Persona/Private/BlendProfileCustomization.cpp, строка 103 · function

```
USkeleton * FBlendProfileCustomization::GetSkeletonFromOuter(const UObject * Outer)
```

AST · строки 103–147

```
105 Объявляет — const UAnimBlueprint* AnimBlueprint = nullptr;
106 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(Outer))
109   Если (!BlendSpace->IsAsset())
111     Записывает в AnimBlueprint значение BlendSpace->GetTypedOuter<UAnimBlueprint>()
114 Если (const UEdGraphNode* OuterEdGraphNode = Cast<UEdGraphNode>(Outer))
116   Записывает в AnimBlueprint значение Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(OuterEdGraphNode))
118 Иначе
118   Если (const UEdGraph* OuterEdGraph = Cast<UEdGraph>(Outer))
120     Записывает в AnimBlueprint значение Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(OuterEdGraph))
122   Иначе
122     Если (const UPoseWatch* OuterPoseWatch = Cast<UPoseWatch>(Outer))
124       Записывает в AnimBlueprint значение Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(OuterPoseWatch->Node.Get()))
126     Иначе
126       Если (const UPoseWatchPoseElement* OuterPoseElement = Cast<UPoseWatchPoseElement>(Outer))
128         Если (const UPoseWatch* OuterPoseElementParent = OuterPoseElement->GetParent())
130           Записывает в AnimBlueprint значение Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(OuterPoseElementParent->Node.Get()))
135 Если (AnimBlueprint)
137   Возвращает AnimBlueprint->TargetSkeleton
140 Если (const UAnimationAsset* OuterAnimAsset = Cast<UAnimationAsset>(Outer))
143   Возвращает OuterAnimAsset->GetSkeleton()
146 Возвращает nullptr
```

<a id="sym-1069214"></a>

## FBlendProfileCustomization::MakeInstance

Source/Editor/Persona/Private/BlendProfileCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBlendProfileCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069210)

<a id="sym-1069215"></a>

## FBlendProfileCustomization::CustomizeHeader

Source/Editor/Persona/Private/BlendProfileCustomization.h, строка 15 · prototype

```
void FBlendProfileCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069211)

<a id="sym-1069216"></a>

## FBlendProfileCustomization::CustomizeChildren

Source/Editor/Persona/Private/BlendProfileCustomization.h, строка 18 · function

```
void FBlendProfileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1069217"></a>

## FBlendProfileCustomization::OnBlendProfileChanged

Source/Editor/Persona/Private/BlendProfileCustomization.h, строка 22 · prototype

```
void FBlendProfileCustomization::OnBlendProfileChanged(class UBlendProfile * NewProfile,TWeakPtr<IPropertyHandle> WeakPropertyHandle)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069212)

<a id="sym-1069218"></a>

## FBlendProfileCustomization::GetSkeletonFromOuter

Source/Editor/Persona/Private/BlendProfileCustomization.h, строка 23 · prototype

```
class:USkeleton * FBlendProfileCustomization::GetSkeletonFromOuter(const UObject * Outer)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069213)

<a id="sym-1069219"></a>

## SBlendProfileInterfaceWrapperPicker::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 34 · function

```
SBlendProfileInterfaceWrapperPicker::SLATE_BEGIN_ARGS(SBlendProfileInterfaceWrapperPicker)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1069220"></a>

## SBlendProfileInterfaceWrapperPicker::FPickerArgs::FPickerArgs

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 41 · function

```
SBlendProfileInterfaceWrapperPicker::FPickerArgs::FPickerArgs()
```

AST · строки 41–45

```
42 Инициализирует — : SupportedBlendProfileModes(EBlendProfilePickerMode::AllModes) , Outer(nullptr)
44 Пустое тело функции.
```

<a id="sym-1069221"></a>

## SBlendProfileInterfaceWrapperPicker::FPickerArgs::DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 47 · prototype

```
SBlendProfileInterfaceWrapperPicker::FPickerArgs::DECLARE_DELEGATE_OneParam(FOnBlendProfileChosen,UBlendProfile *)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendProfileChosen,UBlendProfile *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1069222"></a>

## SBlendProfileInterfaceWrapperPicker::Construct

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 62 · function

```
void SBlendProfileInterfaceWrapperPicker::Construct(const FArguments & InArgs,FPickerArgs ConstructArgs)
```

AST · строки 62–219

```
64 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::Get().LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
66 Объявляет — FBlendProfileInterfaceWrapper* BlendProfileInterface = nullptr;
68 Объявляет — void* StructAddress = nullptr;
69 Если (ConstructArgs.PropertyHandle->GetValueData(/*out*/ StructAddress) == FPropertyAccess::Success)
71   Записывает в BlendProfileInterface значение static_cast<FBlendProfileInterfaceWrapper*>(StructAddress)
74 Вызывает check(BlendProfileInterface)
76 Записывает в CustomSource значение "Skeleton"
77 Записывает в CustomSourceText значение LOCTEXT("Skeleton", "Skeleton")
79 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
80 Объявляет — const TArray<TSharedPtr<IBlendProfilePickerExtender>> BlendProfileExtenders = PersonaModule.GetCustomBlendProfiles();
84 Вызывает CustomSources.Add("Skeleton")
86 Перебор — for (const TSharedPtr<IBlendProfilePickerExtender>& BlendProfileExtender : BlendProfileExtenders)
88   Вызывает CustomSources.Add(BlendProfileExtender->GetId())
90   Если (!BlendProfileInterface->UsesSkeletonBlendProfile() && BlendProfileExtender->OwnsBlendProfileProvider(BlendProfileInterface->GetCustomProviderObject()))
92     Записывает в CustomSource значение BlendProfileExtender->GetId()
93     Записывает в CustomSourceText значение BlendProfileExtender->GetDisplayName()
98 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
100 Операция — ChildSlot [ SAssignNew(VerticalBox, SVerticalBox) ]
106 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SComboButton) .OnGetMenuContent_Lambda([this, ConstructArgs, BlendProfileExtenders]() { FMenuBuilder MenuBuilder(true, NULL); // Action for switching to using skeleton blend profiles { FUIAction Action(FExecuteAction::CreateLambda([this, ConstructArgs]() { CustomSource = "Skeleton"; CustomSourceText = LOCTEXT("Skeleton", "Skeleton"); CustomWidgetBox->SetContent(SNullWidget::NullWidget); ConstructArgs.OnProviderChanged.ExecuteIfBound(nullptr, nullptr); })); MenuBuilder.AddMenuEntry(LOCTEXT("Skeleton", "Skeleton"), FText::GetEmpty(), FSlateIcon(), Action); } for (const TSharedPtr<IBlendProfilePickerExtender>& BlendProfileExtender : BlendProfileExtenders) { FUIAction Action(FExecuteAction::CreateLambda([this, BlendProfileExtender, ConstructArgs]() { CustomSource = BlendProfileExtender->GetId(); CustomSourceText = BlendProfileExtender->GetDisplayName(); IBlendProfilePickerExtender::FPickerWidgetArgs Args; Args.InitialSelection = nullptr; Args.Outer = ConstructArgs.Outer; Args.SupportedBlendProfileModes = ConstructArgs.SupportedBlendProfileModes; Args.Skeleton = ConstructArgs.Skeleton; Args.OnProviderChanged = IBlendProfilePickerExtender::FPickerWidgetArgs::FOnBlendProfileProviderChanged::CreateLambda([this, ConstructArgs](TObjectPtr<UObject> NewSelection, IBlendProfileProviderInterface* Interface) { ConstructArgs.OnProviderChanged.ExecuteIfBound(NewSelection, Interface); }); CustomWidgetBox->SetContent(BlendProfileExtender->ConstructPickerWidget(Args)); })); MenuBuilder.AddMenuEntry(BlendProfileExtender->GetDisplayName(), FText::GetEmpty(), FSlateIcon(), Action); } return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return CustomSourceText; }) ] ]
161 Объявляет — FBlendProfilePickerArgs SkeletonPickerArgs;
162 Записывает в SkeletonPickerArgs.bAllowNew значение false
163 Записывает в SkeletonPickerArgs.bAllowModify значение false
164 Записывает в SkeletonPickerArgs.bAllowClear значение true
165 Записывает в SkeletonPickerArgs.OnBlendProfileSelected значение FOnBlendProfileSelected::CreateLambda([ConstructArgs](UBlendProfile* InBlendProfile) { ConstructArgs.OnBlendProfileChosen.ExecuteIfBound(InBlendProfile); })
169 Записывает в SkeletonPickerArgs.SupportedBlendProfileModes значение ConstructArgs.SupportedBlendProfileModes
170 Если (BlendProfileInterface->UsesSkeletonBlendProfile())
172   Записывает в SkeletonPickerArgs.InitialProfile значение BlendProfileInterface->GetBlendProfile()
175 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .Visibility_Lambda([this, ConstructArgs]() { return CustomSource == "Skeleton" ? EVisibility::Visible : EVisibility::Collapsed; }) [ SkeletonEditorModule.CreateBlendProfilePicker(ConstructArgs.Skeleton, SkeletonPickerArgs) ] ]
188 Операция — VerticalBox->AddSlot() .AutoHeight() [ SAssignNew(CustomWidgetBox, SBox) [ SNullWidget::NullWidget ] ]
199 Если (!BlendProfileInterface->UsesSkeletonBlendProfile())
201   Перебор — for (const TSharedPtr<IBlendProfilePickerExtender>& BlendProfileExtender : BlendProfileExtenders)
203     Если (BlendProfileExtender->OwnsBlendProfileProvider(BlendProfileInterface->GetCustomProviderObject()))
205       Объявляет — IBlendProfilePickerExtender::FPickerWidgetArgs PickerArgs;
206       Записывает в PickerArgs.InitialSelection значение BlendProfileInterface->GetCustomProviderObject()
207       Записывает в PickerArgs.OnProviderChanged значение IBlendProfilePickerExtender::FPickerWidgetArgs::FOnBlendProfileProviderChanged::CreateLambda([this, ConstructArgs](TObjectPtr<UObject> NewSelection, IBlendProfileProviderInterface* Interface) { ConstructArgs.OnProviderChanged.ExecuteIfBound(NewSelection, Interface); })
211       Записывает в PickerArgs.Outer значение ConstructArgs.Outer
212       Записывает в PickerArgs.SupportedBlendProfileModes значение ConstructArgs.SupportedBlendProfileModes
213       Записывает в PickerArgs.Skeleton значение ConstructArgs.Skeleton
215       Вызывает CustomWidgetBox->SetContent(BlendProfileExtender->ConstructPickerWidget(PickerArgs))
```

<a id="sym-1069223"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 111 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102()
```

Лямбда AST · строки 111–151

```
110 Захват лямбды — [this, ConstructArgs, BlendProfileExtenders]
112 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
116 Объявляет — FUIAction Action(FExecuteAction::CreateLambda([this, ConstructArgs]() { CustomSource = "Skeleton"; CustomSourceText = LOCTEXT("Skeleton", "Skeleton"); CustomWidgetBox->SetContent(SNullWidget::NullWidget); ConstructArgs.OnProviderChanged.ExecuteIfBound(nullptr, nullptr); }));
124 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("Skeleton", "Skeleton"), FText::GetEmpty(), FSlateIcon(), Action)
127 Перебор — for (const TSharedPtr<IBlendProfilePickerExtender>& BlendProfileExtender : BlendProfileExtenders)
129   Объявляет — FUIAction Action(FExecuteAction::CreateLambda([this, BlendProfileExtender, ConstructArgs]() { CustomSource = BlendProfileExtender->GetId(); CustomSourceText = BlendProfileExtender->GetDisplayName(); IBlendProfilePickerExtender::FPickerWidgetArgs Args; Args.InitialSelection = nullptr; Args.Outer = ConstructArgs.Outer; Args.SupportedBlendProfileModes = ConstructArgs.SupportedBlendProfileModes; Args.Skeleton = ConstructArgs.Skeleton; Args.OnProviderChanged = IBlendProfilePickerExtender::FPickerWidgetArgs::FOnBlendProfileProviderChanged::CreateLambda([this, ConstructArgs](TObjectPtr<UObject> NewSelection, IBlendProfileProviderInterface* Interface) { ConstructArgs.OnProviderChanged.ExecuteIfBound(NewSelection, Interface); }); CustomWidgetBox->SetContent(BlendProfileExtender->ConstructPickerWidget(Args)); }));
147   Вызывает MenuBuilder.AddMenuEntry(BlendProfileExtender->GetDisplayName(), FText::GetEmpty(), FSlateIcon(), Action)
150 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1069224"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102::__anonaafc33440202

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 117 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102::__anonaafc33440202()
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [this, ConstructArgs]
118 Записывает в CustomSource значение "Skeleton"
119 Записывает в CustomSourceText значение LOCTEXT("Skeleton", "Skeleton")
120 Вызывает CustomWidgetBox->SetContent(SNullWidget::NullWidget)
121 Вызывает ConstructArgs.OnProviderChanged.ExecuteIfBound(nullptr, nullptr)
```

<a id="sym-1069225"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102::__anonaafc33440302

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 130 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102::__anonaafc33440302()
```

Лямбда AST · строки 130–145

```
129 Захват лямбды — [this, BlendProfileExtender, ConstructArgs]
131 Записывает в CustomSource значение BlendProfileExtender->GetId()
132 Записывает в CustomSourceText значение BlendProfileExtender->GetDisplayName()
134 Объявляет — IBlendProfilePickerExtender::FPickerWidgetArgs Args;
135 Записывает в Args.InitialSelection значение nullptr
136 Записывает в Args.Outer значение ConstructArgs.Outer
137 Записывает в Args.SupportedBlendProfileModes значение ConstructArgs.SupportedBlendProfileModes
138 Записывает в Args.Skeleton значение ConstructArgs.Skeleton
139 Записывает в Args.OnProviderChanged значение IBlendProfilePickerExtender::FPickerWidgetArgs::FOnBlendProfileProviderChanged::CreateLambda([this, ConstructArgs](TObjectPtr<UObject> NewSelection, IBlendProfileProviderInterface* Interface) { ConstructArgs.OnProviderChanged.ExecuteIfBound(NewSelection, Interface); })
144 Вызывает CustomWidgetBox->SetContent(BlendProfileExtender->ConstructPickerWidget(Args))
```

<a id="sym-1069226"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102::__anonaafc33440302::__anonaafc33440402

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 140 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440102::__anonaafc33440302::__anonaafc33440402(TObjectPtr<UObject> NewSelection, IBlendProfileProviderInterface* Interface)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this, ConstructArgs]
141 Вызывает ConstructArgs.OnProviderChanged.ExecuteIfBound(NewSelection, Interface)
```

<a id="sym-1069227"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440502

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 155 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440502()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает CustomSourceText
```

<a id="sym-1069228"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440602

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 166 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440602(UBlendProfile* InBlendProfile)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [ConstructArgs]
167 Вызывает ConstructArgs.OnBlendProfileChosen.ExecuteIfBound(InBlendProfile)
```

<a id="sym-1069229"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440702

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 179 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440702()
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this, ConstructArgs]
179 Возвращает CustomSource == "Skeleton" ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1069230"></a>

## SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440802

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 208 · function

```
SBlendProfileInterfaceWrapperPicker::Construct::__anonaafc33440802(TObjectPtr<UObject> NewSelection, IBlendProfileProviderInterface* Interface)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this, ConstructArgs]
209 Вызывает ConstructArgs.OnProviderChanged.ExecuteIfBound(NewSelection, Interface)
```

<a id="sym-1069231"></a>

## FBlendProfileInterfaceWrapperCustomization::MakeInstance

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 230 · function

```
TSharedRef<IPropertyTypeCustomization> FBlendProfileInterfaceWrapperCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBlendProfileInterfaceWrapperCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает MakeShareable(new FBlendProfileInterfaceWrapperCustomization)
```

<a id="sym-1069232"></a>

## FBlendProfileInterfaceWrapperCustomization::CustomizeHeader

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 235 · function

```
void FBlendProfileInterfaceWrapperCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 235–301

```
237 Объявляет — TSharedRef<SWidget> ValueCustomWidget = SNullWidget::NullWidget;
239 Объявляет — TArray<UObject*> OuterObjects;
240 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
242 Если (OuterObjects.Num() > 0)
245   Если (USkeleton* TargetSkeleton = GetSkeletonFromOuter(OuterObjects[0]))
247     Объявляет — TWeakPtr<IPropertyHandle> PropertyPtr(InStructPropertyHandle);
249     Объявляет — const bool bUseAsBlendMask = InStructPropertyHandle->GetBoolMetaData("UseAsBlendMask");
250     Объявляет — const bool bUseAsBlendProfile = InStructPropertyHandle->GetBoolMetaData("UseAsBlendProfile");
253     Объявляет — EBlendProfilePickerMode SupportedBlendProfileModes = (bUseAsBlendMask || bUseAsBlendProfile) ? EBlendProfilePickerMode(0) : EBlendProfilePickerMode::AllModes;
255     Если (bUseAsBlendProfile)
257       Обновляет SupportedBlendProfileModes операцией |= с EBlendProfilePickerMode::BlendProfile
259     Если (bUseAsBlendMask)
261       Обновляет SupportedBlendProfileModes операцией |= с EBlendProfilePickerMode::BlendMask
279     Объявляет — SBlendProfileInterfaceWrapperPicker::FPickerArgs WrapperArgs;
280     Записывает в WrapperArgs.Skeleton значение TargetSkeleton
281     Записывает в WrapperArgs.SupportedBlendProfileModes значение SupportedBlendProfileModes
282     Записывает в WrapperArgs.PropertyHandle значение InStructPropertyHandle
283     Записывает в WrapperArgs.Outer значение OuterObjects[0]
284     Записывает в WrapperArgs.OnProviderChanged значение IBlendProfilePickerExtender::FPickerWidgetArgs::FOnBlendProfileProviderChanged::CreateSP(this, &FBlendProfileInterfaceWrapperCustomization::OnBlendProfileProviderChanged, PropertyPtr, OuterObjects[0])
285     Записывает в WrapperArgs.OnBlendProfileChosen значение SBlendProfileInterfaceWrapperPicker::FPickerArgs::FOnBlendProfileChosen::CreateSP(this, &FBlendProfileInterfaceWrapperCustomization::OnBlendProfileChanged, PropertyPtr, OuterObjects[0])
287     Записывает в ValueCustomWidget значение SNew(SBlendProfileInterfaceWrapperPicker, WrapperArgs)
291 Операция — HeaderRow.NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(400.f) //Slightly wider since expected names are a bit longer if users use BlendProfileModes as suffix [ ValueCustomWidget ]
```

<a id="sym-1069233"></a>

## FBlendProfileInterfaceWrapperCustomization::OnBlendProfileChanged

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 303 · function

```
void FBlendProfileInterfaceWrapperCustomization::OnBlendProfileChanged(UBlendProfile * NewProfile,TWeakPtr<IPropertyHandle> WeakPropertyHandle,UObject * Outer)
```

AST · строки 303–321

```
305 Если (!GIsTransacting)
307   Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
309     Объявляет — FBlendProfileInterfaceWrapper* BlendProfileInterface = nullptr;
311     Объявляет — void* StructAddress = nullptr;
312     Если (PropertyHandle->GetValueData(/*out*/ StructAddress) == FPropertyAccess::Success)
314       Записывает в BlendProfileInterface значение static_cast<FBlendProfileInterfaceWrapper*>(StructAddress)
318     Вызывает BlendProfileInterface->SetSkeletonBlendProfile(NewProfile)
```

<a id="sym-1069234"></a>

## FBlendProfileInterfaceWrapperCustomization::OnBlendProfileProviderChanged

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 323 · function

```
void FBlendProfileInterfaceWrapperCustomization::OnBlendProfileProviderChanged(TObjectPtr<UObject> NewProfile,IBlendProfileProviderInterface * Interface,TWeakPtr<IPropertyHandle> WeakPropertyHandle,UObject * Outer)
```

AST · строки 323–341

```
325 Если (!GIsTransacting)
327   Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin())
329     Объявляет — FBlendProfileInterfaceWrapper* BlendProfileInterface = nullptr;
331     Объявляет — void* StructAddress = nullptr;
332     Если (PropertyHandle->GetValueData(/*out*/ StructAddress) == FPropertyAccess::Success)
334       Записывает в BlendProfileInterface значение static_cast<FBlendProfileInterfaceWrapper*>(StructAddress)
338     Вызывает BlendProfileInterface->SetBlendProfileProvider(NewProfile, Interface, Outer)
```

<a id="sym-1069235"></a>

## FBlendProfileInterfaceWrapperCustomization::GetSkeletonFromOuter

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.cpp, строка 343 · function

```
USkeleton * FBlendProfileInterfaceWrapperCustomization::GetSkeletonFromOuter(const UObject * Outer)
```

AST · строки 343–374

```
345 Объявляет — const UAnimBlueprint* AnimBlueprint = nullptr;
346 Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(Outer))
349   Если (!BlendSpace->IsAsset())
351     Записывает в AnimBlueprint значение BlendSpace->GetTypedOuter<UAnimBlueprint>()
354 Если (const UEdGraphNode* OuterEdGraphNode = Cast<UEdGraphNode>(Outer))
356   Записывает в AnimBlueprint значение Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(OuterEdGraphNode))
358 Иначе
358   Если (const UEdGraph* OuterEdGraph = Cast<UEdGraph>(Outer))
360     Записывает в AnimBlueprint значение Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(OuterEdGraph))
363 Если (AnimBlueprint)
365   Возвращает AnimBlueprint->TargetSkeleton
368 Если (const UAnimationAsset* OuterAnimAsset = Cast<UAnimationAsset>(Outer))
370   Возвращает OuterAnimAsset->GetSkeleton()
373 Возвращает nullptr
```

<a id="sym-1069236"></a>

## FBlendProfileInterfaceWrapperCustomization::MakeInstance

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBlendProfileInterfaceWrapperCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069231)

<a id="sym-1069237"></a>

## FBlendProfileInterfaceWrapperCustomization::CustomizeHeader

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.h, строка 16 · prototype

```
void FBlendProfileInterfaceWrapperCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069232)

<a id="sym-1069238"></a>

## FBlendProfileInterfaceWrapperCustomization::CustomizeChildren

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.h, строка 18 · function

```
void FBlendProfileInterfaceWrapperCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1069239"></a>

## FBlendProfileInterfaceWrapperCustomization::OnBlendProfileChanged

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.h, строка 21 · prototype

```
void FBlendProfileInterfaceWrapperCustomization::OnBlendProfileChanged(UBlendProfile * NewProfile,TWeakPtr<IPropertyHandle> WeakPropertyHandle,UObject * Outer)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069233)

<a id="sym-1069240"></a>

## FBlendProfileInterfaceWrapperCustomization::OnBlendProfileProviderChanged

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.h, строка 23 · prototype

```
void FBlendProfileInterfaceWrapperCustomization::OnBlendProfileProviderChanged(TObjectPtr<UObject> NewProfile,IBlendProfileProviderInterface * Interface,TWeakPtr<IPropertyHandle> WeakPropertyHandle,UObject * Outer)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069234)

<a id="sym-1069241"></a>

## FBlendProfileInterfaceWrapperCustomization::GetSkeletonFromOuter

Source/Editor/Persona/Private/BlendProfileInterfaceWrapperDetailsCustomization.h, строка 25 · prototype

```
class:USkeleton * FBlendProfileInterfaceWrapperCustomization::GetSkeletonFromOuter(const UObject * Outer)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069235)

<a id="sym-1069242"></a>

## FCurveViewerCommands::RegisterCommands

Source/Editor/Persona/Private/CurveViewerCommands.cpp, строка 10 · function

```
void FCurveViewerCommands::RegisterCommands()
```

AST · строки 10–14

```
12 Вызывает UI_COMMAND( AddCurve, "Add Curve", "Add a curve to the Skeleton", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND( FindCurveUses, "Find Curve Uses", "Open the find/replace tab to find all uses of this curve", EUserInterfaceActionType::Button, FInputChord(EKeys::F3))
```

<a id="sym-1069243"></a>

## FCurveViewerCommands::FCurveViewerCommands

Source/Editor/Persona/Private/CurveViewerCommands.h, строка 21 · function

```
FCurveViewerCommands::FCurveViewerCommands()
```

AST · строки 21–29

```
22 Инициализирует — : TCommands<FCurveViewerCommands> ( TEXT("CurveViewer"), // Context name for fast lookup NSLOCTEXT("Contexts", "CurveViewer", "Curve Viewer"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1069244"></a>

## FCurveViewerCommands::RegisterCommands

Source/Editor/Persona/Private/CurveViewerCommands.h, строка 32 · prototype

```
void FCurveViewerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069242)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1069245"></a>

## FAnimGraphNodeSlotDetails::FAnimGraphNodeSlotDetails

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.cpp, строка 23 · function

```
FAnimGraphNodeSlotDetails::FAnimGraphNodeSlotDetails(FOnInvokeTab InOnInvokeTab)
```

AST · строки 23–26

```
24 Инициализирует — : OnInvokeTab(InOnInvokeTab)
25 Пустое тело функции.
```

<a id="sym-1069246"></a>

## FAnimGraphNodeSlotDetails::CustomizeDetails

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.cpp, строка 28 · function

```
void FAnimGraphNodeSlotDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–124

```
30 Записывает в SlotNodeNamePropertyHandle значение DetailBuilder.GetProperty(TEXT("Node.SlotName"))
32 Объявляет — TArray<UObject*> OuterObjects;
33 Вызывает SlotNodeNamePropertyHandle->GetOuterObjects(OuterObjects)
35 Вызывает check(SlotNodeNamePropertyHandle.IsValid())
37 Записывает в Skeleton значение nullptr
40 Перебор — for (auto Object : OuterObjects)
43   Объявляет — const UAnimGraphNode_Base* Node = CastChecked<UAnimGraphNode_Base>(Object);
44   Объявляет — const UAnimBlueprint* AnimBlueprint = Node->GetAnimBlueprint();
45   Если (AnimBlueprint)
48     Если (Skeleton != NULL && Skeleton == AnimBlueprint->TargetSkeleton)
51       Завершает вызов без значения
54     Записывает в Skeleton значение AnimBlueprint->TargetSkeleton
58 Если (Skeleton == nullptr)
60   Объявляет — IDetailCategoryBuilder& SlotNameGroup = DetailBuilder.EditCategory(TEXT("Settings"));
61   Операция — SlotNameGroup.AddCustomRow(LOCTEXT("SlotNameTitleLabel", "Slot Name")) .NameContent() [ SlotNodeNamePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SlotNodeNamePropertyHandle->CreatePropertyValueWidget() ]
71 Иначе
73   Вызывает DetailBuilder.HideProperty(SlotNodeNamePropertyHandle)
76   Объявляет — const TSharedRef<SWidget> SlotNodePropertyNameWidget = SlotNodeNamePropertyHandle->CreatePropertyNameWidget();
79   Вызывает RefreshComboLists()
81   Объявляет — const int32 FoundIndex = SlotNameList.Find(SlotNameComboSelectedName);
82   Объявляет — const TSharedPtr<FString> ComboBoxSelectedItem = SlotNameComboListItems[FoundIndex];
85   Объявляет — IDetailCategoryBuilder& SlotNameGroup = DetailBuilder.EditCategory(TEXT("Settings"));
86   Операция — SlotNameGroup.AddCustomRow(LOCTEXT("SlotNameTitleLabel", "Slot Name")) .NameContent() [ SlotNodePropertyNameWidget ] .ValueContent() .MinDesiredWidth(125.f * 3.f) .MaxDesiredWidth(125.f * 3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SlotNameComboBox, STextComboBox) .OptionsSource(&SlotNameComboListItems) .OnSelectionChanged(this, &FAnimGraphNodeSlotDetails::OnSlotNameChanged) .OnComboBoxOpening(this, &FAnimGraphNodeSlotDetails::OnSlotListOpening) .InitiallySelectedItem(ComboBoxSelectedItem) .ContentPadding(2.f) .ToolTipText(FText::FromString(*ComboBoxSelectedItem)) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("AnimSlotNode_DetailPanelManageButtonLabel", "Anim Slot Manager")) .ToolTipText(LOCTEXT("AnimSlotNode_DetailPanelManageButtonToolTipText", "Open Anim Slot Manager to edit Slots and Groups.")) .OnClicked(this, &FAnimGraphNodeSlotDetails::OnOpenAnimSlotManager) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("MeshPaint.FindInCB")) ] ] ]
```

<a id="sym-1069247"></a>

## FAnimGraphNodeSlotDetails::RefreshComboLists

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.cpp, строка 126 · function

```
void FAnimGraphNodeSlotDetails::RefreshComboLists(bool bOnlyRefreshIfDifferent)
```

AST · строки 126–175

```
128 Вызывает SlotNodeNamePropertyHandle->GetValue(SlotNameComboSelectedName)
131 Вызывает Skeleton->RegisterSlotNode(SlotNameComboSelectedName)
135 Объявляет — TArray< TSharedPtr< FString > > NewSlotNameComboListItems;
136 Объявляет — TArray< FName > NewSlotNameList;
137 Объявляет — bool bIsSlotNameListDifferent = false;
139 Объявляет — const TArray<FAnimSlotGroup>& SlotGroups = Skeleton->GetSlotGroups();
140 Перебор — for (auto SlotGroup : SlotGroups)
142   Объявляет — int32 Index = 0;
143   Перебор — for (auto SlotName : SlotGroup.SlotNames)
145     Вызывает NewSlotNameList.Add(SlotName)
147     Объявляет — FString ComboItemString = FString::Printf(TEXT("%s.%s"), *SlotGroup.GroupName.ToString(), *SlotName.ToString());
148     Вызывает NewSlotNameComboListItems.Add(MakeShareable(new FString(ComboItemString)))
150     Записывает в bIsSlotNameListDifferent значение bIsSlotNameListDifferent || (!SlotNameComboListItems.IsValidIndex(Index) || (SlotNameComboListItems[Index] != NewSlotNameComboListItems[Index]))
151     Операция — Index++
156 Если (bIsSlotNameListDifferent || !bOnlyRefreshIfDifferent || (NewSlotNameComboListItems.Num() == 0))
158   Записывает в SlotNameComboListItems значение NewSlotNameComboListItems
159   Записывает в SlotNameList значение NewSlotNameList
161   Если (SlotNameComboBox.IsValid())
163     Если (Skeleton->ContainsSlotName(SlotNameComboSelectedName))
165       Объявляет — int32 FoundIndex = SlotNameList.Find(SlotNameComboSelectedName);
166       Объявляет — TSharedPtr<FString> ComboItem = SlotNameComboListItems[FoundIndex];
168       Вызывает SlotNameComboBox->SetSelectedItem(ComboItem)
169       Вызывает SlotNameComboBox->SetToolTipText(FText::FromString(*ComboItem))
171     Вызывает SlotNameComboBox->RefreshOptions()
```

<a id="sym-1069248"></a>

## FAnimGraphNodeSlotDetails::OnSlotNameChanged

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.cpp, строка 179 · function

```
void FAnimGraphNodeSlotDetails::OnSlotNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 179–202

```
182 Если (SelectInfo != ESelectInfo::Direct)
184   Объявляет — int32 ItemIndex = SlotNameComboListItems.Find(NewSelection);
185   Если (ItemIndex != INDEX_NONE)
187     Записывает в SlotNameComboSelectedName значение SlotNameList[ItemIndex]
188     Если (SlotNameComboBox.IsValid())
190       Вызывает SlotNameComboBox->SetToolTipText(FText::FromString(*NewSelection))
193     Если (Skeleton->ContainsSlotName(SlotNameComboSelectedName))
198       Вызывает ensure(SlotNodeNamePropertyHandle->SetValue(SlotNameComboSelectedName.ToString()) == FPropertyAccess::Result::Success)
```

<a id="sym-1069249"></a>

## FAnimGraphNodeSlotDetails::OnSlotListOpening

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.cpp, строка 204 · function

```
void FAnimGraphNodeSlotDetails::OnSlotListOpening()
```

Передаёт управление RefreshComboLists с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 204–208

```
207 Вызывает RefreshComboLists(true)
```

<a id="sym-1069250"></a>

## FAnimGraphNodeSlotDetails::OnOpenAnimSlotManager

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.cpp, строка 210 · function

```
FReply FAnimGraphNodeSlotDetails::OnOpenAnimSlotManager()
```

AST · строки 210–214

```
212 Вызывает OnInvokeTab.ExecuteIfBound(FPersonaTabs::SkeletonSlotNamesID)
213 Возвращает FReply::Handled()
```

<a id="sym-1069251"></a>

## FAnimGraphNodeSlotDetails::FAnimGraphNodeSlotDetails

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 20 · prototype

```
FAnimGraphNodeSlotDetails::FAnimGraphNodeSlotDetails(FOnInvokeTab InOnInvokeTab)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069245)

<a id="sym-1069252"></a>

## FAnimGraphNodeSlotDetails::MakeInstance

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 22 · function

```
TSharedRef<IDetailCustomization> FAnimGraphNodeSlotDetails::MakeInstance(FOnInvokeTab InOnInvokeTab)
```

AST · строки 22–25

```
24 Возвращает MakeShareable( new FAnimGraphNodeSlotDetails(InOnInvokeTab) )
```

<a id="sym-1069253"></a>

## FAnimGraphNodeSlotDetails::CustomizeDetails

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 28 · prototype

```
void FAnimGraphNodeSlotDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069246)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1069254"></a>

## FAnimGraphNodeSlotDetails::OnSlotNameChanged

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 43 · prototype

```
void FAnimGraphNodeSlotDetails::OnSlotNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069248)

<a id="sym-1069255"></a>

## FAnimGraphNodeSlotDetails::OnSlotListOpening

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 44 · prototype

```
void FAnimGraphNodeSlotDetails::OnSlotListOpening()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069249)

<a id="sym-1069256"></a>

## FAnimGraphNodeSlotDetails::OnOpenAnimSlotManager

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 47 · prototype

```
FReply FAnimGraphNodeSlotDetails::OnOpenAnimSlotManager()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069250)

Комментарий исходника

```
slot node names buttons
```

<a id="sym-1069257"></a>

## FAnimGraphNodeSlotDetails::RefreshComboLists

Source/Editor/Persona/Private/Customization/AnimGraphNodeSlotDetails.h, строка 49 · prototype

```
void FAnimGraphNodeSlotDetails::RefreshComboLists(bool bOnlyRefreshIfDifferent=false)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069247)

<a id="sym-1069258"></a>

## FBlendParameterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/BlendParameterDetails.cpp, строка 14 · function

```
void FBlendParameterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 14–60

```
16 Объявляет — uint32 NumChildren;
17 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
19 Объявляет — static const FName RangePropertyNames[NumRangeValues] = { GET_MEMBER_NAME_CHECKED(FBlendParameter, Min), GET_MEMBER_NAME_CHECKED(FBlendParameter, Max) };
20 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
22   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
23   Объявляет — const FName ChildName = ChildHandle->GetProperty()->GetFName();
25   Объявляет — bool bHandled = false;
27   Цикл — for (int32 RangeValueIndex = 0; RangeValueIndex < NumRangeValues; ++RangeValueIndex)
29     Записывает в bHandled значение (ChildName == RangePropertyNames[RangeValueIndex])
30     Если ( bHandled )
32       Записывает в RangeProperties[RangeValueIndex] значение ChildHandle
33       Записывает в bValidRangeValue[RangeValueIndex] значение true
35       Операция — ChildBuilder.AddProperty(ChildHandle) .CustomWidget() .NameWidget [ ChildHandle->CreatePropertyNameWidget() ] .ValueWidget [ SAssignNew(RangeBoxes[RangeValueIndex], SNumericEntryBox<float>) .AllowSpin(false) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Value(this, &FBlendParameterDetails::GetRangeValue, RangeValueIndex) .OnValueChanged(this, &FBlendParameterDetails::OnRangeNumValueChanged, RangeValueIndex) .OnValueCommitted(this, &FBlendParameterDetails::OnRangeNumValueCommitted, RangeValueIndex) ]
51       Выходит из ближайшего цикла или switch — break;
55   Если (!bHandled)
57     Объявляет — IDetailPropertyRow& Property = ChildBuilder.AddProperty(ChildHandle);
```

<a id="sym-1069259"></a>

## FBlendParameterDetails::OnRangeNumValueCommitted

Source/Editor/Persona/Private/Customization/BlendParameterDetails.cpp, строка 62 · function

```
void FBlendParameterDetails::OnRangeNumValueCommitted(float FloatValue,ETextCommit::Type CommitType,const int32 RangeValueIndex) const
```

AST · строки 62–69

```
65 Если (bValidRangeValue[RangeValueIndex])
67   Вызывает RangeProperties[RangeValueIndex]->SetValue(FloatValue)
```

<a id="sym-1069260"></a>

## FBlendParameterDetails::OnRangeNumValueChanged

Source/Editor/Persona/Private/Customization/BlendParameterDetails.cpp, строка 71 · function

```
void FBlendParameterDetails::OnRangeNumValueChanged(float FloatValue,const int32 RangeValueIndex)
```

AST · строки 71–88

```
74 Объявляет — float OtherValue;
75 Если (RangeProperties[!RangeValueIndex]->GetValue(OtherValue) == FPropertyAccess::Success)
77   Записывает в bValidRangeValue[RangeValueIndex] значение true
79   Если (RangeValueIndex == 0 && FloatValue >= OtherValue)
81     Записывает в bValidRangeValue[RangeValueIndex] значение false
83   Иначе
83     Если ( RangeValueIndex == 1 && FloatValue <= OtherValue )
85       Записывает в bValidRangeValue[RangeValueIndex] значение false
```

<a id="sym-1069261"></a>

## FBlendParameterDetails::GetRangeValue

Source/Editor/Persona/Private/Customization/BlendParameterDetails.cpp, строка 90 · function

```
TOptional<float> FBlendParameterDetails::GetRangeValue(const int32 RangeValueIndex) const
```

AST · строки 90–100

```
92 Объявляет — TOptional<float> ReturnValue;
93 Объявляет — float RangeValue = 0.0f;
94 Если (RangeProperties[RangeValueIndex]->GetValue(RangeValue) == FPropertyAccess::Success)
96   Записывает в ReturnValue значение RangeValue
99 Возвращает ReturnValue
```

<a id="sym-1069262"></a>

## FBlendParameterDetails::MakeInstance

Source/Editor/Persona/Private/Customization/BlendParameterDetails.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FBlendParameterDetails::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FBlendParameterDetails())
```

<a id="sym-1069263"></a>

## FBlendParameterDetails::CustomizeHeader

Source/Editor/Persona/Private/Customization/BlendParameterDetails.h, строка 20 · function

```
void FBlendParameterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1069264"></a>

## FBlendParameterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/BlendParameterDetails.h, строка 21 · prototype

```
void FBlendParameterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069258)

<a id="sym-1069265"></a>

## FBlendParameterDetails::GetRangeValue

Source/Editor/Persona/Private/Customization/BlendParameterDetails.h, строка 24 · prototype

```
TOptional<float> FBlendParameterDetails::GetRangeValue(const int32 RangeValueIndex) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069261)

<a id="sym-1069266"></a>

## FBlendParameterDetails::OnRangeNumValueChanged

Source/Editor/Persona/Private/Customization/BlendParameterDetails.h, строка 25 · prototype

```
void FBlendParameterDetails::OnRangeNumValueChanged(float FloatValue,const int32 RangeValueIndex)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069260)

<a id="sym-1069267"></a>

## FBlendParameterDetails::OnRangeNumValueCommitted

Source/Editor/Persona/Private/Customization/BlendParameterDetails.h, строка 26 · prototype

```
void FBlendParameterDetails::OnRangeNumValueCommitted(float FloatValue,ETextCommit::Type CommitType,const int32 RangeValueIndex) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069259)

<a id="sym-1069268"></a>

## FBlendSampleDetails::HandleAnalyzeAndDuplicateSample

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 41 · function

```
FReply FBlendSampleDetails::HandleAnalyzeAndDuplicateSample()
```

AST · строки 41–52

```
43 Если (BlendSpace->IsAsset())
47   Вызывает FSlateApplication::Get().DismissAllMenus()
48   Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
49   Вызывает GridWidget->OnSampleDuplicated.ExecuteIfBound(SampleIndex, OrigValue, true)
51 Возвращает FReply::Handled()
```

<a id="sym-1069269"></a>

## FBlendSampleDetails::HandleAnalyzeAndMoveSample

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 54 · function

```
FReply FBlendSampleDetails::HandleAnalyzeAndMoveSample()
```

AST · строки 54–70

```
56 Если (BlendSpace->IsAsset())
58   Объявляет — bool bAnalyzed[3] = { false, false, false };
59   Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
60   Объявляет — FVector NewValue = BlendSpaceAnalysis::CalculateSampleValue( *BlendSpace, *BlendSpace->GetBlendSample(SampleIndex).Animation, BlendSpace->GetBlendSample(SampleIndex).RateScale, OrigValue, bAnalyzed);
63   Записывает в NewValue.Z значение OrigValue.Z
64   Если (NewValue != OrigValue)
66     Вызывает GridWidget->OnSampleMoved.ExecuteIfBound(SampleIndex, NewValue, false)
69 Возвращает FReply::Handled()
```

<a id="sym-1069270"></a>

## FBlendSampleDetails::HandleAnalyzeAndMoveSampleX

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 72 · function

```
FReply FBlendSampleDetails::HandleAnalyzeAndMoveSampleX()
```

AST · строки 72–89

```
74 Если (BlendSpace->IsAsset())
76   Объявляет — bool bAnalyzed[3] = { false, false, false };
77   Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
78   Объявляет — FVector NewValue = BlendSpaceAnalysis::CalculateSampleValue( *BlendSpace, *BlendSpace->GetBlendSample(SampleIndex).Animation, BlendSpace->GetBlendSample(SampleIndex).RateScale, OrigValue, bAnalyzed);
81   Записывает в NewValue.Y значение OrigValue.Y
82   Записывает в NewValue.Z значение OrigValue.Z
83   Если (NewValue != OrigValue)
85     Вызывает GridWidget->OnSampleMoved.ExecuteIfBound(SampleIndex, NewValue, false)
88 Возвращает FReply::Handled()
```

<a id="sym-1069271"></a>

## FBlendSampleDetails::HandleAnalyzeAndMoveSampleY

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 91 · function

```
FReply FBlendSampleDetails::HandleAnalyzeAndMoveSampleY()
```

AST · строки 91–108

```
93 Если (BlendSpace->IsAsset())
95   Объявляет — bool bAnalyzed[3] = { false, false, false };
96   Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
97   Объявляет — FVector NewValue = BlendSpaceAnalysis::CalculateSampleValue( *BlendSpace, *BlendSpace->GetBlendSample(SampleIndex).Animation, BlendSpace->GetBlendSample(SampleIndex).RateScale, OrigValue, bAnalyzed);
100   Записывает в NewValue.X значение OrigValue.X
101   Записывает в NewValue.Z значение OrigValue.Z
102   Если (NewValue != OrigValue)
104     Вызывает GridWidget->OnSampleMoved.ExecuteIfBound(SampleIndex, NewValue, false)
107 Возвращает FReply::Handled()
```

<a id="sym-1069272"></a>

## FBlendSampleDetails::FBlendSampleDetails

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 110 · function

```
FBlendSampleDetails::FBlendSampleDetails(const UBlendSpace * InBlendSpace,class SBlendSpaceGridWidget * InGridWidget,int32 InSampleIndex)
```

AST · строки 110–125

```
111 Инициализирует — : BlendSpace(InBlendSpace) , GridWidget(InGridWidget) , SampleIndex(InSampleIndex)
116 Объявляет — const UEnum* AdditiveTypeEnum = StaticEnum<EAdditiveAnimationType>();
118 Цикл — for (int32 TypeValue = 0; TypeValue < (int32)EAdditiveAnimationType::AAT_MAX; ++TypeValue)
120   Объявляет — EAdditiveAnimationType Type = (EAdditiveAnimationType)TypeValue;
122   Объявляет — const bool bAdditiveFlag = (Type == EAdditiveAnimationType::AAT_None) ? !BlendSpace->IsValidAdditive() : BlendSpace->IsValidAdditive() && BlendSpace->IsValidAdditiveType(Type);
123   Вызывает bValidAdditiveTypes.Add(AdditiveTypeEnum->GetNameByValue(TypeValue).ToString(), bAdditiveFlag)
```

<a id="sym-1069273"></a>

## FBlendSampleDetails::CustomizeDetails

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 127 · function

```
void FBlendSampleDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 127–412

```
129 Объявляет — static const FName CategoryName = FName("BlendSample");
130 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryName);
133 Объявляет — TArray<TSharedRef<IPropertyHandle> > DefaultProperties;
134 Вызывает CategoryBuilder.GetDefaultProperties(DefaultProperties)
137 Перебор — for (TSharedRef<IPropertyHandle> Property : DefaultProperties)
139   Вызывает Property->MarkHiddenByCustomization()
142 Объявляет — TArray < TSharedPtr<FStructOnScope>> Structs;
143 Вызывает DetailBuilder.GetStructsBeingCustomized(Structs)
145 Объявляет — TArray<UPackage*> Packages;
146 Перебор — for ( TSharedPtr<FStructOnScope>& Struct : Structs)
148   Вызывает Packages.Add(Struct->GetPackage())
151 Объявляет — TArray<UObject*> Objects;
152 Вызывает UPackageTools::GetObjectsInPackages(&Packages, Objects)
154 Объявляет — const UBlendSpace* BlendSpaceBase = nullptr;
156 Перебор — for ( UObject* Object : Objects )
158   Записывает в BlendSpaceBase значение Cast<UBlendSpace>(Object)
159   Если (BlendSpaceBase)
161     Выходит из ближайшего цикла или switch — break;
165 Объявляет — const UBlendSpace* BlendspaceToUse = BlendSpaceBase != nullptr ? BlendSpaceBase : BlendSpace;
166 Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = nullptr;
167 Если (UBlendSpaceGraph* BlendSpaceGraph = Cast<UBlendSpaceGraph>(BlendspaceToUse->GetOuter()))
169   Вызывает check(BlendspaceToUse == BlendSpaceGraph->BlendSpace)
170   Записывает в BlendSpaceNode значение CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter())
174 Вызывает FBlendSampleDetails::GenerateBlendSampleWidget( [&CategoryBuilder, &DetailBuilder]() -> IDetailPropertyRow& { TSharedPtr<IPropertyHandle> SampleProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, SampleValue), FBlendSample::StaticStruct()); return CategoryBuilder.AddProperty(SampleProperty); }, GridWidget->OnSampleMoved, (BlendSpaceBase != nullptr) ? BlendSpaceBase : BlendSpace, GridWidget->GetSelectedSampleIndex(), false)
184 Если (BlendspaceToUse->IsAsset())
186   Объявляет — TSharedPtr<IPropertyHandle> AnimationProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, Animation), FBlendSample::StaticStruct());
189   Объявляет — IDetailPropertyRow& AnimationRow = CategoryBuilder.AddProperty(AnimationProperty);
190   Вызывает FBlendSampleDetails::GenerateAnimationWidget(AnimationRow, BlendspaceToUse, AnimationProperty)
192   Объявляет — TSharedPtr<IPropertyHandle> RateScaleProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, RateScale), FBlendSample::StaticStruct());
194   Вызывает CategoryBuilder.AddProperty(RateScaleProperty)
196   Объявляет — TSharedPtr<IPropertyHandle> UseSingleFrameBlendingProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, FrameIndexToSample), FBlendSample::StaticStruct());
199   Объявляет — IDetailPropertyRow& UseSingleFrameBlendingPropertyRow = CategoryBuilder.AddProperty(UseSingleFrameBlendingProperty);
200   Вызывает FBlendSampleDetails::GenerateSingleFrameBlendingWidget(UseSingleFrameBlendingPropertyRow, UseSingleFrameBlendingProperty, AnimationProperty)
202   Объявляет — TSharedPtr<IPropertyHandle> IncludeInAnalyseAllProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, bIncludeInAnalyseAll), FBlendSample::StaticStruct());
204   Вызывает CategoryBuilder.AddProperty(IncludeInAnalyseAllProperty)
206   Объявляет — TSharedPtr<IPropertyHandle> MirrorProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, bMirror), FBlendSample::StaticStruct());
208   Объявляет — IDetailPropertyRow& MirrorPropertyRow = CategoryBuilder.AddProperty(MirrorProperty);
210   Объявляет — TAttribute<bool> IsMirrorDataTableValid = TAttribute<bool>::CreateLambda([this]() { return BlendSpace->MirrorDataTable != nullptr; });
211   Вызывает MirrorPropertyRow.EditCondition(IsMirrorDataTableValid, nullptr)
213   Объявляет — bool bShowAnalysis = false;
214   Объявляет — bool bAnalyzed[3] = { false, false, false };
216   Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
217   Объявляет — FVector NewValue = BlendSpaceAnalysis::CalculateSampleValue( *BlendSpace, *BlendSpace->GetBlendSample(SampleIndex).Animation, BlendSpace->GetBlendSample(SampleIndex).RateScale, OrigValue, bAnalyzed);
220   Объявляет — FText AnalysisTexts[2];
221   Объявляет — FText ValueTexts[2];
222   Объявляет — FText ToolTipTexts[2];
224   Цикл — for (int32 Index = 0 ; Index != 2 ; ++Index)
226     Если (bAnalyzed[Index])
228       Записывает в AnalysisTexts[Index] значение FText::Format(FTextFormat( LOCTEXT("AnalysisSampleValue", "Set {0}")), FText::FromString(BlendSpace->GetBlendParameter(Index).DisplayName))
231       Записывает в ToolTipTexts[Index] значение FText::Format(FTextFormat( LOCTEXT("AnalysisSampleToolTip", "Set {0} to the analysed value {1}")), FText::FromString(BlendSpace->GetBlendParameter(Index).DisplayName), NewValue[Index])
235       Записывает в ValueTexts[Index] значение FText::Format(FTextFormat( LOCTEXT("AnalysisValue", "{0}")), NewValue[Index])
237       Записывает в bShowAnalysis значение true
239     Иначе
241       Записывает в AnalysisTexts[Index] значение LOCTEXT("Unanalyzed", "Not analyzed")
242       Записывает в ToolTipTexts[Index] значение FText::Format(FTextFormat( LOCTEXT("AnalysisSampleToolTipUnanalyzed", "Analysis has not been set for {0}")), FText::FromString(BlendSpace->GetBlendParameter(Index).DisplayName))
248   Объявляет — TAttribute<bool> WouldMoveConditionX = TAttribute<bool>::Create( [this, bAnalyzed, NewValue]() { FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue; return bAnalyzed[0] && OrigValue.X != NewValue.X; });
254   Объявляет — TAttribute<bool> WouldMoveConditionY = TAttribute<bool>::Create( [this, bAnalyzed, NewValue]() { FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue; return bAnalyzed[1] && OrigValue.Y != NewValue.Y; });
260   Объявляет — TAttribute<bool> WouldMoveCondition = TAttribute<bool>::Create( [this, NewValue]() { FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue; return OrigValue != NewValue; });
267   Объявляет — const bool b1DBlendSpace = BlendSpace->IsA<UBlendSpace1D>();
269   Если (bShowAnalysis)
272     Операция — CategoryBuilder .AddGroup(FName("MoveGroup"), FText::GetEmpty()) .HeaderRow() .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .IsEnabled(WouldMoveCondition) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("MoveText", "Move this sample to the analyzed position")) .OnClicked(this, &FBlendSampleDetails::HandleAnalyzeAndMoveSample) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ArrowRight")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("MoveLabel", "Move")) ] ] ] ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SUniformGridPanel) +SUniformGridPanel::Slot(0,0) .HAlign(HAlign_Fill) [ // Analyze X button SNew(SButton) .IsEnabled(WouldMoveConditionX) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(ToolTipTexts[0]) .OnClicked(this, &FBlendSampleDetails::HandleAnalyzeAndMoveSampleX) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(AnalysisTexts[0]) ] ] +SUniformGridPanel::Slot(1,0) .HAlign(HAlign_Fill) [ // Analyze Y button SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(ToolTipTexts[1]) .Visibility(b1DBlendSpace ? EVisibility::Hidden : EVisibility::Visible) .IsEnabled(WouldMoveConditionY) // Needs to be after visibility .OnClicked(this, &FBlendSampleDetails::HandleAnalyzeAndMoveSampleY) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(AnalysisTexts[1]) ] ] ]
343     Операция — CategoryBuilder .AddGroup(FName("DuplicateGroup"), FText::GetEmpty()) .HeaderRow() .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .IsEnabled(WouldMoveCondition) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DuplicateText", "Duplicate this sample and place it at the analyzed position")) .OnClicked(this, &FBlendSampleDetails::HandleAnalyzeAndDuplicateSample) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Duplicate")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("DuplicateLabel", "Duplicate")) ] ] ] ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SUniformGridPanel) +SUniformGridPanel::Slot(0,0) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(ValueTexts[0]) ] +SUniformGridPanel::Slot(1,0) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(ValueTexts[1]) ] ]
398 Иначе
401   Объявляет — TSharedPtr<IPropertyHandle> MirrorProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FBlendSample, bMirror), FBlendSample::StaticStruct());
402   Объявляет — IDetailPropertyRow& MirrorPropertyRow = CategoryBuilder.AddProperty(MirrorProperty);
404   Объявляет — TAttribute<bool> IsMirrorDataTableValid = TAttribute<bool>::CreateLambda([this]() { return BlendSpace->MirrorDataTable != nullptr; });
405   Вызывает MirrorPropertyRow.EditCondition(IsMirrorDataTableValid, nullptr)
408   Вызывает check(BlendSpaceNode)
409   Объявляет — FDetailWidgetRow& GraphRow = CategoryBuilder.AddCustomRow(FText::FromString(TEXT("Graph")));
410   Вызывает FBlendSampleDetails::GenerateSampleGraphWidget(GraphRow, BlendSpaceNode, SampleIndex)
```

<a id="sym-1069274"></a>

## FBlendSampleDetails::CustomizeDetails::__anonace1d8b20102

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 176 · function

```
IDetailPropertyRow & FBlendSampleDetails::CustomizeDetails::__anonace1d8b20102()
```

Лямбда AST · строки 176–180

```
175 Захват лямбды — [&CategoryBuilder, &DetailBuilder]
177 Объявляет — TSharedPtr<IPropertyHandle> SampleProperty = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(FBlendSample, SampleValue), FBlendSample::StaticStruct());
179 Возвращает CategoryBuilder.AddProperty(SampleProperty)
```

<a id="sym-1069275"></a>

## FBlendSampleDetails::CustomizeDetails::__anonace1d8b20202

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 210 · function

```
FBlendSampleDetails::CustomizeDetails::__anonace1d8b20202()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Возвращает BlendSpace->MirrorDataTable != nullptr
```

<a id="sym-1069276"></a>

## FBlendSampleDetails::CustomizeDetails::__anonace1d8b20302

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 250 · function

```
FBlendSampleDetails::CustomizeDetails::__anonace1d8b20302()
```

Лямбда AST · строки 250–253

```
249 Захват лямбды — [this, bAnalyzed, NewValue]
251 Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
252 Возвращает bAnalyzed[0] && OrigValue.X != NewValue.X
```

<a id="sym-1069277"></a>

## FBlendSampleDetails::CustomizeDetails::__anonace1d8b20402

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 256 · function

```
FBlendSampleDetails::CustomizeDetails::__anonace1d8b20402()
```

Лямбда AST · строки 256–259

```
255 Захват лямбды — [this, bAnalyzed, NewValue]
257 Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
258 Возвращает bAnalyzed[1] && OrigValue.Y != NewValue.Y
```

<a id="sym-1069278"></a>

## FBlendSampleDetails::CustomizeDetails::__anonace1d8b20502

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 262 · function

```
FBlendSampleDetails::CustomizeDetails::__anonace1d8b20502()
```

Лямбда AST · строки 262–265

```
261 Захват лямбды — [this, NewValue]
263 Объявляет — FVector OrigValue = BlendSpace->GetBlendSample(SampleIndex).SampleValue;
264 Возвращает OrigValue != NewValue
```

<a id="sym-1069279"></a>

## FBlendSampleDetails::CustomizeDetails::__anonace1d8b20602

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 404 · function

```
FBlendSampleDetails::CustomizeDetails::__anonace1d8b20602()
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — [this]
404 Возвращает BlendSpace->MirrorDataTable != nullptr
```

<a id="sym-1069280"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 414 · function

```
void FBlendSampleDetails::GenerateBlendSampleWidget(TFunction<IDetailPropertyRow & (void)> InFunctor,FOnSampleMoved OnSampleMoved,const UBlendSpace * BlendSpace,const int32 SampleIndex,bool bShowLabel)
```

AST · строки 414–487

```
416 Объявляет — const int32 NumParameters = BlendSpace->IsA<UBlendSpace1D>() ? 1 : 2;
417 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < NumParameters; ++ParameterIndex)
419   Объявляет — auto ValueChangedLambda = [BlendSpace, SampleIndex, ParameterIndex, OnSampleMoved](const float NewValue, bool bIsInteractive) { const FBlendParameter& BlendParameter = BlendSpace->GetBlendParameter(ParameterIndex); const FBlendSample& Sample = BlendSpace->GetBlendSample(SampleIndex); FVector SampleValue = Sample.SampleValue; SampleValue[ParameterIndex] = NewValue; OnSampleMoved.ExecuteIfBound(SampleIndex, SampleValue, bIsInteractive); };
428   Объявляет — IDetailPropertyRow& ParameterRow = InFunctor();
430   Операция — ParameterRow.CustomWidget() .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([BlendSpace, ParameterIndex]() { return FText::FromString(BlendSpace->GetBlendParameter(ParameterIndex).DisplayName); }) ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Value_Lambda( [BlendSpace, SampleIndex, ParameterIndex]() -> float { if (BlendSpace) { return BlendSpace->IsValidBlendSampleIndex(SampleIndex) ? static_cast<float>(BlendSpace->GetBlendSample(SampleIndex).SampleValue[ParameterIndex]) : 0.0f; } return 0.0f; }) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnBeginSliderMovement_Lambda([]() { GEditor->BeginTransaction(LOCTEXT("MoveSample", "Moving Blend Grid Sample")); }) .OnEndSliderMovement_Lambda([](const float NewValue) { GEditor->EndTransaction(); }) .OnValueCommitted_Lambda([ValueChangedLambda](const float NewValue, ETextCommit::Type CommitType) { ValueChangedLambda(NewValue, false); }) .OnValueChanged_Lambda([ValueChangedLambda](const float NewValue) { ValueChangedLambda(NewValue, true); }) .LabelVAlign(VAlign_Center) .AllowSpin(true) .MinValue_Lambda([BlendSpace, ParameterIndex]() -> float { return BlendSpace->GetBlendParameter(ParameterIndex).Min; }) .MaxValue_Lambda([BlendSpace, ParameterIndex]() -> float { return BlendSpace->GetBlendParameter(ParameterIndex).Max; }) .MinSliderValue_Lambda([BlendSpace, ParameterIndex]() -> float { return BlendSpace->GetBlendParameter(ParameterIndex).Min; }) .MaxSliderValue_Lambda([BlendSpace, ParameterIndex]() -> float { return BlendSpace->GetBlendParameter(ParameterIndex).Max; }) .MinDesiredValueWidth(60.0f) .Label() [ SNew(STextBlock) .Visibility(bShowLabel ? EVisibility::Visible : EVisibility::Collapsed) .Text_Lambda([BlendSpace, ParameterIndex]() { return FText::FromString(BlendSpace->GetBlendParameter(ParameterIndex).DisplayName); }) ] ]
```

<a id="sym-1069281"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20702

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 420 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20702(const float NewValue, bool bIsInteractive)
```

Лямбда AST · строки 420–426

```
419 Захват лямбды — [BlendSpace, SampleIndex, ParameterIndex, OnSampleMoved]
421 Объявляет — const FBlendParameter& BlendParameter = BlendSpace->GetBlendParameter(ParameterIndex);
422 Объявляет — const FBlendSample& Sample = BlendSpace->GetBlendSample(SampleIndex);
423 Объявляет — FVector SampleValue = Sample.SampleValue;
424 Записывает в SampleValue[ParameterIndex] значение NewValue
425 Вызывает OnSampleMoved.ExecuteIfBound(SampleIndex, SampleValue, bIsInteractive)
```

<a id="sym-1069282"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20802

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 436 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20802()
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [BlendSpace, ParameterIndex]
438 Возвращает FText::FromString(BlendSpace->GetBlendParameter(ParameterIndex).DisplayName)
```

<a id="sym-1069283"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20902

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 447 · function

```
float FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20902()
```

Лямбда AST · строки 447–454

```
446 Захват лямбды — [BlendSpace, SampleIndex, ParameterIndex]
448 Если (BlendSpace)
450   Возвращает BlendSpace->IsValidBlendSampleIndex(SampleIndex) ? static_cast<float>(BlendSpace->GetBlendSample(SampleIndex).SampleValue[ParameterIndex]) : 0.0f
453 Возвращает 0.0f
```

<a id="sym-1069284"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20a02

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 457 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20a02()
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Вызывает GEditor->BeginTransaction(LOCTEXT("MoveSample", "Moving Blend Grid Sample"))
```

<a id="sym-1069285"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20b02

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 461 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20b02(const float NewValue)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — []
462 Вызывает GEditor->EndTransaction()
```

<a id="sym-1069286"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20c02

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 465 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20c02(const float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — [ValueChangedLambda]
466 Вызывает ValueChangedLambda(NewValue, false)
```

<a id="sym-1069287"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20d02

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 469 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20d02(const float NewValue)
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — [ValueChangedLambda]
470 Вызывает ValueChangedLambda(NewValue, true)
```

<a id="sym-1069288"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20e02

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 474 · function

```
float FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20e02()
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — [BlendSpace, ParameterIndex]
474 Возвращает BlendSpace->GetBlendParameter(ParameterIndex).Min
```

<a id="sym-1069289"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20f02

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 475 · function

```
float FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b20f02()
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [BlendSpace, ParameterIndex]
475 Возвращает BlendSpace->GetBlendParameter(ParameterIndex).Max
```

<a id="sym-1069290"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b21002

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 476 · function

```
float FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b21002()
```

Лямбда AST · строки 476–476

```
476 Захват лямбды — [BlendSpace, ParameterIndex]
476 Возвращает BlendSpace->GetBlendParameter(ParameterIndex).Min
```

<a id="sym-1069291"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b21102

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 477 · function

```
float FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b21102()
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [BlendSpace, ParameterIndex]
477 Возвращает BlendSpace->GetBlendParameter(ParameterIndex).Max
```

<a id="sym-1069292"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b21202

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 483 · function

```
FBlendSampleDetails::GenerateBlendSampleWidget::__anonace1d8b21202()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [BlendSpace, ParameterIndex]
483 Возвращает FText::FromString(BlendSpace->GetBlendParameter(ParameterIndex).DisplayName)
```

<a id="sym-1069293"></a>

## FBlendSampleDetails::GenerateAnimationWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 489 · function

```
void FBlendSampleDetails::GenerateAnimationWidget(IDetailPropertyRow & PropertyRow,const UBlendSpace * BlendSpace,TSharedPtr<IPropertyHandle> AnimationProperty)
```

AST · строки 489–504

```
491 Операция — PropertyRow.CustomWidget() .NameContent() [ AnimationProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UAnimSequence::StaticClass()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateStatic(&FBlendSampleDetails::ShouldFilterAssetStatic, BlendSpace)) .PropertyHandle(AnimationProperty) ]
```

<a id="sym-1069294"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 506 · function

```
void FBlendSampleDetails::GenerateSingleFrameBlendingWidget(IDetailPropertyRow & PropertyRow,TSharedPtr<IPropertyHandle> SingleFrameIndexProperty,TSharedPtr<IPropertyHandle> AnimationProperty)
```

AST · строки 506–573

```
508 Объявляет — auto ValueChangedLambda = [SingleFrameIndexProperty](uint32 NewValue, bool bIsInteractive) { if (SingleFrameIndexProperty.IsValid()) { SingleFrameIndexProperty->SetValue(NewValue, bIsInteractive ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags); } };
516 Объявляет — auto MaxValueLambda = [AnimationProperty]() -> TOptional<uint32> { if (AnimationProperty.IsValid()) { FAssetData AssetData; AnimationProperty->GetValue(AssetData); if (UAnimSequence* BlendSampleAnimation = Cast<UAnimSequence>(AssetData.GetAsset())) { return BlendSampleAnimation->GetNumberOfSampledKeys() - 1; } } return TOptional<uint32>(); };
532 Объявляет — TSharedPtr<SWidget> DefaultNameWidget;
533 Объявляет — TSharedPtr<SWidget> DefaultValueWidget;
534 Вызывает PropertyRow.GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget)
536 Операция — PropertyRow.CustomWidget() .NameContent() [ DefaultNameWidget.ToSharedRef() ] .ValueContent() [ SNew(SNumericEntryBox<uint32>) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Value_Lambda([SingleFrameIndexProperty]() -> TOptional<uint32> { if (SingleFrameIndexProperty.IsValid()) { uint32 Value = 0; if (SingleFrameIndexProperty->GetValue(Value) == FPropertyAccess::Success) { return Value; } } return TOptional<uint32>(); }) .OnValueCommitted_Lambda([ValueChangedLambda](uint32 NewValue, ETextCommit::Type CommitType) { ValueChangedLambda(NewValue, false); }) .OnValueChanged_Lambda([ValueChangedLambda](uint32 NewValue) { ValueChangedLambda(NewValue, true); }) .LabelVAlign(VAlign_Center) .AllowSpin(true) .MinValue(0) .MaxValue_Lambda(MaxValueLambda) .MinSliderValue(0) .MaxSliderValue_Lambda(MaxValueLambda) ]
```

<a id="sym-1069295"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21302

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 509 · function

```
FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21302(uint32 NewValue, bool bIsInteractive)
```

Лямбда AST · строки 509–514

```
508 Захват лямбды — [SingleFrameIndexProperty]
510 Если (SingleFrameIndexProperty.IsValid())
512   Вызывает SingleFrameIndexProperty->SetValue(NewValue, bIsInteractive ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1069296"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21402

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 517 · function

```
TOptional<uint32> FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21402()
```

Лямбда AST · строки 517–530

```
516 Захват лямбды — [AnimationProperty]
518 Если (AnimationProperty.IsValid())
520   Объявляет — FAssetData AssetData;
521   Вызывает AnimationProperty->GetValue(AssetData)
523   Если (UAnimSequence* BlendSampleAnimation = Cast<UAnimSequence>(AssetData.GetAsset()))
525     Возвращает BlendSampleAnimation->GetNumberOfSampledKeys() - 1
529 Возвращает TOptional<uint32>()
```

<a id="sym-1069297"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21502

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 546 · function

```
TOptional<uint32> FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21502()
```

Лямбда AST · строки 546–557

```
545 Захват лямбды — [SingleFrameIndexProperty]
547 Если (SingleFrameIndexProperty.IsValid())
549   Объявляет — uint32 Value = 0;
550   Если (SingleFrameIndexProperty->GetValue(Value) == FPropertyAccess::Success)
552     Возвращает Value
556 Возвращает TOptional<uint32>()
```

<a id="sym-1069298"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21602

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 559 · function

```
FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21602(uint32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [ValueChangedLambda]
560 Вызывает ValueChangedLambda(NewValue, false)
```

<a id="sym-1069299"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21702

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 563 · function

```
FBlendSampleDetails::GenerateSingleFrameBlendingWidget::__anonace1d8b21702(uint32 NewValue)
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — [ValueChangedLambda]
564 Вызывает ValueChangedLambda(NewValue, true)
```

<a id="sym-1069300"></a>

## FBlendSampleDetails::GenerateSampleGraphWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 575 · function

```
void FBlendSampleDetails::GenerateSampleGraphWidget(FDetailWidgetRow & InRow,UAnimGraphNode_BlendSpaceGraphBase * InBlendSpaceNode,int32 InSampleIndex)
```

AST · строки 575–623

```
577 Операция — InRow .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("GraphLabel", "Graph")) ] .ValueContent() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(SButton) .ToolTipText(LOCTEXT("BlendSampleGraphButtonToolTip", "Edit the graph associated with this sample point")) .OnClicked_Lambda([InSampleIndex, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(InBlendSpaceNode)]() { FSlateApplication::Get().DismissAllMenus(); if(UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get()) { UAnimBlueprint* AnimBlueprint = BlendSpaceNode->GetAnimBlueprint(); TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(AnimBlueprint); if (FoundAssetEditor.IsValid() && FoundAssetEditor->IsBlueprintEditor()) { TSharedPtr<IBlueprintEditor> BlueprintEditor = StaticCastSharedPtr<IBlueprintEditor>(FoundAssetEditor); if(BlendSpaceNode->GetGraphs().IsValidIndex(InSampleIndex)) { BlueprintEditor->JumpToHyperlink(BlendSpaceNode->GetGraphs()[InSampleIndex], false); } } } return FReply::Handled(); }) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("BlendSampleGraphButtonLabel", "Edit Graph")) ] ] ] ]
```

<a id="sym-1069301"></a>

## FBlendSampleDetails::GenerateSampleGraphWidget::__anonace1d8b21802

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 592 · function

```
FBlendSampleDetails::GenerateSampleGraphWidget::__anonace1d8b21802()
```

Лямбда AST · строки 592–610

```
591 Захват лямбды — [InSampleIndex, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(InBlendSpaceNode)]
593 Вызывает FSlateApplication::Get().DismissAllMenus()
595 Если (UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get())
597   Объявляет — UAnimBlueprint* AnimBlueprint = BlendSpaceNode->GetAnimBlueprint();
598   Объявляет — TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(AnimBlueprint);
599   Если (FoundAssetEditor.IsValid() && FoundAssetEditor->IsBlueprintEditor())
601     Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = StaticCastSharedPtr<IBlueprintEditor>(FoundAssetEditor);
602     Если (BlendSpaceNode->GetGraphs().IsValidIndex(InSampleIndex))
604       Вызывает BlueprintEditor->JumpToHyperlink(BlendSpaceNode->GetGraphs()[InSampleIndex], false)
609 Возвращает FReply::Handled()
```

<a id="sym-1069302"></a>

## FBlendSampleDetails::ShouldFilterAssetStatic

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 625 · function

```
bool FBlendSampleDetails::ShouldFilterAssetStatic(const FAssetData & AssetData,const UBlendSpace * BlendSpaceBase)
```

AST · строки 625–670

```
628 Объявляет — TMap<FString, bool> bValidAdditiveTypes;
630 Объявляет — const UEnum* AdditiveTypeEnum = StaticEnum<EAdditiveAnimationType>();
632 Цикл — for (int32 TypeValue = 0; TypeValue < (int32)EAdditiveAnimationType::AAT_MAX; ++TypeValue)
634   Объявляет — EAdditiveAnimationType Type = (EAdditiveAnimationType)TypeValue;
636   Объявляет — const bool bAdditiveFlag = (Type == EAdditiveAnimationType::AAT_None) ? !BlendSpaceBase->IsValidAdditive() : BlendSpaceBase->IsValidAdditive() && BlendSpaceBase->IsValidAdditiveType(Type);
637   Вызывает bValidAdditiveTypes.Add(AdditiveTypeEnum->GetNameByValue(TypeValue).ToString(), bAdditiveFlag)
640 Объявляет — bool bShouldFilter = true;
643 Объявляет — const FName SkeletonTagName = "Skeleton";
644 Объявляет — FString SkeletonName;
645 Если (AssetData.GetTagValue(SkeletonTagName, SkeletonName))
648   Если (BlendSpaceBase->GetSkeleton()->IsCompatibleForEditor(AssetData))
651     Объявляет — const FName AdditiveTypeTagName = GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType);
652     Объявляет — FString AnimationTypeName;
653     Если (AssetData.GetTagValue(AdditiveTypeTagName, AnimationTypeName))
655       Записывает в bShouldFilter значение !bValidAdditiveTypes.FindChecked(AnimationTypeName)
657     Иначе
660       Объявляет — const UAnimSequence* AnimSequence = Cast<UAnimSequence>(AssetData.GetAsset());
661       Если (AnimSequence)
663         Записывает в bShouldFilter значение !(AnimSequence && BlendSpaceBase->ValidateAnimationSequence(AnimSequence))
669 Возвращает bShouldFilter
```

<a id="sym-1069303"></a>

## FBlendSampleDetails::ShouldFilterAsset

Source/Editor/Persona/Private/Customization/BlendSampleDetails.cpp, строка 672 · function

```
bool FBlendSampleDetails::ShouldFilterAsset(const FAssetData & AssetData) const
```

AST · строки 672–704

```
674 Объявляет — bool bShouldFilter = true;
677 Объявляет — const FName SkeletonTagName = "Skeleton";
678 Объявляет — FString SkeletonName;
679 Если (AssetData.GetTagValue(SkeletonTagName, SkeletonName))
682   Если (SkeletonName == BlendSpace->GetSkeleton()->GetPathName())
685     Объявляет — const FName AdditiveTypeTagName = GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType);
686     Объявляет — FString AnimationTypeName;
687     Если (AssetData.GetTagValue(AdditiveTypeTagName, AnimationTypeName))
689       Записывает в bShouldFilter значение !bValidAdditiveTypes.FindChecked(AnimationTypeName)
691     Иначе
694       Объявляет — const UAnimSequence* AnimSequence = Cast<UAnimSequence>(AssetData.GetAsset());
695       Если (AnimSequence)
697         Записывает в bShouldFilter значение !(AnimSequence && BlendSpace->ValidateAnimationSequence(AnimSequence))
703 Возвращает bShouldFilter
```

<a id="sym-1069304"></a>

## FBlendSampleDetails::FBlendSampleDetails

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 20 · prototype

```
FBlendSampleDetails::FBlendSampleDetails(const class UBlendSpace * InBlendSpace,class SBlendSpaceGridWidget * InGridWidget,int32 InSampleIndex)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069272)

<a id="sym-1069305"></a>

## FBlendSampleDetails::MakeInstance

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 22 · function

```
TSharedRef<IDetailCustomization> FBlendSampleDetails::MakeInstance(const class UBlendSpace * InBlendSpace,class SBlendSpaceGridWidget * InGridWidget,int32 InSampleIndex)
```

AST · строки 22–25

```
24 Возвращает MakeShareable( new FBlendSampleDetails(InBlendSpace, InGridWidget, InSampleIndex) )
```

<a id="sym-1069306"></a>

## FBlendSampleDetails::CustomizeDetails

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 28 · prototype

```
void FBlendSampleDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069273)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-1069307"></a>

## FBlendSampleDetails::GenerateBlendSampleWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 31 · prototype

```
void FBlendSampleDetails::GenerateBlendSampleWidget(TFunction<IDetailPropertyRow & (void)> InFunctor,FOnSampleMoved OnSampleMoved,const class UBlendSpace * BlendSpace,const int32 SampleIndex,bool bShowLabel)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069280)

<a id="sym-1069308"></a>

## FBlendSampleDetails::GenerateAnimationWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 33 · prototype

```
void FBlendSampleDetails::GenerateAnimationWidget(IDetailPropertyRow & PropertyRow,const UBlendSpace * BlendSpace,TSharedPtr<IPropertyHandle> AnimationProperty)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069293)

<a id="sym-1069309"></a>

## FBlendSampleDetails::GenerateSingleFrameBlendingWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 35 · prototype

```
void FBlendSampleDetails::GenerateSingleFrameBlendingWidget(IDetailPropertyRow & PropertyRow,TSharedPtr<IPropertyHandle> SingleFrameIndexProperty,TSharedPtr<IPropertyHandle> AnimationProperty)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069294)

<a id="sym-1069310"></a>

## FBlendSampleDetails::GenerateSampleGraphWidget

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 37 · prototype

```
void FBlendSampleDetails::GenerateSampleGraphWidget(FDetailWidgetRow & Row,UAnimGraphNode_BlendSpaceGraphBase * BlendSpaceNode,int32 SampleIndex)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069300)

<a id="sym-1069311"></a>

## FBlendSampleDetails::ShouldFilterAssetStatic

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 39 · prototype

```
bool FBlendSampleDetails::ShouldFilterAssetStatic(const FAssetData & AssetData,const UBlendSpace * BlendSpaceBase)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069302)

<a id="sym-1069312"></a>

## FBlendSampleDetails::ShouldFilterAsset

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 43 · prototype

```
bool FBlendSampleDetails::ShouldFilterAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069303)

Комментарий исходника

```
Checks whether or not the specified asset should not be shown in the mini content browser when changing the animation
```

<a id="sym-1069313"></a>

## FBlendSampleDetails::HandleAnalyzeAndDuplicateSample

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 45 · prototype

```
FReply FBlendSampleDetails::HandleAnalyzeAndDuplicateSample()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069268)

<a id="sym-1069314"></a>

## FBlendSampleDetails::HandleAnalyzeAndMoveSample

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 46 · prototype

```
FReply FBlendSampleDetails::HandleAnalyzeAndMoveSample()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069269)

<a id="sym-1069315"></a>

## FBlendSampleDetails::HandleAnalyzeAndMoveSampleX

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 47 · prototype

```
FReply FBlendSampleDetails::HandleAnalyzeAndMoveSampleX()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069270)

<a id="sym-1069316"></a>

## FBlendSampleDetails::HandleAnalyzeAndMoveSampleY

Source/Editor/Persona/Private/Customization/BlendSampleDetails.h, строка 48 · prototype

```
FReply FBlendSampleDetails::HandleAnalyzeAndMoveSampleY()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069271)

<a id="sym-1069317"></a>

## FBlendSpaceDetails::FBlendSpaceDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 31 · function

```
FBlendSpaceDetails::FBlendSpaceDetails()
```

AST · строки 31–38

```
33 Записывает в Builder значение nullptr
34 Записывает в BlendSpace значение nullptr
35 Записывает в BlendSpaceNode значение nullptr
37 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1069318"></a>

## FBlendSpaceDetails::~FBlendSpaceDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 40 · function

```
FBlendSpaceDetails::~FBlendSpaceDetails()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1069319"></a>

## FBlendSpaceDetails::HandleClearSamples

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 46 · function

```
FReply FBlendSpaceDetails::HandleClearSamples()
```

AST · строки 46–56

```
48 Вызывает FSlateApplication::Get().DismissAllMenus()
49 Вызывает BlendSpace->Modify()
50 Вызывает BlendSpace->SampleData.Empty()
52 Объявляет — FPropertyChangedEvent ChangedEvent(nullptr, EPropertyChangeType::ArrayClear);
53 Вызывает BlendSpace->PostEditChangeProperty(ChangedEvent)
55 Возвращает FReply::Handled()
```

<a id="sym-1069320"></a>

## FBlendSpaceDetails::HandleAnalyzeSamples

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 59 · function

```
FReply FBlendSpaceDetails::HandleAnalyzeSamples()
```

AST · строки 59–102

```
61 Если (BlendSpace->IsAsset())
63   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AnalyzeBlendSpaceSamples", "Applying Blend Space sample analysis"));
64   Вызывает BlendSpace->Modify()
66   Вызывает FSlateApplication::Get().DismissAllMenus()
67   Объявляет — bool bChangedOne = false;
69   Объявляет — const int32 NumSamples = BlendSpace->SampleData.Num();
70   Цикл — for (int32 SampleIndex = 0 ; SampleIndex != NumSamples ; ++SampleIndex)
72     Объявляет — bool bAnalyzed[3] = { false, false, false };
73     Если (BlendSpace->SampleData[SampleIndex].bIncludeInAnalyseAll)
75       Объявляет — FVector NewValue = BlendSpaceAnalysis::CalculateSampleValue( *BlendSpace, *BlendSpace->SampleData[SampleIndex].Animation, BlendSpace->SampleData[SampleIndex].RateScale, BlendSpace->SampleData[SampleIndex].SampleValue, bAnalyzed);
79       Если (bAnalyzed[0] || bAnalyzed[1] || bAnalyzed[2])
81         Вызывает BlendSpace->EditSampleValue(SampleIndex, NewValue)
83         Если (NewValue == BlendSpace->SampleData[SampleIndex].SampleValue)
85           Записывает в bChangedOne значение true
91   Если (bChangedOne)
93     Объявляет — FPropertyChangedEvent ChangedEvent(nullptr, EPropertyChangeType::ArrayClear);
94     Вызывает BlendSpace->PostEditChangeProperty(ChangedEvent)
96   Иначе
98     Вызывает ScopedTransaction.Cancel()
101 Возвращает FReply::Handled()
```

<a id="sym-1069321"></a>

## GetAnalyzeButtonVisibility

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 106 · function

```
EVisibility GetAnalyzeButtonVisibility(TSharedPtr<IPropertyHandle> AnalysisPropertiesHandle,int32 HideIndex)
```

AST · строки 106–127

```
110 Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
112   Если (AxisIndex < HideIndex)
114     Объявляет — TSharedPtr<IPropertyHandle> AnalysisPropertyHandle = AnalysisPropertiesHandle->GetChildHandle(AxisIndex);
115     Объявляет — UObject* Object;
116     Если (AnalysisPropertyHandle->GetValue(Object))
118       Объявляет — UAnalysisProperties* AnalysisProperties = Cast<UAnalysisProperties>(Object);
119       Если (AnalysisProperties && !AnalysisProperties->Function.IsEmpty() && AnalysisProperties->Function != TEXT("None"))
121         Возвращает EVisibility::Visible
126 Возвращает EVisibility::Collapsed
```

<a id="sym-1069322"></a>

## FBlendSpaceDetails::HandleAnalysisFunctionChanged

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 132 · function

```
void FBlendSpaceDetails::HandleAnalysisFunctionChanged(int32 AxisIndex,TSharedPtr<FString> NewFunctionName)
```

AST · строки 132–149

```
134 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BlendSpaceDetailsChangedAxisTransaction", "Changed Axis Function"));
135 Вызывает BlendSpace->Modify()
137 Объявляет — UAnalysisProperties* NewAnalysisProperties = BlendSpaceAnalysis::MakeAnalysisProperties(BlendSpace, *NewFunctionName);
139 Если (BlendSpace->AnalysisProperties[AxisIndex])
141   Вызывает BlendSpace->AnalysisProperties[AxisIndex]->MakeCache(BlendSpace->CachedAnalysisProperties[AxisIndex], BlendSpace)
143 Если (NewAnalysisProperties)
145   Вызывает NewAnalysisProperties->InitializeFromCache(BlendSpace->CachedAnalysisProperties[AxisIndex])
147 Записывает в BlendSpace->AnalysisProperties[AxisIndex] значение NewAnalysisProperties
148 Вызывает Builder->ForceRefreshDetails()
```

<a id="sym-1069323"></a>

## FBlendSpaceDetails::CustomizeDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 152 · function

```
void FBlendSpaceDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 152–618

```
154 Объявляет — TArray< TWeakObjectPtr<UObject> > Objects;
155 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
157 Записывает в Builder значение &DetailBuilder
159 Объявляет — TWeakObjectPtr<UObject>* BlendSpacePtr = Objects.FindByPredicate([](const TWeakObjectPtr<UObject>& ObjectPtr) { return ObjectPtr->IsA<UBlendSpace>(); });
160 Если (BlendSpacePtr)
162   Записывает в BlendSpace значение Cast<UBlendSpace>(BlendSpacePtr->Get())
164   Если (!BlendSpace->IsAsset())
167     Вызывает DetailBuilder.HideCategory("MetaData")
168     Вызывает DetailBuilder.HideCategory("AnimationNotifies")
169     Вызывает DetailBuilder.HideCategory("Thumbnail")
170     Вызывает DetailBuilder.HideCategory("Animation")
171     Вызывает DetailBuilder.HideCategory("AdditiveSettings")
172     Вызывает DetailBuilder.HideCategory("Analysis")
173     Вызывает DetailBuilder.HideCategory("AnalysisProperties")
174     Вызывает DetailBuilder.HideCategory("Graph")
177   Если (UBlendSpaceGraph* BlendSpaceGraph = Cast<UBlendSpaceGraph>(BlendSpace->GetOuter()))
179     Вызывает check(BlendSpace == BlendSpaceGraph->BlendSpace)
180     Записывает в BlendSpaceNode значение Cast<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter())
182   Объявляет — const bool b1DBlendSpace = BlendSpace->IsA<UBlendSpace1D>();
184   Если (b1DBlendSpace)
186     Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlendSpace, AxisToScaleAnimation), UBlendSpace::StaticClass()))
187     Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlendSpace, PreferredTriangulationDirection), UBlendSpace::StaticClass()))
191   Объявляет — TSharedPtr<IPropertyHandleArray> BlendSamplesArrayProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlendSpace, SampleData), UBlendSpace::StaticClass())->AsArray();
192   Объявляет — uint32 NumBlendSampleEntries = 0;
193   Вызывает BlendSamplesArrayProperty->GetNumElements(NumBlendSampleEntries)
199   Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory(FName("Axis Settings"));
200   Объявляет — IDetailGroup* Groups[2] = { &DetailCategoryBuilder.AddGroup(FName("Horizontal Axis"), LOCTEXT("HorizontalAxis", "Horizontal Axis")), b1DBlendSpace ? nullptr : &DetailCategoryBuilder.AddGroup(FName("Vertical Axis"), LOCTEXT("VerticalAxis", "Vertical Axis")) };
207   Объявляет — TSharedPtr<IPropertyHandle> BlendParameters = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlendSpace, BlendParameters), UBlendSpace::StaticClass());
208   Объявляет — TSharedPtr<IPropertyHandle> InterpolationParameters = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlendSpace, InterpolationParam), UBlendSpace::StaticClass());
209   Вызывает DetailBuilder.HideProperty(BlendParameters)
210   Вызывает DetailBuilder.HideProperty(InterpolationParameters)
213   Объявляет — int32 HideIndex = b1DBlendSpace ? 1 : 2;
214   Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
216     Объявляет — TSharedPtr<IPropertyHandle> BlendParameter = BlendParameters->GetChildHandle(AxisIndex);
217     Объявляет — TSharedPtr<IPropertyHandle> InterpolationParameter = InterpolationParameters->GetChildHandle(AxisIndex);
219     Если (AxisIndex < HideIndex)
221       Вызывает Groups[AxisIndex]->AddPropertyRow(BlendParameter.ToSharedRef())
226       Объявляет — TSharedPtr<IPropertyHandle> InterpolationTime = InterpolationParameter->GetChildHandle( GET_MEMBER_NAME_CHECKED(FInterpolationParameter, InterpolationTime));
228       Объявляет — TSharedPtr<IPropertyHandle> DampingRatio = InterpolationParameter->GetChildHandle( GET_MEMBER_NAME_CHECKED(FInterpolationParameter, DampingRatio));
230       Объявляет — TSharedPtr<IPropertyHandle> MaxSpeed = InterpolationParameter->GetChildHandle( GET_MEMBER_NAME_CHECKED(FInterpolationParameter, MaxSpeed));
232       Объявляет — TSharedPtr<IPropertyHandle> InterpolationType = InterpolationParameter->GetChildHandle( GET_MEMBER_NAME_CHECKED(FInterpolationParameter, InterpolationType));
236       Объявляет — TAttribute<bool> MaxSpeedEditCondition = TAttribute<bool>::Create( [this, InterpolationTime, InterpolationType]() { uint8 IntType; InterpolationType->GetValue(IntType); EFilterInterpolationType Type = (EFilterInterpolationType)IntType; float Time; InterpolationTime->GetValue(Time); if (Time > 0.0f && (Type == EFilterInterpolationType::BSIT_SpringDamper || Type == EFilterInterpolationType::BSIT_ExponentialDecay)) { return true; } return false; });
252       Вызывает Groups[AxisIndex]->AddPropertyRow(InterpolationTime.ToSharedRef())
253       Вызывает Groups[AxisIndex]->AddPropertyRow(InterpolationType.ToSharedRef())
254       Вызывает Groups[AxisIndex]->AddPropertyRow(DampingRatio.ToSharedRef())
255       Объявляет — IDetailPropertyRow& MaxSpeedProperty = Groups[AxisIndex]->AddPropertyRow(MaxSpeed.ToSharedRef());
256       Вызывает MaxSpeedProperty.EditCondition(MaxSpeedEditCondition, nullptr)
258     Иначе
260       Вызывает DetailBuilder.HideProperty(BlendParameter)
261       Вызывает DetailBuilder.HideProperty(InterpolationParameter)
269   Если (BlendSpace->IsAsset())
271     Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory(FName("Analysis"));
273     Объявляет — TWeakObjectPtr<const UBlendSpace> WeakBlendspace = BlendSpace;
274     Объявляет — auto ContainsSingleFrameBlendSampleVisibility = [WeakBlendspace](bool bExpectedValueForVisibility) -> EVisibility { if (const UBlendSpace* PinnedBlendspace = WeakBlendspace.Get()) { const bool bValue = PinnedBlendspace->GetBlendSamples().ContainsByPredicate([](const FBlendSample& BlendSample) { return BlendSample.bUseSingleFrameForBlending; } ); return bExpectedValueForVisibility == bValue ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
285     Объявляет — TSharedPtr<IPropertyHandle> AnalysisPropertiesHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UBlendSpace, AnalysisProperties), UBlendSpace::StaticClass());
288     Объявляет — int32 HideIndex = b1DBlendSpace ? 1 : 2;
291     Если (NumBlendSampleEntries)
294       Операция — DetailCategoryBuilder.AddCustomRow( LOCTEXT("AnalyzeAllSamplesRow", "Analyse all samples")) .Visibility(TAttribute<EVisibility>::Create([AnalysisPropertiesHandle, HideIndex]() { return GetAnalyzeButtonVisibility(AnalysisPropertiesHandle, HideIndex); })) .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(FText::Format(LOCTEXT("AnalyzeSamples", "Analyze {0} Samples"), NumBlendSampleEntries)) ] .ValueContent() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HAlign(EHorizontalAlignment::HAlign_Left) .ToolTipText(LOCTEXT("AnalyzeAllSamples", "Analyze all samples")) .OnClicked(this, &FBlendSpaceDetails::HandleAnalyzeSamples) .ContentPadding(1.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Refresh")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
320     Объявляет — FText AxisTexts[2] = { LOCTEXT("HorizontalAxisFunction", "Horizontal Axis Function"), LOCTEXT("VerticalAxisFunction", "Vertical Axis Function") };
327     Вызывает DetailBuilder.HideProperty(AnalysisPropertiesHandle)
330     Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
332       Объявляет — TSharedPtr<IPropertyHandle> AnalysisProperty = AnalysisPropertiesHandle->GetChildHandle(AxisIndex);
334       Если (AxisIndex < HideIndex)
336         Объявляет — UObject* AnalysisPropertiesObject;
337         Объявляет — FPropertyAccess::Result Result = AnalysisProperty->GetValue(AnalysisPropertiesObject);
338         Объявляет — UAnalysisProperties* AnalysisProperties = Cast<UAnalysisProperties>(AnalysisPropertiesObject);
345         Вызывает AnalysisFunctionNames[AxisIndex].Empty()
346         Объявляет — const TArray<FString> AnalysisFunctions = BlendSpaceAnalysis::GetAnalysisFunctions();
347         Объявляет — TSharedPtr<FString> CurrentlySelectedFunction;
348         Перебор — for (const FString& AnalysisFunction : AnalysisFunctions)
350           Вызывает AnalysisFunctionNames[AxisIndex].Add(MakeShared<FString>(AnalysisFunction))
351           Если (AnalysisProperties && AnalysisProperties->Function == *AnalysisFunctionNames[AxisIndex].Last())
353             Записывает в CurrentlySelectedFunction значение AnalysisFunctionNames[AxisIndex].Last()
357           Если (!CurrentlySelectedFunction && *AnalysisFunctionNames[AxisIndex].Last() == "None")
359             Записывает в CurrentlySelectedFunction значение AnalysisFunctionNames[AxisIndex].Last()
364         Объявляет — IDetailPropertyRow* AnalysisPropertiesRow = nullptr;
365         Если (AnalysisProperties && !AnalysisProperties->Function.IsEmpty() && AnalysisProperties->Function != TEXT("None") && AnalysisFunctions.Contains(AnalysisProperties->Function))
370           Объявляет — FAddPropertyParams Params;
371           Вызывает Params.UniqueId(FName(TEXT("AnalysisPropertiesCombo")))
372           Записывает в AnalysisPropertiesRow значение DetailCategoryBuilder.AddExternalObjects( {AnalysisProperties}, EPropertyLocation::Default, Params)
375         Объявляет — FDetailWidgetRow *FunctionWidgetRow = nullptr;
377         Если (AnalysisPropertiesRow)
381           Записывает в FunctionWidgetRow значение &AnalysisPropertiesRow->CustomWidget()
383         Иначе
385           Объявляет — IDetailPropertyRow& SourceAnimationRow = DetailCategoryBuilder.AddProperty(AnalysisProperty);
386           Записывает в FunctionWidgetRow значение &SourceAnimationRow.CustomWidget()
389         Вызывает FunctionWidgetRow->NameContent() [ SNew(STextBlock) .Text(AxisTexts[AxisIndex]) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() [ SNew(STextComboBox) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .OptionsSource(&AnalysisFunctionNames[AxisIndex]) .InitiallySelectedItem(CurrentlySelectedFunction) .OnSelectionChanged_Lambda( [this, AxisIndex, CurrentlySelectedFunction] (TSharedPtr<FString> NewFunctionName, ESelectInfo::Type SelectInfo) { if (NewFunctionName && NewFunctionName != CurrentlySelectedFunction) { this->HandleAnalysisFunctionChanged(AxisIndex, NewFunctionName); } }) ] .Visibility(TAttribute<EVisibility>::CreateLambda(ContainsSingleFrameBlendSampleVisibility, false))
413       Иначе
415         Вызывает DetailBuilder.HideProperty(AnalysisProperty)
420     Объявляет — const FText WarningText = LOCTEXT("AnalysisAndSingleFrameIncompatibilityWarning", "Analysis feature is not compatible with single frame blending. " "\n\nPlease disable single frame blending in each blend sample to use analysis.");
422     Объявляет — FDetailWidgetRow& IncompatibilityWarningRow = DetailCategoryBuilder.AddCustomRow(WarningText) .WholeRowContent() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(WarningText) ] .Visibility(TAttribute<EVisibility>::CreateLambda(ContainsSingleFrameBlendSampleVisibility, true));
436   Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory(FName("BlendSamples"));
437   Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
438   Вызывает DetailCategoryBuilder.GetDefaultProperties(DefaultProperties)
439   Перебор — for (TSharedRef<IPropertyHandle> DefaultProperty : DefaultProperties)
441     Вызывает DefaultProperty->MarkHiddenByCustomization()
444   Вызывает BlendSamplesArrayProperty->SetOnNumElementsChanged(FSimpleDelegate::CreateSP(this, &FBlendSpaceDetails::RefreshDetails))
447   Если (NumBlendSampleEntries && BlendSpace->IsAsset())
449     Операция — DetailCategoryBuilder.AddCustomRow( LOCTEXT("RemoveSamplesRow", "Remove all samples")) .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(FText::Format(LOCTEXT("SamplesLabel", "{0} Samples"), NumBlendSampleEntries)) ] .ValueContent() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HAlign(EHorizontalAlignment::HAlign_Left) .ToolTipText(LOCTEXT("RemoveAllSamples", "Remove all samples")) .OnClicked(this, &FBlendSpaceDetails::HandleClearSamples) .ContentPadding(1.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
473   Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumBlendSampleEntries; ++SampleIndex)
475     Объявляет — TSharedPtr<IPropertyHandle> BlendSampleProperty = BlendSamplesArrayProperty->GetElement(SampleIndex);
476     Объявляет — TSharedPtr<IPropertyHandle> AnimationProperty = BlendSampleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlendSample, Animation));
477     Объявляет — TSharedPtr<IPropertyHandle> SampleValueProperty = BlendSampleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlendSample, SampleValue));
478     Объявляет — TSharedPtr<IPropertyHandle> RateScaleProperty = BlendSampleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlendSample, RateScale));
479     Объявляет — TSharedPtr<IPropertyHandle> IncludeInAnalyseAllProperty = BlendSampleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlendSample, bIncludeInAnalyseAll));
480     Объявляет — TSharedPtr<IPropertyHandle> UseSingleFrameBlendingProperty = BlendSampleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlendSample, FrameIndexToSample));
481     Объявляет — TSharedPtr<IPropertyHandle> MirrorProperty = BlendSampleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlendSample, bMirror));
483     Объявляет — IDetailGroup& Group = DetailCategoryBuilder.AddGroup(FName("BlendSamples_Samples"), FText::GetEmpty());
484     Операция — Group.HeaderRow() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0,2,2,2)) .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Lambda([this, AnimationProperty, SampleIndex]() -> FText { FAssetData AssetData; AnimationProperty->GetValue(AssetData); if(AssetData.IsValid()) { return FText::Format( LOCTEXT("BlendSpaceAnimationNameLabel", "{0} ({1})"), FText::FromString(AssetData.GetAsset()->GetName()), FText::FromString(FString::FromInt(SampleIndex))); } else if(BlendSpaceNode.Get() && BlendSpaceNode->GetGraphs().IsValidIndex(SampleIndex)) { return FText::Format( LOCTEXT("BlendSpaceAnimationNameLabel", "{0} ({1})"), FText::FromName(BlendSpaceNode->GetGraphs()[SampleIndex]->GetFName()), FText::FromString(FString::FromInt(SampleIndex))); } return LOCTEXT("NoAnimation", "No Animation"); }) ] ]
518     Вызывает FBlendSampleDetails::GenerateBlendSampleWidget( [&Group, &SampleValueProperty]() -> IDetailPropertyRow& { return Group.AddPropertyRow(SampleValueProperty.ToSharedRef()); }, FOnSampleMoved::CreateLambda( [this](const uint32 Index, const FVector& SampleValue, bool bIsInteractive) { if (BlendSpace->IsValidBlendSampleIndex(Index) && BlendSpace->GetBlendSample(Index).SampleValue != SampleValue && !BlendSpace->IsTooCloseToExistingSamplePoint(SampleValue, Index)) { BlendSpace->Modify(); bool bMoveSuccesful = BlendSpace->EditSampleValue(Index, SampleValue); if (bMoveSuccesful) { BlendSpace->ValidateSampleData(); FPropertyChangedEvent ChangedEvent( nullptr, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet); BlendSpace->PostEditChangeProperty(ChangedEvent); } } }), BlendSpace, SampleIndex, false)
542     Если (BlendSpace->IsAsset())
544       Объявляет — IDetailPropertyRow& AnimationRow = Group.AddPropertyRow(AnimationProperty.ToSharedRef());
545       Вызывает FBlendSampleDetails::GenerateAnimationWidget(AnimationRow, BlendSpace, AnimationProperty)
546       Вызывает Group.AddPropertyRow(RateScaleProperty.ToSharedRef())
547       Объявляет — IDetailPropertyRow& UseSingleFrameBlendingPropertyRow = Group.AddPropertyRow(UseSingleFrameBlendingProperty.ToSharedRef());
548       Вызывает FBlendSampleDetails::GenerateSingleFrameBlendingWidget(UseSingleFrameBlendingPropertyRow, UseSingleFrameBlendingProperty.ToSharedRef(), AnimationProperty.ToSharedRef())
549       Вызывает Group.AddPropertyRow(IncludeInAnalyseAllProperty.ToSharedRef())
551       Объявляет — IDetailPropertyRow& MirrorPropertyRow = Group.AddPropertyRow(MirrorProperty.ToSharedRef());
552       Объявляет — TAttribute<bool> IsMirrorDataTableValid = TAttribute<bool>::CreateLambda([this]() { return BlendSpace->MirrorDataTable != nullptr; });
553       Вызывает MirrorPropertyRow.EditCondition(IsMirrorDataTableValid, nullptr)
555     Иначе
555       Если (BlendSpaceNode.Get())
558         Объявляет — IDetailPropertyRow& MirrorPropertyRow = Group.AddPropertyRow(MirrorProperty.ToSharedRef());
560         Объявляет — TAttribute<bool> IsMirrorDataTableValid = TAttribute<bool>::CreateLambda([this]() { return BlendSpace->MirrorDataTable != nullptr; });
561         Вызывает MirrorPropertyRow.EditCondition(IsMirrorDataTableValid, nullptr)
564         Объявляет — FDetailWidgetRow& GraphRow = Group.AddWidgetRow();
565         Вызывает FBlendSampleDetails::GenerateSampleGraphWidget(GraphRow, BlendSpaceNode.Get(), SampleIndex)
572   Объявляет — TSharedPtr<IPropertyHandle> MDTPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlendSpace, MirrorDataTable));
574   Если (!MDTPropertyHandle->IsValidHandle())
576     Завершает вызов без значения
579   Объявляет — IDetailCategoryBuilder& MirroringCategory = DetailBuilder.EditCategory(FName("Mirroring"));
581   Объявляет — IDetailPropertyRow& MirroringPropertyRow = MirroringCategory.AddProperty(MDTPropertyHandle);
582   Объявляет — FDetailWidgetRow& Row = MirroringPropertyRow.CustomWidget(true);
584   Объявляет — TSharedPtr<SWidget> ValueWidget = SNew(SObjectPropertyEntryBox) .PropertyHandle(MDTPropertyHandle) .AllowedClass(UMirrorDataTable::StaticClass()) .AllowClear(true) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateLambda([Skeleton = BlendSpace->GetSkeleton(), bGraph = !BlendSpace->IsAsset() && BlendSpaceNode.IsValid(), BlendSpaceNode = BlendSpaceNode](const FAssetData& InAssetData) { if (!bGraph) { return Skeleton ? !Skeleton->IsCompatibleForEditor(InAssetData) : true; } else { if (UAnimBlueprint* AnimBlueprint = BlendSpaceNode->GetAnimBlueprint()) { return AnimBlueprint->TargetSkeleton ? !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(InAssetData) : true; } return true; } }));
605   Операция — Row.NameContent() [ MDTPropertyHandle->CreatePropertyNameWidget() ]
610   Операция — Row.ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
```

<a id="sym-1069324"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0102

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 159 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0102(const TWeakObjectPtr<UObject>& ObjectPtr)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает ObjectPtr->IsA<UBlendSpace>()
```

<a id="sym-1069325"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0202

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 238 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0202()
```

Лямбда AST · строки 238–250

```
237 Захват лямбды — [this, InterpolationTime, InterpolationType]
239 Объявляет — uint8 IntType;
240 Вызывает InterpolationType->GetValue(IntType)
241 Объявляет — EFilterInterpolationType Type = (EFilterInterpolationType)IntType;
242 Объявляет — float Time;
243 Вызывает InterpolationTime->GetValue(Time)
244 Если (Time > 0.0f && (Type == EFilterInterpolationType::BSIT_SpringDamper || Type == EFilterInterpolationType::BSIT_ExponentialDecay))
247   Возвращает true
249 Возвращает false
```

<a id="sym-1069326"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0302

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 275 · function

```
EVisibility FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0302(bool bExpectedValueForVisibility)
```

Лямбда AST · строки 275–283

```
274 Захват лямбды — [WeakBlendspace]
276 Если (const UBlendSpace* PinnedBlendspace = WeakBlendspace.Get())
278   Объявляет — const bool bValue = PinnedBlendspace->GetBlendSamples().ContainsByPredicate([](const FBlendSample& BlendSample) { return BlendSample.bUseSingleFrameForBlending; } );
279   Возвращает bExpectedValueForVisibility == bValue ? EVisibility::Visible : EVisibility::Collapsed
282 Возвращает EVisibility::Collapsed
```

<a id="sym-1069327"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0302::__anona5b4cc3c0402

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 278 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0302::__anona5b4cc3c0402(const FBlendSample& BlendSample)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — []
278 Возвращает BlendSample.bUseSingleFrameForBlending
```

<a id="sym-1069328"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0502

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 296 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0502()
```

Лямбда AST · строки 296–297

```
296 Захват лямбды — [AnalysisPropertiesHandle, HideIndex]
297 Возвращает GetAnalyzeButtonVisibility(AnalysisPropertiesHandle, HideIndex)
```

<a id="sym-1069329"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0602

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 404 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0602(TSharedPtr<FString> NewFunctionName, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 404–409

```
402 Захват лямбды — [this, AxisIndex, CurrentlySelectedFunction]
405 Если (NewFunctionName && NewFunctionName != CurrentlySelectedFunction)
407   Вызывает this->HandleAnalysisFunctionChanged(AxisIndex, NewFunctionName)
```

<a id="sym-1069330"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0702

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 496 · function

```
FText FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0702()
```

Лямбда AST · строки 496–514

```
495 Захват лямбды — [this, AnimationProperty, SampleIndex]
497 Объявляет — FAssetData AssetData;
498 Вызывает AnimationProperty->GetValue(AssetData)
499 Если (AssetData.IsValid())
501   Возвращает FText::Format( LOCTEXT("BlendSpaceAnimationNameLabel", "{0} ({1})"), FText::FromString(AssetData.GetAsset()->GetName()), FText::FromString(FString::FromInt(SampleIndex)))
506 Иначе
506   Если (BlendSpaceNode.Get() && BlendSpaceNode->GetGraphs().IsValidIndex(SampleIndex))
508     Возвращает FText::Format( LOCTEXT("BlendSpaceAnimationNameLabel", "{0} ({1})"), FText::FromName(BlendSpaceNode->GetGraphs()[SampleIndex]->GetFName()), FText::FromString(FString::FromInt(SampleIndex)))
513 Возвращает LOCTEXT("NoAnimation", "No Animation")
```

<a id="sym-1069331"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0802

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 520 · function

```
IDetailPropertyRow & FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0802()
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [&Group, &SampleValueProperty]
521 Возвращает Group.AddPropertyRow(SampleValueProperty.ToSharedRef())
```

<a id="sym-1069332"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0902

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 525 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0902(const uint32 Index, const FVector& SampleValue, bool bIsInteractive)
```

Лямбда AST · строки 525–539

```
524 Захват лямбды — [this]
526 Если (BlendSpace->IsValidBlendSampleIndex(Index) && BlendSpace->GetBlendSample(Index).SampleValue != SampleValue && !BlendSpace->IsTooCloseToExistingSamplePoint(SampleValue, Index))
529   Вызывает BlendSpace->Modify()
530   Объявляет — bool bMoveSuccesful = BlendSpace->EditSampleValue(Index, SampleValue);
531   Если (bMoveSuccesful)
533     Вызывает BlendSpace->ValidateSampleData()
534     Объявляет — FPropertyChangedEvent ChangedEvent( nullptr, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
536     Вызывает BlendSpace->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-1069333"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0a02

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 552 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0a02()
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [this]
552 Возвращает BlendSpace->MirrorDataTable != nullptr
```

<a id="sym-1069334"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0b02

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 560 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0b02()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this]
560 Возвращает BlendSpace->MirrorDataTable != nullptr
```

<a id="sym-1069335"></a>

## FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0c02

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 589 · function

```
FBlendSpaceDetails::CustomizeDetails::__anona5b4cc3c0c02(const FAssetData& InAssetData)
```

Лямбда AST · строки 589–603

```
588 Захват лямбды — [Skeleton = BlendSpace->GetSkeleton(), bGraph = !BlendSpace->IsAsset() && BlendSpaceNode.IsValid(), BlendSpaceNode = BlendSpaceNode]
590 Если (!bGraph)
592   Возвращает Skeleton ? !Skeleton->IsCompatibleForEditor(InAssetData) : true
594 Иначе
596   Если (UAnimBlueprint* AnimBlueprint = BlendSpaceNode->GetAnimBlueprint())
598     Возвращает AnimBlueprint->TargetSkeleton ? !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(InAssetData) : true
601   Возвращает true
```

<a id="sym-1069336"></a>

## FBlendSpaceDetails::PostUndo

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 620 · function

```
void FBlendSpaceDetails::PostUndo(bool bSuccess)
```

AST · строки 620–623

```
622 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &FBlendSpaceDetails::RefreshDetails))
```

<a id="sym-1069337"></a>

## FBlendSpaceDetails::RefreshDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.cpp, строка 625 · function

```
void FBlendSpaceDetails::RefreshDetails() const
```

AST · строки 625–631

```
627 Если (Builder)
629   Вызывает Builder->ForceRefreshDetails()
```

<a id="sym-1069338"></a>

## FBlendSpaceDetails::FBlendSpaceDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 19 · prototype

```
FBlendSpaceDetails::FBlendSpaceDetails()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069317)

<a id="sym-1069339"></a>

## FBlendSpaceDetails::~FBlendSpaceDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 20 · prototype

```
FBlendSpaceDetails::~FBlendSpaceDetails()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069318)

<a id="sym-1069340"></a>

## FBlendSpaceDetails::MakeInstance

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 22 · function

```
TSharedRef<IDetailCustomization> FBlendSpaceDetails::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShareable( new FBlendSpaceDetails() )
```

<a id="sym-1069341"></a>

## FBlendSpaceDetails::CustomizeDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 28 · prototype

```
void FBlendSpaceDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069323)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1069342"></a>

## FBlendSpaceDetails::PostUndo

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 31 · prototype

```
void FBlendSpaceDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069336)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1069343"></a>

## FBlendSpaceDetails::PostRedo

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 32 · function

```
void FBlendSpaceDetails::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает PostUndo(bSuccess)
```

<a id="sym-1069344"></a>

## FBlendSpaceDetails::HandleClearSamples

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 36 · prototype

```
FReply FBlendSpaceDetails::HandleClearSamples()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069319)

<a id="sym-1069345"></a>

## FBlendSpaceDetails::HandleAnalyzeSamples

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 37 · prototype

```
FReply FBlendSpaceDetails::HandleAnalyzeSamples()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069320)

<a id="sym-1069346"></a>

## FBlendSpaceDetails::HandleAnalysisFunctionChanged

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 38 · prototype

```
void FBlendSpaceDetails::HandleAnalysisFunctionChanged(int32 AxisIndex,TSharedPtr<FString> NewItem)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069322)

<a id="sym-1069347"></a>

## FBlendSpaceDetails::RefreshDetails

Source/Editor/Persona/Private/Customization/BlendSpaceDetails.h, строка 39 · prototype

```
void FBlendSpaceDetails::RefreshDetails() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069337)

<a id="sym-1069348"></a>

## FInterpolationParameterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/InterpolationParameterDetails.cpp, строка 13 · function

```
void FInterpolationParameterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 13–23

```
15 Объявляет — uint32 NumChildren;
16 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
18 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
20   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
21   Объявляет — IDetailPropertyRow& Property = ChildBuilder.AddProperty(ChildHandle);
```

<a id="sym-1069349"></a>

## FInterpolationParameterDetails::MakeInstance

Source/Editor/Persona/Private/Customization/InterpolationParameterDetails.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FInterpolationParameterDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FInterpolationParameterDetails())
```

<a id="sym-1069350"></a>

## FInterpolationParameterDetails::CustomizeHeader

Source/Editor/Persona/Private/Customization/InterpolationParameterDetails.h, строка 19 · function

```
void FInterpolationParameterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1069351"></a>

## FInterpolationParameterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/InterpolationParameterDetails.h, строка 20 · prototype

```
void FInterpolationParameterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069348)

<a id="sym-1069352"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeHeader

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 34 · function

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–41

```
36 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1069353"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 43 · function

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 43–87

```
45 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
46 Вызывает ChildBuilder.GetParentCategory().GetParentLayout().GetObjectsBeingCustomized(SelectedObjects)
47 Вызывает check(SelectedObjects.Num() == 1)
48 Записывает в MeshObject значение Cast<USkeletalMesh>(SelectedObjects[0].Get())
49 Вызывает check(MeshObject)
51 Объявляет — uint32 NumChildren;
52 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
54 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
56   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
57   Объявляет — const FName ChildName = ChildHandle->GetProperty()->GetFName();
60   Если (ChildName == GET_MEMBER_NAME_CHECKED(FSkeletalMeshSamplingRegionBoneFilter, BoneName))
62     Записывает в BoneNameHandle значение ChildHandle
63     Операция — ChildBuilder.AddCustomRow(BoneNameHandle->GetPropertyDisplayName()) .NameWidget [ BoneNameHandle->CreatePropertyNameWidget() ] .ValueWidget [ SNew(SComboBox<FName>) .OptionsSource(&PossibleBoneNames) .ContentPadding(2.0f) .OnGenerateWidget(this, &FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxGenerateWidget) .OnSelectionChanged(this, &FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxSelectionChanged) .OnComboBoxOpening(this, &FNiagaraSkeletalMeshRegionBoneFilterDetails::OnComboOpening) [ SNew(STextBlock) .Text(this, &FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxContentText) ] ]
82   Иначе
84     Вызывает ChildBuilder.AddProperty(ChildHandle)
```

<a id="sym-1069354"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxContentText

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 89 · function

```
FText FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxContentText() const
```

AST · строки 89–94

```
91 Объявляет — FName OutName;
92 Вызывает BoneNameHandle->GetValue(OutName)
93 Возвращает FText::FromName(OutName)
```

<a id="sym-1069355"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxGenerateWidget

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 96 · function

```
TSharedRef<SWidget> FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxGenerateWidget(FName StringItem)
```

AST · строки 96–100

```
98 Возвращает SNew(STextBlock) .Text(FText::FromName(StringItem))
```

<a id="sym-1069356"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxSelectionChanged

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 102 · function

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxSelectionChanged(FName StringItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление BoneNameHandle->SetValue с аргументами StringItem. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает BoneNameHandle->SetValue(StringItem)
```

<a id="sym-1069357"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::OnComboOpening

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 108 · function

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::OnComboOpening()
```

AST · строки 108–119

```
110 Вызывает PossibleBoneNames.Reset()
111 Если (MeshObject->GetSkeleton() != nullptr)
114   Перебор — for (FMeshBoneInfo Bone : MeshObject->GetSkeleton()->GetReferenceSkeleton().GetRefBoneInfo())
116     Вызывает PossibleBoneNames.Add(Bone.Name)
```

<a id="sym-1069358"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeHeader

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 124 · function

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 124–131

```
126 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1069359"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 133 · function

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 133–177

```
135 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
136 Вызывает ChildBuilder.GetParentCategory().GetParentLayout().GetObjectsBeingCustomized(SelectedObjects)
137 Вызывает check(SelectedObjects.Num() == 1)
138 Записывает в MeshObject значение Cast<USkeletalMesh>(SelectedObjects[0].Get())
139 Вызывает check(MeshObject)
141 Объявляет — uint32 NumChildren;
142 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
144 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
146   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
147   Объявляет — const FName ChildName = ChildHandle->GetProperty()->GetFName();
150   Если (ChildName == GET_MEMBER_NAME_CHECKED(FSkeletalMeshSamplingRegionMaterialFilter, MaterialName))
152     Записывает в MaterialNameHandle значение ChildHandle
153     Операция — ChildBuilder.AddCustomRow(MaterialNameHandle->GetPropertyDisplayName()) .NameWidget [ MaterialNameHandle->CreatePropertyNameWidget() ] .ValueWidget [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&PossibleMaterialNames) .ContentPadding(2.0f) .OnGenerateWidget(this, &FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxGenerateWidget) .OnSelectionChanged(this, &FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxSelectionChanged) .OnComboBoxOpening(this, &FNiagaraSkeletalMeshRegionMaterialFilterDetails::OnComboOpening) [ SNew(STextBlock) .Text(this, &FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxContentText) ] ]
172   Иначе
174     Вызывает ChildBuilder.AddProperty(ChildHandle)
```

<a id="sym-1069360"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxContentText

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 179 · function

```
FText FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxContentText() const
```

AST · строки 179–184

```
181 Объявляет — FName OutName;
182 Вызывает MaterialNameHandle->GetValue(OutName)
183 Возвращает FText::FromName(OutName)
```

<a id="sym-1069361"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxGenerateWidget

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 186 · function

```
TSharedRef<SWidget> FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxGenerateWidget(TSharedPtr<FName> StringItem)
```

AST · строки 186–190

```
188 Объявляет — FName DefaultName = StringItem.IsValid() ? *StringItem : NAME_None;
189 Возвращает SNew(STextBlock).Text(FText::FromName(DefaultName))
```

<a id="sym-1069362"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxSelectionChanged

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 192 · function

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxSelectionChanged(TSharedPtr<FName> StringItem,ESelectInfo::Type SelectInfo)
```

AST · строки 192–198

```
194 Если (StringItem)
196   Вызывает MaterialNameHandle->SetValue(*StringItem)
```

<a id="sym-1069363"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::OnComboOpening

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.cpp, строка 200 · function

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::OnComboOpening()
```

AST · строки 200–212

```
202 Вызывает PossibleMaterialNames.Reset()
203 Если (MeshObject->GetSkeleton() != nullptr)
206   Перебор — for (FSkeletalMaterial Material : MeshObject->GetMaterials())
208     Объявляет — TSharedPtr<FName> MaterialName(new FName(Material.MaterialSlotName));
209     Вызывает PossibleMaterialNames.Add(MaterialName)
```

<a id="sym-1069364"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::MakeInstance

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraSkeletalMeshRegionBoneFilterDetails::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShareable(new FNiagaraSkeletalMeshRegionBoneFilterDetails())
```

<a id="sym-1069365"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeHeader

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 25 · prototype

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069352)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1069366"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 26 · prototype

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069353)

<a id="sym-1069367"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxContentText

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 29 · prototype

```
FText FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxContentText() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069354)

<a id="sym-1069368"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxGenerateWidget

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 30 · prototype

```
TSharedRef<SWidget> FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxGenerateWidget(FName StringItem)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069355)

<a id="sym-1069369"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxSelectionChanged

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 31 · prototype

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::HandleBoneNameComboBoxSelectionChanged(FName StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069356)

<a id="sym-1069370"></a>

## FNiagaraSkeletalMeshRegionBoneFilterDetails::OnComboOpening

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 33 · prototype

```
void FNiagaraSkeletalMeshRegionBoneFilterDetails::OnComboOpening()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069357)

<a id="sym-1069371"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::MakeInstance

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 46 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraSkeletalMeshRegionMaterialFilterDetails::MakeInstance()
```

AST · строки 46–49

```
48 Возвращает MakeShareable(new FNiagaraSkeletalMeshRegionMaterialFilterDetails())
```

<a id="sym-1069372"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeHeader

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 52 · prototype

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069358)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1069373"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeChildren

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 53 · prototype

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069359)

<a id="sym-1069374"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxContentText

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 56 · prototype

```
FText FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxContentText() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069360)

<a id="sym-1069375"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxGenerateWidget

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 57 · prototype

```
TSharedRef<SWidget> FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxGenerateWidget(TSharedPtr<FName> StringItem)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069361)

<a id="sym-1069376"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxSelectionChanged

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 58 · prototype

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::HandleMaterialNameComboBoxSelectionChanged(TSharedPtr<FName> StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069362)

<a id="sym-1069377"></a>

## FNiagaraSkeletalMeshRegionMaterialFilterDetails::OnComboOpening

Source/Editor/Persona/Private/Customization/SkeletalMeshRegionCustomization.h, строка 60 · prototype

```
void FNiagaraSkeletalMeshRegionMaterialFilterDetails::OnComboOpening()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069363)

<a id="sym-1069378"></a>

## FEditorObjectTracker::AddReferencedObjects

Source/Editor/Persona/Private/EditorObjectsTracker.cpp, строка 13 · function

```
void FEditorObjectTracker::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 13–17

```
15 Вызывает Collector.AddReferencedObjects(EditorObjMap)
16 Вызывает Collector.AddReferencedObjects(EditorObjectArray)
```

<a id="sym-1069379"></a>

## FEditorObjectTracker::GetEditorObjectForClass

Source/Editor/Persona/Private/EditorObjectsTracker.cpp, строка 19 · function

```
UObject * FEditorObjectTracker::GetEditorObjectForClass(UClass * EdClass)
```

AST · строки 19–38

```
21 Объявляет — UObject *Obj = (bAllowOnePerClass && EditorObjMap.Contains(EdClass) ? *EditorObjMap.Find(EdClass) : nullptr);
23 Если (Obj == NULL)
25   Объявляет — FString ObjName = MakeUniqueObjectName(GetTransientPackage(), EdClass).ToString();
26   Обновляет ObjName операцией += с "_EdObj"
27   Записывает в Obj значение NewObject<UObject>(GetTransientPackage(), EdClass, FName(*ObjName), RF_Public | RF_Standalone | RF_Transient)
28   Если (bAllowOnePerClass)
30     Вызывает EditorObjMap.Add(EdClass, Obj)
32   Иначе
34     Вызывает EditorObjectArray.Add(Obj)
37 Возвращает Obj
```

<a id="sym-1069380"></a>

## FEditorObjectTracker::FEditorObjectTracker

Source/Editor/Persona/Private/EditorObjectsTracker.h, строка 21 · function

```
FEditorObjectTracker::FEditorObjectTracker(bool bInAllowOnePerClass=true)
```

AST · строки 21–23

```
22 Инициализирует — : bAllowOnePerClass(bInAllowOnePerClass)
23 Пустое тело функции.
```

<a id="sym-1069381"></a>

## FEditorObjectTracker::AddReferencedObjects

Source/Editor/Persona/Private/EditorObjectsTracker.h, строка 26 · prototype

```
void FEditorObjectTracker::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069378)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1069382"></a>

## FEditorObjectTracker::GetReferencerName

Source/Editor/Persona/Private/EditorObjectsTracker.h, строка 27 · function

```
FString FEditorObjectTracker::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditorObjectTracker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("FEditorObjectTracker")
```

<a id="sym-1069383"></a>

## FEditorObjectTracker::GetEditorObjectForClass

Source/Editor/Persona/Private/EditorObjectsTracker.h, строка 35 · prototype

```
UObject * FEditorObjectTracker::GetEditorObjectForClass(UClass * EdClass)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069379)

Комментарий исходника

```
Returns an existing editor object for the specified class or creates one
if none exist
```

<a id="sym-1069384"></a>

## FEditorObjectTracker::SetAllowOnePerClass

Source/Editor/Persona/Private/EditorObjectsTracker.h, строка 37 · function

```
void FEditorObjectTracker::SetAllowOnePerClass(bool bInAllowOnePerClass)
```

Выполняет присваивание bAllowOnePerClass из bInAllowOnePerClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в bAllowOnePerClass значение bInAllowOnePerClass
```

<a id="sym-1069385"></a>

## IPersonaEditMode::IPersonaEditMode

Source/Editor/Persona/Private/IPersonaEditMode.cpp, строка 5 · function

```
IPersonaEditMode::IPersonaEditMode()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1069386"></a>

## IPersonaEditMode::~IPersonaEditMode

Source/Editor/Persona/Private/IPersonaEditMode.cpp, строка 9 · function

```
IPersonaEditMode::~IPersonaEditMode()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1069387"></a>

## IPersonaEditMode::Enter

Source/Editor/Persona/Private/IPersonaEditMode.cpp, строка 13 · function

```
void IPersonaEditMode::Enter()
```

Передаёт управление FAnimationEditMode::Enter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FAnimationEditMode::Enter()
```

<a id="sym-1069388"></a>

## IPersonaEditMode::Exit

Source/Editor/Persona/Private/IPersonaEditMode.cpp, строка 18 · function

```
void IPersonaEditMode::Exit()
```

Передаёт управление FAnimationEditMode::Exit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FAnimationEditMode::Exit()
```

<a id="sym-1069389"></a>

## IPersonaEditMode::AddReferencedObjects

Source/Editor/Persona/Private/IPersonaEditMode.cpp, строка 23 · function

```
void IPersonaEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FAnimationEditMode::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FAnimationEditMode::AddReferencedObjects(Collector)
```

<a id="sym-1069390"></a>

## UPersonaEditorModeManagerContext::GetPersonaEditorModeManager

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 15 · function

```
IPersonaEditorModeManager * UPersonaEditorModeManagerContext::GetPersonaEditorModeManager() const
```

AST · строки 15–18

```
17 Возвращает ModeManager
```

<a id="sym-1069391"></a>

## UPersonaEditorModeManagerContext::GetCameraTarget

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 20 · function

```
bool UPersonaEditorModeManagerContext::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 20–24

```
22 Вызывает check(ModeManager)
23 Возвращает ModeManager->GetCameraTarget(OutTarget)
```

<a id="sym-1069392"></a>

## UPersonaEditorModeManagerContext::GetOnScreenDebugInfo

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 26 · function

```
void UPersonaEditorModeManagerContext::GetOnScreenDebugInfo(TArray<FText> & OutDebugText) const
```

AST · строки 26–30

```
28 Вызывает check(ModeManager)
29 Возвращает ModeManager->GetOnScreenDebugInfo(OutDebugText)
```

<a id="sym-1069393"></a>

## UPersonaEditorModeManagerContext::SetFocusInViewport

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 32 · function

```
void UPersonaEditorModeManagerContext::SetFocusInViewport()
```

AST · строки 32–62

```
34 Объявляет — const IPersonaEditorModeManager* PersonaEditorModeManager = GetPersonaEditorModeManager();
35 Если (!PersonaEditorModeManager)
37   Завершает вызов без значения
40 Объявляет — const FEditorViewportClient* ViewportClient = PersonaEditorModeManager->GetHoveredViewportClient();
41 Если (!ViewportClient)
43   Записывает в ViewportClient значение PersonaEditorModeManager->GetFocusedViewportClient()
45 Если (!ViewportClient)
47   Завершает вызов без значения
50 Объявляет — const TWeakPtr<SViewport> ViewportWidget = ViewportClient->GetEditorViewportWidget()->GetSceneViewport()->GetViewportWidget();
51 Если (!ViewportWidget.IsValid())
53   Завершает вызов без значения
57 Объявляет — TSharedPtr<SWidget> ViewportContents = ViewportWidget.Pin()->GetContent();
58 Вызывает FSlateApplication::Get().ForEachUser([&ViewportContents](FSlateUser& User) { User.SetFocus(ViewportContents.ToSharedRef()); })
```

<a id="sym-1069394"></a>

## UPersonaEditorModeManagerContext::SetFocusInViewport::__anon784c5e850102

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 59 · function

```
UPersonaEditorModeManagerContext::SetFocusInViewport::__anon784c5e850102(FSlateUser& User)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&ViewportContents]
60 Вызывает User.SetFocus(ViewportContents.ToSharedRef())
```

<a id="sym-1069395"></a>

## IPersonaEditorModeManager::IPersonaEditorModeManager

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 64 · function

```
IPersonaEditorModeManager::IPersonaEditorModeManager()
```

AST · строки 64–76

```
66 Объявляет — UModeManagerInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext();
67 Объявляет — UContextObjectStore* ContextObjectStore = ToolsContext->ContextObjectStore;
68 Вызывает ContextObjectStore->AddContextObject(PersonaModeManagerContext.Get())
70 Записывает в SelectionSet значение NewObject<UTypedElementSelectionSet>(GetTransientPackage(), NAME_None, RF_Transactional)
73 Вызывает ActorSet->SetElementSelectionSet(SelectionSet)
74 Вызывает ComponentSet->SetElementSelectionSet(SelectionSet)
75 Вызывает ObjectSet->SetElementSelectionSet(SelectionSet)
```

<a id="sym-1069396"></a>

## IPersonaEditorModeManager::~IPersonaEditorModeManager

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 78 · function

```
IPersonaEditorModeManager::~IPersonaEditorModeManager()
```

AST · строки 78–82

```
80 Объявляет — UContextObjectStore* ContextObjectStore = GetInteractiveToolsContext()->ContextObjectStore;
81 Вызывает ContextObjectStore->RemoveContextObject(PersonaModeManagerContext.Get())
```

<a id="sym-1069397"></a>

## IPersonaEditorModeManager::AddReferencedObjects

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 84 · function

```
void IPersonaEditorModeManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 84–89

```
86 Вызывает FAssetEditorModeManager::AddReferencedObjects(Collector)
87 Вызывает Collector.AddReferencedObject(PersonaModeManagerContext)
88 Вызывает Collector.AddReferencedObject(SelectionSet)
```

<a id="sym-1069398"></a>

## IPersonaEditorModeManager::GetEditorSelectionSet

Source/Editor/Persona/Private/IPersonaEditorModeManager.cpp, строка 91 · function

```
UTypedElementSelectionSet * IPersonaEditorModeManager::GetEditorSelectionSet() const
```

Возвращает результат SelectionSet.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает SelectionSet.Get()
```

<a id="sym-1069399"></a>

## IPoseWatchManager::Refresh

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 25 · prototype

```
void IPoseWatchManager::Refresh()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069400"></a>

## IPoseWatchManager::FullRefresh

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 28 · prototype

```
void IPoseWatchManager::FullRefresh()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069401"></a>

## IPoseWatchManager::GetFilterHighlightText

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 31 · prototype

```
TAttribute<FText> IPoseWatchManager::GetFilterHighlightText() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069402"></a>

## IPoseWatchManager::GetTree

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 34 · prototype

```
const STreeView<FPoseWatchManagerTreeItemPtr> & IPoseWatchManager::GetTree() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069403"></a>

## IPoseWatchManager::SetKeyboardFocus

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 37 · prototype

```
void IPoseWatchManager::SetKeyboardFocus()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069404"></a>

## IPoseWatchManager::GetColumnSortMode

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 40 · prototype

```
EColumnSortMode::Type IPoseWatchManager::GetColumnSortMode(const FName ColumnId) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069405"></a>

## IPoseWatchManager::GetTypeSortPriority

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 42 · prototype

```
uint32 IPoseWatchManager::GetTypeSortPriority(const IPoseWatchManagerTreeItem & Item) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069406"></a>

## IPoseWatchManager::RequestSort

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 45 · prototype

```
void IPoseWatchManager::RequestSort()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069407"></a>

## IPoseWatchManager::Rename_Execute

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 48 · prototype

```
void IPoseWatchManager::Rename_Execute()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069408"></a>

## IPoseWatchManager::SetSelection

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 51 · prototype

```
void IPoseWatchManager::SetSelection(const TFunctionRef<bool (IPoseWatchManagerTreeItem &)> Selector)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069409"></a>

## IPoseWatchManager::GetMode

Source/Editor/Persona/Private/IPoseWatchManager.h, строка 56 · function

```
const TSharedPtr<FPoseWatchManagerDefaultMode> IPoseWatchManager::GetMode() const
```

AST · строки 56–56

```
56 Возвращает Mode
```

<a id="sym-1069410"></a>

## IPoseWatchManagerColumn::~IPoseWatchManagerColumn

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 16 · prototype

```
IPoseWatchManagerColumn::~IPoseWatchManagerColumn()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1069411"></a>

## IPoseWatchManagerColumn::GetColumnID

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 18 · prototype

```
FName IPoseWatchManagerColumn::GetColumnID()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069412"></a>

## IPoseWatchManagerColumn::ConstructHeaderRowColumn

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 20 · prototype

```
SHeaderRow::FColumn::FArguments IPoseWatchManagerColumn::ConstructHeaderRowColumn()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069413"></a>

## IPoseWatchManagerColumn::ConstructRowWidget

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 22 · prototype

```
const TSharedRef<SWidget> IPoseWatchManagerColumn::ConstructRowWidget(FPoseWatchManagerTreeItemRef TreeItem,const STableRow<FPoseWatchManagerTreeItemPtr> & Row)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069414"></a>

## IPoseWatchManagerColumn::PopulateSearchStrings

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 24 · function

```
void IPoseWatchManagerColumn::PopulateSearchStrings(const IPoseWatchManagerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1069415"></a>

## IPoseWatchManagerColumn::SupportsSorting

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 26 · function

```
bool IPoseWatchManagerColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1069416"></a>

## IPoseWatchManagerColumn::SortItems

Source/Editor/Persona/Private/IPoseWatchManagerColumn.h, строка 28 · function

```
void IPoseWatchManagerColumn::SortItems(TArray<FPoseWatchManagerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1069417"></a>

## IPoseWatchManagerTreeItem::DECLARE_DELEGATE

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 21 · prototype

```
IPoseWatchManagerTreeItem::DECLARE_DELEGATE(FOnRenameRequest)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1069418"></a>

## IPoseWatchManagerTreeItem::IPoseWatchManagerTreeItem

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 26 · function

```
IPoseWatchManagerTreeItem::IPoseWatchManagerTreeItem(EPoseWatchTreeItemType InType)
```

AST · строки 26–26

```
26 Инициализирует — : Parent(nullptr), TreeType(InType)
26 Пустое тело функции.
```

<a id="sym-1069419"></a>

## IPoseWatchManagerTreeItem::~IPoseWatchManagerTreeItem

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 27 · prototype

```
IPoseWatchManagerTreeItem::~IPoseWatchManagerTreeItem()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1069420"></a>

## IPoseWatchManagerTreeItem::GetParent

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 31 · function

```
FPoseWatchManagerTreeItemPtr IPoseWatchManagerTreeItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Parent.Pin()
```

<a id="sym-1069421"></a>

## IPoseWatchManagerTreeItem::IsAssignedFolder

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 37 · prototype

```
bool IPoseWatchManagerTreeItem::IsAssignedFolder() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069422"></a>

## IPoseWatchManagerTreeItem::SetIsVisible

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 40 · prototype

```
void IPoseWatchManagerTreeItem::SetIsVisible(const bool bVisible)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069423"></a>

## IPoseWatchManagerTreeItem::SetIsExpanded

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 43 · function

```
void IPoseWatchManagerTreeItem::SetIsExpanded(const bool bIsExpanded)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1069424"></a>

## IPoseWatchManagerTreeItem::AddChild

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 46 · function

```
void IPoseWatchManagerTreeItem::AddChild(FPoseWatchManagerTreeItemRef Child)
```

AST · строки 46–51

```
48 Вызывает check(!Children.Contains(Child))
49 Записывает в Child->Parent значение AsShared()
50 Вызывает Children.Add(MoveTemp(Child))
```

<a id="sym-1069425"></a>

## IPoseWatchManagerTreeItem::GetChildren

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 54 · function

```
const TSet<TWeakPtr<IPoseWatchManagerTreeItem>> & IPoseWatchManagerTreeItem::GetChildren() const
```

Границы Ctags · строки 54–57

```
56 Возвращает Children
```

<a id="sym-1069426"></a>

## IPoseWatchManagerTreeItem::CastTo

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 61 · function

```
T * IPoseWatchManagerTreeItem::CastTo()
```

AST · строки 61–64

```
63 Возвращает TreeType == T::Type ? StaticCast<T*>(this) : nullptr
```

<a id="sym-1069427"></a>

## IPoseWatchManagerTreeItem::CastTo

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 67 · function

```
const T * IPoseWatchManagerTreeItem::CastTo() const
```

AST · строки 67–70

```
69 Возвращает TreeType == T::Type ? StaticCast<const T*>(this) : nullptr
```

<a id="sym-1069428"></a>

## IPoseWatchManagerTreeItem::IsA

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 73 · function

```
bool IPoseWatchManagerTreeItem::IsA() const
```

Результат определяет оператор == для левого операнда TreeType и правого операнда T::Type.

AST · строки 73–76

```
75 Возвращает TreeType == T::Type
```

<a id="sym-1069429"></a>

## IPoseWatchManagerTreeItem::IsValid

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 79 · prototype

```
bool IPoseWatchManagerTreeItem::IsValid() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069430"></a>

## IPoseWatchManagerTreeItem::GetID

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 82 · prototype

```
FObjectKey IPoseWatchManagerTreeItem::GetID() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069431"></a>

## IPoseWatchManagerTreeItem::GetDisplayString

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 85 · prototype

```
FString IPoseWatchManagerTreeItem::GetDisplayString() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069432"></a>

## IPoseWatchManagerTreeItem::GenerateLabelWidget

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 88 · function

```
TSharedRef<SWidget> IPoseWatchManagerTreeItem::GenerateLabelWidget(IPoseWatchManager & Outliner,const STableRow<FPoseWatchManagerTreeItemPtr> & InRow)
```

AST · строки 88–88

```
88 Возвращает SNullWidget::NullWidget
```

<a id="sym-1069433"></a>

## IPoseWatchManagerTreeItem::CreateContextMenu

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 91 · prototype

```
TSharedPtr<SWidget> IPoseWatchManagerTreeItem::CreateContextMenu()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069434"></a>

## IPoseWatchManagerTreeItem::GetVisibility

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 94 · prototype

```
bool IPoseWatchManagerTreeItem::GetVisibility() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069435"></a>

## IPoseWatchManagerTreeItem::HasChildren

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 97 · function

```
bool IPoseWatchManagerTreeItem::HasChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1069436"></a>

## IPoseWatchManagerTreeItem::IsExpanded

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 100 · function

```
bool IPoseWatchManagerTreeItem::IsExpanded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1069437"></a>

## IPoseWatchManagerTreeItem::IsEnabled

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 102 · function

```
bool IPoseWatchManagerTreeItem::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1069438"></a>

## IPoseWatchManagerTreeItem::OnRemoved

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 104 · prototype

```
void IPoseWatchManagerTreeItem::OnRemoved()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1069439"></a>

## IPoseWatchManagerTreeItem::GetColor

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 107 · function

```
FColor IPoseWatchManagerTreeItem::GetColor() const
```

Возвращает результат FColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FColor()
```

<a id="sym-1069440"></a>

## IPoseWatchManagerTreeItem::SetColor

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 110 · function

```
void IPoseWatchManagerTreeItem::SetColor(const FColor & InColor)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1069441"></a>

## IPoseWatchManagerTreeItem::ShouldDisplayColorPicker

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 113 · function

```
bool IPoseWatchManagerTreeItem::ShouldDisplayColorPicker() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1069442"></a>

## IPoseWatchManagerTreeItem::CastTo

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 129 · function

```
const IPoseWatchManagerTreeItem * IPoseWatchManagerTreeItem::CastTo() const
```

Возвращает указатель на текущий экземпляр (this).

Границы Ctags · строки 129–132

```
131 Возвращает this
```

<a id="sym-1069443"></a>

## IPoseWatchManagerTreeItem::CastTo

Source/Editor/Persona/Private/IPoseWatchManagerTreeItem.h, строка 134 · function

```
IPoseWatchManagerTreeItem * IPoseWatchManagerTreeItem::CastTo()
```

Возвращает указатель на текущий экземпляр (this).

Границы Ctags · строки 134–137

```
136 Возвращает this
```

<a id="sym-1069444"></a>

## ULODInfoUILayout::ULODInfoUILayout

Source/Editor/Persona/Private/LODInfoUILayout.cpp, строка 11 · function

```
ULODInfoUILayout::ULODInfoUILayout(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в PersonaToolkit значение nullptr
15 Записывает в LODIndex значение INDEX_NONE
```

<a id="sym-1069445"></a>

## ULODInfoUILayout::SetReferenceLODInfo

Source/Editor/Persona/Private/LODInfoUILayout.cpp, строка 18 · function

```
void ULODInfoUILayout::SetReferenceLODInfo(TWeakPtr<IPersonaToolkit> InPersonaToolkit,int32 InLODIndex)
```

AST · строки 18–28

```
20 Вызывает check(InPersonaToolkit.IsValid())
21 Записывает в PersonaToolkit значение InPersonaToolkit
22 Записывает в LODIndex значение InLODIndex
23 Объявляет — USkeletalMesh* SkeletalMesh = PersonaToolkit.Pin()->GetPreviewMesh();
24 Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = SkeletalMesh->GetLODInfo(LODIndex);
25 Вызывает check(SkeletalMeshLODInfo != nullptr)
27 Записывает в LODInfo значение *SkeletalMeshLODInfo
```

<a id="sym-1069446"></a>

## ULODInfoUILayout::RefreshReferenceLODInfo

Source/Editor/Persona/Private/LODInfoUILayout.cpp, строка 30 · function

```
void ULODInfoUILayout::RefreshReferenceLODInfo()
```

AST · строки 30–47

```
34 Если (PersonaToolkit.IsValid())
36   Если (USkeletalMesh* SkeletalMesh = PersonaToolkit.Pin()->GetPreviewMesh())
40     Если (const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = SkeletalMesh->GetLODInfo(LODIndex))
43       Записывает в LODInfo значение *SkeletalMeshLODInfo
```

<a id="sym-1069447"></a>

## ULODInfoUILayout::PostEditChangeProperty

Source/Editor/Persona/Private/LODInfoUILayout.cpp, строка 49 · function

```
void ULODInfoUILayout::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 49–64

```
51 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
53 Если ((PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) == 0)
55   Объявляет — USkeletalMesh* SkeletalMesh = PersonaToolkit.Pin()->GetPreviewMesh();
56   Объявляет — FSkeletalMeshLODInfo* SkeletalMeshLODInfo = SkeletalMesh->GetLODInfo(LODIndex);
57   Вызывает check(SkeletalMeshLODInfo != nullptr)
58   Вызывает SkeletalMesh->Modify()
59   Объявляет — const FGuid OldBuildGuid = SkeletalMeshLODInfo->BuildGUID;
60   Записывает в *SkeletalMeshLODInfo значение LODInfo
61   Записывает в SkeletalMeshLODInfo->BuildGUID значение OldBuildGuid
62   Объявляет — FScopedSkeletalMeshPostEditChange ScopeSkeletalmeshPostEdit(SkeletalMesh);
```

<a id="sym-1069448"></a>

## ULODInfoUILayout::SetReferenceLODInfo

Source/Editor/Persona/Private/LODInfoUILayout.h, строка 23 · prototype

```
void ULODInfoUILayout::SetReferenceLODInfo(TWeakPtr<IPersonaToolkit> InPersonaToolkit,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069445)

<a id="sym-1069449"></a>

## ULODInfoUILayout::RefreshReferenceLODInfo

Source/Editor/Persona/Private/LODInfoUILayout.h, строка 24 · prototype

```
void ULODInfoUILayout::RefreshReferenceLODInfo()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069446)

<a id="sym-1069450"></a>

## ULODInfoUILayout::GetPersonaToolkit

Source/Editor/Persona/Private/LODInfoUILayout.h, строка 26 · function

```
TSharedPtr<IPersonaToolkit> ULODInfoUILayout::GetPersonaToolkit() const
```

AST · строки 26–30

```
28 Вызывает check(PersonaToolkit.IsValid())
29 Возвращает PersonaToolkit.Pin()
```

<a id="sym-1069451"></a>

## ULODInfoUILayout::GetLODIndex

Source/Editor/Persona/Private/LODInfoUILayout.h, строка 32 · function

```
int32 ULODInfoUILayout::GetLODIndex() const
```

AST · строки 32–32

```
32 Возвращает LODIndex
```

<a id="sym-1069452"></a>

## ULODInfoUILayout::PostEditChangeProperty

Source/Editor/Persona/Private/LODInfoUILayout.h, строка 34 · prototype

```
void ULODInfoUILayout::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069447)

<a id="sym-1069453"></a>

## FPersonaAssetEditorToolkit::CreateEditorModeManager

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 14 · function

```
void FPersonaAssetEditorToolkit::CreateEditorModeManager()
```

AST · строки 14–26

```
16 Записывает в EditorModeManager значение MakeShareable(FModuleManager::LoadModuleChecked<FPersonaModule>("Persona").CreatePersonaEditorModeManager())
20 Вызывает GetEditorModeManager().OnEditorModeIDChanged().AddSP(this, &FPersonaAssetEditorToolkit::OnEditorModeIdChanged)
22 Если (UTypedElementSelectionSet* SelectionSet = GetEditorModeManager().GetEditorSelectionSet())
24   Записывает в SelectionSetChangedHandle значение SelectionSet->OnChanged().AddSP(this, &FPersonaAssetEditorToolkit::OnSelectionSetChanged)
```

<a id="sym-1069454"></a>

## FPersonaAssetEditorToolkit::OnClose

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 28 · function

```
void FPersonaAssetEditorToolkit::OnClose()
```

AST · строки 28–40

```
30 Если (SelectionSetChangedHandle.IsValid())
32   Если (UTypedElementSelectionSet* SelectionSet = GetEditorModeManager().GetEditorSelectionSet())
34     Вызывает SelectionSet->OnChanged().Remove(SelectionSetChangedHandle)
36   Вызывает SelectionSetChangedHandle.Reset()
39 Вызывает FWorkflowCentricApplication::OnClose()
```

<a id="sym-1069455"></a>

## FPersonaAssetEditorToolkit::OnSelectionSetChanged

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 42 · function

```
void FPersonaAssetEditorToolkit::OnSelectionSetChanged(const UTypedElementSelectionSet * InSelectionSet)
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-1069456"></a>

## FPersonaAssetEditorToolkit::OnToolkitHostingStarted

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 47 · function

```
void FPersonaAssetEditorToolkit::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 47–54

```
49 Если (ensure(!HostedToolkit.IsValid()))
51   Записывает в HostedToolkit значение Toolkit
52   Вызывает OnAttachToolkit.Broadcast(Toolkit)
```

<a id="sym-1069457"></a>

## FPersonaAssetEditorToolkit::OnToolkitHostingFinished

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 56 · function

```
void FPersonaAssetEditorToolkit::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 56–63

```
58 Если (ensure(Toolkit == HostedToolkit))
60   Вызывает HostedToolkit.Reset()
61   Вызывает OnDetachToolkit.Broadcast(Toolkit)
```

<a id="sym-1069458"></a>

## FPersonaAssetEditorToolkit::OnEditorModeIdChanged

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 65 · function

```
void FPersonaAssetEditorToolkit::OnEditorModeIdChanged(const FEditorModeID & ModeChangedID,bool bIsEnteringMode)
```

AST · строки 65–87

```
67 Если (GetEditorModeManager().IsDefaultMode(ModeChangedID))
69   Завершает вызов без значения
72 Если (bIsEnteringMode)
74   Если (HostedToolkit.IsValid())
76     Вызывает TabManager->TryInvokeTab(FPersonaTabs::ToolboxID)
79 Иначе
81   Объявляет — const TSharedPtr<SDockTab> ToolboxTab = TabManager->FindExistingLiveTab(FPersonaTabs::ToolboxID);
82   Если (ToolboxTab.IsValid())
84     Вызывает ToolboxTab->RequestCloseTab()
```

<a id="sym-1069459"></a>

## FPersonaAssetEditorToolkit::RouteTreeSelectionToModeManager

Source/Editor/Persona/Private/PersonaAssetEditorToolkit.cpp, строка 89 · function

```
void FPersonaAssetEditorToolkit::RouteTreeSelectionToModeManager(const TConstArrayView<TSharedPtr<ISkeletonTreeItem>> & InItems)
```

AST · строки 89–123

```
94 Объявляет — UTypedElementSelectionSet* SelectionSet = GetEditorModeManager().GetEditorSelectionSet();
95 Если (!SelectionSet)
97   Завершает вызов без значения
100 Объявляет — FTypedElementSelectionOptions SelectionOptions;
101 Вызывает SelectionOptions.SetAllowLegacyNotifications(false)
104 Перебор — for (const FTypedElementHandle& Handle : RoutedSelectionHandles)
106   Вызывает SelectionSet->DeselectElement(Handle, SelectionOptions)
109 Вызывает RoutedSelectionHandles.Reset()
111 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : InItems)
113   Если (const UObject* Object = Item->GetObject())
115     Объявляет — FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorObjectElementHandle(Object);
116     Если (ElementHandle.IsSet())
118       Вызывает SelectionSet->SelectElement(ElementHandle, SelectionOptions)
119       Вызывает RoutedSelectionHandles.Add(ElementHandle)
```

<a id="sym-1069460"></a>

## FPersonaAssetFamily::FPersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 18 · function

```
FPersonaAssetFamily::FPersonaAssetFamily(const UObject * InFromObject)
```

AST · строки 18–114

```
20 Цикл — for (TObjectIterator<UAnimationEditorsAssetFamilyExtension> ExtensionIterator(RF_NoFlags); ExtensionIterator; ++ExtensionIterator)
22   Если (ExtensionIterator->GetClass() == UAnimationEditorsAssetFamilyExtension::StaticClass())
24     Переходит к следующей итерации — continue;
26   Объявляет — FExtenderObjects& Extender = Extenders.AddDefaulted_GetRef();
27   Записывает в Extender.Extension значение *ExtensionIterator
28   Записывает в Extender.Asset значение nullptr
33 Объявляет — TMap<FName, TArray<FName>> Graph;
34 Объявляет — TMap<FName, int32> InDegree;
35 Объявляет — TMap<FName, FExtenderObjects*> ExtenderMap;
37 Перебор — for (FExtenderObjects& Extender : Extenders)
39   Объявляет — const FName AssetClassName = Extender.Extension->GetAssetClass()->GetFName();
40   Вызывает ExtenderMap.Add(AssetClassName, &Extender)
41   Вызывает InDegree.Add(AssetClassName, 0)
42   Вызывает Graph.Add(AssetClassName, TArray<FName>())
45 Перебор — for (FExtenderObjects& Extender : Extenders)
47   Объявляет — const FName AssetClassName = Extender.Extension->GetAssetClass()->GetFName();
49   Объявляет — FName BeforeName = NAME_None;
50   Объявляет — FName AfterName = NAME_None;
51   Вызывает Extender.Extension->GetPosition(BeforeName, AfterName)
53   Если (BeforeName != NAME_None && Graph.Contains(AssetClassName) && InDegree.Contains(BeforeName))
55     Вызывает Graph[AssetClassName].Add(BeforeName)
56     Операция — ++InDegree[BeforeName]
58   Если (AfterName != NAME_None && Graph.Contains(AfterName) && InDegree.Contains(AssetClassName))
60     Вызывает Graph[AfterName].Add(AssetClassName)
61     Операция — ++InDegree[AssetClassName]
65 Объявляет — TQueue<FName> Queue;
66 Перебор — for (const auto& [ClassName, Degree] : InDegree)
68   Если (Degree == 0)
70     Вызывает Queue.Enqueue(ClassName)
74 Объявляет — TArray<FExtenderObjects> SortedExtenders;
76 Цикл с условием — while (!Queue.IsEmpty())
78   Объявляет — FName Current = NAME_None;
79   Вызывает Queue.Dequeue(Current)
81   Вызывает SortedExtenders.Add(*ExtenderMap[Current])
83   Перебор — for (const auto& Neighbour : Graph[Current])
85     Операция — --InDegree[Neighbour]
86     Если (InDegree[Neighbour] == 0)
88       Вызывает Queue.Enqueue(Neighbour)
93 Если (SortedExtenders.Num() != Extenders.Num())
95   Вызывает UE_LOGF(LogAnimation, Warning, "Unable to sort animation editor extenders")
97 Иначе
99   Записывает в Extenders значение SortedExtenders
103 Если (InFromObject)
105   Перебор — for (FExtenderObjects& Extender : Extenders)
107     Если (InFromObject->IsA(Extender.Extension->GetAssetClass()))
109       Записывает в Extender.Asset значение InFromObject
110       Вызывает Extender.Extension->FindCounterpartAssets(InFromObject, *this)
```

<a id="sym-1069461"></a>

## FPersonaAssetFamily::FPersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 116 · function

```
FPersonaAssetFamily::FPersonaAssetFamily(const UObject * InFromObject,const TSharedRef<FPersonaAssetFamily> InFromFamily)
```

AST · строки 116–130

```
117 Инициализирует — : Extenders(InFromFamily->Extenders)
119 Если (InFromObject)
121   Перебор — for (FExtenderObjects& Extender : Extenders)
123     Если (InFromObject->IsA(Extender.Extension->GetAssetClass()))
125       Записывает в Extender.Asset значение InFromObject
126       Вызывает Extender.Extension->FindCounterpartAssets(InFromObject, *this)
```

<a id="sym-1069462"></a>

## FPersonaAssetFamily::Initialize

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 132 · function

```
void FPersonaAssetFamily::Initialize()
```

AST · строки 132–135

```
134 Вызывает GetMutableDefault<UPersonaOptions>()->RegisterOnUpdateSettings(UPersonaOptions::FOnUpdateSettingsMulticaster::FDelegate::CreateSP(this, &FPersonaAssetFamily::OnSettingsChange))
```

<a id="sym-1069463"></a>

## FPersonaAssetFamily::GetAssetTypes

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 137 · function

```
void FPersonaAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

AST · строки 137–145

```
139 Вызывает OutAssetTypes.Reset()
141 Перебор — for (const FExtenderObjects& Extender : Extenders)
143   Вызывает OutAssetTypes.Add(Extender.Extension->GetAssetClass())
```

<a id="sym-1069464"></a>

## FindAssets

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 148 · function

```
void FindAssets(const USkeleton * InSkeleton,TArray<FAssetData> & OutAssetData,FName SkeletonTag)
```

AST · строки 148–156

```
150 Если (!InSkeleton)
152   Завершает вызов без значения
155 Вызывает InSkeleton->GetCompatibleAssets(AssetType::StaticClass(), *SkeletonTag.ToString(), OutAssetData)
```

<a id="sym-1069465"></a>

## FPersonaAssetFamily::FindAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 158 · function

```
FAssetData FPersonaAssetFamily::FindAssetOfType(UClass * InAssetClass) const
```

AST · строки 158–178

```
160 Если (const FExtenderObjects* const Extender = GetExtensionForClass(InAssetClass))
162   Если (Extender->Asset.IsValid())
164     Возвращает FAssetData(Extender->Asset.Get())
166   Иначе
168     Объявляет — TArray<FAssetData> Assets;
169     Вызывает Extender->Extension->FindAssetsOfType(Assets, *this)
171     Если (Assets.Num() > 0)
173       Возвращает Assets[0]
177 Возвращает FAssetData()
```

<a id="sym-1069466"></a>

## FPersonaAssetFamily::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 180 · function

```
void FPersonaAssetFamily::FindAssetsOfType(UClass * InAssetClass,TArray<FAssetData> & OutAssets) const
```

AST · строки 180–186

```
182 Если (const FExtenderObjects* const Extender = GetExtensionForClass(InAssetClass))
184   Вызывает Extender->Extension->FindAssetsOfType(OutAssets, *this)
```

<a id="sym-1069467"></a>

## FPersonaAssetFamily::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 188 · function

```
FText FPersonaAssetFamily::GetAssetTypeDisplayName(UClass * InAssetClass) const
```

AST · строки 188–195

```
190 Если (const FExtenderObjects* const Extender = GetExtensionForClass(InAssetClass))
192   Возвращает Extender->Extension->GetAssetTypeDisplayName()
194 Возвращает FText()
```

<a id="sym-1069468"></a>

## FPersonaAssetFamily::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 197 · function

```
const FSlateBrush * FPersonaAssetFamily::GetAssetTypeDisplayIcon(UClass * InAssetClass) const
```

AST · строки 197–204

```
199 Если (const FExtenderObjects* const Extender = GetExtensionForClass(InAssetClass))
201   Возвращает Extender->Extension->GetAssetTypeDisplayIcon()
203 Возвращает nullptr
```

<a id="sym-1069469"></a>

## FPersonaAssetFamily::GetAssetTypeDisplayTint

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 206 · function

```
FSlateColor FPersonaAssetFamily::GetAssetTypeDisplayTint(UClass * InAssetClass) const
```

AST · строки 206–223

```
208 Объявляет — static const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
210 Если (InAssetClass)
212   Если (const FExtenderObjects* const Extender = GetExtensionForClass(InAssetClass))
214     Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(Extender->Extension->GetAssetClass());
215     Если (AssetTypeActions.IsValid())
217       Возвращает AssetTypeActions.Pin()->GetTypeColor()
222 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1069470"></a>

## FPersonaAssetFamily::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 225 · function

```
bool FPersonaAssetFamily::IsAssetCompatible(const FAssetData & InAssetData) const
```

AST · строки 225–235

```
227 Объявляет — UClass* Class = InAssetData.GetClass();
229 Если (const FExtenderObjects* const Extender = GetExtensionForClass(Class))
231   Возвращает Extender->Extension->IsAssetCompatible(InAssetData, *this)
234 Возвращает false
```

<a id="sym-1069471"></a>

## FPersonaAssetFamily::GetAssetFamilyClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 237 · function

```
UClass * FPersonaAssetFamily::GetAssetFamilyClass(UClass * InClass) const
```

AST · строки 237–244

```
239 Если (const FExtenderObjects* const Extender = GetExtensionForClass(InClass))
241   Возвращает Extender->Extension->GetAssetClass()
243 Возвращает nullptr
```

<a id="sym-1069472"></a>

## FPersonaAssetFamily::RecordAssetOpened

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 246 · function

```
void FPersonaAssetFamily::RecordAssetOpened(const FAssetData & InAssetData)
```

AST · строки 246–261

```
248 Если (IsAssetCompatible(InAssetData))
250   Объявляет — UClass* Class = InAssetData.GetClass();
251   Если (Class)
253     Если (FExtenderObjects* Extender = GetExtensionForClass(Class))
255       Записывает в Extender->Asset значение InAssetData.GetAsset()
259   Вызывает OnAssetOpened.Broadcast(InAssetData.GetAsset())
```

<a id="sym-1069473"></a>

## FPersonaAssetFamily::IsAssetTypeInFamily

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 263 · function

```
bool FPersonaAssetFamily::IsAssetTypeInFamily(const TObjectPtr<UClass> InClass) const
```

AST · строки 263–266

```
265 Возвращает GetExtensionForClass(InClass) != nullptr
```

<a id="sym-1069474"></a>

## FPersonaAssetFamily::GetAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 268 · function

```
TWeakObjectPtr<const UObject> FPersonaAssetFamily::GetAssetOfType(const TObjectPtr<UClass> InClass) const
```

AST · строки 268–275

```
270 Если (const FExtenderObjects* const Extender = GetExtensionForClass(InClass))
272   Возвращает Extender->Asset
274 Возвращает nullptr
```

<a id="sym-1069475"></a>

## FPersonaAssetFamily::SetAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 277 · function

```
bool FPersonaAssetFamily::SetAssetOfType(const TObjectPtr<UClass> InClass,TWeakObjectPtr<const UObject> InObject)
```

AST · строки 277–286

```
279 Если (FExtenderObjects* Extender = GetExtensionForClass(InClass))
281   Записывает в Extender->Asset значение InObject
282   Возвращает true
285 Возвращает false
```

<a id="sym-1069476"></a>

## FPersonaAssetFamily::AddReferencedObjects

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 288 · function

```
void FPersonaAssetFamily::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 288–294

```
290 Перебор — for (FExtenderObjects& Extender : Extenders)
292   Вызывает Collector.AddReferencedObject(Extender.Extension)
```

<a id="sym-1069477"></a>

## FPersonaAssetFamily::GetReferencerName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 296 · function

```
FString FPersonaAssetFamily::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPersonaAssetFamily". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает TEXT("FPersonaAssetFamily")
```

<a id="sym-1069478"></a>

## FPersonaAssetFamily::OnSettingsChange

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 301 · function

```
void FPersonaAssetFamily::OnSettingsChange(const UPersonaOptions * InOptions,EPropertyChangeType::Type InChangeType)
```

Передаёт управление OnAssetFamilyChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает OnAssetFamilyChanged.Broadcast()
```

<a id="sym-1069479"></a>

## FPersonaAssetFamily::GetExtensionForClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 306 · function

```
FPersonaAssetFamily::FExtenderObjects * FPersonaAssetFamily::GetExtensionForClass(const TObjectPtr<const UClass> InClass)
```

AST · строки 306–319

```
308 Если (InClass)
310   Перебор — for (FExtenderObjects& Extender : Extenders)
312     Если (InClass->IsChildOf(Extender.Extension->GetAssetClass()))
314       Возвращает &Extender
318 Возвращает nullptr
```

<a id="sym-1069480"></a>

## FPersonaAssetFamily::GetExtensionForClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 321 · function

```
const FPersonaAssetFamily::FExtenderObjects * const FPersonaAssetFamily::GetExtensionForClass(const TObjectPtr<const UClass> InClass) const
```

AST · строки 321–334

```
323 Если (InClass)
325   Перебор — for (const FExtenderObjects& Extender : Extenders)
327     Если (InClass->IsChildOf(Extender.Extension->GetAssetClass()))
329       Возвращает &Extender
333 Возвращает nullptr
```

<a id="sym-1069481"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 338 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetClass() const
```

Возвращает результат USkeleton::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает USkeleton::StaticClass()
```

<a id="sym-1069482"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 343 · function

```
FText UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SkeletonAssetDisplayName", "Skeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает LOCTEXT("SkeletonAssetDisplayName", "Skeleton")
```

<a id="sym-1069483"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 348 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayIcon() const
```

AST · строки 348–351

```
350 Возвращает FAppStyle::Get().GetBrush("Persona.AssetClass.Skeleton")
```

<a id="sym-1069484"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 353 · function

```
void UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 353–359

```
355 Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
357   Вызывает SkeletonAsset->GetCompatibleSkeletonAssets(OutAssets)
```

<a id="sym-1069485"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 361 · function

```
bool UAnimationEditorsAssetFamilyExtension_SkeletonAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 361–368

```
363 Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
365   Возвращает SkeletonAsset.Get()->IsCompatibleForEditor(InAssetData)
367 Возвращает false
```

<a id="sym-1069486"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 370 · function

```
void UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

AST · строки 370–375

```
372 Объявляет — const USkeleton* SkeletonAsset = CastChecked<const USkeleton>(InAsset);
374 Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(SkeletonAsset->GetPreviewMesh())
```

<a id="sym-1069487"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 377 · function

```
void UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

AST · строки 377–381

```
379 Записывает в OutBeforeClass значение NAME_None
380 Записывает в OutAfterClass значение NAME_None
```

<a id="sym-1069488"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 385 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetClass() const
```

Возвращает результат USkeletalMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает USkeletalMesh::StaticClass()
```

<a id="sym-1069489"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 390 · function

```
FText UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SkeletalMeshAssetDisplayName", "Skeletal Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает LOCTEXT("SkeletalMeshAssetDisplayName", "Skeletal Mesh")
```

<a id="sym-1069490"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 395 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayIcon() const
```

AST · строки 395–398

```
397 Возвращает FAppStyle::Get().GetBrush("Persona.AssetClass.SkeletalMesh")
```

<a id="sym-1069491"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 400 · function

```
void UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 400–406

```
402 Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
404   Вызывает FindAssets<USkeletalMesh>(SkeletonAsset.Get(), OutAssets, "Skeleton")
```

<a id="sym-1069492"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 408 · function

```
bool UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 408–420

```
410 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag("Skeleton");
412 Если (Result.IsSet())
414   Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
416     Возвращает SkeletonAsset->IsCompatibleForEditor(Result.GetValue())
419 Возвращает false
```

<a id="sym-1069493"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 422 · function

```
void UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

AST · строки 422–428

```
424 Объявляет — const USkeletalMesh* SkeletalMesh = CastChecked<const USkeletalMesh>(InAsset);
426 Вызывает AssetFamilyInterface.SetAssetOfType<USkeleton>(SkeletalMesh->GetSkeleton())
```

<a id="sym-1069494"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 430 · function

```
void UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

AST · строки 430–434

```
432 Записывает в OutBeforeClass значение NAME_None
433 Записывает в OutAfterClass значение USkeleton::StaticClass()->GetFName()
```

<a id="sym-1069495"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 438 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetClass() const
```

Возвращает результат UAnimationAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает UAnimationAsset::StaticClass()
```

<a id="sym-1069496"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 443 · function

```
FText UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimationAssetDisplayName", "Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает LOCTEXT("AnimationAssetDisplayName", "Animation")
```

<a id="sym-1069497"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 448 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayIcon() const
```

AST · строки 448–451

```
450 Возвращает FAppStyle::Get().GetBrush("Persona.AssetClass.Animation")
```

<a id="sym-1069498"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 453 · function

```
void UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 453–459

```
455 Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
457   Вызывает FindAssets<UAnimationAsset>(SkeletonAsset, OutAssets, "Skeleton")
```

<a id="sym-1069499"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 461 · function

```
bool UAnimationEditorsAssetFamilyExtension_AnimationAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 461–474

```
463 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag("Skeleton");
465 Если (Result.IsSet())
467   Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
469     Возвращает SkeletonAsset->IsCompatibleForEditor(Result.GetValue())
473 Возвращает false
```

<a id="sym-1069500"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 476 · function

```
void UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

AST · строки 476–493

```
478 Объявляет — const UAnimationAsset* AnimationAsset = CastChecked<const UAnimationAsset>(InAsset);
480 Вызывает AssetFamilyInterface.SetAssetOfType<USkeleton>(AnimationAsset->GetSkeleton())
482 Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(AnimationAsset->GetPreviewMesh())
484 Если (AssetFamilyInterface.IsAssetTypeInFamilyAndUnassigned<USkeletalMesh>())
486   Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(AnimationAsset->GetSkeleton()->GetPreviewMesh())
489 Если (AssetFamilyInterface.IsAssetTypeInFamilyAndUnassigned<USkeletalMesh>())
491   Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(AnimationAsset->GetSkeleton()->FindCompatibleMesh())
```

<a id="sym-1069501"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 495 · function

```
void UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

AST · строки 495–499

```
497 Записывает в OutBeforeClass значение NAME_None
498 Записывает в OutAfterClass значение USkeletalMesh::StaticClass()->GetFName()
498 Операция — ;
```

<a id="sym-1069502"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 503 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetClass() const
```

Возвращает результат UAnimBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает UAnimBlueprint::StaticClass()
```

<a id="sym-1069503"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 508 · function

```
FText UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimBlueprintAssetDisplayName", "Animation Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает LOCTEXT("AnimBlueprintAssetDisplayName", "Animation Blueprint")
```

<a id="sym-1069504"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 513 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayIcon() const
```

AST · строки 513–516

```
515 Возвращает FAppStyle::Get().GetBrush("Persona.AssetClass.Blueprint")
```

<a id="sym-1069505"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 518 · function

```
void UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 518–524

```
520 Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
522   Вызывает FindAssets<UAnimBlueprint>(SkeletonAsset, OutAssets, "TargetSkeleton")
```

<a id="sym-1069506"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 526 · function

```
bool UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 526–539

```
528 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag("TargetSkeleton");
530 Если (Result.IsSet())
532   Если (TObjectPtr<const USkeleton> SkeletonAsset = AssetFamilyInterface.GetAssetOfType<USkeleton>())
534     Возвращает SkeletonAsset->IsCompatibleForEditor(Result.GetValue())
538 Возвращает false
```

<a id="sym-1069507"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 541 · function

```
void UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

AST · строки 541–560

```
543 Объявляет — const UAnimBlueprint* AnimBlueprint = CastChecked<const UAnimBlueprint>(InAsset);
545 Вызывает AssetFamilyInterface.SetAssetOfType<USkeleton>(AnimBlueprint->TargetSkeleton)
547 Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(AnimBlueprint->GetPreviewMesh())
549 Вызывает check(AnimBlueprint->BlueprintType == BPTYPE_Interface || AnimBlueprint->bIsTemplate || AnimBlueprint->TargetSkeleton != nullptr)
551 Если (AssetFamilyInterface.IsAssetTypeInFamilyAndUnassigned<USkeletalMesh>() && AnimBlueprint->TargetSkeleton)
553   Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(AnimBlueprint->TargetSkeleton->GetPreviewMesh())
556 Если (AssetFamilyInterface.IsAssetTypeInFamilyAndUnassigned<USkeletalMesh>() && AnimBlueprint->TargetSkeleton)
558   Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(AnimBlueprint->TargetSkeleton->FindCompatibleMesh())
```

<a id="sym-1069508"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 562 · function

```
void UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

AST · строки 562–566

```
564 Записывает в OutBeforeClass значение NAME_None
565 Записывает в OutAfterClass значение UAnimationAsset::StaticClass()->GetFName()
565 Операция — ;
```

<a id="sym-1069509"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 570 · function

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetClass() const
```

Возвращает результат UPhysicsAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает UPhysicsAsset::StaticClass()
```

<a id="sym-1069510"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 575 · function

```
FText UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "PhysicsAssetDisplayName", "Physics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает LOCTEXT("PhysicsAssetDisplayName", "Physics")
```

<a id="sym-1069511"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 580 · function

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayIcon() const
```

AST · строки 580–583

```
582 Возвращает FAppStyle::Get().GetBrush("Persona.AssetClass.Physics")
```

<a id="sym-1069512"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 585 · function

```
void UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 585–608

```
587 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
588 Объявляет — FARFilter Filter;
589 Записывает в Filter.bRecursiveClasses значение true
590 Вызывает Filter.ClassPaths.Add(UPhysicsAsset::StaticClass()->GetClassPathName())
593 Если (TObjectPtr<const USkeletalMesh> SkeletalMeshAsset = AssetFamilyInterface.GetAssetOfType<USkeletalMesh>())
595   Вызывает Filter.TagsAndValues.Add(GET_MEMBER_NAME_CHECKED(UPhysicsAsset, PreviewSkeletalMesh), FSoftObjectPath(SkeletalMeshAsset).ToString())
598 Вызывает AssetRegistryModule.Get().GetAssets(Filter, OutAssets)
601 Если (TObjectPtr<const USkeletalMesh> SkeletalMeshAsset = AssetFamilyInterface.GetAssetOfType<USkeletalMesh>())
603   Если (UPhysicsAsset* MeshPhysicsAsset = SkeletalMeshAsset->GetPhysicsAsset())
605     Вызывает OutAssets.AddUnique(FAssetData(MeshPhysicsAsset))
```

<a id="sym-1069513"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 610 · function

```
bool UAnimationEditorsAssetFamilyExtension_PhysicsAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

AST · строки 610–628

```
613 Объявляет — TObjectPtr<const USkeletalMesh> SkeletalMeshAsset = AssetFamilyInterface.GetAssetOfType<USkeletalMesh>();
615 Если (SkeletalMeshAsset && InAssetData.GetSoftObjectPath() == FSoftObjectPath(SkeletalMeshAsset->GetPhysicsAsset()))
617   Возвращает true
621 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag(GET_MEMBER_NAME_CHECKED(UPhysicsAsset, PreviewSkeletalMesh));
622 Если (Result.IsSet() && SkeletalMeshAsset)
624   Возвращает Result.GetValue() == FSoftObjectPath(SkeletalMeshAsset).ToString()
627 Возвращает false
```

<a id="sym-1069514"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 630 · function

```
void UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

AST · строки 630–641

```
632 Объявляет — const UPhysicsAsset* PhysicsAsset = CastChecked<const UPhysicsAsset>(InAsset);
634 Объявляет — TObjectPtr<USkeletalMesh> SkeletalMesh = PhysicsAsset->PreviewSkeletalMesh.LoadSynchronous();
635 Если (SkeletalMesh)
637   Вызывает AssetFamilyInterface.SetAssetOfType<USkeletalMesh>(SkeletalMesh)
639   Вызывает AssetFamilyInterface.SetAssetOfType<USkeleton>(SkeletalMesh->GetSkeleton())
```

<a id="sym-1069515"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.cpp, строка 643 · function

```
void UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

AST · строки 643–647

```
645 Записывает в OutBeforeClass значение NAME_None
646 Записывает в OutAfterClass значение UAnimBlueprint::StaticClass()->GetFName()
646 Операция — ;
```

<a id="sym-1069516"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 27 · prototype

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069481)

Комментарий исходника

```
UAnimationEditorsAssetFamilyExtension
```

<a id="sym-1069517"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 28 · prototype

```
FText UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069482)

<a id="sym-1069518"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 29 · prototype

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetAssetTypeDisplayIcon() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069483)

<a id="sym-1069519"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 30 · prototype

```
void UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069484)

<a id="sym-1069520"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 31 · prototype

```
bool UAnimationEditorsAssetFamilyExtension_SkeletonAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069485)

<a id="sym-1069521"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 32 · prototype

```
void UAnimationEditorsAssetFamilyExtension_SkeletonAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069486)

<a id="sym-1069522"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 33 · prototype

```
void UAnimationEditorsAssetFamilyExtension_SkeletonAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069487)

<a id="sym-1069523"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 43 · prototype

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069488)

Комментарий исходника

```
UAnimationEditorsAssetFamilyExtension
```

<a id="sym-1069524"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 44 · prototype

```
FText UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069489)

<a id="sym-1069525"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 45 · prototype

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetAssetTypeDisplayIcon() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069490)

<a id="sym-1069526"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 46 · prototype

```
void UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069491)

<a id="sym-1069527"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 47 · prototype

```
bool UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069492)

<a id="sym-1069528"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 48 · prototype

```
void UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069493)

<a id="sym-1069529"></a>

## UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 49 · prototype

```
void UAnimationEditorsAssetFamilyExtension_SkeletalMeshAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069494)

<a id="sym-1069530"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 59 · prototype

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069495)

Комментарий исходника

```
UAnimationEditorsAssetFamilyExtension
```

<a id="sym-1069531"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 60 · prototype

```
FText UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069496)

<a id="sym-1069532"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 61 · prototype

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetAssetTypeDisplayIcon() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069497)

<a id="sym-1069533"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 62 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069498)

<a id="sym-1069534"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 63 · prototype

```
bool UAnimationEditorsAssetFamilyExtension_AnimationAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069499)

<a id="sym-1069535"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 64 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AnimationAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069500)

<a id="sym-1069536"></a>

## UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 65 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AnimationAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069501)

<a id="sym-1069537"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 75 · prototype

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069502)

Комментарий исходника

```
UAnimationEditorsAssetFamilyExtension
```

<a id="sym-1069538"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 76 · prototype

```
FText UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069503)

<a id="sym-1069539"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 77 · prototype

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetAssetTypeDisplayIcon() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069504)

<a id="sym-1069540"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 78 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069505)

<a id="sym-1069541"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 79 · prototype

```
bool UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069506)

<a id="sym-1069542"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 80 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069507)

<a id="sym-1069543"></a>

## UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 81 · prototype

```
void UAnimationEditorsAssetFamilyExtension_AnimBlueprintAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069508)

<a id="sym-1069544"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 91 · prototype

```
TObjectPtr<UClass> UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069509)

Комментарий исходника

```
UAnimationEditorsAssetFamilyExtension
```

<a id="sym-1069545"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 92 · prototype

```
FText UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069510)

<a id="sym-1069546"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 93 · prototype

```
const FSlateBrush * UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetAssetTypeDisplayIcon() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069511)

<a id="sym-1069547"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 94 · prototype

```
void UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindAssetsOfType(TArray<FAssetData> & OutAssets,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069512)

<a id="sym-1069548"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 95 · prototype

```
bool UAnimationEditorsAssetFamilyExtension_PhysicsAsset::IsAssetCompatible(const FAssetData & InAssetData,const IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069513)

<a id="sym-1069549"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindCounterpartAssets

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 96 · prototype

```
void UAnimationEditorsAssetFamilyExtension_PhysicsAsset::FindCounterpartAssets(const UObject * InAsset,IAnimationEditorsAssetFamilyInterface & AssetFamilyInterface)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069514)

<a id="sym-1069550"></a>

## UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetPosition

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 97 · prototype

```
void UAnimationEditorsAssetFamilyExtension_PhysicsAsset::GetPosition(FName & OutBeforeClass,FName & OutAfterClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069515)

<a id="sym-1069551"></a>

## FPersonaAssetFamily::FPersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 111 · prototype

```
FPersonaAssetFamily::FPersonaAssetFamily(const UObject * InFromObject)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069460)

<a id="sym-1069552"></a>

## FPersonaAssetFamily::FPersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 112 · prototype

```
FPersonaAssetFamily::FPersonaAssetFamily(const UObject * InFromObject,const TSharedRef<FPersonaAssetFamily> InFromFamily)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069461)

<a id="sym-1069553"></a>

## FPersonaAssetFamily::~FPersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 114 · prototype

```
FPersonaAssetFamily::~FPersonaAssetFamily()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1069554"></a>

## FPersonaAssetFamily::GetAssetTypes

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 117 · prototype

```
void FPersonaAssetFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069463)

Комментарий исходника

```
IAssetFamily interface
```

<a id="sym-1069555"></a>

## FPersonaAssetFamily::FindAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 118 · prototype

```
FAssetData FPersonaAssetFamily::FindAssetOfType(UClass * InAssetClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069465)

<a id="sym-1069556"></a>

## FPersonaAssetFamily::FindAssetsOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 119 · prototype

```
void FPersonaAssetFamily::FindAssetsOfType(UClass * InAssetClass,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069466)

<a id="sym-1069557"></a>

## FPersonaAssetFamily::GetAssetTypeDisplayName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 120 · prototype

```
FText FPersonaAssetFamily::GetAssetTypeDisplayName(UClass * InAssetClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069467)

<a id="sym-1069558"></a>

## FPersonaAssetFamily::GetAssetTypeDisplayIcon

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 121 · prototype

```
const FSlateBrush * FPersonaAssetFamily::GetAssetTypeDisplayIcon(UClass * InAssetClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069468)

<a id="sym-1069559"></a>

## FPersonaAssetFamily::GetAssetTypeDisplayTint

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 122 · prototype

```
FSlateColor FPersonaAssetFamily::GetAssetTypeDisplayTint(UClass * InAssetClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069469)

<a id="sym-1069560"></a>

## FPersonaAssetFamily::IsAssetCompatible

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 123 · prototype

```
bool FPersonaAssetFamily::IsAssetCompatible(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069470)

<a id="sym-1069561"></a>

## FPersonaAssetFamily::GetAssetFamilyClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 124 · prototype

```
UClass * FPersonaAssetFamily::GetAssetFamilyClass(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069471)

<a id="sym-1069562"></a>

## FPersonaAssetFamily::RecordAssetOpened

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 125 · prototype

```
void FPersonaAssetFamily::RecordAssetOpened(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069472)

<a id="sym-1069563"></a>

## FPersonaAssetFamily::DECLARE_DERIVED_EVENT

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 126 · function

```
FPersonaAssetFamily::DECLARE_DERIVED_EVENT(FPersonaAssetFamily,IAssetFamily::FOnAssetOpened,FOnAssetOpened)
```

Границы Ctags · строки 126–127

```
127 Возвращает OnAssetOpened
```

<a id="sym-1069564"></a>

## FPersonaAssetFamily::DECLARE_DERIVED_EVENT

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 128 · function

```
FPersonaAssetFamily::DECLARE_DERIVED_EVENT(FPersonaAssetFamily,IAssetFamily::FOnAssetFamilyChanged,FOnAssetFamilyChanged)
```

Границы Ctags · строки 128–129

```
129 Возвращает OnAssetFamilyChanged
```

<a id="sym-1069565"></a>

## FPersonaAssetFamily::IsAssetTypeInFamily

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 132 · prototype

```
bool FPersonaAssetFamily::IsAssetTypeInFamily(const TObjectPtr<UClass> InClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069473)

Комментарий исходника

```
IAnimationEditorsAssetFamilyInterface
```

<a id="sym-1069566"></a>

## FPersonaAssetFamily::GetAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 133 · prototype

```
TWeakObjectPtr<const UObject> FPersonaAssetFamily::GetAssetOfType(const TObjectPtr<UClass> InClass) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069474)

<a id="sym-1069567"></a>

## FPersonaAssetFamily::SetAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 134 · prototype

```
bool FPersonaAssetFamily::SetAssetOfType(const TObjectPtr<UClass> InClass,TWeakObjectPtr<const UObject> InObject)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069475)

<a id="sym-1069568"></a>

## FPersonaAssetFamily::AddReferencedObjects

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 137 · prototype

```
void FPersonaAssetFamily::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069476)

Комментарий исходника

```
FGCObject
```

<a id="sym-1069569"></a>

## FPersonaAssetFamily::GetReferencerName

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 138 · prototype

```
FString FPersonaAssetFamily::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069477)

<a id="sym-1069570"></a>

## FPersonaAssetFamily::GetAssetOfType

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 141 · function

```
TObjectPtr<const T> FPersonaAssetFamily::GetAssetOfType() const
```

AST · строки 141–144

```
143 Возвращает IAnimationEditorsAssetFamilyInterface::GetAssetOfType<T>()
```

<a id="sym-1069571"></a>

## FPersonaAssetFamily::GetExtensionForClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 147 · prototype

```
FExtenderObjects * FPersonaAssetFamily::GetExtensionForClass(const TObjectPtr<const UClass> InClass)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069479)

<a id="sym-1069572"></a>

## FPersonaAssetFamily::GetExtensionForClass

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 148 · prototype

```
const FExtenderObjects * const FPersonaAssetFamily::GetExtensionForClass(const TObjectPtr<const UClass> InClass) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 265](symbols-1070.md#sym-1069473)

<a id="sym-1069573"></a>

## FPersonaAssetFamily::Initialize

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 151 · prototype

```
void FPersonaAssetFamily::Initialize()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069462)

Комментарий исходника

```
Initialization to avoid shared ptr access in constructor
```

<a id="sym-1069574"></a>

## FPersonaAssetFamily::OnSettingsChange

Source/Editor/Persona/Private/PersonaAssetFamily.h, строка 154 · prototype

```
void FPersonaAssetFamily::OnSettingsChange(const UPersonaOptions * InOptions,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069478)

Комментарий исходника

```
Hande key persona settings changes (e.g. skeleton compatibilty)
```

<a id="sym-1069575"></a>

## FPersonaAssetFamilyManager::Get

Source/Editor/Persona/Private/PersonaAssetFamilyManager.cpp, строка 8 · function

```
FPersonaAssetFamilyManager & FPersonaAssetFamilyManager::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FPersonaAssetFamilyManager TheManager;
11 Возвращает TheManager
```

<a id="sym-1069576"></a>

## FPersonaAssetFamilyManager::CreatePersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamilyManager.cpp, строка 14 · function

```
TSharedRef<IAssetFamily> FPersonaAssetFamilyManager::CreatePersonaAssetFamily(const UObject * InAsset)
```

AST · строки 14–36

```
17 Вызывает AssetFamilies.RemoveAll([](const TWeakPtr<FPersonaAssetFamily>& InAssetFamily) { return !InAssetFamily.IsValid(); })
20 Объявляет — TWeakPtr<FPersonaAssetFamily>* ExistingAssetFamily = nullptr;
21 Объявляет — FAssetData AssetData(InAsset);
22 Перебор — for (TWeakPtr<FPersonaAssetFamily>& AssetFamily : AssetFamilies)
24   Если (AssetFamily.Pin()->IsAssetCompatible(AssetData))
26     Записывает в ExistingAssetFamily значение &AssetFamily
27     Выходит из ближайшего цикла или switch — break;
32 Объявляет — TSharedRef<FPersonaAssetFamily> NewAssetFamily = ExistingAssetFamily != nullptr ? MakeShared<FPersonaAssetFamily>(InAsset, ExistingAssetFamily->Pin().ToSharedRef()) : MakeShared<FPersonaAssetFamily>(InAsset);
33 Вызывает NewAssetFamily->Initialize()
34 Вызывает AssetFamilies.Add(NewAssetFamily)
35 Возвращает NewAssetFamily
```

<a id="sym-1069577"></a>

## FPersonaAssetFamilyManager::CreatePersonaAssetFamily::__anonf8c9de520102

Source/Editor/Persona/Private/PersonaAssetFamilyManager.cpp, строка 17 · function

```
FPersonaAssetFamilyManager::CreatePersonaAssetFamily::__anonf8c9de520102(const TWeakPtr<FPersonaAssetFamily>& InAssetFamily)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает !InAssetFamily.IsValid()
```

<a id="sym-1069578"></a>

## FPersonaAssetFamilyManager::BroadcastAssetFamilyChange

Source/Editor/Persona/Private/PersonaAssetFamilyManager.cpp, строка 38 · function

```
void FPersonaAssetFamilyManager::BroadcastAssetFamilyChange()
```

AST · строки 38–49

```
41 Объявляет — TArray<TWeakPtr<FPersonaAssetFamily>> AssetFamiliesCopy = AssetFamilies;
42 Перебор — for (TWeakPtr<FPersonaAssetFamily>& AssetFamily : AssetFamiliesCopy)
44   Если (TSharedPtr<FPersonaAssetFamily> PinnedAssetFamily = AssetFamily.Pin())
46     Вызывает PinnedAssetFamily->GetOnAssetFamilyChanged().Broadcast()
```

<a id="sym-1069579"></a>

## FPersonaAssetFamilyManager::RecordAssetOpened

Source/Editor/Persona/Private/PersonaAssetFamilyManager.cpp, строка 51 · function

```
void FPersonaAssetFamilyManager::RecordAssetOpened(const FAssetData & InAssetData) const
```

AST · строки 51–63

```
53 Перебор — for (const TWeakPtr<FPersonaAssetFamily>& AssetFamily : AssetFamilies)
55   Если (TSharedPtr<FPersonaAssetFamily> PinnedAssetFamily = AssetFamily.Pin())
57     Если (PinnedAssetFamily->IsAssetCompatible(InAssetData))
59       Вызывает PinnedAssetFamily->RecordAssetOpened(InAssetData)
```

<a id="sym-1069580"></a>

## FPersonaAssetFamilyManager::Get

Source/Editor/Persona/Private/PersonaAssetFamilyManager.h, строка 16 · prototype

```
FPersonaAssetFamilyManager & FPersonaAssetFamilyManager::Get()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069575)

Комментарий исходника

```
Singleton access
```

<a id="sym-1069581"></a>

## FPersonaAssetFamilyManager::CreatePersonaAssetFamily

Source/Editor/Persona/Private/PersonaAssetFamilyManager.h, строка 19 · prototype

```
TSharedRef<IAssetFamily> FPersonaAssetFamilyManager::CreatePersonaAssetFamily(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069576)

Комментарий исходника

```
Create an asset family using the supplied asset
```

<a id="sym-1069582"></a>

## FPersonaAssetFamilyManager::BroadcastAssetFamilyChange

Source/Editor/Persona/Private/PersonaAssetFamilyManager.h, строка 22 · prototype

```
void FPersonaAssetFamilyManager::BroadcastAssetFamilyChange()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069578)

Комментарий исходника

```
All asset families have changed (e.g. universal compatibility)
```

<a id="sym-1069583"></a>

## FPersonaAssetFamilyManager::RecordAssetOpened

Source/Editor/Persona/Private/PersonaAssetFamilyManager.h, строка 25 · prototype

```
void FPersonaAssetFamilyManager::RecordAssetOpened(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069579)

Комментарий исходника

```
Record an asset being opened - forward to all compatible asset families
```

<a id="sym-1069584"></a>

## FPersonaAssetFamilyManager::FPersonaAssetFamilyManager

Source/Editor/Persona/Private/PersonaAssetFamilyManager.h, строка 29 · function

```
FPersonaAssetFamilyManager::FPersonaAssetFamilyManager()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1069585"></a>

## UCachedAnalysisProperties::CopyFrom

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 14 · function

```
void UCachedAnalysisProperties::CopyFrom(const UCachedAnalysisProperties & Other)
```

AST · строки 14–28

```
16 Записывает в LinearFunctionAxis значение Other.LinearFunctionAxis
17 Записывает в EulerFunctionAxis значение Other.EulerFunctionAxis
18 Записывает в BoneSocket1 значение Other.BoneSocket1
19 Записывает в BoneSocket2 значение Other.BoneSocket2
20 Записывает в BoneFacingAxis значение Other.BoneFacingAxis
21 Записывает в BoneRightAxis значение Other.BoneRightAxis
22 Записывает в Space значение Other.Space
23 Записывает в SpaceBoneSocket значение Other.SpaceBoneSocket
24 Записывает в CharacterFacingAxis значение Other.CharacterFacingAxis
25 Записывает в CharacterUpAxis значение Other.CharacterUpAxis
26 Записывает в StartTimeFraction значение Other.StartTimeFraction
27 Записывает в EndTimeFraction значение Other.EndTimeFraction
```

<a id="sym-1069586"></a>

## BlendSpaceAnalysis::GetAxisFromTM

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 31 · function

```
FVector BlendSpaceAnalysis::GetAxisFromTM(const FTransform & TM,EAnalysisLinearAxis Axis)
```

AST · строки 31–43

```
33 Выбор ветви — switch (Axis)
35   Ветка EAnalysisLinearAxis::PlusX
35     Возвращает TM.TransformVectorNoScale(FVector(1, 0, 0))
36   Ветка EAnalysisLinearAxis::PlusY
36     Возвращает TM.TransformVectorNoScale(FVector(0, 1, 0))
37   Ветка EAnalysisLinearAxis::PlusZ
37     Возвращает TM.TransformVectorNoScale(FVector(0, 0, 1))
38   Ветка EAnalysisLinearAxis::MinusX
38     Возвращает TM.TransformVectorNoScale(FVector(-1, 0, 0))
39   Ветка EAnalysisLinearAxis::MinusY
39     Возвращает TM.TransformVectorNoScale(FVector(0, -1, 0))
40   Ветка EAnalysisLinearAxis::MinusZ
40     Возвращает TM.TransformVectorNoScale(FVector(0, 0, -1))
42 Возвращает FVector(0, 0, 0)
```

<a id="sym-1069587"></a>

## BlendSpaceAnalysis::CalculatePosition

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 45 · function

```
bool BlendSpaceAnalysis::CalculatePosition(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 45–81

```
48 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
49 Если (!AnalysisProperties || NumSampledKeys <= 0)
51   Возвращает false
54 Объявляет — FTransform BoneOffset;
55 Объявляет — FName BoneName;
56 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
58   Возвращает false
61 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
63 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys);
66 Объявляет — FTransform FrameTM;
67 Объявляет — bool bNeedToUpdateFrameTM = true;
68 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
70 Вызывает Result.Set(0, 0, 0)
71 Цикл — for (int32 Key = FirstKey; Key != LastKey + 1; ++Key)
73   Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, Key, AnalysisProperties, Animation)
74   Объявляет — FTransform BoneTM = GetBoneTransform(Animation, Key, BoneName);
75   Объявляет — FTransform TM = BoneOffset * BoneTM;
76   Объявляет — FVector RelativePos = FrameTM.InverseTransformPosition(TM.GetTranslation());
77   Обновляет Result операцией += с RelativePos
79 Обновляет Result операцией /= с (1 + LastKey - FirstKey)
80 Возвращает true
```

<a id="sym-1069588"></a>

## BlendSpaceAnalysis::CalculateDeltaPosition

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 83 · function

```
bool BlendSpaceAnalysis::CalculateDeltaPosition(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 83–119

```
86 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
87 Если (!AnalysisProperties || NumSampledKeys <= 0)
89   Возвращает false
92 Объявляет — FTransform BoneOffset;
93 Объявляет — FName BoneName;
94 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
96   Возвращает false
99 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
101 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys);
104 Объявляет — FTransform FrameTM;
105 Объявляет — bool bNeedToUpdateFrameTM = true;
106 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
108 Объявляет — FTransform BoneTM1 = GetBoneTransform(Animation, FirstKey, BoneName);
109 Объявляет — FTransform TM1 = BoneOffset * BoneTM1;
110 Объявляет — FVector RelativePos1 = FrameTM.InverseTransformPosition(TM1.GetTranslation());
112 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
113 Объявляет — FTransform BoneTM2 = GetBoneTransform(Animation, LastKey, BoneName);
114 Объявляет — FTransform TM2 = BoneOffset * BoneTM2;
115 Объявляет — FVector RelativePos2 = FrameTM.InverseTransformPosition(TM2.GetTranslation());
117 Записывает в Result значение RelativePos2 - RelativePos1
118 Возвращает true
```

<a id="sym-1069589"></a>

## BlendSpaceAnalysis::CalculateVelocity

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 121 · function

```
bool BlendSpaceAnalysis::CalculateVelocity(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisPropertiesBase * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 121–188

```
124 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
125 Если (!AnalysisProperties || NumSampledKeys <= 0)
127   Возвращает false
130 Если (NumSampledKeys == 1)
132   Вызывает Result.Set(0, 0, 0)
133   Возвращает true
136 Объявляет — FTransform BoneOffset;
137 Объявляет — FName BoneName;
138 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
140   Возвращает false
143 Объявляет — double DeltaTime = Animation.GetPlayLength() / double(NumSampledKeys);
145 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
147 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys-1);
151 Объявляет — int32 NumKeys = FMath::Max(1 + LastKey - FirstKey, 1);
153 Объявляет — FTransform FrameTM;
154 Объявляет — bool bNeedToUpdateFrameTM = true;
155 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
157 Вызывает Result.Set(0, 0, 0)
158 Цикл — for (int32 iKey = 0; iKey != NumKeys; ++iKey)
160   Объявляет — int32 Key = (FirstKey + iKey) % (NumSampledKeys + 1);
161   Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, Key, AnalysisProperties, Animation)
163   Объявляет — FTransform BoneTM1 = GetBoneTransform(Animation, Key, BoneName);
164   Объявляет — FTransform TM1 = BoneOffset * BoneTM1;
165   Объявляет — FVector RelativePos1 = FrameTM.InverseTransformPosition(TM1.GetTranslation());
167   Объявляет — int32 NextKey = (Key + 1) % (NumSampledKeys + 1);
168   Если (AnalysisProperties->Space == EAnalysisSpace::Moving)
170     Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, NextKey, AnalysisProperties, Animation)
173   Объявляет — FTransform BoneTM2 = GetBoneTransform(Animation, NextKey, BoneName);
174   Объявляет — FTransform TM2 = BoneOffset * BoneTM2;
175   Объявляет — FVector RelativePos2 = FrameTM.InverseTransformPosition(TM2.GetTranslation());
176   Объявляет — FVector Velocity = (RelativePos2 - RelativePos1) / DeltaTime;
178   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
179     Вызывает UE_LOGF(LogAnimation, Log, "%d Velocity = %f %f %f Height = %f", Key, Velocity.X, Velocity.Y, Velocity.Z, 0.5f * (RelativePos1 + RelativePos2).Z)
182   Обновляет Result операцией += с Velocity
184 Обновляет Result операцией /= с (1 + LastKey - FirstKey)
185 Обновляет Result операцией *= с Animation.RateScale * RateScale
186 Вызывает UE_LOGF(LogAnimation, Log, "%ls vel = %f %f %f", *BoneName.ToString(), Result.X, Result.Y, Result.Z)
187 Возвращает true
```

<a id="sym-1069590"></a>

## BlendSpaceAnalysis::CalculateBoneOrientation

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 190 · function

```
void BlendSpaceAnalysis::CalculateBoneOrientation(FVector & RollPitchYaw,const UAnimSequence & Animation,const int32 Key,const FName BoneName,const FTransform & BoneOffset,const UEulerAnalysisProperties * AnalysisProperties,const FVector & FrameFacingDir,const FVector & FrameRightDir,const FVector & FrameUpDir)
```

AST · строки 190–235

```
194 Объявляет — const FTransform BoneTM = GetBoneTransform(Animation, Key, BoneName);
196 Объявляет — const FTransform TM = BoneOffset * BoneTM;
197 Объявляет — const FVector AimForwardDir = BlendSpaceAnalysis::GetAxisFromTM(TM, AnalysisProperties->BoneFacingAxis);
198 Объявляет — const FVector AimRightDir = BlendSpaceAnalysis::GetAxisFromTM(TM, AnalysisProperties->BoneRightAxis);
200 Объявляет — double Yaw;
201 Если (AnalysisProperties->EulerCalculationMethod == EEulerCalculationMethod::AimDirection)
206   Записывает в Yaw значение FMath::RadiansToDegrees(FMath::Atan2( FVector::DotProduct(AimRightDir, -FrameFacingDir), FVector::DotProduct(AimRightDir, FrameRightDir)))
209 Иначе
213   Записывает в Yaw значение FMath::RadiansToDegrees(FMath::Atan2( FVector::DotProduct(AimForwardDir, FrameRightDir), FVector::DotProduct(AimForwardDir, FrameFacingDir)))
218 Объявляет — const FQuat YawQuat(FrameUpDir, FMath::DegreesToRadians(Yaw));
219 Объявляет — const FVector UnYawedAimForwardDir = YawQuat.UnrotateVector(AimForwardDir);
220 Объявляет — const double Up = UnYawedAimForwardDir | FrameUpDir;
221 Объявляет — const double Forward = UnYawedAimForwardDir | FrameFacingDir;
222 Объявляет — const double Pitch = FMath::RadiansToDegrees(FMath::Atan2(Up, Forward));
225 Объявляет — const FVector UnYawedAimRightDir = YawQuat.UnrotateVector(AimRightDir);
226 Объявляет — const FQuat PitchQuat(FrameRightDir, -FMath::DegreesToRadians(Pitch));
228 Объявляет — const FVector UnYawedUnPitchedAimRightDir = PitchQuat.UnrotateVector(UnYawedAimRightDir);
230 Объявляет — const double Roll = FMath::RadiansToDegrees(FMath::Atan2( FVector::DotProduct(UnYawedUnPitchedAimRightDir, -FrameUpDir), FVector::DotProduct(UnYawedUnPitchedAimRightDir, FrameRightDir)));
234 Вызывает RollPitchYaw.Set(Roll, Pitch, Yaw)
```

<a id="sym-1069591"></a>

## BlendSpaceAnalysis::CalculateOrientation

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 237 · function

```
bool BlendSpaceAnalysis::CalculateOrientation(FVector & Result,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 237–282

```
240 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
241 Если (!AnalysisProperties || NumSampledKeys <= 0)
243   Возвращает false
246 Объявляет — FTransform BoneOffset;
247 Объявляет — FName BoneName;
248 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
250   Возвращает false
253 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
255 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys);
258 Объявляет — FTransform FrameTM;
259 Объявляет — bool bNeedToUpdateFrameTM = true;
260 Объявляет — FVector FrameFacingDir, FrameUpDir, FrameRightDir;
261 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
262 Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
264 Вызывает Result.Set(0, 0, 0)
265 Цикл — for (int32 Key = FirstKey; Key != LastKey + 1; ++Key)
267   Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, Key, AnalysisProperties, Animation)
268   Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
270   Объявляет — FVector RollPitchYaw;
271   Вызывает CalculateBoneOrientation( RollPitchYaw, Animation, Key, BoneName, BoneOffset, AnalysisProperties, FrameFacingDir, FrameRightDir, FrameUpDir)
274   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
275     Вызывает UE_LOGF(LogAnimation, Log, "Roll/pitch/yaw = %f %f %f", RollPitchYaw.X, RollPitchYaw.Y, RollPitchYaw.Z)
277   Обновляет Result операцией += с RollPitchYaw
279 Обновляет Result операцией /= с (1 + LastKey - FirstKey)
280 Вызывает UE_LOGF(LogAnimation, Log, "%ls Orientation = %f %f %f", *BoneName.ToString(), Result.X, Result.Y, Result.Z)
281 Возвращает true
```

<a id="sym-1069592"></a>

## BlendSpaceAnalysis::CalculateDeltaOrientation

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 284 · function

```
bool BlendSpaceAnalysis::CalculateDeltaOrientation(FVector & Result,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 284–326

```
287 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
288 Если (!AnalysisProperties || NumSampledKeys <= 0)
290   Возвращает false
293 Объявляет — FTransform BoneOffset;
294 Объявляет — FName BoneName;
295 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
297   Возвращает false
300 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
302 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys);
305 Объявляет — FTransform FrameTM;
306 Объявляет — bool bNeedToUpdateFrameTM = true;
307 Объявляет — FVector FrameFacingDir, FrameUpDir, FrameRightDir;
308 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
309 Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
311 Объявляет — FVector RollPitchYaw1;
312 Вызывает CalculateBoneOrientation( RollPitchYaw1, Animation, FirstKey, BoneName, BoneOffset, AnalysisProperties, FrameFacingDir, FrameRightDir, FrameUpDir)
316 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, LastKey, AnalysisProperties, Animation)
317 Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
319 Объявляет — FVector RollPitchYaw2;
320 Вызывает CalculateBoneOrientation( RollPitchYaw2, Animation, LastKey, BoneName, BoneOffset, AnalysisProperties, FrameFacingDir, FrameRightDir, FrameUpDir)
324 Записывает в Result значение RollPitchYaw2 - RollPitchYaw1
325 Возвращает true
```

<a id="sym-1069593"></a>

## BlendSpaceAnalysis::CalculateAngularVelocity

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 328 · function

```
bool BlendSpaceAnalysis::CalculateAngularVelocity(FVector & Result,const UBlendSpace & BlendSpace,const ULinearAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 328–398

```
331 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
332 Если (!AnalysisProperties || NumSampledKeys <= 0)
334   Возвращает false
337 Если (NumSampledKeys == 1)
339   Вызывает Result.Set(0, 0, 0)
340   Возвращает true
343 Объявляет — FTransform BoneOffset;
344 Объявляет — FName BoneName;
345 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
347   Возвращает false
350 Объявляет — double DeltaTime = Animation.GetPlayLength() / double(NumSampledKeys);
352 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
354 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys-1);
358 Объявляет — int32 NumKeys = FMath::Max(1 + LastKey - FirstKey, 1);
360 Объявляет — FTransform FrameTM;
361 Объявляет — bool bNeedToUpdateFrameTM = true;
362 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
364 Вызывает Result.Set(0, 0, 0)
365 Цикл — for (int32 iKey = 0; iKey != NumKeys; ++iKey)
367   Объявляет — int32 Key = (FirstKey + iKey) % (NumSampledKeys + 1);
368   Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, Key, AnalysisProperties, Animation)
370   Объявляет — FTransform BoneTM1 = GetBoneTransform(Animation, Key, BoneName);
371   Объявляет — FTransform TM1 = BoneOffset * BoneTM1;
372   Объявляет — FQuat RelativeQuat1 = FrameTM.InverseTransformRotation(TM1.GetRotation());
374   Объявляет — int32 NextKey = (Key + 1) % (NumSampledKeys + 1);
375   Если (AnalysisProperties->Space == EAnalysisSpace::Moving)
377     Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, NextKey, AnalysisProperties, Animation)
380   Объявляет — FTransform BoneTM2 = GetBoneTransform(Animation, NextKey, BoneName);
381   Объявляет — FTransform TM2 = BoneOffset * BoneTM2;
382   Объявляет — FQuat RelativeQuat2 = FrameTM.InverseTransformRotation(TM2.GetRotation());
384   Объявляет — FQuat Rotation = RelativeQuat2 * RelativeQuat1.Inverse();
385   Объявляет — FVector Axis;
386   Объявляет — double Angle;
387   Вызывает Rotation.ToAxisAndAngle(Axis, Angle)
388   Объявляет — FVector AngularVelocity = FMath::RadiansToDegrees(Axis * (Angle / DeltaTime));
389   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
390     Вызывает UE_LOGF(LogAnimation, Log, "Angular Velocity = %f %f %f", AngularVelocity.X, AngularVelocity.Y, AngularVelocity.Z)
392   Обновляет Result операцией += с AngularVelocity
394 Обновляет Result операцией /= с (1 + LastKey - FirstKey)
395 Обновляет Result операцией *= с Animation.RateScale * RateScale
396 Вызывает UE_LOGF(LogAnimation, Log, "%ls angular velocity = %f %f %f", *BoneName.ToString(), Result.X, Result.Y, Result.Z)
397 Возвращает true
```

<a id="sym-1069594"></a>

## BlendSpaceAnalysis::CalculateOrientationRate

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 400 · function

```
bool BlendSpaceAnalysis::CalculateOrientationRate(FVector & Result,const UBlendSpace & BlendSpace,const UEulerAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 400–472

```
403 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys() - 1;
404 Если (!AnalysisProperties || NumSampledKeys <= 0)
406   Возвращает false
409 Если (NumSampledKeys == 1)
411   Вызывает Result.Set(0, 0, 0)
412   Возвращает true
415 Объявляет — FTransform BoneOffset;
416 Объявляет — FName BoneName;
417 Если (!GetBoneInfo(Animation, AnalysisProperties->BoneSocket, BoneOffset, BoneName))
419   Возвращает false
422 Объявляет — double DeltaTime = Animation.GetPlayLength() / double(NumSampledKeys);
424 Объявляет — int32 FirstKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->StartTimeFraction), 0, NumSampledKeys);
426 Объявляет — int32 LastKey = FMath::Clamp( (int32) (float(NumSampledKeys) * AnalysisProperties->EndTimeFraction), FirstKey, NumSampledKeys-1);
430 Объявляет — int32 NumKeys = FMath::Max(1 + LastKey - FirstKey, 1);
432 Объявляет — FTransform FrameTM;
433 Объявляет — bool bNeedToUpdateFrameTM = true;
434 Объявляет — FVector FrameFacingDir, FrameUpDir, FrameRightDir;
435 Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, FirstKey, AnalysisProperties, Animation)
436 Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
438 Вызывает Result.Set(0, 0, 0)
439 Цикл — for (int32 iKey = 0; iKey != NumKeys; ++iKey)
441   Объявляет — int32 Key = (FirstKey + iKey) % (NumSampledKeys + 1);
442   Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, Key, AnalysisProperties, Animation)
443   Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
445   Объявляет — FVector RollPitchYaw1;
446   Вызывает CalculateBoneOrientation( RollPitchYaw1, Animation, Key, BoneName, BoneOffset, AnalysisProperties, FrameFacingDir, FrameRightDir, FrameUpDir)
450   Объявляет — int32 NextKey = (Key + 1) % (NumSampledKeys + 1);
451   Если (AnalysisProperties->Space == EAnalysisSpace::Moving)
453     Вызывает CalculateFrameTM(bNeedToUpdateFrameTM, FrameTM, NextKey, AnalysisProperties, Animation)
454     Вызывает GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
457   Объявляет — FVector RollPitchYaw2;
458   Вызывает CalculateBoneOrientation( RollPitchYaw2, Animation, NextKey, BoneName, BoneOffset, AnalysisProperties, FrameFacingDir, FrameRightDir, FrameUpDir)
462   Объявляет — const FVector OrientationRate = (RollPitchYaw2 - RollPitchYaw1) / DeltaTime;
463   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
464     Вызывает UE_LOGF(LogAnimation, Log, "Orientation rate = %f %f %f", OrientationRate.X, OrientationRate.Y, OrientationRate.Z)
466   Обновляет Result операцией += с OrientationRate
468 Обновляет Result операцией /= с (1 + LastKey - FirstKey)
469 Обновляет Result операцией *= с Animation.RateScale * RateScale
470 Вызывает UE_LOGF(LogAnimation, Log, "%ls Orientation rate = %f %f %f", *BoneName.ToString(), Result.X, Result.Y, Result.Z)
471 Возвращает true
```

<a id="sym-1069595"></a>

## BlendSpaceAnalysis::GetBoneInfo

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 475 · function

```
bool BlendSpaceAnalysis::GetBoneInfo(const UAnimSequence & Animation,const FBoneSocketTarget & BoneSocket,FTransform & BoneOffset,FName & BoneName)
```

AST · строки 475–497

```
480 Если (BoneSocket.bUseSocket)
482   Объявляет — const USkeleton* Skeleton = Animation.GetSkeleton();
483   Объявляет — const USkeletalMeshSocket* Socket = Skeleton->FindSocket(BoneSocket.SocketReference.SocketName);
484   Если (Socket)
486     Записывает в BoneOffset значение Socket->GetSocketLocalTransform()
487     Записывает в BoneName значение Socket->BoneName
488     Возвращает !BoneName.IsNone()
491 Иначе
493   Записывает в BoneName значение BoneSocket.BoneReference.BoneName
494   Возвращает !BoneName.IsNone()
496 Возвращает false
```

<a id="sym-1069596"></a>

## BlendSpaceAnalysis::GetBoneTransform

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 500 · function

```
FTransform BlendSpaceAnalysis::GetBoneTransform(const UAnimSequence & Animation,int32 Key,const FName & BoneName)
```

AST · строки 500–506

```
502 Объявляет — FAnimPose AnimPose;
503 Вызывает UAnimPoseExtensions::GetAnimPoseAtFrame(&Animation, Key, FAnimPoseEvaluationOptions(), AnimPose)
504 Объявляет — FTransform BoneTM = UAnimPoseExtensions::GetBonePose(AnimPose, BoneName, EAnimPoseSpaces::World);
505 Возвращает BoneTM
```

<a id="sym-1069597"></a>

## ULinearAnalysisProperties::InitializeFromCache

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 510 · function

```
void ULinearAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

AST · строки 510–522

```
512 Если (Cache)
514   Объявляет — UCachedAnalysisProperties* CachePtr = Cache.Get();
515   Записывает в FunctionAxis значение CachePtr->LinearFunctionAxis
516   Записывает в BoneSocket значение CachePtr->BoneSocket1
517   Записывает в Space значение CachePtr->Space
518   Записывает в SpaceBoneSocket значение CachePtr->SpaceBoneSocket
519   Записывает в StartTimeFraction значение CachePtr->StartTimeFraction
520   Записывает в EndTimeFraction значение CachePtr->EndTimeFraction
```

<a id="sym-1069598"></a>

## ULinearAnalysisProperties::MakeCache

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 525 · function

```
void ULinearAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

AST · строки 525–539

```
527 Объявляет — UCachedAnalysisProperties* CachePtr = Cache.Get();
528 Если (!Cache)
530   Записывает в Cache значение NewObject<UCachedAnalysisProperties>(BlendSpace)
531   Записывает в CachePtr значение Cache.Get()
533 Записывает в CachePtr->LinearFunctionAxis значение FunctionAxis
534 Записывает в CachePtr->BoneSocket1 значение BoneSocket
535 Записывает в CachePtr->Space значение Space
536 Записывает в CachePtr->SpaceBoneSocket значение SpaceBoneSocket
537 Записывает в CachePtr->StartTimeFraction значение StartTimeFraction
538 Записывает в CachePtr->EndTimeFraction значение EndTimeFraction
```

<a id="sym-1069599"></a>

## UEulerAnalysisProperties::InitializeFromCache

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 542 · function

```
void UEulerAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

AST · строки 542–558

```
544 Если (Cache)
546   Объявляет — UCachedAnalysisProperties* CachePtr = Cache.Get();
547   Записывает в FunctionAxis значение CachePtr->EulerFunctionAxis
548   Записывает в BoneSocket значение CachePtr->BoneSocket1
549   Записывает в BoneFacingAxis значение CachePtr->BoneFacingAxis
550   Записывает в BoneRightAxis значение CachePtr->BoneRightAxis
551   Записывает в Space значение CachePtr->Space
552   Записывает в SpaceBoneSocket значение CachePtr->SpaceBoneSocket
553   Записывает в CharacterFacingAxis значение CachePtr->CharacterFacingAxis
554   Записывает в CharacterUpAxis значение CachePtr->CharacterUpAxis
555   Записывает в StartTimeFraction значение CachePtr->StartTimeFraction
556   Записывает в EndTimeFraction значение CachePtr->EndTimeFraction
```

<a id="sym-1069600"></a>

## UEulerAnalysisProperties::MakeCache

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 561 · function

```
void UEulerAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

AST · строки 561–579

```
563 Объявляет — UCachedAnalysisProperties* CachePtr = Cache.Get();
564 Если (!Cache)
566   Записывает в Cache значение NewObject<UCachedAnalysisProperties>(BlendSpace)
567   Записывает в CachePtr значение Cache.Get()
569 Записывает в CachePtr->EulerFunctionAxis значение FunctionAxis
570 Записывает в CachePtr->BoneSocket1 значение BoneSocket
571 Записывает в CachePtr->BoneFacingAxis значение BoneFacingAxis
572 Записывает в CachePtr->BoneRightAxis значение BoneRightAxis
573 Записывает в CachePtr->Space значение Space
574 Записывает в CachePtr->SpaceBoneSocket значение SpaceBoneSocket
575 Записывает в CachePtr->CharacterFacingAxis значение CharacterFacingAxis
576 Записывает в CachePtr->CharacterUpAxis значение CharacterUpAxis
577 Записывает в CachePtr->StartTimeFraction значение StartTimeFraction
578 Записывает в CachePtr->EndTimeFraction значение EndTimeFraction
```

<a id="sym-1069601"></a>

## FCoreBlendSpaceAnalysisFeature::CalculateSampleValue

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 586 · prototype

```
bool FCoreBlendSpaceAnalysisFeature::CalculateSampleValue(float & Result,const UBlendSpace & BlendSpace,const UAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069606)

Комментарий исходника

```
This should process the animation according to the analysis properties, or return false if that is not possible.
```

<a id="sym-1069602"></a>

## FCoreBlendSpaceAnalysisFeature::MakeAnalysisProperties

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 593 · prototype

```
UAnalysisProperties * FCoreBlendSpaceAnalysisFeature::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069605)

Комментарий исходника

```
This should return an instance derived from UAnalysisProperties that is suitable for the FunctionName
```

<a id="sym-1069603"></a>

## FCoreBlendSpaceAnalysisFeature::GetAnalysisFunctions

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 596 · prototype

```
TArray<FString> FCoreBlendSpaceAnalysisFeature::GetAnalysisFunctions() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069604)

Комментарий исходника

```
This should return the names of the functions handled
```

<a id="sym-1069604"></a>

## FCoreBlendSpaceAnalysisFeature::GetAnalysisFunctions

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 602 · function

```
TArray<FString> FCoreBlendSpaceAnalysisFeature::GetAnalysisFunctions() const
```

AST · строки 602–616

```
604 Объявляет — TArray<FString> Functions = { TEXT("None"), TEXT("Position"), TEXT("Velocity"), TEXT("DeltaPosition"), TEXT("Orientation"), TEXT("OrientationRate"), TEXT("DeltaOrientation"), TEXT("AngularVelocity") };
615 Возвращает Functions
```

<a id="sym-1069605"></a>

## FCoreBlendSpaceAnalysisFeature::MakeAnalysisProperties

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 619 · function

```
UAnalysisProperties * FCoreBlendSpaceAnalysisFeature::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName) const
```

AST · строки 619–641

```
621 Объявляет — UAnalysisProperties* Result = nullptr;
622 Если (FunctionName.Equals(TEXT("Position")) || FunctionName.Equals(TEXT("Velocity")) || FunctionName.Equals(TEXT("DeltaPosition")) || FunctionName.Equals(TEXT("AngularVelocity")))
627   Записывает в Result значение NewObject<ULinearAnalysisProperties>(Outer)
629 Иначе
629   Если (FunctionName.Equals(TEXT("Orientation")) || FunctionName.Equals(TEXT("OrientationRate")) || FunctionName.Equals(TEXT("DeltaOrientation")))
633     Записывает в Result значение NewObject<UEulerAnalysisProperties>(Outer)
636 Если (Result)
638   Записывает в Result->Function значение FunctionName
640 Возвращает Result
```

<a id="sym-1069606"></a>

## FCoreBlendSpaceAnalysisFeature::CalculateSampleValue

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 644 · function

```
bool FCoreBlendSpaceAnalysisFeature::CalculateSampleValue(float & Result,const UBlendSpace & BlendSpace,const UAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale) const
```

AST · строки 644–728

```
650 Если (!AnalysisProperties)
652   Возвращает false
657 Объявляет — const FString& FunctionName = AnalysisProperties->Function;
658 Если (FunctionName.Equals(TEXT("Position")))
660   Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const ULinearAnalysisProperties*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculatePosition), BlendSpace, static_cast<const ULinearAnalysisProperties*>(AnalysisProperties), Animation, RateScale)
668 Иначе
668   Если (FunctionName.Equals(TEXT("Velocity")))
670     Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const ULinearAnalysisPropertiesBase*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculateVelocity), BlendSpace, Cast<ULinearAnalysisProperties>(AnalysisProperties), Animation, RateScale)
678   Иначе
678     Если (FunctionName.Equals(TEXT("DeltaPosition")))
680       Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const ULinearAnalysisProperties*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculateDeltaPosition), BlendSpace, Cast<ULinearAnalysisProperties>(AnalysisProperties), Animation, RateScale)
686     Иначе
686       Если (FunctionName.Equals(TEXT("AngularVelocity")))
688         Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const ULinearAnalysisProperties*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculateAngularVelocity), BlendSpace, Cast<ULinearAnalysisProperties>(AnalysisProperties), Animation, RateScale)
696       Иначе
696         Если (FunctionName.Equals(TEXT("Orientation")))
698           Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const UEulerAnalysisProperties*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculateOrientation), BlendSpace, Cast<UEulerAnalysisProperties>(AnalysisProperties), Animation, RateScale)
706         Иначе
706           Если (FunctionName.Equals(TEXT("OrientationRate")))
708             Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const UEulerAnalysisProperties*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculateOrientationRate), BlendSpace, Cast<UEulerAnalysisProperties>(AnalysisProperties), Animation, RateScale)
716           Иначе
716             Если (FunctionName.Equals(TEXT("DeltaOrientation")))
718               Возвращает BlendSpaceAnalysis::CalculateComponentSampleValue( Result, static_cast<bool(*)(FVector&, const UBlendSpace&, const UEulerAnalysisProperties*, const UAnimSequence&, const float)>(&BlendSpaceAnalysis::CalculateDeltaOrientation), BlendSpace, Cast<UEulerAnalysisProperties>(AnalysisProperties), Animation, RateScale)
727 Возвращает false
```

<a id="sym-1069607"></a>

## GetAnalysisFeatures

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 731 · function

```
TArray<IBlendSpaceAnalysisFeature * > GetAnalysisFeatures(bool bCoreFeaturesLast)
```

AST · строки 731–750

```
733 Объявляет — TArray<IBlendSpaceAnalysisFeature*> ModularFeatures;
735 Если (!bCoreFeaturesLast)
737   Вызывает ModularFeatures.Push(&CoreBlendSpaceAnalysisFeature)
740 Объявляет — TArray<IBlendSpaceAnalysisFeature*> ExtraModularFeatures = IModularFeatures::Get().GetModularFeatureImplementations<IBlendSpaceAnalysisFeature>( IBlendSpaceAnalysisFeature::GetModuleFeatureName());
743 Обновляет ModularFeatures операцией += с ExtraModularFeatures
745 Если (bCoreFeaturesLast)
747   Вызывает ModularFeatures.Push(&CoreBlendSpaceAnalysisFeature)
749 Возвращает ModularFeatures
```

<a id="sym-1069608"></a>

## BlendSpaceAnalysis::CalculateSampleValue

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 753 · function

```
FVector BlendSpaceAnalysis::CalculateSampleValue(const UBlendSpace & BlendSpace,const UAnimSequence & Animation,const float RateScale,const FVector & OriginalPosition,bool bAnalyzed[3])
```

AST · строки 753–775

```
756 Объявляет — FVector AdjustedPosition = OriginalPosition;
757 Объявляет — TArray<IBlendSpaceAnalysisFeature*> ModularFeatures = GetAnalysisFeatures(true);
758 Цикл — for (int32 Index = 0; Index != 2; ++Index)
760   Записывает в bAnalyzed[Index] значение false
761   Объявляет — const UAnalysisProperties* AnalysisProperties = BlendSpace.AnalysisProperties[Index].Get();
762   Перебор — for (const IBlendSpaceAnalysisFeature* Feature : ModularFeatures)
764     Объявляет — float NewPosition = float(AdjustedPosition[Index]);
765     Записывает в bAnalyzed[Index] значение Feature->CalculateSampleValue( NewPosition, BlendSpace, AnalysisProperties, Animation, RateScale)
767     Если (bAnalyzed[Index])
769       Записывает в AdjustedPosition[Index] значение NewPosition
770       Выходит из ближайшего цикла или switch — break;
774 Возвращает AdjustedPosition
```

<a id="sym-1069609"></a>

## BlendSpaceAnalysis::MakeAnalysisProperties

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 778 · function

```
UAnalysisProperties * BlendSpaceAnalysis::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName)
```

AST · строки 778–794

```
780 Объявляет — UAnalysisProperties* Result = nullptr;
782 Объявляет — TArray<IBlendSpaceAnalysisFeature*> ModularFeatures = GetAnalysisFeatures(true);
783 Перебор — for (const IBlendSpaceAnalysisFeature* Feature : ModularFeatures)
785   Записывает в Result значение Feature->MakeAnalysisProperties(Outer, FunctionName)
786   Если (Result)
789     Вызывает Result->SetFlags(RF_Transactional)
790     Возвращает Result
793 Возвращает Result
```

<a id="sym-1069610"></a>

## BlendSpaceAnalysis::GetAnalysisFunctions

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.cpp, строка 797 · function

```
TArray<FString> BlendSpaceAnalysis::GetAnalysisFunctions()
```

AST · строки 797–810

```
799 Объявляет — TArray<FString> FunctionNames;
800 Объявляет — TArray<IBlendSpaceAnalysisFeature*> ModularFeatures = GetAnalysisFeatures(false);
801 Перебор — for (const IBlendSpaceAnalysisFeature* Feature : ModularFeatures)
803   Объявляет — TArray<FString> FeatureFunctionNames = Feature->GetAnalysisFunctions();
804   Перебор — for (const FString& FeatureFunctionName : FeatureFunctionNames)
806     Вызывает FunctionNames.AddUnique(FeatureFunctionName)
809 Возвращает FunctionNames
```

<a id="sym-1069611"></a>

## BlendSpaceAnalysis::CalculateSampleValue

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.h, строка 13 · prototype

```
FVector BlendSpaceAnalysis::CalculateSampleValue(const UBlendSpace & BlendSpace,const UAnimSequence & Animation,const float RateScale,const FVector & OriginalPosition,bool bAnalyzed[3])
```

[Разбор связанной реализации](symbols-1070.md#sym-1069608)

Комментарий исходника

```
Calculates the sample value/position and indicates if it needed to be analyzed. Note that the original position
is passed in, and its elements will be used in the output where analysis doesn't need to be done.
```

<a id="sym-1069612"></a>

## BlendSpaceAnalysis::MakeAnalysisProperties

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.h, строка 24 · prototype

```
UAnalysisProperties * BlendSpaceAnalysis::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069609)

Комментарий исходника

```
This will return an instance derived from UAnalysisProperties that is suitable for the Function. The caller will
pass in a suitable owning object, outer, that the implementation should assign as owner of the newly created object.
```

<a id="sym-1069613"></a>

## BlendSpaceAnalysis::GetAnalysisFunctions

Source/Editor/Persona/Private/PersonaBlendSpaceAnalysis.h, строка 29 · prototype

```
TArray<FString> BlendSpaceAnalysis::GetAnalysisFunctions()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069610)

Комментарий исходника

```
This will return the names of the functions handled
```

<a id="sym-1069614"></a>

## FPersonaEditorModeManager::GetCameraTarget

Source/Editor/Persona/Private/PersonaEditorModeManager.cpp, строка 12 · function

```
bool FPersonaEditorModeManager::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 12–28

```
14 Перебор — for (const UEdMode* Mode : ActiveScriptableModes)
16   Если (const UEditorInteractiveToolsContext* ModeInteractiveToolsContext = Mode->GetInteractiveToolsContext())
18     Если (const IAnimationEditContext* PersonaContext = ModeInteractiveToolsContext->ContextObjectStore->FindContext<UAnimationEditModeContext>())
20       Если (PersonaContext->GetCameraTarget(OutTarget))
22         Возвращает true
27 Возвращает false
```

<a id="sym-1069615"></a>

## FPersonaEditorModeManager::GetOnScreenDebugInfo

Source/Editor/Persona/Private/PersonaEditorModeManager.cpp, строка 30 · function

```
void FPersonaEditorModeManager::GetOnScreenDebugInfo(TArray<FText> & OutDebugText) const
```

AST · строки 30–42

```
32 Перебор — for (const UEdMode* Mode : ActiveScriptableModes)
34   Если (const UEditorInteractiveToolsContext* ModeInteractiveToolsContext = Mode->GetInteractiveToolsContext())
36     Если (const IAnimationEditContext* PersonaContext = ModeInteractiveToolsContext->ContextObjectStore->FindContext<UAnimationEditModeContext>())
38       Вызывает PersonaContext->GetOnScreenDebugInfo(OutDebugText)
```

<a id="sym-1069616"></a>

## FPersonaEditorModeManager::SetPreviewScene

Source/Editor/Persona/Private/PersonaEditorModeManager.cpp, строка 45 · function

```
void FPersonaEditorModeManager::SetPreviewScene(FPreviewScene * NewPreviewScene)
```

AST · строки 45–58

```
47 Объявляет — const IPersonaPreviewScene *PersonaPreviewScene = static_cast<const IPersonaPreviewScene *>(NewPreviewScene);
49 Если (PersonaPreviewScene && PersonaPreviewScene->GetPreviewMeshComponent())
51   Вызывает ComponentSet->BeginBatchSelectOperation()
52   Вызывает ComponentSet->DeselectAll()
53   Вызывает ComponentSet->Select(PersonaPreviewScene->GetPreviewMeshComponent(), true)
54   Вызывает ComponentSet->EndBatchSelectOperation()
57 Вызывает FAssetEditorModeManager::SetPreviewScene(NewPreviewScene)
```

<a id="sym-1069617"></a>

## FPersonaEditorModeManager::GetCameraTarget

Source/Editor/Persona/Private/PersonaEditorModeManager.h, строка 13 · prototype

```
bool FPersonaEditorModeManager::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069614)

Комментарий исходника

```
IPersonaEditorModeManager interface
```

<a id="sym-1069618"></a>

## FPersonaEditorModeManager::GetOnScreenDebugInfo

Source/Editor/Persona/Private/PersonaEditorModeManager.h, строка 14 · prototype

```
void FPersonaEditorModeManager::GetOnScreenDebugInfo(TArray<FText> & OutDebugText) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069615)

<a id="sym-1069619"></a>

## FPersonaEditorModeManager::SetPreviewScene

Source/Editor/Persona/Private/PersonaEditorModeManager.h, строка 17 · prototype

```
void FPersonaEditorModeManager::SetPreviewScene(FPreviewScene * NewPreviewScene)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069616)

Комментарий исходника

```
FAssetEditorModeManager overrides
```

<a id="sym-1069620"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 79 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshPersonaMeshDetail)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1069621"></a>

## GetDefaultMaterialIndex

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 107 · function

```
int32 GetDefaultMaterialIndex(const USkeletalMesh * SkeletalMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 107–128

```
109 Объявляет — int32 DefaultMaterialIndex = INDEX_NONE;
110 Если (!SkeletalMesh || !SkeletalMesh->GetImportedModel() || !SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
112   Возвращает DefaultMaterialIndex
115 Объявляет — const FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
116 Если (LODIndex > 0)
119   Возвращает INDEX_NONE
122 Если (LODModel.Sections.IsValidIndex(SectionIndex))
124   Записывает в DefaultMaterialIndex значение LODModel.Sections[SectionIndex].MaterialIndex
127 Возвращает DefaultMaterialIndex
```

<a id="sym-1069622"></a>

## IsAutoMeshReductionAvailable

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 131 · function

```
bool IsAutoMeshReductionAvailable()
```

AST · строки 131–135

```
133 Объявляет — static bool bAutoMeshReductionAvailable = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetSkeletalMeshReductionInterface() != nullptr;
134 Возвращает bAutoMeshReductionAvailable
```

<a id="sym-1069623"></a>

## SetSkelMeshSourceSectionUserData

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 137 · function

```
void SetSkelMeshSourceSectionUserData(FSkeletalMeshLODModel & LODModel,const int32 SectionIndex,const int32 OriginalSectionIndex)
```

AST · строки 137–148

```
139 Объявляет — FSkelMeshSourceSectionUserData& SourceSectionUserData = LODModel.UserSectionsData.FindOrAdd(OriginalSectionIndex);
140 Записывает в SourceSectionUserData.bDisabled значение LODModel.Sections[SectionIndex].bDisabled
141 Записывает в SourceSectionUserData.bCastShadow значение LODModel.Sections[SectionIndex].bCastShadow
142 Записывает в SourceSectionUserData.bVisibleInRayTracing значение LODModel.Sections[SectionIndex].bVisibleInRayTracing
143 Записывает в SourceSectionUserData.bRecomputeTangent значение LODModel.Sections[SectionIndex].bRecomputeTangent
144 Записывает в SourceSectionUserData.RecomputeTangentsVertexMaskChannel значение LODModel.Sections[SectionIndex].RecomputeTangentsVertexMaskChannel
145 Записывает в SourceSectionUserData.GenerateUpToLodIndex значение LODModel.Sections[SectionIndex].GenerateUpToLodIndex
146 Записывает в SourceSectionUserData.CorrespondClothAssetIndex значение LODModel.Sections[SectionIndex].CorrespondClothAssetIndex
147 Записывает в SourceSectionUserData.ClothingData значение LODModel.Sections[SectionIndex].ClothingData
```

<a id="sym-1069624"></a>

## GetLODIndexCategory

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 150 · function

```
IDetailCategoryBuilder & GetLODIndexCategory(IDetailLayoutBuilder & DetailLayout,int32 LODIndex)
```

Границы Ctags · строки 150–156

```
152 Объявляет — FString CategoryName = FString(TEXT("LOD"));
153 Вызывает CategoryName.AppendInt(LODIndex)
154 Объявляет — FText LODLevelLabel = FText::Format(LOCTEXT("LODIndexLabel", "LOD {0}"), FText::AsNumber(LODIndex));
155 Возвращает DetailLayout.EditCategory(*CategoryName, LODLevelLabel, ECategoryPriority::Important)
```

<a id="sym-1069625"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 178 · prototype

```
ENUM_CLASS_FLAGS(EButtonFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1069626"></a>

## FNaniteSkeletalMeshLayout::FNaniteSkeletalMeshLayout

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 197 · function

```
FNaniteSkeletalMeshLayout::FNaniteSkeletalMeshLayout(FPersonaMeshDetails & InMeshDetails,TSharedRef<IPersonaToolkit> InPersonaToolkit)
```

AST · строки 197–216

```
198 Инициализирует — : MeshDetails(InMeshDetails) , PersonaToolkit(InPersonaToolkit)
201 Записывает в LayoutImpl значение MakeShareable(new FNaniteSkeletalMeshLayoutImpl())
203 Записывает в LayoutImpl->OnGetMesh значение TDelegate<USkeletalMesh*()>::CreateLambda([this] { return PersonaToolkit->GetMesh(); })
208 Записывает в LayoutImpl->OnRefreshTool значение TDelegate<void()>::CreateLambda([this] { MeshDetails.RequestLayoutUpdate(); })
213 Объявляет — const USkeletalMesh* SkeletalMesh = LayoutImpl->GetMesh();
214 Вызывает check(SkeletalMesh)
215 Вызывает LayoutImpl->UpdateSettings(SkeletalMesh->NaniteSettings)
```

<a id="sym-1069627"></a>

## FNaniteSkeletalMeshLayout::FNaniteSkeletalMeshLayout::__anon0bb9ef680102

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 204 · function

```
FNaniteSkeletalMeshLayout::FNaniteSkeletalMeshLayout::__anon0bb9ef680102
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Возвращает PersonaToolkit->GetMesh()
```

<a id="sym-1069628"></a>

## FNaniteSkeletalMeshLayout::FNaniteSkeletalMeshLayout::__anon0bb9ef680202

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 209 · function

```
FNaniteSkeletalMeshLayout::FNaniteSkeletalMeshLayout::__anon0bb9ef680202
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Вызывает MeshDetails.RequestLayoutUpdate()
```

<a id="sym-1069629"></a>

## FNaniteSkeletalMeshLayout::~FNaniteSkeletalMeshLayout

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 218 · function

```
FNaniteSkeletalMeshLayout::~FNaniteSkeletalMeshLayout()
```

AST · строки 218–220

```
219 Пустое тело функции.
```

<a id="sym-1069630"></a>

## FNaniteSkeletalMeshLayout::AddToDetailsPanel

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 222 · function

```
void FNaniteSkeletalMeshLayout::AddToDetailsPanel(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 222–230

```
224 Объявляет — const bool bInitiallyCollapsed = GIsNaniteSkeletalMeshSettingsInitiallyCollapsed != 0;
226 Объявляет — USkeletalMesh* SkeletalMesh = LayoutImpl->GetMesh();
227 Объявляет — TWeakObjectPtr<USkeletalMesh> WeakSkeletalMesh = SkeletalMesh;
228 Объявляет — const int32 SortOrder = 0;
229 Вызывает LayoutImpl->AddToDetailsPanel(WeakSkeletalMesh, DetailBuilder, SortOrder, bInitiallyCollapsed)
```

<a id="sym-1069631"></a>

## FNaniteSkeletalMeshLayout::IsApplyNeeded

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 232 · function

```
bool FNaniteSkeletalMeshLayout::IsApplyNeeded() const
```

Возвращает результат LayoutImpl->IsApplyNeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает LayoutImpl->IsApplyNeeded()
```

<a id="sym-1069632"></a>

## FNaniteSkeletalMeshLayout::ApplyChanges

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 237 · function

```
void FNaniteSkeletalMeshLayout::ApplyChanges()
```

Возвращает результат LayoutImpl->ApplyChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает LayoutImpl->ApplyChanges()
```

<a id="sym-1069633"></a>

## SSkeletalLODActions::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 253 · function

```
SSkeletalLODActions::SLATE_BEGIN_ARGS(SSkeletalLODActions)
```

AST · строки 253–257

```
254 Инициализирует — : _LODIndex(INDEX_NONE) , _PersonaToolkit(nullptr) , _ButtonFlags(EButtonFlags::None)
257 Пустое тело функции.
```

<a id="sym-1069634"></a>

## SSkeletalLODActions::SLATE_ARGUMENT

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 258 · prototype

```
SSkeletalLODActions::SLATE_ARGUMENT(int32,LODIndex)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1069635"></a>

## SSkeletalLODActions::RefreshExistFlag

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 275 · function

```
EActiveTimerReturnType SSkeletalLODActions::RefreshExistFlag(double InCurrentTime,float InDeltaSeconds)
```

AST · строки 275–297

```
277 Записывает в bDoesSourceFileExist_Cached значение false
279 Объявляет — TSharedPtr<IPersonaToolkit> SharedToolkit = PersonaToolkit.Pin();
280 Если (SharedToolkit.IsValid())
282   Объявляет — USkeletalMesh* SkelMesh = SharedToolkit->GetMesh();
284   Если (!SkelMesh || SkelMesh->IsCompiling())
286     Возвращает EActiveTimerReturnType::Continue
289   Если (SkelMesh->IsValidLODIndex(LODIndex))
291     Объявляет — FSkeletalMeshLODInfo& LODInfo = *(SkelMesh->GetLODInfo(LODIndex));
293     Записывает в bDoesSourceFileExist_Cached значение !LODInfo.SourceImportFilename.IsEmpty() && FPaths::FileExists(UAssetImportData::ResolveImportFilename(LODInfo.SourceImportFilename, nullptr))
296 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1069636"></a>

## SSkeletalLODActions::GetReimportButtonToolTipText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 299 · function

```
FText SSkeletalLODActions::GetReimportButtonToolTipText() const
```

AST · строки 299–326

```
301 Объявляет — TSharedPtr<IPersonaToolkit> SharedToolkit = PersonaToolkit.Pin();
303 Если (!CanReimportFromSource() || !SharedToolkit.IsValid())
305   Возвращает LOCTEXT("ReimportButton_NewFile_NoSource_ToolTip", "No source file available for reimport")
308 Объявляет — USkeletalMesh* SkelMesh = SharedToolkit->GetMesh();
309 Вызывает check(SkelMesh)
311 Если (SkelMesh->IsCompiling())
313   Возвращает LOCTEXT("ReimportButton_NewFile_SkeletalMeshIsCompiling_ToolTip", "Cannot re-import, skeletal mesh is compiling...")
316 Если (!SkelMesh->IsValidLODIndex(LODIndex))
319   Возвращает LOCTEXT("ReimportButton_NewFile_LODNotValid_ToolTip", "Cannot reimport, LOD has been deleted.")
322 Объявляет — const FSkeletalMeshLODInfo& LODInfo = *(SkelMesh->GetLODInfo(LODIndex));
323 Объявляет — const FString Filename = FPaths::GetCleanFilename(LODInfo.SourceImportFilename);
325 Возвращает FText::Format(LOCTEXT("ReimportButton_NewFile_ToolTip", "Re-import LOD {0} using the current source file ({1})"), FText::AsNumber(LODIndex), FText::FromString(Filename))
```

<a id="sym-1069637"></a>

## SSkeletalLODActions::GetReimportButtonNewFileToolTipText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 328 · function

```
FText SSkeletalLODActions::GetReimportButtonNewFileToolTipText() const
```

AST · строки 328–331

```
330 Возвращает FText::Format(LOCTEXT("ReimportButton_ToolTip", "Choose a new file to reimport over LOD {0}"), FText::AsNumber(LODIndex))
```

<a id="sym-1069638"></a>

## SSkeletalLODActions::CanReimportFromSource

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 333 · function

```
bool SSkeletalLODActions::CanReimportFromSource() const
```

AST · строки 333–336

```
335 Возвращает bDoesSourceFileExist_Cached
```

<a id="sym-1069639"></a>

## SSkeletalLODActions::IsNeedApplyLODChange

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 338 · function

```
bool SSkeletalLODActions::IsNeedApplyLODChange() const
```

AST · строки 338–348

```
340 Объявляет — TSharedPtr<IPersonaToolkit> SharedToolkit = PersonaToolkit.Pin();
341 Если (SharedToolkit.IsValid())
343   Объявляет — USkeletalMesh* SkeletalMesh = SharedToolkit->GetMesh();
345   Возвращает LODSettingsChanged(SkeletalMesh, LODIndex)
347 Возвращает false
```

<a id="sym-1069640"></a>

## SSkeletalLODActions::CanRemoveGeometry

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 350 · function

```
bool SSkeletalLODActions::CanRemoveGeometry() const
```

AST · строки 350–360

```
352 Объявляет — TSharedPtr<IPersonaToolkit> SharedToolkit = PersonaToolkit.Pin();
353 Если (SharedToolkit.IsValid())
355   Объявляет — USkeletalMesh* SkeletalMesh = SharedToolkit->GetMesh();
357   Возвращает SkeletalMesh->IsValidLODIndex(LODIndex) && SkeletalMesh->HasMeshDescription(LODIndex)
359 Возвращает false
```

<a id="sym-1069641"></a>

## SSkeletalLODActions::LODSettingsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 363 · function

```
bool SSkeletalLODActions::LODSettingsChanged(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

AST · строки 363–397

```
365 Если (!SkeletalMesh || SkeletalMesh->IsCompiling())
367   Возвращает false
369 Объявляет — FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LODIndex);
370 Если (LODInfo == nullptr)
372   Возвращает false
374 Объявляет — bool bValidLODSettings = false;
375 Если (SkeletalMesh->GetLODSettings() != nullptr)
377   Объявляет — const int32 NumSettings = FMath::Min(SkeletalMesh->GetLODSettings()->GetNumberOfSettings(), SkeletalMesh->GetLODNum());
378   Если (LODIndex < NumSettings)
380     Записывает в bValidLODSettings значение true
384 Объявляет — const FSkeletalMeshLODGroupSettings* SkeletalMeshLODGroupSettings = bValidLODSettings ? &SkeletalMesh->GetLODSettings()->GetSettingsForLODLevel(LODIndex) : nullptr;
386 Объявляет — FGuid BuildGUID = LODInfo->ComputeDeriveDataCacheKey(SkeletalMeshLODGroupSettings);
387 Если (LODInfo->BuildGUID != BuildGUID)
389   Возвращает true
391 Иначе
391   Если (!SkeletalMesh->GetImportedModel() || !(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex)))
394     Возвращает false
396 Возвращает SkeletalMesh->GetImportedModel()->LODModels[LODIndex].BuildStringID != SkeletalMesh->GetImportedModel()->LODModels[LODIndex].GetLODModelDeriveDataKey()
```

<a id="sym-1069642"></a>

## SSkeletalLODActions::Construct

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 418 · function

```
void SSkeletalLODActions::Construct(const FArguments & InArgs)
```

AST · строки 418–533

```
420 Записывает в LODIndex значение InArgs._LODIndex
421 Записывает в PersonaToolkit значение InArgs._PersonaToolkit
422 Записывает в ButtonFlags значение InArgs._ButtonFlags
423 Записывает в MeshDescriptionReferenceIDString значение InArgs._MeshDescriptionReferenceIDString
424 Записывает в OnApplyLODChangeClicked значение InArgs._OnApplyLODChangeClicked
425 Записывает в OnRemoveLODClicked значение InArgs._OnRemoveLODClicked
426 Записывает в OnRemoveGeometryClicked значение InArgs._OnRemoveGeometryClicked
427 Записывает в OnReimportClicked значение InArgs._OnReimportClicked
428 Записывает в OnReimportNewFileClicked значение InArgs._OnReimportNewFileClicked
429 Записывает в BuildAvailable значение InArgs._BuildAvailable
431 Объявляет — TSharedPtr<SUniformWrapPanel> WrapBox;
432 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(WrapBox, SUniformWrapPanel) //.UseAllottedSize(true) ] ]
443 Если (OnApplyLODChangeClicked.IsBound() && EnumHasAllFlags(ButtonFlags, EButtonFlags::Generate))
445   Объявляет — FText ButtonNameText = BuildAvailable ? LOCTEXT("ApplyLODChange", "Apply Changes") : LOCTEXT("RegenerateLOD", "Regenerate LOD");
446   Операция — WrapBox->AddSlot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(OnApplyLODChangeClicked) .IsEnabled(this, &SSkeletalLODActions::IsNeedApplyLODChange) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(ButtonNameText) ] ]
461 Если (OnRemoveLODClicked.IsBound() && EnumHasAllFlags(ButtonFlags, EButtonFlags::RemoveLOD))
463   Операция — WrapBox->AddSlot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(OnRemoveLODClicked) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RemoveLOD", "Remove this LOD")) ] ]
477 Если (OnRemoveGeometryClicked.IsBound() && EnumHasAllFlags(ButtonFlags, EButtonFlags::RemoveGeometry))
479   Операция — WrapBox->AddSlot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("RemoveGeometryTooltip", "Remove the geometry stored on this LOD. The LOD will instead be automatically generated, based on another LOD.")) .IsEnabled(this, &SSkeletalLODActions::CanRemoveGeometry) .OnClicked(OnRemoveGeometryClicked) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RemoveGeometry", "Remove Geometry")) ] ]
495 Если (OnReimportClicked.IsBound() && EnumHasAllFlags(ButtonFlags, EButtonFlags::Reimport))
497   Операция — WrapBox->AddSlot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(this, &SSkeletalLODActions::GetReimportButtonToolTipText) .IsEnabled(this, &SSkeletalLODActions::CanReimportFromSource) .OnClicked(OnReimportClicked) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ReimportLOD", "Reimport")) ] ]
513 Если (OnReimportNewFileClicked.IsBound() && EnumHasAllFlags(ButtonFlags, EButtonFlags::ReimportNewFile))
515   Операция — WrapBox->AddSlot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(this, &SSkeletalLODActions::GetReimportButtonNewFileToolTipText) .OnClicked(OnReimportNewFileClicked) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ReimportLOD_NewFile", "Reimport (New File)")) ] ]
531 Объявляет — const float LODTimeOffset = 1.0f / 30.0f;
532 Вызывает RegisterActiveTimer(1.0f + LODTimeOffset * LODIndex, FWidgetActiveTimerDelegate::CreateSP(this, &SSkeletalLODActions::RefreshExistFlag))
```

<a id="sym-1069643"></a>

## FSkeletalMeshReductionSettingsLayout::FSkeletalMeshReductionSettingsLayout

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 539 · function

```
FSkeletalMeshReductionSettingsLayout::FSkeletalMeshReductionSettingsLayout(FSkeletalMeshOptimizationSettings & InReductionSettings,bool InbIsLODModelbuildDataAvailable,int32 InLODIndex,FIsLODSettingsEnabledDelegate InIsLODSettingsEnabledDelegate,FModifyMeshLODSettingsDelegate InModifyMeshLODSettingsDelegate)
```

AST · строки 539–551

```
540 Инициализирует — : ReductionSettings(InReductionSettings) , bIsLODModelbuildDataAvailable(InbIsLODModelbuildDataAvailable) , LODIndex(InLODIndex) , IsLODSettingsEnabledDelegate(InIsLODSettingsEnabledDelegate) , ModifyMeshLODSettingsDelegate(InModifyMeshLODSettingsDelegate) , EnumReductionMethod(nullptr) , EnumImportance(nullptr) , EnumTerminationCriterion(nullptr)
550 Вызывает check(IsLODSettingsEnabledDelegate.IsBound())
```

<a id="sym-1069644"></a>

## FSkeletalMeshReductionSettingsLayout::GenerateHeaderRowContent

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 554 · function

```
void FSkeletalMeshReductionSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 554–562

```
556 Операция — NodeRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SkeletalMeshReductionSettings", "Reduction Settings")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1069645"></a>

## FSkeletalMeshReductionSettingsLayout::GenerateChildContent

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 564 · function

```
void FSkeletalMeshReductionSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 564–914

```
567 Если (EnumReductionMethod == nullptr)
569   Записывает в EnumReductionMethod значение FindObject<UEnum>(nullptr, TEXT("/Script/Engine.SkeletalMeshOptimizationType"), EFindObjectFlags::ExactClass)
571 Если (EnumImportance == nullptr)
573   Записывает в EnumImportance значение FindObject<UEnum>(nullptr, TEXT("/Script/Engine.SkeletalMeshOptimizationImportance"), EFindObjectFlags::ExactClass)
575 Если (EnumTerminationCriterion == nullptr)
577   Записывает в EnumTerminationCriterion значение FindObject<UEnum>(nullptr, TEXT("/Script/Engine.SkeletalMeshTerminationCriterion"), EFindObjectFlags::ExactClass)
580 Объявляет — bool bUseThirdPartyUI = !UseNativeReductionTool();
582 Если (bUseThirdPartyUI)
584   Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ReductionReductionMethod", "Reduction_ReductionMethod") ) .RowTag(TEXT("ReductionMethod")) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("ReductionMethod", "Reduction Method")) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ] .ValueContent() [ SNew(SComboButton) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) .OnGetMenuContent(this, &FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu) .VAlign(VAlign_Center) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSkeletalMeshReductionSettingsLayout::GetReductionMethodText) ] ]
609   Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("PercentTriangles_Row", "Triangle Percentage"), LOCTEXT("PercentTriangles", "Percent of Triangles"), LOCTEXT("PercentTriangles_DeviationToolTip", "The percentage of triangles to retain as a ratio, e.g. 0.1 indicates 10 percent."), TEXT("PercentTriangles"), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumTrianglesPercentage), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumTrianglesPercentage)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::GetVisibiltyIfCurrentReductionMethodIsNot, SMOT_MaxDeviation)))
620   Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("Accuracy_Row", "Accuracy Percentage"), LOCTEXT("PercentAccuracy", "Accuracy Percentage"), LOCTEXT("PercentAccuracy_ToolTip", "The simplification uses this as how much deviate from source mesh. Better works with hard surface meshes."), TEXT("PercentAccuracy"), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetAccuracyPercentage), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetAccuracyPercentage)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::GetVisibiltyIfCurrentReductionMethodIsNot, SMOT_NumOfTriangles)))
632   Объявляет — auto AddImportanceRow = [this, &ChildrenBuilder](const FText RowTitleText, const FText RowNameContentText, FName RowTag, const EImportanceType ImportanceType) { ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ] .ValueContent() [ SNew(SComboButton) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) .OnGetMenuContent(this, &FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu, ImportanceType) .VAlign(VAlign_Center) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSkeletalMeshReductionSettingsLayout::GetReductionImportanceText, ImportanceType) ] ]; };
659   Вызывает AddImportanceRow(LOCTEXT("ReductionSilhouetteImportance", "Reduction_SilhouetteImportance"), LOCTEXT("SilhouetteImportance", "Silhouette"), TEXT("SilhouetteImportance"), ID_Silhouette)
660   Вызывает AddImportanceRow(LOCTEXT("ReductionTextureImportance", "Reduction_TextureImportance"), LOCTEXT("TextureImportance", "Texture"), TEXT("TextureImportance"), ID_Texture)
661   Вызывает AddImportanceRow(LOCTEXT("ReductionShadingImportance", "Reduction_ShadingImportance"), LOCTEXT("ShadingImportance", "Shading"), TEXT("ShadingImportance"), ID_Shading)
662   Вызывает AddImportanceRow(LOCTEXT("ReductionSkinningImportance", "Reduction_SkinningImportance"), LOCTEXT("SkinningImportance", "Skinning"), TEXT("SkinningImportance"), ID_Skinning)
664   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("RemapMorphTargets_Row", "RemapMorphTargets"), LOCTEXT("RemapMorphTargets_RowNameContent", "Remap Morph Targets"), LOCTEXT("RemapMorphTargets_RowNameContentTooltip", "Remap the morph targets from the base LOD onto the reduce LOD."), TEXT("RemapMorphTargets"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetRemapMorphTargets), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetRemapMorphTargets))
672   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("RecalcNormals_Row", "Recalculate Normals"), LOCTEXT("RecalcNormals_RowNameContent", "Recompute Normal"), LOCTEXT("RecalcNormals_RowNameContentTooltip", "Whether Normal smoothing groups should be preserved. If true then Hard Edge Angle (NormalsThreshold) is used."), TEXT("RecalcNormals"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::ShouldRecomputeNormals), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::OnRecomputeNormalsChanged))
680   Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("NormalsThreshold_Row", "Normals Threshold"), LOCTEXT("NormalsThreshold_RowNameContent", "Hard Edge Angle"), LOCTEXT("NormalsThreshold_RowNameContentToolTip", "If the angle between two triangles are above this value, the normals will not be smooth over the edge between those two triangles. Set in degrees. This is only used when Recalculate Normals is set to true."), TEXT("NormalsThreshold"), 0.0f, 360.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNormalsThreshold), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNormalsThreshold))
690   Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("WeldingThreshold_Row", "Welding Threshold"), LOCTEXT("WeldingThreshold_RowNameContent", "Welding Threshold"), LOCTEXT("WeldingThreshold_RowNameContentToolTip", "The welding threshold distance.Vertices under this distance will be welded."), TEXT("WeldingThreshold"), 0.0f, 1000.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetWeldingThreshold), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetWeldingThreshold))
700   Вызывает AddIntegerRow(ChildrenBuilder, LOCTEXT("MaxBonesPerVertex_Row", "MaxBonesPerVertex"), LOCTEXT("MaxBonesPerVertex", "Max Bones Influence"), LOCTEXT("MaxBonesPerVertex_ToolTip", "Maximum number of bones that can be assigned to each vertex."), TEXT("MaxBonesPerVertex"), 1, MAX_TOTAL_INFLUENCES, FGetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetMaxBonesPerVertex), FSetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetMaxBonesPerVertex))
710 Иначе
712   Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ReductionTerminationCriterion", "Reduction_TerminationCriterion") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("TerminationCriterion", "Termination Criterion")) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ] .ValueContent() [ SNew(SComboButton) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) .OnGetMenuContent(this, &FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu) .VAlign(VAlign_Center) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSkeletalMeshReductionSettingsLayout::GetReductionTerminationCriterionText) ] ]
737   Объявляет — FDetailWidgetRow& TrianglePercentRow = AddFloatRow(ChildrenBuilder, LOCTEXT("PercentTriangles_Row", "Triangle Percentage"), LOCTEXT("PercentTriangles", "Percent of Triangles"), LOCTEXT("PercentTriangles_ToolTip", "The simplification uses this percentage of source mesh's triangle count as a target."), TEXT("PercentTriangles"), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumTrianglesPercentage), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumTrianglesPercentage));
747   Вызывает SetPercentAndAbsoluteVisibility(TrianglePercentRow, SMTC_NumOfTriangles, SMTC_TriangleOrVert)
751   Объявляет — FDetailWidgetRow& VerticesPercentRow = AddFloatRow(ChildrenBuilder, LOCTEXT("Percentvertices_Row", "Vertices Percentage"), LOCTEXT("PercentVertices", "Percent of Vertices"), LOCTEXT("PercentVertices_ToolTip", "The percentage of vertices to retain as a ratio, e.g. 0.1 indicates 10 percent."), TEXT("PercentVertices"), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumVerticesPercentage), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumVerticesPercentage));
761   Вызывает SetPercentAndAbsoluteVisibility(VerticesPercentRow, SMTC_NumOfVerts, SMTC_TriangleOrVert)
765   Объявляет — FDetailWidgetRow& MaxTrianglesRow = AddIntegerRow(ChildrenBuilder, LOCTEXT("MaxTriangles_Row", "Max Number of Triangles"), LOCTEXT("MaxTriangles", "Max Triangles Count"), LOCTEXT("MaxTriangles_ToolTip", "The maximum number of triangles to retain."), TEXT("MaxTriangles"), 0, INT_MAX, FGetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesCount), FSetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesCount));
775   Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_AbsNumOfTriangles, SMTC_AbsTriangleOrVert };
781   Вызывает MaxTrianglesRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs, VizList)))
786   Объявляет — FDetailWidgetRow& MaxVerticesRow = AddIntegerRow(ChildrenBuilder, LOCTEXT("MaxVertices_Row", "Max Number of Vertices"), LOCTEXT("MaxVertices", "Max Vertex Count"), LOCTEXT("MaxVertices_ToolTip", "The maximum number of vertices to retain."), TEXT("MaxVertices"), 0, INT_MAX, FGetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesCount), FSetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesCount));
796   Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_AbsNumOfVerts, SMTC_AbsTriangleOrVert };
802   Вызывает MaxVerticesRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs, VizList)))
806   Объявляет — FDetailWidgetRow& MaxTrianglesRow = AddUnsignedIntegerRow(ChildrenBuilder, LOCTEXT("MaxTrianglesPercentage_Row", "Max Number of Triangles"), LOCTEXT("MaxTrianglesPercentage", "Max Triangles Count"), LOCTEXT("MaxTrianglesPercentage_ToolTip", "The maximum number of triangles to retain when using percentage criterion."), TEXT("MaxTrianglesPercentage"), 0, MAX_uint32, FGetUnsignedIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesPercentageCount), FSetUnsignedIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesPercentageCount));
816   Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_NumOfTriangles };
821   Вызывает MaxTrianglesRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs, VizList)))
826   Объявляет — FDetailWidgetRow& MaxVerticesRow = AddUnsignedIntegerRow(ChildrenBuilder, LOCTEXT("MaxVerticesPercentage_Row", "Max Number of Vertices"), LOCTEXT("MaxVerticesPercentage", "Max Vertex Count"), LOCTEXT("MaxVerticesPercentage_ToolTip", "The maximum number of vertices to retain when using percentage criterion."), TEXT("MaxVerticesPercentage"), 0, MAX_uint32, FGetUnsignedIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesPercentageCount), FSetUnsignedIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesPercentageCount));
836   Объявляет — const TArray< SkeletalMeshTerminationCriterion > VizList = { SMTC_NumOfVerts };
841   Вызывает MaxVerticesRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs, VizList)))
844   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("RemapMorphTargets_Row", "RemapMorphTargets"), LOCTEXT("RemapMorphTargets_RowNameContent", "Remap Morph Targets"), LOCTEXT("RemapMorphTargets_RowNameContentTooltip", "Remap the morph targets from the base LOD onto the reduce LOD."), TEXT("RemapMorphTargets"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetRemapMorphTargets), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetRemapMorphTargets))
852   Вызывает AddIntegerRow(ChildrenBuilder, LOCTEXT("MaxBonesPerVertex_Row", "MaxBonesPerVertex"), LOCTEXT("MaxBonesPerVertex", "Max Bones Influence"), LOCTEXT("MaxBonesPerVertex_ToolTip", "Maximum number of bones that can be assigned to each vertex."), TEXT("MaxBonesPerVertex"), 1, INT_MAX, FGetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetMaxBonesPerVertex), FSetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetMaxBonesPerVertex))
862   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("EnforceBoneBoundaries_Row", "EnforceBoneBoundaries"), LOCTEXT("EnforceBoneBoundaries_RowNameContent", "Enforce Bone Boundaries"), LOCTEXT("EnforceBoneBoundaries_RowNameContentTooltip", "Penalize edge collapse between vertices that have different major bones.  This will help articulated segments like tongues but can lead to undesirable results under extreme simplification."), TEXT("EnforceBoneBoundaries"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetEnforceBoneBoundaries), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetEnforceBoneBoundaries))
870   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("MergeCoincidentVertBones_Row", "MergeCoincidentVertBones"), LOCTEXT("MergeCoincidentVertBones_RowNameContent", "Merge Coincident Vertices Bones"), LOCTEXT("MergeCoincidentVertBones_RowNameContentTooltip", "If enabled this option make sure vertices that share the same location (e.g. UV boundaries) have the same bone weights. This can fix cracks when the characters animate."), TEXT("MergeCoincidentVertBones"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetMergeCoincidentVertBones), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetMergeCoincidentVertBones))
878   Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("VolumeImportance_Row", "Volume Importance"), LOCTEXT("VolumeImportance", "Volumetric Correction"), LOCTEXT("VolumeImportance_ToolTip", "Default value of 1 attempts to preserve volume.  Smaller values will loose volume by flattening curved surfaces, and larger values will accentuate curved surfaces."), TEXT("VolumeImportance"), 0.0f, 2.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetVolumeImportance), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetVolumeImportance))
888   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("LockEdges_Row", "LockEdges"), LOCTEXT("LockEdges_RowNameContent", "Lock Mesh Edges"), LOCTEXT("LockEdges_RowNameContentTooltip", "Preserve cuts in the mesh surface by locking vertices in place.  Increases the quality of the simplified mesh at edges at the cost of more triangles."), TEXT("LockEdges"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetLockEdges), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetLockEdges))
896   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("LockColorBoundaries_Row", "LockColorBoundaries"), LOCTEXT("LockColorBoundaries_RowNameContent", "Lock Vertex Color Boundaries"), LOCTEXT("LockColorBoundaries_RowNameContentTooltip", "Locking edges that connect two vertex colors.  Increases the quality of the simplified mesh at edges at the cost of more triangles."), TEXT("LockColorBoundaries"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetLockColorBounaries), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetLockColorBounaries))
904   Вызывает AddBoolRow(ChildrenBuilder, LOCTEXT("ImproveTrianglesForCloth_Row", "ImproveTrianglesForCloth"), LOCTEXT("ImproveTrianglesForCloth_RowNameContent", "Improve Triangles For Cloth"), LOCTEXT("ImproveTrianglesForCloth_RowNameContentTooltip", "Better distribution of triangles on 2d meshes, such as flat cloth, but at the cost of potentially worse UVs in those areas.  This generally has little or no effect for mesh regions that aren't laid out on a plane intersecting the origin such as the xy-plane. When this is disabled, the planar regions may simplify to fewer large triangles."), TEXT("ImproveTrianglesForCloth"), FGetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetImproveTrianglesForCloth), FSetCheckBoxStateDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetImproveTrianglesForCloth))
913 Вызывает AddBaseLODRow(ChildrenBuilder)
```

<a id="sym-1069646"></a>

## FSkeletalMeshReductionSettingsLayout::GenerateChildContent::__anon0bb9ef680302

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 633 · function

```
FSkeletalMeshReductionSettingsLayout::GenerateChildContent::__anon0bb9ef680302(const FText RowTitleText, const FText RowNameContentText, FName RowTag, const EImportanceType ImportanceType)
```

Лямбда AST · строки 633–657

```
632 Захват лямбды — [this, &ChildrenBuilder]
634 Операция — ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ] .ValueContent() [ SNew(SComboButton) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) .OnGetMenuContent(this, &FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu, ImportanceType) .VAlign(VAlign_Center) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FSkeletalMeshReductionSettingsLayout::GetReductionImportanceText, ImportanceType) ] ]
```

<a id="sym-1069647"></a>

## FSkeletalMeshReductionSettingsLayout::IsReductionEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 916 · function

```
bool FSkeletalMeshReductionSettingsLayout::IsReductionEnabled() const
```

AST · строки 916–919

```
918 Возвращает IsLODSettingsEnabledDelegate.IsBound() ? IsLODSettingsEnabledDelegate.Execute(LODIndex) : false
```

<a id="sym-1069648"></a>

## FSkeletalMeshReductionSettingsLayout::AddFloatRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 921 · function

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddFloatRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,FName RowTag,const float MinSliderValue,const float MaxSliderValue,FGetFloatDelegate GetterDelegate,FSetFloatDelegate SetterDelegate)
```

Границы Ctags · строки 921–987

```
923 Объявляет — int32 SliderDataIndex = SliderStateDataArray.Num();
924 Объявляет — FSliderStateData& SliderData = SliderStateDataArray.AddDefaulted_GetRef();
925 Записывает в SliderData.bSliderActiveMode значение false
927 Объявляет — auto BeginSliderMovementHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = true; SliderStateDataArray[SliderDataIndex].MovementValueFloat = GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f; };
934 Объявляет — auto EndSliderMovementHelperFunc = [SetterDelegate, SliderDataIndex, this](float Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = false; SliderStateDataArray[SliderDataIndex].MovementValueFloat = 0.0f; SetterDelegate.ExecuteIfBound(Value); };
942 Объявляет — auto SetValueHelperFunc = [SetterDelegate, SliderDataIndex, this](float Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { SliderStateDataArray[SliderDataIndex].MovementValueFloat = Value; } else { SetterDelegate.ExecuteIfBound(Value); } };
955 Объявляет — auto GetValueHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { return SliderStateDataArray[SliderDataIndex].MovementValueFloat; } return GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f; };
965 Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .ToolTipText(RowNameContentTootlipText) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(MinSliderValue) .MaxValue(MaxSliderValue) .Value_Lambda(GetValueHelperFunc) .OnValueChanged_Lambda(SetValueHelperFunc) .OnBeginSliderMovement_Lambda(BeginSliderMovementHelperFunc) .OnEndSliderMovement_Lambda(EndSliderMovementHelperFunc) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ];
986 Возвращает Row
```

<a id="sym-1069649"></a>

## FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680402

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 928 · function

```
FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680402()
```

Лямбда AST · строки 928–932

```
927 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
929 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
930 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение true
931 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueFloat значение GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f
```

<a id="sym-1069650"></a>

## FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680502

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 935 · function

```
FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680502(float Value)
```

Лямбда AST · строки 935–940

```
934 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
936 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
937 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение false
938 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueFloat значение 0.0f
939 Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069651"></a>

## FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680602

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 943 · function

```
FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680602(float Value)
```

Лямбда AST · строки 943–953

```
942 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
944 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
945 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
947   Записывает в SliderStateDataArray[SliderDataIndex].MovementValueFloat значение Value
949 Иначе
951   Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069652"></a>

## FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680702

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 956 · function

```
FSkeletalMeshReductionSettingsLayout::AddFloatRow::__anon0bb9ef680702()
```

Лямбда AST · строки 956–963

```
955 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
957 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
958 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
960   Возвращает SliderStateDataArray[SliderDataIndex].MovementValueFloat
962 Возвращает GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f
```

<a id="sym-1069653"></a>

## FSkeletalMeshReductionSettingsLayout::AddBoolRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 989 · function

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddBoolRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentToolitipText,FName RowTag,FGetCheckBoxStateDelegate GetterDelegate,FSetCheckBoxStateDelegate SetterDelegate)
```

Границы Ctags · строки 989–1008

```
991 Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .ToolTipText(RowNameContentToolitipText) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([GetterDelegate]() {return GetterDelegate.IsBound() ? GetterDelegate.Execute() : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([SetterDelegate](ECheckBoxState Value) {SetterDelegate.ExecuteIfBound(Value); }) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ];
1007 Возвращает Row
```

<a id="sym-1069654"></a>

## FSkeletalMeshReductionSettingsLayout::AddBoolRow::__anon0bb9ef680802

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1003 · function

```
FSkeletalMeshReductionSettingsLayout::AddBoolRow::__anon0bb9ef680802()
```

Лямбда AST · строки 1003–1003

```
1003 Захват лямбды — [GetterDelegate]
1003 Возвращает GetterDelegate.IsBound() ? GetterDelegate.Execute() : ECheckBoxState::Unchecked
```

<a id="sym-1069655"></a>

## FSkeletalMeshReductionSettingsLayout::AddBoolRow::__anon0bb9ef680902

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1004 · function

```
FSkeletalMeshReductionSettingsLayout::AddBoolRow::__anon0bb9ef680902(ECheckBoxState Value)
```

Лямбда AST · строки 1004–1004

```
1004 Захват лямбды — [SetterDelegate]
1004 Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069656"></a>

## FSkeletalMeshReductionSettingsLayout::AddIntegerRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1010 · function

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddIntegerRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,FName RowTag,const int32 MinSliderValue,const int32 MaxSliderValue,FGetIntegerDelegate GetterDelegate,FSetIntegerDelegate SetterDelegate)
```

Границы Ctags · строки 1010–1076

```
1012 Объявляет — int32 SliderDataIndex = SliderStateDataArray.Num();
1013 Объявляет — FSliderStateData& SliderData = SliderStateDataArray.AddDefaulted_GetRef();
1014 Записывает в SliderData.bSliderActiveMode значение false
1016 Объявляет — auto BeginSliderMovementHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = true; SliderStateDataArray[SliderDataIndex].MovementValueInt = GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0; };
1023 Объявляет — auto EndSliderMovementHelperFunc = [SetterDelegate, SliderDataIndex, this](int32 Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = false; SliderStateDataArray[SliderDataIndex].MovementValueInt = 0; SetterDelegate.ExecuteIfBound(Value); };
1031 Объявляет — auto SetValueHelperFunc = [SetterDelegate, SliderDataIndex, this](int32 Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { SliderStateDataArray[SliderDataIndex].MovementValueInt = Value; } else { SetterDelegate.ExecuteIfBound(Value); } };
1044 Объявляет — auto GetValueHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { return SliderStateDataArray[SliderDataIndex].MovementValueInt; } return GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0; };
1054 Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .ToolTipText(RowNameContentTootlipText) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(MinSliderValue) .MaxValue(MaxSliderValue) .Value_Lambda(GetValueHelperFunc) .OnValueChanged_Lambda(SetValueHelperFunc) .OnBeginSliderMovement_Lambda(BeginSliderMovementHelperFunc) .OnEndSliderMovement_Lambda(EndSliderMovementHelperFunc) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ];
1075 Возвращает Row
```

<a id="sym-1069657"></a>

## FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680a02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1017 · function

```
FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680a02()
```

Лямбда AST · строки 1017–1021

```
1016 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1018 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1019 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение true
1020 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueInt значение GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0
```

<a id="sym-1069658"></a>

## FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680b02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1024 · function

```
FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680b02(int32 Value)
```

Лямбда AST · строки 1024–1029

```
1023 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1025 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1026 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение false
1027 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueInt значение 0
1028 Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069659"></a>

## FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680c02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1032 · function

```
FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680c02(int32 Value)
```

Лямбда AST · строки 1032–1042

```
1031 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1033 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1034 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1036   Записывает в SliderStateDataArray[SliderDataIndex].MovementValueInt значение Value
1038 Иначе
1040   Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069660"></a>

## FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680d02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1045 · function

```
FSkeletalMeshReductionSettingsLayout::AddIntegerRow::__anon0bb9ef680d02()
```

Лямбда AST · строки 1045–1052

```
1044 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1046 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1047 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1049   Возвращает SliderStateDataArray[SliderDataIndex].MovementValueInt
1051 Возвращает GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0
```

<a id="sym-1069661"></a>

## FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1078 · function

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,FName RowTag,const uint32 MinSliderValue,const uint32 MaxSliderValue,FGetUnsignedIntegerDelegate GetterDelegate,FSetUnsignedIntegerDelegate SetterDelegate)
```

Границы Ctags · строки 1078–1144

```
1080 Объявляет — uint32 SliderDataIndex = SliderStateDataArray.Num();
1081 Объявляет — FSliderStateData& SliderData = SliderStateDataArray.AddDefaulted_GetRef();
1082 Записывает в SliderData.bSliderActiveMode значение false
1084 Объявляет — auto BeginSliderMovementHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = true; SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt = GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0; };
1091 Объявляет — auto EndSliderMovementHelperFunc = [SetterDelegate, SliderDataIndex, this](int32 Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = false; SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt = 0; SetterDelegate.ExecuteIfBound(Value); };
1099 Объявляет — auto SetValueHelperFunc = [SetterDelegate, SliderDataIndex, this](uint32 Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt = Value; } else { SetterDelegate.ExecuteIfBound(Value); } };
1112 Объявляет — auto GetValueHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { return SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt; } return GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0; };
1122 Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .ToolTipText(RowNameContentTootlipText) ] .ValueContent() [ SNew(SSpinBox<uint32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(MinSliderValue) .MaxValue(MaxSliderValue) .Value_Lambda(GetValueHelperFunc) .OnValueChanged_Lambda(SetValueHelperFunc) .OnBeginSliderMovement_Lambda(BeginSliderMovementHelperFunc) .OnEndSliderMovement_Lambda(EndSliderMovementHelperFunc) .IsEnabled(this, &FSkeletalMeshReductionSettingsLayout::IsReductionEnabled) ];
1143 Возвращает Row
```

<a id="sym-1069662"></a>

## FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef680e02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1085 · function

```
FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef680e02()
```

Лямбда AST · строки 1085–1089

```
1084 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1086 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1087 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение true
1088 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt значение GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0
```

<a id="sym-1069663"></a>

## FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef680f02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1092 · function

```
FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef680f02(int32 Value)
```

Лямбда AST · строки 1092–1097

```
1091 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1093 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1094 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение false
1095 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt значение 0
1096 Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069664"></a>

## FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef681002

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1100 · function

```
FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef681002(uint32 Value)
```

Лямбда AST · строки 1100–1110

```
1099 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1101 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1102 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1104   Записывает в SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt значение Value
1106 Иначе
1108   Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069665"></a>

## FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef681102

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1113 · function

```
FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow::__anon0bb9ef681102()
```

Лямбда AST · строки 1113–1120

```
1112 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1114 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1115 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1117   Возвращает SliderStateDataArray[SliderDataIndex].MovementValueUnsignedInt
1119 Возвращает GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0
```

<a id="sym-1069666"></a>

## FSkeletalMeshReductionSettingsLayout::AddBaseLODRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1146 · function

```
void FSkeletalMeshReductionSettingsLayout::AddBaseLODRow(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1146–1166

```
1149 Если (LODIndex == 0)
1151   Завершает вызов без значения
1154 Объявляет — int32 MaxBaseLOD = bIsLODModelbuildDataAvailable ? LODIndex : LODIndex - 1;
1156 Вызывает AddIntegerRow(ChildrenBuilder, LOCTEXT("ReductionBaseLOD", "Reduction_BaseLOD"), LOCTEXT("BaseLOD", "Base LOD"), LOCTEXT("BaseLODTooltip", "Base LOD index to generate this LOD. By default, we generate from LOD 0"), TEXT("BaseLOD"), 0, MaxBaseLOD, FGetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::GetBaseLODValue), FSetIntegerDelegate::CreateRaw(this, &FSkeletalMeshReductionSettingsLayout::SetBaseLODValue))
```

<a id="sym-1069667"></a>

## FSkeletalMeshReductionSettingsLayout::SetPercentAndAbsoluteVisibility

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1168 · function

```
void FSkeletalMeshReductionSettingsLayout::SetPercentAndAbsoluteVisibility(FDetailWidgetRow & Row,SkeletalMeshTerminationCriterion FirstCriterion,SkeletalMeshTerminationCriterion SecondCriterion)
```

AST · строки 1168–1175

```
1170 Объявляет — TArray< SkeletalMeshTerminationCriterion > VizList;
1171 Вызывает VizList.Add(FirstCriterion)
1172 Вызывает VizList.Add(SecondCriterion)
1174 Вызывает Row.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs, VizList)))
```

<a id="sym-1069668"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1177 · function

```
TSharedRef<SWidget> FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu()
```

AST · строки 1177–1196

```
1179 Если (EnumReductionMethod == nullptr)
1181   Возвращает SNullWidget::NullWidget
1183 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1184 Объявляет — int32 EnumCount = EnumReductionMethod->NumEnums();
1186 Цикл — for (int32 EnumIndex = 0; EnumIndex < EnumCount - 1; ++EnumIndex)
1188   Объявляет — FText EnumName = EnumReductionMethod->GetDisplayNameTextByIndex(EnumIndex);
1189   Объявляет — FUIAction ReductionMethodAction(FExecuteAction::CreateLambda([this, EnumIndex]() { ReductionSettings.ReductionMethod = (SkeletalMeshOptimizationType)EnumReductionMethod->GetValueByIndex(EnumIndex); }));
1193   Вызывает MenuBuilder.AddMenuEntry(EnumName, FText::GetEmpty(), FSlateIcon(), ReductionMethodAction)
1195 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1069669"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu::__anon0bb9ef681202

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1190 · function

```
FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu::__anon0bb9ef681202()
```

Лямбда AST · строки 1190–1192

```
1189 Захват лямбды — [this, EnumIndex]
1191 Записывает в ReductionSettings.ReductionMethod значение (SkeletalMeshOptimizationType)EnumReductionMethod->GetValueByIndex(EnumIndex)
```

<a id="sym-1069670"></a>

## FSkeletalMeshReductionSettingsLayout::GetReductionMethodText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1198 · function

```
FText FSkeletalMeshReductionSettingsLayout::GetReductionMethodText() const
```

AST · строки 1198–1205

```
1200 Если (EnumReductionMethod == nullptr)
1202   Возвращает FText::GetEmpty()
1204 Возвращает EnumReductionMethod->GetDisplayNameTextByValue(ReductionSettings.ReductionMethod)
```

<a id="sym-1069671"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1207 · function

```
TSharedRef<SWidget> FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu(const EImportanceType Importance)
```

AST · строки 1207–1240

```
1209 Если (EnumImportance == nullptr)
1211   Возвращает SNullWidget::NullWidget
1213 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1214 Объявляет — int32 EnumCount = EnumImportance->NumEnums();
1216 Цикл — for (int32 EnumIndex = 0; EnumIndex < EnumCount - 1; ++EnumIndex)
1218   Объявляет — FText EnumName = EnumImportance->GetDisplayNameTextByIndex(EnumIndex);
1219   Объявляет — FUIAction ReductionMethodAction(FExecuteAction::CreateLambda([this, EnumIndex, Importance]() { switch(Importance) { case ID_Silhouette: ReductionSettings.SilhouetteImportance = (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex); break; case ID_Texture: ReductionSettings.TextureImportance = (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex); break; case ID_Shading: ReductionSettings.ShadingImportance = (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex); break; case ID_Skinning: ReductionSettings.SkinningImportance= (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex); break; } }));
1237   Вызывает MenuBuilder.AddMenuEntry(EnumName, FText::GetEmpty(), FSlateIcon(), ReductionMethodAction)
1239 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1069672"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu::__anon0bb9ef681302

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1220 · function

```
FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu::__anon0bb9ef681302()
```

Лямбда AST · строки 1220–1236

```
1219 Захват лямбды — [this, EnumIndex, Importance]
1221 Выбор ветви — switch(Importance)
1223   Ветка ID_Silhouette
1224     Записывает в ReductionSettings.SilhouetteImportance значение (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex)
1225     Выходит из ближайшего цикла или switch — break;
1226   Ветка ID_Texture
1227     Записывает в ReductionSettings.TextureImportance значение (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex)
1228     Выходит из ближайшего цикла или switch — break;
1229   Ветка ID_Shading
1230     Записывает в ReductionSettings.ShadingImportance значение (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex)
1231     Выходит из ближайшего цикла или switch — break;
1232   Ветка ID_Skinning
1233     Записывает в ReductionSettings.SkinningImportance значение (SkeletalMeshOptimizationImportance)EnumImportance->GetValueByIndex(EnumIndex)
1234     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1069673"></a>

## FSkeletalMeshReductionSettingsLayout::GetReductionImportanceText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1242 · function

```
FText FSkeletalMeshReductionSettingsLayout::GetReductionImportanceText(const EImportanceType Importance) const
```

AST · строки 1242–1260

```
1244 Если (EnumImportance == nullptr)
1246   Возвращает FText::GetEmpty()
1248 Выбор ветви — switch (Importance)
1250   Ветка ID_Silhouette
1251     Возвращает EnumImportance->GetDisplayNameTextByValue(ReductionSettings.SilhouetteImportance)
1252   Ветка ID_Texture
1253     Возвращает EnumImportance->GetDisplayNameTextByValue(ReductionSettings.TextureImportance)
1254   Ветка ID_Shading
1255     Возвращает EnumImportance->GetDisplayNameTextByValue(ReductionSettings.ShadingImportance)
1256   Ветка ID_Skinning
1257     Возвращает EnumImportance->GetDisplayNameTextByValue(ReductionSettings.SkinningImportance)
1259 Возвращает FText::GetEmpty()
```

<a id="sym-1069674"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1262 · function

```
TSharedRef<class SWidget> FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu()
```

AST · строки 1262–1285

```
1264 Если (EnumTerminationCriterion == nullptr)
1266   Возвращает SNullWidget::NullWidget
1268 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1269 Объявляет — int32 EnumCount = EnumTerminationCriterion->NumEnums();
1271 Цикл — for (int32 EnumIndex = 0; EnumIndex < EnumCount - 1; ++EnumIndex)
1273   Объявляет — FText EnumName = EnumTerminationCriterion->GetDisplayNameTextByIndex(EnumIndex);
1274   Объявляет — FUIAction ReductionAction(FExecuteAction::CreateLambda([this, EnumIndex]() { FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetTerminationCriterionLOD", "LOD{0} reduction settings: termination criterion changed"), LODIndex); FScopedTransaction Transaction(TransactionText); ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex); ReductionSettings.TerminationCriterion = (SkeletalMeshTerminationCriterion)EnumTerminationCriterion->GetValueByIndex(EnumIndex); }));
1282   Вызывает MenuBuilder.AddMenuEntry(EnumName, FText::GetEmpty(), FSlateIcon(), ReductionAction)
1284 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1069675"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu::__anon0bb9ef681402

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1275 · function

```
FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu::__anon0bb9ef681402()
```

Лямбда AST · строки 1275–1281

```
1274 Захват лямбды — [this, EnumIndex]
1276 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetTerminationCriterionLOD", "LOD{0} reduction settings: termination criterion changed"), LODIndex);
1277 Объявляет — FScopedTransaction Transaction(TransactionText);
1278 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1280 Записывает в ReductionSettings.TerminationCriterion значение (SkeletalMeshTerminationCriterion)EnumTerminationCriterion->GetValueByIndex(EnumIndex)
```

<a id="sym-1069676"></a>

## FSkeletalMeshReductionSettingsLayout::GetReductionTerminationCriterionText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1287 · function

```
FText FSkeletalMeshReductionSettingsLayout::GetReductionTerminationCriterionText() const
```

AST · строки 1287–1294

```
1289 Если (EnumTerminationCriterion == nullptr)
1291   Возвращает FText::GetEmpty()
1293 Возвращает EnumTerminationCriterion->GetDisplayNameTextByValue(ReductionSettings.TerminationCriterion)
```

<a id="sym-1069677"></a>

## FSkeletalMeshReductionSettingsLayout::UseNativeReductionTool

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1296 · function

```
bool FSkeletalMeshReductionSettingsLayout::UseNativeReductionTool() const
```

AST · строки 1296–1307

```
1298 Если (IMeshReduction* SkeletalReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetSkeletalMeshReductionInterface())
1300   Объявляет — FString ModuleVersionString = SkeletalReductionModule->GetVersionString();
1302   Объявляет — TArray<FString> SplitVersionString;
1303   Вызывает ModuleVersionString.ParseIntoArray(SplitVersionString, TEXT("_"), true)
1304   Возвращает SplitVersionString[0].Equals("QuadricSkeletalMeshReduction")
1306 Возвращает false
```

<a id="sym-1069678"></a>

## FSkeletalMeshReductionSettingsLayout::GetVisibiltyIfCurrentReductionMethodIsNot

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1309 · function

```
EVisibility FSkeletalMeshReductionSettingsLayout::GetVisibiltyIfCurrentReductionMethodIsNot(SkeletalMeshOptimizationType ReductionType) const
```

AST · строки 1309–1316

```
1311 Если (ReductionSettings.ReductionMethod != ReductionType)
1313   Возвращает EVisibility::Visible
1315 Возвращает EVisibility::Hidden
```

<a id="sym-1069679"></a>

## FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1318 · function

```
EVisibility FSkeletalMeshReductionSettingsLayout::ShowIfCurrentCriterionIs(TArray<SkeletalMeshTerminationCriterion> TerminationCriterionArray) const
```

AST · строки 1318–1325

```
1320 Если (TerminationCriterionArray.Contains(ReductionSettings.TerminationCriterion))
1322   Возвращает EVisibility::Visible
1324 Возвращает EVisibility::Hidden
```

<a id="sym-1069680"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumTrianglesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1327 · function

```
float FSkeletalMeshReductionSettingsLayout::GetNumTrianglesPercentage() const
```

AST · строки 1327–1330

```
1329 Возвращает ReductionSettings.NumOfTrianglesPercentage
```

<a id="sym-1069681"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumTrianglesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1332 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNumTrianglesPercentage(float Value)
```

AST · строки 1332–1342

```
1334 Если (ReductionSettings.NumOfTrianglesPercentage != Value)
1336   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetNumTrianglePercentLOD", "LOD{0} reduction settings: percent of triangles changed"), LODIndex);
1337   Объявляет — FScopedTransaction Transaction(TransactionText);
1338   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1340   Записывает в ReductionSettings.NumOfTrianglesPercentage значение Value
```

<a id="sym-1069682"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumVerticesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1344 · function

```
float FSkeletalMeshReductionSettingsLayout::GetNumVerticesPercentage() const
```

AST · строки 1344–1347

```
1346 Возвращает ReductionSettings.NumOfVertPercentage
```

<a id="sym-1069683"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumVerticesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1349 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNumVerticesPercentage(float Value)
```

AST · строки 1349–1359

```
1351 Если (ReductionSettings.NumOfVertPercentage != Value)
1353   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetNumVerticePercentLOD", "LOD{0} reduction settings: percent of vertices changed"), LODIndex);
1354   Объявляет — FScopedTransaction Transaction(TransactionText);
1355   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1357   Записывает в ReductionSettings.NumOfVertPercentage значение Value
```

<a id="sym-1069684"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1361 · function

```
int32 FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesCount() const
```

AST · строки 1361–1364

```
1363 Возвращает ReductionSettings.MaxNumOfTriangles
```

<a id="sym-1069685"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1366 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesCount(int32 Value)
```

AST · строки 1366–1376

```
1368 Если (ReductionSettings.MaxNumOfTriangles != Value)
1370   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetMaxTriangleCountLOD", "LOD{0} reduction settings: max triangles count changed"), LODIndex);
1371   Объявляет — FScopedTransaction Transaction(TransactionText);
1372   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1374   Записывает в ReductionSettings.MaxNumOfTriangles значение Value
```

<a id="sym-1069686"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1378 · function

```
int32 FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesCount() const
```

AST · строки 1378–1381

```
1380 Возвращает ReductionSettings.MaxNumOfVerts
```

<a id="sym-1069687"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1383 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesCount(int32 Value)
```

AST · строки 1383–1393

```
1385 Если (ReductionSettings.MaxNumOfVerts != Value)
1387   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetMaxVertexCountLOD", "LOD{0} reduction settings: max vertex count changed"), LODIndex);
1388   Объявляет — FScopedTransaction Transaction(TransactionText);
1389   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1391   Записывает в ReductionSettings.MaxNumOfVerts значение Value
```

<a id="sym-1069688"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1395 · function

```
uint32 FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesPercentageCount() const
```

AST · строки 1395–1398

```
1397 Возвращает ReductionSettings.MaxNumOfTrianglesPercentage
```

<a id="sym-1069689"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1400 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesPercentageCount(uint32 Value)
```

AST · строки 1400–1410

```
1402 Если (ReductionSettings.MaxNumOfTrianglesPercentage != Value)
1404   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetMaxTrianglePercentageCountLOD", "LOD{0} reduction settings: max triangles percentage count changed"), LODIndex);
1405   Объявляет — FScopedTransaction Transaction(TransactionText);
1406   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1408   Записывает в ReductionSettings.MaxNumOfTrianglesPercentage значение Value
```

<a id="sym-1069690"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1412 · function

```
uint32 FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesPercentageCount() const
```

AST · строки 1412–1415

```
1414 Возвращает ReductionSettings.MaxNumOfVertsPercentage
```

<a id="sym-1069691"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1417 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesPercentageCount(uint32 Value)
```

AST · строки 1417–1427

```
1419 Если (ReductionSettings.MaxNumOfVertsPercentage != Value)
1421   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetMaxVertexPercentageCountLOD", "LOD{0} reduction settings: max vertex percentage count changed"), LODIndex);
1422   Объявляет — FScopedTransaction Transaction(TransactionText);
1423   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1425   Записывает в ReductionSettings.MaxNumOfVertsPercentage значение Value
```

<a id="sym-1069692"></a>

## FSkeletalMeshReductionSettingsLayout::GetAccuracyPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1429 · function

```
float FSkeletalMeshReductionSettingsLayout::GetAccuracyPercentage() const
```

AST · строки 1429–1432

```
1431 Возвращает ReductionSettings.MaxDeviationPercentage
```

<a id="sym-1069693"></a>

## FSkeletalMeshReductionSettingsLayout::SetAccuracyPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1433 · function

```
void FSkeletalMeshReductionSettingsLayout::SetAccuracyPercentage(float Value)
```

AST · строки 1433–1443

```
1435 Если (ReductionSettings.MaxDeviationPercentage != Value)
1437   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetAccuracyPercentageLOD", "LOD{0} reduction settings: accuracy percentage changed"), LODIndex);
1438   Объявляет — FScopedTransaction Transaction(TransactionText);
1439   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1441   Записывает в ReductionSettings.MaxDeviationPercentage значение Value
```

<a id="sym-1069694"></a>

## FSkeletalMeshReductionSettingsLayout::ShouldRecomputeNormals

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1445 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::ShouldRecomputeNormals() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bRecalcNormals. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1445–1448

```
1447 Возвращает ReductionSettings.bRecalcNormals ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069695"></a>

## FSkeletalMeshReductionSettingsLayout::OnRecomputeNormalsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1450 · function

```
void FSkeletalMeshReductionSettingsLayout::OnRecomputeNormalsChanged(ECheckBoxState NewState)
```

AST · строки 1450–1457

```
1452 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedOnComputeNormalsLOD", "LOD{0} reduction settings: recompute normals changed"), LODIndex);
1453 Объявляет — FScopedTransaction Transaction(TransactionText);
1454 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1456 Записывает в ReductionSettings.bRecalcNormals значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069696"></a>

## FSkeletalMeshReductionSettingsLayout::GetNormalsThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1459 · function

```
float FSkeletalMeshReductionSettingsLayout::GetNormalsThreshold() const
```

AST · строки 1459–1462

```
1461 Возвращает ReductionSettings.NormalsThreshold
```

<a id="sym-1069697"></a>

## FSkeletalMeshReductionSettingsLayout::SetNormalsThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1464 · function

```
void FSkeletalMeshReductionSettingsLayout::SetNormalsThreshold(float Value)
```

AST · строки 1464–1474

```
1466 Если (ReductionSettings.NormalsThreshold != Value)
1468   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetNormalsThresholdLOD", "LOD{0} reduction settings: normals threshold changed"), LODIndex);
1469   Объявляет — FScopedTransaction Transaction(TransactionText);
1470   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1472   Записывает в ReductionSettings.NormalsThreshold значение Value
```

<a id="sym-1069698"></a>

## FSkeletalMeshReductionSettingsLayout::GetWeldingThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1476 · function

```
float FSkeletalMeshReductionSettingsLayout::GetWeldingThreshold() const
```

AST · строки 1476–1479

```
1478 Возвращает ReductionSettings.WeldingThreshold
```

<a id="sym-1069699"></a>

## FSkeletalMeshReductionSettingsLayout::SetWeldingThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1481 · function

```
void FSkeletalMeshReductionSettingsLayout::SetWeldingThreshold(float Value)
```

AST · строки 1481–1491

```
1483 Если (ReductionSettings.WeldingThreshold != Value)
1485   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetWeldingThresholdLOD", "LOD{0} reduction settings: Welding threshold changed"), LODIndex);
1486   Объявляет — FScopedTransaction Transaction(TransactionText);
1487   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1489   Записывает в ReductionSettings.WeldingThreshold значение Value
```

<a id="sym-1069700"></a>

## FSkeletalMeshReductionSettingsLayout::GetLockEdges

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1493 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetLockEdges() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bLockEdges. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1493–1496

```
1495 Возвращает ReductionSettings.bLockEdges ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069701"></a>

## FSkeletalMeshReductionSettingsLayout::SetLockEdges

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1498 · function

```
void FSkeletalMeshReductionSettingsLayout::SetLockEdges(ECheckBoxState NewState)
```

AST · строки 1498–1505

```
1500 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetLockEdgesLOD", "LOD{0} reduction settings: lock edges changed"), LODIndex);
1501 Объявляет — FScopedTransaction Transaction(TransactionText);
1502 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1504 Записывает в ReductionSettings.bLockEdges значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069702"></a>

## FSkeletalMeshReductionSettingsLayout::GetLockColorBounaries

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1507 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetLockColorBounaries() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bLockColorBounaries. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1507–1510

```
1509 Возвращает ReductionSettings.bLockColorBounaries ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069703"></a>

## FSkeletalMeshReductionSettingsLayout::SetLockColorBounaries

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1512 · function

```
void FSkeletalMeshReductionSettingsLayout::SetLockColorBounaries(ECheckBoxState NewState)
```

AST · строки 1512–1519

```
1514 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetLockColorBounariesLOD", "LOD{0} reduction settings: lock color boundaries changed"), LODIndex);
1515 Объявляет — FScopedTransaction Transaction(TransactionText);
1516 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1518 Записывает в ReductionSettings.bLockColorBounaries значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069704"></a>

## FSkeletalMeshReductionSettingsLayout::GetImproveTrianglesForCloth

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1521 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetImproveTrianglesForCloth() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bImproveTrianglesForCloth. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1521–1524

```
1523 Возвращает ReductionSettings.bImproveTrianglesForCloth ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069705"></a>

## FSkeletalMeshReductionSettingsLayout::SetImproveTrianglesForCloth

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1526 · function

```
void FSkeletalMeshReductionSettingsLayout::SetImproveTrianglesForCloth(ECheckBoxState NewState)
```

AST · строки 1526–1533

```
1528 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetUseLegacyVersionLOD", "LOD{0} reduction settings: improve triangles for cloth changed"), LODIndex);
1529 Объявляет — FScopedTransaction Transaction(TransactionText);
1530 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1532 Записывает в ReductionSettings.bImproveTrianglesForCloth значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069706"></a>

## FSkeletalMeshReductionSettingsLayout::GetEnforceBoneBoundaries

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1535 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetEnforceBoneBoundaries() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bEnforceBoneBoundaries. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1535–1538

```
1537 Возвращает ReductionSettings.bEnforceBoneBoundaries ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069707"></a>

## FSkeletalMeshReductionSettingsLayout::SetEnforceBoneBoundaries

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1540 · function

```
void FSkeletalMeshReductionSettingsLayout::SetEnforceBoneBoundaries(ECheckBoxState NewState)
```

AST · строки 1540–1547

```
1542 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetEnforceBoneBoundariesLOD", "LOD{0} reduction settings: enforce bone boundaries changed"), LODIndex);
1543 Объявляет — FScopedTransaction Transaction(TransactionText);
1544 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1546 Записывает в ReductionSettings.bEnforceBoneBoundaries значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069708"></a>

## FSkeletalMeshReductionSettingsLayout::GetMergeCoincidentVertBones

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1549 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetMergeCoincidentVertBones() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bMergeCoincidentVertBones. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1549–1552

```
1551 Возвращает ReductionSettings.bMergeCoincidentVertBones ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069709"></a>

## FSkeletalMeshReductionSettingsLayout::SetMergeCoincidentVertBones

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1554 · function

```
void FSkeletalMeshReductionSettingsLayout::SetMergeCoincidentVertBones(ECheckBoxState NewState)
```

AST · строки 1554–1561

```
1556 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetMergeCoincidentVertBones", "LOD{0} reduction settings: Merge Coincident Vertices Bones changed"), LODIndex);
1557 Объявляет — FScopedTransaction Transaction(TransactionText);
1558 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1560 Записывает в ReductionSettings.bMergeCoincidentVertBones значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069710"></a>

## FSkeletalMeshReductionSettingsLayout::GetVolumeImportance

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1563 · function

```
float FSkeletalMeshReductionSettingsLayout::GetVolumeImportance() const
```

AST · строки 1563–1566

```
1565 Возвращает ReductionSettings.VolumeImportance
```

<a id="sym-1069711"></a>

## FSkeletalMeshReductionSettingsLayout::SetVolumeImportance

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1568 · function

```
void FSkeletalMeshReductionSettingsLayout::SetVolumeImportance(float Value)
```

AST · строки 1568–1578

```
1570 Если (ReductionSettings.VolumeImportance != Value)
1572   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetVolumeImportanceLOD", "LOD{0} reduction settings: volume importance changed"), LODIndex);
1573   Объявляет — FScopedTransaction Transaction(TransactionText);
1574   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1576   Записывает в ReductionSettings.VolumeImportance значение Value
```

<a id="sym-1069712"></a>

## FSkeletalMeshReductionSettingsLayout::GetRemapMorphTargets

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1580 · function

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetRemapMorphTargets() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bRemapMorphTargets. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1580–1583

```
1582 Возвращает ReductionSettings.bRemapMorphTargets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069713"></a>

## FSkeletalMeshReductionSettingsLayout::SetRemapMorphTargets

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1585 · function

```
void FSkeletalMeshReductionSettingsLayout::SetRemapMorphTargets(ECheckBoxState NewState)
```

AST · строки 1585–1592

```
1587 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetRemapMorphTargetsLOD", "LOD{0} reduction settings: remap morph targets changed"), LODIndex);
1588 Объявляет — FScopedTransaction Transaction(TransactionText);
1589 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1591 Записывает в ReductionSettings.bRemapMorphTargets значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1069714"></a>

## FSkeletalMeshReductionSettingsLayout::GetMaxBonesPerVertex

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1594 · function

```
int32 FSkeletalMeshReductionSettingsLayout::GetMaxBonesPerVertex() const
```

AST · строки 1594–1597

```
1596 Возвращает ReductionSettings.MaxBonesPerVertex
```

<a id="sym-1069715"></a>

## FSkeletalMeshReductionSettingsLayout::SetMaxBonesPerVertex

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1599 · function

```
void FSkeletalMeshReductionSettingsLayout::SetMaxBonesPerVertex(int32 Value)
```

AST · строки 1599–1607

```
1601 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionChangedSetMaxBonesPerVertexLOD", "LOD{0} reduction settings: max bones per vertex changed"), LODIndex);
1602 Объявляет — FScopedTransaction Transaction(TransactionText);
1603 Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
1606 Записывает в ReductionSettings.MaxBonesPerVertex значение FMath::Max(1, Value)
```

<a id="sym-1069716"></a>

## FSkeletalMeshBuildSettingsLayout::FSkeletalMeshBuildSettingsLayout

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1612 · function

```
FSkeletalMeshBuildSettingsLayout::FSkeletalMeshBuildSettingsLayout(FSkeletalMeshBuildSettings & InBuildSettings,int32 InLODIndex,FIsLODSettingsEnabledDelegate InIsBuildSettingsEnabledDelegate,FModifyMeshLODSettingsDelegate InModifyMeshLODSettingsDelegate)
```

AST · строки 1612–1620

```
1613 Инициализирует — : BuildSettings(InBuildSettings) , LODIndex(InLODIndex) , IsBuildSettingsEnabledDelegate(InIsBuildSettingsEnabledDelegate) , ModifyMeshLODSettingsDelegate(InModifyMeshLODSettingsDelegate)
1619 Вызывает check(IsBuildSettingsEnabledDelegate.IsBound())
```

<a id="sym-1069717"></a>

## FSkeletalMeshBuildSettingsLayout::GenerateHeaderRowContent

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1623 · function

```
void FSkeletalMeshBuildSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 1623–1631

```
1625 Операция — NodeRow.NameContent() [ SNew( STextBlock ) .Text( LOCTEXT("SkeletalMeshBuildSettings", "Build Settings") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
```

<a id="sym-1069718"></a>

## FSkeletalMeshBuildSettingsLayout::GenerateChildContent

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1633 · function

```
void FSkeletalMeshBuildSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1633–1871

```
1636 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RecomputeNormals", "Recompute Normals") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("RecomputeNormals", "Recompute Normals")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldRecomputeNormals) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnRecomputeNormalsChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1655 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RecomputeTangents", "Recompute Tangents") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("RecomputeTangents", "Recompute Tangents")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldRecomputeTangents) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnRecomputeTangentsChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1673 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("UseMikkTSpace", "Use MikkTSpace Tangent Space") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("UseMikkTSpace", "Use MikkTSpace Tangent Space")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldUseMikkTSpace) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnUseMikkTSpaceChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1691 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ComputeWeightedNormals", "Compute Weighted normals") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("ComputeWeightedNormals", "Compute Weighted normals")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldComputeWeightedNormals) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1709 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RemoveDegenerates", "Remove Degenerates") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("RemoveDegenerates", "Remove Degenerates")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldRemoveDegenerates) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnRemoveDegeneratesChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1727 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("UseHighPrecisionTangentBasis", "Use High Precision Tangent Basis")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("UseHighPrecisionTangentBasis", "Use High Precision Tangent Basis")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1745 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("UseHighPrecisionSkinWeights", "Use High Precision Skin Weights")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("UseHighPrecisionSkinWeights", "Use High Precision Skin Weights")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldUseHighPrecisionSkinWeights) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnUseHighPrecisionSkinWeightsChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1763 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("UseFullPrecisionUVs", "Use Full Precision UVs") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("UseFullPrecisionUVs", "Use Full Precision UVs")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1781 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("UseBackwardsCompatibleF16TruncUVs", "UE4 Compatible UVs") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("UseBackwardsCompatibleF16TruncUVs", "UE4 Compatible UVs")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1799 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("OptimizeForInstancing", "Optimize Sections for Instancing (Required for GPU Instance LOD)") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("OptimizeForInstancing", "Optimize Sections for Instancing (Required for GPU Instance LOD)")) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FSkeletalMeshBuildSettingsLayout::ShouldOptimizeForInstancing) .OnCheckStateChanged(this, &FSkeletalMeshBuildSettingsLayout::OnOptimizeForInstancingChanged) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ]
1817 Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("PositionThreshold_Row", "ThresholdPositionRow"), LOCTEXT("PositionThreshold", "Threshold Position"), LOCTEXT("PositionThreshold_ToolTip", "Threshold to compare vertex position equality."), 0.0f, 10000.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::GetThresholdPosition), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::SetThresholdPosition))
1828 Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("TangentNormalThreshold_Row", "ThresholdTangentNormalRow"), LOCTEXT("TangentNormalThreshold", "Threshold Tangent and Normal"), LOCTEXT("TangentNormalThreshold_ToolTip", "Threshold to compare normal, tangent or bi-normal equality."), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::GetThresholdTangentNormal), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::SetThresholdTangentNormal))
1839 Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("UVThreshold_Row", "ThresholdUVRow"), LOCTEXT("UVThreshold", "Threshold UV"), LOCTEXT("UVThreshold_ToolTip", "Threshold to compare vertex UV equality."), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::GetThresholdUV), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::SetThresholdUV))
1850 Вызывает AddFloatRow(ChildrenBuilder, LOCTEXT("MorphPositionThreshold_Row", "MorphThresholdPositionRow"), LOCTEXT("MorphPositionThreshold", "Morph Threshold Position"), LOCTEXT("MorphPositionThreshold_ToolTip", "Threshold to compare vertex position equality when computing morph target deltas."), 0.0f, 1.0f, FGetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::GetMorphThresholdPosition), FSetFloatDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::SetMorphThresholdPosition))
1861 Вызывает AddIntegerRow(ChildrenBuilder, LOCTEXT("BoneInfluenceLimit_Row", "BoneInfluenceLimitRow"), LOCTEXT("BoneInfluenceLimit", "Bone Influence Limit"), LOCTEXT("BoneInfluenceLimit_ToolTip", "Limit the number of bone influences a vertex can have. If 0, the Default Bone Influence Limit from the project settings will be used."), TEXT("BoneInfluenceLimit"), 0, MAX_TOTAL_INFLUENCES, FGetIntegerDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::GetBoneInfluenceLimit), FSetIntegerDelegate::CreateRaw(this, &FSkeletalMeshBuildSettingsLayout::SetBoneInfluenceLimit))
```

<a id="sym-1069719"></a>

## FSkeletalMeshBuildSettingsLayout::IsBuildEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1873 · function

```
bool FSkeletalMeshBuildSettingsLayout::IsBuildEnabled() const
```

AST · строки 1873–1876

```
1875 Возвращает IsBuildSettingsEnabledDelegate.IsBound() ? IsBuildSettingsEnabledDelegate.Execute(LODIndex) : false
```

<a id="sym-1069720"></a>

## FSkeletalMeshBuildSettingsLayout::AddFloatRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1878 · function

```
FDetailWidgetRow & FSkeletalMeshBuildSettingsLayout::AddFloatRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,const float MinSliderValue,const float MaxSliderValue,FGetFloatDelegate GetterDelegate,FSetFloatDelegate SetterDelegate)
```

Границы Ctags · строки 1878–1943

```
1880 Объявляет — int32 SliderDataIndex = SliderStateDataArray.Num();
1881 Объявляет — FSliderStateData& SliderData = SliderStateDataArray.AddDefaulted_GetRef();
1882 Записывает в SliderData.bSliderActiveMode значение false
1884 Объявляет — auto BeginSliderMovementHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = true; SliderStateDataArray[SliderDataIndex].MovementValueFloat = GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f; };
1891 Объявляет — auto EndSliderMovementHelperFunc = [SetterDelegate, SliderDataIndex, this](float Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = false; SliderStateDataArray[SliderDataIndex].MovementValueFloat = 0.0f; SetterDelegate.ExecuteIfBound(Value); };
1899 Объявляет — auto SetValueHelperFunc = [SetterDelegate, SliderDataIndex, this](float Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { SliderStateDataArray[SliderDataIndex].MovementValueFloat = Value; } else { SetterDelegate.ExecuteIfBound(Value); } };
1912 Объявляет — auto GetValueHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { return SliderStateDataArray[SliderDataIndex].MovementValueFloat; } return GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f; };
1922 Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(RowTitleText) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .ToolTipText(RowNameContentTootlipText) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(MinSliderValue) .MaxValue(MaxSliderValue) .Value_Lambda(GetValueHelperFunc) .OnValueChanged_Lambda(SetValueHelperFunc) .OnBeginSliderMovement_Lambda(BeginSliderMovementHelperFunc) .OnEndSliderMovement_Lambda(EndSliderMovementHelperFunc) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ];
1942 Возвращает Row
```

<a id="sym-1069721"></a>

## FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681502

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1885 · function

```
FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681502()
```

Лямбда AST · строки 1885–1889

```
1884 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1886 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1887 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение true
1888 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueFloat значение GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f
```

<a id="sym-1069722"></a>

## FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681602

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1892 · function

```
FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681602(float Value)
```

Лямбда AST · строки 1892–1897

```
1891 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1893 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1894 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение false
1895 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueFloat значение 0.0f
1896 Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069723"></a>

## FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681702

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1900 · function

```
FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681702(float Value)
```

Лямбда AST · строки 1900–1910

```
1899 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1901 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1902 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1904   Записывает в SliderStateDataArray[SliderDataIndex].MovementValueFloat значение Value
1906 Иначе
1908   Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069724"></a>

## FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681802

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1913 · function

```
FSkeletalMeshBuildSettingsLayout::AddFloatRow::__anon0bb9ef681802()
```

Лямбда AST · строки 1913–1920

```
1912 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1914 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1915 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1917   Возвращает SliderStateDataArray[SliderDataIndex].MovementValueFloat
1919 Возвращает GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0.0f
```

<a id="sym-1069725"></a>

## FSkeletalMeshBuildSettingsLayout::AddIntegerRow

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1945 · function

```
FDetailWidgetRow & FSkeletalMeshBuildSettingsLayout::AddIntegerRow(IDetailChildrenBuilder & ChildrenBuilder,const FText & RowTitleText,const FText & RowNameContentText,const FText & RowNameContentTooltipText,FName RowTag,const int32 MinSliderValue,const int32 MaxSliderValue,const FGetIntegerDelegate & GetterDelegate,const FSetIntegerDelegate & SetterDelegate)
```

Границы Ctags · строки 1945–2020

```
1956 Объявляет — const int32 SliderDataIndex = SliderStateDataArray.Num();
1957 Объявляет — FSliderStateData& SliderData = SliderStateDataArray.AddDefaulted_GetRef();
1958 Записывает в SliderData.bSliderActiveMode значение false
1960 Объявляет — auto BeginSliderMovementHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = true; SliderStateDataArray[SliderDataIndex].MovementValueInt = GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0; };
1967 Объявляет — auto EndSliderMovementHelperFunc = [SetterDelegate, SliderDataIndex, this](int32 Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); SliderStateDataArray[SliderDataIndex].bSliderActiveMode = false; SliderStateDataArray[SliderDataIndex].MovementValueInt = 0; SetterDelegate.ExecuteIfBound(Value); };
1975 Объявляет — auto SetValueHelperFunc = [SetterDelegate, SliderDataIndex, this](int32 Value) { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { SliderStateDataArray[SliderDataIndex].MovementValueInt = Value; } else { SetterDelegate.ExecuteIfBound(Value); } };
1988 Объявляет — auto GetValueHelperFunc = [GetterDelegate, SliderDataIndex, this]() { check(SliderStateDataArray.IsValidIndex(SliderDataIndex)); if (SliderStateDataArray[SliderDataIndex].bSliderActiveMode) { return SliderStateDataArray[SliderDataIndex].MovementValueInt; } return GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0; };
1998 Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(RowTitleText) .RowTag(RowTag) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(RowNameContentText) .ToolTipText(RowNameContentTooltipText) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(MinSliderValue) .MaxValue(MaxSliderValue) .Value_Lambda(GetValueHelperFunc) .OnValueChanged_Lambda(SetValueHelperFunc) .OnBeginSliderMovement_Lambda(BeginSliderMovementHelperFunc) .OnEndSliderMovement_Lambda(EndSliderMovementHelperFunc) .IsEnabled(this, &FSkeletalMeshBuildSettingsLayout::IsBuildEnabled) ];
2019 Возвращает Row
```

<a id="sym-1069726"></a>

## FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681902

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1961 · function

```
FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681902()
```

Лямбда AST · строки 1961–1965

```
1960 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1962 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1963 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение true
1964 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueInt значение GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0
```

<a id="sym-1069727"></a>

## FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681a02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1968 · function

```
FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681a02(int32 Value)
```

Лямбда AST · строки 1968–1973

```
1967 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1969 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1970 Записывает в SliderStateDataArray[SliderDataIndex].bSliderActiveMode значение false
1971 Записывает в SliderStateDataArray[SliderDataIndex].MovementValueInt значение 0
1972 Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069728"></a>

## FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681b02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1976 · function

```
FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681b02(int32 Value)
```

Лямбда AST · строки 1976–1986

```
1975 Захват лямбды — [SetterDelegate, SliderDataIndex, this]
1977 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1978 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1980   Записывает в SliderStateDataArray[SliderDataIndex].MovementValueInt значение Value
1982 Иначе
1984   Вызывает SetterDelegate.ExecuteIfBound(Value)
```

<a id="sym-1069729"></a>

## FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681c02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 1989 · function

```
FSkeletalMeshBuildSettingsLayout::AddIntegerRow::__anon0bb9ef681c02()
```

Лямбда AST · строки 1989–1996

```
1988 Захват лямбды — [GetterDelegate, SliderDataIndex, this]
1990 Вызывает check(SliderStateDataArray.IsValidIndex(SliderDataIndex))
1991 Если (SliderStateDataArray[SliderDataIndex].bSliderActiveMode)
1993   Возвращает SliderStateDataArray[SliderDataIndex].MovementValueInt
1995 Возвращает GetterDelegate.IsBound() ? GetterDelegate.Execute() : 0
```

<a id="sym-1069730"></a>

## FSkeletalMeshBuildSettingsLayout::GetThresholdPosition

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2022 · function

```
float FSkeletalMeshBuildSettingsLayout::GetThresholdPosition() const
```

AST · строки 2022–2025

```
2024 Возвращает BuildSettings.ThresholdPosition
```

<a id="sym-1069731"></a>

## FSkeletalMeshBuildSettingsLayout::SetThresholdPosition

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2027 · function

```
void FSkeletalMeshBuildSettingsLayout::SetThresholdPosition(float Value)
```

AST · строки 2027–2037

```
2029 Если (BuildSettings.ThresholdPosition != Value)
2031   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaSetThresholdPositionLOD", "LOD{0} build settings: threshold for position changed"), LODIndex);
2032   Объявляет — FScopedTransaction Transaction(TransactionText);
2033   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2035   Записывает в BuildSettings.ThresholdPosition значение Value
```

<a id="sym-1069732"></a>

## FSkeletalMeshBuildSettingsLayout::GetThresholdTangentNormal

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2039 · function

```
float FSkeletalMeshBuildSettingsLayout::GetThresholdTangentNormal() const
```

AST · строки 2039–2042

```
2041 Возвращает BuildSettings.ThresholdTangentNormal
```

<a id="sym-1069733"></a>

## FSkeletalMeshBuildSettingsLayout::SetThresholdTangentNormal

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2044 · function

```
void FSkeletalMeshBuildSettingsLayout::SetThresholdTangentNormal(float Value)
```

AST · строки 2044–2054

```
2046 Если (BuildSettings.ThresholdTangentNormal != Value)
2048   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaSetThresholdTangentNormalLOD", "LOD{0} build settings: threshold for tangent and normal changed"), LODIndex);
2049   Объявляет — FScopedTransaction Transaction(TransactionText);
2050   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2052   Записывает в BuildSettings.ThresholdTangentNormal значение Value
```

<a id="sym-1069734"></a>

## FSkeletalMeshBuildSettingsLayout::GetThresholdUV

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2056 · function

```
float FSkeletalMeshBuildSettingsLayout::GetThresholdUV() const
```

AST · строки 2056–2059

```
2058 Возвращает BuildSettings.ThresholdUV
```

<a id="sym-1069735"></a>

## FSkeletalMeshBuildSettingsLayout::SetThresholdUV

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2061 · function

```
void FSkeletalMeshBuildSettingsLayout::SetThresholdUV(float Value)
```

AST · строки 2061–2071

```
2063 Если (BuildSettings.ThresholdUV != Value)
2065   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaSetThresholdUVLOD", "LOD{0} build settings: threshold for UVs changed"), LODIndex);
2066   Объявляет — FScopedTransaction Transaction(TransactionText);
2067   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2069   Записывает в BuildSettings.ThresholdUV значение Value
```

<a id="sym-1069736"></a>

## FSkeletalMeshBuildSettingsLayout::GetMorphThresholdPosition

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2073 · function

```
float FSkeletalMeshBuildSettingsLayout::GetMorphThresholdPosition() const
```

AST · строки 2073–2076

```
2075 Возвращает BuildSettings.MorphThresholdPosition
```

<a id="sym-1069737"></a>

## FSkeletalMeshBuildSettingsLayout::SetMorphThresholdPosition

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2078 · function

```
void FSkeletalMeshBuildSettingsLayout::SetMorphThresholdPosition(float Value)
```

AST · строки 2078–2088

```
2080 Если (BuildSettings.MorphThresholdPosition != Value)
2082   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaSetMorphThresholdPositionLOD", "LOD{0} build settings: threshold for morph position changed"), LODIndex);
2083   Объявляет — FScopedTransaction Transaction(TransactionText);
2084   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2086   Записывает в BuildSettings.MorphThresholdPosition значение Value
```

<a id="sym-1069738"></a>

## FSkeletalMeshBuildSettingsLayout::GetBoneInfluenceLimit

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2090 · function

```
int32 FSkeletalMeshBuildSettingsLayout::GetBoneInfluenceLimit() const
```

AST · строки 2090–2093

```
2092 Возвращает BuildSettings.BoneInfluenceLimit
```

<a id="sym-1069739"></a>

## FSkeletalMeshBuildSettingsLayout::SetBoneInfluenceLimit

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2095 · function

```
void FSkeletalMeshBuildSettingsLayout::SetBoneInfluenceLimit(int32 Value)
```

AST · строки 2095–2105

```
2097 Если (BuildSettings.BoneInfluenceLimit != Value)
2099   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaSetBoneInfluenceLimitLOD", "LOD{0} build settings: bone influence limit changed"), LODIndex);
2100   Объявляет — FScopedTransaction Transaction(TransactionText);
2101   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2103   Записывает в BuildSettings.BoneInfluenceLimit значение Value
```

<a id="sym-1069740"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldRecomputeNormals

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2107 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldRecomputeNormals() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bRecomputeNormals. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2107–2110

```
2109 Возвращает BuildSettings.bRecomputeNormals ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069741"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldRecomputeTangents

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2111 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldRecomputeTangents() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bRecomputeTangents. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2111–2114

```
2113 Возвращает BuildSettings.bRecomputeTangents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069742"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldUseMikkTSpace

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2115 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldUseMikkTSpace() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseMikkTSpace. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2115–2118

```
2117 Возвращает BuildSettings.bUseMikkTSpace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069743"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldComputeWeightedNormals

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2119 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldComputeWeightedNormals() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bComputeWeightedNormals. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2119–2122

```
2121 Возвращает BuildSettings.bComputeWeightedNormals ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069744"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldRemoveDegenerates

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2123 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldRemoveDegenerates() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bRemoveDegenerates. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2123–2126

```
2125 Возвращает BuildSettings.bRemoveDegenerates ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069745"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2127 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseHighPrecisionTangentBasis. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2127–2130

```
2129 Возвращает BuildSettings.bUseHighPrecisionTangentBasis ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069746"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldUseHighPrecisionSkinWeights

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2131 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldUseHighPrecisionSkinWeights() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseHighPrecisionSkinWeights. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2131–2134

```
2133 Возвращает BuildSettings.bUseHighPrecisionSkinWeights ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069747"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2135 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseFullPrecisionUVs. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2135–2138

```
2137 Возвращает BuildSettings.bUseFullPrecisionUVs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069748"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2139 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseBackwardsCompatibleF16TruncUVs. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2139–2142

```
2141 Возвращает BuildSettings.bUseBackwardsCompatibleF16TruncUVs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069749"></a>

## FSkeletalMeshBuildSettingsLayout::ShouldOptimizeForInstancing

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2143 · function

```
ECheckBoxState FSkeletalMeshBuildSettingsLayout::ShouldOptimizeForInstancing() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bOptimizeForInstancing. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2143–2146

```
2145 Возвращает BuildSettings.bOptimizeForInstancing ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069750"></a>

## FSkeletalMeshBuildSettingsLayout::OnRecomputeNormalsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2149 · function

```
void FSkeletalMeshBuildSettingsLayout::OnRecomputeNormalsChanged(ECheckBoxState NewState)
```

AST · строки 2149–2160

```
2151 Объявляет — const bool bRecomputeNormals = (NewState == ECheckBoxState::Checked) ? true : false;
2152 Если (BuildSettings.bRecomputeNormals != bRecomputeNormals)
2154   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnComputeNormalsLOD", "LOD{0} build settings: recompute normals changed"), LODIndex);
2155   Объявляет — FScopedTransaction Transaction(TransactionText);
2156   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2158   Записывает в BuildSettings.bRecomputeNormals значение bRecomputeNormals
```

<a id="sym-1069751"></a>

## FSkeletalMeshBuildSettingsLayout::OnRecomputeTangentsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2161 · function

```
void FSkeletalMeshBuildSettingsLayout::OnRecomputeTangentsChanged(ECheckBoxState NewState)
```

AST · строки 2161–2172

```
2163 Объявляет — const bool bRecomputeTangents = (NewState == ECheckBoxState::Checked) ? true : false;
2164 Если (BuildSettings.bRecomputeTangents != bRecomputeTangents)
2166   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnComputeTangentsLOD", "LOD{0} build settings: recompute tangents changed"), LODIndex);
2167   Объявляет — FScopedTransaction Transaction(TransactionText);
2168   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2170   Записывает в BuildSettings.bRecomputeTangents значение bRecomputeTangents
```

<a id="sym-1069752"></a>

## FSkeletalMeshBuildSettingsLayout::OnUseMikkTSpaceChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2173 · function

```
void FSkeletalMeshBuildSettingsLayout::OnUseMikkTSpaceChanged(ECheckBoxState NewState)
```

AST · строки 2173–2184

```
2175 Объявляет — const bool bUseMikkTSpace = (NewState == ECheckBoxState::Checked) ? true : false;
2176 Если (BuildSettings.bUseMikkTSpace != bUseMikkTSpace)
2178   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnuseMikktSpaceTangentLOD", "LOD{0} build settings: use mikkt space tangent changed"), LODIndex);
2179   Объявляет — FScopedTransaction Transaction(TransactionText);
2180   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2182   Записывает в BuildSettings.bUseMikkTSpace значение bUseMikkTSpace
```

<a id="sym-1069753"></a>

## FSkeletalMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2186 · function

```
void FSkeletalMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged(ECheckBoxState NewState)
```

AST · строки 2186–2197

```
2188 Объявляет — const bool bComputeWeightedNormals = (NewState == ECheckBoxState::Checked) ? true : false;
2189 Если (BuildSettings.bComputeWeightedNormals != bComputeWeightedNormals)
2191   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnComputeWeightedNormalsLOD", "LOD{0} build settings: compute weighted normals changed"), LODIndex);
2192   Объявляет — FScopedTransaction Transaction(TransactionText);
2193   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2195   Записывает в BuildSettings.bComputeWeightedNormals значение bComputeWeightedNormals
```

<a id="sym-1069754"></a>

## FSkeletalMeshBuildSettingsLayout::OnRemoveDegeneratesChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2198 · function

```
void FSkeletalMeshBuildSettingsLayout::OnRemoveDegeneratesChanged(ECheckBoxState NewState)
```

AST · строки 2198–2209

```
2200 Объявляет — const bool bRemoveDegenerates = (NewState == ECheckBoxState::Checked) ? true : false;
2201 Если (BuildSettings.bRemoveDegenerates != bRemoveDegenerates)
2203   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnRemoveDegeneratesLOD", "LOD{0} build settings: remove degenerates changed"), LODIndex);
2204   Объявляет — FScopedTransaction Transaction(TransactionText);
2205   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2207   Записывает в BuildSettings.bRemoveDegenerates значение bRemoveDegenerates
```

<a id="sym-1069755"></a>

## FSkeletalMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2210 · function

```
void FSkeletalMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged(ECheckBoxState NewState)
```

AST · строки 2210–2221

```
2212 Объявляет — const bool bUseHighPrecisionTangents = (NewState == ECheckBoxState::Checked) ? true : false;
2213 Если (BuildSettings.bUseHighPrecisionTangentBasis != bUseHighPrecisionTangents)
2215   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnHighPrecisionTangentLOD", "LOD{0} build settings: use high precision tangent changed"), LODIndex);
2216   Объявляет — FScopedTransaction Transaction(TransactionText);
2217   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2219   Записывает в BuildSettings.bUseHighPrecisionTangentBasis значение bUseHighPrecisionTangents
```

<a id="sym-1069756"></a>

## FSkeletalMeshBuildSettingsLayout::OnUseHighPrecisionSkinWeightsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2223 · function

```
void FSkeletalMeshBuildSettingsLayout::OnUseHighPrecisionSkinWeightsChanged(ECheckBoxState NewState)
```

AST · строки 2223–2234

```
2225 Объявляет — const bool bUseHighPrecisionSkinWeights = (NewState == ECheckBoxState::Checked) ? true : false;
2226 Если (BuildSettings.bUseHighPrecisionSkinWeights != bUseHighPrecisionSkinWeights)
2228   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnHighPrecisionSkinWeightsLOD", "LOD{0} build settings: use high precision skin weights changed"), LODIndex);
2229   Объявляет — FScopedTransaction Transaction(TransactionText);
2230   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2232   Записывает в BuildSettings.bUseHighPrecisionSkinWeights значение bUseHighPrecisionSkinWeights
```

<a id="sym-1069757"></a>

## FSkeletalMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2236 · function

```
void FSkeletalMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged(ECheckBoxState NewState)
```

AST · строки 2236–2247

```
2238 Объявляет — const bool bUseFullPrecisionUVs = (NewState == ECheckBoxState::Checked) ? true : false;
2239 Если (BuildSettings.bUseFullPrecisionUVs != bUseFullPrecisionUVs)
2241   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOnFullPrecisionUVsLOD", "LOD{0} build settings: use full precision UVs changed"), LODIndex);
2242   Объявляет — FScopedTransaction Transaction(TransactionText);
2243   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2245   Записывает в BuildSettings.bUseFullPrecisionUVs значение bUseFullPrecisionUVs
```

<a id="sym-1069758"></a>

## FSkeletalMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2248 · function

```
void FSkeletalMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged(ECheckBoxState NewState)
```

AST · строки 2248–2259

```
2250 Объявляет — const bool bUseBackwardsCompatibleF16TruncUVs = (NewState == ECheckBoxState::Checked) ? true : false;
2251 Если (BuildSettings.bUseBackwardsCompatibleF16TruncUVs != bUseBackwardsCompatibleF16TruncUVs)
2253   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedUseBackwardsCompatibleF16TruncUVsLOD", "LOD{0} build settings: bUseBackwardsCompatibleF16TruncUVs changed"), LODIndex);
2254   Объявляет — FScopedTransaction Transaction(TransactionText);
2255   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2257   Записывает в BuildSettings.bUseBackwardsCompatibleF16TruncUVs значение bUseBackwardsCompatibleF16TruncUVs
```

<a id="sym-1069759"></a>

## FSkeletalMeshBuildSettingsLayout::OnOptimizeForInstancingChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2260 · function

```
void FSkeletalMeshBuildSettingsLayout::OnOptimizeForInstancingChanged(ECheckBoxState NewState)
```

AST · строки 2260–2271

```
2262 Объявляет — const bool bOptimizeForInstancing = (NewState == ECheckBoxState::Checked) ? true : false;
2263 Если (BuildSettings.bOptimizeForInstancing != bOptimizeForInstancing)
2265   Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaChangedOptimizeForInstancingLOD", "LOD{0} build settings: bOptimizeForInstancing changed"), LODIndex);
2266   Объявляет — FScopedTransaction Transaction(TransactionText);
2267   Вызывает ModifyMeshLODSettingsDelegate.ExecuteIfBound(LODIndex)
2269   Записывает в BuildSettings.bOptimizeForInstancing значение bOptimizeForInstancing
```

<a id="sym-1069760"></a>

## FPersonaMeshDetails::FPersonaMeshDetails

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2276 · function

```
FPersonaMeshDetails::FPersonaMeshDetails(TSharedRef<class IPersonaToolkit> InPersonaToolkit)
```

AST · строки 2276–2283

```
2276 Инициализирует — : PersonaToolkitPtr(InPersonaToolkit), MeshDetailLayout(nullptr)
2278 Записывает в CustomLODEditMode значение false
2279 Записывает в bDeleteWarningConsumed значение false
2281 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostLODImport.AddRaw(this, &FPersonaMeshDetails::OnAssetPostLODImported)
2282 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddRaw(this, &FPersonaMeshDetails::OnAssetReimport)
```

<a id="sym-1069761"></a>

## FPersonaMeshDetails::~FPersonaMeshDetails

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2288 · function

```
FPersonaMeshDetails::~FPersonaMeshDetails()
```

AST · строки 2288–2303

```
2290 Если (HasValidPersonaToolkit())
2292   Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = GetPersonaToolkit()->GetPreviewScene();
2293   Вызывает PreviewScene->UnregisterOnPreviewMeshChanged(this)
2296 Если (SkeletalMeshPtr.Get())
2298   Вызывает SkeletalMeshPtr.Get()->OnPostMeshCached().RemoveAll(this)
2301 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostLODImport.RemoveAll(this)
2302 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.RemoveAll(this)
```

<a id="sym-1069762"></a>

## FPersonaMeshDetails::MakeInstance

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2305 · function

```
TSharedRef<IDetailCustomization> FPersonaMeshDetails::MakeInstance(TWeakPtr<class IPersonaToolkit> InPersonaToolkit)
```

AST · строки 2305–2308

```
2307 Возвращает MakeShareable( new FPersonaMeshDetails(InPersonaToolkit.Pin().ToSharedRef()) )
```

<a id="sym-1069763"></a>

## FPersonaMeshDetails::OnCopySectionList

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2310 · function

```
void FPersonaMeshDetails::OnCopySectionList(int32 LODIndex)
```

AST · строки 2310–2357

```
2312 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2314 Если (Mesh != nullptr)
2316   Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
2318   Если (ImportedResource != nullptr && ImportedResource->LODModels.IsValidIndex(LODIndex))
2320     Объявляет — const FSkeletalMeshLODModel& Model = ImportedResource->LODModels[LODIndex];
2322     Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2324     Цикл — for (int32 SectionIdx = 0; SectionIdx < Model.Sections.Num(); ++SectionIdx)
2326       Объявляет — const FSkelMeshSection& ModelSection = Model.Sections[SectionIdx];
2328       Объявляет — TSharedPtr<FJsonObject> JSonSection = MakeShareable(new FJsonObject);
2330       Вызывает JSonSection->SetNumberField(TEXT("MaterialIndex"), ModelSection.MaterialIndex)
2331       Вызывает JSonSection->SetBoolField(TEXT("Disabled"), ModelSection.bDisabled)
2332       Вызывает JSonSection->SetBoolField(TEXT("RecomputeTangent"), ModelSection.bRecomputeTangent)
2333       Вызывает JSonSection->SetNumberField(TEXT("RecomputeTangentsVertexMaskChannel"), static_cast<uint8>(ModelSection.RecomputeTangentsVertexMaskChannel))
2334       Вызывает JSonSection->SetBoolField(TEXT("CastShadow"), ModelSection.bCastShadow)
2335       Вызывает JSonSection->SetBoolField(TEXT("VisibleInRayTracing"), ModelSection.bVisibleInRayTracing)
2336       Вызывает JSonSection->SetNumberField(TEXT("GenerateUpToLodIndex"), ModelSection.GenerateUpToLodIndex)
2337       Вызывает JSonSection->SetNumberField(TEXT("ChunkedParentSectionIndex"), ModelSection.ChunkedParentSectionIndex)
2338       Вызывает JSonSection->SetStringField(TEXT("ClothingData.AssetGuid"), ModelSection.ClothingData.AssetGuid.ToString(EGuidFormats::Digits))
2339       Вызывает JSonSection->SetNumberField(TEXT("ClothingData.AssetLodIndex"), ModelSection.ClothingData.AssetLodIndex)
2341       Вызывает RootJsonObject->SetObjectField(FString::Printf(TEXT("Section_%d"), SectionIdx), JSonSection)
2344     Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2345     Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2347     Объявляет — FString CopyStr;
2348     Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2349     Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2351     Если (!CopyStr.IsEmpty())
2353       Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1069764"></a>

## FPersonaMeshDetails::OnCanCopySectionList

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2359 · function

```
bool FPersonaMeshDetails::OnCanCopySectionList(int32 LODIndex) const
```

AST · строки 2359–2374

```
2361 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2363 Если (Mesh != nullptr && !Mesh->IsCompiling())
2365   Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
2367   Если (ImportedResource != nullptr && ImportedResource->LODModels.IsValidIndex(LODIndex))
2369     Возвращает ImportedResource->LODModels[LODIndex].Sections.Num() > 0
2373 Возвращает false
```

<a id="sym-1069765"></a>

## FPersonaMeshDetails::OnPasteSectionList

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2376 · function

```
void FPersonaMeshDetails::OnPasteSectionList(int32 LODIndex)
```

AST · строки 2376–2446

```
2378 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2380 Если (Mesh != nullptr)
2382   Объявляет — FString PastedText;
2383   Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2385   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2386   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2387   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
2389   Если (RootJsonObject.IsValid())
2391     Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
2393     Если (ImportedResource != nullptr && ImportedResource->LODModels.IsValidIndex(LODIndex))
2395       Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaChangedPasteSectionList", "Persona editor: Pasted section list"));
2396       Вызывает Mesh->Modify()
2398       Объявляет — FSkeletalMeshLODModel& Model = ImportedResource->LODModels[LODIndex];
2400       Цикл — for (int32 SectionIdx = 0; SectionIdx < Model.Sections.Num(); ++SectionIdx)
2402         Объявляет — FSkelMeshSection& ModelSection = Model.Sections[SectionIdx];
2404         Объявляет — const TSharedPtr<FJsonObject>* JSonSection = nullptr;
2405         Если (RootJsonObject->TryGetObjectField(FString::Printf(TEXT("Section_%d"), SectionIdx), JSonSection))
2407           Объявляет — int32 Value;
2408           Объявляет — FString StringValue;
2409           Если ((*JSonSection)->TryGetNumberField(TEXT("MaterialIndex"), Value))
2411             Записывает в ModelSection.MaterialIndex значение (uint16)Value
2413           Вызывает (*JSonSection)->TryGetBoolField(TEXT("Disabled"), ModelSection.bDisabled)
2414           Вызывает (*JSonSection)->TryGetBoolField(TEXT("RecomputeTangent"), ModelSection.bRecomputeTangent)
2415           Если ((*JSonSection)->TryGetNumberField(TEXT("RecomputeTangentsVertexMaskChannel"), Value))
2417             Записывает в ModelSection.RecomputeTangentsVertexMaskChannel значение static_cast<ESkinVertexColorChannel>((uint8)(Value & 0xFF))
2419           Вызывает (*JSonSection)->TryGetBoolField(TEXT("CastShadow"), ModelSection.bCastShadow)
2420           Вызывает (*JSonSection)->TryGetBoolField(TEXT("VisibleInRayTracing"), ModelSection.bVisibleInRayTracing)
2421           Если ((*JSonSection)->TryGetNumberField(TEXT("GenerateUpToLodIndex"), Value))
2423             Записывает в ModelSection.GenerateUpToLodIndex значение (int8)Value
2425           Если ((*JSonSection)->TryGetNumberField(TEXT("ChunkedParentSectionIndex"), Value))
2427             Записывает в ModelSection.ChunkedParentSectionIndex значение Value
2430           Если ((*JSonSection)->TryGetStringField(TEXT("ClothingData.AssetGuid"), StringValue))
2432             Вызывает FGuid::ParseExact(StringValue, EGuidFormats::Digits, ModelSection.ClothingData.AssetGuid)
2435           Если ((*JSonSection)->TryGetNumberField(TEXT("ClothingData.AssetLodIndex"), Value))
2437             Записывает в ModelSection.ClothingData.AssetLodIndex значение Value
2442       Вызывает Mesh->PostEditChange()
```

<a id="sym-1069766"></a>

## FPersonaMeshDetails::OnCopySectionItem

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2448 · function

```
void FPersonaMeshDetails::OnCopySectionItem(int32 LODIndex,int32 SectionIndex)
```

AST · строки 2448–2491

```
2450 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2452 Если (Mesh != nullptr)
2454   Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
2456   Если (ImportedResource != nullptr && ImportedResource->LODModels.IsValidIndex(LODIndex))
2458     Объявляет — const FSkeletalMeshLODModel& Model = ImportedResource->LODModels[LODIndex];
2460     Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2462     Если (Model.Sections.IsValidIndex(SectionIndex))
2464       Объявляет — const FSkelMeshSection& ModelSection = Model.Sections[SectionIndex];
2466       Вызывает RootJsonObject->SetNumberField(TEXT("MaterialIndex"), ModelSection.MaterialIndex)
2467       Вызывает RootJsonObject->SetBoolField(TEXT("Disabled"), ModelSection.bDisabled)
2468       Вызывает RootJsonObject->SetBoolField(TEXT("RecomputeTangent"), ModelSection.bRecomputeTangent)
2469       Вызывает RootJsonObject->SetNumberField(TEXT("RecomputeTangentsVertexMaskChannel"), static_cast<uint8>(ModelSection.RecomputeTangentsVertexMaskChannel))
2470       Вызывает RootJsonObject->SetBoolField(TEXT("CastShadow"), ModelSection.bCastShadow)
2471       Вызывает RootJsonObject->SetBoolField(TEXT("VisibleInRayTracing"), ModelSection.bVisibleInRayTracing)
2472       Вызывает RootJsonObject->SetNumberField(TEXT("GenerateUpToLodIndex"), ModelSection.GenerateUpToLodIndex)
2473       Вызывает RootJsonObject->SetNumberField(TEXT("ChunkedParentSectionIndex"), ModelSection.ChunkedParentSectionIndex)
2474       Вызывает RootJsonObject->SetStringField(TEXT("ClothingData.AssetGuid"), ModelSection.ClothingData.AssetGuid.ToString(EGuidFormats::Digits))
2475       Вызывает RootJsonObject->SetNumberField(TEXT("ClothingData.AssetLodIndex"), ModelSection.ClothingData.AssetLodIndex)
2478     Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2479     Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2481     Объявляет — FString CopyStr;
2482     Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2483     Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2485     Если (!CopyStr.IsEmpty())
2487       Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1069767"></a>

## FPersonaMeshDetails::OnCanCopySectionItem

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2493 · function

```
bool FPersonaMeshDetails::OnCanCopySectionItem(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 2493–2508

```
2495 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2497 Если (Mesh != nullptr && !Mesh->IsCompiling())
2499   Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
2501   Если (ImportedResource != nullptr && ImportedResource->LODModels.IsValidIndex(LODIndex))
2503     Возвращает ImportedResource->LODModels[LODIndex].Sections.IsValidIndex(SectionIndex)
2507 Возвращает false
```

<a id="sym-1069768"></a>

## FPersonaMeshDetails::OnPasteSectionItem

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2510 · function

```
void FPersonaMeshDetails::OnPasteSectionItem(int32 LODIndex,int32 SectionIndex)
```

AST · строки 2510–2576

```
2512 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2514 Если (Mesh != nullptr)
2516   Объявляет — FString PastedText;
2517   Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2519   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2520   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2521   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
2523   Если (RootJsonObject.IsValid())
2525     Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
2527     Если (ImportedResource != nullptr && ImportedResource->LODModels.IsValidIndex(LODIndex))
2529       Объявляет — FSkeletalMeshLODModel& Model = ImportedResource->LODModels[LODIndex];
2531       Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaChangedPasteSectionItem", "Persona editor: Pasted section item"));
2532       Вызывает Mesh->Modify()
2534       Если (Model.Sections.IsValidIndex(SectionIndex))
2536         Объявляет — FSkelMeshSection& ModelSection = Model.Sections[SectionIndex];
2538         Объявляет — int32 Value;
2539         Объявляет — FString StringValue;
2540         Если (RootJsonObject->TryGetNumberField(TEXT("MaterialIndex"), Value))
2542           Записывает в ModelSection.MaterialIndex значение (uint16)Value
2544         Вызывает RootJsonObject->TryGetBoolField(TEXT("Disabled"), ModelSection.bDisabled)
2545         Вызывает RootJsonObject->TryGetBoolField(TEXT("RecomputeTangent"), ModelSection.bRecomputeTangent)
2546         Если (RootJsonObject->TryGetNumberField(TEXT("RecomputeTangentsVertexMaskChannel"), Value))
2548           Записывает в ModelSection.RecomputeTangentsVertexMaskChannel значение static_cast<ESkinVertexColorChannel>((uint8) (Value & 0xFF))
2550         Вызывает RootJsonObject->TryGetBoolField(TEXT("CastShadow"), ModelSection.bCastShadow)
2551         Вызывает RootJsonObject->TryGetBoolField(TEXT("VisibleInRayTracing"), ModelSection.bVisibleInRayTracing)
2552         Если (RootJsonObject->TryGetNumberField(TEXT("GenerateUpToLodIndex"), Value))
2554           Записывает в ModelSection.GenerateUpToLodIndex значение (int8)Value
2556         Если (RootJsonObject->TryGetNumberField(TEXT("ChunkedParentSectionIndex"), Value))
2558           Записывает в ModelSection.ChunkedParentSectionIndex значение Value
2561         Если (RootJsonObject->TryGetStringField(TEXT("ClothingData.AssetGuid"), StringValue))
2563           Вызывает FGuid::ParseExact(StringValue, EGuidFormats::Digits, ModelSection.ClothingData.AssetGuid)
2566         Если (RootJsonObject->TryGetNumberField(TEXT("ClothingData.AssetLodIndex"), Value))
2568           Записывает в ModelSection.ClothingData.AssetLodIndex значение Value
2572       Вызывает Mesh->PostEditChange()
```

<a id="sym-1069769"></a>

## FPersonaMeshDetails::OnCopyMaterialList

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2578 · function

```
void FPersonaMeshDetails::OnCopyMaterialList()
```

AST · строки 2578–2599

```
2580 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2582 Если (Mesh != nullptr)
2584   Объявляет — FProperty* Property = USkeletalMesh::StaticClass()->FindPropertyByName(USkeletalMesh::GetMaterialsMemberName());
2585   Объявляет — auto JsonValue = FJsonObjectConverter::UPropertyToJsonValue(Property, &Mesh->GetMaterials(), 0, 0);
2587   Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2588   Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2590   Объявляет — FString CopyStr;
2591   Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2592   Вызывает FJsonSerializer::Serialize(JsonValue.ToSharedRef(), TEXT(""), Writer)
2594   Если (!CopyStr.IsEmpty())
2596     Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1069770"></a>

## FPersonaMeshDetails::OnCanCopyMaterialList

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2601 · function

```
bool FPersonaMeshDetails::OnCanCopyMaterialList() const
```

AST · строки 2601–2611

```
2603 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2605 Если (Mesh != nullptr && !Mesh->IsCompiling())
2607   Возвращает Mesh->GetMaterials().Num() > 0
2610 Возвращает false
```

<a id="sym-1069771"></a>

## FPersonaMeshDetails::OnPasteMaterialList

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2613 · function

```
void FPersonaMeshDetails::OnPasteMaterialList()
```

AST · строки 2613–2650

```
2615 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2617 Если (Mesh != nullptr)
2619   Объявляет — FString PastedText;
2620   Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2622   Объявляет — TSharedPtr<FJsonValue> RootJsonValue;
2623   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2624   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonValue)
2626   Если (RootJsonValue.IsValid())
2628     Объявляет — FProperty* Property = USkeletalMesh::StaticClass()->FindPropertyByName(USkeletalMesh::GetMaterialsMemberName());
2630     Вызывает Mesh->PreEditChange(Property)
2631     Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaChangedPasteMaterialList", "Persona editor: Pasted material list"));
2632     Вызывает Mesh->Modify()
2633     Объявляет — TArray<FSkeletalMaterial> TempMaterials;
2634     Вызывает FJsonObjectConverter::JsonValueToUProperty(RootJsonValue, Property, &TempMaterials, 0, 0)
2636     Объявляет — TArray<FSkeletalMaterial>& MeshMaterials = Mesh->GetMaterials();
2637     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < TempMaterials.Num(); ++MaterialIndex)
2639       Если (MeshMaterials.IsValidIndex(MaterialIndex))
2641         Записывает в MeshMaterials[MaterialIndex].MaterialInterface значение TempMaterials[MaterialIndex].MaterialInterface
2642         Записывает в MeshMaterials[MaterialIndex].OverlayMaterialInterface значение TempMaterials[MaterialIndex].OverlayMaterialInterface
2647     Вызывает Mesh->PostEditChange()
```

<a id="sym-1069772"></a>

## FPersonaMeshDetails::OnCopyMaterialItem

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2652 · function

```
void FPersonaMeshDetails::OnCopyMaterialItem(int32 CurrentSlot)
```

AST · строки 2652–2679

```
2654 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2656 Если (Mesh != nullptr)
2658   Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2660   Если (Mesh->GetMaterials().IsValidIndex(CurrentSlot))
2662     Объявляет — const FSkeletalMaterial& Material = Mesh->GetMaterials()[CurrentSlot];
2664     Вызывает FJsonObjectConverter::UStructToJsonObject(FSkeletalMaterial::StaticStruct(), &Material, RootJsonObject, 0, 0)
2667   Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2668   Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2670   Объявляет — FString CopyStr;
2671   Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2672   Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2674   Если (!CopyStr.IsEmpty())
2676     Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1069773"></a>

## FPersonaMeshDetails::OnCanCopyMaterialItem

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2681 · function

```
bool FPersonaMeshDetails::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

AST · строки 2681–2691

```
2683 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2685 Если (Mesh != nullptr && !Mesh->IsCompiling())
2687   Возвращает Mesh->GetMaterials().IsValidIndex(CurrentSlot)
2690 Возвращает false
```

<a id="sym-1069774"></a>

## FPersonaMeshDetails::OnPasteMaterialItem

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2693 · function

```
void FPersonaMeshDetails::OnPasteMaterialItem(int32 CurrentSlot)
```

AST · строки 2693–2723

```
2695 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2697 Если (Mesh != nullptr)
2699   Объявляет — FString PastedText;
2700   Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2702   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2703   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2704   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
2706   Если (RootJsonObject.IsValid())
2708     Вызывает Mesh->PreEditChange(USkeletalMesh::StaticClass()->FindPropertyByName(USkeletalMesh::GetMaterialsMemberName()))
2709     Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaChangedPasteMaterialItem", "Persona editor: Pasted material item"));
2710     Вызывает Mesh->Modify()
2712     Если (Mesh->GetMaterials().IsValidIndex(CurrentSlot))
2714       Объявляет — FSkeletalMaterial TmpSkeletalMaterial;
2715       Вызывает FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FSkeletalMaterial::StaticStruct(), &TmpSkeletalMaterial, 0, 0)
2716       Записывает в Mesh->GetMaterials()[CurrentSlot].MaterialInterface значение TmpSkeletalMaterial.MaterialInterface
2717       Записывает в Mesh->GetMaterials()[CurrentSlot].OverlayMaterialInterface значение TmpSkeletalMaterial.OverlayMaterialInterface
2720     Вызывает Mesh->PostEditChange()
```

<a id="sym-1069775"></a>

## FPersonaMeshDetails::OnAttributePreChangePreventPostEditChange

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2725 · function

```
void FPersonaMeshDetails::OnAttributePreChangePreventPostEditChange(const int32 LODIndex,const FName LODInfoPropertyName)
```

AST · строки 2725–2738

```
2728 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2730 Если (Mesh == nullptr)
2732   Завершает вызов без значения
2735 Объявляет — constexpr bool bCallPostEditChange = false;
2736 Объявляет — constexpr bool bReregisterComponents = false;
2737 Вызывает ChangeScopes.Push(MakeUnique<FScopedSkeletalMeshPostEditChange>(Mesh, bCallPostEditChange, bReregisterComponents))
```

<a id="sym-1069776"></a>

## FPersonaMeshDetails::OnAttributeChangedPreventPostEditChange

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2740 · function

```
void FPersonaMeshDetails::OnAttributeChangedPreventPostEditChange(const int32 LODIndex,const FName LODInfoPropertyName,const bool bForceComponentRefresh)
```

AST · строки 2740–2755

```
2742 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
2744 Если (Mesh == nullptr)
2746   Завершает вызов без значения
2748 Вызывает ChangeScopes.Pop()
2749 Если (bForceComponentRefresh)
2751   Объявляет — const bool bCallPostEditChange = false;
2752   Объявляет — const bool bReregisterComponents = true;
2753   Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkelMeshChange(Mesh, bCallPostEditChange, bReregisterComponents);
```

<a id="sym-1069777"></a>

## FPersonaMeshDetails::PreventAttributePostEditChange

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2757 · function

```
void FPersonaMeshDetails::PreventAttributePostEditChange(TSharedPtr<IPropertyHandle> AttributeHandle,const int32 LODIndex,const FName PropertyName,const bool bForceComponentRefresh)
```

AST · строки 2757–2764

```
2759 Вызывает AttributeHandle->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FPersonaMeshDetails::OnAttributePreChangePreventPostEditChange, LODIndex, PropertyName))
2760 Вызывает AttributeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FPersonaMeshDetails::OnAttributeChangedPreventPostEditChange, LODIndex, PropertyName, bForceComponentRefresh))
2762 Вызывает AttributeHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FPersonaMeshDetails::OnAttributePreChangePreventPostEditChange, LODIndex, PropertyName))
2763 Вызывает AttributeHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FPersonaMeshDetails::OnAttributeChangedPreventPostEditChange, LODIndex, PropertyName, bForceComponentRefresh))
```

<a id="sym-1069778"></a>

## FPersonaMeshDetails::CustomizeLODInfoSetingsDetails

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2766 · function

```
void FPersonaMeshDetails::CustomizeLODInfoSetingsDetails(IDetailLayoutBuilder & DetailLayout,ULODInfoUILayout * LODInfoUILayout,TSharedRef<IPropertyHandle> LODInfoProperty,IDetailCategoryBuilder & LODCategory)
```

AST · строки 2766–2896

```
2768 Вызывает check(LODInfoUILayout)
2770 Объявляет — int32 LODIndex = LODInfoUILayout->GetLODIndex();
2771 Объявляет — USkeletalMesh* SkelMesh = LODInfoUILayout->GetPersonaToolkit()->GetPreviewMesh();
2772 Вызывает check(SkelMesh)
2774 Объявляет — TSharedPtr<IPropertyHandle> LODInfoIndexOriginal = LODInfoProperty->GetChildHandle(LODIndex);
2775 Вызывает check(LODInfoIndexOriginal->IsValidHandle())
2776 Вызывает DetailLayout.HideProperty(LODInfoIndexOriginal)
2779 Объявляет — TArray<UObject*> ExternalObjects;
2780 Вызывает ExternalObjects.Add(LODInfoUILayout)
2781 Объявляет — IDetailPropertyRow* LODInfoPropertyRow = LODCategory.AddExternalObjectProperty(ExternalObjects, "LODInfo");
2783 Вызывает LODInfoPropertyRow->Visibility(EVisibility::Collapsed)
2786 Объявляет — TSharedPtr<IPropertyHandle> LODInfoChild = LODInfoPropertyRow->GetPropertyHandle();
2787 Объявляет — uint32 NumInfoChildren = 0;
2788 Вызывает LODInfoChild->GetNumChildren(NumInfoChildren)
2789 Вызывает DetailLayout.HideProperty(LODInfoChild)
2791 Объявляет — IDetailGroup& LODInfoGroup = LODCategory.AddGroup(TEXT("LOD Info"), LOCTEXT("LODInfoGroupLabel", "LOD Info"));
2793 Объявляет — TAttribute<bool> EnabledAttrib = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled, LODIndex));
2795 Объявляет — constexpr bool bForceComponentRefreshTrue = true;
2796 Объявляет — constexpr bool bForceComponentRefreshFalse = false;
2798 Объявляет — TSharedPtr<IPropertyHandle> ScreenSizeHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, ScreenSize));
2799 Объявляет — IDetailPropertyRow& ScreenSizeRow = LODInfoGroup.AddPropertyRow(ScreenSizeHandle->AsShared()).EditCondition(EnabledAttrib, nullptr);
2800 Вызывает ScreenSizeRow.IsEnabled(EnabledAttrib)
2801 Вызывает PreventAttributePostEditChange(ScreenSizeHandle, LODIndex, ScreenSizeHandle->GetProperty()->GetFName(), bForceComponentRefreshTrue)
2802 Вызывает DetailLayout.HideProperty(ScreenSizeHandle)
2804 Объявляет — TSharedPtr<IPropertyHandle> LODHysteresisHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, LODHysteresis));
2805 Объявляет — IDetailPropertyRow& LODHysteresisRow = LODInfoGroup.AddPropertyRow(LODHysteresisHandle->AsShared());
2806 Вызывает LODHysteresisRow.IsEnabled(EnabledAttrib)
2807 Вызывает PreventAttributePostEditChange(LODHysteresisHandle, LODIndex, LODHysteresisHandle->GetProperty()->GetFName(), bForceComponentRefreshTrue)
2808 Вызывает DetailLayout.HideProperty(LODHysteresisHandle)
2810 Объявляет — TSharedPtr<IPropertyHandle> BonesToPrioritizeHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BonesToPrioritize));
2811 Объявляет — IDetailPropertyRow& BonesToPrioritizeRow = LODInfoGroup.AddPropertyRow(BonesToPrioritizeHandle->AsShared());
2812 Вызывает BonesToPrioritizeRow.IsEnabled(EnabledAttrib)
2813 Вызывает PreventAttributePostEditChange(BonesToPrioritizeHandle, LODIndex, BonesToPrioritizeHandle->GetProperty()->GetFName(), bForceComponentRefreshFalse)
2814 Вызывает DetailLayout.HideProperty(BonesToPrioritizeHandle)
2816 Объявляет — TSharedPtr<IPropertyHandle> SectionsToPrioritizeHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, SectionsToPrioritize));
2817 Объявляет — IDetailPropertyRow& SectionsToPrioritizeRow = LODInfoGroup.AddPropertyRow(SectionsToPrioritizeHandle->AsShared());
2818 Вызывает SectionsToPrioritizeRow.IsEnabled(EnabledAttrib)
2819 Вызывает PreventAttributePostEditChange(SectionsToPrioritizeHandle, LODIndex, SectionsToPrioritizeHandle->GetProperty()->GetFName(), bForceComponentRefreshFalse)
2820 Вызывает DetailLayout.HideProperty(SectionsToPrioritizeHandle)
2822 Объявляет — TSharedPtr<IPropertyHandle> WeightToPriortizeHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, WeightOfPrioritization));
2823 Объявляет — IDetailPropertyRow& WeightToPriortizeRow = LODInfoGroup.AddPropertyRow(WeightToPriortizeHandle->AsShared());
2824 Вызывает WeightToPriortizeRow.IsEnabled(EnabledAttrib)
2825 Вызывает PreventAttributePostEditChange(WeightToPriortizeHandle, LODIndex, WeightToPriortizeHandle->GetProperty()->GetFName(), bForceComponentRefreshFalse)
2826 Вызывает DetailLayout.HideProperty(WeightToPriortizeHandle)
2828 Объявляет — TSharedPtr<IPropertyHandle> AllowMeshDeformerHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, bAllowMeshDeformer));
2829 Объявляет — IDetailPropertyRow& AllowMeshDeformerRow = LODInfoGroup.AddPropertyRow(AllowMeshDeformerHandle->AsShared());
2830 Вызывает AllowMeshDeformerRow.IsEnabled(EnabledAttrib)
2834 Вызывает DetailLayout.HideProperty(AllowMeshDeformerHandle)
2836 Объявляет — const TArray<FName> HiddenProperties = { GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, ReductionSettings), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BakePose), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BakePoseOverride), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BonesToRemove), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BonesToPrioritize), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, SectionsToPrioritize), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, WeightOfPrioritization), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, ScreenSize), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, LODHysteresis), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BuildSettings), GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, bAllowMeshDeformer) };
2839 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumInfoChildren; ++ChildIndex)
2841   Объявляет — TSharedRef<IPropertyHandle> LODInfoChildHandle = LODInfoChild->GetChildHandle(ChildIndex).ToSharedRef();
2842   Если (!HiddenProperties.Contains(LODInfoChildHandle->GetProperty()->GetFName()))
2844     Вызывает LODInfoGroup.AddPropertyRow(LODInfoChildHandle)
2847     Объявляет — bool bShouldPreventPostEditChange = GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, SkinCacheUsage) != LODInfoChildHandle->GetProperty()->GetFName() && GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, MorphTargetPositionErrorTolerance) != LODInfoChildHandle->GetProperty()->GetFName();
2849     Если (bShouldPreventPostEditChange)
2851       Вызывает PreventAttributePostEditChange(LODInfoChildHandle, LODIndex, LODInfoChildHandle->GetProperty()->GetFName(), bForceComponentRefreshFalse)
2856 Объявляет — TSharedPtr<IPropertyHandle> BakePoseHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BakePose));
2857 Вызывает DetailLayout.HideProperty(BakePoseHandle)
2858 Операция — LODInfoGroup.AddWidgetRow() .IsEnabled(EnabledAttrib) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BakePoseTitle", "Bake Pose")) ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(BakePoseHandle) .AllowedClass(UAnimSequence::StaticClass()) .OnShouldFilterAsset(this, &FPersonaMeshDetails::FilterOutBakePose, SkelMesh->GetSkeleton()) ]
2874 Объявляет — TSharedPtr<IPropertyHandle> BakePoseOverrideHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BakePoseOverride));
2875 Вызывает DetailLayout.HideProperty(BakePoseOverrideHandle)
2876 Операция — LODInfoGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BakePoseOverrideTitle", "Bake Pose Override")) .ToolTipText(LOCTEXT("BakePoseOverrideToolTip", "This is to override BakePose, the source BakePose could be disabled if LOD Setting is used.")) ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(BakePoseOverrideHandle) .AllowedClass(UAnimSequence::StaticClass()) .OnShouldFilterAsset(this, &FPersonaMeshDetails::FilterOutBakePose, SkelMesh->GetSkeleton()) ]
2892 Объявляет — TSharedPtr<IPropertyHandle> RemovedBonesHandle = LODInfoChild->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSkeletalMeshLODInfo, BonesToRemove));
2893 Объявляет — IDetailPropertyRow& RemoveBonesRow = LODInfoGroup.AddPropertyRow(RemovedBonesHandle->AsShared());
2894 Вызывает RemoveBonesRow.IsEnabled(EnabledAttrib)
2895 Вызывает PreventAttributePostEditChange(RemovedBonesHandle, LODIndex, RemovedBonesHandle->GetProperty()->GetFName(), bForceComponentRefreshFalse)
```

<a id="sym-1069779"></a>

## FPersonaMeshDetails::AddLODLevelCategories

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 2898 · function

```
void FPersonaMeshDetails::AddLODLevelCategories(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 2898–3252

```
2900 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
2902 Если (SkelMesh)
2904   Объявляет — const int32 SkelMeshLODCount = SkelMesh->GetLODNum();
2906   Вызывает ClothComboBoxes.Reset()
2910   Объявляет — FString MaterialCategoryName = FString(TEXT("Material Slots"));
2911   Объявляет — IDetailCategoryBuilder& MaterialCategory = DetailLayout.EditCategory(*MaterialCategoryName, FText::GetEmpty(), ECategoryPriority::Important);
2912   Операция — MaterialCategory .AddCustomRow(LOCTEXT("AddLODLevelCategories_MaterialArrayOperationAdd", "Materials Operation Add Material Slot")) .RowTag(TEXT("MaterialSlots")) .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FPersonaMeshDetails::OnCopyMaterialList), FCanExecuteAction::CreateSP(this, &FPersonaMeshDetails::OnCanCopyMaterialList))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FPersonaMeshDetails::OnPasteMaterialList))) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AddLODLevelCategories_MaterialArrayOperations", "Material Slots")) ] .ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPersonaMeshDetails::GetMaterialArrayText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Text(LOCTEXT("AddLODLevelCategories_MaterialArrayOpAdd", "Add Material Slot")) .ToolTipText(LOCTEXT("AddLODLevelCategories_MaterialArrayOpAdd_Tooltip", "Add Material Slot at the end of the Material slot array. Those Material slots can be used to override a LODs section, (not the base LOD)")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &FPersonaMeshDetails::AddMaterialSlot) .IsEnabled(true) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
2966   Объявляет — FMaterialListDelegates MaterialListDelegates;
2968   Вызывает MaterialListDelegates.OnGetMaterials.BindSP(this, &FPersonaMeshDetails::OnGetMaterialsForArray, 0)
2969   Вызывает MaterialListDelegates.OnMaterialChanged.BindSP(this, &FPersonaMeshDetails::OnMaterialArrayChanged, 0)
2970   Вызывает MaterialListDelegates.OnGenerateCustomNameWidgets.BindSP(this, &FPersonaMeshDetails::OnGenerateCustomNameWidgetsForMaterialArray)
2971   Вызывает MaterialListDelegates.OnGenerateCustomMaterialWidgets.BindSP(this, &FPersonaMeshDetails::OnGenerateCustomMaterialWidgetsForMaterialArray, 0)
2972   Вызывает MaterialListDelegates.OnGenerateExtraBottomWidget.BindSP(this, &FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget, 0)
2973   Вызывает MaterialListDelegates.OnMaterialListDirty.BindSP(this, &FPersonaMeshDetails::OnMaterialListDirty)
2975   Вызывает MaterialListDelegates.OnCopyMaterialItem.BindSP(this, &FPersonaMeshDetails::OnCopyMaterialItem)
2976   Вызывает MaterialListDelegates.OnCanCopyMaterialItem.BindSP(this, &FPersonaMeshDetails::OnCanCopyMaterialItem)
2977   Вызывает MaterialListDelegates.OnPasteMaterialItem.BindSP(this, &FPersonaMeshDetails::OnPasteMaterialItem)
2980   Объявляет — TArray<FAssetData> MaterialListOwner;
2981   Вызывает MaterialListOwner.Add(SkelMesh)
2982   Вызывает MaterialCategory.AddCustomBuilder(MakeShareable(new FMaterialList(MaterialCategory.GetParentLayout(), MaterialListDelegates, MaterialListOwner, false, true)))
2986   Объявляет — int32 CurrentLodIndex = 0;
2987   Если (GetPersonaToolkit()->GetPreviewMeshComponent() != nullptr)
2989     Записывает в CurrentLodIndex значение GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD()
2992   Объявляет — FString LODControllerCategoryName = FString(TEXT("LODCustomMode"));
2993   Объявляет — FText LODControllerString = LOCTEXT("LODCustomModeCategoryName", "LOD Picker");
2995   Объявляет — IDetailCategoryBuilder& LODCustomModeCategory = DetailLayout.EditCategory(*LODControllerCategoryName, LODControllerString, ECategoryPriority::Important);
2996   Записывает в LodCustomCategory значение &LODCustomModeCategory
2998   Операция — LODCustomModeCategory.AddCustomRow((LOCTEXT("LODCustomModeSelect", "Select LOD"))) .RowTag("SelectLOD") .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LODCustomModeSelectTitle", "LOD")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(this, &FPersonaMeshDetails::IsLodComboBoxEnabledForLodPicker) ] .ValueContent() [ OnGenerateLodComboBoxForLodPicker() ]
3012   Операция — LODCustomModeCategory.AddCustomRow((LOCTEXT("LODCustomModeFirstRowName", "LODCustomMode"))) .RowTag("LODCustomMode") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPersonaMeshDetails::GetLODCustomModeNameContent, (int32)INDEX_NONE) .ToolTipText(LOCTEXT("LODCustomModeFirstRowTooltip", "Custom Mode shows multiple LOD's properties at the same time for easier editing.")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsLODCustomModeCheck, (int32)INDEX_NONE) .OnCheckStateChanged(this, &FPersonaMeshDetails::SetLODCustomModeCheck, (int32)INDEX_NONE) .ToolTipText(LOCTEXT("LODCustomModeFirstRowTooltip", "Custom Mode shows multiple LOD's properties at the same time for easier editing.")) ]
3029   Вызывает LodCategories.Empty(SkelMeshLODCount)
3030   Вызывает DetailDisplayLODs.Reset()
3031   Объявляет — auto ClearLODInfoLayouts = [this, &SkelMeshLODCount, SkelMesh]() { for (ULODInfoUILayout* LODInfoUILayout : LODInfoUILayouts) { SkelMesh->GetOnVertexAttributesArrayChanged().RemoveAll(LODInfoUILayout); LODInfoUILayout->RemoveFromRoot(); LODInfoUILayout->MarkAsGarbage(); LODInfoUILayout = nullptr; } LODInfoUILayouts.Reset(SkelMeshLODCount); };
3043   Вызывает ClearLODInfoLayouts()
3046   Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshLODCount; ++LODIndex)
3049     Объявляет — ULODInfoUILayout* LODInfoUILayout = NewObject<ULODInfoUILayout>(GetTransientPackage(), FName(*(FGuid::NewGuid().ToString())), RF_Standalone);
3050     Вызывает LODInfoUILayout->AddToRoot()
3051     Объявляет — FSkeletalMeshLODInfo* LODInfoPtr = SkelMesh->GetLODInfo(LODIndex);
3052     Если (!LODInfoPtr || !SkelMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
3055       Вызывает UE_ASSET_LOG(LogSkeletalMeshPersonaMeshDetail, Error, SkelMesh, TEXT("Missing LOD %d data, cannot build persona mesh UI"), LODIndex)
3056       Переходит к следующей итерации — continue;
3058     Объявляет — const FSkeletalMeshLODModel& LODModel = SkelMesh->GetImportedModel()->LODModels[LODIndex];
3059     Вызывает LODInfoUILayout->SetReferenceLODInfo(GetPersonaToolkit(), LODIndex)
3060     Вызывает SkelMesh->GetOnVertexAttributesArrayChanged().AddUObject(LODInfoUILayout, &ULODInfoUILayout::RefreshReferenceLODInfo)
3061     Вызывает LODInfoUILayouts.Add(LODInfoUILayout)
3064     Объявляет — bool IsViewportLOD = (CurrentLodIndex == 0 ? 0 : CurrentLodIndex - 1) == LODIndex;
3065     Вызывает DetailDisplayLODs.Add(true)
3066     Операция — LODCustomModeCategory.AddCustomRow(( LOCTEXT("LODCustomModeRowName", "LODCheckBoxRowName")), true) .RowTag("LODCheckBoxRowName") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPersonaMeshDetails::GetLODCustomModeNameContent, LODIndex) .IsEnabled(this, &FPersonaMeshDetails::IsLODCustomModeEnable, LODIndex) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsLODCustomModeCheck, LODIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::SetLODCustomModeCheck, LODIndex) .IsEnabled(this, &FPersonaMeshDetails::IsLODCustomModeEnable, LODIndex) ]
3083     Объявляет — TSharedRef<IPropertyHandle> LODInfoProperty = DetailLayout.GetProperty(FName("SourceModels"), USkeletalMesh::StaticClass());
3085     Объявляет — uint32 NumChildren = 0;
3086     Вызывает LODInfoProperty->GetNumChildren(NumChildren)
3089     Если (NumChildren <= (uint32)LODIndex)
3091       Вызывает ClearLODInfoLayouts()
3092       Выходит из ближайшего цикла или switch — break;
3095     Объявляет — IDetailCategoryBuilder& LODCategory = GetLODIndexCategory(DetailLayout, LODIndex);
3096     Вызывает LodCategories.Add(&LODCategory)
3097     Объявляет — TSharedRef<SWidget> LODCategoryWidget = SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text_Raw(this, &FPersonaMeshDetails::GetLODImportedText, LODIndex) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ];
3108     Вызывает LODCategory.HeaderContent(LODCategoryWidget)
3110     Объявляет — FSectionListDelegates SectionListDelegates;
3112     Вызывает SectionListDelegates.OnGetSections.BindSP(this, &FPersonaMeshDetails::OnGetSectionsForView, LODIndex)
3113     Вызывает SectionListDelegates.OnSectionChanged.BindSP(this, &FPersonaMeshDetails::OnSectionChanged)
3114     Вызывает SectionListDelegates.OnGenerateCustomNameWidgets.BindSP(this, &FPersonaMeshDetails::OnGenerateCustomNameWidgetsForSection)
3115     Вызывает SectionListDelegates.OnGenerateCustomSectionWidgets.BindSP(this, &FPersonaMeshDetails::OnGenerateCustomSectionWidgetsForSection)
3117     Вызывает SectionListDelegates.OnCopySectionList.BindSP(this, &FPersonaMeshDetails::OnCopySectionList, LODIndex)
3118     Вызывает SectionListDelegates.OnCanCopySectionList.BindSP(this, &FPersonaMeshDetails::OnCanCopySectionList, LODIndex)
3119     Вызывает SectionListDelegates.OnPasteSectionList.BindSP(this, &FPersonaMeshDetails::OnPasteSectionList, LODIndex)
3120     Вызывает SectionListDelegates.OnCopySectionItem.BindSP(this, &FPersonaMeshDetails::OnCopySectionItem)
3121     Вызывает SectionListDelegates.OnCanCopySectionItem.BindSP(this, &FPersonaMeshDetails::OnCanCopySectionItem)
3122     Вызывает SectionListDelegates.OnPasteSectionItem.BindSP(this, &FPersonaMeshDetails::OnPasteSectionItem)
3123     Вызывает SectionListDelegates.OnEnableSectionItem.BindSP(this, &FPersonaMeshDetails::OnSectionEnabledChanged)
3125     Объявляет — FName SkeletalMeshSectionListName = FName(*(FString(TEXT("SkeletalMeshSectionListNameLOD_")) + FString::FromInt(LODIndex)));
3126     Вызывает LODCategory.AddCustomBuilder(MakeShareable(new FSectionList(LODCategory.GetParentLayout(), SectionListDelegates, false, 48, LODIndex, SkeletalMeshSectionListName)))
3128     Вызывает GetPersonaToolkit()->GetPreviewScene()->RegisterOnSelectedLODChanged(FOnSelectedLODChanged::CreateSP(this, &FPersonaMeshDetails::UpdateLODCategoryVisibility))
3131     Если (LODInfoProperty->IsValidHandle())
3134       Вызывает CustomizeLODInfoSetingsDetails(DetailLayout, LODInfoUILayout, LODInfoProperty, LODCategory)
3136       Объявляет — bool bIsbuildAvailable = SkelMesh->HasMeshDescription(LODIndex);
3140       Объявляет — bool LodCannotRegenerate = (SkelMesh->GetLODInfo(LODIndex) != nullptr && LODIndex == SkelMesh->GetLODInfo(LODIndex)->ReductionSettings.BaseLOD && SkelMesh->GetLODInfo(LODIndex)->bHasBeenSimplified && !bIsbuildAvailable);
3145       Объявляет — bool bShowGenerateButtons = !LodCannotRegenerate;
3147       Объявляет — bool bShowReimportButtons = LODIndex != 0;
3148       Объявляет — bool bShowRemoveButtons = LODIndex != 0;
3151       Если (IsAutoMeshReductionAvailable() && bShowGenerateButtons)
3154         Вызывает ReductionSettingsWidgetsPerLOD.Add(LODIndex, MakeShareable(new FSkeletalMeshReductionSettingsLayout(SkelMesh->GetLODInfo(LODIndex)->ReductionSettings , bIsbuildAvailable , LODIndex , FIsLODSettingsEnabledDelegate::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled) , FModifyMeshLODSettingsDelegate::CreateSP(this, &FPersonaMeshDetails::ModifyMeshLODSettings))))
3160         Вызывает LODCategory.AddCustomBuilder(ReductionSettingsWidgetsPerLOD[LODIndex].ToSharedRef())
3165       Если (bIsbuildAvailable && (!SkelMesh->GetLODInfo(LODIndex)->bHasBeenSimplified || SkelMesh->GetLODInfo(LODIndex)->ReductionSettings.BaseLOD == LODIndex))
3168         Вызывает BuildSettingsWidgetsPerLOD.Add(LODIndex, MakeShareable(new FSkeletalMeshBuildSettingsLayout(SkelMesh->GetLODInfo(LODIndex)->BuildSettings , LODIndex , FIsLODSettingsEnabledDelegate::CreateLambda([](int32 InLODIndex)->bool {return true;}) , FModifyMeshLODSettingsDelegate::CreateSP(this, &FPersonaMeshDetails::ModifyMeshLODSettings))))
3173         Вызывает LODCategory.AddCustomBuilder(BuildSettingsWidgetsPerLOD[LODIndex].ToSharedRef())
3176       Объявляет — EButtonFlags ButtonFlags = EButtonFlags::None;
3177       Если (bShowGenerateButtons)
3179         Обновляет ButtonFlags операцией |= с EButtonFlags::Generate
3181       Если (bShowReimportButtons)
3183         Обновляет ButtonFlags операцией |= с EButtonFlags::Reimport | EButtonFlags::ReimportNewFile
3185       Если (bShowRemoveButtons)
3187         Обновляет ButtonFlags операцией |= с EButtonFlags::RemoveLOD | EButtonFlags::RemoveGeometry
3190       Если (ButtonFlags != EButtonFlags::None)
3192         Объявляет — FString MeshDescriptionReferenceIDString = LODModel.GetLODModelDeriveDataKey();
3193         Операция — LODCategory.AddCustomRow(LOCTEXT("LODButtonsRow", "LOD Buttons")) .RowTag(TEXT("LODButtons")) .ValueContent() .HAlign(HAlign_Fill) [ SNew(SSkeletalLODActions) .LODIndex(LODIndex) .PersonaToolkit(GetPersonaToolkit()) .ButtonFlags(ButtonFlags) .MeshDescriptionReferenceIDString(MeshDescriptionReferenceIDString) .BuildAvailable(bIsbuildAvailable) .OnApplyLODChangeClicked(this, &FPersonaMeshDetails::ApplyLODChanges, LODIndex) .OnRemoveLODClicked(this, &FPersonaMeshDetails::RemoveOneLOD, LODIndex) .OnRemoveGeometryClicked(this, &FPersonaMeshDetails::RemoveGeometryFromLOD, LODIndex) .OnReimportClicked(this, &FPersonaMeshDetails::OnReimportLodClicked, EReimportButtonType::Reimport, LODIndex) .OnReimportNewFileClicked(this, &FPersonaMeshDetails::OnReimportLodClicked, EReimportButtonType::ReimportWithNewFile, LODIndex) ]
3213     Вызывает LODCategory.SetCategoryVisibility(IsViewportLOD)
3217   Если (SkelMeshLODCount > 1)
3219     Вызывает LODCustomModeCategory.SetCategoryVisibility(true)
3220     Вызывает LODCustomModeCategory.SetShowAdvanced(false)
3224   Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < SkelMeshLODCount; ++DetailLODIndex)
3226     Объявляет — int32 LodCheckValue = GetPersonaToolkit()->GetCustomData(CustomDataKey_LODVisibilityState + DetailLODIndex);
3227     Если (LodCheckValue != INDEX_NONE && DetailDisplayLODs.IsValidIndex(DetailLODIndex))
3229       Записывает в DetailDisplayLODs[DetailLODIndex] значение LodCheckValue > 0
3234   Объявляет — bool bCustomLodEditMode = GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0;
3235   Если (bCustomLodEditMode)
3237     Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < SkelMeshLODCount; ++DetailLODIndex)
3239       Если (!LodCategories.IsValidIndex(DetailLODIndex))
3241         Выходит из ближайшего цикла или switch — break;
3243       Вызывает LodCategories[DetailLODIndex]->SetCategoryVisibility(DetailDisplayLODs[DetailLODIndex])
3247   Если (LodCustomCategory != nullptr)
3249     Вызывает LodCustomCategory->SetShowAdvanced(bCustomLodEditMode)
```

<a id="sym-1069780"></a>

## FPersonaMeshDetails::AddLODLevelCategories::__anon0bb9ef681d02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3032 · function

```
FPersonaMeshDetails::AddLODLevelCategories::__anon0bb9ef681d02()
```

Лямбда AST · строки 3032–3041

```
3031 Захват лямбды — [this, &SkelMeshLODCount, SkelMesh]
3033 Перебор — for (ULODInfoUILayout* LODInfoUILayout : LODInfoUILayouts)
3035   Вызывает SkelMesh->GetOnVertexAttributesArrayChanged().RemoveAll(LODInfoUILayout)
3036   Вызывает LODInfoUILayout->RemoveFromRoot()
3037   Вызывает LODInfoUILayout->MarkAsGarbage()
3038   Записывает в LODInfoUILayout значение nullptr
3040 Вызывает LODInfoUILayouts.Reset(SkelMeshLODCount)
```

<a id="sym-1069781"></a>

## FPersonaMeshDetails::AddLODLevelCategories::__anon0bb9ef681e02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3170 · function

```
bool FPersonaMeshDetails::AddLODLevelCategories::__anon0bb9ef681e02(int32 InLODIndex)
```

Лямбда AST · строки 3170–3170

```
3170 Захват лямбды — []
3170 Возвращает true
```

<a id="sym-1069782"></a>

## FPersonaMeshDetails::GetLODCustomModeNameContent

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3254 · function

```
FText FPersonaMeshDetails::GetLODCustomModeNameContent(int32 LODIndex) const
```

AST · строки 3254–3261

```
3256 Если (LODIndex == INDEX_NONE)
3258   Возвращает LOCTEXT("GetLODCustomModeNameContent_None", "Custom")
3260 Возвращает FText::Format(LOCTEXT("GetLODCustomModeNameContent", "LOD {0}"), LODIndex)
```

<a id="sym-1069783"></a>

## FPersonaMeshDetails::IsLODCustomModeCheck

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3263 · function

```
ECheckBoxState FPersonaMeshDetails::IsLODCustomModeCheck(int32 LODIndex) const
```

AST · строки 3263–3270

```
3265 Если (LODIndex == INDEX_NONE)
3267   Возвращает (GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
3269 Возвращает DetailDisplayLODs[LODIndex] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069784"></a>

## FPersonaMeshDetails::SetLODCustomModeCheck

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3272 · function

```
void FPersonaMeshDetails::SetLODCustomModeCheck(ECheckBoxState NewState,int32 LODIndex)
```

AST · строки 3272–3322

```
3274 Объявляет — int32 CurrentLodIndex = 0;
3275 Если (GetPersonaToolkit()->GetPreviewMeshComponent() != nullptr)
3277   Записывает в CurrentLodIndex значение GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD()
3279 Если (LODIndex == INDEX_NONE)
3281   Если (NewState == ECheckBoxState::Unchecked)
3283     Вызывает GetPersonaToolkit()->SetCustomData(CustomDataKey_LODEditMode, 0)
3284     Вызывает SetCurrentLOD(CurrentLodIndex)
3285     Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < LODCount; ++DetailLODIndex)
3287       Если (!LodCategories.IsValidIndex(DetailLODIndex))
3289         Выходит из ближайшего цикла или switch — break;
3291       Вызывает LodCategories[DetailLODIndex]->SetCategoryVisibility(DetailLODIndex == (CurrentLodIndex == 0 ? 0 : CurrentLodIndex - 1))
3294   Иначе
3296     Вызывает GetPersonaToolkit()->SetCustomData(CustomDataKey_LODEditMode, 1)
3297     Вызывает SetCurrentLOD(0)
3300 Иначе
3300   Если ((GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0))
3302     Записывает в DetailDisplayLODs[LODIndex] значение NewState == ECheckBoxState::Checked
3303     Вызывает GetPersonaToolkit()->SetCustomData(CustomDataKey_LODVisibilityState + LODIndex, DetailDisplayLODs[LODIndex] ? 1 : 0)
3306 Если ((GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0))
3308   Цикл — for (int32 DetailLODIndex = 0; DetailLODIndex < LODCount; ++DetailLODIndex)
3310     Если (!LodCategories.IsValidIndex(DetailLODIndex))
3312       Выходит из ближайшего цикла или switch — break;
3314     Вызывает LodCategories[DetailLODIndex]->SetCategoryVisibility(DetailDisplayLODs[DetailLODIndex])
3318 Если (LodCustomCategory != nullptr)
3320   Вызывает LodCustomCategory->SetShowAdvanced((GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0))
```

<a id="sym-1069785"></a>

## FPersonaMeshDetails::IsLODCustomModeEnable

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3324 · function

```
bool FPersonaMeshDetails::IsLODCustomModeEnable(int32 LODIndex) const
```

AST · строки 3324–3332

```
3326 Если (LODIndex == INDEX_NONE)
3329   Возвращает true
3331 Возвращает (GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0)
```

<a id="sym-1069786"></a>

## FPersonaMeshDetails::GetLodSliderMaxValue

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3334 · function

```
TOptional<int32> FPersonaMeshDetails::GetLodSliderMaxValue() const
```

AST · строки 3334–3344

```
3336 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3338 Если (SkelMesh && !SkelMesh->IsCompiling())
3340   Возвращает SkelMesh->GetLODNum() + PersonaMeshDetailsConstants::LodSliderExtension
3343 Возвращает 0
```

<a id="sym-1069787"></a>

## FPersonaMeshDetails::CustomizeSkinWeightProfiles

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3346 · function

```
void FPersonaMeshDetails::CustomizeSkinWeightProfiles(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 3346–3387

```
3348 Объявляет — TSharedRef<IPropertyHandle> SkinWeightProfilesProperty = DetailLayout.GetProperty(FName("SkinWeightProfiles"), USkeletalMesh::StaticClass());
3349 Вызывает DetailLayout.EditCategory("SkinWeights", LOCTEXT("SkinWeightsCategory", "Skin Weights"))
3351 Объявляет — IDetailPropertyRow& Row = DetailLayout.AddPropertyToCategory(SkinWeightProfilesProperty);
3352 Операция — Row.CustomWidget(true) .NameContent() [ SkinWeightProfilesProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SkinWeightProfilesProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SComboButton) .VAlign(EVerticalAlignment::VAlign_Bottom) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] .OnGetMenuContent(this, &FPersonaMeshDetails::CreateSkinWeightProfileMenuContent) .ToolTipText(LOCTEXT("ImportSkinWeightButtonToolTip", "Import a new Skin Weight Profile")) ] ]
```

<a id="sym-1069788"></a>

## FPersonaMeshDetails::CreateSkinWeightProfileMenuContent

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3389 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::CreateSkinWeightProfileMenuContent()
```

AST · строки 3389–3479

```
3391 Объявляет — FMenuBuilder AddProfileMenuBuilder(true, nullptr, nullptr, true);
3394 Вызывает AddProfileMenuBuilder.AddMenuEntry(LOCTEXT("ImportOverrideLabel", "Import Skin Weight Profile"), LOCTEXT("ImportOverrideToolTip", "Import a new Skin Weight Profile"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, WeakSkeletalMeshPtr = SkeletalMeshPtr]() { if (USkeletalMesh* SkeletalMesh = WeakSkeletalMeshPtr.Get()) { FScopedTransaction ScopedTransaction(LOCTEXT("ImportSkinWeightProfile", "Import Skin Weight Profile from FBX")); SkeletalMesh->Modify(); FSkinWeightProfileHelpers::ImportSkinWeightProfile(SkeletalMesh); RequestLayoutUpdate(); } })))
3408 Если (USkeletalMesh* Mesh = SkeletalMeshPtr.Get())
3410   Объявляет — const int32 NumLODs = Mesh->GetLODNum();
3411   Объявляет — const int32 NumProfiles = Mesh->GetNumSkinWeightProfiles();
3414   Если (NumProfiles > 0 && NumLODs > 1)
3417     Объявляет — bool bSeparatorAdded = false;
3420     Объявляет — const TArray<FSkinWeightProfileInfo>& ProfilesInfo = Mesh->GetSkinWeightProfiles();
3421     Цикл — for (int32 Index = 0; Index < NumProfiles; ++Index)
3423       Если (ProfilesInfo[Index].PerLODSourceFiles.Num() < NumLODs)
3426         Объявляет — bool bHaveImportedNonBaseLODs = false;
3427         Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; ++LODIndex)
3429           Если (!Mesh->GetLODInfo(LODIndex)->bHasBeenSimplified)
3431             Записывает в bHaveImportedNonBaseLODs значение true
3432             Выходит из ближайшего цикла или switch — break;
3436         Если (bHaveImportedNonBaseLODs)
3438           Если (!bSeparatorAdded)
3440             Вызывает AddProfileMenuBuilder.AddMenuSeparator()
3441             Записывает в bSeparatorAdded значение true
3444           Вызывает AddProfileMenuBuilder.AddSubMenu(FText::FromName(ProfilesInfo[Index].Name), LOCTEXT("ProfileOptions", "Skin Weight Profile specific options"), FNewMenuDelegate::CreateLambda([this, NumLODs](FMenuBuilder& MenuBuilder, const FSkinWeightProfileInfo& Info) { for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex) { USkeletalMesh* SkeletalMesh = SkeletalMeshPtr.Get(); // If we have not yet imported weights for this LOD, and if the Mesh LOD is imported (not generated) const FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LODIndex); if (!Info.PerLODSourceFiles.Contains(LODIndex) && (SkeletalMesh && LODInfo && !LODInfo->bHasBeenSimplified)) { const FText Label = FText::Format(LOCTEXT("ImportOverrideText", "Import Weights for LOD {0}"), FText::AsNumber(LODIndex)); MenuBuilder.AddMenuEntry(Label, Label, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, WeakSkeletalMeshPtr = SkeletalMeshPtr, ProfileName = Info.Name, LODIndex]() { if (USkeletalMesh* SkeletalMesh = WeakSkeletalMeshPtr.Get()) { FScopedTransaction ScopedTransaction(LOCTEXT("ImportSkinWeightProfileLOD", "Import Skin Weight Profile LOD from FBX")); SkeletalMesh->Modify(); FSkinWeightProfileHelpers::ImportSkinWeightProfileLOD(SkeletalMesh, ProfileName, LODIndex); RequestLayoutUpdate(); } }))); } } }, ProfilesInfo[Index]))
3478 Возвращает AddProfileMenuBuilder.MakeWidget()
```

<a id="sym-1069789"></a>

## FPersonaMeshDetails::CreateSkinWeightProfileMenuContent::__anon0bb9ef681f02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3396 · function

```
FPersonaMeshDetails::CreateSkinWeightProfileMenuContent::__anon0bb9ef681f02()
```

Лямбда AST · строки 3396–3405

```
3395 Захват лямбды — [this, WeakSkeletalMeshPtr = SkeletalMeshPtr]
3397 Если (USkeletalMesh* SkeletalMesh = WeakSkeletalMeshPtr.Get())
3399   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ImportSkinWeightProfile", "Import Skin Weight Profile from FBX"));
3400   Вызывает SkeletalMesh->Modify()
3402   Вызывает FSkinWeightProfileHelpers::ImportSkinWeightProfile(SkeletalMesh)
3403   Вызывает RequestLayoutUpdate()
```

<a id="sym-1069790"></a>

## FPersonaMeshDetails::CreateSkinWeightProfileMenuContent::__anon0bb9ef682002

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3446 · function

```
FPersonaMeshDetails::CreateSkinWeightProfileMenuContent::__anon0bb9ef682002(FMenuBuilder& MenuBuilder, const FSkinWeightProfileInfo& Info)
```

Лямбда AST · строки 3446–3471

```
3445 Захват лямбды — [this, NumLODs]
3447 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
3449   Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshPtr.Get();
3452   Объявляет — const FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(LODIndex);
3454   Если (!Info.PerLODSourceFiles.Contains(LODIndex) && (SkeletalMesh && LODInfo && !LODInfo->bHasBeenSimplified))
3456     Объявляет — const FText Label = FText::Format(LOCTEXT("ImportOverrideText", "Import Weights for LOD {0}"), FText::AsNumber(LODIndex));
3457     Вызывает MenuBuilder.AddMenuEntry(Label, Label, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, WeakSkeletalMeshPtr = SkeletalMeshPtr, ProfileName = Info.Name, LODIndex]() { if (USkeletalMesh* SkeletalMesh = WeakSkeletalMeshPtr.Get()) { FScopedTransaction ScopedTransaction(LOCTEXT("ImportSkinWeightProfileLOD", "Import Skin Weight Profile LOD from FBX")); SkeletalMesh->Modify(); FSkinWeightProfileHelpers::ImportSkinWeightProfileLOD(SkeletalMesh, ProfileName, LODIndex); RequestLayoutUpdate(); } })))
```

<a id="sym-1069791"></a>

## FPersonaMeshDetails::CreateSkinWeightProfileMenuContent::__anon0bb9ef682002::__anon0bb9ef682102

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3459 · function

```
FPersonaMeshDetails::CreateSkinWeightProfileMenuContent::__anon0bb9ef682002::__anon0bb9ef682102()
```

Лямбда AST · строки 3459–3468

```
3458 Захват лямбды — [this, WeakSkeletalMeshPtr = SkeletalMeshPtr, ProfileName = Info.Name, LODIndex]
3460 Если (USkeletalMesh* SkeletalMesh = WeakSkeletalMeshPtr.Get())
3462   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ImportSkinWeightProfileLOD", "Import Skin Weight Profile LOD from FBX"));
3463   Вызывает SkeletalMesh->Modify()
3465   Вызывает FSkinWeightProfileHelpers::ImportSkinWeightProfileLOD(SkeletalMesh, ProfileName, LODIndex)
3466   Вызывает RequestLayoutUpdate()
```

<a id="sym-1069792"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3481 · function

```
void FPersonaMeshDetails::CustomizeLODSettingsCategories(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 3481–3693

```
3483 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3484 Записывает в LODCount значение SkelMesh->GetLODNum()
3486 Вызывает UpdateLODNames()
3488 Объявляет — IDetailCategoryBuilder& LODSettingsCategory = DetailLayout.EditCategory("LodSettings", LOCTEXT("LodSettingsCategory", "LOD Settings"), ECategoryPriority::TypeSpecific);
3490 Объявляет — TSharedPtr<SWidget> LodTextPtr;
3492 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("LODImport", "LOD Import")) .RowTag("LODImport") .NameContent() [ SAssignNew(LodTextPtr, STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LODImport", "LOD Import")) ] .ValueContent() [ SNew(STextComboBox) .ContentPadding(0.f) .OptionsSource(&LODNames) .InitiallySelectedItem(LODNames[0]) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnSelectionChanged(this, &FPersonaMeshDetails::OnImportLOD, &DetailLayout) ]
3511 Объявляет — const int32 MinAllowedLOD = 1;
3512 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("NumberOfLODs", "Number of LODs")) .RowTag("NumberOfLODs") .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([]()->EVisibility { return IsAutoMeshReductionAvailable()? EVisibility::Visible : EVisibility::Hidden; }))) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NumberOfLODs", "Number of LODs")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FPersonaMeshDetails::GetLODCount) .OnValueChanged(this, &FPersonaMeshDetails::OnLODCountChanged) .OnValueCommitted(this, &FPersonaMeshDetails::OnLODCountCommitted) .MinValue(MinAllowedLOD) .MaxValue(this, &FPersonaMeshDetails::GetLodSliderMaxValue) .ToolTipText(this, &FPersonaMeshDetails::GetLODCountTooltip) .IsEnabled(IsAutoMeshReductionAvailable()) ]
3534 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("ApplyChanges", "Apply Changes")) .RowTag("ApplyChanges") .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([]()->EVisibility { return IsAutoMeshReductionAvailable() ? EVisibility::Visible : EVisibility::Hidden; }))) .ValueContent() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &FPersonaMeshDetails::OnApplyChanges) .IsEnabled(this, &FPersonaMeshDetails::IsGenerateAvailable) [ SNew(STextBlock) .Text(this, &FPersonaMeshDetails::GetApplyButtonText) .Font(DetailLayout.GetDetailFont()) ] ]
3551 Объявляет — TSharedPtr<IPropertyHandle> LODSettingAssetPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetLODSettingsMemberName(), USkeletalMesh::StaticClass());
3552 Вызывает DetailLayout.HideProperty(LODSettingAssetPropertyHandle)
3553 Операция — LODSettingsCategory.AddCustomRow(LODSettingAssetPropertyHandle->GetPropertyDisplayName()) .RowTag(TEXT("LodSettingsAsset")) .NameContent() [ LODSettingAssetPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(150) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SObjectPropertyEntryBox) .AllowedClass(USkeletalMeshLODSettings::StaticClass()) .PropertyHandle(LODSettingAssetPropertyHandle) .ThumbnailPool(DetailLayout.GetThumbnailPool()) .OnObjectChanged(this, &FPersonaMeshDetails::OnLODSettingsSelected) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .ToolTipText(LOCTEXT("GenerateAsset_Tooltip", "Save current LOD info to new or existing asset and use it")) .OnClicked(this, &FPersonaMeshDetails::OnSaveLODSettings) [ SNew(STextBlock) .Text(LOCTEXT("GenerateAsset_Lable", "Generate Asset...")) .Font(DetailLayout.GetDetailFont()) ] ] ]
3586 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("NoRefStreamingLODBias", "NoRef Streaming LOD Bias")) .RowTag("NoRefStreamingLODBias") .IsEnabled(TAttribute<bool>::CreateLambda([this]() { return GetLODCount() > 1; })) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NoRefStreamingLODBias", "NoRef Streaming LOD Bias")) ] .ValueContent() .MinDesiredWidth(float(SkelMesh->GetNoRefStreamingLODBias().PerQuality.Num() + 1) * 125.f) .MaxDesiredWidth(float((int32)EPerQualityLevels::Num + 1) * 125.f) [ SNew(SPerQualityLevelPropertiesWidget) .OnGenerateWidget(this, &FPersonaMeshDetails::GetNoRefStreamingLODBiasWidget) .OnAddEntry(this, &FPersonaMeshDetails::AddNoRefStreamingLODBiasOverride) .OnRemoveEntry(this, &FPersonaMeshDetails::RemoveNoRefStreamingLODBiasOverride) .EntryNames(this, &FPersonaMeshDetails::GetNoRefStreamingLODBiasOverrideNames) ]
3606 Объявляет — TAttribute<bool> IsQualityLevelLodEnabled = TAttribute<bool>::CreateLambda([this]() { return FPersonaMeshDetails::IsQualityLevelMinLodEnable(); });
3607 Объявляет — TAttribute<bool> IsPerPlatformMinLodEnabled = TAttribute<bool>::CreateLambda([this]() { return FPersonaMeshDetails::IsMinLodEnable(); });
3609 Объявляет — TSharedPtr<IPropertyHandle> MinLODPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetMinLodMemberName(), USkeletalMesh::StaticClass());
3610 Объявляет — IDetailPropertyRow& MinLODRow = LODSettingsCategory.AddProperty(MinLODPropertyHandle);
3611 Вызывает MinLODRow.EditCondition(IsPerPlatformMinLodEnabled, nullptr)
3612 Вызывает DetailLayout.HideProperty(MinLODPropertyHandle)
3614 Объявляет — TSharedRef<IPropertyHandle> LODInfoProperty = DetailLayout.GetProperty(FName("SourceModels"), USkeletalMesh::StaticClass());
3615 Вызывает DetailLayout.HideProperty(LODInfoProperty)
3617 Объявляет — TSharedPtr<IPropertyHandle> QualityLevelMinLODPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetQualityLevelMinLodMemberName(), USkeletalMesh::StaticClass());
3618 Вызывает DetailLayout.HideProperty(QualityLevelMinLODPropertyHandle)
3620 Операция — LODSettingsCategory.AddCustomRow(LOCTEXT("QualityLevelMinLOD", "Quality Level Min LOD")) .RowTag("QualityLevelMinLOD") .IsEnabled(IsQualityLevelLodEnabled) .EditCondition(IsQualityLevelLodEnabled, nullptr) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 4.0f) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("QualityLevelMinLOD", "Quality Level Min LOD")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(50.0f, 0.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FPersonaMeshDetails::ResetToDefault) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("QualityLevelMinLodToolTip", "Clear MinLOD conversion data")) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(TAttribute<bool>::CreateLambda([this]() { return GetMinLod().PerPlatform.Num() != 0 || GetMinLod().Default != 0; })) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ] .ValueContent() .MinDesiredWidth((float)(SkelMesh->GetQualityLevelMinLod().PerQuality.Num() + 1) * 125.0f) .MaxDesiredWidth((float)((int32)EPerQualityLevels::Num + 1) * 125.0f) [ SNew(SPerQualityLevelPropertiesWidget) .OnGenerateWidget(this, &FPersonaMeshDetails::GetMinQualityLevelLodWidget) .OnAddEntry(this, &FPersonaMeshDetails::AddMinLodQualityLevelOverride) .OnRemoveEntry(this, &FPersonaMeshDetails::RemoveMinLodQualityLevelOverride) .EntryNames(this, &FPersonaMeshDetails::GetMinQualityLevelLodOverrideNames) ]
3669 Объявляет — TSharedPtr<IPropertyHandle> DisableBelowMinLodStrippingPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetDisableBelowMinLodStrippingMemberName(), USkeletalMesh::StaticClass());
3670 Объявляет — IDetailPropertyRow& DisableBelowMinLodStrippingRow = LODSettingsCategory.AddProperty(DisableBelowMinLodStrippingPropertyHandle);
3671 Вызывает DisableBelowMinLodStrippingRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled, -1)))
3672 Вызывает DetailLayout.HideProperty(DisableBelowMinLodStrippingPropertyHandle)
3674 Объявляет — TSharedPtr<IPropertyHandle> bOverrideLODStreamingSettingsHandle = DetailLayout.GetProperty(USkeletalMesh::GetOverrideLODStreamingSettingsMemberName(), USkeletalMesh::StaticClass());
3675 Объявляет — IDetailPropertyRow& bOverrideLODStreamingSettingsRow = LODSettingsCategory.AddProperty(bOverrideLODStreamingSettingsHandle);
3676 Вызывает bOverrideLODStreamingSettingsRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled, -1)))
3677 Вызывает DetailLayout.HideProperty(bOverrideLODStreamingSettingsHandle)
3679 Объявляет — TSharedPtr<IPropertyHandle> bSupportLODStreamingPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetSupportLODStreamingMemberName(), USkeletalMesh::StaticClass());
3680 Объявляет — IDetailPropertyRow& bSupportLODStreamingRow = LODSettingsCategory.AddProperty(bSupportLODStreamingPropertyHandle);
3681 Вызывает bSupportLODStreamingRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled, -1)))
3682 Вызывает DetailLayout.HideProperty(bSupportLODStreamingPropertyHandle)
3684 Объявляет — TSharedPtr<IPropertyHandle> MaxNumStreamedLODsPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetMaxNumStreamedLODsMemberName(), USkeletalMesh::StaticClass());
3685 Объявляет — IDetailPropertyRow& MaxNumStreamedLODsRow = LODSettingsCategory.AddProperty(MaxNumStreamedLODsPropertyHandle);
3686 Вызывает MaxNumStreamedLODsRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled, -1)))
3687 Вызывает DetailLayout.HideProperty(MaxNumStreamedLODsPropertyHandle)
3689 Объявляет — TSharedPtr<IPropertyHandle> MaxNumOptionalLODsPropertyHandle = DetailLayout.GetProperty(USkeletalMesh::GetMaxNumOptionalLODsMemberName(), USkeletalMesh::StaticClass());
3690 Объявляет — IDetailPropertyRow& MaxNumOptionalLODsRow = LODSettingsCategory.AddProperty(MaxNumOptionalLODsPropertyHandle);
3691 Вызывает MaxNumOptionalLODsRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FPersonaMeshDetails::IsLODInfoEditingEnabled, -1)))
3692 Вызывает DetailLayout.HideProperty(MaxNumOptionalLODsPropertyHandle)
```

<a id="sym-1069793"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682202

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3514 · function

```
EVisibility FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682202()
```

Лямбда AST · строки 3514–3514

```
3514 Захват лямбды — []
3514 Возвращает IsAutoMeshReductionAvailable()? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1069794"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682302

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3536 · function

```
EVisibility FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682302()
```

Лямбда AST · строки 3536–3536

```
3536 Захват лямбды — []
3536 Возвращает IsAutoMeshReductionAvailable() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1069795"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682402

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3588 · function

```
FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682402()
```

Лямбда AST · строки 3588–3588

```
3588 Захват лямбды — [this]
3588 Возвращает GetLODCount() > 1
```

<a id="sym-1069796"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682502

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3606 · function

```
FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682502()
```

Лямбда AST · строки 3606–3606

```
3606 Захват лямбды — [this]
3606 Возвращает FPersonaMeshDetails::IsQualityLevelMinLodEnable()
```

<a id="sym-1069797"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682602

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3607 · function

```
FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682602()
```

Лямбда AST · строки 3607–3607

```
3607 Захват лямбды — [this]
3607 Возвращает FPersonaMeshDetails::IsMinLodEnable()
```

<a id="sym-1069798"></a>

## FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682702

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3648 · function

```
FPersonaMeshDetails::CustomizeLODSettingsCategories::__anon0bb9ef682702()
```

Лямбда AST · строки 3648–3650

```
3647 Захват лямбды — [this]
3649 Возвращает GetMinLod().PerPlatform.Num() != 0 || GetMinLod().Default != 0
```

<a id="sym-1069799"></a>

## FPersonaMeshDetails::OnSaveLODSettings

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3696 · function

```
FReply FPersonaMeshDetails::OnSaveLODSettings()
```

AST · строки 3696–3746

```
3698 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3700 Если (SkelMesh)
3702   Объявляет — const FString DefaultPackageName = SkelMesh->GetPathName();
3703   Объявляет — const FString DefaultPath = FPackageName::GetLongPackagePath(DefaultPackageName);
3704   Объявляет — const FString DefaultName = SkelMesh->GetName() + TEXT("_LODSettings");
3707   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
3708   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("CreateLODSettings", "Create LOD Settings from existing settings")
3709   Записывает в SaveAssetDialogConfig.DefaultPath значение DefaultPath
3710   Записывает в SaveAssetDialogConfig.DefaultAssetName значение DefaultName
3711   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
3712   Вызывает SaveAssetDialogConfig.AssetClassNames.Add(USkeletalMeshLODSettings::StaticClass()->GetClassPathName())
3714   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
3715   Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
3716   Если (!SaveObjectPath.IsEmpty())
3718     Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
3719     Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
3720     Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
3723     Объявляет — UPackage* Package = CreatePackage( *SavePackageName);
3724     Объявляет — USkeletalMeshLODSettings* NewLODSettingAsset = NewObject<USkeletalMeshLODSettings>(Package, *SaveAssetName, RF_Public | RF_Standalone);
3725     Если (NewLODSettingAsset && SkelMesh->GetLODNum() > 0)
3728       Вызывает NewLODSettingAsset->SetLODSettingsFromMesh(SkelMesh)
3731       Объявляет — FString const PackageName = Package->GetName();
3732       Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
3734       Объявляет — FSavePackageArgs SaveArgs;
3735       Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
3736       Записывает в SaveArgs.SaveFlags значение SAVE_NoError
3737       Вызывает UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs)
3740       Вызывает SkelMesh->SetLODSettings(NewLODSettingAsset)
3745 Возвращает FReply::Handled()
```

<a id="sym-1069800"></a>

## FPersonaMeshDetails::OnLODSettingsSelected

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3748 · function

```
void FPersonaMeshDetails::OnLODSettingsSelected(const FAssetData & AssetData)
```

AST · строки 3748–3759

```
3750 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3751 Если (SkelMesh)
3753   Объявляет — USkeletalMeshLODSettings* SelectedSettingsAsset = Cast<USkeletalMeshLODSettings>(AssetData.GetAsset());
3754   Если (SelectedSettingsAsset)
3756     Вызывает SelectedSettingsAsset->SetLODSettingsToMesh(SkelMesh)
```

<a id="sym-1069801"></a>

## FPersonaMeshDetails::IsQualityLevelMinLodEnable

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3761 · function

```
bool FPersonaMeshDetails::IsQualityLevelMinLodEnable() const
```

AST · строки 3761–3764

```
3763 Возвращает GEngine->UseSkeletalMeshMinLODPerQualityLevels
```

<a id="sym-1069802"></a>

## FPersonaMeshDetails::IsMinLodEnable

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3766 · function

```
bool FPersonaMeshDetails::IsMinLodEnable() const
```

Возвращает результат применения оператора ! к GEngine->UseSkeletalMeshMinLODPerQualityLevels.

AST · строки 3766–3769

```
3768 Возвращает !GEngine->UseSkeletalMeshMinLODPerQualityLevels
```

<a id="sym-1069803"></a>

## FPersonaMeshDetails::IsLODInfoEditingEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3771 · function

```
bool FPersonaMeshDetails::IsLODInfoEditingEnabled(int32 LODIndex) const
```

AST · строки 3771–3792

```
3773 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3774 Если (SkelMesh && !SkelMesh->IsCompiling())
3776   Если (SkelMesh->GetLODSettings())
3779     Если (LODIndex == -1)
3781       Возвращает false
3784     Если (SkelMesh->GetLODSettings()->GetNumberOfSettings() > LODIndex)
3786       Возвращает false
3791 Возвращает true
```

<a id="sym-1069804"></a>

## FPersonaMeshDetails::ModifyMeshLODSettings

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3794 · function

```
void FPersonaMeshDetails::ModifyMeshLODSettings(int32 LODIndex)
```

AST · строки 3794–3801

```
3796 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3797 Если (SkelMesh)
3799   Вызывает SkelMesh->Modify()
```

<a id="sym-1069805"></a>

## FPersonaMeshDetails::OnAssetPostLODImported

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3803 · function

```
void FPersonaMeshDetails::OnAssetPostLODImported(UObject * InObject,int32 InLODIndex)
```

AST · строки 3803–3809

```
3805 Если (InObject == GetPersonaToolkit()->GetMesh())
3807   Вызывает ForceLayoutRebuild()
```

<a id="sym-1069806"></a>

## FPersonaMeshDetails::OnAssetReimport

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3811 · function

```
void FPersonaMeshDetails::OnAssetReimport(UObject * InObject)
```

AST · строки 3811–3817

```
3813 Если (InObject == GetPersonaToolkit()->GetMesh())
3815   Вызывает ForceLayoutRebuild()
```

<a id="sym-1069807"></a>

## FPersonaMeshDetails::OnImportLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3819 · function

```
void FPersonaMeshDetails::OnImportLOD(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 3819–3829

```
3821 Объявляет — int32 LODIndex = 0;
3822 Если (LODNames.Find(NewValue, LODIndex) && LODIndex > 0)
3824   Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3825   Вызывает check(SkelMesh)
3827   Вызывает FbxMeshUtils::ImportMeshLODDialog(SkelMesh, LODIndex)
```

<a id="sym-1069808"></a>

## FPersonaMeshDetails::GetLODCount

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3831 · function

```
int32 FPersonaMeshDetails::GetLODCount() const
```

AST · строки 3831–3834

```
3833 Возвращает LODCount
```

<a id="sym-1069809"></a>

## FPersonaMeshDetails::OnLODCountChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3836 · function

```
void FPersonaMeshDetails::OnLODCountChanged(int32 NewValue)
```

AST · строки 3836–3841

```
3838 Записывает в LODCount значение FMath::Max<int32>(NewValue, 1)
3840 Вызывает UpdateLODNames()
```

<a id="sym-1069810"></a>

## FPersonaMeshDetails::OnLODCountCommitted

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3843 · function

```
void FPersonaMeshDetails::OnLODCountCommitted(int32 InValue,ETextCommit::Type CommitInfo)
```

Передаёт управление OnLODCountChanged с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 3843–3846

```
3845 Вызывает OnLODCountChanged(InValue)
```

<a id="sym-1069811"></a>

## FPersonaMeshDetails::ForceLayoutRebuild

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3848 · function

```
void FPersonaMeshDetails::ForceLayoutRebuild()
```

AST · строки 3848–3865

```
3853 Перебор — for (TPair<int32, TSharedPtr<FSkeletalMeshBuildSettingsLayout>>& BuildSettingWidgetPair : BuildSettingsWidgetsPerLOD)
3855   Объявляет — TSharedPtr<FSkeletalMeshBuildSettingsLayout>& LodBuildSettings = BuildSettingWidgetPair.Value;
3856   Вызывает LodBuildSettings->UnbindBuildSettings()
3858 Перебор — for (TPair<int32, TSharedPtr<FSkeletalMeshReductionSettingsLayout>>& ReductionSettingWidgetPair : ReductionSettingsWidgetsPerLOD)
3860   Объявляет — TSharedPtr<FSkeletalMeshReductionSettingsLayout>& LodReductionSettings = ReductionSettingWidgetPair.Value;
3861   Вызывает LodReductionSettings->UnbindReductionSettings()
3864 Вызывает MeshDetailLayout->ForceRefreshDetails()
```

<a id="sym-1069812"></a>

## FPersonaMeshDetails::RequestLayoutUpdate

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3867 · function

```
void FPersonaMeshDetails::RequestLayoutUpdate()
```

AST · строки 3867–3872

```
3871 Вызывает MeshDetailLayout->GetPropertyUtilities()->RequestRefresh()
```

<a id="sym-1069813"></a>

## FPersonaMeshDetails::OnNoRefStreamingLODBiasChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3874 · function

```
void FPersonaMeshDetails::OnNoRefStreamingLODBiasChanged(int32 NewValue,FName QualityLevel)
```

AST · строки 3874–3900

```
3876 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3877 Вызывает check(SkelMesh)
3880 Объявляет — FSkinnedMeshComponentRecreateRenderStateContext ReregisterContext(SkelMesh);
3881 Записывает в NewValue значение FMath::Clamp<int32>(NewValue, -1, SkelMesh->GetLODNum() - 1)
3882 Объявляет — FPerQualityLevelInt NoRefStreamingLODBias = SkelMesh->GetNoRefStreamingLODBias();
3883 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
3884 Если (QualityLevel == NAME_None || QLKey == INDEX_NONE)
3886   Записывает в NoRefStreamingLODBias.Default значение NewValue
3888 Иначе
3890   Объявляет — int32* ValuePtr = NoRefStreamingLODBias.PerQuality.Find(QLKey);
3891   Если (ValuePtr != nullptr)
3893     Записывает в *ValuePtr значение NewValue
3896 Вызывает SkelMesh->SetNoRefStreamingLODBias(MoveTemp(NoRefStreamingLODBias))
3897 Вызывает SkelMesh->Modify()
3899 Вызывает RequestLayoutUpdate()
```

<a id="sym-1069814"></a>

## FPersonaMeshDetails::OnNoRefStreamingLODBiasCommitted

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3902 · function

```
void FPersonaMeshDetails::OnNoRefStreamingLODBiasCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName QualityLevel)
```

Передаёт управление OnNoRefStreamingLODBiasChanged с аргументами InValue, QualityLevel. Сам вызов записан как отдельная инструкция.

AST · строки 3902–3905

```
3904 Вызывает OnNoRefStreamingLODBiasChanged(InValue, QualityLevel)
```

<a id="sym-1069815"></a>

## FPersonaMeshDetails::GetNoRefStreamingLODBias

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3907 · function

```
int32 FPersonaMeshDetails::GetNoRefStreamingLODBias(FName QualityLevel) const
```

AST · строки 3907–3919

```
3909 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3910 Вызывает check(SkelMesh)
3911 Если (SkelMesh->IsCompiling())
3913   Возвращает 0
3916 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
3917 Объявляет — const int32* ValuePtr = (QualityLevel == NAME_None) ? nullptr : SkelMesh->GetNoRefStreamingLODBias().PerQuality.Find(QLKey);
3918 Возвращает (ValuePtr != nullptr) ? *ValuePtr : SkelMesh->GetNoRefStreamingLODBias().Default
```

<a id="sym-1069816"></a>

## FPersonaMeshDetails::GetNoRefStreamingLODBiasWidget

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3921 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::GetNoRefStreamingLODBiasWidget(FName QualityLevelName) const
```

AST · строки 3921–3932

```
3923 Возвращает SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FPersonaMeshDetails::GetNoRefStreamingLODBias, QualityLevelName) .OnValueChanged(const_cast<FPersonaMeshDetails*>(this), &FPersonaMeshDetails::OnNoRefStreamingLODBiasChanged, QualityLevelName) .OnValueCommitted(const_cast<FPersonaMeshDetails*>(this), &FPersonaMeshDetails::OnNoRefStreamingLODBiasCommitted, QualityLevelName) .MinValue(-1) .MaxValue(GetPersonaToolkit()->GetMesh()->GetLODNum() - 1) .ToolTipText(this, &FPersonaMeshDetails::GetNoRefStreamingLODBiasTooltip) .IsEnabled(FPersonaMeshDetails::GetLODCount() > 1)
```

<a id="sym-1069817"></a>

## FPersonaMeshDetails::AddNoRefStreamingLODBiasOverride

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3934 · function

```
bool FPersonaMeshDetails::AddNoRefStreamingLODBiasOverride(FName QualityLevelName)
```

AST · строки 3934–3951

```
3936 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNoRefStreamingLODBiasOverride", "Add NoRef Streaming LOD Bias Override"));
3937 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3938 Вызывает check(SkelMesh)
3939 Вызывает SkelMesh->Modify()
3940 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
3941 Если (SkelMesh->GetNoRefStreamingLODBias().PerQuality.Find(QLKey) == nullptr)
3943   Объявляет — FPerQualityLevelInt NoRefStreamingLODBias = SkelMesh->GetNoRefStreamingLODBias();
3944   Объявляет — int32 Value = NoRefStreamingLODBias.Default;
3945   Вызывает NoRefStreamingLODBias.PerQuality.Add(QLKey, Value)
3946   Вызывает SkelMesh->SetNoRefStreamingLODBias(MoveTemp(NoRefStreamingLODBias))
3947   Вызывает OnNoRefStreamingLODBiasChanged(Value, QualityLevelName)
3948   Возвращает true
3950 Возвращает false
```

<a id="sym-1069818"></a>

## FPersonaMeshDetails::RemoveNoRefStreamingLODBiasOverride

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3953 · function

```
bool FPersonaMeshDetails::RemoveNoRefStreamingLODBiasOverride(FName QualityLevelName)
```

AST · строки 3953–3970

```
3955 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveNoRefStreamingLODBiasOverride", "Remove NoRef Streaming LOD Bias Override"));
3956 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3957 Вызывает check(SkelMesh)
3958 Вызывает SkelMesh->Modify()
3960 Объявляет — FPerQualityLevelInt NoRefStreamingLODBias = SkelMesh->GetNoRefStreamingLODBias();
3961 Объявляет — int32 QL = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
3962 Если (QL != INDEX_NONE && NoRefStreamingLODBias.PerQuality.Remove(QL) != 0)
3964   Объявляет — int32 Value = NoRefStreamingLODBias.Default;
3965   Вызывает SkelMesh->SetNoRefStreamingLODBias(MoveTemp(NoRefStreamingLODBias))
3966   Вызывает OnNoRefStreamingLODBiasChanged(Value, QualityLevelName)
3967   Возвращает true
3969 Возвращает false
```

<a id="sym-1069819"></a>

## FPersonaMeshDetails::GetNoRefStreamingLODBiasOverrideNames

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3972 · function

```
TArray<FName> FPersonaMeshDetails::GetNoRefStreamingLODBiasOverrideNames() const
```

AST · строки 3972–3988

```
3974 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3975 Вызывает check(SkelMesh)
3976 Объявляет — TArray<FName> OverrideNames;
3977 Если (SkelMesh->IsCompiling())
3979   Возвращает OverrideNames
3982 Перебор — for (const TPair<int32, int32>& Pair : SkelMesh->GetNoRefStreamingLODBias().PerQuality)
3984   Вызывает OverrideNames.Add(QualityLevelProperty::QualityLevelToFName(Pair.Key))
3986 Вызывает OverrideNames.Sort(FNameLexicalLess())
3987 Возвращает OverrideNames
```

<a id="sym-1069820"></a>

## FPersonaMeshDetails::GetNoRefStreamingLODBiasTooltip

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3990 · function

```
FText FPersonaMeshDetails::GetNoRefStreamingLODBiasTooltip() const
```

Возвращает результат LOCTEXT с аргументами "NoRefStreamingLODBiasTooltip", "LOD bias for preloading no-ref mesh LODs. To use platform default, set to -1.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3990–3993

```
3992 Возвращает LOCTEXT("NoRefStreamingLODBiasTooltip", "LOD bias for preloading no-ref mesh LODs. To use platform default, set to -1.")
```

<a id="sym-1069821"></a>

## FPersonaMeshDetails::GetMinLod

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 3995 · function

```
FPerPlatformInt FPersonaMeshDetails::GetMinLod()
```

AST · строки 3995–4001

```
3997 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
3998 Вызывает check(SkelMesh)
4000 Возвращает SkelMesh->IsCompiling() ? 0 : SkelMesh->GetMinLod()
```

<a id="sym-1069822"></a>

## FPersonaMeshDetails::GetMinQualityLevelLod

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4003 · function

```
int32 FPersonaMeshDetails::GetMinQualityLevelLod(FName QualityLevel) const
```

AST · строки 4003–4016

```
4005 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4006 Вызывает check(SkelMesh)
4008 Если (SkelMesh->IsCompiling())
4010   Возвращает 0
4013 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
4014 Объявляет — const int32* ValuePtr = (QualityLevel == NAME_None) ? nullptr : SkelMesh->GetQualityLevelMinLod().PerQuality.Find(QLKey);
4015 Возвращает (ValuePtr != nullptr) ? *ValuePtr : SkelMesh->GetQualityLevelMinLod().Default
```

<a id="sym-1069823"></a>

## FPersonaMeshDetails::OnMinQualityLevelLodChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4018 · function

```
void FPersonaMeshDetails::OnMinQualityLevelLodChanged(int32 NewValue,FName QualityLevel)
```

AST · строки 4018–4044

```
4020 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4021 Вызывает check(SkelMesh)
4024 Объявляет — FSkinnedMeshComponentRecreateRenderStateContext ReregisterContext(SkelMesh);
4025 Записывает в NewValue значение FMath::Clamp<int32>(NewValue, 0, MAX_STATIC_MESH_LODS - 1)
4026 Объявляет — FPerQualityLevelInt MinLOD = SkelMesh->GetQualityLevelMinLod();
4027 Объявляет — int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
4028 Если (QualityLevel == NAME_None || QLKey == INDEX_NONE)
4030   Записывает в MinLOD.Default значение NewValue
4032 Иначе
4034   Объявляет — int32* ValuePtr = MinLOD.PerQuality.Find(QLKey);
4035   Если (ValuePtr != nullptr)
4037     Записывает в *ValuePtr значение NewValue
4040 Вызывает SkelMesh->SetQualityLevelMinLod(MoveTemp(MinLOD))
4041 Вызывает SkelMesh->Modify()
4043 Вызывает RequestLayoutUpdate()
```

<a id="sym-1069824"></a>

## FPersonaMeshDetails::OnMinQualityLevelLodCommitted

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4046 · function

```
void FPersonaMeshDetails::OnMinQualityLevelLodCommitted(int32 InValue,ETextCommit::Type CommitInfo,FName QualityLevel)
```

Передаёт управление OnMinQualityLevelLodChanged с аргументами InValue, QualityLevel. Сам вызов записан как отдельная инструкция.

AST · строки 4046–4049

```
4048 Вызывает OnMinQualityLevelLodChanged(InValue, QualityLevel)
```

<a id="sym-1069825"></a>

## FPersonaMeshDetails::GetMinQualityLevelLodWidget

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4051 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::GetMinQualityLevelLodWidget(FName QualityLevelName) const
```

AST · строки 4051–4062

```
4053 Возвращает SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FPersonaMeshDetails::GetMinQualityLevelLod, QualityLevelName) .OnValueChanged(const_cast<FPersonaMeshDetails*>(this), &FPersonaMeshDetails::OnMinQualityLevelLodChanged, QualityLevelName) .OnValueCommitted(const_cast<FPersonaMeshDetails*>(this), &FPersonaMeshDetails::OnMinQualityLevelLodCommitted, QualityLevelName) .MinValue(0) .MaxValue(MAX_STATIC_MESH_LODS) .ToolTipText(LOCTEXT("QualityLevelMinLodTooltip", "The minimum quality level LOD to use for rendering.  This can be overridden in components.")) .IsEnabled(FPersonaMeshDetails::GetLODCount() > 1)
```

<a id="sym-1069826"></a>

## FPersonaMeshDetails::AddMinLodQualityLevelOverride

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4064 · function

```
bool FPersonaMeshDetails::AddMinLodQualityLevelOverride(FName QualityLevelName)
```

AST · строки 4064–4082

```
4066 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMinLODQualityLevelOverride", "Add Min LOD Quality Level Override"));
4068 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4069 Вызывает check(SkelMesh)
4070 Вызывает SkelMesh->Modify()
4071 Объявляет — const int32 QLKey = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
4072 Если (SkelMesh->GetQualityLevelMinLod().PerQuality.Find(QLKey) == nullptr)
4074   Объявляет — FPerQualityLevelInt MinLOD = SkelMesh->GetQualityLevelMinLod();
4075   Объявляет — const int32 Value = MinLOD.Default;
4076   Вызывает MinLOD.PerQuality.Add(QLKey, Value)
4077   Вызывает SkelMesh->SetQualityLevelMinLod(MoveTemp(MinLOD))
4078   Вызывает OnMinQualityLevelLodChanged(Value, QualityLevelName)
4079   Возвращает true
4081 Возвращает false
```

<a id="sym-1069827"></a>

## FPersonaMeshDetails::RemoveMinLodQualityLevelOverride

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4084 · function

```
bool FPersonaMeshDetails::RemoveMinLodQualityLevelOverride(FName QualityLevelName)
```

AST · строки 4084–4102

```
4086 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveMinLODQualityLevelOverride", "Remove Min LOD Quality Level Override"));
4088 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4089 Вызывает check(SkelMesh)
4090 Вызывает SkelMesh->Modify()
4092 Объявляет — FPerQualityLevelInt MinLOD = SkelMesh->GetQualityLevelMinLod();
4093 Объявляет — const int32 QL = QualityLevelProperty::FNameToQualityLevel(QualityLevelName);
4094 Если (QL != INDEX_NONE && MinLOD.PerQuality.Remove(QL) != 0)
4096   Объявляет — const int32 Value = MinLOD.Default;
4097   Вызывает SkelMesh->SetQualityLevelMinLod(MoveTemp(MinLOD))
4098   Вызывает OnMinQualityLevelLodChanged(Value, QualityLevelName)
4099   Возвращает true
4101 Возвращает false
```

<a id="sym-1069828"></a>

## FPersonaMeshDetails::GetMinQualityLevelLodOverrideNames

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4104 · function

```
TArray<FName> FPersonaMeshDetails::GetMinQualityLevelLodOverrideNames() const
```

AST · строки 4104–4120

```
4106 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4107 Вызывает check(SkelMesh)
4108 Объявляет — TArray<FName> OverrideNames;
4109 Если (SkelMesh->IsCompiling())
4111   Возвращает OverrideNames
4114 Перебор — for (const TPair<int32, int32>& Pair : SkelMesh->GetQualityLevelMinLod().PerQuality)
4116   Вызывает OverrideNames.Add(QualityLevelProperty::QualityLevelToFName(Pair.Key))
4118 Вызывает OverrideNames.Sort(FNameLexicalLess())
4119 Возвращает OverrideNames
```

<a id="sym-1069829"></a>

## FPersonaMeshDetails::ResetToDefault

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4122 · function

```
FReply FPersonaMeshDetails::ResetToDefault()
```

AST · строки 4122–4136

```
4124 Если (FPersonaMeshDetails::IsQualityLevelMinLodEnable())
4126   Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4127   Вызывает check(SkelMesh)
4129   Объявляет — FPerPlatformInt PlatformMinLOD;
4130   Вызывает SkelMesh->SetMinLod(MoveTemp(PlatformMinLOD))
4131   Вызывает SkelMesh->Modify()
4133   Вызывает RequestLayoutUpdate()
4135 Возвращает FReply::Handled()
```

<a id="sym-1069830"></a>

## FPersonaMeshDetails::OnApplyChanges

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4138 · function

```
FReply FPersonaMeshDetails::OnApplyChanges()
```

AST · строки 4138–4142

```
4140 Вызывает ApplyChanges()
4141 Возвращает FReply::Handled()
```

<a id="sym-1069831"></a>

## FPersonaMeshDetails::RestoreNonReducedLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4144 · function

```
void FPersonaMeshDetails::RestoreNonReducedLOD(int32 LODIndex)
```

AST · строки 4144–4159

```
4146 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4147 Вызывает check(SkelMesh)
4149 Объявляет — FSkeletalMeshLODInfo* CurrentLODInfo = SkelMesh->GetLODInfo(LODIndex);
4150 Объявляет — const bool bIsReductionActive = SkelMesh->IsReductionActive(LODIndex);
4151 Объявляет — const bool bIsLODModelbuildDataAvailable = SkelMesh->HasMeshDescription(LODIndex);
4153 Если (CurrentLODInfo->bHasBeenSimplified && !bIsReductionActive && bIsLODModelbuildDataAvailable)
4157   Записывает в CurrentLODInfo->bHasBeenSimplified значение false
```

<a id="sym-1069832"></a>

## FPersonaMeshDetails::ApplyLODChanges

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4161 · function

```
FReply FPersonaMeshDetails::ApplyLODChanges(int32 LODIndex)
```

AST · строки 4161–4263

```
4163 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4164 Вызывает check(SkelMesh)
4166 Если (SkelMesh->GetLODInfo(LODIndex) == nullptr)
4168   Возвращает FReply::Handled()
4172 Объявляет — FText TransactionText = FText::Format(LOCTEXT("PersonaReductionApplyLODChanges", "LOD{0} generation"), LODIndex);
4173 Объявляет — FScopedTransaction Transaction(TransactionText);
4174 Вызывает SkelMesh->Modify()
4177 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4179 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4180 Вызывает check(SkelMesh)
4181 Объявляет — FSkeletalMeshLODInfo* LODInfo = SkelMesh->GetLODInfo(LODIndex);
4182 Вызывает check(LODInfo)
4183 Объявляет — int32 SourceLODIndex = LODIndex;
4184 Объявляет — bool bHasBeenSimplified = LODInfo ? LODInfo->bHasBeenSimplified : false;
4185 Если (bHasBeenSimplified)
4187   Записывает в SourceLODIndex значение LODInfo->ReductionSettings.BaseLOD
4189 Объявляет — bool bSrcBuildDataAvailable = SkelMesh->HasMeshDescription(SourceLODIndex);
4190 Если (!bSrcBuildDataAvailable)
4192   Вызывает SkelMesh->InvalidateDeriveDataCacheGUID()
4193   Вызывает RegenerateLOD(LODIndex)
4195 Иначе
4197   Если (LODIndex == 0)
4200     Объявляет — UFbxSkeletalMeshImportData* SKImportData = Cast<UFbxSkeletalMeshImportData>(SkelMesh->GetAssetImportData());
4201     Если (!SKImportData)
4203       Если (UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(SkelMesh->GetAssetImportData()))
4205         Если (UInterchangeManager::GetInterchangeManager().ConvertImportData(InterchangeAssetImportData, UFbxSkeletalMeshImportData::StaticClass(), reinterpret_cast<UObject**>(&SKImportData)))
4207           Записывает в SKImportData->SourceData значение InterchangeAssetImportData->SourceData
4212     Если (SKImportData)
4214       Вызывает check(bSrcBuildDataAvailable)
4216       Если (!LODInfo->BuildSettings.bRecomputeNormals && !LODInfo->BuildSettings.bRecomputeTangents)
4218         Записывает в SKImportData->NormalImportMethod значение EFBXNormalImportMethod::FBXNIM_ImportNormalsAndTangents
4220       Иначе
4222         Записывает в SKImportData->NormalImportMethod значение LODInfo->BuildSettings.bRecomputeNormals ? EFBXNormalImportMethod::FBXNIM_ComputeNormals : EFBXNormalImportMethod::FBXNIM_ImportNormals
4223         Записывает в SKImportData->NormalGenerationMethod значение LODInfo->BuildSettings.bUseMikkTSpace ? EFBXNormalGenerationMethod::MikkTSpace : EFBXNormalGenerationMethod::BuiltIn
4225       Записывает в SKImportData->bComputeWeightedNormals значение LODInfo->BuildSettings.bComputeWeightedNormals
4226       Записывает в SKImportData->ThresholdPosition значение LODInfo->BuildSettings.ThresholdPosition
4227       Записывает в SKImportData->ThresholdTangentNormal значение LODInfo->BuildSettings.ThresholdTangentNormal
4228       Записывает в SKImportData->ThresholdUV значение LODInfo->BuildSettings.ThresholdUV
4229       Записывает в SKImportData->MorphThresholdPosition значение LODInfo->BuildSettings.MorphThresholdPosition
4233     Объявляет — UInterchangeAssetImportData* NewInterchangeAssetImportData = nullptr;
4234     Вызывает UInterchangeManager::GetInterchangeManager().ConvertImportData(SKImportData, UInterchangeAssetImportData::StaticClass(), reinterpret_cast<UObject**>(&NewInterchangeAssetImportData))
4235     Если (IsValid(NewInterchangeAssetImportData))
4237       Если (SKImportData)
4239         Записывает в NewInterchangeAssetImportData->SourceData значение SKImportData->SourceData
4241       Вызывает SkelMesh->SetAssetImportData(NewInterchangeAssetImportData)
4245   Вызывает RestoreNonReducedLOD(LODIndex)
4247 Операция — (void)SkelMesh->MarkPackageDirty()
4250 Вызывает RequestLayoutUpdate()
4252 Если (SkelMesh->GetMorphTargets().Num() > 0)
4254   Вызывает GetPersonaToolkit()->GetPreviewScene()->BroadcastOnMorphTargetsChanged()
4258 Вызывает GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent()->RecalcRequiredBones(LODIndex)
4260 Вызывает GetPersonaToolkit()->GetPreviewScene()->BroadcastOnLODChanged()
4262 Возвращает FReply::Handled()
```

<a id="sym-1069833"></a>

## FPersonaMeshDetails::RegenerateOneLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4265 · function

```
void FPersonaMeshDetails::RegenerateOneLOD(int32 LODIndex)
```

AST · строки 4265–4301

```
4267 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4268 Вызывает check(SkelMesh)
4269 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4271 Если (SkelMesh->IsValidLODIndex(LODIndex))
4273   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4274   Объявляет — FSkeletalMeshLODInfo& CurrentLODInfo = *(SkelMesh->GetLODInfo(LODIndex));
4276   Объявляет — bool bIsLODModelbuildDataAvailable = SkelMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex) && SkelMesh->HasMeshDescription(LODIndex);
4277   Если (LODIndex == CurrentLODInfo.ReductionSettings.BaseLOD && CurrentLODInfo.bHasBeenSimplified && !SkelMesh->IsReductionActive(LODIndex) && (bIsLODModelbuildDataAvailable))
4283     Записывает в CurrentLODInfo.bHasBeenSimplified значение false
4284     Завершает вызов без значения
4286   Иначе
4286     Если (!CurrentLODInfo.bHasBeenSimplified && !SkelMesh->IsReductionActive(LODIndex))
4290       Завершает вызов без значения
4293   Объявляет — FSkeletalMeshUpdateContext UpdateContext;
4294   Записывает в UpdateContext.SkeletalMesh значение SkelMesh
4295   Вызывает UpdateContext.AssociatedComponents.Push(GetPersonaToolkit()->GetPreviewMeshComponent())
4297   Вызывает FLODUtilities::SimplifySkeletalMeshLOD(UpdateContext, LODIndex, GetTargetPlatformManagerRef().GetRunningTargetPlatform())
4300 Завершает вызов без значения
```

<a id="sym-1069834"></a>

## FPersonaMeshDetails::RegenerateDependentLODs

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4305 · function

```
void FPersonaMeshDetails::RegenerateDependentLODs(int32 LODIndex)
```

AST · строки 4305–4331

```
4307 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4308 Вызывает check(SkelMesh)
4310 Объявляет — IMeshReductionModule& ReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionModule>("MeshReductionInterface");
4311 Объявляет — IMeshReduction* MeshReduction = ReductionModule.GetSkeletalMeshReductionInterface();
4312 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4313 Если (MeshReduction && MeshReduction->IsSupported())
4315   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4316   Объявляет — TArray<bool> DependentLODs;
4317   Вызывает DependentLODs.AddZeroed(SkelMesh->GetLODNum())
4318   Записывает в DependentLODs[LODIndex] значение true
4319   Цикл — for (int32 CurrentLODIndex = LODIndex + 1; CurrentLODIndex < DependentLODs.Num(); ++CurrentLODIndex)
4321     Объявляет — FSkeletalMeshLODInfo& CurrentLODInfo = *(SkelMesh->GetLODInfo(CurrentLODIndex));
4322     Объявляет — FSkeletalMeshOptimizationSettings& Settings = CurrentLODInfo.ReductionSettings;
4323     Если (CurrentLODInfo.bHasBeenSimplified && DependentLODs[Settings.BaseLOD])
4325       Записывает в DependentLODs[CurrentLODIndex] значение true
4327       Вызывает RegenerateOneLOD(CurrentLODIndex)
```

<a id="sym-1069835"></a>

## FPersonaMeshDetails::RegenerateLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4333 · function

```
FReply FPersonaMeshDetails::RegenerateLOD(int32 LODIndex)
```

AST · строки 4333–4391

```
4335 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4336 Вызывает check(SkelMesh)
4338 Если (SkelMesh->IsValidLODIndex(LODIndex))
4340   Объявляет — const FSkeletalMeshLODInfo& CurrentLODInfo = *(SkelMesh->GetLODInfo(LODIndex));
4341   Объявляет — const bool bIsReductionActive = SkelMesh->IsReductionActive(LODIndex);
4342   Если (CurrentLODInfo.bHasBeenSimplified == false && (LODIndex > 0 || bIsReductionActive))
4344     Если (LODIndex > 0)
4346       Объявляет — const FText Text = FText::Format(LOCTEXT("Warning_SimplygonApplyingToImportedMesh", "LOD {0} has been imported. Are you sure you'd like to apply mesh reduction?"), FText::AsNumber(LODIndex));
4347       Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open(EAppMsgType::YesNo, Text);
4348       Если (Ret == EAppReturnType::No)
4350         Возвращает FReply::Handled()
4353     Иначе
4353       Если (bIsReductionActive)
4356         Объявляет — const FText Text(LOCTEXT("Warning_ReductionApplyingToImportedMesh_ReduceNonGenBaseLOD", "Are you sure you'd like to apply mesh reduction to the non-generated base LOD?"));
4357         Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open(EAppMsgType::YesNo, Text);
4358         Если (Ret == EAppReturnType::No)
4360           Возвращает FReply::Handled()
4365   Если (bIsReductionActive && !SkelMesh->HasMeshDescription(LODIndex))
4367     Если (const FSkeletalMeshLODInfo* LodInfoPtr = SkelMesh->GetLODInfo(LODIndex))
4369       Если (LodInfoPtr->ReductionSettings.BaseLOD == LODIndex)
4371         Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
4373         Вызывает MeshUtilities.CreateImportDataFromLODModel(SkelMesh)
4379 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4382 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4383 Вызывает SkelMesh->PreEditChange(nullptr)
4384 Вызывает SkelMesh->Modify()
4386 Вызывает RegenerateOneLOD(LODIndex)
4387 Вызывает RegenerateDependentLODs(LODIndex)
4390 Возвращает FReply::Handled()
```

<a id="sym-1069836"></a>

## FPersonaMeshDetails::RemoveOneLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4393 · function

```
FReply FPersonaMeshDetails::RemoveOneLOD(int32 LODIndex)
```

AST · строки 4393–4450

```
4395 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4396 Вызывает check(SkelMesh)
4397 Вызывает check(SkelMesh->IsValidLODIndex(LODIndex))
4399 Если (LODIndex > 0)
4401   Объявляет — FText ConfirmRemoveLODText = FText::Format( LOCTEXT("PersonaRemoveLOD_Confirmation", "Are you sure you want to remove LOD {0} from {1}?"), LODIndex, FText::FromString(SkelMesh->GetName()) );
4404   Если (SkelMesh->GetLODSettings() != nullptr)
4409     Если (SkelMesh->IsValidLODIndex(LODIndex + 1) && SkelMesh->GetLODSettings()->GetNumberOfSettings() > LODIndex)
4412       Записывает в ConfirmRemoveLODText значение FText::Format(LOCTEXT("PersonaRemoveLODOverriding_Confirmation", "You're currently using LOD Setting Asset \'{2}\' that will override the next LODs with current setting. This will require to regenerate the next LODs after removing this LOD. If you do not want this, clear the LOD Setting Asset before removing LODs. \n\n Are you sure you want to remove LOD {0} from {1}?"), LODIndex, FText::FromString(SkelMesh->GetName()), FText::FromString(SkelMesh->GetLODSettings()->GetName()))
4416   Если ( FMessageDialog::Open(EAppMsgType::YesNo, ConfirmRemoveLODText) == EAppReturnType::Yes )
4418     Объявляет — FText RemoveLODText = FText::Format(LOCTEXT("OnPersonaRemoveLOD", "Persona editor: Remove LOD {0}"), LODIndex);
4419     Объявляет — FScopedTransaction Transaction(TEXT(""), RemoveLODText, SkelMesh);
4420     Вызывает SkelMesh->Modify()
4422     Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4425     Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4427     Объявляет — FSkeletalMeshUpdateContext UpdateContext;
4428     Записывает в UpdateContext.SkeletalMesh значение SkelMesh
4429     Вызывает UpdateContext.AssociatedComponents.Push(GetPersonaToolkit()->GetPreviewMeshComponent())
4431     Вызывает FLODUtilities::RemoveLOD(UpdateContext, LODIndex)
4433     Если (SkelMesh->GetLODSettings())
4435       Вызывает SkelMesh->GetLODSettings()->SetLODSettingsToMesh(SkelMesh)
4439     Объявляет — int32 CurrentDisplayLOD = GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD();
4440     Если (CurrentDisplayLOD == LODIndex)
4442       Вызывает SetCurrentLOD(FMath::Min(CurrentDisplayLOD, SkelMesh->GetLODNum() - 1))
4446     Вызывает ForceLayoutRebuild()
4449 Возвращает FReply::Handled()
```

<a id="sym-1069837"></a>

## FPersonaMeshDetails::RemoveGeometryFromLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4453 · function

```
FReply FPersonaMeshDetails::RemoveGeometryFromLOD(int32 LODIndex)
```

AST · строки 4453–4501

```
4455 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4456 Вызывает check(SkelMesh)
4457 Вызывает check(SkelMesh->IsValidLODIndex(LODIndex))
4459 Если (LODIndex <= 0)
4461   Возвращает FReply::Handled()
4464 Объявляет — FText ConfirmRemoveLODText = FText::Format( LOCTEXT("PersonaRemoveGeometry_Confirmation", "Are you sure you want to remove all geometry from LOD {0} on {1}?"), LODIndex, FText::FromString(SkelMesh->GetName()) );
4466 Если ( FMessageDialog::Open(EAppMsgType::YesNo, ConfirmRemoveLODText) != EAppReturnType::Yes )
4468   Возвращает FReply::Handled()
4471 Объявляет — FText RemoveLODText = FText::Format(LOCTEXT("OnPersonaRemoveGeometry", "Remove geometry from LOD {0}"), LODIndex);
4472 Объявляет — FScopedTransaction Transaction(TEXT(""), RemoveLODText, SkelMesh);
4474 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4477 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4478 Вызывает SkelMesh->PreEditChange(nullptr)
4479 Вызывает SkelMesh->Modify()
4481 Вызывает SkelMesh->ModifyMeshDescription(LODIndex)
4482 Вызывает SkelMesh->ClearMeshDescriptionAndBulkData(LODIndex)
4484 Объявляет — FSkeletalMeshLODInfo* LODInfo = SkelMesh->GetLODInfo(LODIndex);
4485 Если (LODInfo->ReductionSettings.BaseLOD == LODIndex)
4487   Операция — LODInfo->ReductionSettings.BaseLOD--
4491 Если (SkelMesh->GetLODSettings())
4493   Вызывает SkelMesh->GetLODSettings()->SetLODSettingsToMesh(SkelMesh)
4496 Вызывает RegenerateOneLOD(LODIndex)
4497 Вызывает RegenerateDependentLODs(LODIndex)
4500 Возвращает FReply::Handled()
```

<a id="sym-1069838"></a>

## FPersonaMeshDetails::GetApplyButtonText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4504 · function

```
FText FPersonaMeshDetails::GetApplyButtonText() const
```

AST · строки 4504–4514

```
4506 Если (IsApplyNeeded() || !IsGenerateAvailable())
4508   Возвращает LOCTEXT("ApplyChanges", "Apply Changes")
4510 Иначе
4512   Возвращает LOCTEXT("Regenerate", "Regenerate")
```

<a id="sym-1069839"></a>

## FPersonaMeshDetails::ApplyChanges

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4516 · function

```
void FPersonaMeshDetails::ApplyChanges()
```

AST · строки 4516–4594

```
4518 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4519 Вызывает check(SkelMesh)
4521 Объявляет — const int32 CurrentDisplayLOD = GetCurrentDisplayLODIndex(GetPersonaToolkit()->GetPreviewMeshComponent());
4523 Объявляет — const bool bRequiresLODChangeUpdate = SSkeletalLODActions::LODSettingsChanged(SkelMesh, CurrentDisplayLOD);
4525 Если (NaniteSettings.IsValid())
4527   Вызывает NaniteSettings->ApplyChanges()
4530 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkelMesh);
4533 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkelMesh);
4535 Объявляет — bool bRegenerateEvenIfImported = false;
4536 Объявляет — bool bGenerateBaseLOD = false;
4537 Объявляет — int32 CurrentNumLODs = SkelMesh->GetLODNum();
4538 Если (CurrentNumLODs == LODCount)
4540   Объявляет — bool bImportedLODs = false;
4542   Цикл — for (int32 LODIdx = 0; LODIdx < LODCount; LODIdx++)
4544     Объявляет — FSkeletalMeshLODInfo& CurrentLODInfo = *(SkelMesh->GetLODInfo(LODIdx));
4545     Объявляет — bool bIsReductionActive = SkelMesh->IsReductionActive(LODIdx);
4547     Если (CurrentLODInfo.bHasBeenSimplified == false && bIsReductionActive)
4549       Если (LODIdx > 0)
4551         Записывает в bImportedLODs значение true
4553       Иначе
4555         Записывает в bGenerateBaseLOD значение true
4558     Иначе
4560       Вызывает RestoreNonReducedLOD(LODIdx)
4564     Вызывает GetPersonaToolkit()->GetEditableSkeleton()->RefreshBoneTree()
4568   Если (bImportedLODs)
4570     Записывает в bRegenerateEvenIfImported значение true
4574 Вызывает FLODUtilities::RegenerateLOD(SkelMesh, GetTargetPlatformManagerRef().GetRunningTargetPlatform(), LODCount, bRegenerateEvenIfImported, bGenerateBaseLOD)
4579 Если (SkelMesh->GetMorphTargets().Num() > 0)
4581   Вызывает GetPersonaToolkit()->GetPreviewScene()->BroadcastOnMorphTargetsChanged()
4585 Если (bRequiresLODChangeUpdate)
4587   Вызывает GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent()->RecalcRequiredBones(CurrentDisplayLOD)
4589   Вызывает GetPersonaToolkit()->GetPreviewScene()->BroadcastOnLODChanged()
4593 Вызывает ForceLayoutRebuild()
```

<a id="sym-1069840"></a>

## FPersonaMeshDetails::UpdateLODNames

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4596 · function

```
void FPersonaMeshDetails::UpdateLODNames()
```

AST · строки 4596–4605

```
4598 Вызывает LODNames.Empty()
4599 Вызывает LODNames.Add(MakeShareable(new FString(LOCTEXT("BaseLOD", "Base LOD").ToString())))
4600 Цикл — for (int32 LODLevelID = 1; LODLevelID < LODCount; ++LODLevelID)
4602   Вызывает LODNames.Add(MakeShareable(new FString(FText::Format(NSLOCTEXT("LODSettingsLayout", "LODLevel_Reimport", "Reimport LOD Level {0}"), FText::AsNumber(LODLevelID)).ToString())))
4604 Вызывает LODNames.Add(MakeShareable(new FString(FText::Format(NSLOCTEXT("LODSettingsLayout", "LODLevel_Import", "Import LOD Level {0}"), FText::AsNumber(LODCount)).ToString())))
```

<a id="sym-1069841"></a>

## FPersonaMeshDetails::IsGenerateAvailable

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4607 · function

```
bool FPersonaMeshDetails::IsGenerateAvailable() const
```

AST · строки 4607–4610

```
4609 Возвращает IsAutoMeshReductionAvailable() && (IsApplyNeeded() || (LODCount > 1))
```

<a id="sym-1069842"></a>

## FPersonaMeshDetails::IsApplyNeeded

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4612 · function

```
bool FPersonaMeshDetails::IsApplyNeeded() const
```

AST · строки 4612–4628

```
4614 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4615 Вызывает check(SkelMesh)
4617 Если (!SkelMesh->IsCompiling() && SkelMesh->GetLODNum() != LODCount)
4619   Возвращает true
4622 Если (NaniteSettings.IsValid() && NaniteSettings->IsApplyNeeded())
4624   Возвращает true
4627 Возвращает false
```

<a id="sym-1069843"></a>

## FPersonaMeshDetails::GetLODCountTooltip

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4630 · function

```
FText FPersonaMeshDetails::GetLODCountTooltip() const
```

AST · строки 4630–4638

```
4632 Если (IsAutoMeshReductionAvailable())
4634   Возвращает LOCTEXT("LODCountTooltip", "The number of LODs for this skeletal mesh. If auto mesh reduction is available, setting this number will determine the number of LOD levels to auto generate.")
4637 Возвращает LOCTEXT("LODCountTooltip_Disabled", "Auto mesh reduction is unavailable! Please provide a mesh reduction interface such as Simplygon to use this feature or manually import LOD levels.")
```

<a id="sym-1069844"></a>

## FPersonaMeshDetails::GetLODImportedText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4640 · function

```
FText FPersonaMeshDetails::GetLODImportedText(int32 LODIndex) const
```

AST · строки 4640–4659

```
4642 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
4643 Если (Mesh && !Mesh->IsCompiling() && Mesh->IsValidLODIndex(LODIndex))
4645   Если (Mesh->GetLODInfo(LODIndex)->bHasBeenSimplified)
4647     Если (Mesh->HasMeshDescription(LODIndex))
4649       Возвращает LOCTEXT("LODMeshReductionText_Label_Inline", "[inline reduced]")
4651     Иначе
4653       Возвращает LOCTEXT("LODMeshReductionText_Label_Reduced", "[generated]")
4658 Возвращает FText()
```

<a id="sym-1069845"></a>

## FPersonaMeshDetails::GetMaterialSlotNameText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4661 · function

```
FText FPersonaMeshDetails::GetMaterialSlotNameText(int32 MaterialIndex) const
```

AST · строки 4661–4670

```
4663 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
4664 Если (Mesh && !Mesh->IsCompiling() && Mesh->GetMaterials().IsValidIndex(MaterialIndex))
4666   Возвращает FText::FromName(Mesh->GetMaterials()[MaterialIndex].MaterialSlotName)
4669 Возвращает LOCTEXT("SkeletalMeshMaterial_InvalidIndex", "Invalid Material Index")
```

<a id="sym-1069846"></a>

## FPersonaMeshDetails::CustomizeDetails

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4672 · function

```
void FPersonaMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 4672–4838

```
4674 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailLayout.GetSelectedObjects();
4675 Вызывает check(SelectedObjects.Num()<=1)
4677 Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = GetPersonaToolkit()->GetPreviewScene();
4680 Вызывает PreviewScene->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &FPersonaMeshDetails::OnPreviewMeshChanged))
4682 Записывает в SkeletalMeshPtr значение SelectedObjects.Num() > 0 ? Cast<USkeletalMesh>(SelectedObjects[0].Get()) : nullptr
4685 Записывает в MeshDetailLayout значение &DetailLayout
4687 Вызывает AddLODLevelCategories(DetailLayout)
4689 Вызывает CustomizeLODSettingsCategories(DetailLayout)
4691 Объявляет — IDetailCategoryBuilder& ClothingCategory = DetailLayout.EditCategory("Clothing", FText::GetEmpty(), ECategoryPriority::TypeSpecific);
4692 Вызывает CustomizeClothingProperties(DetailLayout,ClothingCategory)
4695 Если (SkeletalMeshPtr.Get())
4697   Вызывает SkeletalMeshPtr.Get()->OnPostMeshCached().AddSP(this, &FPersonaMeshDetails::OnMeshRebuildCompleted)
4701 Объявляет — IDetailCategoryBuilder& SkelMeshCategory = DetailLayout.EditCategory("SkeletalMesh");
4702 Объявляет — TSharedRef<IPropertyHandle> PostProcessHandle = DetailLayout.GetProperty(USkeletalMesh::GetPostProcessAnimBlueprintMemberName(), USkeletalMesh::StaticClass());
4703 Вызывает PostProcessHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FPersonaMeshDetails::OnPostProcessBlueprintChanged, &DetailLayout))
4704 Вызывает PostProcessHandle->MarkHiddenByCustomization()
4707 Вызывает DetailLayout.EditCategory("Mesh")
4708 Объявляет — TSharedRef<IPropertyHandle> NaniteSettingsProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USkeletalMesh, NaniteSettings), USkeletalMesh::StaticClass());
4709 Вызывает NaniteSettingsProperty->MarkHiddenByCustomization()
4711 Записывает в NaniteSettings значение MakeShareable(new FNaniteSkeletalMeshLayout(*this, GetPersonaToolkit()))
4712 Вызывает NaniteSettings->AddToDetailsPanel(DetailLayout)
4714 Объявляет — IDetailCategoryBuilder& AnimationCategory = DetailLayout.EditCategory("Animation");
4716 Объявляет — FDetailWidgetRow& PostProcessRow = AnimationCategory.AddCustomRow(LOCTEXT("PostProcessFilterString", "Post Process Blueprint"));
4717 Вызывает PostProcessRow.RowTag(TEXT("PostProcessAnimBlueprint"))
4718 Операция — PostProcessRow.NameContent() [ PostProcessHandle->CreatePropertyNameWidget() ]
4723 Операция — PostProcessRow.ValueContent() [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &FPersonaMeshDetails::GetCurrentPostProcessBlueprintPath) .AllowedClass(UAnimBlueprint::StaticClass()) .NewAssetFactories(TArray<UFactory*>()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(this, &FPersonaMeshDetails::OnShouldFilterPostProcessBlueprint)) .OnObjectChanged(FOnSetObject::CreateSP(this, &FPersonaMeshDetails::OnSetPostProcessBlueprint, PostProcessHandle)) ]
4734 Объявляет — FDetailWidgetRow& PostProcessWarningRow = SkelMeshCategory.AddCustomRow(LOCTEXT("PostProcessWarningFilterString", "Post Process Blueprint Warning"));
4735 Вызывает PostProcessWarningRow.RowTag(TEXT("PostProcessAnimBlueprint"))
4737 Операция — PostProcessWarningRow .Visibility(MakeAttributeLambda([this]() { if(SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling()) { TSubclassOf<UAnimInstance> PostProcessAnimBlueprintClass = SkeletalMeshPtr->GetPostProcessAnimBlueprint(); if(PostProcessAnimBlueprintClass.Get()) { if(UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(PostProcessAnimBlueprintClass->ClassGeneratedBy)) { return !SkeletalMeshPtr->GetSkeleton()->IsCompatibleForEditor(AnimBlueprint->TargetSkeleton) ? EVisibility::Visible : EVisibility::Collapsed; } } } return EVisibility::Collapsed; })) .WholeRowContent() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("IncompatibleSkeletonError", "Post Process Anim Blueprint for this mesh uses an incompatible skeleton")) ]
4760 Объявляет — IDetailCategoryBuilder& ImportSettingsCategory = DetailLayout.EditCategory("ImportSettings");
4761 Объявляет — TSharedRef<IPropertyHandle> AssetImportProperty = DetailLayout.GetProperty(USkeletalMesh::GetAssetImportDataMemberName(), USkeletalMesh::StaticClass());
4762 Если (!SkeletalMeshPtr.IsValid() || !IsValid(SkeletalMeshPtr->GetAssetImportData()) || !SkeletalMeshPtr->GetAssetImportData()->IsA<UFbxSkeletalMeshImportData>())
4765   Объявляет — IDetailPropertyRow& Row = ImportSettingsCategory.AddProperty(AssetImportProperty);
4766   Операция — Row.CustomWidget(true) .NameContent() [ AssetImportProperty->CreatePropertyNameWidget() ]
4772 Иначе
4777   Вызывает AssetImportProperty->MarkHiddenByCustomization()
4778   Записывает в VertexColorImportOptionHandle значение AssetImportProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, VertexColorImportOption))
4779   Записывает в VertexColorImportOverrideHandle значение AssetImportProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxSkeletalMeshImportData, VertexOverrideColor))
4780   Объявляет — TMap<FName, IDetailGroup*> ExistingGroup;
4781   Вызывает PropertyCustomizationHelpers::MakeInstancedPropertyCustomUI(ExistingGroup, ImportSettingsCategory, AssetImportProperty, FOnInstancedPropertyIteration::CreateSP(this, &FPersonaMeshDetails::OnInstancedFbxSkeletalMeshImportDataPropertyIteration))
4785 Вызывает CustomizeSkinWeightProfiles(DetailLayout)
4787 Вызывает HideUnnecessaryProperties(DetailLayout)
4790 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
4792 Объявляет — const TArray<FPersonaModule::FOnCustomizeMeshDetails>& CustomizeMeshDetailsDelegates = PersonaModule.GetCustomizeMeshDetailsDelegates();
4793 Перебор — for (const FPersonaModule::FOnCustomizeMeshDetails& Delegate : CustomizeMeshDetailsDelegates)
4795   Вызывает Delegate.ExecuteIfBound(DetailLayout, SkeletalMeshPtr)
4798 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4799 Объявляет — const int32 SkelMeshLODCount = SkelMesh ? SkelMesh->GetLODNum() : 0;
4801 Объявляет — auto CategorySorter = [SkelMeshLODCount](const TMap<FName, IDetailCategoryBuilder*>& Categories) { int32 Order = 0; auto SafeSetOrder = [&Categories, &Order](const FName& CategoryName) { if (IDetailCategoryBuilder* const* Builder = Categories.Find(CategoryName)) { (*Builder)->SetSortOrder(Order++); } }; SafeSetOrder(FName("Material Slots")); SafeSetOrder(FName("LODCustomMode")); for (int32 LODIndex = 0; LODIndex < SkelMeshLODCount; ++LODIndex) { FString LODCategoryName = FString(TEXT("LOD")); LODCategoryName.AppendInt(LODIndex); SafeSetOrder(*LODCategoryName); } SafeSetOrder(FName("LodSettings")); SafeSetOrder(FName("Clothing")); SafeSetOrder(FName("Animation")); SafeSetOrder(FName("SkeletalMesh")); SafeSetOrder(FName("Mirroring")); SafeSetOrder(FName("Mesh")); SafeSetOrder(FName("SkinWeights")); SafeSetOrder(FName("NaniteSettings")); SafeSetOrder(FName("ImportSettings")); };
4837 Вызывает DetailLayout.SortCategories(CategorySorter)
```

<a id="sym-1069847"></a>

## FPersonaMeshDetails::CustomizeDetails::__anon0bb9ef682802

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4739 · function

```
FPersonaMeshDetails::CustomizeDetails::__anon0bb9ef682802()
```

Лямбда AST · строки 4739–4752

```
4738 Захват лямбды — [this]
4740 Если (SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling())
4742   Объявляет — TSubclassOf<UAnimInstance> PostProcessAnimBlueprintClass = SkeletalMeshPtr->GetPostProcessAnimBlueprint();
4743   Если (PostProcessAnimBlueprintClass.Get())
4745     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(PostProcessAnimBlueprintClass->ClassGeneratedBy))
4747       Возвращает !SkeletalMeshPtr->GetSkeleton()->IsCompatibleForEditor(AnimBlueprint->TargetSkeleton) ? EVisibility::Visible : EVisibility::Collapsed
4751 Возвращает EVisibility::Collapsed
```

<a id="sym-1069848"></a>

## FPersonaMeshDetails::CustomizeDetails::__anon0bb9ef682902

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4802 · function

```
FPersonaMeshDetails::CustomizeDetails::__anon0bb9ef682902(const TMap<FName, IDetailCategoryBuilder*>& Categories)
```

Лямбда AST · строки 4802–4835

```
4801 Захват лямбды — [SkelMeshLODCount]
4803 Объявляет — int32 Order = 0;
4804 Объявляет — auto SafeSetOrder = [&Categories, &Order](const FName& CategoryName) { if (IDetailCategoryBuilder* const* Builder = Categories.Find(CategoryName)) { (*Builder)->SetSortOrder(Order++); } };
4812 Вызывает SafeSetOrder(FName("Material Slots"))
4814 Вызывает SafeSetOrder(FName("LODCustomMode"))
4816 Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshLODCount; ++LODIndex)
4818   Объявляет — FString LODCategoryName = FString(TEXT("LOD"));
4819   Вызывает LODCategoryName.AppendInt(LODIndex)
4820   Вызывает SafeSetOrder(*LODCategoryName)
4823 Вызывает SafeSetOrder(FName("LodSettings"))
4825 Вызывает SafeSetOrder(FName("Clothing"))
4827 Вызывает SafeSetOrder(FName("Animation"))
4828 Вызывает SafeSetOrder(FName("SkeletalMesh"))
4829 Вызывает SafeSetOrder(FName("Mirroring"))
4830 Вызывает SafeSetOrder(FName("Mesh"))
4831 Вызывает SafeSetOrder(FName("SkinWeights"))
4832 Вызывает SafeSetOrder(FName("NaniteSettings"))
4833 Вызывает SafeSetOrder(FName("ImportSettings"))
```

<a id="sym-1069849"></a>

## FPersonaMeshDetails::CustomizeDetails::__anon0bb9ef682902::__anon0bb9ef682a02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4805 · function

```
FPersonaMeshDetails::CustomizeDetails::__anon0bb9ef682902::__anon0bb9ef682a02(const FName& CategoryName)
```

Лямбда AST · строки 4805–4810

```
4804 Захват лямбды — [&Categories, &Order]
4806 Если (IDetailCategoryBuilder* const* Builder = Categories.Find(CategoryName))
4808   Вызывает (*Builder)->SetSortOrder(Order++)
```

<a id="sym-1069850"></a>

## FPersonaMeshDetails::OnInstancedFbxSkeletalMeshImportDataPropertyIteration

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4840 · function

```
void FPersonaMeshDetails::OnInstancedFbxSkeletalMeshImportDataPropertyIteration(IDetailCategoryBuilder & BaseCategory,IDetailGroup * PropertyGroup,TSharedRef<IPropertyHandle> & Property) const
```

AST · строки 4840–4861

```
4842 Объявляет — IDetailPropertyRow* Row = nullptr;
4844 Если (PropertyGroup)
4846   Записывает в Row значение &PropertyGroup->AddPropertyRow(Property)
4848 Иначе
4850   Записывает в Row значение &BaseCategory.AddProperty(Property)
4853 Если (Row)
4856   Если (Property->IsValidHandle() && Property->GetProperty() == VertexColorImportOverrideHandle->GetProperty())
4858     Вызывает Row->IsEnabled(TAttribute<bool>(this, &FPersonaMeshDetails::GetVertexOverrideColorEnabledState))
```

<a id="sym-1069851"></a>

## FPersonaMeshDetails::GetVertexOverrideColorEnabledState

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4863 · function

```
bool FPersonaMeshDetails::GetVertexOverrideColorEnabledState() const
```

AST · строки 4863–4870

```
4865 Объявляет — uint8 VertexColorImportOption;
4866 Вызывает check(VertexColorImportOptionHandle.IsValid())
4867 Вызывает ensure(VertexColorImportOptionHandle->GetValue(VertexColorImportOption) == FPropertyAccess::Success)
4869 Возвращает (VertexColorImportOption == EVertexColorImportOption::Override)
```

<a id="sym-1069852"></a>

## FPersonaMeshDetails::OnMeshRebuildCompleted

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4873 · function

```
void FPersonaMeshDetails::OnMeshRebuildCompleted(USkeletalMesh * InMesh)
```

AST · строки 4873–4879

```
4875 Если (InMesh == SkeletalMeshPtr.Get())
4877   Вызывает RequestLayoutUpdate()
```

<a id="sym-1069853"></a>

## FPersonaMeshDetails::HideUnnecessaryProperties

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4881 · function

```
void FPersonaMeshDetails::HideUnnecessaryProperties(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 4881–4910

```
4884 Объявляет — TSharedRef<IPropertyHandle> LODInfoProperty = DetailLayout.GetProperty(FName("SourceModels"), USkeletalMesh::StaticClass());
4885 Вызывает DetailLayout.HideProperty(LODInfoProperty)
4886 Объявляет — uint32 NumChildren = 0;
4887 Вызывает LODInfoProperty->GetNumChildren(NumChildren)
4889 Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
4891   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = LODInfoProperty->GetChildHandle(ChildIdx);
4892   Если (ChildHandle.IsValid())
4894     Объявляет — TSharedPtr<IPropertyHandle> ReductionHandle = ChildHandle->GetChildHandle(FName("ReductionSettings"));
4895     Вызывает DetailLayout.HideProperty(ReductionHandle)
4899 Объявляет — TSharedRef<IPropertyHandle> MaterialsProperty = DetailLayout.GetProperty(USkeletalMesh::GetMaterialsMemberName(), USkeletalMesh::StaticClass());
4900 Вызывает DetailLayout.HideProperty(MaterialsProperty)
4903 Объявляет — IDetailCategoryBuilder& MirroringCategory = DetailLayout.EditCategory("Mirroring", FText::GetEmpty(), ECategoryPriority::Default);
4904 Объявляет — TArray<TSharedRef<IPropertyHandle>> MirroringProperties;
4905 Вызывает MirroringCategory.GetDefaultProperties(MirroringProperties)
4906 Цикл — for (int32 MirrorPropertyIdx = 0; MirrorPropertyIdx < MirroringProperties.Num(); MirrorPropertyIdx++)
4908   Вызывает DetailLayout.HideProperty(MirroringProperties[MirrorPropertyIdx])
```

<a id="sym-1069854"></a>

## FPersonaMeshDetails::OnPostProcessBlueprintChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4912 · function

```
void FPersonaMeshDetails::OnPostProcessBlueprintChanged(IDetailLayoutBuilder * DetailBuilder)
```

Передаёт управление RequestLayoutUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4912–4915

```
4914 Вызывает RequestLayoutUpdate()
```

<a id="sym-1069855"></a>

## FPersonaMeshDetails::GetCurrentPostProcessBlueprintPath

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4917 · function

```
FString FPersonaMeshDetails::GetCurrentPostProcessBlueprintPath() const
```

AST · строки 4917–4930

```
4919 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
4920 Если (!SkelMesh->IsCompiling())
4922   Если (UClass* PostProcessClass = *SkelMesh->GetPostProcessAnimBlueprint())
4925     Возвращает PostProcessClass->GetPathName()
4929 Возвращает FString()
```

<a id="sym-1069856"></a>

## FPersonaMeshDetails::OnShouldFilterPostProcessBlueprint

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4932 · function

```
bool FPersonaMeshDetails::OnShouldFilterPostProcessBlueprint(const FAssetData & AssetData) const
```

AST · строки 4932–4944

```
4934 Если (USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh())
4936   Если (!SkelMesh->IsCompiling())
4938     Объявляет — const FString SkeletonName = AssetData.GetTagValueRef<FString>("TargetSkeleton");
4939     Возвращает !SkelMesh->GetSkeleton()->IsCompatibleForEditor(SkeletonName)
4943 Возвращает true
```

<a id="sym-1069857"></a>

## FPersonaMeshDetails::OnSetPostProcessBlueprint

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4946 · function

```
void FPersonaMeshDetails::OnSetPostProcessBlueprint(const FAssetData & AssetData,TSharedRef<IPropertyHandle> BlueprintProperty)
```

AST · строки 4946–4958

```
4948 Если (UAnimBlueprint* SelectedBlueprint = Cast<UAnimBlueprint>(AssetData.GetAsset()))
4950   Вызывает BlueprintProperty->SetValue(SelectedBlueprint->GetAnimBlueprintGeneratedClass())
4952 Иначе
4952   Если (!AssetData.IsValid())
4955     Объявляет — UObject* Value = nullptr;
4956     Вызывает BlueprintProperty->SetValue(Value)
```

<a id="sym-1069858"></a>

## FPersonaMeshDetails::OnReimportLodClicked

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 4960 · function

```
FReply FPersonaMeshDetails::OnReimportLodClicked(EReimportButtonType InReimportType,int32 InLODIndex)
```

AST · строки 4960–5036

```
4962 Если (USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh())
4964   Если (!SkelMesh->IsValidLODIndex(InLODIndex))
4966     Возвращает FReply::Unhandled()
4969   Объявляет — FString SourceFilenameBackup("");
4972   Объявляет — bool bRestoreReductionOnfail = false;
4973   Объявляет — FSkeletalMeshOptimizationSettings ReductionSettingsBackup;
4974   Объявляет — FSkeletalMeshLODInfo* LODInfo = SkelMesh->GetLODInfo(InLODIndex);
4975   Если (InReimportType == EReimportButtonType::ReimportWithNewFile)
4978     Записывает в SourceFilenameBackup значение LODInfo->SourceImportFilename
4979     Вызывает LODInfo->SourceImportFilename.Empty()
4982     Объявляет — bool bUseLODSettingAsset = SkelMesh->GetLODSettings() != nullptr && SkelMesh->GetLODSettings()->GetNumberOfSettings() > InLODIndex;
4984     Если (!bUseLODSettingAsset && SkelMesh->IsReductionActive(InLODIndex) && LODInfo->bHasBeenSimplified && !SkelMesh->HasMeshDescription(InLODIndex))
4986       Объявляет — FSkeletalMeshOptimizationSettings& ReductionSettings = LODInfo->ReductionSettings;
4988       Записывает в ReductionSettingsBackup значение ReductionSettings
4991       Выбор ветви — switch (ReductionSettings.TerminationCriterion)
4993         Ветка SkeletalMeshTerminationCriterion::SMTC_NumOfTriangles
4994           Записывает в ReductionSettings.NumOfTrianglesPercentage значение 1.0f
4995           Выходит из ближайшего цикла или switch — break;
4996         Ветка SkeletalMeshTerminationCriterion::SMTC_NumOfVerts
4997           Записывает в ReductionSettings.NumOfVertPercentage значение 1.0f
4998           Выходит из ближайшего цикла или switch — break;
4999         Ветка SkeletalMeshTerminationCriterion::SMTC_TriangleOrVert
5000           Записывает в ReductionSettings.NumOfTrianglesPercentage значение 1.0f
5001           Записывает в ReductionSettings.NumOfVertPercentage значение 1.0f
5002           Выходит из ближайшего цикла или switch — break;
5003         Ветка SkeletalMeshTerminationCriterion::SMTC_AbsNumOfTriangles
5004         Ветка SkeletalMeshTerminationCriterion::SMTC_AbsNumOfVerts
5005         Ветка SkeletalMeshTerminationCriterion::SMTC_AbsTriangleOrVert
5006           Записывает в ReductionSettings.BaseLOD значение InLODIndex
5007           Выходит из ближайшего цикла или switch — break;
5009       Записывает в bRestoreReductionOnfail значение true
5013   Вызывает FbxMeshUtils::ImportMeshLODDialog(SkelMesh, InLODIndex).Then([this, InReimportType, SkelMesh, InLODIndex, SourceFilenameBackup, bRestoreReductionOnfail, ReductionSettingsBackup](TFuture<bool> Result) { bool bImportSucceeded = Result.Get(); if (InReimportType == EReimportButtonType::ReimportWithNewFile && !bImportSucceeded) { FSkeletalMeshLODInfo* LODInfo = SkelMesh->GetLODInfo(InLODIndex); // Copy old source file back, as this one failed LODInfo->SourceImportFilename = SourceFilenameBackup; if (bRestoreReductionOnfail) { LODInfo->ReductionSettings = ReductionSettingsBackup; } } else if (InReimportType == EReimportButtonType::ReimportWithNewFile) { //Refresh the layout so the BaseLOD min max get recompute RequestLayoutUpdate(); } })
5032   Возвращает FReply::Handled()
5035 Возвращает FReply::Unhandled()
```

<a id="sym-1069859"></a>

## FPersonaMeshDetails::OnReimportLodClicked::__anon0bb9ef682b02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5014 · function

```
FPersonaMeshDetails::OnReimportLodClicked::__anon0bb9ef682b02(TFuture<bool> Result)
```

Лямбда AST · строки 5014–5031

```
5013 Захват лямбды — [this, InReimportType, SkelMesh, InLODIndex, SourceFilenameBackup, bRestoreReductionOnfail, ReductionSettingsBackup]
5015 Объявляет — bool bImportSucceeded = Result.Get();
5016 Если (InReimportType == EReimportButtonType::ReimportWithNewFile && !bImportSucceeded)
5018   Объявляет — FSkeletalMeshLODInfo* LODInfo = SkelMesh->GetLODInfo(InLODIndex);
5020   Записывает в LODInfo->SourceImportFilename значение SourceFilenameBackup
5021   Если (bRestoreReductionOnfail)
5023     Записывает в LODInfo->ReductionSettings значение ReductionSettingsBackup
5026 Иначе
5026   Если (InReimportType == EReimportButtonType::ReimportWithNewFile)
5029     Вызывает RequestLayoutUpdate()
```

<a id="sym-1069860"></a>

## FPersonaMeshDetails::OnGetMaterialsForArray

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5038 · function

```
void FPersonaMeshDetails::OnGetMaterialsForArray(class IMaterialListBuilder & OutMaterials,int32 LODIndex)
```

AST · строки 5038–5050

```
5040 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
5042 Если (!SkelMesh || SkelMesh->IsCompiling())
5043   Завершает вызов без значения
5045 Объявляет — TArray<FSkeletalMaterial>& SkelMeshMaterials = SkelMesh->GetMaterials();
5046 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < SkelMeshMaterials.Num(); ++MaterialIndex)
5048   Вызывает OutMaterials.AddMaterial(MaterialIndex, SkelMeshMaterials[MaterialIndex].MaterialInterface, true)
```

<a id="sym-1069861"></a>

## FPersonaMeshDetails::OnMaterialArrayChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5052 · function

```
void FPersonaMeshDetails::OnMaterialArrayChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 SlotIndex,bool bReplaceAll,int32 LODIndex)
```

AST · строки 5052–5129

```
5054 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
5055 Если (Mesh)
5058   Объявляет — bool bMadeTransaction = false;
5060   Объявляет — FProperty* MaterialProperty = FindFProperty<FProperty>(USkeletalMesh::StaticClass(), "Materials");
5061   Вызывает check(MaterialProperty)
5062   Вызывает Mesh->PreEditChange(MaterialProperty)
5063   Объявляет — TArray<FSkeletalMaterial>& MeshMaterials = Mesh->GetMaterials();
5064   Вызывает check(MeshMaterials.Num() > SlotIndex)
5066   Если (NewMaterial != PrevMaterial)
5068     Вызывает GEditor->BeginTransaction(LOCTEXT("PersonaEditorMaterialChanged", "Persona editor: material changed"))
5069     Записывает в bMadeTransaction значение true
5070     Вызывает Mesh->Modify()
5071     Записывает в MeshMaterials[SlotIndex].MaterialInterface значение NewMaterial
5074     Если (NewMaterial != nullptr && (MeshMaterials[SlotIndex].ImportedMaterialSlotName == NAME_None || MeshMaterials[SlotIndex].MaterialSlotName == NAME_None))
5076       Если (MeshMaterials[SlotIndex].MaterialSlotName == NAME_None)
5078         Записывает в MeshMaterials[SlotIndex].MaterialSlotName значение NewMaterial->GetFName()
5082       Если (MeshMaterials[SlotIndex].ImportedMaterialSlotName == NAME_None)
5084         Объявляет — auto IsMaterialNameUnique = [&Mesh, &MeshMaterials, SlotIndex](const FName TestName) { for (int32 MaterialIndex = 0; MaterialIndex < MeshMaterials.Num(); ++MaterialIndex) { if (MaterialIndex == SlotIndex) { continue; } if (MeshMaterials[MaterialIndex].ImportedMaterialSlotName == TestName) { return false; } } return true; };
5099         Объявляет — int32 MatchNameCounter = 0;
5101         Объявляет — bool bUniqueName = false;
5102         Объявляет — FString MaterialSlotName = NewMaterial->GetName();
5103         Цикл с условием — while (!bUniqueName)
5105           Записывает в bUniqueName значение true
5106           Если (!IsMaterialNameUnique(FName(*MaterialSlotName)))
5108             Записывает в bUniqueName значение false
5109             Операция — MatchNameCounter++
5110             Записывает в MaterialSlotName значение NewMaterial->GetName() + TEXT("_") + FString::FromInt(MatchNameCounter)
5113         Записывает в MeshMaterials[SlotIndex].ImportedMaterialSlotName значение FName(*MaterialSlotName)
5118   Объявляет — FPropertyChangedEvent PropertyChangedEvent(MaterialProperty);
5119   Вызывает Mesh->PostEditChangeProperty(PropertyChangedEvent)
5121   Если (bMadeTransaction)
5124     Вызывает GEditor->EndTransaction()
5126     Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1069862"></a>

## FPersonaMeshDetails::OnMaterialArrayChanged::__anon0bb9ef682c02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5085 · function

```
FPersonaMeshDetails::OnMaterialArrayChanged::__anon0bb9ef682c02(const FName TestName)
```

Лямбда AST · строки 5085–5098

```
5084 Захват лямбды — [&Mesh, &MeshMaterials, SlotIndex]
5086 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MeshMaterials.Num(); ++MaterialIndex)
5088   Если (MaterialIndex == SlotIndex)
5090     Переходит к следующей итерации — continue;
5092   Если (MeshMaterials[MaterialIndex].ImportedMaterialSlotName == TestName)
5094     Возвращает false
5097 Возвращает true
```

<a id="sym-1069863"></a>

## FPersonaMeshDetails::AddMaterialSlot

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5131 · function

```
FReply FPersonaMeshDetails::AddMaterialSlot()
```

AST · строки 5131–5145

```
5133 Если (!SkeletalMeshPtr.IsValid())
5135   Возвращает FReply::Handled()
5138 Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaAddMaterialSlotTransaction", "Persona editor: Add material slot"));
5139 Вызывает SkeletalMeshPtr->Modify()
5140 Вызывает SkeletalMeshPtr->GetMaterials().Add(FSkeletalMaterial())
5142 Вызывает SkeletalMeshPtr->PostEditChange()
5144 Возвращает FReply::Handled()
```

<a id="sym-1069864"></a>

## FPersonaMeshDetails::GetMaterialArrayText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5147 · function

```
FText FPersonaMeshDetails::GetMaterialArrayText() const
```

AST · строки 5147–5155

```
5149 Объявляет — int32 SlotNumber = 0;
5150 Если (SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling())
5152   Записывает в SlotNumber значение SkeletalMeshPtr->GetMaterials().Num()
5154 Возвращает FText::Format(LOCTEXT("MaterialSlots", "{0} {0}|plural(one=Material Slot,other=Material Slots)"), SlotNumber)
```

<a id="sym-1069865"></a>

## FPersonaMeshDetails::OnGetSectionsForView

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5157 · function

```
void FPersonaMeshDetails::OnGetSectionsForView(ISectionListBuilder & OutSections,int32 LODIndex)
```

AST · строки 5157–5211

```
5159 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
5160 Если (!SkelMesh || SkelMesh->IsCompiling())
5162   Завершает вызов без значения
5165 Объявляет — FSkeletalMeshModel* ImportedResource = SkelMesh->GetImportedModel();
5167 Если (ImportedResource && ImportedResource->LODModels.IsValidIndex(LODIndex))
5169   Объявляет — FSkeletalMeshLODModel& Model = ImportedResource->LODModels[LODIndex];
5171   Объявляет — TArray<int32>& MaterialMap = SkelMesh->GetLODInfo(LODIndex)->LODMaterialMap;
5172   Объявляет — const TArray<FSkeletalMaterial>& SkelMeshMaterials = SkelMesh->GetMaterials();
5173   Объявляет — int32 NumSections = Model.Sections.Num();
5174   Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
5176     Объявляет — int32 DefaultSectionMaterialIndex = GetDefaultMaterialIndex(SkelMesh, LODIndex, SectionIdx);
5177     Объявляет — int32 MaterialIndex = Model.Sections[SectionIdx].MaterialIndex;
5177     Операция — ;
5178     Если (MaterialMap.IsValidIndex(SectionIdx) && SkelMeshMaterials.IsValidIndex(MaterialMap[SectionIdx]))
5180       Записывает в MaterialIndex значение MaterialMap[SectionIdx]
5183     Если (SkelMeshMaterials.IsValidIndex(MaterialIndex))
5185       Объявляет — FName CurrentSectionMaterialSlotName = SkelMeshMaterials[MaterialIndex].MaterialSlotName;
5186       Объявляет — FName CurrentSectionOriginalImportedMaterialName = SkelMeshMaterials[MaterialIndex].ImportedMaterialSlotName;
5187       Объявляет — TMap<int32, FName> AvailableSectionName;
5188       Объявляет — int32 CurrentIterMaterialIndex = 0;
5189       Перебор — for (const FSkeletalMaterial &SkeletalMaterial : SkelMeshMaterials)
5191         Если (MaterialIndex != CurrentIterMaterialIndex)
5193           Если (DefaultSectionMaterialIndex == CurrentIterMaterialIndex)
5195             Объявляет — FString BuildDefaultName = SkeletalMaterial.MaterialSlotName.ToString() + GSuffixDefaultMaterial;
5196             Вызывает AvailableSectionName.Add(CurrentIterMaterialIndex, FName(*BuildDefaultName))
5198           Иначе
5200             Вызывает AvailableSectionName.Add(CurrentIterMaterialIndex, SkeletalMaterial.MaterialSlotName)
5203         Операция — CurrentIterMaterialIndex++
5205       Объявляет — bool bClothSection = Model.Sections[SectionIdx].HasClothingData();
5206       Объявляет — bool bIsChunkSection = Model.Sections[SectionIdx].ChunkedParentSectionIndex != INDEX_NONE;
5207       Вызывает OutSections.AddSection(LODIndex, SectionIdx, CurrentSectionMaterialSlotName, MaterialIndex, CurrentSectionOriginalImportedMaterialName, AvailableSectionName, SkelMeshMaterials[MaterialIndex].MaterialInterface, bClothSection, bIsChunkSection, DefaultSectionMaterialIndex)
```

<a id="sym-1069866"></a>

## FPersonaMeshDetails::GetMaterialNameText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5213 · function

```
FText FPersonaMeshDetails::GetMaterialNameText(int32 MaterialIndex) const
```

AST · строки 5213–5220

```
5215 Если (SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling() && SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex))
5217   Возвращает FText::FromName(SkeletalMeshPtr->GetMaterials()[MaterialIndex].MaterialSlotName)
5219 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1069867"></a>

## FPersonaMeshDetails::GetOriginalImportMaterialNameText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5222 · function

```
FText FPersonaMeshDetails::GetOriginalImportMaterialNameText(int32 MaterialIndex) const
```

AST · строки 5222–5232

```
5224 Если (SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling() && SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex))
5226   Объявляет — FString OriginalImportMaterialName;
5227   Вызывает SkeletalMeshPtr->GetMaterials()[MaterialIndex].ImportedMaterialSlotName.ToString(OriginalImportMaterialName)
5228   Записывает в OriginalImportMaterialName значение TEXT("Original Imported Material Name: ") + OriginalImportMaterialName
5229   Возвращает FText::FromString(OriginalImportMaterialName)
5231 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1069868"></a>

## FPersonaMeshDetails::OnMaterialNameCommitted

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5234 · function

```
void FPersonaMeshDetails::OnMaterialNameCommitted(const FText & InValue,ETextCommit::Type CommitType,int32 MaterialIndex)
```

AST · строки 5234–5250

```
5236 Объявляет — FName InValueName = FName(*(InValue.ToString()));
5237 Если (SkeletalMeshPtr.IsValid() && SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex) && InValueName != SkeletalMeshPtr->GetMaterials()[MaterialIndex].MaterialSlotName)
5239   Объявляет — FScopedTransaction ScopeTransaction(LOCTEXT("PersonaMaterialSlotNameChanged", "Persona editor: Material slot name change"));
5241   Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>(USkeletalMesh::StaticClass(), "Materials");
5242   Вызывает check(ChangedProperty)
5243   Вызывает SkeletalMeshPtr->PreEditChange(ChangedProperty)
5245   Записывает в SkeletalMeshPtr->GetMaterials()[MaterialIndex].MaterialSlotName значение InValueName
5247   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(ChangedProperty);
5248   Вызывает SkeletalMeshPtr->PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-1069869"></a>

## FPersonaMeshDetails::OnGenerateCustomNameWidgetsForMaterialArray

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5252 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateCustomNameWidgetsForMaterialArray(UMaterialInterface * Material,int32 MaterialIndex)
```

AST · строки 5252–5284

```
5254 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsMaterialSelected, MaterialIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnMaterialSelectedChanged, MaterialIndex) .ToolTipText(LOCTEXT("Highlight_CustomMaterialName_ToolTip", "Highlights this material in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Highlight", "Highlight")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsIsolateMaterialEnabled, MaterialIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnMaterialIsolatedChanged, MaterialIndex) .ToolTipText(LOCTEXT("Isolate_CustomMaterialName_ToolTip", "Isolates this material in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Isolate", "Isolate")) ] ]
```

<a id="sym-1069870"></a>

## FPersonaMeshDetails::OnGenerateCustomMaterialWidgetsForMaterialArray

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5286 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateCustomMaterialWidgetsForMaterialArray(UMaterialInterface * Material,int32 MaterialIndex,int32 LODIndex)
```

AST · строки 5286–5301

```
5288 Объявляет — bool bMaterialIsUsed = false;
5289 Если (SkeletalMeshPtr.IsValid() && MaterialUsedMap.Contains(MaterialIndex))
5291   Записывает в bMaterialIsUsed значение MaterialUsedMap.Find(MaterialIndex)->Num() > 0
5294 Возвращает SNew(SMaterialSlotWidget, MaterialIndex, bMaterialIsUsed) .MaterialName(this, &FPersonaMeshDetails::GetMaterialNameText, MaterialIndex) .OnMaterialNameCommitted(this, &FPersonaMeshDetails::OnMaterialNameCommitted, MaterialIndex) .CanDeleteMaterialSlot(this, &FPersonaMeshDetails::CanDeleteMaterialSlot, MaterialIndex) .OnDeleteMaterialSlot(this, &FPersonaMeshDetails::OnDeleteMaterialSlot, MaterialIndex) .ToolTipText(this, &FPersonaMeshDetails::GetOriginalImportMaterialNameText, MaterialIndex)
```

<a id="sym-1069871"></a>

## FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5303 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget(UMaterialInterface * Material,int32 MaterialIndex,int32 LODIndex)
```

AST · строки 5303–5363

```
5305 Если (!SkeletalMeshPtr.IsValid() || !SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex))
5307   Возвращает SNullWidget::NullWidget
5309 Объявляет — TSharedRef<SVerticalBox> VerticalWidget = SNew(SVerticalBox);
5310 Объявляет — const FSkeletalMaterial& SkeletalMaterial = SkeletalMeshPtr->GetMaterials()[MaterialIndex];
5311 Если (GEnableSkeletalMeshMaterialSlotOverlayMaterialUI || SkeletalMaterial.OverlayMaterialInterface)
5313   Операция — VerticalWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("OverlayMaterial", "Overlay Material")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5, 0, 0, 0) [ SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([this, MaterialIndex]() { UMaterialInterface* OverlayMaterial = nullptr; if (SkeletalMeshPtr.IsValid() && SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex)) { OverlayMaterial = SkeletalMeshPtr->GetMaterials()[MaterialIndex].OverlayMaterialInterface; } if (OverlayMaterial) { return OverlayMaterial->GetPathName(); } return FString(); }) .AllowClear(true) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged_Lambda([this, MaterialIndex](const FAssetData& AssetData) { UMaterialInterface* MaterialInterface = AssetData.IsValid() ? Cast<UMaterialInterface>(AssetData.GetAsset()) : nullptr; OnMaterialSlotOverlayMaterialChanged(MaterialInterface, MaterialIndex); }) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .DisplayCompactSize(true) ] ]
5362 Возвращает VerticalWidget
```

<a id="sym-1069872"></a>

## FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget::__anon0bb9ef682d02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5336 · function

```
FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget::__anon0bb9ef682d02()
```

Лямбда AST · строки 5336–5347

```
5335 Захват лямбды — [this, MaterialIndex]
5337 Объявляет — UMaterialInterface* OverlayMaterial = nullptr;
5338 Если (SkeletalMeshPtr.IsValid() && SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex))
5340   Записывает в OverlayMaterial значение SkeletalMeshPtr->GetMaterials()[MaterialIndex].OverlayMaterialInterface
5342 Если (OverlayMaterial)
5344   Возвращает OverlayMaterial->GetPathName()
5346 Возвращает FString()
```

<a id="sym-1069873"></a>

## FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget::__anon0bb9ef682e02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5351 · function

```
FPersonaMeshDetails::OnGenerateMaterialListExtraBottomWidget::__anon0bb9ef682e02(const FAssetData& AssetData)
```

Лямбда AST · строки 5351–5355

```
5350 Захват лямбды — [this, MaterialIndex]
5353 Объявляет — UMaterialInterface* MaterialInterface = AssetData.IsValid() ? Cast<UMaterialInterface>(AssetData.GetAsset()) : nullptr;
5354 Вызывает OnMaterialSlotOverlayMaterialChanged(MaterialInterface, MaterialIndex)
```

<a id="sym-1069874"></a>

## FPersonaMeshDetails::CanDeleteMaterialSlot

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5365 · function

```
bool FPersonaMeshDetails::CanDeleteMaterialSlot(int32 MaterialIndex) const
```

AST · строки 5365–5373

```
5367 Если (!SkeletalMeshPtr.IsValid() || SkeletalMeshPtr->IsCompiling())
5369   Возвращает false
5372 Возвращает SkeletalMeshPtr->GetMaterials().IsValidIndex(MaterialIndex)
```

<a id="sym-1069875"></a>

## FPersonaMeshDetails::OnDeleteMaterialSlot

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5375 · function

```
void FPersonaMeshDetails::OnDeleteMaterialSlot(int32 MaterialIndex)
```

AST · строки 5375–5430

```
5377 Если (!SkeletalMeshPtr.IsValid() || !CanDeleteMaterialSlot(MaterialIndex))
5379   Завершает вызов без значения
5382 Если (!bDeleteWarningConsumed)
5384   Объявляет — EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("FPersonaMeshDetails_DeleteMaterialSlot", "WARNING - Deleting a material slot can break the game play blueprint or the game play code. All indexes after the delete slot will change"));
5385   Если (Answer == EAppReturnType::Cancel)
5387     Завершает вызов без значения
5389   Записывает в bDeleteWarningConsumed значение true
5392 Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaOnDeleteMaterialSlotTransaction", "Persona editor: Delete material slot"));
5393 Вызывает SkeletalMeshPtr->Modify()
5395 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMeshPtr.Get());
5397 Вызывает SkeletalMeshPtr->InvalidateDeriveDataCacheGUID()
5399 Вызывает SkeletalMeshPtr->GetMaterials().RemoveAt(MaterialIndex)
5400 Объявляет — FSkeletalMeshModel* Model = SkeletalMeshPtr->GetImportedModel();
5402 Объявляет — int32 NumLODInfos = SkeletalMeshPtr->GetLODNum();
5405 Цикл — for (int32 LODInfoIdx = 0; LODInfoIdx < NumLODInfos; LODInfoIdx++)
5407   Объявляет — TArray<FSkelMeshSection>& Sections = Model->LODModels[LODInfoIdx].Sections;
5408   Объявляет — TArray<int32>& LODMaterialMap = SkeletalMeshPtr->GetLODInfo(LODInfoIdx)->LODMaterialMap;
5409   Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
5411     Объявляет — int32 SectionMaterialIndex = Sections[SectionIndex].MaterialIndex;
5412     Если (LODMaterialMap.IsValidIndex(SectionIndex) && LODMaterialMap[SectionIndex] != INDEX_NONE)
5414       Записывает в SectionMaterialIndex значение LODMaterialMap[SectionIndex]
5416     Если (SectionMaterialIndex > MaterialIndex)
5418       Операция — SectionMaterialIndex--
5420       Цикл с условием — while (!LODMaterialMap.IsValidIndex(SectionIndex))
5422         Вызывает LODMaterialMap.Add(INDEX_NONE)
5424       Записывает в LODMaterialMap[SectionIndex] значение SectionMaterialIndex
5425       Операция — Sections[SectionIndex].MaterialIndex--
```

<a id="sym-1069876"></a>

## FPersonaMeshDetails::OnMaterialListDirty

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5432 · function

```
bool FPersonaMeshDetails::OnMaterialListDirty()
```

AST · строки 5432–5496

```
5434 Объявляет — bool ForceMaterialListRefresh = false;
5435 Объявляет — TMap<int32, TArray<FSectionLocalizer>> TempMaterialUsedMap;
5436 Если (SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling())
5438   Объявляет — const int32 MaterialCount = SkeletalMeshPtr->GetMaterials().Num();
5439   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialCount; ++MaterialIndex)
5441     Объявляет — TArray<FSectionLocalizer> SectionLocalizers;
5442     Объявляет — FSkeletalMeshModel* ImportedResource = SkeletalMeshPtr->GetImportedModel();
5443     Вызывает check(ImportedResource)
5444     Цикл — for (int32 LODIndex = 0; LODIndex < ImportedResource->LODModels.Num(); ++LODIndex)
5446       Объявляет — FSkeletalMeshLODInfo& Info = *(SkeletalMeshPtr->GetLODInfo(LODIndex));
5448       Цикл — for (int32 SectionIndex = 0; SectionIndex < ImportedResource->LODModels[LODIndex].Sections.Num(); ++SectionIndex)
5450         Если (GetMaterialIndex(LODIndex, SectionIndex) == MaterialIndex)
5452           Вызывает SectionLocalizers.Add(FSectionLocalizer(LODIndex, SectionIndex))
5456     Вызывает TempMaterialUsedMap.Add(MaterialIndex, SectionLocalizers)
5459 Если (TempMaterialUsedMap.Num() != MaterialUsedMap.Num())
5461   Записывает в ForceMaterialListRefresh значение true
5463 Иначе
5463   Если (!ForceMaterialListRefresh)
5465     Перебор — for (auto KvpOld : MaterialUsedMap)
5467       Если (!TempMaterialUsedMap.Contains(KvpOld.Key))
5469         Записывает в ForceMaterialListRefresh значение true
5470         Выходит из ближайшего цикла или switch — break;
5472       Объявляет — const TArray<FSectionLocalizer> &TempSectionLocalizers = (*(TempMaterialUsedMap.Find(KvpOld.Key)));
5473       Объявляет — const TArray<FSectionLocalizer> &OldSectionLocalizers = KvpOld.Value;
5474       Если (TempSectionLocalizers.Num() != OldSectionLocalizers.Num())
5476         Записывает в ForceMaterialListRefresh значение true
5477         Выходит из ближайшего цикла или switch — break;
5479       Цикл — for (int32 SectionLocalizerIndex = 0; SectionLocalizerIndex < OldSectionLocalizers.Num(); ++SectionLocalizerIndex)
5481         Если (OldSectionLocalizers[SectionLocalizerIndex] != TempSectionLocalizers[SectionLocalizerIndex])
5483           Записывает в ForceMaterialListRefresh значение true
5484           Выходит из ближайшего цикла или switch — break;
5487       Если (ForceMaterialListRefresh)
5489         Выходит из ближайшего цикла или switch — break;
5493 Записывает в MaterialUsedMap значение TempMaterialUsedMap
5495 Возвращает ForceMaterialListRefresh
```

<a id="sym-1069877"></a>

## FPersonaMeshDetails::OnMaterialSlotOverlayMaterialChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5498 · function

```
void FPersonaMeshDetails::OnMaterialSlotOverlayMaterialChanged(UMaterialInterface * NewOverlayMaterial,int32 MaterialIndex)
```

AST · строки 5498–5527

```
5500 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
5501 Если (Mesh == nullptr)
5502   Завершает вызов без значения
5504 Если (!ensure(Mesh->GetMaterials().IsValidIndex(MaterialIndex)))
5506   Завершает вызов без значения
5509 Объявляет — FSkeletalMaterial& SkeletalMaterial = Mesh->GetMaterials()[MaterialIndex];
5511 Если (SkeletalMaterial.OverlayMaterialInterface == NewOverlayMaterial)
5514   Завершает вызов без значения
5519 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PersonaSetSectionOverlayMaterial", "Persona editor: Set Overlay Material For Material Slot"));
5520 Вызывает Mesh->Modify()
5521 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
5523 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh);
5524 Записывает в SkeletalMaterial.OverlayMaterialInterface значение NewOverlayMaterial
```

<a id="sym-1069878"></a>

## FPersonaMeshDetails::OnGenerateCustomNameWidgetsForSection

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5529 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateCustomNameWidgetsForSection(int32 LodIndex,int32 SectionIndex)
```

AST · строки 5529–5624

```
5531 Объявляет — bool IsSectionChunked = false;
5532 Если (SkeletalMeshPtr.IsValid() && SkeletalMeshPtr->GetImportedModel() && SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LodIndex) && SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex))
5534   Записывает в IsSectionChunked значение SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].ChunkedParentSectionIndex != INDEX_NONE
5537 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) .Visibility(this, &FPersonaMeshDetails::ShowEnabledSectionDetail, LodIndex, SectionIndex) + SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsSectionSelected, SectionIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnSectionSelectedChanged, SectionIndex) .ToolTipText(LOCTEXT("Highlight_ToolTip", "Highlights this section in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Highlight", "Highlight")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsIsolateSectionEnabled, SectionIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnSectionIsolatedChanged, SectionIndex) .ToolTipText(LOCTEXT("Isolate_ToolTip", "Isolates this section in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Isolate", "Isolate")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SBox) .Visibility(LodIndex == 0 && !IsSectionChunked ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsGenerateUpToSectionEnabled, LodIndex, SectionIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnSectionGenerateUpToChanged, LodIndex, SectionIndex) .ToolTipText(FText::Format(LOCTEXT("GenerateUpTo_ToolTip", "Generated LODs will use section {0} up to the specified value, and ignore it for lower quality LODs"), SectionIndex)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("GenerateUpTo", "Generate Up To")) ] ] +SHorizontalBox::Slot() .Padding(5.f, 2.f, 5.f, 0.f) .AutoWidth() [ SNew(SNumericEntryBox<int8>) .Visibility(this, &FPersonaMeshDetails::ShowSectionGenerateUpToSlider, LodIndex, SectionIndex) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinDesiredValueWidth(40.0f) .MinValue(static_cast<int8>(LodIndex)) .MinSliderValue(static_cast<int8>(LodIndex)) .MaxSliderValue(static_cast<int8>(FMath::Max(8, LODCount))) .AllowSpin(true) .Value(this, &FPersonaMeshDetails::GetSectionGenerateUpToValue, LodIndex, SectionIndex) .OnValueChanged(this, &FPersonaMeshDetails::SetSectionGenerateUpToValue, LodIndex, SectionIndex) .OnValueCommitted(this, &FPersonaMeshDetails::SetSectionGenerateUpToValueCommitted, LodIndex, SectionIndex) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Visibility(this, &FPersonaMeshDetails::ShowDisabledSectionDetail, LodIndex, SectionIndex) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("SectionDisabled", "Disabled")) .ToolTipText(LOCTEXT("SectionDisable_ToolTip", "The section will not be rendered.")) ]
```

<a id="sym-1069879"></a>

## FPersonaMeshDetails::OnGenerateCustomSectionWidgetsForSection

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5626 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateCustomSectionWidgetsForSection(int32 LODIndex,int32 SectionIndex)
```

AST · строки 5626–5756

```
5628 Объявляет — TSharedRef<SVerticalBox> SectionWidget = SNew(SVerticalBox);
5631 Если (SkeletalMeshPtr.IsValid() && SkeletalMeshPtr->GetImportedModel() && SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LODIndex) && SkeletalMeshPtr->GetImportedModel()->LODModels[LODIndex].Sections.IsValidIndex(SectionIndex))
5633   Если (SkeletalMeshPtr->GetImportedModel()->LODModels[LODIndex].Sections[SectionIndex].ChunkedParentSectionIndex != INDEX_NONE)
5635     Возвращает SectionWidget
5639 Вызывает UpdateClothingEntries()
5641 Вызывает ClothComboBoxes.AddDefaulted()
5643 Операция — SectionWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Right) .MinDesiredWidth(65.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Clothing", "Clothing")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5, 2, 0, 0) [ SAssignNew(ClothComboBoxes.Last(), SClothComboBox) .OnGenerateWidget(this, &FPersonaMeshDetails::OnGenerateWidgetForClothingEntry) .OnSelectionChanged(this, &FPersonaMeshDetails::OnClothingSelectionChanged, ClothComboBoxes.Num() - 1, LODIndex, SectionIndex) .OnComboBoxOpening(this, &FPersonaMeshDetails::OnClothingComboBoxOpening) .OptionsSource(&NewClothingAssetEntries) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPersonaMeshDetails::OnGetClothingComboText, LODIndex, SectionIndex) ] ] ]
5679 Операция — SectionWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Right) .MinDesiredWidth(65.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RecomputeTangents", "Recompute Tangents")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(5, 2, 0, 0) [ SNew(SComboButton) .OnGetMenuContent(this, &FPersonaMeshDetails::OnGenerateRecomputeTangentsSetting, LODIndex, SectionIndex) .VAlign(VAlign_Center) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPersonaMeshDetails::GetCurrentRecomputeTangentsSetting, LODIndex, SectionIndex) .ToolTipText(LOCTEXT("RecomputeTangentsToolTip", "Specifies how tangents are recomputed after skinning, at runtime. Requires skin cache to be enabled for this mesh.")) ] ] ]
5716 Операция — SectionWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsSectionShadowCastingEnabled, LODIndex, SectionIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnSectionShadowCastingChanged, LODIndex, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Cast Shadows", "Cast Shadows")) ] ] ]
5736 Операция — SectionWidget->AddSlot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &FPersonaMeshDetails::IsSectionVisibleInRayTracingEnabled, LODIndex, SectionIndex) .OnCheckStateChanged(this, &FPersonaMeshDetails::OnSectionVisibleInRayTracingChanged, LODIndex, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Visible In RayTracing", "Visible In RayTracing")) ] ] ]
5755 Возвращает SectionWidget
```

<a id="sym-1069880"></a>

## FPersonaMeshDetails::IsSectionEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5758 · function

```
bool FPersonaMeshDetails::IsSectionEnabled(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 5758–5776

```
5760 Если (SkeletalMeshPtr.IsValid() && !SkeletalMeshPtr->IsCompiling())
5762   Объявляет — FSkeletalMeshModel* SourceModel = SkeletalMeshPtr->GetImportedModel();
5764   Если (SourceModel->LODModels.IsValidIndex(LodIndex))
5766     Объявляет — FSkeletalMeshLODModel& LodModel = SourceModel->LODModels[LodIndex];
5768     Если (LodModel.Sections.IsValidIndex(SectionIndex))
5770       Возвращает !LodModel.Sections[SectionIndex].bDisabled
5775 Возвращает false
```

<a id="sym-1069881"></a>

## FPersonaMeshDetails::ShowEnabledSectionDetail

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5778 · function

```
EVisibility FPersonaMeshDetails::ShowEnabledSectionDetail(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 5778–5781

```
5780 Возвращает IsSectionEnabled(LodIndex, SectionIndex) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1069882"></a>

## FPersonaMeshDetails::ShowDisabledSectionDetail

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5783 · function

```
EVisibility FPersonaMeshDetails::ShowDisabledSectionDetail(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 5783–5786

```
5785 Возвращает IsSectionEnabled(LodIndex, SectionIndex) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1069883"></a>

## FPersonaMeshDetails::OnSectionEnabledChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5788 · function

```
void FPersonaMeshDetails::OnSectionEnabledChanged(int32 LodIndex,int32 SectionIndex,bool bEnable)
```

AST · строки 5788–5843

```
5790 Если (SkeletalMeshPtr.IsValid())
5792   Объявляет — FSkeletalMeshModel* SourceModel = SkeletalMeshPtr->GetImportedModel();
5794   Если (SourceModel->LODModels.IsValidIndex(LodIndex))
5796     Объявляет — FSkeletalMeshLODModel& LodModel = SourceModel->LODModels[LodIndex];
5798     Если (LodModel.Sections.IsValidIndex(SectionIndex))
5800       Объявляет — FSkelMeshSection& Section = LodModel.Sections[SectionIndex];
5802       Если (Section.bDisabled != !bEnable)
5804         Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(SkeletalMeshPtr.Get());
5806         Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMeshPtr.Get());
5807         Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeSectionEnabled", "Set section disabled flag."));
5809         Вызывает SkeletalMeshPtr->Modify()
5810         Вызывает SkeletalMeshPtr->PreEditChange(nullptr)
5812         Записывает в Section.bDisabled значение !bEnable
5813         Цикл — for (int32 AfterSectionIndex = SectionIndex + 1; AfterSectionIndex < LodModel.Sections.Num(); ++AfterSectionIndex)
5815           Если (LodModel.Sections[AfterSectionIndex].ChunkedParentSectionIndex == SectionIndex)
5817             Записывает в LodModel.Sections[AfterSectionIndex].bDisabled значение Section.bDisabled
5819           Иначе
5821             Выходит из ближайшего цикла или switch — break;
5825         Вызывает check(Section.ChunkedParentSectionIndex == INDEX_NONE)
5827         Вызывает SetSkelMeshSourceSectionUserData(LodModel, SectionIndex, Section.OriginalDataSectionIndex)
5830         Объявляет — UDebugSkelMeshComponent * MeshComponent = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent();
5831         Если (MeshComponent)
5833           Вызывает MeshComponent->SetSelectedEditorSection(INDEX_NONE)
5834           Вызывает MeshComponent->SetSelectedEditorMaterial(INDEX_NONE)
5835           Вызывает MeshComponent->SetMaterialPreview(INDEX_NONE)
5836           Вызывает MeshComponent->SetSectionPreview(INDEX_NONE)
```

<a id="sym-1069884"></a>

## FPersonaMeshDetails::GetSectionGenerateUpToValue

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5845 · function

```
TOptional<int8> FPersonaMeshDetails::GetSectionGenerateUpToValue(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 5845–5857

```
5847 Если (!SkeletalMeshPtr.IsValid() || SkeletalMeshPtr->IsCompiling() || !SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LodIndex) || !SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex) )
5852   Возвращает TOptional<int8>(-1)
5854 Объявляет — const int8 SpecifiedLodIndex = static_cast<int8>(SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex);
5855 Вызывает check(SpecifiedLodIndex == -1 || SpecifiedLodIndex >= LodIndex)
5856 Возвращает TOptional<int8>(SpecifiedLodIndex)
```

<a id="sym-1069885"></a>

## FPersonaMeshDetails::SetSectionGenerateUpToValue

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5859 · function

```
void FPersonaMeshDetails::SetSectionGenerateUpToValue(int8 Value,int32 LodIndex,int32 SectionIndex)
```

AST · строки 5859–5873

```
5861 Если (!SkeletalMeshPtr.IsValid() || !SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LodIndex) || !SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex))
5865   Завершает вызов без значения
5867 Объявляет — const int64 ValueKey = ((int64)LodIndex << 32) | (int64)SectionIndex;
5868 Если (!OldGenerateUpToSliderValues.Contains(ValueKey))
5870   Вызывает OldGenerateUpToSliderValues.Add(ValueKey, static_cast<int8>(SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex))
5872 Записывает в SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex значение Value
```

<a id="sym-1069886"></a>

## FPersonaMeshDetails::SetSectionGenerateUpToValueCommitted

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5875 · function

```
void FPersonaMeshDetails::SetSectionGenerateUpToValueCommitted(int8 Value,ETextCommit::Type CommitInfo,int32 LodIndex,int32 SectionIndex)
```

AST · строки 5875–5921

```
5877 Объявляет — int64 ValueKey = ((int64)LodIndex << 32) | (int64)SectionIndex;
5878 Объявляет — int8 OldValue;
5879 Объявляет — bool bHasOldValue = OldGenerateUpToSliderValues.RemoveAndCopyValue(ValueKey, OldValue);
5880 Если (!SkeletalMeshPtr.IsValid() || !SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LodIndex) || !SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex))
5884   Завершает вызов без значения
5887 Если (bHasOldValue)
5890   Записывает в SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex значение OldValue
5893 Если (CommitInfo == ETextCommit::OnCleared)
5896   Завершает вызов без значения
5899 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeGenerateUpTo", "Set Generate Up To"));
5901 Вызывает SkeletalMeshPtr->Modify()
5902 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex];
5903 Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
5904 Записывает в Section.GenerateUpToLodIndex значение Value
5905 Цикл — for (int32 AfterSectionIndex = SectionIndex + 1; AfterSectionIndex < LODModel.Sections.Num(); ++AfterSectionIndex)
5907   Если (LODModel.Sections[AfterSectionIndex].ChunkedParentSectionIndex == SectionIndex)
5909     Записывает в LODModel.Sections[AfterSectionIndex].GenerateUpToLodIndex значение Value
5911   Иначе
5913     Выходит из ближайшего цикла или switch — break;
5917 Вызывает check(Section.ChunkedParentSectionIndex == INDEX_NONE)
5919 Вызывает SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex)
```

<a id="sym-1069887"></a>

## FPersonaMeshDetails::ShowSectionGenerateUpToSlider

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5923 · function

```
EVisibility FPersonaMeshDetails::ShowSectionGenerateUpToSlider(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 5923–5933

```
5925 Если (!SkeletalMeshPtr.IsValid() || SkeletalMeshPtr->IsCompiling() || !SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LodIndex) || !SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex))
5930   Возвращает EVisibility::Collapsed
5932 Возвращает SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex == -1 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1069888"></a>

## FPersonaMeshDetails::IsGenerateUpToSectionEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5935 · function

```
ECheckBoxState FPersonaMeshDetails::IsGenerateUpToSectionEnabled(int32 LodIndex,int32 SectionIndex) const
```

AST · строки 5935–5945

```
5937 Если (!SkeletalMeshPtr.IsValid() || SkeletalMeshPtr->IsCompiling() || !SkeletalMeshPtr->GetImportedModel()->LODModels.IsValidIndex(LodIndex) || !SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections.IsValidIndex(SectionIndex))
5942   Возвращает ECheckBoxState::Unchecked
5944 Возвращает SkeletalMeshPtr->GetImportedModel()->LODModels[LodIndex].Sections[SectionIndex].GenerateUpToLodIndex != -1 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1069889"></a>

## FPersonaMeshDetails::OnSectionGenerateUpToChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5947 · function

```
void FPersonaMeshDetails::OnSectionGenerateUpToChanged(ECheckBoxState NewState,int32 LodIndex,int32 SectionIndex)
```

AST · строки 5947–5950

```
5949 Вызывает SetSectionGenerateUpToValueCommitted(NewState == ECheckBoxState::Checked ? static_cast<int8>(LodIndex) : INDEX_NONE, ETextCommit::Type::Default , LodIndex, SectionIndex)
```

<a id="sym-1069890"></a>

## FPersonaMeshDetails::SetCurrentLOD

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5952 · function

```
void FPersonaMeshDetails::SetCurrentLOD(int32 NewLodIndex)
```

AST · строки 5952–5971

```
5954 Если (GetPersonaToolkit()->GetPreviewMeshComponent() == nullptr)
5956   Завершает вызов без значения
5958 Объявляет — int32 CurrentDisplayLOD = GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD();
5959 Объявляет — int32 RealNewLOD = NewLodIndex == 0 ? 0 : NewLodIndex - 1;
5960 Если (CurrentDisplayLOD == NewLodIndex || !LodCategories.IsValidIndex(RealNewLOD))
5962   Завершает вызов без значения
5964 Вызывает GetPersonaToolkit()->GetPreviewMeshComponent()->SetForcedLOD(NewLodIndex)
5967 Вызывает GetPersonaToolkit()->GetPreviewMeshComponent()->SetSectionPreview(INDEX_NONE)
5968 Вызывает GetPersonaToolkit()->GetPreviewMeshComponent()->SetSelectedEditorSection(INDEX_NONE)
5970 Вызывает GetPersonaToolkit()->GetPreviewScene()->BroadcastOnSelectedLODChanged()
```

<a id="sym-1069891"></a>

## FPersonaMeshDetails::UpdateLODCategoryVisibility

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 5973 · function

```
void FPersonaMeshDetails::UpdateLODCategoryVisibility() const
```

AST · строки 5973–5998

```
5975 Если (GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0)
5978   Завершает вызов без значения
5980 Объявляет — bool bAutoLod = false;
5981 Если (GetPersonaToolkit()->GetPreviewMeshComponent() != nullptr)
5983   Записывает в bAutoLod значение GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD() == 0
5985 Объявляет — int32 CurrentDisplayLOD = bAutoLod ? 0 : GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD() - 1;
5986 Если (LodCategories.IsValidIndex(CurrentDisplayLOD) && GetPersonaToolkit()->GetMesh())
5988   Объявляет — int32 SkeletalMeshLodNumber = GetPersonaToolkit()->GetMesh()->GetLODNum();
5989   Цикл — for (int32 LodCategoryIndex = 0; LodCategoryIndex < SkeletalMeshLodNumber; ++LodCategoryIndex)
5991     Вызывает LodCategories[LodCategoryIndex]->SetCategoryVisibility(CurrentDisplayLOD == LodCategoryIndex)
5996 Вызывает GetPersonaToolkit()->GetPreviewMeshComponent()->SetSectionPreview(INDEX_NONE)
5997 Вызывает GetPersonaToolkit()->GetPreviewMeshComponent()->SetSelectedEditorSection(INDEX_NONE)
```

<a id="sym-1069892"></a>

## FPersonaMeshDetails::GetCurrentLodName

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6000 · function

```
FText FPersonaMeshDetails::GetCurrentLodName() const
```

AST · строки 6000–6009

```
6002 Если (GetAutoLod(GetPersonaToolkit()->GetPreviewMeshComponent()))
6004   Возвращает LOCTEXT("LODAutoLabel", "Auto (LOD 0)")
6007 Объявляет — const int32 CurrentDisplayLOD = GetCurrentDisplayLODIndex(GetPersonaToolkit()->GetPreviewMeshComponent());
6008 Возвращает FText::Format(LOCTEXT("LODIndexLabel", "LOD {0}"), FText::AsNumber(CurrentDisplayLOD))
```

<a id="sym-1069893"></a>

## FPersonaMeshDetails::GetAutoLod

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6011 · function

```
bool FPersonaMeshDetails::GetAutoLod(USkeletalMeshComponent * InMeshComponent)
```

AST · строки 6011–6014

```
6013 Возвращает (InMeshComponent != nullptr) ? InMeshComponent->GetForcedLOD() == 0 : false
```

<a id="sym-1069894"></a>

## FPersonaMeshDetails::GetCurrentDisplayLODIndex

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6016 · function

```
int32 FPersonaMeshDetails::GetCurrentDisplayLODIndex(USkeletalMeshComponent * InMeshComponent)
```

AST · строки 6016–6024

```
6018 Объявляет — int32 CurrentDisplayLOD = 0;
6019 Если (InMeshComponent != nullptr)
6021   Записывает в CurrentDisplayLOD значение GetAutoLod(InMeshComponent) ? 0 : InMeshComponent->GetForcedLOD() - 1
6023 Возвращает CurrentDisplayLOD
```

<a id="sym-1069895"></a>

## FPersonaMeshDetails::GetCurrentLodTooltip

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6026 · function

```
FText FPersonaMeshDetails::GetCurrentLodTooltip() const
```

AST · строки 6026–6033

```
6028 Если (GetPersonaToolkit()->GetPreviewMeshComponent() != nullptr && GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD() == 0)
6030   Возвращает LOCTEXT("PersonaLODPickerCurrentLODTooltip", "With Auto LOD selected, LOD 0's properties are shown by default")
6032 Возвращает FText::GetEmpty()
```

<a id="sym-1069896"></a>

## FPersonaMeshDetails::OnGenerateLodComboBoxForLodPicker

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6035 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateLodComboBoxForLodPicker()
```

AST · строки 6035–6049

```
6037 Возвращает SNew(SComboButton) .IsEnabled(this, &FPersonaMeshDetails::IsLodComboBoxEnabledForLodPicker) .OnGetMenuContent(this, &FPersonaMeshDetails::OnGenerateLodMenuForLodPicker) .VAlign(VAlign_Center) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FPersonaMeshDetails::GetCurrentLodName) .ToolTipText(this, &FPersonaMeshDetails::GetCurrentLodTooltip) ]
```

<a id="sym-1069897"></a>

## FPersonaMeshDetails::LodComboBoxVisibilityForLodPicker

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6051 · function

```
EVisibility FPersonaMeshDetails::LodComboBoxVisibilityForLodPicker() const
```

AST · строки 6051–6059

```
6054 Если (GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0)
6056   Возвращает EVisibility::Hidden
6058 Возвращает EVisibility::Visible
```

<a id="sym-1069898"></a>

## FPersonaMeshDetails::IsLodComboBoxEnabledForLodPicker

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6061 · function

```
bool FPersonaMeshDetails::IsLodComboBoxEnabledForLodPicker() const
```

AST · строки 6061–6065

```
6064 Возвращает !(GetPersonaToolkit()->GetCustomData(CustomDataKey_LODEditMode) > 0)
```

<a id="sym-1069899"></a>

## FPersonaMeshDetails::OnGenerateLodMenuForLodPicker

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6067 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateLodMenuForLodPicker()
```

AST · строки 6067–6099

```
6069 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
6071 Если (SkelMesh == nullptr || SkelMesh->IsCompiling())
6073   Возвращает SNullWidget::NullWidget
6076 Объявляет — bool bAutoLod = false;
6077 Если (GetPersonaToolkit()->GetPreviewMeshComponent() != nullptr)
6079   Записывает в bAutoLod значение GetPersonaToolkit()->GetPreviewMeshComponent()->GetForcedLOD() == 0
6081 Объявляет — const int32 SkelMeshLODCount = SkelMesh->GetLODNum();
6082 Если (SkelMeshLODCount < 2)
6084   Возвращает SNullWidget::NullWidget
6086 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
6088 Объявляет — FUIAction AutoLodAction(FExecuteAction::CreateSP(this, &FPersonaMeshDetails::SetCurrentLOD, 0));
6089 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LODAutoLabel", "Auto (LOD 0)"), LOCTEXT("OnGenerateLodMenuForSectionList_Auto_ToolTip", "With Auto LOD selected, LOD 0's properties are visible for editing."), FSlateIcon(), AutoLodAction)
6091 Цикл — for (int32 AllLodIndex = 0; AllLodIndex < SkelMeshLODCount; ++AllLodIndex)
6093   Объявляет — FText LODLevelString = FText::Format(LOCTEXT("LODIndexLabel", "LOD {0}"), FText::AsNumber(AllLodIndex));
6094   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FPersonaMeshDetails::SetCurrentLOD, AllLodIndex+1));
6095   Вызывает MenuBuilder.AddMenuEntry(LODLevelString, FText::GetEmpty(), FSlateIcon(), Action)
6098 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1069900"></a>

## FPersonaMeshDetails::IsMaterialSelected

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6101 · function

```
ECheckBoxState FPersonaMeshDetails::IsMaterialSelected(int32 MaterialIndex) const
```

AST · строки 6101–6110

```
6103 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6104 Объявляет — UDebugSkelMeshComponent* MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6105 Если (MeshComponent)
6107   Записывает в State значение MeshComponent->GetSelectedEditorMaterial() == MaterialIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
6109 Возвращает State
```

<a id="sym-1069901"></a>

## FPersonaMeshDetails::OnMaterialSelectedChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6112 · function

```
void FPersonaMeshDetails::OnMaterialSelectedChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

AST · строки 6112–6137

```
6115 Объявляет — UDebugSkelMeshComponent* MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6116 Если (MeshComponent)
6118   Если (NewState == ECheckBoxState::Checked)
6120     Вызывает MeshComponent->SetSelectedEditorMaterial(MaterialIndex)
6121     Если (MeshComponent->GetMaterialPreview() != MaterialIndex)
6124       Вызывает MeshComponent->SetMaterialPreview(INDEX_NONE)
6127     Вызывает MeshComponent->SetSelectedEditorSection(INDEX_NONE)
6128     Вызывает MeshComponent->SetSectionPreview(INDEX_NONE)
6130   Иначе
6130     Если (NewState == ECheckBoxState::Unchecked)
6132       Вызывает MeshComponent->SetSelectedEditorMaterial(INDEX_NONE)
6134   Вызывает MeshComponent->PushSelectionToProxy()
6135   Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1069902"></a>

## FPersonaMeshDetails::IsIsolateMaterialEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6139 · function

```
ECheckBoxState FPersonaMeshDetails::IsIsolateMaterialEnabled(int32 MaterialIndex) const
```

AST · строки 6139–6148

```
6141 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6142 Объявляет — const UDebugSkelMeshComponent* MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6143 Если (MeshComponent)
6145   Записывает в State значение MeshComponent->GetMaterialPreview() == MaterialIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
6147 Возвращает State
```

<a id="sym-1069903"></a>

## FPersonaMeshDetails::OnMaterialIsolatedChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6150 · function

```
void FPersonaMeshDetails::OnMaterialIsolatedChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

AST · строки 6150–6172

```
6152 Объявляет — UDebugSkelMeshComponent * MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6153 Если (MeshComponent)
6155   Если (NewState == ECheckBoxState::Checked)
6157     Вызывает MeshComponent->SetMaterialPreview(MaterialIndex)
6158     Если (MeshComponent->GetSelectedEditorMaterial() != MaterialIndex)
6160       Вызывает MeshComponent->SetSelectedEditorMaterial(INDEX_NONE)
6163     Вызывает MeshComponent->SetSelectedEditorSection(INDEX_NONE)
6164     Вызывает MeshComponent->SetSectionPreview(INDEX_NONE)
6166   Иначе
6166     Если (NewState == ECheckBoxState::Unchecked)
6168       Вызывает MeshComponent->SetMaterialPreview(INDEX_NONE)
6170   Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1069904"></a>

## FPersonaMeshDetails::IsSectionSelected

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6174 · function

```
ECheckBoxState FPersonaMeshDetails::IsSectionSelected(int32 SectionIndex) const
```

AST · строки 6174–6184

```
6176 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6177 Объявляет — UDebugSkelMeshComponent * MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6178 Если (MeshComponent)
6180   Записывает в State значение MeshComponent->GetSelectedEditorSection() == SectionIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
6183 Возвращает State
```

<a id="sym-1069905"></a>

## FPersonaMeshDetails::OnSectionSelectedChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6186 · function

```
void FPersonaMeshDetails::OnSectionSelectedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 6186–6211

```
6189 Объявляет — UDebugSkelMeshComponent* MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6191 Если (MeshComponent)
6193   Если (NewState == ECheckBoxState::Checked)
6195     Вызывает MeshComponent->SetSelectedEditorSection(SectionIndex)
6196     Если (MeshComponent->GetSectionPreview() != SectionIndex)
6199       Вызывает MeshComponent->SetSectionPreview(INDEX_NONE)
6201     Вызывает MeshComponent->SetSelectedEditorMaterial(INDEX_NONE)
6202     Вызывает MeshComponent->SetMaterialPreview(INDEX_NONE)
6204   Иначе
6204     Если (NewState == ECheckBoxState::Unchecked)
6206       Вызывает MeshComponent->SetSelectedEditorSection(INDEX_NONE)
6208   Вызывает MeshComponent->PushSelectionToProxy()
6209   Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1069906"></a>

## FPersonaMeshDetails::IsIsolateSectionEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6213 · function

```
ECheckBoxState FPersonaMeshDetails::IsIsolateSectionEnabled(int32 SectionIndex) const
```

AST · строки 6213–6222

```
6215 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6216 Объявляет — const UDebugSkelMeshComponent* MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6217 Если (MeshComponent)
6219   Записывает в State значение MeshComponent->GetSectionPreview() == SectionIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
6221 Возвращает State
```

<a id="sym-1069907"></a>

## FPersonaMeshDetails::OnSectionIsolatedChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6224 · function

```
void FPersonaMeshDetails::OnSectionIsolatedChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 6224–6246

```
6226 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6227 Объявляет — UDebugSkelMeshComponent * MeshComponent = GetPersonaToolkit()->GetPreviewMeshComponent();
6228 Если (Mesh && MeshComponent)
6230   Если (NewState == ECheckBoxState::Checked)
6232     Вызывает MeshComponent->SetSectionPreview(SectionIndex)
6233     Если (MeshComponent->GetSelectedEditorSection() != SectionIndex)
6235       Вызывает MeshComponent->SetSelectedEditorSection(INDEX_NONE)
6237     Вызывает MeshComponent->SetMaterialPreview(INDEX_NONE)
6238     Вызывает MeshComponent->SetSelectedEditorMaterial(INDEX_NONE)
6240   Иначе
6240     Если (NewState == ECheckBoxState::Unchecked)
6242       Вызывает MeshComponent->SetSectionPreview(INDEX_NONE)
6244   Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1069908"></a>

## FPersonaMeshDetails::IsSectionShadowCastingEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6248 · function

```
ECheckBoxState FPersonaMeshDetails::IsSectionShadowCastingEnabled(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 6248–6269

```
6250 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6251 Объявляет — const USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6252 Если (Mesh == nullptr || Mesh->IsCompiling())
6253   Возвращает State
6255 Вызывает check(Mesh->GetImportedModel())
6257 Если (!Mesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
6258   Возвращает State
6260 Объявляет — const FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[LODIndex];
6262 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
6263   Возвращает State
6265 Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
6267 Записывает в State значение Section.bCastShadow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
6268 Возвращает State
```

<a id="sym-1069909"></a>

## FPersonaMeshDetails::OnSectionShadowCastingChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6271 · function

```
void FPersonaMeshDetails::OnSectionShadowCastingChanged(ECheckBoxState NewState,int32 LODIndex,int32 SectionIndex)
```

AST · строки 6271–6317

```
6273 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6274 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6275 Если (Mesh == nullptr)
6276   Завершает вызов без значения
6278 Вызывает check(Mesh->GetImportedModel())
6280 Если (!Mesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
6281   Завершает вызов без значения
6283 Объявляет — FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[LODIndex];
6285 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
6286   Завершает вызов без значения
6288 Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
6291 Объявляет — auto UpdatePolygonGroupCastShadow = [&Mesh, &LODModel, &Section, &SectionIndex](bool bCastShadow) { FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh); { FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh); Section.bCastShadow = bCastShadow; //We change only the parent chunk data check(Section.ChunkedParentSectionIndex == INDEX_NONE); //The post edit change will kick a build SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex); } };
6305 Если (NewState == ECheckBoxState::Checked)
6307   Объявляет — const FScopedTransaction Transaction(LOCTEXT("PersonaSetSectionShadowCastingFlag", "Persona editor: Set Shadow Casting For Section"));
6308   Вызывает Mesh->Modify()
6309   Вызывает UpdatePolygonGroupCastShadow(true)
6311 Иначе
6311   Если (NewState == ECheckBoxState::Unchecked)
6313     Объявляет — const FScopedTransaction Transaction(LOCTEXT("PersonaClearSectionShadowCastingFlag", "Persona editor: Clear Shadow Casting For Section"));
6314     Вызывает Mesh->Modify()
6315     Вызывает UpdatePolygonGroupCastShadow(false)
```

<a id="sym-1069910"></a>

## FPersonaMeshDetails::OnSectionShadowCastingChanged::__anon0bb9ef682f02

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6292 · function

```
FPersonaMeshDetails::OnSectionShadowCastingChanged::__anon0bb9ef682f02(bool bCastShadow)
```

Лямбда AST · строки 6292–6303

```
6291 Захват лямбды — [&Mesh, &LODModel, &Section, &SectionIndex]
6293 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
6295 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh);
6296 Записывает в Section.bCastShadow значение bCastShadow
6298 Вызывает check(Section.ChunkedParentSectionIndex == INDEX_NONE)
6301 Вызывает SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex)
```

<a id="sym-1069911"></a>

## FPersonaMeshDetails::IsSectionVisibleInRayTracingEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6319 · function

```
ECheckBoxState FPersonaMeshDetails::IsSectionVisibleInRayTracingEnabled(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 6319–6340

```
6321 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6322 Объявляет — const USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6323 Если (Mesh == nullptr || Mesh->IsCompiling())
6324   Возвращает State
6326 Вызывает check(Mesh->GetImportedModel())
6328 Если (!Mesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
6329   Возвращает State
6331 Объявляет — const FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[LODIndex];
6333 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
6334   Возвращает State
6336 Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
6338 Записывает в State значение Section.bVisibleInRayTracing ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
6339 Возвращает State
```

<a id="sym-1069912"></a>

## FPersonaMeshDetails::OnSectionVisibleInRayTracingChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6342 · function

```
void FPersonaMeshDetails::OnSectionVisibleInRayTracingChanged(ECheckBoxState NewState,int32 LODIndex,int32 SectionIndex)
```

AST · строки 6342–6388

```
6344 Объявляет — ECheckBoxState State = ECheckBoxState::Unchecked;
6345 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6346 Если (Mesh == nullptr)
6347   Завершает вызов без значения
6349 Вызывает check(Mesh->GetImportedModel())
6351 Если (!Mesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
6352   Завершает вызов без значения
6354 Объявляет — FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[LODIndex];
6356 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
6357   Завершает вызов без значения
6359 Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
6362 Объявляет — auto UpdatePolygonGroupVisibleInRayTracing = [&Mesh, &LODModel, &Section, &SectionIndex](bool bVisibleInRayTracing) { FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh); { FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh); Section.bVisibleInRayTracing = bVisibleInRayTracing; //We change only the parent chunk data check(Section.ChunkedParentSectionIndex == INDEX_NONE); //The post edit change will kick a build SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex); } };
6376 Если (NewState == ECheckBoxState::Checked)
6378   Объявляет — const FScopedTransaction Transaction(LOCTEXT("PersonaSetSectionVisibleInRayTracingFlag", "Persona editor: Set Visible In RayTracing For Section"));
6379   Вызывает Mesh->Modify()
6380   Вызывает UpdatePolygonGroupVisibleInRayTracing(true)
6382 Иначе
6382   Если (NewState == ECheckBoxState::Unchecked)
6384     Объявляет — const FScopedTransaction Transaction(LOCTEXT("PersonaClearSectionVisibleInRayTracinggFlag", "Persona editor: Clear Visible In RayTracing For Section"));
6385     Вызывает Mesh->Modify()
6386     Вызывает UpdatePolygonGroupVisibleInRayTracing(false)
```

<a id="sym-1069913"></a>

## FPersonaMeshDetails::OnSectionVisibleInRayTracingChanged::__anon0bb9ef683002

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6363 · function

```
FPersonaMeshDetails::OnSectionVisibleInRayTracingChanged::__anon0bb9ef683002(bool bVisibleInRayTracing)
```

Лямбда AST · строки 6363–6374

```
6362 Захват лямбды — [&Mesh, &LODModel, &Section, &SectionIndex]
6364 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
6366 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh);
6367 Записывает в Section.bVisibleInRayTracing значение bVisibleInRayTracing
6369 Вызывает check(Section.ChunkedParentSectionIndex == INDEX_NONE)
6372 Вызывает SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex)
```

<a id="sym-1069914"></a>

## FPersonaMeshDetails::GetCurrentRecomputeTangentsSetting

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6411 · function

```
FText FPersonaMeshDetails::GetCurrentRecomputeTangentsSetting(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 6411–6444

```
6413 Объявляет — const USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6414 Если (Mesh == nullptr || Mesh->IsCompiling())
6415   Возвращает FText::GetEmpty()
6417 Вызывает check(Mesh->GetImportedModel())
6419 Если (!Mesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
6420   Возвращает FText::GetEmpty()
6422 Объявляет — FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[LODIndex];
6424 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
6425   Возвращает FText::GetEmpty()
6427 Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
6434 Объявляет — int32 ChannelIndex = 0;
6435 Если (Section.bRecomputeTangent)
6437   Если (Section.RecomputeTangentsVertexMaskChannel == ESkinVertexColorChannel::None)
6438     Записывает в ChannelIndex значение 1
6439   Иначе
6440     Записывает в ChannelIndex значение FMath::Clamp<int32>(static_cast<int32>(Section.RecomputeTangentsVertexMaskChannel) + 2, 0, 4)
6443 Возвращает RecomputeTangentsChannelLabels[ChannelIndex][0]
```

<a id="sym-1069915"></a>

## FPersonaMeshDetails::OnGenerateRecomputeTangentsSetting

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6446 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateRecomputeTangentsSetting(int32 LODIndex,int32 SectionIndex)
```

AST · строки 6446–6455

```
6448 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
6449 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 5; ChannelIndex++)
6450   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &FPersonaMeshDetails::SetCurrentRecomputeTangentsSetting, LODIndex, SectionIndex, ChannelIndex));
6452   Вызывает MenuBuilder.AddMenuEntry(RecomputeTangentsChannelLabels[ChannelIndex][0], RecomputeTangentsChannelLabels[ChannelIndex][1], FSlateIcon(), Action)
6454 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1069916"></a>

## FPersonaMeshDetails::SetCurrentRecomputeTangentsSetting

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6458 · function

```
void FPersonaMeshDetails::SetCurrentRecomputeTangentsSetting(int32 LODIndex,int32 SectionIndex,int32 Index)
```

AST · строки 6458–6515

```
6460 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6461 Если (Mesh == nullptr)
6462   Завершает вызов без значения
6464 Вызывает check(Mesh->GetImportedModel())
6466 Если (!Mesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
6467   Завершает вызов без значения
6469 Объявляет — FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[LODIndex];
6471 Если (!LODModel.Sections.IsValidIndex(SectionIndex))
6472   Завершает вызов без значения
6474 Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
6476 Объявляет — auto UpdatePolygonGroupRecomputeTangentVertexColor = [&Mesh, &LODModel, &Section, &SectionIndex, &Index]() { FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh); { FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh); // Index_0 None: bRecomputeTangent == false // Index_1 All: bRecomputeTangent == true & RecomputeTangentsVertexMaskChannel == ESkinVertexColorChannel::None // Index_2 Red: bRecomputeTangent == true & RecomputeTangentsVertexMaskChannel == ESkinVertexColorChannel::Red // Index_3 Green: bRecomputeTangent == true & RecomputeTangentsVertexMaskChannel == ESkinVertexColorChannel::Green // Index_4 Blue: bRecomputeTangent == true & RecomputeTangentsVertexMaskChannel == ESkinVertexColorChannel::Blue Section.bRecomputeTangent = Index > 0; Section.RecomputeTangentsVertexMaskChannel = Index > 1 ? static_cast<ESkinVertexColorChannel>(Index - 2) : ESkinVertexColorChannel::None; for (int32 AfterSectionIndex = SectionIndex+1; AfterSectionIndex < LODModel.Sections.Num(); ++AfterSectionIndex) { if (LODModel.Sections[AfterSectionIndex].ChunkedParentSectionIndex == SectionIndex) { // Index: None-0, All-1, Red-2, Green-3, Blue-4 LODModel.Sections[AfterSectionIndex].bRecomputeTangent = Index > 0; LODModel.Sections[AfterSectionIndex].RecomputeTangentsVertexMaskChannel = Index > 1 ? static_cast<ESkinVertexColorChannel>(Index-2) : ESkinVertexColorChannel::None; } else { break; } } // We display only the parent chunk check(Section.ChunkedParentSectionIndex == INDEX_NONE); SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex); } };
6511 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PersonaSetSectionRecomputeTangentFlag", "Persona editor: Set Recompute Tangent Vertex Color Mask For Section"));
6512 Вызывает Mesh->Modify()
6513 Вызывает UpdatePolygonGroupRecomputeTangentVertexColor()
```

<a id="sym-1069917"></a>

## FPersonaMeshDetails::SetCurrentRecomputeTangentsSetting::__anon0bb9ef683102

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6477 · function

```
FPersonaMeshDetails::SetCurrentRecomputeTangentsSetting::__anon0bb9ef683102()
```

Лямбда AST · строки 6477–6507

```
6476 Захват лямбды — [&Mesh, &LODModel, &Section, &SectionIndex, &Index]
6478 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
6480 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh);
6487 Записывает в Section.bRecomputeTangent значение Index > 0
6488 Записывает в Section.RecomputeTangentsVertexMaskChannel значение Index > 1 ? static_cast<ESkinVertexColorChannel>(Index - 2) : ESkinVertexColorChannel::None
6490 Цикл — for (int32 AfterSectionIndex = SectionIndex+1; AfterSectionIndex < LODModel.Sections.Num(); ++AfterSectionIndex)
6492   Если (LODModel.Sections[AfterSectionIndex].ChunkedParentSectionIndex == SectionIndex)
6495     Записывает в LODModel.Sections[AfterSectionIndex].bRecomputeTangent значение Index > 0
6496     Записывает в LODModel.Sections[AfterSectionIndex].RecomputeTangentsVertexMaskChannel значение Index > 1 ? static_cast<ESkinVertexColorChannel>(Index-2) : ESkinVertexColorChannel::None
6498   Иначе
6500     Выходит из ближайшего цикла или switch — break;
6504 Вызывает check(Section.ChunkedParentSectionIndex == INDEX_NONE)
6505 Вызывает SetSkelMeshSourceSectionUserData(LODModel, SectionIndex, Section.OriginalDataSectionIndex)
```

<a id="sym-1069918"></a>

## FPersonaMeshDetails::GetOverrideUVDensityVisibililty

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6518 · function

```
EVisibility FPersonaMeshDetails::GetOverrideUVDensityVisibililty() const
```

AST · строки 6518–6529

```
6522 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-1069919"></a>

## FPersonaMeshDetails::IsUVDensityOverridden

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6531 · function

```
ECheckBoxState FPersonaMeshDetails::IsUVDensityOverridden(int32 MaterialIndex) const
```

AST · строки 6531–6546

```
6533 Объявляет — USkeletalMesh* Mesh = SkeletalMeshPtr.Get();
6534 Если (!Mesh || Mesh->IsCompiling() || !Mesh->GetMaterials().IsValidIndex(MaterialIndex))
6536   Возвращает ECheckBoxState::Undetermined
6538 Иначе
6538   Если (Mesh->GetMaterials()[MaterialIndex].UVChannelData.bOverrideDensities)
6540     Возвращает ECheckBoxState::Checked
6542   Иначе
6544     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1069920"></a>

## FPersonaMeshDetails::OnOverrideUVDensityChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6549 · function

```
void FPersonaMeshDetails::OnOverrideUVDensityChanged(ECheckBoxState NewState,int32 MaterialIndex)
```

AST · строки 6549–6557

```
6551 Объявляет — USkeletalMesh* Mesh = SkeletalMeshPtr.Get();
6552 Если (NewState != ECheckBoxState::Undetermined && Mesh && Mesh->GetMaterials().IsValidIndex(MaterialIndex))
6554   Записывает в Mesh->GetMaterials()[MaterialIndex].UVChannelData.bOverrideDensities значение (NewState == ECheckBoxState::Checked)
6555   Вызывает Mesh->UpdateUVChannelData(true)
```

<a id="sym-1069921"></a>

## FPersonaMeshDetails::GetUVDensityVisibility

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6559 · function

```
EVisibility FPersonaMeshDetails::GetUVDensityVisibility(int32 MaterialIndex,int32 UVChannelIndex) const
```

AST · строки 6559–6570

```
6561 Объявляет — USkeletalMesh* Mesh = SkeletalMeshPtr.Get();
6562 Если (/*MeshGetViewMode() == VMI_MeshUVDensityAccuracy && */ Mesh && IsUVDensityOverridden(MaterialIndex) == ECheckBoxState::Checked)
6564   Возвращает EVisibility::SelfHitTestInvisible
6566 Иначе
6568   Возвращает EVisibility::Collapsed
```

<a id="sym-1069922"></a>

## FPersonaMeshDetails::GetUVDensityValue

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6572 · function

```
TOptional<float> FPersonaMeshDetails::GetUVDensityValue(int32 MaterialIndex,int32 UVChannelIndex) const
```

AST · строки 6572–6581

```
6574 Объявляет — USkeletalMesh* Mesh = SkeletalMeshPtr.Get();
6575 Если (Mesh && !Mesh->IsCompiling() && Mesh->GetMaterials().IsValidIndex(MaterialIndex))
6577   Объявляет — float Value = Mesh->GetMaterials()[MaterialIndex].UVChannelData.LocalUVDensities[UVChannelIndex];
6578   Возвращает FMath::RoundToFloat(Value * 4.f) * .25f
6580 Возвращает TOptional<float>()
```

<a id="sym-1069923"></a>

## FPersonaMeshDetails::SetUVDensityValue

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6583 · function

```
void FPersonaMeshDetails::SetUVDensityValue(float InDensity,ETextCommit::Type CommitType,int32 MaterialIndex,int32 UVChannelIndex)
```

AST · строки 6583–6591

```
6585 Объявляет — USkeletalMesh* Mesh = SkeletalMeshPtr.Get();
6586 Если (Mesh && Mesh->GetMaterials().IsValidIndex(MaterialIndex))
6588   Записывает в Mesh->GetMaterials()[MaterialIndex].UVChannelData.LocalUVDensities[UVChannelIndex] значение FMath::Max<float>(0, InDensity)
6589   Вызывает Mesh->UpdateUVChannelData(true)
```

<a id="sym-1069924"></a>

## FPersonaMeshDetails::GetMaterialIndex

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6593 · function

```
int32 FPersonaMeshDetails::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 6593–6613

```
6595 Объявляет — USkeletalMesh* SkelMesh = GetPersonaToolkit()->GetMesh();
6597 Вызывает check(LODIndex < SkelMesh->GetLODNum())
6598 Если (SkelMesh->IsCompiling())
6600   Возвращает 0
6603 Объявляет — FSkeletalMeshModel* ImportedResource = SkelMesh->GetImportedModel();
6604 Вызывает check(ImportedResource && ImportedResource->LODModels.IsValidIndex(LODIndex))
6605 Объявляет — int32 MaterialIndex = ImportedResource->LODModels[LODIndex].Sections[SectionIndex].MaterialIndex;
6606 Объявляет — FSkeletalMeshLODInfo& Info = *(SkelMesh->GetLODInfo(LODIndex));
6607 Если (Info.LODMaterialMap.IsValidIndex(SectionIndex) && SkelMesh->GetMaterials().IsValidIndex(Info.LODMaterialMap[SectionIndex]))
6609   Возвращает Info.LODMaterialMap[SectionIndex]
6612 Возвращает MaterialIndex
```

<a id="sym-1069925"></a>

## FPersonaMeshDetails::OnSectionChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6615 · function

```
void FPersonaMeshDetails::OnSectionChanged(int32 LODIndex,int32 SectionIndex,int32 NewMaterialSlotIndex,FName NewMaterialSlotName)
```

AST · строки 6615–6692

```
6617 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6618 Если (Mesh)
6620   Объявляет — FSkeletalMeshModel* ImportedResource = Mesh->GetImportedModel();
6621   Вызывает check(ImportedResource && ImportedResource->LODModels.IsValidIndex(LODIndex))
6622   Объявляет — const int32 TotalSectionCount = ImportedResource->LODModels[LODIndex].Sections.Num();
6624   Вызывает check(TotalSectionCount > SectionIndex)
6626   Объявляет — FString NewMaterialSlotNameString = NewMaterialSlotName.ToString();
6627   Вызывает NewMaterialSlotNameString.RemoveFromEnd(GSuffixDefaultMaterial, ESearchCase::CaseSensitive)
6628   Объявляет — FName CleanNewMaterialSlotName(*NewMaterialSlotNameString);
6630   Объявляет — int32 NewSkeletalMaterialIndex = INDEX_NONE;
6631   Объявляет — FName NewImportedMaterialSlotName = NAME_None;
6632   Объявляет — const TArray<FSkeletalMaterial>& MeshMaterials = Mesh->GetMaterials();
6633   Цикл — for (int SkeletalMaterialIndex = 0; SkeletalMaterialIndex < MeshMaterials.Num(); ++SkeletalMaterialIndex)
6635     Если (NewMaterialSlotIndex == SkeletalMaterialIndex && MeshMaterials[SkeletalMaterialIndex].MaterialSlotName == CleanNewMaterialSlotName)
6637       Записывает в NewSkeletalMaterialIndex значение SkeletalMaterialIndex
6638       Записывает в NewImportedMaterialSlotName значение MeshMaterials[SkeletalMaterialIndex].ImportedMaterialSlotName
6639       Выходит из ближайшего цикла или switch — break;
6643   Вызывает check(NewSkeletalMaterialIndex != INDEX_NONE)
6647   Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaOnSectionChangedTransaction", "Persona editor: Section material slot changed"));
6648   Вызывает Mesh->Modify()
6650   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh);
6651   Объявляет — int32 NumSections = ImportedResource->LODModels[LODIndex].Sections.Num();
6652   Объявляет — FSkeletalMeshLODInfo& Info = *(Mesh->GetLODInfo(LODIndex));
6654   Объявляет — auto SetLODMaterialMapValue = [&LODIndex, &Info, &ImportedResource](int32 InSectionIndex, int32 OverrideMaterialIndex) { if (ImportedResource->LODModels[LODIndex].Sections[InSectionIndex].MaterialIndex == OverrideMaterialIndex) { if (Info.LODMaterialMap.IsValidIndex(InSectionIndex)) { Info.LODMaterialMap[InSectionIndex] = INDEX_NONE; } } else { while (Info.LODMaterialMap.Num() <= InSectionIndex) { Info.LODMaterialMap.Add(INDEX_NONE); } check(InSectionIndex < Info.LODMaterialMap.Num()); Info.LODMaterialMap[InSectionIndex] = OverrideMaterialIndex; } };
6674   Вызывает SetLODMaterialMapValue(SectionIndex, NewSkeletalMaterialIndex)
6676   Цикл — for (int32 SectionIdx = SectionIndex+1; SectionIdx < NumSections; SectionIdx++)
6678     Если (ImportedResource->LODModels[LODIndex].Sections[SectionIdx].ChunkedParentSectionIndex == SectionIndex)
6680       Вызывает SetLODMaterialMapValue(SectionIdx, NewSkeletalMaterialIndex)
6682     Иначе
6685       Выходит из ближайшего цикла или switch — break;
6690   Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1069926"></a>

## FPersonaMeshDetails::OnSectionChanged::__anon0bb9ef683202

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6655 · function

```
FPersonaMeshDetails::OnSectionChanged::__anon0bb9ef683202(int32 InSectionIndex, int32 OverrideMaterialIndex)
```

Лямбда AST · строки 6655–6672

```
6654 Захват лямбды — [&LODIndex, &Info, &ImportedResource]
6656 Если (ImportedResource->LODModels[LODIndex].Sections[InSectionIndex].MaterialIndex == OverrideMaterialIndex)
6658   Если (Info.LODMaterialMap.IsValidIndex(InSectionIndex))
6660     Записывает в Info.LODMaterialMap[InSectionIndex] значение INDEX_NONE
6663 Иначе
6665   Цикл с условием — while (Info.LODMaterialMap.Num() <= InSectionIndex)
6667     Вызывает Info.LODMaterialMap.Add(INDEX_NONE)
6669   Вызывает check(InSectionIndex < Info.LODMaterialMap.Num())
6670   Записывает в Info.LODMaterialMap[InSectionIndex] значение OverrideMaterialIndex
```

<a id="sym-1069927"></a>

## FPersonaMeshDetails::CustomizeClothingProperties

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6697 · function

```
void FPersonaMeshDetails::CustomizeClothingProperties(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & ClothingFilesCategory)
```

AST · строки 6697–6708

```
6699 Объявляет — TSharedRef<IPropertyHandle> ClothingAssetsProperty = DetailLayout.GetProperty(USkeletalMesh::GetMeshClothingAssetsMemberName(), USkeletalMesh::StaticClass());
6701 Если ( ClothingAssetsProperty->IsValidHandle() )
6703   Объявляет — TSharedRef<FDetailArrayBuilder> ClothingAssetsPropertyBuilder = MakeShareable( new FDetailArrayBuilder( ClothingAssetsProperty ) );
6704   Вызывает ClothingAssetsPropertyBuilder->OnGenerateArrayElementWidget( FOnGenerateArrayElementWidget::CreateSP( this, &FPersonaMeshDetails::OnGenerateElementForClothingAsset, &DetailLayout) )
6706   Вызывает ClothingFilesCategory.AddCustomBuilder(ClothingAssetsPropertyBuilder, false)
```

<a id="sym-1069928"></a>

## FPersonaMeshDetails::OnGenerateElementForClothingAsset

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6713 · function

```
void FPersonaMeshDetails::OnGenerateElementForClothingAsset(TSharedRef<IPropertyHandle> StructProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 6713–6744

```
6715 Если (const USkeletalMesh* const CurrentMesh = GetPersonaToolkit()->GetMesh())
6717   Если (const UClothingAssetBase* const CurrentAsset = CurrentMesh->GetMeshClothingAssets()[ElementIndex])
6719     Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
6721     Объявляет — constexpr bool bStartExpanded = true;
6722     Объявляет — IDetailGroup& Group = ChildrenBuilder.AddGroup(CurrentAsset->GetFName(), LOCTEXT("ClothingAssets_GroupName", "ClothingAssets"), bStartExpanded);
6723     Операция — Group.HeaderRow() .NameContent() .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ClothingAsset_Label", "Index [ {0} ]"), FText::AsNumber(ElementIndex))) .Font(DetailFontInfo) ] .ValueContent() [ SNew(STextBlock) .Text(FText::FromString(CurrentAsset->GetName())) .Font(DetailFontInfo) ]
6737     Операция — Group.AddWidgetRow() .WholeRowContent() [ MakeClothingDetailsWidget(ElementIndex) ]
```

<a id="sym-1069929"></a>

## FPersonaMeshDetails::MakeClothingDetailsWidget

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6746 · function

```
TSharedRef<SUniformGridPanel> FPersonaMeshDetails::MakeClothingDetailsWidget(int32 AssetIndex) const
```

AST · строки 6746–6789

```
6748 Объявляет — const TSharedRef<SUniformGridPanel> Grid = SNew(SUniformGridPanel).SlotPadding(2.0f);
6750 Если (const USkeletalMesh* const SkeletalMesh = GetPersonaToolkit()->GetMesh())
6752   Если (UClothingAssetBase* const ClothingAsset = SkeletalMesh->GetMeshClothingAssets()[AssetIndex])
6754     Объявляет — const FSlateFontInfo DetailFont = IDetailLayoutBuilder::GetDetailFont();
6755     Объявляет — const FSlateFontInfo DetailFontBold = IDetailLayoutBuilder::GetDetailFontBold();
6756     Объявляет — const TArray<TPair<FText, FText>> Stats = ClothingAsset->GetStats();
6758     Объявляет — int32 RowNumber = 0;
6759     Объявляет — int32 ColumnNumber = 0;
6760     Перебор — for (const TPair<FText, FText>& Stat : Stats)
6762       Если (Stat.Value.IsEmpty())
6764         Если (ColumnNumber)
6766           Обновляет RowNumber операцией += с 2
6767           Записывает в ColumnNumber значение 0
6770       Операция — Grid->AddSlot(ColumnNumber, RowNumber) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(DetailFont) .Text(Stat.Key) ]
6777       Операция — Grid->AddSlot(ColumnNumber, RowNumber + 1) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(DetailFont) .Text(Stat.Value) ]
6784       Операция — ++ColumnNumber
6788 Возвращает Grid
```

<a id="sym-1069930"></a>

## FPersonaMeshDetails::UpdateClothingEntries

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6791 · function

```
void FPersonaMeshDetails::UpdateClothingEntries()
```

AST · строки 6791–6830

```
6793 Объявляет — USkeletalMesh* Mesh = GetPersonaToolkit()->GetMesh();
6795 Вызывает NewClothingAssetEntries.Empty()
6797 Записывает в ClothingNoneEntry значение MakeShared<FClothingEntry>()
6798 Записывает в ClothingNoneEntry->AssetIndex значение INDEX_NONE
6799 Записывает в ClothingNoneEntry->Asset значение nullptr
6801 Вызывает NewClothingAssetEntries.Add(ClothingNoneEntry)
6803 Объявляет — const int32 NumClothingAssets = Mesh->GetMeshClothingAssets().Num();
6804 Цикл — for(int32 Idx = 0; Idx < NumClothingAssets; ++Idx)
6806   Если (UClothingAssetBase* const ClothingAsset = Mesh->GetMeshClothingAssets()[Idx])
6808     Если (UClothingAssetCommon* const ClothingAssetCommon = Cast<UClothingAssetCommon>(ClothingAsset))
6810       Объявляет — const int32 NumAssetLods = ClothingAssetCommon->GetNumLods();
6811       Цикл — for (int32 AssetLodIndex = 0; AssetLodIndex < NumAssetLods; ++AssetLodIndex)
6813         Объявляет — TSharedPtr<FClothingEntry> NewEntry = MakeShared<FClothingEntry>();
6814         Записывает в NewEntry->Asset значение ClothingAsset
6815         Записывает в NewEntry->AssetIndex значение Idx
6816         Записывает в NewEntry->AssetLodIndex значение AssetLodIndex
6817         Вызывает NewClothingAssetEntries.Add(NewEntry)
6820     Иначе
6822       Объявляет — TSharedPtr<FClothingEntry> NewEntry = MakeShared<FClothingEntry>();
6823       Записывает в NewEntry->Asset значение ClothingAsset
6824       Записывает в NewEntry->AssetIndex значение Idx
6825       Записывает в NewEntry->AssetLodIndex значение INDEX_NONE
6826       Вызывает NewClothingAssetEntries.Add(NewEntry)
```

<a id="sym-1069931"></a>

## FPersonaMeshDetails::RefreshClothingComboBoxes

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6832 · function

```
void FPersonaMeshDetails::RefreshClothingComboBoxes()
```

AST · строки 6832–6841

```
6834 Перебор — for(const SClothComboBoxPtr& BoxPtr : ClothComboBoxes)
6836   Если (BoxPtr.IsValid())
6838     Вызывает BoxPtr->RefreshOptions()
```

<a id="sym-1069932"></a>

## FPersonaMeshDetails::OnClothingComboBoxOpening

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6843 · function

```
void FPersonaMeshDetails::OnClothingComboBoxOpening()
```

AST · строки 6843–6847

```
6845 Вызывает UpdateClothingEntries()
6846 Вызывает RefreshClothingComboBoxes()
```

<a id="sym-1069933"></a>

## FPersonaMeshDetails::OnGenerateWidgetForClothingEntry

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6849 · function

```
TSharedRef<SWidget> FPersonaMeshDetails::OnGenerateWidgetForClothingEntry(TSharedPtr<FClothingEntry> InEntry)
```

AST · строки 6849–6867

```
6851 Объявляет — const UClothingAssetBase* const Asset = InEntry->Asset.Get();
6853 Объявляет — FText EntryText;
6854 Если (Asset)
6856   Записывает в EntryText значение (InEntry->AssetLodIndex != INDEX_NONE) ? FText::Format(LOCTEXT("ClothingAssetEntry_Name", "{0} - LOD{1}"), FText::FromString(Asset->GetName()), FText::AsNumber(InEntry->AssetLodIndex)) : FText::FromString(Asset->GetName())
6860 Иначе
6862   Записывает в EntryText значение LOCTEXT("NoClothingEntry", "None")
6865 Возвращает SNew(STextBlock) .Text(EntryText)
```

<a id="sym-1069934"></a>

## FPersonaMeshDetails::OnGetClothingComboText

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6869 · function

```
FText FPersonaMeshDetails::OnGetClothingComboText(int32 InLodIdx,int32 InSectionIdx) const
```

AST · строки 6869–6894

```
6871 Объявляет — const USkeletalMesh* const Mesh = GetPersonaToolkit()->GetMesh();
6873 Если (Mesh && !Mesh->IsCompiling())
6875   Если (const UClothingAssetBase* const ClothingAsset = Cast<const UClothingAssetBase>(Mesh->GetSectionClothingAsset(InLodIdx, InSectionIdx)))
6877     Если (const UClothingAssetCommon* const ClothingAssetCommon = Cast<const UClothingAssetCommon>(Mesh->GetSectionClothingAsset(InLodIdx, InSectionIdx)))
6879       Если (ClothingAssetCommon->LodMap.IsValidIndex(InLodIdx))
6881         Объявляет — const int32 ClothingLOD = ClothingAssetCommon->LodMap[InLodIdx];
6882         Возвращает FText::Format(LOCTEXT("ClothingAssetEntry_Name", "{0} - LOD{1}"), FText::FromString(ClothingAsset->GetName()), FText::AsNumber(ClothingLOD))
6885     Иначе
6888       Возвращает FText::FromString(ClothingAsset->GetName())
6893 Возвращает LOCTEXT("ClothingCombo_None", "None")
```

<a id="sym-1069935"></a>

## FPersonaMeshDetails::OnClothingSelectionChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6896 · function

```
void FPersonaMeshDetails::OnClothingSelectionChanged(TSharedPtr<FClothingEntry> InNewEntry,ESelectInfo::Type InSelectType,int32 BoxIndex,int32 InLodIdx,int32 InSectionIdx)
```

AST · строки 6896–6967

```
6898 Если (!InNewEntry.IsValid())
6900   Завершает вызов без значения
6902 Объявляет — USkeletalMesh* Mesh = SkeletalMeshPtr.Get();
6904 Если (Mesh->GetImportedModel() == nullptr || !Mesh->GetImportedModel()->LODModels.IsValidIndex(InLodIdx))
6906   Завершает вызов без значения
6909 Объявляет — FSkeletalMeshLODModel& LODModel = Mesh->GetImportedModel()->LODModels[InLodIdx];
6910 Объявляет — const FSkelMeshSection& Section = LODModel.Sections[InSectionIdx];
6911 Объявляет — FScopedSuspendAlternateSkinWeightPreview ScopedSuspendAlternateSkinnWeightPreview(Mesh);
6913 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(Mesh);
6914 Объявляет — FScopedTransaction Transaction(LOCTEXT("PersonaOnSectionClothChangedTransaction", "Persona editor: Section cloth changed"));
6915 Вызывает Mesh->Modify()
6917 Объявляет — FSkelMeshSourceSectionUserData& OriginalSectionData = LODModel.UserSectionsData.FindOrAdd(Section.OriginalDataSectionIndex);
6918 Объявляет — auto ClearOriginalSectionUserData = [&OriginalSectionData]() { OriginalSectionData.CorrespondClothAssetIndex = INDEX_NONE; OriginalSectionData.ClothingData.AssetGuid = FGuid(); OriginalSectionData.ClothingData.AssetLodIndex = INDEX_NONE; };
6924 Если (UClothingAssetBase* const ClothingAsset = InNewEntry->Asset.Get())
6926   Вызывает ClothingAsset->Modify()
6929   Если (UClothingAssetBase* CurrentAsset = Mesh->GetSectionClothingAsset(InLodIdx, InSectionIdx))
6931     Вызывает CurrentAsset->Modify()
6932     Вызывает CurrentAsset->UnbindFromSkeletalMesh(Mesh, InLodIdx, InSectionIdx)
6933     Вызывает ClearOriginalSectionUserData()
6936   Объявляет — const int32 AssetLodIndex = InNewEntry->AssetLodIndex != INDEX_NONE ? InNewEntry->AssetLodIndex : InLodIdx;
6937   Если (!ClothingAsset->BindToSkeletalMesh(Mesh, InLodIdx, InSectionIdx, AssetLodIndex))
6940     Объявляет — SClothComboBoxPtr BoxPtr = ClothComboBoxes[BoxIndex];
6941     Если (BoxPtr.IsValid())
6943       Вызывает BoxPtr->SetSelectedItem(ClothingNoneEntry)
6946   Иначе
6949     Объявляет — int32 AssetIndex = INDEX_NONE;
6950     Вызывает verify(Mesh->GetMeshClothingAssets().Find(ClothingAsset, AssetIndex))
6951     Записывает в OriginalSectionData.CorrespondClothAssetIndex значение static_cast<int16>(AssetIndex)
6952     Записывает в OriginalSectionData.ClothingData.AssetGuid значение ClothingAsset->GetAssetGuid()
6953     Записывает в OriginalSectionData.ClothingData.AssetLodIndex значение AssetLodIndex
6956 Иначе
6956   Если (Mesh)
6959     Если (UClothingAssetBase* CurrentAsset = Mesh->GetSectionClothingAsset(InLodIdx, InSectionIdx))
6961       Вызывает CurrentAsset->Modify()
6962       Вызывает CurrentAsset->UnbindFromSkeletalMesh(Mesh, InLodIdx, InSectionIdx)
6963       Вызывает ClearOriginalSectionUserData()
```

<a id="sym-1069936"></a>

## FPersonaMeshDetails::OnClothingSelectionChanged::__anon0bb9ef683302

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6919 · function

```
FPersonaMeshDetails::OnClothingSelectionChanged::__anon0bb9ef683302()
```

Лямбда AST · строки 6919–6923

```
6918 Захват лямбды — [&OriginalSectionData]
6920 Записывает в OriginalSectionData.CorrespondClothAssetIndex значение INDEX_NONE
6921 Записывает в OriginalSectionData.ClothingData.AssetGuid значение FGuid()
6922 Записывает в OriginalSectionData.ClothingData.AssetLodIndex значение INDEX_NONE
```

<a id="sym-1069937"></a>

## FPersonaMeshDetails::IsClothingPanelEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6969 · function

```
bool FPersonaMeshDetails::IsClothingPanelEnabled() const
```

AST · строки 6969–6972

```
6971 Возвращает !GEditor->bIsSimulatingInEditor && !GEditor->PlayWorld
```

<a id="sym-1069938"></a>

## FPersonaMeshDetails::CanDeleteMaterialElement

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6974 · function

```
bool FPersonaMeshDetails::CanDeleteMaterialElement(int32 LODIndex,int32 SectionIndex) const
```

Результат определяет оператор != для левого операнда SectionIndex и правого операнда 0.

AST · строки 6974–6978

```
6977 Возвращает SectionIndex != 0
```

<a id="sym-1069939"></a>

## FPersonaMeshDetails::OnPreviewMeshChanged

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6980 · function

```
void FPersonaMeshDetails::OnPreviewMeshChanged(USkeletalMesh * OldSkeletalMesh,USkeletalMesh * NewMesh)
```

AST · строки 6980–6986

```
6982 Если (IsApplyNeeded())
6984   Вызывает ForceLayoutRebuild()
```

<a id="sym-1069940"></a>

## FPersonaMeshDetails::FilterOutBakePose

Source/Editor/Persona/Private/PersonaMeshDetails.cpp, строка 6988 · function

```
bool FPersonaMeshDetails::FilterOutBakePose(const FAssetData & AssetData,USkeleton * Skeleton) const
```

AST · строки 6988–6991

```
6990 Возвращает !(Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
```

<a id="sym-1069941"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshPersonaMeshDetail,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1069942"></a>

## FClothAssetSubmeshIndex::FClothAssetSubmeshIndex

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 43 · function

```
FClothAssetSubmeshIndex::FClothAssetSubmeshIndex(int32 InAssetIndex,int32 InSubmeshIndex)
```

AST · строки 43–46

```
44 Инициализирует — : AssetIndex(InAssetIndex) , SubmeshIndex(InSubmeshIndex)
46 Пустое тело функции.
```

<a id="sym-1069943"></a>

## FClothAssetSubmeshIndex::operator ==

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 51 · function

```
bool FClothAssetSubmeshIndex::operator ==(const FClothAssetSubmeshIndex & Other) const
```

AST · строки 51–56

```
53 Возвращает (AssetIndex == Other.AssetIndex && SubmeshIndex == Other.SubmeshIndex )
```

<a id="sym-1069944"></a>

## FSectionLocalizer::FSectionLocalizer

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 73 · function

```
FSectionLocalizer::FSectionLocalizer(int32 InLODIndex,int32 InSectionIndex)
```

AST · строки 73–76

```
74 Инициализирует — : LODIndex(InLODIndex) , SectionIndex(InSectionIndex)
76 Пустое тело функции.
```

<a id="sym-1069945"></a>

## FSectionLocalizer::operator ==

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 78 · function

```
bool FSectionLocalizer::operator ==(const FSectionLocalizer & Other) const
```

AST · строки 78–81

```
80 Возвращает (LODIndex == Other.LODIndex && SectionIndex == Other.SectionIndex)
```

<a id="sym-1069946"></a>

## FSectionLocalizer::operator !=

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 83 · function

```
bool FSectionLocalizer::operator !=(const FSectionLocalizer & Other) const
```

AST · строки 83–86

```
85 Возвращает !((*this) == Other)
```

<a id="sym-1069947"></a>

## FSkeletalMeshReductionSettingsLayout::FSkeletalMeshReductionSettingsLayout

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 95 · prototype

```
FSkeletalMeshReductionSettingsLayout::FSkeletalMeshReductionSettingsLayout(FSkeletalMeshOptimizationSettings & InReductionettings,bool InbIsLODModelbuildDataAvailable,int32 InLODIndex,FIsLODSettingsEnabledDelegate InIsLODSettingsEnabledDelegate,FModifyMeshLODSettingsDelegate InModifyMeshLODSettingsDelegate)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069643)

<a id="sym-1069948"></a>

## FSkeletalMeshReductionSettingsLayout::~FSkeletalMeshReductionSettingsLayout

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 96 · prototype

```
FSkeletalMeshReductionSettingsLayout::~FSkeletalMeshReductionSettingsLayout()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1069949"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 106 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal(float,FGetFloatDelegate)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FGetFloatDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1069950"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 107 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam(FSetFloatDelegate,float)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetFloatDelegate,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1069951"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 109 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal(int32,FGetIntegerDelegate)
```

Явное объявление · строки 109–109

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FGetIntegerDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1069952"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 110 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam(FSetIntegerDelegate,int32)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetIntegerDelegate,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1069953"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 112 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal(uint32,FGetUnsignedIntegerDelegate)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (uint32,FGetUnsignedIntegerDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1069954"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 113 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam(FSetUnsignedIntegerDelegate,uint32)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetUnsignedIntegerDelegate,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1069955"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 115 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_RetVal(ECheckBoxState,FGetCheckBoxStateDelegate)
```

Явное объявление · строки 115–115

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FGetCheckBoxStateDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1069956"></a>

## FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 116 · prototype

```
FSkeletalMeshReductionSettingsLayout::DECLARE_DELEGATE_OneParam(FSetCheckBoxStateDelegate,ECheckBoxState)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetCheckBoxStateDelegate,ECheckBoxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1069957"></a>

## FSkeletalMeshReductionSettingsLayout::UnbindReductionSettings

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 118 · function

```
void FSkeletalMeshReductionSettingsLayout::UnbindReductionSettings()
```

Передаёт управление IsLODSettingsEnabledDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает IsLODSettingsEnabledDelegate.Unbind()
```

<a id="sym-1069958"></a>

## FSkeletalMeshReductionSettingsLayout::SetOnRebuildChildren

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 124 · function

```
void FSkeletalMeshReductionSettingsLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1069959"></a>

## FSkeletalMeshReductionSettingsLayout::GenerateHeaderRowContent

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 125 · prototype

```
void FSkeletalMeshReductionSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069644)

<a id="sym-1069960"></a>

## FSkeletalMeshReductionSettingsLayout::GenerateChildContent

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 126 · prototype

```
void FSkeletalMeshReductionSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069645)

<a id="sym-1069961"></a>

## FSkeletalMeshReductionSettingsLayout::Tick

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 127 · function

```
void FSkeletalMeshReductionSettingsLayout::Tick(float DeltaTime)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1069962"></a>

## FSkeletalMeshReductionSettingsLayout::RequiresTick

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 128 · function

```
bool FSkeletalMeshReductionSettingsLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-1069963"></a>

## FSkeletalMeshReductionSettingsLayout::GetName

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 129 · function

```
FName FSkeletalMeshReductionSettingsLayout::GetName() const
```

AST · строки 129–129

```
129 Объявляет — static FName MeshReductionSettings("SkeletalMeshOptimizationSettings");
129 Возвращает MeshReductionSettings
```

<a id="sym-1069964"></a>

## FSkeletalMeshReductionSettingsLayout::InitiallyCollapsed

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 130 · function

```
bool FSkeletalMeshReductionSettingsLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-1069965"></a>

## FSkeletalMeshReductionSettingsLayout::IsReductionEnabled

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 132 · prototype

```
bool FSkeletalMeshReductionSettingsLayout::IsReductionEnabled() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069647)

<a id="sym-1069966"></a>

## FSkeletalMeshReductionSettingsLayout::AddFloatRow

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 135 · prototype

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddFloatRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,FName RowTag,const float MinSliderValue,const float MaxSliderValue,FGetFloatDelegate GetterDelegate,FSetFloatDelegate SetterDelegate)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069648)

Комментарий исходника

```
Custom Row Add utilities
```

<a id="sym-1069967"></a>

## FSkeletalMeshReductionSettingsLayout::AddBoolRow

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 136 · prototype

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddBoolRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentToolitipText,FName RowTag,FGetCheckBoxStateDelegate GetterDelegate,FSetCheckBoxStateDelegate SetterDelegate)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069653)

<a id="sym-1069968"></a>

## FSkeletalMeshReductionSettingsLayout::AddIntegerRow

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 137 · prototype

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddIntegerRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,FName RowTag,const int32 MinSliderValue,const int32 MaxSliderValue,FGetIntegerDelegate GetterDelegate,FSetIntegerDelegate SetterDelegate)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069656)

<a id="sym-1069969"></a>

## FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 138 · prototype

```
FDetailWidgetRow & FSkeletalMeshReductionSettingsLayout::AddUnsignedIntegerRow(IDetailChildrenBuilder & ChildrenBuilder,const FText RowTitleText,const FText RowNameContentText,const FText RowNameContentTootlipText,FName RowTag,const uint32 MinSliderValue,const uint32 MaxSliderValue,FGetUnsignedIntegerDelegate GetterDelegate,FSetUnsignedIntegerDelegate SetterDelegate)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069661)

<a id="sym-1069970"></a>

## FSkeletalMeshReductionSettingsLayout::AddBaseLODRow

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 139 · prototype

```
void FSkeletalMeshReductionSettingsLayout::AddBaseLODRow(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069666)

<a id="sym-1069971"></a>

## FSkeletalMeshReductionSettingsLayout::SetPercentAndAbsoluteVisibility

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 141 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetPercentAndAbsoluteVisibility(FDetailWidgetRow & Row,SkeletalMeshTerminationCriterion FirstCriterion,SkeletalMeshTerminationCriterion SecondCriterion)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069667)

<a id="sym-1069972"></a>

## FSkeletalMeshReductionSettingsLayout::GetBaseLODValue

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 143 · function

```
int32 FSkeletalMeshReductionSettingsLayout::GetBaseLODValue() const
```

AST · строки 143–146

```
145 Возвращает ReductionSettings.BaseLOD
```

<a id="sym-1069973"></a>

## FSkeletalMeshReductionSettingsLayout::SetBaseLODValue

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 147 · function

```
void FSkeletalMeshReductionSettingsLayout::SetBaseLODValue(int32 Value)
```

Выполняет присваивание ReductionSettings.BaseLOD из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в ReductionSettings.BaseLOD значение Value
```

<a id="sym-1069974"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 151 · prototype

```
TSharedRef<class SWidget> FSkeletalMeshReductionSettingsLayout::FillReductionMethodMenu()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069668)

<a id="sym-1069975"></a>

## FSkeletalMeshReductionSettingsLayout::GetReductionMethodText

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 152 · prototype

```
FText FSkeletalMeshReductionSettingsLayout::GetReductionMethodText() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069670)

<a id="sym-1069976"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 154 · prototype

```
TSharedRef<class SWidget> FSkeletalMeshReductionSettingsLayout::FillReductionImportanceMenu(const EImportanceType Importance)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069671)

<a id="sym-1069977"></a>

## FSkeletalMeshReductionSettingsLayout::GetReductionImportanceText

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 155 · prototype

```
FText FSkeletalMeshReductionSettingsLayout::GetReductionImportanceText(const EImportanceType Importance) const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069673)

<a id="sym-1069978"></a>

## FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 157 · prototype

```
TSharedRef<class SWidget> FSkeletalMeshReductionSettingsLayout::FillReductionTerminationCriterionMenu()
```

[Разбор связанной реализации](symbols-1070.md#sym-1069674)

<a id="sym-1069979"></a>

## FSkeletalMeshReductionSettingsLayout::GetReductionTerminationCriterionText

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 158 · prototype

```
FText FSkeletalMeshReductionSettingsLayout::GetReductionTerminationCriterionText() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069676)

<a id="sym-1069980"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumTrianglesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 160 · prototype

```
float FSkeletalMeshReductionSettingsLayout::GetNumTrianglesPercentage() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069680)

<a id="sym-1069981"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumTrianglesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 161 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNumTrianglesPercentage(float Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069681)

<a id="sym-1069982"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumVerticesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 163 · prototype

```
float FSkeletalMeshReductionSettingsLayout::GetNumVerticesPercentage() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069682)

<a id="sym-1069983"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumVerticesPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 164 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNumVerticesPercentage(float Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069683)

<a id="sym-1069984"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 166 · prototype

```
int32 FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesCount() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069684)

<a id="sym-1069985"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 167 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesCount(int32 Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069685)

<a id="sym-1069986"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 169 · prototype

```
int32 FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesCount() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069686)

<a id="sym-1069987"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 170 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesCount(int32 Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069687)

<a id="sym-1069988"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 172 · prototype

```
uint32 FSkeletalMeshReductionSettingsLayout::GetNumMaxTrianglesPercentageCount() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069688)

<a id="sym-1069989"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 173 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxTrianglesPercentageCount(uint32 Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069689)

<a id="sym-1069990"></a>

## FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 175 · prototype

```
uint32 FSkeletalMeshReductionSettingsLayout::GetNumMaxVerticesPercentageCount() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069690)

<a id="sym-1069991"></a>

## FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesPercentageCount

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 176 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNumMaxVerticesPercentageCount(uint32 Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069691)

<a id="sym-1069992"></a>

## FSkeletalMeshReductionSettingsLayout::GetAccuracyPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 178 · prototype

```
float FSkeletalMeshReductionSettingsLayout::GetAccuracyPercentage() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069692)

<a id="sym-1069993"></a>

## FSkeletalMeshReductionSettingsLayout::SetAccuracyPercentage

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 179 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetAccuracyPercentage(float Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069693)

<a id="sym-1069994"></a>

## FSkeletalMeshReductionSettingsLayout::ShouldRecomputeNormals

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 181 · prototype

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::ShouldRecomputeNormals() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069694)

<a id="sym-1069995"></a>

## FSkeletalMeshReductionSettingsLayout::OnRecomputeNormalsChanged

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 182 · prototype

```
void FSkeletalMeshReductionSettingsLayout::OnRecomputeNormalsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069695)

<a id="sym-1069996"></a>

## FSkeletalMeshReductionSettingsLayout::GetNormalsThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 184 · prototype

```
float FSkeletalMeshReductionSettingsLayout::GetNormalsThreshold() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069696)

<a id="sym-1069997"></a>

## FSkeletalMeshReductionSettingsLayout::SetNormalsThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 185 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetNormalsThreshold(float Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069697)

<a id="sym-1069998"></a>

## FSkeletalMeshReductionSettingsLayout::GetWeldingThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 187 · prototype

```
float FSkeletalMeshReductionSettingsLayout::GetWeldingThreshold() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069698)

<a id="sym-1069999"></a>

## FSkeletalMeshReductionSettingsLayout::SetWeldingThreshold

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 188 · prototype

```
void FSkeletalMeshReductionSettingsLayout::SetWeldingThreshold(float Value)
```

[Разбор связанной реализации](symbols-1070.md#sym-1069699)

<a id="sym-1070000"></a>

## FSkeletalMeshReductionSettingsLayout::GetLockEdges

Source/Editor/Persona/Private/PersonaMeshDetails.h, строка 190 · prototype

```
ECheckBoxState FSkeletalMeshReductionSettingsLayout::GetLockEdges() const
```

[Разбор связанной реализации](symbols-1070.md#sym-1069700)

